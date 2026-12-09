// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

//! When one longitude source reaches another plus a fixed offset.
//!
//! A crossing is a root of `g(t) = lambda_S(t) - lambda_T(t) - offset`,
//! followed continuously across samples exactly as the conjunction search
//! follows its relative longitude. A closest approach is a root of the
//! central difference of `g`: the two sources stop closing on the offset and
//! turn back. Together they cover exact passes and passes that turn back
//! before becoming exact.
//!
//! Limits, as for the other searches: consecutive samples must move `g` by
//! less than half a turn, which [`MAX_EVENT_STEP_DAYS`](super::MAX_EVENT_STEP_DAYS)
//! keeps true for the ten chart bodies; a faster source needs a smaller step.
//! A tangent root with no sign change is not a crossing and is found only as
//! a closest approach. An empty result means only that no sampled bracket was
//! found. A source and target that always coincide report a crossing at
//! every sample.

use std::fmt;

use super::{
    EventInterval, LongitudeMotion, MAX_STATION_VELOCITY_SPAN_DAYS, SearchWindow,
    crossed_conjunction, motion, reverses_motion, signed_angle, unwrap_near,
};
use foundation::{Angle, JulianDate, Longitude, Model, TerrestrialTime};
use longitude::LongitudeSource;

/// The sampled crossing and closest-approach search of this module.
pub const LONGITUDE_CROSSING_SEARCH: Model = Model::new(
    "sampled longitude-difference crossing and closest approach",
    "1",
);

/// Which way `lambda_S - lambda_T - offset` passed through zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossingDirection {
    Increasing,
    Decreasing,
}

/// The two sources' longitudes and models at an event's midpoint.
#[derive(Clone, Debug, PartialEq)]
pub struct LongitudePair {
    source: Longitude,
    target: Longitude,
    source_model: Model,
    target_model: Model,
    source_snapshot: Option<String>,
    target_snapshot: Option<String>,
}

impl LongitudePair {
    pub fn source(&self) -> Longitude {
        self.source
    }

    pub fn target(&self) -> Longitude {
        self.target
    }

    pub fn source_model(&self) -> Model {
        self.source_model
    }

    pub fn target_model(&self) -> Model {
        self.target_model
    }

    pub fn source_snapshot(&self) -> Option<&str> {
        self.source_snapshot.as_deref()
    }

    pub fn target_snapshot(&self) -> Option<&str> {
        self.target_snapshot.as_deref()
    }
}

/// One sampled, sign-changing pass of the source through target plus offset.
#[derive(Clone, Debug, PartialEq)]
pub struct LongitudeCrossing {
    interval: EventInterval,
    direction: CrossingDirection,
    offset: Angle,
    longitudes: LongitudePair,
}

impl LongitudeCrossing {
    pub fn interval(&self) -> EventInterval {
        self.interval
    }

    pub fn direction(&self) -> CrossingDirection {
        self.direction
    }

    pub fn offset(&self) -> Angle {
        self.offset
    }

    /// Both longitudes at the interval midpoint, with their models.
    pub fn longitudes(&self) -> &LongitudePair {
        &self.longitudes
    }
}

/// Numerical controls for a closest-approach search.
///
/// `derivative_span_days` is the full width of the central difference of
/// `g`. It is retained in each event because changing it can move the root
/// slightly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ApproachSearch {
    window: SearchWindow,
    derivative_span_days: f64,
}

impl ApproachSearch {
    /// # Errors
    ///
    /// A span that is not finite, not positive, or over one TT day.
    pub fn new(
        window: SearchWindow,
        derivative_span_days: f64,
    ) -> Result<Self, ApproachSearchError> {
        if !derivative_span_days.is_finite() {
            return Err(ApproachSearchError::SpanNotFinite);
        }
        if derivative_span_days <= 0.0 {
            return Err(ApproachSearchError::SpanNotPositive);
        }
        if derivative_span_days > MAX_STATION_VELOCITY_SPAN_DAYS {
            return Err(ApproachSearchError::SpanTooLarge);
        }
        Ok(Self {
            window,
            derivative_span_days,
        })
    }

    pub fn window(self) -> SearchWindow {
        self.window
    }

