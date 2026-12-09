// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Points that are not bodies: the Moon's nodes and apogee (Black Moon
//! Lilith), the Part of Fortune and the four angles.

use turquet::{
    equatorial,
    foundation::{
        Direction, JulianDate, Latitude, Longitude, Model, TerrestrialTime,
        TrueEclipticEquinoxOfDate,
    },
    longitude::LongitudeSource,
    lunar_points::{ApogeeLongitude, ApogeeModel, LunarPoint, LunarPointError, NodeModel},
};

use super::{
    FULL_CIRCLE, HouseReceiptV2, OmittedPoint, POINT_FRAME, PointPosition, microdegrees,
    model_label, motion_class, sign_of, signed_microdegrees,
};
use crate::chart_settings::{
    FortuneChoice, LilithChoice, MeanLilithLongitude, NodeChoice, PointSettings,
};
use crate::natal_houses::HouseOutcome;

/// Central-difference half step for a lunar point's speed, as for the bodies.
const SPEED_HALF_STEP_DAYS: f64 = turquet::motion::SAMPLE_HALF_INTERVAL_DAYS;
pub const ANGLE_POINTS: [&str; 4] = ["ascendant", "midheaven", "descendant", "imum_coeli"];
pub const FORTUNE: &str = "part_of_fortune";
/// Where points beyond the bodies sit in a listing, after the bodies.
pub const POINT_ORDER: [&str; 11] = [
    "mean_node",
    "true_node",
    "mean_south_node",
    "true_south_node",
    "mean_lilith",
    "osculating_lilith",
    "part_of_fortune",
    "ascendant",
    "midheaven",
    "descendant",
    "imum_coeli",
];

/// A point's place in a listing: bodies first, then [`POINT_ORDER`].
pub fn listing_rank(id: &str) -> usize {
    crate::chart_settings::BODY_POINTS
        .iter()
        .chain(POINT_ORDER.iter())
        .position(|known| *known == id)
        .unwrap_or(usize::MAX)
}
const HALF_CIRCLE: u32 = FULL_CIRCLE / 2;

/// A lunar point, or the point opposite it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tracked {
    pub point: LunarPoint,
    pub opposite: bool,
}

impl LongitudeSource for Tracked {
    type Error = LunarPointError;

    fn model(&self) -> Model {
        self.point.model()
    }

    fn longitude(&self, epoch: JulianDate<TerrestrialTime>) -> Result<Longitude, Self::Error> {
        let longitude = self.point.longitude(epoch)?;
        Ok(if self.opposite {
            Longitude::from_degrees((longitude.degrees() + 180.0).rem_euclid(360.0))
                .expect("finite lunar point")
        } else {
            longitude
        })
    }
}

/// The lunar points the settings ask for, by id, in a fixed order.
pub fn requested(settings: &PointSettings) -> Vec<(&'static str, Tracked)> {
    let mut out = Vec::new();
    let node = |model, opposite| Tracked {
        point: LunarPoint::AscendingNode(model),
        opposite,
    };
    let (mean_node, true_node) = match settings.node {
        NodeChoice::Off => (false, false),
        NodeChoice::Mean => (true, false),
        NodeChoice::True => (false, true),
        NodeChoice::Both => (true, true),
    };
    if mean_node {
        out.push(("mean_node", node(NodeModel::Mean, false)));
        if settings.south_nodes {
            out.push(("mean_south_node", node(NodeModel::Mean, true)));
        }
    }
    if true_node {
        out.push(("true_node", node(NodeModel::Osculating, false)));
        if settings.south_nodes {
            out.push(("true_south_node", node(NodeModel::Osculating, true)));
        }
    }
    let reading = match settings.mean_lilith_longitude {
        MeanLilithLongitude::AlongOrbit => ApogeeLongitude::AlongOrbit,
        MeanLilithLongitude::ProjectedOnEcliptic => ApogeeLongitude::ProjectedOnEcliptic,
    };
    let apogee = |model| Tracked {
        point: LunarPoint::Apogee(model, reading),
        opposite: false,
    };
    if matches!(settings.lilith, LilithChoice::Mean | LilithChoice::Both) {
        out.push(("mean_lilith", apogee(ApogeeModel::Mean)));
    }
    if matches!(
        settings.lilith,
        LilithChoice::Osculating | LilithChoice::Both
    ) {
        out.push(("osculating_lilith", apogee(ApogeeModel::Osculating)));
    }
    out
}

