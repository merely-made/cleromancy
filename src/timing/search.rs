// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! When moving points reach aspects to fixed natal degrees over a window.
//!
//! For each moving point, fixed point and enabled aspect, the targets are
//! the fixed degree plus and minus the aspect's angle. A pass through a
//! target is `Exact`; through the target plus or minus the allowed orb it is
//! `EntersOrb` or `LeavesOrb` by direction. A station inside the orb, where
//! the point turns away after closing on the target without reaching it, is
//! `ClosestApproach`. Stations are found once per moving point, as turns of
//! its longitude, and every crossing search reuses the point's cached
//! samples.

use serde::{Deserialize, Serialize};
use turquet::events::{
    ApproachSearch, CrossingDirection, CrossingRefinement, LongitudeMotion, SearchWindow,
    longitude_closest_approaches, longitude_crossings_with,
};
use turquet::foundation::{Angle, JulianDate, Longitude, TerrestrialTime};
use turquet::longitude::{FixedLongitude, LongitudeSource};
use turquet::timescale;

use super::sources::MovingPoint;
use crate::aspects_v2::{AspectPoint, AspectSettings};
use crate::natal_cap::MotionClass;

pub const TRANSIT_SEARCH_METHOD: &str = "Turquet sampled longitude crossings of each natal target and of the target plus and minus the allowed orb, narrowed by bracketed secant, with motion from the final bracket; closest approaches from turns of the moving point's longitude; one cached sample per step and point";
const FULL_CIRCLE: i64 = 360_000_000;
type Epoch = JulianDate<TerrestrialTime>;
const MICRO: f64 = 1e6;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TransitEventKind {
    /// Already within orb when the window opens.
    InOrbAtStart,
    EntersOrb,
    Exact,
    /// Turned back inside the orb without reaching exact.
    ClosestApproach,
    LeavesOrb,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransitEvent {
    pub transiting: String,
    pub natal: String,
    pub aspect: String,
    /// The degree the moving point passes: the natal degree plus or minus
    /// the aspect's angle.
    pub target_microdegrees: u32,
    pub kind: TransitEventKind,
    pub earliest_unix_milliseconds: i64,
    pub latest_unix_milliseconds: i64,
    pub motion: MotionClass,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remaining_microdegrees: Option<u32>,
    /// The time scale model at the event: a window across 1972 meets two.
    pub time_scale: String,
}

/// A moving point the search could not follow across the whole window.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StoppedPoint {
    pub id: String,
    pub reason: String,
}

/// The window in both clocks: Unix milliseconds anchor the TT search.
#[derive(Clone, Copy)]
pub struct Span {
    pub start_unix_milliseconds: i64,
    pub start: JulianDate<TerrestrialTime>,
    pub search: SearchWindow,
    pub station_span_days: f64,
}

impl Span {
    /// # Errors
    ///
    /// An instant outside the time scale, or a step or tolerance the search
    /// refuses.
    pub fn new(
        start_unix_milliseconds: i64,
        end_unix_milliseconds: i64,
        step_seconds: u32,
        tolerance_seconds: u32,
    ) -> Result<Self, String> {
        let tt = |ms| -> Result<JulianDate<TerrestrialTime>, String> {
            Ok(timescale::scales_at(ms, None)
                .map_err(|e| e.to_string())?
                .tt())
        };
        let start = tt(start_unix_milliseconds)?;
        let search = SearchWindow::new(
            start,
            tt(end_unix_milliseconds)?,
            f64::from(step_seconds) / 86_400.0,
            f64::from(tolerance_seconds) / 86_400.0,
        )
        .map_err(|e| format!("{e:?}"))?;
        Ok(Self {
            start_unix_milliseconds,
            start,
            search,
            station_span_days: 1.0 / 24.0,
        })
    }

    /// The Unix millisecond of a TT epoch, from the window start with one
    /// correction through the time scale; rounded outward.
    fn unix(&self, epoch: JulianDate<TerrestrialTime>, up: bool) -> Result<i64, String> {
        crate::chart::unix_from_tt(epoch, self.start, self.start_unix_milliseconds, up)
    }
}

fn micro(longitude: Longitude) -> u32 {
    ((longitude.degrees() * MICRO).round() as i64).rem_euclid(FULL_CIRCLE) as u32
}

/// `a - b` folded to half a turn either way, in microdegrees.
fn signed(a: u32, b: u32) -> i64 {
    let d = (i64::from(a) - i64::from(b)).rem_euclid(FULL_CIRCLE);
    if d >= FULL_CIRCLE / 2 {
        d - FULL_CIRCLE
    } else {
        d
    }
}

fn fixed(microdegrees: i64) -> Result<FixedLongitude, String> {
    Longitude::from_degrees(microdegrees.rem_euclid(FULL_CIRCLE) as f64 / MICRO)
        .map(FixedLongitude::new)
        .map_err(|e| format!("{e:?}"))
}

