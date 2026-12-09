// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

//! The Moon's ascending node and apogee (Black Moon Lilith) on the true
//! ecliptic and equinox of date, mean or osculating.
//!
//! Mean values are the Chapront polynomials Meeus gives in chapter 47,
//! referred to the mean equinox of date, plus IAU 2000A nutation in
//! longitude. Osculating values are the two-body elements of the partial
//! ELP-2000/82 Moon: the angular momentum `h = r × v` gives the node
//! (`z × h`), and the eccentricity vector `e = v × h / μ - r / |r|` gives the
//! perigee, the apogee lying opposite it. The velocity is a central
//! difference over 0.01 day either side, sampled in the mean frame of date;
//! that frame turns about 0.003 arcseconds over the 0.02-day span, far below
//! the gates.
//!
//! Range: 1885 to 2099, the span the lunar series has been measured over.

use foundation::{
    Accuracy, AccuracyEvidence, Angle, Direction, JulianDate, Latitude, Longitude, Model,
    Modelled, TerrestrialTime, TrueEclipticEquinoxOfDate,
};
use longitude::LongitudeSource;
use lunar;
use orientation;
use std::f64::consts::{PI, TAU};
use std::fmt;

const J2000_JD: f64 = 2_451_545.0;
const RANGE_YEARS: (f64, f64) = (1885.0, 2099.0);
/// Central-difference half step for the Moon's velocity, in days.
const VELOCITY_HALF_STEP_DAYS: f64 = 0.01;
/// Mean inclination of the lunar orbit to the ecliptic (Meeus, chapter 47).
const MEAN_INCLINATION_DEGREES: f64 = 5.145_396_4;
/// IAU 2015 nominal terrestrial GM, km³/s², and the IAU 2009 Moon/Earth mass
/// ratio; their sum is the gravitational parameter of the two-body orbit.
const EARTH_GM_KM3_PER_S2: f64 = 398_600.4;
const MOON_EARTH_MASS_RATIO: f64 = 1.230_003_71e-2;
const SECONDS_PER_DAY: f64 = 86_400.0;

pub const MEAN_NODE_MODEL: Model = Model::new(
    "Chapront mean lunar node (Meeus 47) plus IAU 2000A nutation",
    "1",
);
pub const MEAN_APOGEE_MODEL: Model = Model::new(
    "Chapront mean lunar perigee plus 180 degrees (Meeus 47) plus IAU 2000A nutation",
    "1",
);
pub const OSCULATING_MODEL: Model = Model::new(
    "Osculating two-body elements of the partial ELP-2000/82 Moon plus IAU 2000A nutation",
    "1",
);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeModel {
    Mean,
    Osculating,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApogeeModel {
    Mean,
    Osculating,
}

/// How the mean apogee's longitude is read. Published tables differ: some
/// add the angle along the orbit to the node's longitude, others project the
/// orbital direction onto the ecliptic. The two differ by up to about 0.11
/// degrees. The osculating apogee is always projected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApogeeLongitude {
    AlongOrbit,
    ProjectedOnEcliptic,
}

#[derive(Clone, Debug, PartialEq)]
pub enum LunarPointError {
    OutsideRange { julian_year: f64 },
}

impl fmt::Display for LunarPointError {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            LunarPointError::OutsideRange { julian_year } => write!(
                formatter,
                "lunar points are measured for 1885 to 2099, not Julian year {:.6}",
                julian_year
            ),
        }
    }
}

impl ::std::error::Error for LunarPointError {}

/// The Moon's ascending node. Its latitude is zero by definition; the
/// descending node is 180 degrees on.
pub fn ascending_node(
    model: NodeModel,
    tt: JulianDate<TerrestrialTime>,
) -> Result<Modelled<Direction<TrueEclipticEquinoxOfDate>>, LunarPointError> {
    check_range(tt)?;
    let (longitude, provenance) = match model {
        NodeModel::Mean => (lunar::mn_ascend_node(centuries(tt)), MEAN_NODE_MODEL),
        NodeModel::Osculating => {
            let h = osculating(tt).0;
            (h[0].atan2(-h[1]), OSCULATING_MODEL)
        },
    };
    Ok(direction(
        longitude + nutation(tt),
        0.0,
        provenance,
        accuracy(model == NodeModel::Mean, false),
    ))
}

/// The Moon's apogee, Black Moon Lilith in astrology.
pub fn apogee(
    model: ApogeeModel,
    reading: ApogeeLongitude,
    tt: JulianDate<TerrestrialTime>,
) -> Result<Modelled<Direction<TrueEclipticEquinoxOfDate>>, LunarPointError> {
    check_range(tt)?;
    let (longitude, latitude, provenance) = match model {
        ApogeeModel::Mean => {
            let t = centuries(tt);
            let node = lunar::mn_ascend_node(t);
            let along = lunar::mn_perigee(t) + PI;
            let u = along - node;
            let inclination = MEAN_INCLINATION_DEGREES.to_radians();
            let latitude = (inclination.sin() * u.sin()).asin();
            let longitude = match reading {
                ApogeeLongitude::AlongOrbit => along,
                ApogeeLongitude::ProjectedOnEcliptic => {
                    node + (inclination.cos() * u.sin()).atan2(u.cos())
                },
            };
            (longitude, latitude, MEAN_APOGEE_MODEL)
        },
        ApogeeModel::Osculating => {
            let (h, r, v) = osculating(tt);
            let mu = gravitational_parameter();
            let vxh = cross(&v, &h);
            let radius = norm(&r);
            let e = [
                vxh[0] / mu - r[0] / radius,
                vxh[1] / mu - r[1] / radius,
                vxh[2] / mu - r[2] / radius,
            ];
            let away = [-e[0], -e[1], -e[2]];
            (
                away[1].atan2(away[0]),
                (away[2] / norm(&away)).asin(),
                OSCULATING_MODEL,
            )
        },
    };
    Ok(direction(
        longitude + nutation(tt),
        latitude,
        provenance,
        accuracy(model == ApogeeModel::Mean, true),
    ))
}