/// The requested lunar points at one instant.
pub(super) fn lunar(
    tt: JulianDate<TerrestrialTime>,
    settings: &PointSettings,
) -> (Vec<PointPosition>, Vec<OmittedPoint>) {
    let mut points = Vec::new();
    let mut omitted = Vec::new();
    for (id, tracked) in requested(settings) {
        match lunar_point(id, tracked, tt) {
            Ok(point) => points.push(point),
            Err(error) => omitted.push(OmittedPoint {
                id: id.into(),
                reason: error.to_string(),
            }),
        }
    }
    (points, omitted)
}

fn lunar_point(
    id: &str,
    tracked: Tracked,
    tt: JulianDate<TerrestrialTime>,
) -> Result<PointPosition, LunarPointError> {
    let position = tracked.point.position(tt)?;
    let model = model_label(position.model());
    let mut direction = position.into_value();
    if tracked.opposite {
        direction = Direction::new(
            Longitude::from_degrees((direction.longitude().degrees() + 180.0).rem_euclid(360.0))
                .expect("finite lunar point"),
            Latitude::from_degrees(-direction.latitude().degrees()).expect("physical latitude"),
        );
    }
    let speed = speed(tracked, tt)?;
    let longitude = microdegrees(direction.longitude().degrees());
    Ok(PointPosition {
        id: id.into(),
        longitude_microdegrees: longitude,
        tropical_longitude_microdegrees: longitude,
        latitude_microdegrees: signed_microdegrees(direction.latitude().degrees()),
        declination_microdegrees: declination(direction, tt),
        speed_microdegrees_per_day: Some(speed),
        motion: Some(motion_class(speed)),
        sign: sign_of(longitude),
        house: None,
        model,
        frame: POINT_FRAME.into(),
    })
}

/// Microdegrees a day, from a central difference.
pub(super) fn speed(
    tracked: Tracked,
    tt: JulianDate<TerrestrialTime>,
) -> Result<i64, LunarPointError> {
    let at = |offset: f64| {
        tracked.longitude(JulianDate::from_julian_day(tt.day() + offset).expect("finite epoch"))
    };
    let before = at(-SPEED_HALF_STEP_DAYS)?.degrees();
    let after = at(SPEED_HALF_STEP_DAYS)?.degrees();
    let step = (after - before + 180.0).rem_euclid(360.0) - 180.0;
    Ok((step / (2.0 * SPEED_HALF_STEP_DAYS) * 1e6).round() as i64)
}

fn declination(
    direction: Direction<TrueEclipticEquinoxOfDate>,
    tt: JulianDate<TerrestrialTime>,
) -> i32 {
    let equatorial = equatorial::declination_and_right_ascension(direction, tt).into_value();
    signed_microdegrees(equatorial.latitude().degrees())
}

fn on_ecliptic(
    id: &str,
    longitude: u32,
    tt: JulianDate<TerrestrialTime>,
    model: String,
) -> PointPosition {
    let direction = Direction::new(
        Longitude::from_degrees(f64::from(longitude) / 1e6).expect("finite angle"),
        Latitude::from_degrees(0.0).expect("zero latitude"),
    );
    PointPosition {
        id: id.into(),
        longitude_microdegrees: longitude,
        tropical_longitude_microdegrees: longitude,
        latitude_microdegrees: 0,
        declination_microdegrees: declination(direction, tt),
        speed_microdegrees_per_day: None,
        motion: None,
        sign: sign_of(longitude),
        house: None,
        model,
        frame: POINT_FRAME.into(),
    }
}

