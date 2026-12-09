// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Secondary progressions, a day after birth for each year of life, and solar
//! arc directions, every natal point advanced by one arc. Validation
//! recomputes the facts from the natal reference, the settings and the
//! target date.

use serde::{Deserialize, Serialize};
use turquet::apparent::{APPARENT_BODIES, ApparentBody};
use turquet::events::{LongitudeMotion, SearchWindow, StationSearch, ecliptic_longitude_stations};
use turquet::foundation::{Angle, JulianDate, Latitude, Longitude, TerrestrialTime};
use turquet::houses::{ascendant_at, midheaven_at, sidereal_angle_of_midheaven};
use turquet::longitude::{BodyLongitude, LongitudeSource};
use turquet::provider::ANALYTICAL_EPHEMERIS;
use turquet::timescale;

use super::{NatalReference, TimingRecord, identity, sealed, utc_instant};
use crate::aspects_v2::{self, AspectHit, AspectPoint, AspectSettings, ParallelHit};
use crate::chart::{self, ChartOutcome, ChartReceipt};
use crate::chart_settings::{
    BODY_POINTS, CHART_SETTINGS_SCHEMA, ChartSettings, HouseSettings, PointSettings, PolarFallback,
    Zodiac,
};
use crate::recompute::verified_once;

pub const PROGRESSIONS_FACET: &str = "cleromancy.progressions/v1";
pub const PROGRESSIONS_METHOD: &str = "Cleromancy secondary progressions and solar arc directions over Turquet apparent positions; progressed angles from the natal midheaven";
pub const TROPICAL_YEAR_DAYS: f64 = 365.242_19;
pub const JULIAN_YEAR_DAYS: f64 = 365.25;
/// The Sun's mean motion, degrees a year: Naibod's key.
pub const NAIBOD_DEGREES_PER_YEAR: f64 = 0.985_647_3;
const MICRO: f64 = 1e6;
const FULL_CIRCLE: i64 = 360_000_000;
const STATION_SPAN_DAYS: f64 = 1.0 / 24.0;
/// The oldest age a progression reaches. Its station search grows with age:
/// the sandboxed checker spends 2.5e9 fuel at 25 years and 6.7e9 at 80
/// (`tests/timing_guest_cost.rs`), so 150 years stays inside one record's
/// work limit.
pub const MAX_YEARS: f64 = 150.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProgressionMethod {
    SecondaryDayForYear,
    SolarArc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum YearLength {
    Tropical,
    Julian,
}

impl YearLength {
    pub fn days(self) -> f64 {
        match self {
            Self::Tropical => TROPICAL_YEAR_DAYS,
            Self::Julian => JULIAN_YEAR_DAYS,
        }
    }
}

/// How a secondary progression moves the angles. Solar arc directions
/// always move them by the arc.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProgressedAngles {
    /// The natal midheaven plus the progressed Sun's arc in longitude, the
    /// ascendant from it at the birth latitude.
    SolarArcInLongitude,
    /// The natal sidereal angle plus Naibod's rate in right ascension.
    NaibodInRightAscension,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SolarArcKind {
    /// The progressed Sun's longitude less the natal Sun's.
    TrueSun,
    /// Naibod's rate times age.
    NaibodMean,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgressionSettings {
    pub method: ProgressionMethod,
    pub year: YearLength,
    pub angles: ProgressedAngles,
    pub solar_arc: SolarArcKind,
    /// The points a secondary progression computes.
    pub points: PointSettings,
    pub aspects: AspectSettings,
}

impl ProgressionSettings {
    /// Secondary progressions under a chart's points and aspects.
    pub fn secondary(chart: &ChartSettings) -> Self {
        Self {
            method: ProgressionMethod::SecondaryDayForYear,
            year: YearLength::Tropical,
            angles: ProgressedAngles::SolarArcInLongitude,
            solar_arc: SolarArcKind::TrueSun,
            points: chart.points.clone(),
            aspects: chart.aspects.clone(),
        }
    }

    fn chart(&self) -> ChartSettings {
        ChartSettings {
            schema: CHART_SETTINGS_SCHEMA.into(),
            label: "Progressed".into(),
            zodiac: Zodiac::Tropical {},
            houses: HouseSettings {
                system: None,
                polar_fallback: PolarFallback::Refuse {},
            },
            points: PointSettings {
                angles_as_points: false,
                ..self.points.clone()
            },
            aspects: self.aspects.clone(),
            approximate_time: Default::default(),
        }
    }
}

/// A progressed or directed point.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MovedPoint {
    pub id: String,
    pub longitude_microdegrees: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declination_microdegrees: Option<i32>,
    /// A day of progressed time is a year of life.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_microdegrees_per_day: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgressedStation {
    pub body: String,
    /// The ephemeris instant of the station.
    pub progressed_unix_milliseconds: i64,
    /// The day of life it stands for.
    pub life_unix_milliseconds: i64,
    pub turns: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgressionFacts {
    pub method: String,
    /// Age in millionths of a year.
    pub age_microyears: i64,
    /// The ephemeris instant a secondary progression reads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progressed_unix_milliseconds: Option<i64>,
    pub arc_microdegrees: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chart: Option<Box<ChartReceipt>>,
    pub points: Vec<MovedPoint>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unavailable: Vec<String>,
    /// From the stated time of an approximate birth.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub approximate: bool,
    pub to_natal: Vec<AspectHit>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub to_natal_parallels: Vec<ParallelHit>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub among: Vec<AspectHit>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub among_parallels: Vec<ParallelHit>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub stations: Vec<ProgressedStation>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgressionReading {
    pub schema: String,
    pub id: String,
    pub created_at_ms: u64,
    pub nonce: String,
    pub natal: NatalReference,
    pub settings: ProgressionSettings,
    pub target_unix_milliseconds: i64,
    pub facts: ProgressionFacts,
}

impl ProgressionReading {
    /// # Errors
    ///
    /// A natal reading without a birth time, a target before the birth or
    /// out of range, or invalid settings.
    pub fn seal(
        natal: NatalReference,
        settings: ProgressionSettings,
        target_unix_milliseconds: i64,
        created_at_ms: u64,
        nonce: String,
    ) -> Result<Self, String> {
        let facts = compute(&natal, &settings, target_unix_milliseconds)?;
        let mut value = Self {
            schema: PROGRESSIONS_FACET.into(),
            id: String::new(),
            created_at_ms,
            nonce,
            natal,
            settings,
            target_unix_milliseconds,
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
        if self.schema != PROGRESSIONS_FACET || !sealed(&self.nonce, &self.id, self) {
            return Err("invalid progression reading identity".into());
        }
        verified_once(&self.id, || {
            if compute(&self.natal, &self.settings, self.target_unix_milliseconds)? == self.facts {
                Ok(())
            } else {
                Err("Progression facts differ from their inputs".into())
            }
        })
    }
}

impl TimingRecord for ProgressionReading {
    const FACET: &'static str = PROGRESSIONS_FACET;
    const PATH: &'static str = "progressions";
    const TITLE: &'static str = "Progressions";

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
        ProgressionReading::validate(self)
    }
}

fn tt(unix_milliseconds: i64) -> Result<JulianDate<TerrestrialTime>, String> {
    Ok(timescale::scales_at(unix_milliseconds, None)
        .map_err(|e| e.to_string())?
        .tt())
}

fn epoch(day: f64) -> Result<JulianDate<TerrestrialTime>, String> {
    JulianDate::from_julian_day(day).map_err(|e| format!("{e:?}"))
}

fn micro(degrees: f64) -> u32 {
    ((degrees * MICRO).round() as i64).rem_euclid(FULL_CIRCLE) as u32
}

fn sun_at(at: JulianDate<TerrestrialTime>) -> Result<f64, String> {
    BodyLongitude::new(&ANALYTICAL_EPHEMERIS, ApparentBody::Sun)
        .longitude(at)
        .map(|l| l.degrees())
        .map_err(|e| format!("{e:?}"))
}

fn as_aspect(point: &MovedPoint) -> AspectPoint {
    AspectPoint {
        id: point.id.clone(),
        longitude_microdegrees: point.longitude_microdegrees,
        declination_microdegrees: point.declination_microdegrees.unwrap_or(0),
        speed_microdegrees_per_day: point.speed_microdegrees_per_day,
    }
}

fn compute(
    natal: &NatalReference,
    settings: &ProgressionSettings,
    target: i64,
) -> Result<ProgressionFacts, String> {
    natal.validate()?;
    settings.aspects.validate()?;
    let birth = natal
        .birth
        .as_ref()
        .ok_or("Progressions need a birth time; this reading covers a window")?;
    if target < birth.unix_milliseconds {
        return Err("Progress to a date on or after the birth".into());
    }
    if !utc_instant(target)?.in_chart_range() {
        return Err("Progress to a date from 1885 to 2098".into());
    }
    let birth_tt = tt(birth.unix_milliseconds)?;
    let years = (tt(target)?.day() - birth_tt.day()) / settings.year.days();
    if years > MAX_YEARS {
        return Err(format!(
            "Progress to at most {MAX_YEARS} years after the birth"
        ));
    }
    let natal_points = natal.aspect_points(&[])?;
    let natal_sun = sun_at(birth_tt)?;
    let progressed_tt = epoch(birth_tt.day() + years)?;
    let mut facts = ProgressionFacts {
        method: PROGRESSIONS_METHOD.into(),
        age_microyears: (years * MICRO).round() as i64,
        progressed_unix_milliseconds: None,
        arc_microdegrees: 0,
        chart: None,
        points: Vec::new(),
        unavailable: Vec::new(),
        approximate: birth.approximate,
        to_natal: Vec::new(),
        to_natal_parallels: Vec::new(),
        among: Vec::new(),
        among_parallels: Vec::new(),
        stations: Vec::new(),
    };
    match settings.method {
        ProgressionMethod::SecondaryDayForYear => {
            let progressed_ms =
                chart::unix_from_tt(progressed_tt, birth_tt, birth.unix_milliseconds, false)?;
            let receipt =
                chart::exact(&utc_instant(progressed_ms)?, None, &settings.chart(), None)?;
            let ChartOutcome::Exact(exact) = &receipt.outcome else {
                return Err("No progressed chart at that date".into());
            };
            facts.points = exact
                .points
                .iter()
                .map(|point| MovedPoint {
                    id: point.id.clone(),
                    longitude_microdegrees: point.tropical_longitude_microdegrees,
                    declination_microdegrees: Some(point.declination_microdegrees),
                    speed_microdegrees_per_day: point.speed_microdegrees_per_day,
                })
                .collect();
            let arc = (sun_at(progressed_tt)? - natal_sun).rem_euclid(360.0);
            facts.arc_microdegrees = (arc * MICRO).round() as i64;
            let ProgressedAngleFacts {
                points,
                unavailable,
            } = progressed_angles(natal, settings.angles, arc, years, birth_tt)?;
            facts.points.extend(points);
            facts.unavailable = unavailable;
            let moving: Vec<AspectPoint> = facts.points.iter().map(as_aspect).collect();
            (facts.to_natal, facts.to_natal_parallels) = aspects_v2::cross(
                &settings.aspects,
                &moving,
                &natal_points,
                natal.has_declinations(),
            )?;
            (facts.among, facts.among_parallels) = aspects_v2::derive(&settings.aspects, &moving)?;
            facts.stations = stations(settings, (birth_tt, progressed_tt), birth)?;
            facts.progressed_unix_milliseconds = Some(progressed_ms);
            facts.chart = Some(Box::new(receipt));
        },
        ProgressionMethod::SolarArc => {
            let arc = match settings.solar_arc {
                SolarArcKind::TrueSun => (sun_at(progressed_tt)? - natal_sun).rem_euclid(360.0),
                SolarArcKind::NaibodMean => NAIBOD_DEGREES_PER_YEAR * years,
            };
            facts.arc_microdegrees = (arc * MICRO).round() as i64;
            let directed = directed_points(natal, arc);
            let moving: Vec<AspectPoint> = directed.iter().map(as_aspect).collect();
            (facts.to_natal, facts.to_natal_parallels) =
                aspects_v2::cross(&settings.aspects, &moving, &natal_points, false)?;
            facts.points = directed;
        },
    }
    Ok(facts)
}

/// Every natal point and angle moved forward by the arc, once each.
fn directed_points(natal: &NatalReference, arc: f64) -> Vec<MovedPoint> {
    let rate = (NAIBOD_DEGREES_PER_YEAR * MICRO).round() as i64;
    let mut directed: Vec<MovedPoint> = natal
        .points
        .iter()
        .map(|point| (point.id.as_str(), point.longitude_microdegrees))
        .chain(natal.angle_points())
        .map(|(id, longitude)| MovedPoint {
            id: id.into(),
            longitude_microdegrees: micro(f64::from(longitude) / MICRO + arc),
            declination_microdegrees: None,
            speed_microdegrees_per_day: Some(rate),
        })
        .collect();
    directed.sort_by(|a, b| a.id.cmp(&b.id));
    directed.dedup_by(|a, b| a.id == b.id);
    directed
}

struct ProgressedAngleFacts {
    points: Vec<MovedPoint>,
    unavailable: Vec<String>,
}

/// Progressed angles from the natal midheaven.
fn progressed_angles(
    natal: &NatalReference,
    method: ProgressedAngles,
    arc: f64,
    years: f64,
    birth_tt: JulianDate<TerrestrialTime>,
) -> Result<ProgressedAngleFacts, String> {
    let mut out = ProgressedAngleFacts {
        points: Vec::new(),
        unavailable: Vec::new(),
    };
    if method == ProgressedAngles::None {
        return Ok(out);
    }
    let Some(angles) = &natal.angles else {
        out.unavailable
            .push("The natal reading has no midheaven, so no angles are progressed".into());
        return Ok(out);
    };
    let obliquity = turquet::orientation::true_obliquity(birth_tt).into_value();
    let natal_mc = f64::from(angles.midheaven_microdegrees) / MICRO;
    let longitude = |degrees: f64| {
        Longitude::from_degrees(degrees.rem_euclid(360.0)).map_err(|e| format!("{e:?}"))
    };
    let theta = match method {
        ProgressedAngles::SolarArcInLongitude => {
            sidereal_angle_of_midheaven(longitude(natal_mc + arc)?, obliquity)
        },
        _ => {
            let natal = sidereal_angle_of_midheaven(longitude(natal_mc)?, obliquity);
            Angle::from_degrees(natal.degrees() + NAIBOD_DEGREES_PER_YEAR * years)
                .map_err(|e| format!("{e:?}"))?
        },
    };
    let midheaven = midheaven_at(theta, obliquity).degrees();
    let declination = |longitude: f64| {
        let sine = obliquity.radians().sin() * longitude.to_radians().sin();
        (sine.asin().to_degrees() * MICRO).round() as i32
    };
    out.points.push(MovedPoint {
        id: "progressed_midheaven".into(),
        longitude_microdegrees: micro(midheaven),
        declination_microdegrees: Some(declination(midheaven)),
        speed_microdegrees_per_day: None,
    });
    let latitude = natal.birth.as_ref().and_then(|b| b.latitude_microdegrees);
    let ascendant = latitude.map(|phi| {
        Latitude::from_degrees(f64::from(phi) / MICRO)
            .map_err(|e| format!("{e:?}"))
            .and_then(|phi| ascendant_at(theta, obliquity, phi).map_err(|e| e.to_string()))
            .map(|asc| asc.degrees())
    });
    match ascendant {
        Some(Ok(ascendant)) => out.points.push(MovedPoint {
            id: "progressed_ascendant".into(),
            longitude_microdegrees: micro(ascendant),
            declination_microdegrees: Some(declination(ascendant)),
            speed_microdegrees_per_day: None,
        }),
        Some(Err(error)) => out
            .unavailable
            .push(format!("No progressed ascendant: {error}")),
        None => out
            .unavailable
            .push("No birth latitude, so no progressed ascendant".into()),
    }
    out.points.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(out)
}

/// Stations of the progressed bodies between birth and the progressed date.
fn stations(
    settings: &ProgressionSettings,
    (birth_tt, progressed_tt): (JulianDate<TerrestrialTime>, JulianDate<TerrestrialTime>),
    birth: &super::NatalBirth,
) -> Result<Vec<ProgressedStation>, String> {
    let span = progressed_tt.day() - birth_tt.day();
    if span <= 2.0 * STATION_SPAN_DAYS {
        return Ok(Vec::new());
    }
    let window = SearchWindow::new(birth_tt, progressed_tt, span.min(1.0), 1.0 / 86_400.0)
        .map_err(|e| format!("{e:?}"))?;
    let search = StationSearch::new(window, STATION_SPAN_DAYS).map_err(|e| format!("{e:?}"))?;
    let mut out = Vec::new();
    for id in &settings.points.bodies {
        let Some(index) = BODY_POINTS.iter().position(|body| body == id) else {
            continue;
        };
        let body = APPARENT_BODIES[index];
        if matches!(body, ApparentBody::Sun | ApparentBody::Moon) {
            continue;
        }
        for station in ecliptic_longitude_stations(&ANALYTICAL_EPHEMERIS, body, search)
            .map_err(|e| e.to_string())?
        {
            let middle = station.interval().midpoint();
            let life =
                epoch(birth_tt.day() + (middle.day() - birth_tt.day()) * settings.year.days())?;
            out.push(ProgressedStation {
                body: id.clone(),
                progressed_unix_milliseconds: chart::unix_from_tt(
                    middle,
                    birth_tt,
                    birth.unix_milliseconds,
                    false,
                )?,
                life_unix_milliseconds: chart::unix_from_tt(
                    life,
                    birth_tt,
                    birth.unix_milliseconds,
                    false,
                )?,
                turns: match station.motion_after() {
                    LongitudeMotion::Retrograde => "retrograde",
                    LongitudeMotion::Direct => "direct",
                }
                .into(),
            });
        }
    }
    out.sort_by_key(|s| (s.progressed_unix_milliseconds, s.body.clone()));
    Ok(out)
}
