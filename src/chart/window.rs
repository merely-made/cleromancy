// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! A chart over the span an inexact birth time allows: each body at both
//! ends, every sign change inside with the interval that holds it, and
//! whether a station falls inside. Houses and angles need an instant, so a
//! window has none.

use serde::{Deserialize, Serialize};
use turquet::{
    events::{CrossingDirection, SearchWindow, longitude_crossings},
    foundation::{Angle, JulianDate, Longitude, TerrestrialTime},
    longitude::{FixedLongitude, LongitudeSource},
    timescale,
};

use super::zodiac::InZodiac;
use super::{
    ExactChart, HouseReceiptV2, OmittedPoint, PointPosition, TimeScaleReceipt, ZodiacReceipt,
};
use crate::ZodiacSign;
use crate::aspects_v2::AspectPoint;
use crate::aspects_v2::window::WINDOW_SAMPLE_SECONDS;
use crate::chart_settings::ChartSettings;
use crate::civil_time::ResolvedInstant;
use crate::civil_time::window::TimeWindow;
use crate::natal_houses::HouseOutcome;

/// What a window never has.
pub const WINDOW_UNAVAILABLE: [&str; 3] = ["houses", "ascendant", "midheaven"];
pub const SIGN_CHANGE_SEARCH: &str = "Turquet sampled longitude crossings of each sign boundary: one-hour samples, intervals of at most one second; stations from sampled speed, six-hour samples";
const STEP_DAYS: f64 = 1.0 / 24.0;
const TOLERANCE_DAYS: f64 = 1.0 / 86_400.0;
const STATION_STEP_DAYS: f64 = 0.25;
const STATION_SPAN_DAYS: f64 = 1.0 / 24.0;
const SIGN_DEGREES: f64 = 30.0;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowChart {
    pub window: TimeWindow,
    pub scales_at_start: TimeScaleReceipt,
    pub zodiac: ZodiacReceipt,
    /// The zodiac at the window's end, which a sidereal shift needs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zodiac_at_end: Option<ZodiacReceipt>,
    pub search: String,
    /// Sorted by id.
    pub points: Vec<WindowedPoint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub omitted: Vec<OmittedPoint>,
    pub unavailable: Vec<String>,
    /// The stated time of an approximate birth, when the settings ask for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stated: Option<Box<StatedTime>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowedPoint {
    pub id: String,
    pub at_start: PointPosition,
    pub at_end: PointPosition,
    /// In time order; empty when the sign is certain.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sign_changes: Vec<SignChange>,
    pub station_inside: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SignChange {
    pub from: ZodiacSign,
    pub to: ZodiacSign,
    pub earliest_unix_milliseconds: i64,
    pub latest_unix_milliseconds: i64,
}

/// An approximate time read as stated, beside its window, never instead of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatedTime {
    pub uncertainty_seconds: u32,
    pub chart: ExactChart,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub angles_at_start: Option<Angles>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub angles_at_end: Option<Angles>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Angles {
    pub ascendant_microdegrees: u32,
    pub midheaven_microdegrees: u32,
}

impl WindowedPoint {
    /// The one sign the point holds throughout, when it does.
    pub fn certain_sign(&self) -> Option<ZodiacSign> {
        (self.sign_changes.is_empty() && self.at_start.sign == self.at_end.sign)
            .then_some(self.at_start.sign)
    }
}

impl Angles {
    pub(super) fn of(houses: &HouseReceiptV2) -> Option<Self> {
        match &houses.outcome {
            HouseOutcome::Calculated {
                ascendant_microdegrees,
                midheaven_microdegrees,
                ..
            } => Some(Self {
                ascendant_microdegrees: *ascendant_microdegrees,
                midheaven_microdegrees: *midheaven_microdegrees,
            }),
            HouseOutcome::Unavailable { .. } => None,
        }
    }
}

/// The bodies over a window that lies in the charted range.
pub(super) fn build(window: &TimeWindow, settings: &ChartSettings) -> Result<WindowChart, String> {
    let start =
        timescale::scales_at(window.start.unix_milliseconds, None).map_err(|e| e.to_string())?;
    let end =
        timescale::scales_at(window.end.unix_milliseconds, None).map_err(|e| e.to_string())?;
    let (mut at_start, mut omitted) = super::bodies(start.tt(), &settings.points.bodies);
    let (mut at_end, mut omitted_end) = super::bodies(end.tt(), &settings.points.bodies);
    for (tt, positions, missed) in [
        (start.tt(), &mut at_start, &mut omitted),
        (end.tt(), &mut at_end, &mut omitted_end),
    ] {
        let (lunar, lunar_omitted) = super::points::lunar(tt, &settings.points);
        positions.extend(lunar);
        missed.extend(lunar_omitted);
    }
    at_start.sort_by(|a, b| a.id.cmp(&b.id));
    let zodiac = super::zodiac::receipt(&settings.zodiac, start.tt())?;
    let zodiac_at_end = super::zodiac::receipt(&settings.zodiac, end.tt())?;
    super::zodiac::place_points(&zodiac, &mut at_start);
    super::zodiac::place_points(&zodiac_at_end, &mut at_end);
    let tracked = super::points::requested(&settings.points);
    for missing in omitted_end {
        if !omitted.iter().any(|o| o.id == missing.id) {
            omitted.push(missing);
        }
    }
    omitted.sort_by(|a, b| a.id.cmp(&b.id));
    let mut points = Vec::new();
    for first in at_start {
        if omitted.iter().any(|o| o.id == first.id) {
            continue;
        }
        let last = at_end
            .iter()
            .find(|p| p.id == first.id)
            .cloned()
            .ok_or("A body is missing at the window's end")?;
        let span = (start.tt(), end.tt());
        let (changes, station) = match tracked.iter().find(|(id, _)| *id == first.id) {
            Some((_, point)) => (
                sign_changes(&InZodiac::new(point, &settings.zodiac)?, span, window)?,
                lunar_station(*point, span)?,
            ),
            None => {
                let body = super::bodies::ChartBody::of(&first.id)
                    .ok_or_else(|| format!("{} is not a chart body", first.id))?;
                (
                    sign_changes(
                        &InZodiac::new(&body.source(), &settings.zodiac)?,
                        span,
                        window,
                    )?,
                    station_inside(body, span)?,
                )
            },
        };
        points.push(WindowedPoint {
            sign_changes: changes,
            station_inside: station,
            id: first.id.clone(),
            at_start: first,
            at_end: last,
        });
    }
    Ok(WindowChart {
        window: window.clone(),
        scales_at_start: super::TimeScaleReceipt {
            model: super::model_label(start.model()),
            tt_minus_ut_microseconds: (start.tt_minus_ut().seconds() * 1e6).round() as i64,
            ut1_minus_utc_microseconds: 0,
            ut1_basis: super::ut1_basis(&start, None),
            polar_motion: None,
        },
        zodiac_at_end: (zodiac_at_end != zodiac).then_some(zodiac_at_end),
        zodiac,
        search: SIGN_CHANGE_SEARCH.into(),
        points,
        omitted,
        unavailable: unavailable(settings),
        stated: None,
    })
}

/// What a window cannot have, the requested points needing an ascendant included.
fn unavailable(settings: &ChartSettings) -> Vec<String> {
    let mut out: Vec<String> = WINDOW_UNAVAILABLE.iter().map(|s| s.to_string()).collect();
    if settings.points.angles_as_points {
        out.extend(["descendant", "imum_coeli"].map(String::from));
    }
    if settings.points.fortune != crate::chart_settings::FortuneChoice::Off {
        out.push(super::points::FORTUNE.into());
    }
    out
}

/// A lunar point stations when its sampled speed changes sign.
fn lunar_station(
    point: super::points::Tracked,
    (start, end): (JulianDate<TerrestrialTime>, JulianDate<TerrestrialTime>),
) -> Result<bool, String> {
    let mut signs = Vec::new();
    let mut day = start.day();
    loop {
        let at = JulianDate::from_julian_day(day.min(end.day())).map_err(|e| format!("{e:?}"))?;
        signs.push(
            super::points::speed(point, at)
                .map_err(|e| e.to_string())?
                .signum(),
        );
        if day >= end.day() {
            break;
        }
        day += STATION_STEP_DAYS;
    }
    Ok(signs.windows(2).any(|pair| pair[0] != pair[1]))
}

/// Sample the body hourly, then run the crossing search on each sign
/// boundary the samples pass.
fn sign_changes<S>(
    source: &S,
    (start, end): (JulianDate<TerrestrialTime>, JulianDate<TerrestrialTime>),
    window: &TimeWindow,
) -> Result<Vec<SignChange>, String>
where
    S: LongitudeSource,
    S::Error: std::fmt::Display,
{
    let search =
        SearchWindow::new(start, end, STEP_DAYS, TOLERANCE_DAYS).map_err(|e| e.to_string())?;
    let degrees = |epoch| -> Result<f64, String> {
        Ok(source
            .longitude(epoch)
            .map_err(|e| e.to_string())?
            .degrees())
    };
    let mut boundaries = Vec::new();
    let mut left = start;
    let mut left_degrees = degrees(left)?;
    let mut continuous = left_degrees;
    while left.day() < end.day() {
        let right = JulianDate::from_julian_day((left.day() + STEP_DAYS).min(end.day()))
            .map_err(|e| format!("{e:?}"))?;
        let right_degrees = degrees(right)?;
        let mut step = right_degrees - left_degrees;
        if step > 180.0 {
            step -= 360.0;
        } else if step < -180.0 {
            step += 360.0;
        }
        let next = continuous + step;
        let (low, high) = (continuous.min(next), continuous.max(next));
        let mut boundary = (low / SIGN_DEGREES).floor() + 1.0;
        while boundary * SIGN_DEGREES <= high {
            let index = (boundary as i64).rem_euclid(12) as u8;
            if !boundaries.contains(&index) {
                boundaries.push(index);
            }
            boundary += 1.0;
        }
        (left, left_degrees, continuous) = (right, right_degrees, next);
    }
    let zero = FixedLongitude::new(Longitude::from_degrees(0.0).map_err(|e| format!("{e:?}"))?);
    let mut changes = Vec::new();
    for index in boundaries {
        let offset =
            Angle::from_degrees(f64::from(index) * SIGN_DEGREES).map_err(|e| format!("{e:?}"))?;
        let crossings =
            longitude_crossings(source, &zero, offset, search).map_err(|e| e.to_string())?;
        for crossing in crossings {
            let (below, above) = (sign((index + 11) % 12), sign(index));
            let (from, to) = match crossing.direction() {
                CrossingDirection::Increasing => (below, above),
                CrossingDirection::Decreasing => (above, below),
            };
            changes.push(SignChange {
                from,
                to,
                earliest_unix_milliseconds: unix_at(
                    crossing.interval().start(),
                    start,
                    window,
                    false,
                )?,
                latest_unix_milliseconds: unix_at(crossing.interval().end(), start, window, true)?,
            });
        }
    }
    changes.sort_by_key(|c| (c.earliest_unix_milliseconds, c.latest_unix_milliseconds));
    Ok(changes)
}

fn station_inside(
    body: super::bodies::ChartBody,
    (start, end): (JulianDate<TerrestrialTime>, JulianDate<TerrestrialTime>),
) -> Result<bool, String> {
    if !body.stations_ever() {
        return Ok(false);
    }
    let window = SearchWindow::new(
        start,
        end,
        STATION_STEP_DAYS.min(end.day() - start.day()),
        TOLERANCE_DAYS,
    )
    .map_err(|e| e.to_string())?;
    Ok(!body.stations(window, STATION_SPAN_DAYS)?.is_empty())
}

fn sign(index: u8) -> ZodiacSign {
    super::sign_of(u32::from(index) * 30_000_000)
}

/// The Unix millisecond of a TT epoch inside the window; rounded outward.
fn unix_at(
    epoch: JulianDate<TerrestrialTime>,
    start_tt: JulianDate<TerrestrialTime>,
    window: &TimeWindow,
    up: bool,
) -> Result<i64, String> {
    super::unix_from_tt(epoch, start_tt, window.start.unix_milliseconds, up)
}

/// The angles at an instant, when houses are chosen and a place recorded.
pub(super) fn angles_at(
    instant: &ResolvedInstant,
    place: Option<super::ChartPlace>,
    settings: &ChartSettings,
) -> Result<Option<Angles>, String> {
    let scales =
        timescale::scales_at(instant.unix_milliseconds, None).map_err(|e| e.to_string())?;
    let mut houses = super::houses::calculate(
        &settings.houses,
        place,
        super::houses::Rotation::Modelled {
            tt: scales.tt(),
            ut1: scales.ut1(),
        },
        super::ut1_basis(&scales, None),
    )?;
    let zodiac = super::zodiac::receipt(&settings.zodiac, scales.tt())?;
    super::zodiac::place_houses(&zodiac, houses.used, &mut houses.outcome);
    Ok(Angles::of(&houses))
}

/// The chart's points at each hourly sample from the window's start and at
/// its end, for aspects over the window. Speeds are left out: no phase is
/// given over a window.
///
/// # Errors
///
/// An instant outside the time scale's range.
pub fn aspect_samples(
    chart: &WindowChart,
    settings: &ChartSettings,
) -> Result<Vec<Vec<AspectPoint>>, String> {
    let ids: Vec<String> = chart.points.iter().map(|point| point.id.clone()).collect();
    samples_between(
        chart.window.start.unix_milliseconds,
        chart.window.end.unix_milliseconds,
        &settings.points,
        &ids,
    )
}

/// The points named by `ids` at each hourly sample from `start` and at
/// `end`, as [`aspect_samples`] takes them.
///
/// # Errors
///
/// An instant outside the time scale's range.
pub fn samples_between(
    start: i64,
    end: i64,
    points: &crate::chart_settings::PointSettings,
    ids: &[String],
) -> Result<Vec<Vec<AspectPoint>>, String> {
    let step = i64::from(WINDOW_SAMPLE_SECONDS) * 1000;
    let mut instants: Vec<i64> = (0..)
        .map(|k| start + k * step)
        .take_while(|instant| *instant < end)
        .collect();
    instants.push(end);
    instants
        .into_iter()
        .map(|instant| {
            let tt = timescale::scales_at(instant, None)
                .map_err(|e| e.to_string())?
                .tt();
            let (mut positions, _) = super::bodies(tt, &points.bodies);
            positions.extend(super::points::lunar(tt, points).0);
            Ok(positions
                .into_iter()
                .filter(|position| ids.contains(&position.id))
                .map(|position| AspectPoint {
                    id: position.id,
                    longitude_microdegrees: position.longitude_microdegrees,
                    declination_microdegrees: position.declination_microdegrees,
                    speed_microdegrees_per_day: None,
                })
                .collect())
        })
        .collect()
}