/// The angles as points and the Part of Fortune, from the houses and the
/// luminaries. Either needs calculated houses; the Part also needs the Sun
/// and the Moon.
pub(super) fn from_angles(
    houses: &HouseReceiptV2,
    points: &[PointPosition],
    settings: &PointSettings,
    latitude_microdegrees: Option<i32>,
    tt: JulianDate<TerrestrialTime>,
) -> (Vec<PointPosition>, Vec<OmittedPoint>) {
    let mut added = Vec::new();
    let mut omitted = Vec::new();
    let angles = match &houses.outcome {
        HouseOutcome::Calculated {
            ascendant_microdegrees,
            midheaven_microdegrees,
            ..
        } => Some((*ascendant_microdegrees, *midheaven_microdegrees)),
        HouseOutcome::Unavailable { .. } => None,
    };
    let no_angles = "Needs an ascendant, which needs calculated houses: a known time, a birthplace and a house system";
    if settings.angles_as_points {
        match angles {
            Some((ascendant, midheaven)) => {
                let model = || "house angle".to_string();
                added.push(on_ecliptic("ascendant", ascendant, tt, model()));
                added.push(on_ecliptic("midheaven", midheaven, tt, model()));
                added.push(on_ecliptic(
                    "descendant",
                    (ascendant + HALF_CIRCLE) % FULL_CIRCLE,
                    tt,
                    model(),
                ));
                added.push(on_ecliptic(
                    "imum_coeli",
                    (midheaven + HALF_CIRCLE) % FULL_CIRCLE,
                    tt,
                    model(),
                ));
            },
            None => omitted.extend(ANGLE_POINTS.iter().map(|id| OmittedPoint {
                id: (*id).into(),
                reason: no_angles.into(),
            })),
        }
    }
    if settings.fortune != FortuneChoice::Off {
        let find = |id: &str| points.iter().find(|p| p.id == id);
        match (angles.zip(latitude_microdegrees), find("sun"), find("moon")) {
            (Some(((ascendant, midheaven), latitude)), Some(sun), Some(moon)) => {
                let day = sun_above_horizon(sun, midheaven, latitude, tt);
                let (longitude, model) = fortune(
                    settings.fortune,
                    day,
                    ascendant,
                    sun.longitude_microdegrees,
                    moon.longitude_microdegrees,
                );
                added.push(on_ecliptic(FORTUNE, longitude, tt, model));
            },
            (None, _, _) => omitted.push(OmittedPoint {
                id: FORTUNE.into(),
                reason: no_angles.into(),
            }),
            _ => omitted.push(OmittedPoint {
                id: FORTUNE.into(),
                reason: "Needs the Sun and the Moon among the chart's bodies".into(),
            }),
        }
    }
    (added, omitted)
}

/// Whether the Sun's centre is on or above the horizon, from its altitude:
/// the local sidereal time is the midheaven's right ascension. A test on
/// ecliptic longitude against the ascendant fails above the polar circles,
/// where the midnight Sun would read as night.
fn sun_above_horizon(
    sun: &PointPosition,
    midheaven: u32,
    latitude_microdegrees: i32,
    tt: JulianDate<TerrestrialTime>,
) -> bool {
    let equatorial_of = |longitude: u32, latitude: i32| {
        let direction = Direction::new(
            Longitude::from_degrees(f64::from(longitude) / 1e6).expect("finite angle"),
            Latitude::from_degrees(f64::from(latitude) / 1e6).expect("physical latitude"),
        );
        equatorial::declination_and_right_ascension(direction, tt).into_value()
    };
    let sidereal = equatorial_of(midheaven, 0).longitude().radians();
    let place = equatorial_of(
        sun.tropical_longitude_microdegrees,
        sun.latitude_microdegrees,
    );
    let (right_ascension, declination) = (place.longitude().radians(), place.latitude().radians());
    let phi = (f64::from(latitude_microdegrees) / 1e6).to_radians();
    phi.sin() * declination.sin()
        + phi.cos() * declination.cos() * (sidereal - right_ascension).cos()
        >= 0.0
}

/// The Part of Fortune and the label recording its sect and formula.
pub fn fortune(
    choice: FortuneChoice,
    day: bool,
    ascendant: u32,
    sun: u32,
    moon: u32,
) -> (u32, String) {
    let day_formula = day || choice == FortuneChoice::DayFormulaAlways;
    let longitude = if day_formula {
        (ascendant + moon + FULL_CIRCLE - sun) % FULL_CIRCLE
    } else {
        (ascendant + sun + FULL_CIRCLE - moon) % FULL_CIRCLE
    };
    let sect = if day { "day chart" } else { "night chart" };
    let formula = if day_formula {
        "ascendant + Moon - Sun"
    } else {
        "ascendant + Sun - Moon"
    };
    let rule = match choice {
        FortuneChoice::DayFormulaAlways => "day formula always",
        _ => "by sect",
    };
    (
        longitude,
        format!("Part of Fortune, {rule}: {sect}, {formula}"),
    )
}
