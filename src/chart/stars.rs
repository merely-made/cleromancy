// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Fixed stars in a chart: which stars, where each stands at the chart's
//! instant, and which chart points sit on one in longitude. Turquet holds
//! the catalogue and the astrometry; the choice of stars is Cleromancy's.

use serde::{Deserialize, Serialize};
use turquet::foundation::{JulianDate, TerrestrialTime};
use turquet::stars::{Catalogue, apparent_place};

use super::{PointPosition, microdegrees, model_label};

pub const STARS_SCHEMA: &str = "cleromancy.stars/v1";
pub const STARS_METHOD: &str = "cleromancy.stars/turquet-atci13/v1; geocentric apparent place at the chart's TT; contact: shortest longitude separation in the chart's zodiac within the orb, integer microdegrees";
pub const DEFAULT_STAR_ORB_MICRODEGREES: u32 = 1_000_000;
pub const MAX_STAR_ORB_MICRODEGREES: u32 = 10_000_000;
/// The traditional list by IAU name: the fifteen Behenian stars, then
/// Fomalhaut to complete the four royal stars.
pub const TRADITIONAL_STARS: [&str; 16] = [
    "Algol",
    "Alcyone",
    "Aldebaran",
    "Capella",
    "Sirius",
    "Procyon",
    "Regulus",
    "Alkaid",
    "Algorab",
    "Spica",
    "Arcturus",
    "Alphecca",
    "Antares",
    "Vega",
    "Deneb Algedi",
    "Fomalhaut",
];
const FULL_CIRCLE: i64 = 360_000_000;
const HALF_CIRCLE: i64 = 180_000_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StarSettings {
    pub enabled: bool,
    /// Point ids, `star:<catalogue>:<number>`, in catalogue order.
    pub stars: Vec<String>,
    /// Contact orb in longitude.
    pub orb_microdegrees: u32,
}

impl Default for StarSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            stars: Vec::new(),
            orb_microdegrees: DEFAULT_STAR_ORB_MICRODEGREES,
        }
    }
}

impl StarSettings {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// The traditional list, on. A name the catalogue lacks is left out.
    pub fn traditional(catalogue: &Catalogue) -> Self {
        let mut stars: Vec<_> = TRADITIONAL_STARS
            .iter()
            .filter_map(|name| catalogue.named(name))
            .collect();
        stars.sort_by_key(|star| star.number());
        Self {
            enabled: true,
            stars: stars
                .into_iter()
                .map(|star| catalogue.point_id(star))
                .collect(),
            orb_microdegrees: DEFAULT_STAR_ORB_MICRODEGREES,
        }
    }

    /// # Errors
    ///
    /// An orb over the ceiling, or an id the catalogue does not name, or ids
    /// out of catalogue order.
    pub fn validate(&self, catalogue: &Catalogue) -> Result<(), String> {
        if self.orb_microdegrees > MAX_STAR_ORB_MICRODEGREES {
            return Err("A star orb is at most 10 degrees".into());
        }
        let mut last = None;
        for id in &self.stars {
            let star = catalogue
                .by_point_id(id)
                .ok_or_else(|| format!("Unknown star {id}"))?;
            if last.is_some_and(|previous| previous >= star.number()) {
                return Err("Stars must be listed once each, in catalogue order".into());
            }
            last = Some(star.number());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StarReceipt {
    pub schema: String,
    pub method: String,
    /// The catalogue's id, title and version, from its header.
    pub catalogue: String,
    pub model: String,
    pub chart_digest: String,
    pub orb_microdegrees: u32,
    /// In the settings' order.
    pub positions: Vec<StarPosition>,
    /// Sorted by star, then point.
    pub contacts: Vec<StarContact>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StarPosition {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub magnitude_millis: i32,
    /// In the chart's zodiac.
    pub longitude_microdegrees: u32,
    pub tropical_longitude_microdegrees: u32,
    pub latitude_microdegrees: i32,
    pub declination_microdegrees: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StarContact {
    pub star: String,
    pub point: String,
    /// The point's longitude less the star's, wrapped to (-180, 180].
    pub deviation_microdegrees: i32,
}

/// The chart's stars and contacts, or `None` when stars are off.
///
/// # Errors
///
/// Settings the catalogue refuses.
///
/// # Panics
///
/// Never: validated ids name catalogue stars, and an enabled list is not empty.
pub fn receipt(
    settings: &StarSettings,
    catalogue: &Catalogue,
    chart_digest: String,
    tt: JulianDate<TerrestrialTime>,
    zodiac_shift_microdegrees: Option<u32>,
    points: &[PointPosition],
) -> Result<Option<StarReceipt>, String> {
    settings.validate(catalogue)?;
    if !settings.enabled || settings.stars.is_empty() {
        return Ok(None);
    }
    let mut positions = Vec::new();
    let mut model = None;
    for id in &settings.stars {
        let star = catalogue
            .by_point_id(id)
            .expect("validated ids name catalogue stars");
        let place = apparent_place(star, tt);
        model.get_or_insert_with(|| model_label(place.model()));
        let place = place.into_value();
        let tropical = microdegrees(place.ecliptic.longitude().degrees());
        positions.push(StarPosition {
            id: id.clone(),
            name: star.name().map(str::to_string),
            magnitude_millis: (star.magnitude() * 1000.0).round() as i32,
            longitude_microdegrees: in_zodiac(tropical, zodiac_shift_microdegrees),
            tropical_longitude_microdegrees: tropical,
            latitude_microdegrees: signed(place.ecliptic.latitude().degrees()),
            declination_microdegrees: signed(place.equator.latitude().degrees()),
        });
    }
    let contacts = contacts(&positions, points, settings.orb_microdegrees);
    Ok(Some(StarReceipt {
        schema: STARS_SCHEMA.into(),
        method: STARS_METHOD.into(),
        catalogue: label(catalogue),
        model: model.expect("at least one star"),
        chart_digest,
        orb_microdegrees: settings.orb_microdegrees,
        positions,
        contacts,
    }))
}

/// Every chart point within the orb of a star, from the stored integers.
pub fn contacts(
    stars: &[StarPosition],
    points: &[PointPosition],
    orb_microdegrees: u32,
) -> Vec<StarContact> {
    let mut found = Vec::new();
    for star in stars {
        for point in points {
            let gap =
                i64::from(point.longitude_microdegrees) - i64::from(star.longitude_microdegrees);
            let wrapped = (gap + HALF_CIRCLE - 1).rem_euclid(FULL_CIRCLE) - HALF_CIRCLE + 1;
            if wrapped.unsigned_abs() <= u64::from(orb_microdegrees) {
                found.push(StarContact {
                    star: star.id.clone(),
                    point: point.id.clone(),
                    deviation_microdegrees: wrapped as i32,
                });
            }
        }
    }
    found.sort_by(|a, b| (&a.star, &a.point).cmp(&(&b.star, &b.point)));
    found
}

fn label(catalogue: &Catalogue) -> String {
    let field = |key| catalogue.header(key).unwrap_or("unstated");
    format!(
        "{}: {}, version {}",
        catalogue.id(),
        field("title"),
        field("version")
    )
}

fn in_zodiac(tropical: u32, shift: Option<u32>) -> u32 {
    match shift {
        Some(offset) => (i64::from(tropical) - i64::from(offset)).rem_euclid(FULL_CIRCLE) as u32,
        None => tropical,
    }
}

fn signed(degrees: f64) -> i32 {
    (degrees * 1e6).round() as i32
}

#[cfg(test)]
#[path = "stars_tests.rs"]
mod tests;