/// Every event for one moving point against the fixed points.
///
/// # Errors
///
/// The first epoch the moving point's model refuses; the caller records the
/// point as stopped.
pub fn events_for(
    moving: &MovingPoint,
    fixed_points: &[AspectPoint],
    settings: &AspectSettings,
    span: &Span,
) -> Result<Vec<TransitEvent>, String> {
    let zero = fixed(0)?;
    let turns = longitude_closest_approaches(
        moving,
        &zero,
        Angle::from_degrees(0.0).map_err(|e| format!("{e:?}"))?,
        ApproachSearch::new(span.search, span.station_span_days).map_err(|e| format!("{e:?}"))?,
    )
    .map_err(|e| e.to_string())?;
    let at_start = micro(moving.longitude(span.start)?);
    let mut events = Vec::new();
    for natal in fixed_points {
        for rule in settings.aspects.iter().filter(|rule| rule.enabled) {
            let allowed = i64::from(settings.allowed_microdegrees(rule, moving.id(), &natal.id));
            let angle = i64::from(rule.angle_microdegrees);
            let base = i64::from(natal.longitude_microdegrees);
            let mut targets = vec![(base + angle).rem_euclid(FULL_CIRCLE)];
            let other = (base - angle).rem_euclid(FULL_CIRCLE);
            if other != targets[0] {
                targets.push(other);
            }
            for target in targets {
                let speed = |(from, to): (Epoch, Epoch)| -> Result<i64, String> {
                    let middle = JulianDate::from_julian_day((from.day() + to.day()) / 2.0)
                        .map_err(|e| format!("{e:?}"))?;
                    moving.speed(middle)
                };
                let event = |kind,
                             (from, to): (Epoch, Epoch),
                             remaining,
                             speed: i64|
                 -> Result<TransitEvent, String> {
                    let earliest = span.unix(from, false)?;
                    let scales = timescale::scales_at(earliest, None).map_err(|e| e.to_string())?;
                    Ok(TransitEvent {
                        transiting: moving.id().into(),
                        natal: natal.id.clone(),
                        aspect: rule.id.clone(),
                        target_microdegrees: target as u32,
                        kind,
                        earliest_unix_milliseconds: earliest,
                        latest_unix_milliseconds: span.unix(to, true)?,
                        motion: crate::chart::motion_class(speed),
                        remaining_microdegrees: remaining,
                        time_scale: crate::chart::model_label(scales.model()),
                    })
                };
                if signed(at_start, target as u32).abs() <= allowed {
                    events.push(event(
                        TransitEventKind::InOrbAtStart,
                        (span.start, span.start),
                        None,
                        speed((span.start, span.start))?,
                    )?);
                }
                let mut offsets = vec![(0, None)];
                if allowed > 0 {
                    offsets.push((allowed, Some(true)));
                    offsets.push((-allowed, Some(false)));
                }
                for (offset, upper) in offsets {
                    let crossings = longitude_crossings_with(
                        moving,
                        &fixed(target)?,
                        Angle::from_degrees(offset as f64 / MICRO).map_err(|e| format!("{e:?}"))?,
                        span.search,
                        CrossingRefinement::BracketedSecant,
                    )
                    .map_err(|e| e.to_string())?;
                    for crossing in crossings {
                        let rising = crossing.direction() == CrossingDirection::Increasing;
                        let kind = match upper {
                            None => TransitEventKind::Exact,
                            // Rising through the upper edge leaves; through the lower, enters.
                            Some(upper) if upper == rising => TransitEventKind::LeavesOrb,
                            Some(_) => TransitEventKind::EntersOrb,
                        };
                        let interval = crossing.interval();
                        let rate = (crossing.rate_degrees_per_day() * MICRO).round() as i64;
                        events.push(event(kind, (interval.start(), interval.end()), None, rate)?);
                    }
                }
                for turn in &turns {
                    let gap = signed(micro(turn.longitudes().source()), target as u32);
                    let closing = match turn.motion_before() {
                        LongitudeMotion::Direct => gap <= 0,
                        LongitudeMotion::Retrograde => gap >= 0,
                    };
                    if gap.abs() <= allowed && closing {
                        let interval = (turn.interval().start(), turn.interval().end());
                        events.push(event(
                            TransitEventKind::ClosestApproach,
                            interval,
                            Some(gap.unsigned_abs() as u32),
                            speed(interval)?,
                        )?);
                    }
                }
            }
        }
    }
    Ok(events)
}

/// Events in time order, then by point, aspect and kind.
pub fn sort(events: &mut [TransitEvent]) {
    events.sort_by(|a, b| {
        (
            a.earliest_unix_milliseconds,
            &a.transiting,
            &a.natal,
            &a.aspect,
            a.target_microdegrees,
            a.kind,
        )
            .cmp(&(
                b.earliest_unix_milliseconds,
                &b.transiting,
                &b.natal,
                &b.aspect,
                b.target_microdegrees,
                b.kind,
            ))
    });
}
