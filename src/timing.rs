// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Readings that look from a natal chart to another time: transits now,
//! progressions, returns and synastry beside them. Each record names its
//! natal reading by id, which is that reading's canonical digest, and keeps
//! the natal points it used, so it validates on its own; the store checks
//! the reference against the reading it names.

use serde::{Deserialize, Serialize};

use crate::aspects_v2::AspectPoint;
use crate::civil_time::{self, CivilBirth, CivilTimeBasis, OffsetSource, ResolvedInstant};
use crate::natal::{FoldChoice, NATAL_FACET, NatalOutcome, NatalReading};
use crate::natal_v2::{NATAL_V2_FACET, NatalReadingV2};

pub mod search;
pub mod sources;
pub mod transits;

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
}

impl NatalReference {
    /// The tropical points of a second-edition reading with an exact time.
    ///
    /// # Errors
    ///
    /// A reading read over a window or with no chart.
    pub fn of_v2(reading: &NatalReadingV2) -> Result<Self, String> {
        let chart = reading.exact().ok_or(
            "Timing needs a natal chart at an exact time; this reading covers a window or has no chart",
        )?;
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
        })
    }

    /// The points of a first-edition reading: its millidegrees times 1,000.
    ///
    /// # Errors
    ///
    /// A reading with no calculated chart.
    pub fn of_v1(reading: &NatalReading) -> Result<Self, String> {
        let NatalOutcome::Calculated { chart, .. } = &reading.outcome else {
            return Err("Timing needs a calculated natal chart".into());
        };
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
        if self.points.is_empty() {
            return Err("A natal reference needs its points".into());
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
