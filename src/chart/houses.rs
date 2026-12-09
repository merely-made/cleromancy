// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The chosen house system, its polar fallback, and placements read from the
//! stored integer cusps.

use serde::{Deserialize, Serialize};
use turquet::{
    foundation::{EastLongitude, JulianDate, Latitude, Longitude, TerrestrialTime, UniversalTime1},
    houses::{self, HouseError, Houses},
    observer::EarthOrientation,
};

use super::{ChartPlace, PointPosition, microdegrees, model_label};
use crate::chart_settings::{HouseSettings, HouseSystemChoice, PolarFallback};
use crate::natal_houses::{HouseOutcome, HousePlacement};

pub const HOUSE_MEMBERSHIP: &str =
    "house membership by ecliptic longitude only; ecliptic latitude is ignored";
const NO_PLACE: &str = "No recorded birthplace coordinates. Houses and ascendant require explicit latitude and longitude; no place was inferred.";
const FULL_CIRCLE: i64 = 360_000_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HouseReceiptV2 {
    pub requested: Option<HouseSystemChoice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub used: Option<HouseSystemChoice>,
    pub fallback_applied: bool,
    /// The requested system's error when the fallback ran.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fallback_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    pub earth_rotation: String,
    pub membership: String,
    pub outcome: HouseOutcome,
}

/// The Earth's rotation as the house geometry sees it.
pub(super) enum Rotation<'a> {
    Modelled {
        tt: JulianDate<TerrestrialTime>,
        ut1: JulianDate<UniversalTime1>,
    },
    Observed {
        tt: JulianDate<TerrestrialTime>,
        earth: &'a EarthOrientation,
    },
}

pub(super) fn calculate(
    settings: &HouseSettings,
    place: Option<ChartPlace>,
    rotation: Rotation<'_>,
    earth_rotation: String,
) -> Result<HouseReceiptV2, String> {
    let mut receipt = HouseReceiptV2 {
        requested: settings.system,
        used: None,
        fallback_applied: false,
        fallback_reason: None,
        model: None,
        earth_rotation,
        membership: HOUSE_MEMBERSHIP.into(),
        outcome: HouseOutcome::Unavailable {
            reason: "No house system was chosen.".into(),
        },
    };
    let Some(requested) = settings.system else {
        return Ok(receipt);
    };
    let Some(place) = place else {
        receipt.outcome = HouseOutcome::Unavailable {
            reason: NO_PLACE.into(),
        };
        return Ok(receipt);
    };
    let latitude = Latitude::from_degrees(f64::from(place.latitude_microdegrees) / 1e6)
        .map_err(|e| format!("{e:?}"))?;
    let longitude = EastLongitude::from_degrees(f64::from(place.longitude_microdegrees) / 1e6)
        .map_err(|e| format!("{e:?}"))?;
    let run = |system: HouseSystemChoice| -> Result<Houses, HouseError> {
        match rotation {
            Rotation::Modelled { tt, ut1 } => {
                houses::calculate(tt, ut1, latitude, longitude, system.engine())
            },
            Rotation::Observed { tt, earth } => {
                houses::calculate_observed(tt, earth, latitude, longitude, system.engine())
            },
        }
    };
    let found = match run(requested) {
        Ok(geometry) => Ok((requested, geometry)),
        Err(first) => match &settings.polar_fallback {
            PolarFallback::Refuse {} => Err(format!(
                "{} unavailable: {first}. No alternate house system was substituted.",
                requested.label()
            )),
            PolarFallback::Use { system } => match run(*system) {
                Ok(geometry) => {
                    receipt.fallback_applied = true;
                    receipt.fallback_reason = Some(first.to_string());
                    Ok((*system, geometry))
                },
                Err(second) => Err(format!(
                    "{} unavailable: {first}. The fallback, {}, is unavailable too: {second}.",
                    requested.label(),
                    system.label()
                )),
            },
        },
    };
    receipt.outcome = match found {
        Err(reason) => HouseOutcome::Unavailable { reason },
        Ok((system, geometry)) => {
            receipt.used = Some(system);
            receipt.model = Some(model_label(geometry.model()));
            let angle = |value: Longitude| microdegrees(value.degrees());
            HouseOutcome::Calculated {
                ascendant_microdegrees: angle(geometry.ascendant()),
                midheaven_microdegrees: angle(geometry.midheaven()),
                cusps_microdegrees: geometry.cusps().map(angle),
                placements: Vec::new(),
            }
        },
    };
    Ok(receipt)
}

/// House number 1 to 12 from integer cusps, including a house's leading cusp
/// and excluding the next, by longitude alone.
pub fn house_of(cusps: &[u32; 12], longitude_microdegrees: u32) -> u8 {
    let from_first = |value: u32| (i64::from(value) - i64::from(cusps[0])).rem_euclid(FULL_CIRCLE);
    let delta = from_first(longitude_microdegrees);
    cusps
        .iter()
        .rposition(|&cusp| delta >= from_first(cusp))
        .unwrap_or(0) as u8
        + 1
}

/// Write each point's house into the point and the receipt.
pub(super) fn place(receipt: &mut HouseReceiptV2, points: &mut [PointPosition]) {
    if let HouseOutcome::Calculated {
        cusps_microdegrees,
        placements,
        ..
    } = &mut receipt.outcome
    {
        for point in points.iter_mut() {
            let house = house_of(cusps_microdegrees, point.longitude_microdegrees);
            point.house = Some(house);
            placements.push(HousePlacement {
                body: point.id.clone(),
                house,
            });
        }
    }
}
