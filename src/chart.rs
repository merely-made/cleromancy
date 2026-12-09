// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Facts for one instant from Turquet's apparent pipeline: positions,
//! declination, motion and houses. Angles are stored as integer
//! microdegrees; signs, houses and aspects are read from the stored integers.

use serde::{Deserialize, Serialize};
use turquet::{
    apparent::{APPARENT_BODIES, ApparentSky},
    equatorial,
    foundation::{JulianDate, Model, TerrestrialTime},
    motion,
    timescale::{self, Scales, Ut1Basis},
};

use crate::ZodiacSign;
use crate::aspects_v2::AspectPoint;
use crate::chart_settings::{BODY_POINTS, ChartSettings, Zodiac};
use crate::civil_time::ResolvedInstant;
use crate::natal_cap::{MotionClass, OrientationSnapshot};

mod houses;
mod observed;
pub mod points;
pub mod window;
pub use houses::{HOUSE_MEMBERSHIP, HouseReceiptV2, house_of};

pub const CHART_SCHEMA: &str = "cleromancy.chart/v1";
pub const CHART_METHOD: &str = "cleromancy.chart/turquet-apparent-geocentric/v1";
pub const SUPPLIER: &str = "Turquet 0.18.0@8da4ff98cae2ccbb35579bcdd86688f202f0673d";
pub const POINT_FRAME: &str = "geocentric apparent, true ecliptic and equinox of date";
pub const TROPICAL_MODEL: &str = "tropical: longitude from the true equinox of date";
pub const BEFORE_UTC: &str =
    "UT1 taken as civil universal time; no leap-second UTC existed; no polar-motion correction";
