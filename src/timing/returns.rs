// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Solar and lunar returns: when the Sun or the Moon comes back to its natal
//! degree, and the chart at that instant. The natal degree is recomputed at
//! full precision from the birth instant, never read from the rounded
//! stored chart. A precession-corrected return follows a degree held fixed
//! against the stars, so its target moves forward by the general precession
//! accumulated since birth. Validation recomputes the facts from the inputs.

use std::convert::Infallible;

use serde::{Deserialize, Serialize};
use turquet::ayanamsa::{IAU2006_GENERAL_PRECESSION, precession_between};
use turquet::events::{
    CrossingDirection, CrossingRefinement, SearchWindow, longitude_crossings_with,
};
use turquet::foundation::{JulianDate, Longitude, Model, TerrestrialTime};
use turquet::longitude::{FixedLongitude, LongitudeSource};
use turquet::timescale;

use super::sources::{MovingPoint, work_per_evaluation};
use super::transits::TransitPlace;
use super::{
    NatalBirth, NatalReference, NatalWindow, TimingRecord, identity, sealed, utc_instant,
    within_work_limit,
};
use crate::chart::{self, ChartOutcome, ChartPlace, ChartReceipt};
use crate::chart_settings::ChartSettings;
use crate::civil_time::{END_CHART_UNIX_MILLISECONDS, FIRST_CHART_UNIX_MILLISECONDS};
use crate::recompute::verified_once;

pub const RETURNS_FACET: &str = "cleromancy.return/v1";
pub const RETURNS_METHOD: &str = "Turquet sampled longitude crossing of the natal degree, increasing only, narrowed by bracketed secant; the natal degree recomputed from the birth instant; the return at the midpoint of the final interval";
/// Turquet's measured worst apparent-position residual against the DE440s
/// cohort, 1885 to 2099 (`turquet::apparent`).
pub const POSITION_ACCURACY_MICRODEGREES: u32 = 3_000;
const MICRO: f64 = 1e6;
const DAY_MILLISECONDS: f64 = 86_400_000.0;
type Epoch = JulianDate<TerrestrialTime>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReturnBody {
    Sun,
    Moon,
}

