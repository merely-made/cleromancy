// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Composite charts of two natal readings with exact times. A midpoint
//! composite takes each pair of points' midpoint on the shorter arc; a pair
//! exactly opposite takes the first chart's longitude plus 90 degrees and is
//! flagged. Its angles are the midpoints of the two charts' angles, or the
//! midpoint midheaven with the ascendant derived at a chosen latitude; an
//! ascendant on the far side of its midheaven is kept and flagged, never
//! flipped. A Davison chart is an ordinary chart at the midpoint in time of
//! the two births and the great-circle midpoint of their places.

use serde::{Deserialize, Serialize};
use turquet::foundation::{Latitude, Longitude};
use turquet::houses::{ascendant_at, sidereal_angle_of_midheaven};
use turquet::timescale;

use super::synastry::pair;
use super::{NatalBirth, NatalReference, TimingRecord, identity, sealed, utc_instant};
use crate::aspects_v2::{self, AspectHit, AspectPoint, AspectReceiptV2};
use crate::chart::{self, ChartOutcome, ChartPlace, ChartReceipt};
use crate::chart_settings::ChartSettings;
use crate::recompute::verified_once;

pub const COMPOSITE_FACET: &str = "cleromancy.composite/v1";
pub const MIDPOINT_METHOD: &str = "integer microdegree midpoint of each pair on the shorter arc, a pair exactly opposite at the first longitude plus 90 degrees; aspects within the composite without phase or parallels";
pub const DAVISON_METHOD: &str = "chart at the midpoint in time of the two births, cast at the normalised mean of the two places' unit vectors";
const FULL: i64 = 360_000_000;
const HALF: i64 = 180_000_000;
const QUARTER: i64 = 90_000_000;
const MICRO: f64 = 1e6;
/// Angles are composed apart from the points.
const ANGLE_IDS: [&str; 4] = ["ascendant", "midheaven", "descendant", "imum_coeli"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CompositeMethod {
    Midpoint,
    Davison,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AscendantLatitude {
    First,
    Second,
    Mean,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CompositeAngles {
    /// The midpoints of the two ascendants and of the two midheavens.
    Midpoints,
    /// The midpoint midheaven, and the ascendant it gives at a latitude.
    DerivedAscendant { latitude: AscendantLatitude },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompositeSettings {
    pub method: CompositeMethod,
    pub angles: CompositeAngles,
    /// Points, houses and aspects for a Davison chart; aspects for a
    /// midpoint composite.
    pub chart: ChartSettings,
}

impl CompositeSettings {
    pub fn new(method: CompositeMethod, chart: &ChartSettings) -> Self {
        Self {
            method,
            angles: CompositeAngles::Midpoints,
            chart: chart.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompositePoint {
    pub id: String,
    pub longitude_microdegrees: u32,
    /// The pair stood exactly opposite.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub opposed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompositeAngleFacts {
    pub ascendant_microdegrees: u32,
    pub midheaven_microdegrees: u32,
    /// The latitude a derived ascendant was found at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latitude_microdegrees: Option<i32>,
    /// The ascendant lies outside the half circle east of the midheaven,
    /// nearer where the descendant would be.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub far_side: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CompositeFacts {
    Midpoint {
        method: String,
        /// Sorted by id.
        points: Vec<CompositePoint>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        angles: Option<CompositeAngleFacts>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        angles_unavailable: Option<String>,
        aspects: Vec<AspectHit>,
    },
    Davison {
        method: String,
        unix_milliseconds: i64,
        latitude_microdegrees: i32,
        longitude_microdegrees: i32,
        chart: Box<ChartReceipt>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        aspects: Option<AspectReceiptV2>,
    },
    Unavailable {
        reason: String,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompositeReading {
    pub schema: String,
    pub id: String,
    pub created_at_ms: u64,
    pub nonce: String,
    pub first: NatalReference,
    pub second: NatalReference,
    pub settings: CompositeSettings,
    pub facts: CompositeFacts,
}

impl CompositeReading {
    /// # Errors
    ///
    /// References that cannot be joined, or either without an exact time.
    pub fn seal(
        first: NatalReference,
        second: NatalReference,
        settings: CompositeSettings,
        created_at_ms: u64,
        nonce: String,
    ) -> Result<Self, String> {
        let facts = compute(&first, &second, &settings)?;
        let mut reading = Self {
            schema: COMPOSITE_FACET.into(),
            id: String::new(),
            created_at_ms,
            nonce,
            first,
            second,
            settings,
            facts,
        };
        reading.id = identity(&reading);
        Ok(reading)
    }

    pub fn address(&self) -> String {
        <Self as TimingRecord>::address(self)
    }

    /// # Errors
    ///
    /// A broken seal or facts that differ from their recomputation.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != COMPOSITE_FACET || !sealed(&self.nonce, &self.id, self) {
            return Err("The composite reading's seal is broken".into());
        }
        verified_once(&self.id, || {
            if compute(&self.first, &self.second, &self.settings)? != self.facts {
                return Err("The composite facts differ from their recomputation".into());
            }
            Ok(())
        })
    }
}

impl TimingRecord for CompositeReading {
    const FACET: &'static str = COMPOSITE_FACET;
    const PATH: &'static str = "composite";
    const TITLE: &'static str = "Composite";

    fn id(&self) -> &str {
        &self.id
    }

    fn created_at_ms(&self) -> u64 {
        self.created_at_ms
    }

    fn natal(&self) -> Vec<&NatalReference> {
        vec![&self.first, &self.second]
    }

    fn validate(&self) -> Result<(), String> {
        Self::validate(self)
    }
}

/// The midpoint of two longitudes on the shorter arc, and whether they stood
/// exactly opposite, when it is the first plus 90 degrees.
pub fn midpoint(first: u32, second: u32) -> (u32, bool) {
    let (a, b) = (i64::from(first), i64::from(second));
    if (b - a).rem_euclid(FULL) == HALF {
        return (((a + QUARTER) % FULL) as u32, true);
    }
    let sum = if (a - b).abs() > HALF {
        a + b + FULL
    } else {
        a + b
    };
    (((sum / 2) % FULL) as u32, false)
}

/// The great-circle midpoint of two places as (latitude, longitude) in
/// microdegrees, east positive; none for antipodes.
pub fn great_circle_midpoint(a: (i32, i32), b: (i32, i32)) -> Option<(i32, i32)> {
    let unit = |(latitude, longitude): (i32, i32)| {
        let (phi, lambda) = (
            (f64::from(latitude) / MICRO).to_radians(),
            (f64::from(longitude) / MICRO).to_radians(),
        );
        [
            phi.cos() * lambda.cos(),
            phi.cos() * lambda.sin(),
            phi.sin(),
        ]
    };
    let (u, v) = (unit(a), unit(b));
    let sum = [u[0] + v[0], u[1] + v[1], u[2] + v[2]];
    let norm = (sum[0] * sum[0] + sum[1] * sum[1] + sum[2] * sum[2]).sqrt();
    if norm < 1e-9 {
        return None;
    }
    let latitude = (sum[2] / norm).asin().to_degrees();
    let mut longitude = (sum[1].atan2(sum[0]).to_degrees() * MICRO).round() as i64;
    if longitude <= -HALF {
        longitude += FULL;
    }
    Some(((latitude * MICRO).round() as i32, longitude as i32))
}

fn exact_birth(natal: &NatalReference) -> Result<&NatalBirth, String> {
    match &natal.birth {
        Some(birth) if !birth.approximate && natal.window.is_none() => Ok(birth),
        _ => Err(format!(
            "A composite needs both births at an exact time; {} has none",
            natal.subject_label
        )),
    }
}

fn compute(
    first: &NatalReference,
    second: &NatalReference,
    settings: &CompositeSettings,
) -> Result<CompositeFacts, String> {
    pair(first, second)?;
    settings.chart.validate()?;
    let births = (exact_birth(first)?, exact_birth(second)?);
    match settings.method {
        CompositeMethod::Midpoint => midpoint_chart(first, second, births, settings),
        CompositeMethod::Davison => davison(births, settings),
    }
}

fn middle_instant(a: i64, b: i64) -> i64 {
    a + (b - a).div_euclid(2)
}

fn midpoint_chart(
    first: &NatalReference,
    second: &NatalReference,
    births: (&NatalBirth, &NatalBirth),
    settings: &CompositeSettings,
) -> Result<CompositeFacts, String> {
    let points: Vec<CompositePoint> = first
        .points
        .iter()
        .filter(|point| !ANGLE_IDS.contains(&point.id.as_str()))
        .filter_map(|a| {
            let b = second.points.iter().find(|b| b.id == a.id)?;
            let (longitude, opposed) = midpoint(a.longitude_microdegrees, b.longitude_microdegrees);
            Some(CompositePoint {
                id: a.id.clone(),
                longitude_microdegrees: longitude,
                opposed,
            })
        })
        .collect();
    let (angles, angles_unavailable) = match composite_angles(first, second, births, settings) {
        Ok(angles) => (Some(angles), None),
        Err(reason) => (None, Some(reason)),
    };
    let mut aspect_points: Vec<AspectPoint> = points
        .iter()
        .map(|point| AspectPoint {
            id: point.id.clone(),
            longitude_microdegrees: point.longitude_microdegrees,
            declination_microdegrees: 0,
            speed_microdegrees_per_day: None,
        })
        .collect();
    if let Some(angles) = angles
        .as_ref()
        .filter(|_| settings.chart.points.angles_as_points)
    {
        for (id, longitude) in [
            ("ascendant", angles.ascendant_microdegrees),
            ("midheaven", angles.midheaven_microdegrees),
        ] {
            aspect_points.push(AspectPoint {
                id: id.into(),
                longitude_microdegrees: longitude,
                declination_microdegrees: 0,
                speed_microdegrees_per_day: None,
            });
        }
    }
    let mut aspect_settings = settings.chart.aspects.clone();
    aspect_settings.parallels.enabled = false;
    let (aspects, _) = aspects_v2::derive(&aspect_settings, &aspect_points)?;
    Ok(CompositeFacts::Midpoint {
        method: MIDPOINT_METHOD.into(),
        points,
        angles,
        angles_unavailable,
        aspects,
    })
}

fn composite_angles(
    first: &NatalReference,
    second: &NatalReference,
    (a, b): (&NatalBirth, &NatalBirth),
    settings: &CompositeSettings,
) -> Result<CompositeAngleFacts, String> {
    let (Some(x), Some(y)) = (first.angles, second.angles) else {
        return Err("Both charts need houses for composite angles".into());
    };
    let (midheaven, _) = midpoint(x.midheaven_microdegrees, y.midheaven_microdegrees);
    let (ascendant, latitude) = match settings.angles {
        CompositeAngles::Midpoints => (
            midpoint(x.ascendant_microdegrees, y.ascendant_microdegrees).0,
            None,
        ),
        CompositeAngles::DerivedAscendant { latitude } => {
            let phi = match latitude {
                AscendantLatitude::First => a.latitude_microdegrees,
                AscendantLatitude::Second => b.latitude_microdegrees,
                AscendantLatitude::Mean => a
                    .latitude_microdegrees
                    .zip(b.latitude_microdegrees)
                    .map(|(p, q)| ((i64::from(p) + i64::from(q)) / 2) as i32),
            }
            .ok_or("The chosen latitude needs a recorded birthplace")?;
            // The obliquity of the midpoint in time.
            let tt = timescale::scales_at(
                middle_instant(a.unix_milliseconds, b.unix_milliseconds),
                None,
            )
            .map_err(|e| e.to_string())?
            .tt();
            let obliquity = turquet::orientation::true_obliquity(tt).into_value();
            let mc = Longitude::from_degrees(f64::from(midheaven) / MICRO)
                .map_err(|e| format!("{e:?}"))?;
            let latitude_angle =
                Latitude::from_degrees(f64::from(phi) / MICRO).map_err(|e| format!("{e:?}"))?;
            let ascendant = ascendant_at(
                sidereal_angle_of_midheaven(mc, obliquity),
                obliquity,
                latitude_angle,
            )
            .map_err(|e| format!("No composite ascendant: {e}"))?;
            (
                ((ascendant.degrees() * MICRO).round() as i64).rem_euclid(FULL) as u32,
                Some(phi),
            )
        },
    };
    let east = (i64::from(ascendant) - i64::from(midheaven)).rem_euclid(FULL);
    Ok(CompositeAngleFacts {
        ascendant_microdegrees: ascendant,
        midheaven_microdegrees: midheaven,
        latitude_microdegrees: latitude,
        far_side: east == 0 || east >= HALF,
    })
}

fn davison(
    (a, b): (&NatalBirth, &NatalBirth),
    settings: &CompositeSettings,
) -> Result<CompositeFacts, String> {
    let place = |birth: &NatalBirth| {
        birth
            .latitude_microdegrees
            .zip(birth.longitude_microdegrees)
    };
    let (Some(p), Some(q)) = (place(a), place(b)) else {
        return Ok(CompositeFacts::Unavailable {
            reason: "A Davison chart needs both birthplaces".into(),
        });
    };
    let Some((latitude, longitude)) = great_circle_midpoint(p, q) else {
        return Ok(CompositeFacts::Unavailable {
            reason: "The two birthplaces are antipodal, so they have no single midpoint".into(),
        });
    };
    let at = middle_instant(a.unix_milliseconds, b.unix_milliseconds);
    let receipt = chart::exact(
        &utc_instant(at)?,
        Some(ChartPlace {
            latitude_microdegrees: latitude,
            longitude_microdegrees: longitude,
        }),
        &settings.chart,
        None,
    )?;
    let aspects = match &receipt.outcome {
        ChartOutcome::Exact(exact) => Some(aspects_v2::receipt(
            &settings.chart.aspects,
            receipt.digest(),
            &exact.aspect_points(),
        )?),
        _ => None,
    };
    Ok(CompositeFacts::Davison {
        method: DAVISON_METHOD.into(),
        unix_milliseconds: at,
        latitude_microdegrees: latitude,
        longitude_microdegrees: longitude,
        chart: Box::new(receipt),
        aspects,
    })
}

#[cfg(test)]
mod tests {
    use super::{great_circle_midpoint, midpoint};

    const DEG: u32 = 1_000_000;

    #[test]
    fn midpoints_take_the_shorter_arc_and_flag_opposites() {
        assert_eq!(midpoint(10 * DEG, 20 * DEG), (15 * DEG, false));
        assert_eq!(midpoint(350 * DEG, 10 * DEG), (0, false));
        assert_eq!(midpoint(10 * DEG, 350 * DEG), (0, false));
        assert_eq!(midpoint(359_999_999, 1), (0, false));
        assert_eq!(midpoint(355 * DEG, 15 * DEG), (5 * DEG, false));
        // An odd gap rounds down, whichever chart is first.
        assert_eq!(midpoint(0, 3), midpoint(3, 0));
        assert_eq!(midpoint(100 * DEG, 280 * DEG), (190 * DEG, true));
        assert_eq!(midpoint(280 * DEG, 100 * DEG), (10 * DEG, true));
        assert_eq!(midpoint(300 * DEG, 120 * DEG), (30 * DEG, true));
    }

    #[test]
    fn great_circle_midpoints_cross_the_date_line_and_refuse_antipodes() {
        // Along the equator.
        assert_eq!(
            great_circle_midpoint((0, 10_000_000), (0, 30_000_000)),
            Some((0, 20_000_000))
        );
        // Across the date line: Fiji to Samoa, through 180 degrees.
        let (latitude, longitude) =
            great_circle_midpoint((-18_000_000, 178_000_000), (-14_000_000, -172_000_000)).unwrap();
        assert!((-16_100_000..-15_900_000).contains(&latitude), "{latitude}");
        assert!(
            longitude > 176_000_000 || longitude < -176_000_000,
            "{longitude}"
        );
        // New York to London, about 52.4 N 41.3 W by the haversine midpoint.
        let (latitude, longitude) =
            great_circle_midpoint((40_712_800, -74_006_000), (51_507_400, -127_800)).unwrap();
        assert!((52_300_000..52_500_000).contains(&latitude), "{latitude}");
        assert!(
            (-41_500_000..-41_100_000).contains(&longitude),
            "{longitude}"
        );
        assert_eq!(
            great_circle_midpoint((40_000_000, -74_000_000), (-40_000_000, 106_000_000)),
            None
        );
    }
}