    pub fn derivative_span_days(self) -> f64 {
        self.derivative_span_days
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApproachSearchError {
    SpanNotFinite,
    SpanNotPositive,
    SpanTooLarge,
}

impl fmt::Display for ApproachSearchError {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str(match *self {
            ApproachSearchError::SpanNotFinite => "approach derivative span must be finite",
            ApproachSearchError::SpanNotPositive => "approach derivative span must be positive",
            ApproachSearchError::SpanTooLarge => "approach derivative span exceeds one TT day",
        })
    }
}

impl ::std::error::Error for ApproachSearchError {}

/// A turn of `g`: the sources stop closing on, or opening from, the offset.
#[derive(Clone, Debug, PartialEq)]
pub struct LongitudeApproach {
    interval: EventInterval,
    offset: Angle,
    remaining: Angle,
    motion_before: LongitudeMotion,
    motion_after: LongitudeMotion,
    derivative_span_days: f64,
    longitudes: LongitudePair,
}

impl LongitudeApproach {
    pub fn interval(&self) -> EventInterval {
        self.interval
    }

    pub fn offset(&self) -> Angle {
        self.offset
    }

    /// `g` at the interval midpoint, wrapped to half a turn either way.
    pub fn remaining(&self) -> Angle {
        self.remaining
    }

    /// Direction of `g`'s change before the turn.
    pub fn motion_before(&self) -> LongitudeMotion {
        self.motion_before
    }

    pub fn motion_after(&self) -> LongitudeMotion {
        self.motion_after
    }

    pub fn derivative_span_days(&self) -> f64 {
        self.derivative_span_days
    }

    pub fn longitudes(&self) -> &LongitudePair {
        &self.longitudes
    }
}

/// A source or target refused an epoch the search needed.
#[derive(Debug)]
pub enum CrossingError<S, T> {
    Source {
        epoch: JulianDate<TerrestrialTime>,
        source: S,
    },
    Target {
        epoch: JulianDate<TerrestrialTime>,
        source: T,
    },
}

impl<S: fmt::Display, T: fmt::Display> fmt::Display for CrossingError<S, T> {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            CrossingError::Source { epoch, ref source } => write!(
                formatter,
                "the source longitude failed at TT JD {}: {}",
                epoch.day(),
                source
            ),
            CrossingError::Target { epoch, ref source } => write!(
                formatter,
                "the target longitude failed at TT JD {}: {}",
                epoch.day(),
                source
            ),
        }
    }
}

impl<S, T> ::std::error::Error for CrossingError<S, T>
where
    S: ::std::error::Error + 'static,
    T: ::std::error::Error + 'static,
{
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match *self {
            CrossingError::Source { ref source, .. } => Some(source),
            CrossingError::Target { ref source, .. } => Some(source),
        }
    }
}

type SearchResult<V, S, T> =
    Result<V, CrossingError<<S as LongitudeSource>::Error, <T as LongitudeSource>::Error>>;

/// Every sampled time in the window when `lambda_S - lambda_T` passes `offset`.
///
/// The interval width is bounded by `window.tolerance_days()`.
///
/// # Errors
///
/// The first source or target failure at any sampled or bisected epoch.
pub fn longitude_crossings<S, T>(
    source: &S,
    target: &T,
    offset: Angle,
    window: SearchWindow,
) -> SearchResult<Vec<LongitudeCrossing>, S, T>
where
    S: LongitudeSource,
    T: LongitudeSource,
{
    let mut events: Vec<LongitudeCrossing> = Vec::new();
    let mut left_epoch = window.start;
    let mut left_raw = difference(source, target, offset, left_epoch)?;
    let mut left_continuous = left_raw;
    while left_epoch.day() < window.end.day() {
        let right_epoch = next_sample(left_epoch, window);
        let right_raw = difference(source, target, offset, right_epoch)?;
        let right_continuous = left_continuous + signed_angle(right_raw - left_raw);
        if let Some(goal) = crossed_conjunction(left_continuous, right_continuous) {
            let interval = refine_difference(
                source,
                target,
                offset,
                (left_epoch, left_continuous - goal),
                (right_epoch, right_continuous - goal),
                goal,
                window.tolerance_days,
            )?;
            if !overlaps_last(events.last().map(|event| event.interval), interval) {
                events.push(LongitudeCrossing {
                    interval,
                    direction: if right_continuous < left_continuous {
                        CrossingDirection::Decreasing
                    } else {
                        CrossingDirection::Increasing
                    },
                    offset,
                    longitudes: pair(source, target, interval.midpoint())?,
                });
            }
        }
        left_epoch = right_epoch;
        left_raw = right_raw;
        left_continuous = right_continuous;
    }
    Ok(events)
}

