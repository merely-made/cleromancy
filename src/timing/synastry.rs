// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Synastry: the aspects from every point of one natal reading to every point
//! of another, with parallels, and where each chart's points fall in the
//! other's houses. A reading over a birth window takes part at hourly
//! samples, and its aspects hold throughout or in part as in its own chart.
//! Validation recomputes the facts from the two references.

use serde::{Deserialize, Serialize};

use super::sources::work_per_evaluation;
use super::{NatalReference, TimingRecord, identity, sealed, within_work_limit};
use crate::aspects_v2::window::{
    WINDOW_SAMPLE_SECONDS, WindowAspectHit, WindowParallelHit, cross_samples,
};
use crate::aspects_v2::{AspectHit, AspectPoint, AspectSettings, ParallelHit, cross};
use crate::chart_settings::ChartSettings;
use crate::recompute::verified_once;

pub const SYNASTRY_FACET: &str = "cleromancy.synastry/v1";
pub const SYNASTRY_METHOD: &str = "cleromancy.aspects/integer-tropical-longitude-orbs/v1 from each point of the first chart to each of the second, no phase; a chart over a birth window at hourly samples from the window's start and at its end, held at every pair of samples or at some; house overlays by the other chart's cusps";
const FULL_CIRCLE: u32 = 360_000_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SynastrySettings {
    pub aspects: AspectSettings,
    /// The ascendant and midheaven take part as points where a chart has them.
    pub angles: bool,
    /// Each chart's points in the other's houses.
    pub overlays: bool,
}