impl ReturnBody {
    pub fn id(self) -> &'static str {
        match self {
            Self::Sun => "sun",
            Self::Moon => "moon",
        }
    }

    /// A window that holds at least one return.
    fn window_days(self) -> f64 {
        match self {
            Self::Sun => 370.0,
            Self::Moon => 29.0,
        }
    }

    fn step_seconds(self) -> u32 {
        match self {
            Self::Sun => 21_600,
            Self::Moon => 3_600,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReturnTarget {
    /// The natal tropical degree.
    Tropical,
    /// The natal degree carried forward by the general precession since
    /// birth: a degree fixed against the stars.
    PrecessionCorrected,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReturnSearch {
    NextAfter,
    Nearest,
    PreviousBefore,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ReturnPlace {
    /// The birthplace, when the natal reading has one.
    Natal,
    Other {
        place: TransitPlace,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReturnSettings {
    pub body: ReturnBody,
    pub target: ReturnTarget,
    pub search: ReturnSearch,
    pub place: ReturnPlace,
    /// Width of the final interval, from a second to ten minutes.
    pub tolerance_seconds: u32,
    pub chart: ChartSettings,
}

impl ReturnSettings {
    /// The next tropical return at the birthplace, to the second.
    pub fn new(body: ReturnBody, chart: &ChartSettings) -> Self {
        Self {
            body,
            target: ReturnTarget::Tropical,
            search: ReturnSearch::NextAfter,
            place: ReturnPlace::Natal,
            tolerance_seconds: 1,
            chart: chart.clone(),
        }
    }

    /// # Errors
    ///
    /// Invalid chart settings or a tolerance out of range.
    pub fn validate(&self) -> Result<(), String> {
        self.chart.validate()?;
        if !(1..=600).contains(&self.tolerance_seconds) {
            return Err("A return tolerance runs from a second to ten minutes".into());
        }
        Ok(())
    }

    /// The searched span around a date, cut at the chart range.
    fn span(&self, around: i64) -> (i64, i64) {
        let width = (self.body.window_days() * DAY_MILLISECONDS) as i64;
        let (from, to) = match self.search {
            ReturnSearch::NextAfter => (around, around + width),
            ReturnSearch::PreviousBefore => (around - width, around),
            ReturnSearch::Nearest => (around - width / 2, around + width / 2),
        };
        (
            from.max(FIRST_CHART_UNIX_MILLISECONDS),
            to.min(END_CHART_UNIX_MILLISECONDS - 1),
        )
    }
}

/// How far the return time can be trusted.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReturnUncertainty {
    /// The width of the final search interval.
    pub interval_milliseconds: u32,
    /// The time the body takes to cover the position model's measured worst
    /// residual at its speed.
    pub model_seconds: u32,
    pub note: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ReturnOutcome {
    Found {
        natal_longitude_microdegrees: u32,
        /// Accumulated from birth to the return; precession-corrected only.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        precession_microdegrees: Option<i64>,
        earliest_unix_milliseconds: i64,
        latest_unix_milliseconds: i64,
        return_unix_milliseconds: i64,
        time_scale: String,
        /// Found from the stated time of an approximate birth.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        approximate: bool,
        uncertainty: ReturnUncertainty,
        chart: Box<ChartReceipt>,
    },
    /// A solar return over an unknown birth time: from the return to the
    /// Sun's degree at the window's start to the return to its degree at the
    /// end. No chart.
    Interval {
        natal_from_microdegrees: u32,
        natal_to_microdegrees: u32,
        earliest_unix_milliseconds: i64,
        latest_unix_milliseconds: i64,
        reason: String,
    },
    Unavailable {
        reason: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReturnFacts {
    pub method: String,
    pub outcome: ReturnOutcome,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReturnReading {
    pub schema: String,
    pub id: String,
    pub created_at_ms: u64,
    pub nonce: String,
    pub natal: NatalReference,
    pub settings: ReturnSettings,
    /// The date the search runs from, back from or around.
    pub around_unix_milliseconds: i64,
    pub facts: ReturnFacts,
}

impl ReturnReading {
    /// Compute and seal a return.
    ///
    /// # Errors
    ///
    /// Invalid settings, a date outside 1885 to 2098, or a search too large
    /// for one record.
    pub fn seal(
        natal: NatalReference,
        settings: ReturnSettings,
        around_unix_milliseconds: i64,
        created_at_ms: u64,
        nonce: String,
    ) -> Result<Self, String> {
        let (facts, work) = compute(&natal, &settings, around_unix_milliseconds)?;
        within_work_limit(work, true)?;
        let mut value = Self {
            schema: RETURNS_FACET.into(),
            id: String::new(),
            created_at_ms,
            nonce,
            natal,
            settings,
            around_unix_milliseconds,
            facts,
        };
        value.id = identity(&value);
        value.validate()?;
        Ok(value)
    }

    pub fn address(&self) -> String {
        TimingRecord::address(self)
    }

    /// Recomputes the facts once per process for each identity.
    ///
    /// # Errors
    ///
    /// A broken identity or any fact that differs from its recomputation.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != RETURNS_FACET || !sealed(&self.nonce, &self.id, self) {
            return Err("invalid return reading identity".into());
        }
        verified_once(&self.id, || {
            let (facts, work) =
                compute(&self.natal, &self.settings, self.around_unix_milliseconds)?;
            within_work_limit(work, false)?;
            if facts == self.facts {
                Ok(())
            } else {
                Err("Return facts differ from their inputs".into())
            }
        })
    }
}

impl TimingRecord for ReturnReading {
    const FACET: &'static str = RETURNS_FACET;
    const PATH: &'static str = "returns";
    const TITLE: &'static str = "Return";

    fn id(&self) -> &str {
        &self.id
    }

    fn created_at_ms(&self) -> u64 {
        self.created_at_ms
    }

    fn natal(&self) -> Vec<&NatalReference> {
        vec![&self.natal]
    }

    fn validate(&self) -> Result<(), String> {
        ReturnReading::validate(self)
    }
}

/// A natal degree carried forward by the general precession since birth.
struct Precessing {
    natal: f64,
    birth: Epoch,
}

impl LongitudeSource for Precessing {
    type Error = Infallible;

    fn model(&self) -> Model {
        IAU2006_GENERAL_PRECESSION
    }

    fn longitude(&self, epoch: Epoch) -> Result<Longitude, Infallible> {
        let degrees = self.natal + precession_between(self.birth, epoch).degrees();
        Ok(Longitude::from_degrees(degrees.rem_euclid(360.0)).expect("a finite degree"))
    }
}

fn tt(unix_milliseconds: i64) -> Result<Epoch, String> {
    Ok(timescale::scales_at(unix_milliseconds, None)
        .map_err(|e| e.to_string())?
        .tt())
}

fn micro(degrees: f64) -> u32 {
    ((degrees * MICRO).round() as i64).rem_euclid(360_000_000) as u32
}

/// Increasing crossings of the body over the target in a span, as TT
/// intervals.
fn crossings<T>(
    moving: &MovingPoint,
    target: &T,
    span: (i64, i64),
    settings: &ReturnSettings,
) -> Result<Vec<(Epoch, Epoch)>, String>
where
    T: LongitudeSource,
    T::Error: std::fmt::Display,
{
    let window = SearchWindow::new(
        tt(span.0)?,
        tt(span.1)?,
        f64::from(settings.body.step_seconds()) / 86_400.0,
        f64::from(settings.tolerance_seconds) / 86_400.0,
    )
    .map_err(|e| format!("{e:?}"))?;
    let zero = turquet::foundation::Angle::from_degrees(0.0).map_err(|e| format!("{e:?}"))?;
    Ok(longitude_crossings_with(
        moving,
        target,
        zero,
        window,
        CrossingRefinement::BracketedSecant,
    )
    .map_err(|e| e.to_string())?
    .into_iter()
    .filter(|crossing| crossing.direction() == CrossingDirection::Increasing)
    .map(|crossing| (crossing.interval().start(), crossing.interval().end()))
    .collect())
}

/// Increasing crossings of a natal degree, held or carried forward by the
/// precession since `birth`.
fn crossings_of(
    moving: &MovingPoint,
    (degrees, birth): (f64, Epoch),
    span: (i64, i64),
    settings: &ReturnSettings,
) -> Result<Vec<(Epoch, Epoch)>, String> {
    match settings.target {
        ReturnTarget::Tropical => {
            let fixed = FixedLongitude::new(
                Longitude::from_degrees(degrees).map_err(|e| format!("{e:?}"))?,
            );
            crossings(moving, &fixed, span, settings)
        },
        ReturnTarget::PrecessionCorrected => crossings(
            moving,
            &Precessing {
                natal: degrees,
                birth,
            },
            span,
            settings,
        ),
    }
}

/// The crossing the search asks for: the first after, the last before, or
/// the one nearest the date.
fn chosen(found: &[(Epoch, Epoch)], search: ReturnSearch, around: Epoch) -> Option<(Epoch, Epoch)> {
    match search {
        ReturnSearch::NextAfter => found.first().copied(),
        ReturnSearch::PreviousBefore => found.last().copied(),
        ReturnSearch::Nearest => found.iter().copied().min_by(|a, b| {
            let gap =
                |(from, to): (Epoch, Epoch)| ((from.day() + to.day()) / 2.0 - around.day()).abs();
            gap(*a).total_cmp(&gap(*b))
        }),
    }
}

/// The facts and the work they took.
fn compute(
    natal: &NatalReference,
    settings: &ReturnSettings,
    around: i64,
) -> Result<(ReturnFacts, u64), String> {
    natal.validate()?;
    settings.validate()?;
    if !utc_instant(around)?.in_chart_range() {
        return Err("Search for a return from a date from 1885 to 2098".into());
    }
    let moving = MovingPoint::new(settings.body.id())?;
    let span = settings.span(around);
    let outcome = match (&natal.birth, &natal.window) {
        (Some(birth), _) => found(birth, &moving, settings, (span, around))?,
        (None, Some(window)) => over_window(window, &moving, settings, (span, around))?,
        (None, None) => return Err("A return needs the natal birth time or its window".into()),
    };
    let work = moving.evaluations() * work_per_evaluation(settings.body.id());
    Ok((
        ReturnFacts {
            method: RETURNS_METHOD.into(),
            outcome,
        },
        work,
    ))
}

fn unavailable(settings: &ReturnSettings) -> ReturnOutcome {
    ReturnOutcome::Unavailable {
        reason: format!(
            "No {} return in that direction inside 1885 to 2098",
            if settings.body == ReturnBody::Sun {
                "solar"
            } else {
                "lunar"
            }
        ),
    }
}

fn found(
    birth: &NatalBirth,
    moving: &MovingPoint,
    settings: &ReturnSettings,
    (span, around): ((i64, i64), i64),
) -> Result<ReturnOutcome, String> {
    let birth_tt = tt(birth.unix_milliseconds)?;
    let natal_degrees = moving.longitude(birth_tt)?.degrees();
    let hits = crossings_of(moving, (natal_degrees, birth_tt), span, settings)?;
    let Some((from, to)) = chosen(&hits, settings.search, tt(around)?) else {
        return Ok(unavailable(settings));
    };
    let unix = |epoch, up| chart::unix_from_tt(epoch, birth_tt, birth.unix_milliseconds, up);
    let (earliest, latest) = (unix(from, false)?, unix(to, true)?);
    let middle = earliest + (latest - earliest) / 2;
    let place = match &settings.place {
        ReturnPlace::Natal => birth
            .latitude_microdegrees
            .zip(birth.longitude_microdegrees)
            .map(|(latitude, longitude)| ChartPlace {
                latitude_microdegrees: latitude,
                longitude_microdegrees: longitude,
            }),
        ReturnPlace::Other { place } => Some(ChartPlace {
            latitude_microdegrees: place.latitude_microdegrees,
            longitude_microdegrees: place.longitude_microdegrees,
        }),
    };
    let receipt = chart::exact(&utc_instant(middle)?, place, &settings.chart, None)?;
    if !matches!(receipt.outcome, ChartOutcome::Exact(_)) {
        return Ok(unavailable(settings));
    }
    let middle_tt =
        JulianDate::from_julian_day((from.day() + to.day()) / 2.0).map_err(|e| format!("{e:?}"))?;
    let speed = moving.speed(middle_tt)?.unsigned_abs().max(1) as f64;
    let scales = timescale::scales_at(earliest, None).map_err(|e| e.to_string())?;
    Ok(ReturnOutcome::Found {
        natal_longitude_microdegrees: micro(natal_degrees),
        precession_microdegrees: (settings.target == ReturnTarget::PrecessionCorrected)
            .then(|| (precession_between(birth_tt, middle_tt).degrees() * MICRO).round() as i64),
        earliest_unix_milliseconds: earliest,
        latest_unix_milliseconds: latest,
        return_unix_milliseconds: middle,
        time_scale: chart::model_label(scales.model()),
        approximate: birth.approximate,
        uncertainty: ReturnUncertainty {
            interval_milliseconds: u32::try_from(latest - earliest).unwrap_or(u32::MAX),
            model_seconds: (f64::from(POSITION_ACCURACY_MICRODEGREES) / speed * 86_400.0).ceil()
                as u32,
            note: "the ascendant moves about a degree every four minutes".into(),
        },
        chart: Box::new(receipt),
    })
}

/// A solar return over an unknown birth time spans the returns to the Sun's
/// degree at both ends of the birth window; the Moon's degree moves too far
/// in a day for a lunar return to mean anything.
fn over_window(
    window: &NatalWindow,
    moving: &MovingPoint,
    settings: &ReturnSettings,
    (span, around): ((i64, i64), i64),
) -> Result<ReturnOutcome, String> {
    let (start, end) = (
        tt(window.start_unix_milliseconds)?,
        tt(window.end_unix_milliseconds)?,
    );
    let from_degrees = moving.longitude(start)?.degrees();
    let to_degrees = moving.longitude(end)?.degrees();
    if settings.body == ReturnBody::Moon {
        return Ok(ReturnOutcome::Unavailable {
            reason: format!(
                "Without a birth time the Moon's natal degree spans {:.1} degrees, so a lunar return has no single time",
                (to_degrees - from_degrees).rem_euclid(360.0)
            ),
        });
    }
    let hits = crossings_of(moving, (from_degrees, start), span, settings)?;
    let Some((first, _)) = chosen(&hits, settings.search, tt(around)?) else {
        return Ok(unavailable(settings));
    };
    let unix = |epoch, up| chart::unix_from_tt(epoch, start, window.start_unix_milliseconds, up);
    let earliest = unix(first, false)?;
    // The Sun covers the window's degrees again within a few days.
    let after = (
        earliest,
        (earliest + (3.0 * DAY_MILLISECONDS) as i64).min(END_CHART_UNIX_MILLISECONDS - 1),
    );
    let Some(&(_, last)) = crossings_of(moving, (to_degrees, end), after, settings)?.first() else {
        return Ok(unavailable(settings));
    };
    Ok(ReturnOutcome::Interval {
        natal_from_microdegrees: micro(from_degrees),
        natal_to_microdegrees: micro(to_degrees),
        earliest_unix_milliseconds: earliest,
        latest_unix_milliseconds: unix(last, true)?,
        reason: "Without a birth time the Sun's natal degree spans about a degree, so the return spans about a day and has no chart".into(),
    })
}