/// Every sampled turn of `lambda_S - lambda_T - offset` in the search window.
///
/// Requests extend half the derivative span beyond each evaluated epoch, and
/// any resulting failure is returned. Every turn is reported with its
/// remaining angle; the caller decides which are close enough to matter.
///
/// # Errors
///
/// The first source or target failure at any sampled or bisected epoch.
///
/// # Panics
///
/// Never: the remaining angle is a wrapped difference of finite longitudes.
pub fn longitude_closest_approaches<S, T>(
    source: &S,
    target: &T,
    offset: Angle,
    search: ApproachSearch,
) -> SearchResult<Vec<LongitudeApproach>, S, T>
where
    S: LongitudeSource,
    T: LongitudeSource,
{
    let window = search.window;
    let span = search.derivative_span_days;
    let nudge = window.step_days / 1_048_576.0;
    let mut events: Vec<LongitudeApproach> = Vec::new();
    let mut left_epoch = window.start;
    let mut left_rate = sampled_rate(source, target, left_epoch, span, nudge)?;
    while left_epoch.day() < window.end.day() {
        let right_epoch = next_sample(left_epoch, window);
        let right_rate = sampled_rate(source, target, right_epoch, span, nudge)?;
        if reverses_motion(left_rate, right_rate) {
            let interval = refine_rate(
                source,
                target,
                (left_epoch, left_rate),
                (right_epoch, right_rate),
                span,
                window.tolerance_days,
            )?;
            if !overlaps_last(events.last().map(|event| event.interval), interval) {
                let midpoint = interval.midpoint();
                events.push(LongitudeApproach {
                    interval,
                    offset,
                    remaining: Angle::from_radians(difference(source, target, offset, midpoint)?)
                        .expect("a wrapped finite difference is finite"),
                    motion_before: motion(left_rate),
                    motion_after: motion(right_rate),
                    derivative_span_days: span,
                    longitudes: pair(source, target, midpoint)?,
                });
            }
        }
        left_epoch = right_epoch;
        left_rate = right_rate;
    }
    Ok(events)
}

fn next_sample(
    left: JulianDate<TerrestrialTime>,
    window: SearchWindow,
) -> JulianDate<TerrestrialTime> {
    JulianDate::from_julian_day((left.day() + window.step_days).min(window.end.day()))
        .expect("a bounded step between finite epochs remains finite")
}

fn overlaps_last(last: Option<EventInterval>, interval: EventInterval) -> bool {
    last.map(|previous| previous.end().day() >= interval.start().day())
        .unwrap_or(false)
}

fn refine_difference<S, T>(
    source: &S,
    target: &T,
    offset: Angle,
    (mut left_epoch, mut left_value): (JulianDate<TerrestrialTime>, f64),
    (mut right_epoch, mut right_value): (JulianDate<TerrestrialTime>, f64),
    goal: f64,
    tolerance_days: f64,
) -> SearchResult<EventInterval, S, T>
where
    S: LongitudeSource,
    T: LongitudeSource,
{
    while right_epoch.day() - left_epoch.day() > tolerance_days {
        let midpoint = JulianDate::from_julian_day((left_epoch.day() + right_epoch.day()) / 2.0)
            .expect("a finite bracket has a finite midpoint");
        let raw = difference(source, target, offset, midpoint)?;
        let middle_value = unwrap_near(raw, goal) - goal;
        if left_value == 0.0 {
            right_epoch = left_epoch;
            break;
        } else if right_value == 0.0 {
            left_epoch = right_epoch;
            break;
        } else if left_value.signum() == middle_value.signum() {
            left_epoch = midpoint;
            left_value = middle_value;
        } else {
            right_epoch = midpoint;
            right_value = middle_value;
        }
    }
    Ok(EventInterval {
        start: left_epoch,
        end: right_epoch,
    })
}

