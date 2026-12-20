use std::fmt;

use super::{
    EventInterval, LongitudeMotion, MAX_STATION_VELOCITY_SPAN_DAYS, SearchWindow,
    crossed_conjunction, motion, reverses_motion, signed_angle,
};
use foundation::{Angle, JulianDate, Longitude, Model, TerrestrialTime};
use longitude::LongitudeSource;

mod refine;
use self::refine::{refine_difference, refine_rate, refine_secant};

pub const LONGITUDE_CROSSING_SEARCH: Model = Model::new(
    "sampled longitude-difference crossing and closest approach",
    "1",
);

pub const LONGITUDE_CROSSING_SECANT_SEARCH: Model = Model::new(
    "sampled longitude-difference crossing by bracketed secant, and closest approach",
    "1",
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossingDirection {
    Increasing,
    Decreasing,
}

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrossingRefinement {
    Bisection,
    BracketedSecant,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LongitudeCrossing {
    interval: EventInterval,
    direction: CrossingDirection,
    offset: Angle,
    rate: f64,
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

    pub fn longitudes(&self) -> &LongitudePair {
        &self.longitudes
    }

    pub fn rate_degrees_per_day(&self) -> f64 {
        self.rate.to_degrees()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ApproachSearch {
    window: SearchWindow,
    derivative_span_days: f64,
}

impl ApproachSearch {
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

    pub fn remaining(&self) -> Angle {
        self.remaining
    }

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
    longitude_crossings_with(
        source,
        target,
        offset,
        window,
        CrossingRefinement::Bisection,
    )
}

pub fn longitude_crossings_with<S, T>(
    source: &S,
    target: &T,
    offset: Angle,
    window: SearchWindow,
    refinement: CrossingRefinement,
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
            let refine = match refinement {
                CrossingRefinement::Bisection => refine_difference,
                CrossingRefinement::BracketedSecant => refine_secant,
            };
            let (interval, rate) = refine(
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
                    rate,
                    longitudes: pair(
                        source,
                        target,
                        match refinement {
                            CrossingRefinement::Bisection => interval.midpoint(),
                            CrossingRefinement::BracketedSecant => interval.start(),
                        },
                    )?,
                });
            }
        }
        left_epoch = right_epoch;
        left_raw = right_raw;
        left_continuous = right_continuous;
    }
    Ok(events)
}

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