/// One lunar point, for searches that take any longitude source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LunarPoint {
    AscendingNode(NodeModel),
    Apogee(ApogeeModel, ApogeeLongitude),
}

impl LunarPoint {
    pub fn position(
        self,
        tt: JulianDate<TerrestrialTime>,
    ) -> Result<Modelled<Direction<TrueEclipticEquinoxOfDate>>, LunarPointError> {
        match self {
            LunarPoint::AscendingNode(model) => ascending_node(model, tt),
            LunarPoint::Apogee(model, reading) => apogee(model, reading, tt),
        }
    }
}

impl LongitudeSource for LunarPoint {
    type Error = LunarPointError;

    fn model(&self) -> Model {
        match *self {
            LunarPoint::AscendingNode(NodeModel::Mean) => MEAN_NODE_MODEL,
            LunarPoint::Apogee(ApogeeModel::Mean, _) => MEAN_APOGEE_MODEL,
            _ => OSCULATING_MODEL,
        }
    }

    fn longitude(&self, epoch: JulianDate<TerrestrialTime>) -> Result<Longitude, Self::Error> {
        self.position(epoch).map(|point| point.value().longitude())
    }
}

fn centuries(tt: JulianDate<TerrestrialTime>) -> f64 {
    (tt.day() - J2000_JD) / 36_525.0
}

fn nutation(tt: JulianDate<TerrestrialTime>) -> f64 {
    orientation::nutation(tt).value().longitude().radians()
}

fn check_range(tt: JulianDate<TerrestrialTime>) -> Result<(), LunarPointError> {
    let julian_year = 2000.0 + (tt.day() - J2000_JD) / 365.25;
    if (RANGE_YEARS.0..=RANGE_YEARS.1).contains(&julian_year) {
        Ok(())
    } else {
        Err(LunarPointError::OutsideRange { julian_year })
    }
}

/// km³/day² for the Earth-Moon two-body orbit.
fn gravitational_parameter() -> f64 {
    EARTH_GM_KM3_PER_S2 * (1.0 + MOON_EARTH_MASS_RATIO) * SECONDS_PER_DAY * SECONDS_PER_DAY
}

/// `h`, `r` and `v` of the geocentric Moon on the mean ecliptic of date, in
/// kilometres and days.
fn osculating(tt: JulianDate<TerrestrialTime>) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let day = tt.day();
    let r = moon_rect(day);
    let before = moon_rect(day - VELOCITY_HALF_STEP_DAYS);
    let after = moon_rect(day + VELOCITY_HALF_STEP_DAYS);
    let span = 2.0 * VELOCITY_HALF_STEP_DAYS;
    let v = [
        (after[0] - before[0]) / span,
        (after[1] - before[1]) / span,
        (after[2] - before[2]) / span,
    ];
    (cross(&r, &v), r, v)
}

fn moon_rect(jde_tt: f64) -> [f64; 3] {
    let (point, distance_km) = lunar::geocent_ecl_pos(jde_tt);
    [
        distance_km * point.lat.cos() * point.long.cos(),
        distance_km * point.lat.cos() * point.long.sin(),
        distance_km * point.lat.sin(),
    ]
}

fn cross(a: &[f64; 3], b: &[f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(a: &[f64; 3]) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

fn direction(
    longitude: f64,
    latitude: f64,
    model: Model,
    accuracy: Accuracy,
) -> Modelled<Direction<TrueEclipticEquinoxOfDate>> {
    Modelled::new(
        Direction::new(
            Longitude::from_radians(longitude.rem_euclid(TAU)).expect("finite lunar point"),
            Latitude::from_radians(latitude).expect("lunar point latitude is physical"),
        ),
        model,
        accuracy,
    )
}

fn accuracy(mean: bool, apogee: bool) -> Accuracy {
    let (degrees, evidence, authority, scope) = match (mean, apogee) {
        (true, false) => (
            0.001,
            AccuracyEvidence::ExternalComparison,
            "IERS Conventions 2003 faom03, through sofars",
            "64 epochs, 1885-2099",
        ),
        (true, true) => (
            0.002,
            AccuracyEvidence::ExternalComparison,
            "IERS Conventions 2003 faf03 + faom03 - fal03, through sofars",
            "64 epochs, 1885-2099; along the orbit",
        ),
        (false, false) => (
            0.05,
            AccuracyEvidence::ExternalComparison,
            "NASA/JPL Horizons osculating elements (pending)",
            "provisional bound until the Horizons comparison is run",
        ),
        (false, true) => (
            0.5,
            AccuracyEvidence::ExternalComparison,
            "NASA/JPL Horizons osculating elements (pending)",
            "provisional bound until the Horizons comparison is run",
        ),
    };
    Accuracy::new(
        Angle::from_degrees(degrees).expect("positive finite tolerance"),
        evidence,
        authority,
        scope,
    )
    .expect("positive lunar point accuracy")
}