fn refine_rate<S, T>(
    source: &S,
    target: &T,
    (mut left_epoch, mut left_rate): (JulianDate<TerrestrialTime>, f64),
    (mut right_epoch, mut right_rate): (JulianDate<TerrestrialTime>, f64),
    span: f64,
    tolerance_days: f64,
) -> SearchResult<EventInterval, S, T>
where
    S: LongitudeSource,
    T: LongitudeSource,
{
    while right_epoch.day() - left_epoch.day() > tolerance_days {
        let midpoint = JulianDate::from_julian_day((left_epoch.day() + right_epoch.day()) / 2.0)
            .expect("a finite bracket has a finite midpoint");
        let middle_rate = rate(source, target, midpoint, span)?;
        if left_rate == 0.0 {
            right_epoch = left_epoch;
            break;
        } else if right_rate == 0.0 {
            left_epoch = right_epoch;
            break;
        } else if left_rate.signum() == middle_rate.signum() {
            left_epoch = midpoint;
            left_rate = middle_rate;
        } else {
            right_epoch = midpoint;
            right_rate = middle_rate;
        }
    }
    Ok(EventInterval {
        start: left_epoch,
        end: right_epoch,
    })
}

/// `g` wrapped to half a turn either way, in radians.
fn difference<S, T>(
    source: &S,
    target: &T,
    offset: Angle,
    epoch: JulianDate<TerrestrialTime>,
) -> SearchResult<f64, S, T>
where
    S: LongitudeSource,
    T: LongitudeSource,
{
    let (source_longitude, target_longitude) = longitudes(source, target, epoch)?;
    Ok(signed_angle(
        source_longitude.radians() - target_longitude.radians() - offset.radians(),
    ))
}

/// Change of `g` per TT day across a central difference of `span` days.
fn rate<S, T>(
    source: &S,
    target: &T,
    epoch: JulianDate<TerrestrialTime>,
    span: f64,
) -> SearchResult<f64, S, T>
where
    S: LongitudeSource,
    T: LongitudeSource,
{
    let zero = Angle::from_radians(0.0).expect("zero is finite");
    let before = epoch
        .offset_days(-span / 2.0)
        .expect("finite sample offset");
    let after = epoch.offset_days(span / 2.0).expect("finite sample offset");
    let before_value = difference(source, target, zero, before)?;
    let after_value = difference(source, target, zero, after)?;
    Ok(signed_angle(after_value - before_value) / span)
}

fn sampled_rate<S, T>(
    source: &S,
    target: &T,
    epoch: JulianDate<TerrestrialTime>,
    span: f64,
    nudge: f64,
) -> SearchResult<f64, S, T>
where
    S: LongitudeSource,
    T: LongitudeSource,
{
    let value = rate(source, target, epoch, span)?;
    if value != 0.0 {
        return Ok(value);
    }
    let just_after = epoch.offset_days(nudge).expect("finite sample nudge");
    rate(source, target, just_after, span)
}

fn longitudes<S, T>(
    source: &S,
    target: &T,
    epoch: JulianDate<TerrestrialTime>,
) -> SearchResult<(Longitude, Longitude), S, T>
where
    S: LongitudeSource,
    T: LongitudeSource,
{
    let source_longitude = source
        .longitude(epoch)
        .map_err(|source| CrossingError::Source { epoch, source })?;
    let target_longitude = target
        .longitude(epoch)
        .map_err(|source| CrossingError::Target { epoch, source })?;
    Ok((source_longitude, target_longitude))
}

fn pair<S, T>(
    source: &S,
    target: &T,
    epoch: JulianDate<TerrestrialTime>,
) -> SearchResult<LongitudePair, S, T>
where
    S: LongitudeSource,
    T: LongitudeSource,
{
    let (source_longitude, target_longitude) = longitudes(source, target, epoch)?;
    Ok(LongitudePair {
        source: source_longitude,
        target: target_longitude,
        source_model: source.model(),
        target_model: target.model(),
        source_snapshot: source.data_snapshot().map(str::to_owned),
        target_snapshot: target.data_snapshot().map(str::to_owned),
    })
}
