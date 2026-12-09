// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Readings that look from a natal chart to another time: transits now,
//! progressions, returns and synastry beside them. Each record names its
//! natal reading by id, which is that reading's canonical digest, and keeps
//! the natal points it used, so it validates on its own; the store checks
//! the reference against the reading it names.

use serde::{Deserialize, Serialize};

use crate::aspects_v2::AspectPoint;
use crate::chart::{ChartOutcome, ChartPlace, ExactChart};
use crate::civil_time::{self, CivilBirth, CivilTimeBasis, OffsetSource, ResolvedInstant};
use crate::natal::{FoldChoice, NATAL_FACET, NatalOutcome, NatalReading};
use crate::natal_houses::HouseOutcome;
use crate::natal_v2::{NATAL_V2_FACET, NatalReadingV2};

pub mod composite;
pub mod progressions;
pub mod record;
pub mod returns;
pub mod search;
pub mod sources;
pub mod synastry;
pub mod transits;

pub use record::{TimingRecord, WORK_LIMIT, identity, sealed, within_work_limit};

/// The facets of every timing record.
pub const TIMING_FACETS: [&str; 5] = [
    transits::TRANSITS_FACET,
    progressions::PROGRESSIONS_FACET,
    returns::RETURNS_FACET,
    synastry::SYNASTRY_FACET,
    composite::COMPOSITE_FACET,
];

/// The timing records a catalog lists, each kind newest first.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimingCatalog {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transits: Vec<transits::TransitReading>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub progressions: Vec<progressions::ProgressionReading>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub returns: Vec<returns::ReturnReading>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub synastry: Vec<synastry::SynastryReading>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub composites: Vec<composite::CompositeReading>,
}

impl TimingCatalog {
    pub fn is_empty(&self) -> bool {
        self.transits.is_empty()
            && self.progressions.is_empty()
            && self.returns.is_empty()
            && self.synastry.is_empty()
            && self.composites.is_empty()
    }
}

/// The birth instant and place a timing record reads from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NatalBirth {
    pub unix_milliseconds: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latitude_microdegrees: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub longitude_microdegrees: Option<i32>,
    /// The stated time of an approximate birth.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub approximate: bool,
}

/// The birth window of a reading without a birth time, with what its chart
/// computes, so its points can be sampled again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NatalWindow {
    pub start_unix_milliseconds: i64,
    pub end_unix_milliseconds: i64,
    pub points: crate::chart_settings::PointSettings,
    /// The ids the window chart holds, sorted.
    pub ids: Vec<String>,
}

/// The natal angles, when the reading has houses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NatalAngles {
    pub ascendant_microdegrees: u32,
    pub midheaven_microdegrees: u32,
    /// The twelve cusps, for house overlays.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cusps_microdegrees: Option<[u32; 12]>,
}

impl NatalAngles {
    fn of(outcome: &HouseOutcome) -> Option<Self> {
        match outcome {
            HouseOutcome::Calculated {
                ascendant_microdegrees,
                midheaven_microdegrees,
                cusps_microdegrees,
                ..
            } => Some(Self {
                ascendant_microdegrees: *ascendant_microdegrees,
                midheaven_microdegrees: *midheaven_microdegrees,
                cusps_microdegrees: Some(*cusps_microdegrees),
            }),
            HouseOutcome::Unavailable { .. } => None,
        }
    }

    /// Back in tropical longitude, as timing reads every natal point.
    fn tropical(mut self, zodiac: &crate::chart::ZodiacReceipt) -> Self {
        if let Some(shift) = crate::chart::zodiac::shift(zodiac) {
            let back = |value: u32| crate::chart::zodiac::more(value, shift);
            self.ascendant_microdegrees = back(self.ascendant_microdegrees);
            self.midheaven_microdegrees = back(self.midheaven_microdegrees);
            self.cusps_microdegrees = self.cusps_microdegrees.map(|cusps| cusps.map(back));
        }
        self
    }
}