impl SynastrySettings {
    /// The chart settings' aspects, with angles and overlays.
    pub fn new(chart: &ChartSettings) -> Self {
        Self {
            aspects: chart.aspects.clone(),
            angles: true,
            overlays: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    First,
    Second,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HouseOverlay {
    pub point: String,
    /// The chart the point belongs to; the other chart's houses hold it.
    pub of: Side,
    /// Each house the point is seen in, in time order; one for an exact chart.
    pub houses: Vec<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum SynastryAspects {
    /// Both charts at an exact or stated time.
    Exact {
        hits: Vec<AspectHit>,
        parallels: Vec<ParallelHit>,
    },
    /// At least one chart over a birth window.
    Window {
        sample_seconds: u32,
        /// Samples of the first and second chart; 1 for an exact chart.
        samples: [u32; 2],
        hits: Vec<WindowAspectHit>,
        parallels: Vec<WindowParallelHit>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SynastryFacts {
    pub method: String,
    pub aspects: SynastryAspects,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub overlays: Vec<HouseOverlay>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SynastryReading {
    pub schema: String,
    pub id: String,
    pub created_at_ms: u64,
    pub nonce: String,
    pub first: NatalReference,
    pub second: NatalReference,
    pub settings: SynastrySettings,
    pub facts: SynastryFacts,
}

impl SynastryReading {
    /// # Errors
    ///
    /// A reference or setting that does not validate, two references to one
    /// reading or to two personas, or work over the limit.
    pub fn seal(
        first: NatalReference,
        second: NatalReference,
        settings: SynastrySettings,
        created_at_ms: u64,
        nonce: String,
    ) -> Result<Self, String> {
        let (facts, work) = compute(&first, &second, &settings)?;
        within_work_limit(work, true)?;
        let mut reading = Self {
            schema: SYNASTRY_FACET.into(),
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
        if self.schema != SYNASTRY_FACET || !sealed(&self.nonce, &self.id, self) {
            return Err("The synastry reading's seal is broken".into());
        }
        verified_once(&self.id, || {
            let (facts, work) = compute(&self.first, &self.second, &self.settings)?;
            within_work_limit(work, false)?;
            if facts != self.facts {
                return Err("The synastry facts differ from their recomputation".into());
            }
            Ok(())
        })
    }
}

impl TimingRecord for SynastryReading {
    const FACET: &'static str = SYNASTRY_FACET;
    const PATH: &'static str = "synastry";
    const TITLE: &'static str = "Synastry";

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

/// Two references a comparison may join: valid, distinct and of one persona.
///
/// # Errors
///
/// As [`SynastryReading::seal`].
pub fn pair(first: &NatalReference, second: &NatalReference) -> Result<(), String> {
    first.validate()?;
    second.validate()?;
    if first.facet == second.facet && first.id == second.id {
        return Err("Compare two different natal readings".into());
    }
    if first.persona != second.persona {
        return Err("Both natal readings must belong to the acting persona".into());
    }
    Ok(())
}

/// The house of `cusps` holding a longitude: the one whose cusp it has
/// passed and whose next cusp it has not.
pub fn house_of(longitude: u32, cusps: &[u32; 12]) -> Option<u8> {
    (0..12).find_map(|index| {
        let start = cusps[index];
        let span = (cusps[(index + 1) % 12] + FULL_CIRCLE - start) % FULL_CIRCLE;
        let offset = (longitude + FULL_CIRCLE - start) % FULL_CIRCLE;
        (offset < span).then(|| u8::try_from(index + 1).expect("twelve houses"))
    })
}

/// One chart's points at each of its samples: one for an exact chart.
fn samples(natal: &NatalReference, angles: bool) -> Result<Vec<Vec<AspectPoint>>, String> {
    if let Some(window) = &natal.window {
        return crate::chart::window::samples_between(
            window.start_unix_milliseconds,
            window.end_unix_milliseconds,
            &window.points,
            &window.ids,
        );
    }
    let mut points = natal.aspect_points(&[])?;
    if angles {
        for (id, longitude) in natal.angle_points() {
            if !points.iter().any(|point| point.id == id) {
                points.push(AspectPoint {
                    id: id.into(),
                    longitude_microdegrees: longitude,
                    declination_microdegrees: 0,
                    speed_microdegrees_per_day: None,
                });
            }
        }
    }
    Ok(vec![points])
}

/// The ephemeris work of resampling a window chart; none for an exact one.
fn sampling_work(natal: &NatalReference) -> u64 {
    natal.window.as_ref().map_or(0, |window| {
        let span = (window.end_unix_milliseconds - window.start_unix_milliseconds).max(0);
        let samples = span
            .unsigned_abs()
            .div_ceil(u64::from(WINDOW_SAMPLE_SECONDS) * 1000)
            + 1;
        let per_sample: u64 = window.ids.iter().map(|id| work_per_evaluation(id)).sum();
        samples * per_sample
    })
}

fn overlays(of: Side, points: &[Vec<AspectPoint>], other: &NatalReference) -> Vec<HouseOverlay> {
    let Some(cusps) = other.angles.and_then(|angles| angles.cusps_microdegrees) else {
        return Vec::new();
    };
    let Some(first) = points.first() else {
        return Vec::new();
    };
    first
        .iter()
        .filter(|point| point.id != "ascendant" && point.id != "midheaven")
        .map(|point| {
            let mut houses: Vec<u8> = Vec::new();
            for sample in points {
                if let Some(house) = sample
                    .iter()
                    .find(|p| p.id == point.id)
                    .and_then(|p| house_of(p.longitude_microdegrees, &cusps))
                    && houses.last() != Some(&house)
                {
                    houses.push(house);
                }
            }
            HouseOverlay {
                point: point.id.clone(),
                of,
                houses,
            }
        })
        .collect()
}

/// The facts and the ephemeris work they took.
fn compute(
    first: &NatalReference,
    second: &NatalReference,
    settings: &SynastrySettings,
) -> Result<(SynastryFacts, u64), String> {
    pair(first, second)?;
    settings.aspects.validate()?;
    let work = sampling_work(first) + sampling_work(second);
    within_work_limit(work, false)?;
    let (a, b) = (
        samples(first, settings.angles)?,
        samples(second, settings.angles)?,
    );
    let declinations = first.has_declinations() && second.has_declinations();
    let aspects = if first.window.is_none() && second.window.is_none() {
        let (hits, parallels) = cross(&settings.aspects, &a[0], &b[0], declinations)?;
        SynastryAspects::Exact { hits, parallels }
    } else {
        let (hits, parallels) = cross_samples(&settings.aspects, &a, &b, declinations)?;
        let count = |s: &[Vec<AspectPoint>]| u32::try_from(s.len()).unwrap_or(u32::MAX);
        SynastryAspects::Window {
            sample_seconds: WINDOW_SAMPLE_SECONDS,
            samples: [count(&a), count(&b)],
            hits,
            parallels,
        }
    };
    let overlays = if settings.overlays {
        let mut both = overlays(Side::First, &a, second);
        both.extend(overlays(Side::Second, &b, first));
        both
    } else {
        Vec::new()
    };
    Ok((
        SynastryFacts {
            method: SYNASTRY_METHOD.into(),
            aspects,
            overlays,
        },
        work,
    ))
}

#[cfg(test)]
mod tests {
    use super::house_of;

    #[test]
    fn houses_wrap_through_aries() {
        let degree = 1_000_000;
        let cusps: [u32; 12] = std::array::from_fn(|i| ((300 + 30 * i as u32) % 360) * degree);
        assert_eq!(house_of(300 * degree, &cusps), Some(1));
        assert_eq!(house_of(359 * degree, &cusps), Some(2));
        assert_eq!(house_of(0, &cusps), Some(3));
        assert_eq!(house_of(299 * degree, &cusps), Some(12));
    }
}