/// A rate at or under this many microdegrees per TT day is near a station.
pub const NEAR_STATION_MICRODEGREES_PER_DAY: i64 = 1_000;
const FULL_CIRCLE: u32 = 360_000_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChartReceipt {
    pub schema: String,
    pub method: String,
    pub supplier: String,
    pub outcome: ChartOutcome,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ChartOutcome {
    Exact(ExactChart),
    /// An unknown or approximate birth time: the span it allows, never an
    /// instant chosen inside it.
    Window(window::WindowChart),
    Unavailable {
        reason: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExactChart {
    pub instant: ResolvedInstant,
    pub scales: TimeScaleReceipt,
    pub zodiac: ZodiacReceipt,
    /// Sorted by id.
    pub points: Vec<PointPosition>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub omitted: Vec<OmittedPoint>,
    pub houses: HouseReceiptV2,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeScaleReceipt {
    pub model: String,
    pub tt_minus_ut_microseconds: i64,
    pub ut1_minus_utc_microseconds: i64,
    pub ut1_basis: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub polar_motion: Option<PolarMotion>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PolarMotion {
    pub x_microarcseconds: i64,
    pub y_microarcseconds: i64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ZodiacReceipt {
    pub zodiac: Zodiac,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ayanamsa_microdegrees: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nutation_in_longitude_microdegrees: Option<i32>,
    pub model: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PointPosition {
    pub id: String,
    /// In the chart's zodiac.
    pub longitude_microdegrees: u32,
    pub tropical_longitude_microdegrees: u32,
    pub latitude_microdegrees: i32,
    pub declination_microdegrees: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_microdegrees_per_day: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub motion: Option<MotionClass>,
    pub sign: ZodiacSign,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub house: Option<u8>,
    pub model: String,
    pub frame: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OmittedPoint {
    pub id: String,
    pub reason: String,
}

/// Recorded birthplace coordinates, east-positive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChartPlace {
    pub latitude_microdegrees: i32,
    pub longitude_microdegrees: i32,
}

impl ChartPlace {
    pub fn of_birth(facts: &dramatis::birth::BirthFacts) -> Option<Self> {
        let place = facts.place.as_ref()?;
        Some(Self {
            latitude_microdegrees: place.latitude_microdegrees?,
            longitude_microdegrees: place.longitude_microdegrees?,
        })
    }
}

impl ExactChart {
    /// The values aspects read, in the chart's zodiac.
    pub fn aspect_points(&self) -> Vec<AspectPoint> {
        self.points
            .iter()
            .map(|point| AspectPoint {
                id: point.id.clone(),
                longitude_microdegrees: point.longitude_microdegrees,
                declination_microdegrees: point.declination_microdegrees,
                speed_microdegrees_per_day: point.speed_microdegrees_per_day,
            })
            .collect()
    }
}

impl ChartReceipt {
    pub fn digest(&self) -> String {
        crate::context::canonical_digest(self)
    }

    pub fn unavailable(reason: String) -> Self {
        Self {
            schema: CHART_SCHEMA.into(),
            method: CHART_METHOD.into(),
            supplier: SUPPLIER.into(),
            outcome: ChartOutcome::Unavailable { reason },
        }
    }
}

impl ChartOutcome {
    /// The zone database label the chart's instants were resolved under.
    pub fn tzdb(&self) -> Option<&str> {
        match self {
            Self::Exact(exact) => exact.instant.tzdb(),
            Self::Window(window) => window.window.start.tzdb(),
            Self::Unavailable { .. } => None,
        }
    }
}

/// A longitude in `0..360_000_000` microdegrees.
pub fn microdegrees(degrees: f64) -> u32 {
    ((degrees.rem_euclid(360.0) * 1e6).round() as u32) % FULL_CIRCLE
}

fn signed_microdegrees(degrees: f64) -> i32 {
    (degrees * 1e6).round() as i32
}

pub fn sign_of(longitude_microdegrees: u32) -> ZodiacSign {
    ZodiacSign::from_longitude(longitude_microdegrees / 1000)
}

pub(crate) fn model_label(model: Model) -> String {
    format!("{}, revision {}", model.name(), model.revision())
}

/// The Unix millisecond of a TT epoch near a known instant: the TT offset
/// from that instant, then one correction through the time scale; rounded
/// outward (`up` rounds toward later).
///
/// # Errors
///
/// An instant outside the time scale's range.
pub fn unix_from_tt(
    epoch: JulianDate<TerrestrialTime>,
    anchor_tt: JulianDate<TerrestrialTime>,
    anchor_unix_milliseconds: i64,
    up: bool,
) -> Result<i64, String> {
    let to_ms = |days: f64| days * 86_400_000.0;
    let mut guess = anchor_unix_milliseconds as f64 + to_ms(epoch.day() - anchor_tt.day());
    let at = timescale::scales_at(guess.round() as i64, None).map_err(|e| e.to_string())?;
    guess += to_ms(epoch.day() - at.tt().day());
    Ok(if up { guess.ceil() } else { guess.floor() } as i64)
}

pub fn motion_class(rate_microdegrees_per_day: i64) -> MotionClass {
    if rate_microdegrees_per_day.abs() <= NEAR_STATION_MICRODEGREES_PER_DAY {
        MotionClass::NearStation
    } else if rate_microdegrees_per_day < 0 {
        MotionClass::Retrograde
    } else {
        MotionClass::Direct
    }
}

/// One chart at a resolved instant. An instant outside 1885 to 2098 is an
/// `Unavailable` outcome; a refused input is an error.
///
/// # Errors
///
/// Invalid settings, an orientation snapshot without a house system or
/// before 1972, an unreadable snapshot, or one that does not cover the instant.
pub fn exact(
    instant: &ResolvedInstant,
    place: Option<ChartPlace>,
    settings: &ChartSettings,
    orientation: Option<&OrientationSnapshot>,
) -> Result<ChartReceipt, String> {
    settings.validate()?;
    if orientation.is_some() {
        if settings.houses.system.is_none() {
            return Err("Observed Earth orientation requires a chosen house system".into());
        }
        if instant.unix_milliseconds < timescale::UTC_LEAP_ERA_START_UNIX_MILLISECONDS {
            return Err("Observed Earth orientation covers 1972 onward only".into());
        }
    }
    let outcome = if instant.in_chart_range() {
        ChartOutcome::Exact(build(instant, place, settings, orientation)?)
    } else {
        ChartOutcome::Unavailable {
            reason: format!(
                "The resolved instant {} is outside the charted range, 1885-01-01 to 2098-12-31 UTC. No chart was invented.",
                instant.utc
            ),
        }
    };
    Ok(ChartReceipt {
        schema: CHART_SCHEMA.into(),
        method: CHART_METHOD.into(),
        supplier: SUPPLIER.into(),
        outcome,
    })
}

fn build(
    instant: &ResolvedInstant,
    place: Option<ChartPlace>,
    settings: &ChartSettings,
    orientation: Option<&OrientationSnapshot>,
) -> Result<ExactChart, String> {
    let ms = instant.unix_milliseconds;
    let modelled = timescale::scales_at(ms, None).map_err(|e| e.to_string())?;
    let observed = orientation
        .map(|snapshot| observed::at(snapshot, ms, &modelled))
        .transpose()?;
    let scales = match &observed {
        Some(o) => timescale::scales_at(ms, Some(o.dut1)).map_err(|e| e.to_string())?,
        None => modelled,
    };
    let basis = ut1_basis(&scales, orientation);
    let rotation = match &observed {
        Some(o) => houses::Rotation::Observed {
            tt: o.tt,
            earth: &o.earth,
        },
        None => houses::Rotation::Modelled {
            tt: scales.tt(),
            ut1: scales.ut1(),
        },
    };
    let mut houses = houses::calculate(&settings.houses, place, rotation, basis.clone())?;
    let (mut points, mut omitted) = bodies(scales.tt(), &settings.points.bodies);
    let (lunar, lunar_omitted) = points::lunar(scales.tt(), &settings.points);
    points.extend(lunar);
    omitted.extend(lunar_omitted);
    let (derived, derived_omitted) = points::from_angles(
        &houses,
        &points,
        &settings.points,
        place.map(|p| p.latitude_microdegrees),
        scales.tt(),
    );
    points.extend(derived);
    omitted.extend(derived_omitted);
    points.sort_by(|a, b| a.id.cmp(&b.id));
    omitted.sort_by(|a, b| a.id.cmp(&b.id));
    houses::place(&mut houses, &mut points);
    Ok(ExactChart {
        instant: instant.clone(),
        scales: TimeScaleReceipt {
            model: model_label(scales.model()),
            tt_minus_ut_microseconds: (scales.tt_minus_ut().seconds() * 1e6).round() as i64,
            ut1_minus_utc_microseconds: observed.as_ref().map_or(0, |o| o.dut1_microseconds),
            ut1_basis: basis,
            polar_motion: observed.as_ref().map(|o| o.polar_motion),
        },
        zodiac: tropical(settings),
        points,
        omitted,
        houses,
    })
}

fn tropical(settings: &ChartSettings) -> ZodiacReceipt {
    ZodiacReceipt {
        zodiac: settings.zodiac.clone(),
        ayanamsa_microdegrees: None,
        nutation_in_longitude_microdegrees: None,
        model: TROPICAL_MODEL.into(),
    }
}

/// A chart over the window an inexact birth time allows. A window not wholly
/// inside 1885 to 2098 is an `Unavailable` outcome. With the stated-time
/// setting, an approximate birth also gets a chart at its stated time and
/// the angles at both ends.
///
/// # Errors
///
/// Invalid settings, or an engine refusal inside the range.
pub fn windowed(
    window: &crate::civil_time::window::TimeWindow,
    stated: Option<&ResolvedInstant>,
    place: Option<ChartPlace>,
    settings: &ChartSettings,
) -> Result<ChartReceipt, String> {
    settings.validate()?;
    let outcome = if window.in_chart_range() {
        let mut chart = window::build(window, settings)?;
        if let (
            Some(instant),
            crate::civil_time::window::WindowBasis::Approximate {
                uncertainty_seconds,
            },
            crate::chart_settings::ApproximateTime::StatedTimeWithWindow,
        ) = (stated, &window.basis, settings.approximate_time)
        {
            chart.stated = Some(Box::new(window::StatedTime {
                uncertainty_seconds: *uncertainty_seconds,
                chart: build(instant, place, settings, None)?,
                angles_at_start: window::angles_at(&window.start, place, settings)?,
                angles_at_end: window::angles_at(&window.end, place, settings)?,
            }));
        }
        ChartOutcome::Window(chart)
    } else {
        ChartOutcome::Unavailable {
            reason: format!(
                "The window {} to {} is not wholly inside the charted range, 1885-01-01 to 2098-12-31 UTC. No chart was invented.",
                window.start.utc, window.end.utc
            ),
        }
    };
    Ok(ChartReceipt {
        schema: CHART_SCHEMA.into(),
        method: CHART_METHOD.into(),
        supplier: SUPPLIER.into(),
        outcome,
    })
}

fn ut1_basis(scales: &Scales, orientation: Option<&OrientationSnapshot>) -> String {
    match (scales.ut1_basis(), orientation) {
        (Ut1Basis::Observed(_), Some(snapshot)) => format!(
            "IERS finals2000A retained observed Earth orientation; snapshot BLAKE3 {}. UT1 and polar motion interpolated within observed coverage; no celestial-pole offsets or refraction.",
            snapshot.digest()
        ),
        (Ut1Basis::CivilUniversalTime, _) => BEFORE_UTC.into(),
        _ => crate::natal_houses::EARTH_ROTATION.into(),
    }
}

/// Positions of the chosen bodies. A body whose series refuses the epoch is
/// omitted with the engine's reason; the others stand.
pub(crate) fn bodies(
    tt: JulianDate<TerrestrialTime>,
    ids: &[String],
) -> (Vec<PointPosition>, Vec<OmittedPoint>) {
    let sky = ApparentSky::at(tt);
    let mut points = Vec::new();
    let mut omitted = Vec::new();
    for id in ids {
        let Some(index) = BODY_POINTS.iter().position(|body| body == id) else {
            omitted.push(OmittedPoint {
                id: id.clone(),
                reason: "Not a body of the apparent pipeline".into(),
            });
            continue;
        };
        let body = APPARENT_BODIES[index];
        let found = sky
            .position(body)
            .map_err(|e| e.to_string())
            .and_then(|position| {
                motion::analytical_longitude_motion(body, tt)
                    .map(|rate| (position, rate))
                    .map_err(|e| e.to_string())
            });
        let (position, rate) = match found {
            Ok(found) => found,
            Err(reason) => {
                omitted.push(OmittedPoint {
                    id: id.clone(),
                    reason,
                });
                continue;
            },
        };
        let model = model_label(position.model());
        let direction = position.into_value().direction();
        let equatorial = equatorial::declination_and_right_ascension(direction, tt).into_value();
        let longitude = microdegrees(direction.longitude().degrees());
        let speed = (rate.rate().degrees_per_day() * 1e6).round() as i64;
        points.push(PointPosition {
            id: id.clone(),
            longitude_microdegrees: longitude,
            tropical_longitude_microdegrees: longitude,
            latitude_microdegrees: signed_microdegrees(direction.latitude().degrees()),
            declination_microdegrees: signed_microdegrees(equatorial.latitude().degrees()),
            speed_microdegrees_per_day: Some(speed),
            motion: Some(motion_class(speed)),
            sign: sign_of(longitude),
            house: None,
            model,
            frame: POINT_FRAME.into(),
        });
    }
    points.sort_by(|a, b| a.id.cmp(&b.id));
    (points, omitted)
}

#[cfg(test)]
#[path = "chart/tests.rs"]
mod tests;