fn birth_of(
    facts: &dramatis::birth::BirthFacts,
    unix_milliseconds: i64,
    approximate: bool,
) -> NatalBirth {
    let place = ChartPlace::of_birth(facts);
    NatalBirth {
        unix_milliseconds,
        latitude_microdegrees: place.map(|p| p.latitude_microdegrees),
        longitude_microdegrees: place.map(|p| p.longitude_microdegrees),
        approximate,
    }
}

/// One natal point as a timing record uses it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NatalPoint {
    pub id: String,
    pub longitude_microdegrees: u32,
    /// First-edition charts keep no declination.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declination_microdegrees: Option<i32>,
}

/// The natal reading a timing record looks from, and the points it used.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NatalReference {
    pub facet: String,
    pub id: String,
    pub persona: String,
    pub subject_label: String,
    /// Sorted by id.
    pub points: Vec<NatalPoint>,
    /// Absent only for a reading over a window without a stated time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birth: Option<NatalBirth>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub angles: Option<NatalAngles>,
    /// The birth window of a reading without a birth time, whose points
    /// are then empty: only returns read from it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<NatalWindow>,
}

impl NatalReference {
    /// The tropical points of a second-edition reading with an exact time,
    /// or the stated-time chart of an approximate one; for a reading over a
    /// window without a stated time, the window alone.
    ///
    /// # Errors
    ///
    /// A reading with no chart.
    pub fn of_v2(reading: &NatalReadingV2) -> Result<Self, String> {
        let (stated, window) = match &reading.chart.outcome {
            ChartOutcome::Window(window) => (
                window.stated.as_deref().map(|s| &s.chart),
                Some(NatalWindow {
                    start_unix_milliseconds: window.window.start.unix_milliseconds,
                    end_unix_milliseconds: window.window.end.unix_milliseconds,
                    points: reading.settings.points.clone(),
                    ids: window.points.iter().map(|point| point.id.clone()).collect(),
                }),
            ),
            _ => (None, None),
        };
        let (chart, approximate): (&ExactChart, bool) = match (reading.exact(), stated, window) {
            (Some(chart), ..) => (chart, false),
            (None, Some(chart), _) => (chart, true),
            (None, None, Some(window)) => {
                return Ok(Self {
                    facet: NATAL_V2_FACET.into(),
                    id: reading.id.clone(),
                    persona: reading.persona.clone(),
                    subject_label: reading.subject_label.clone(),
                    points: Vec::new(),
                    birth: None,
                    angles: None,
                    window: Some(window),
                });
            },
            (None, None, None) => return Err("Timing needs a natal chart".into()),
        };
        let mut points: Vec<NatalPoint> = chart
            .points
            .iter()
            .map(|point| NatalPoint {
                id: point.id.clone(),
                longitude_microdegrees: point.tropical_longitude_microdegrees,
                declination_microdegrees: Some(point.declination_microdegrees),
            })
            .collect();
        points.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Self {
            facet: NATAL_V2_FACET.into(),
            id: reading.id.clone(),
            persona: reading.persona.clone(),
            subject_label: reading.subject_label.clone(),
            points,
            birth: Some(birth_of(
                &reading.birth.facts,
                chart.instant.unix_milliseconds,
                approximate,
            )),
            angles: NatalAngles::of(&chart.houses.outcome)
                .map(|angles| angles.tropical(&chart.zodiac)),
            window: None,
        })
    }

    /// The points of a first-edition reading: its millidegrees times 1,000.
    ///
    /// # Errors
    ///
    /// A reading with no calculated chart.
    pub fn of_v1(reading: &NatalReading) -> Result<Self, String> {
        let NatalOutcome::Calculated {
            chart, resolution, ..
        } = &reading.outcome
        else {
            return Err("Timing needs a calculated natal chart".into());
        };
        let at = chrono::DateTime::parse_from_rfc3339(&resolution.utc)
            .map_err(|e| e.to_string())?
            .timestamp_millis();
        let mut points: Vec<NatalPoint> = chart
            .positions
            .iter()
            .map(|position| NatalPoint {
                id: position.body.clone(),
                longitude_microdegrees: position.longitude_millidegrees * 1000,
                declination_microdegrees: None,
            })
            .collect();
        points.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Self {
            facet: NATAL_FACET.into(),
            id: reading.id.clone(),
            persona: reading.persona.clone(),
            subject_label: reading.subject_label.clone(),
            points,
            birth: Some(birth_of(&reading.birth.facts, at, false)),
            angles: reading
                .houses
                .as_ref()
                .and_then(|houses| NatalAngles::of(&houses.outcome)),
            window: None,
        })
    }

    /// # Errors
    ///
    /// An unknown facet, unsorted or repeated points, or a point out of range.
    pub fn validate(&self) -> Result<(), String> {
        if self.facet != NATAL_FACET && self.facet != NATAL_V2_FACET {
            return Err(format!("{} is not a natal reading", self.facet));
        }
        if self.id.len() != 64 || !self.id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("A natal reference names its reading by its digest".into());
        }
        match (&self.birth, &self.window) {
            (Some(_), None) if !self.points.is_empty() => {},
            (None, Some(window)) if self.points.is_empty() && self.angles.is_none() => {
                if window.start_unix_milliseconds >= window.end_unix_milliseconds {
                    return Err("A natal window must run forward".into());
                }
            },
            _ => {
                return Err(
                    "A natal reference holds a birth time and its points, or a birth window alone"
                        .into(),
                );
            },
        }
        if self.points.windows(2).any(|pair| pair[0].id >= pair[1].id) {
            return Err("Natal points must be sorted and distinct".into());
        }
        if self
            .points
            .iter()
            .any(|point| point.longitude_microdegrees >= 360_000_000)
        {
            return Err("A natal longitude is out of range".into());
        }
        Ok(())
    }

    /// The angles as points, under the ids `ascendant` and `midheaven`.
    pub fn angle_points(&self) -> Vec<(&'static str, u32)> {
        self.angles.map_or_else(Vec::new, |angles| {
            vec![
                ("ascendant", angles.ascendant_microdegrees),
                ("midheaven", angles.midheaven_microdegrees),
            ]
        })
    }

    /// Whether every point carries a declination, so parallels can be found.
    pub fn has_declinations(&self) -> bool {
        self.points
            .iter()
            .all(|point| point.declination_microdegrees.is_some())
    }

    /// The chosen points as fixed aspect points; an empty choice takes all.
    ///
    /// # Errors
    ///
    /// A chosen id the reference does not hold.
    pub fn aspect_points(&self, chosen: &[String]) -> Result<Vec<AspectPoint>, String> {
        let points: Vec<&NatalPoint> = if chosen.is_empty() {
            self.points.iter().collect()
        } else {
            chosen
                .iter()
                .map(|id| {
                    self.points
                        .iter()
                        .find(|point| &point.id == id)
                        .ok_or_else(|| format!("The natal chart has no point {id}"))
                })
                .collect::<Result<_, _>>()?
        };
        Ok(points
            .into_iter()
            .map(|point| AspectPoint {
                id: point.id.clone(),
                longitude_microdegrees: point.longitude_microdegrees,
                declination_microdegrees: point.declination_microdegrees.unwrap_or(0),
                speed_microdegrees_per_day: None,
            })
            .collect())
    }
}

/// A UTC instant resolved as civil time with a stated zero offset.
///
/// # Errors
///
/// An instant outside the calendar's range.
pub fn utc_instant(unix_milliseconds: i64) -> Result<ResolvedInstant, String> {
    let local = chrono::DateTime::from_timestamp_millis(unix_milliseconds)
        .ok_or("An instant outside the calendar")?
        .naive_utc();
    let birth = CivilBirth {
        local,
        zone: None,
        longitude_microdegrees: None,
    };
    let basis = CivilTimeBasis::ExplicitOffset {
        offset_seconds: 0,
        source: OffsetSource::StatedByPerson,
        note: "UTC".into(),
    };
    civil_time::resolve(&birth, &basis, FoldChoice::Refuse)
}

/// Whether a span lies within the range charts accept.
pub fn in_range(start_unix_milliseconds: i64, end_unix_milliseconds: i64) -> bool {
    start_unix_milliseconds < end_unix_milliseconds
        && utc_instant(start_unix_milliseconds).is_ok_and(|i| i.in_chart_range())
        && utc_instant(end_unix_milliseconds).is_ok_and(|i| i.in_chart_range())
}
