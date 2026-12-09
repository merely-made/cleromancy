// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Transits: the sky at an instant against a natal chart, or every time
//! over a window that a moving point enters orb of, reaches or leaves an
//! aspect to a natal point. Validation recomputes the facts from the inputs.

use serde::{Deserialize, Serialize};

use super::search::{self, Span, StoppedPoint, TRANSIT_SEARCH_METHOD, TransitEvent};
use super::sources::MovingPoint;
use super::sources::work_per_evaluation;
use super::{NatalReference, TimingRecord, identity, in_range, sealed, within_work_limit};
use crate::aspects_v2::{self, AspectHit, AspectPoint, AspectSettings, ParallelHit};
use crate::chart::{self, ChartOutcome, ChartPlace, ChartReceipt};
use crate::chart_settings::{APPARENT_POINTS, ChartSettings};
use crate::civil_time::ResolvedInstant;
use crate::recompute::verified_once;

pub const TRANSITS_FACET: &str = "cleromancy.transits/v1";
pub const TRANSIT_ASPECTS_METHOD: &str = "Cleromancy cross-aspects from transiting points to fixed natal points; natal points have no speed";
const DAY_MILLISECONDS: i64 = 86_400_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransitSettings {
    /// Moving point ids; empty takes the ten bodies.
    pub transiting: Vec<String>,
    /// Natal point ids; empty takes every point the natal chart holds.
    pub natal_points: Vec<String>,
    pub aspects: AspectSettings,
    /// Sampling step for the Moon and the osculating lunar points, at most a
    /// day.
    pub step_seconds: u32,
    /// Sampling step for the Sun, the planets and the mean lunar points, at
    /// most a day.
    pub planet_step_seconds: u32,
    /// Width of each reported interval, at most either step.
    pub tolerance_seconds: u32,
    /// The longest window a search accepts.
    pub longest_window_days: u32,
}

impl Default for TransitSettings {
    fn default() -> Self {
        Self {
            transiting: Vec::new(),
            natal_points: Vec::new(),
            aspects: crate::chart_settings::modern_western().aspects,
            step_seconds: 21_600,
            planet_step_seconds: 86_400,
            tolerance_seconds: 60,
            longest_window_days: 366,
        }
    }
}

impl TransitSettings {
    /// # Errors
    ///
    /// Invalid aspects, a step or tolerance out of range, or a repeated or
    /// unknown moving point.
    pub fn validate(&self) -> Result<(), String> {
        self.aspects.validate()?;
        if !(60..=86_400).contains(&self.step_seconds)
            || !(60..=86_400).contains(&self.planet_step_seconds)
        {
            return Err("A transit step runs from a minute to a day".into());
        }
        if self.tolerance_seconds == 0
            || self.tolerance_seconds > self.step_seconds.min(self.planet_step_seconds)
        {
            return Err("A transit tolerance runs from a second to the step".into());
        }
        if !(1..=36_600).contains(&self.longest_window_days) {
            return Err("The longest transit window runs from a day to a century".into());
        }
        for list in [&self.transiting, &self.natal_points] {
            let mut sorted = list.clone();
            sorted.sort();
            sorted.dedup();
            if sorted.len() != list.len() {
                return Err("A transit point is named twice".into());
            }
        }
        for id in &self.transiting {
            MovingPoint::new(id)?;
        }
        Ok(())
    }

    /// The sampling step for one moving point.
    pub fn step_for(&self, id: &str) -> u32 {
        if crate::timing::sources::FAST_POINTS.contains(&id) {
            self.step_seconds
        } else {
            self.planet_step_seconds
        }
    }

    fn moving_ids(&self) -> Vec<String> {
        if self.transiting.is_empty() {
            APPARENT_POINTS.iter().map(|id| (*id).to_string()).collect()
        } else {
            self.transiting.clone()
        }
    }
}

/// A place given for a snapshot's houses, east-positive.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransitPlace {
    pub label: String,
    pub latitude_microdegrees: i32,
    pub longitude_microdegrees: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TransitForm {
    Snapshot {
        instant: ResolvedInstant,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        place: Option<TransitPlace>,
        chart: Box<ChartSettings>,
    },
    Search {
        start_unix_milliseconds: i64,
        end_unix_milliseconds: i64,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TransitFacts {
    Snapshot {
        chart: Box<ChartReceipt>,
        method: String,
        hits: Vec<AspectHit>,
        parallels: Vec<ParallelHit>,
    },
    Search {
        method: String,
        events: Vec<TransitEvent>,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        stopped: Vec<StoppedPoint>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TransitReading {
    pub schema: String,
    pub id: String,
    pub created_at_ms: u64,
    pub nonce: String,
    pub natal: NatalReference,
    pub settings: TransitSettings,
    pub form: TransitForm,
    pub facts: TransitFacts,
}

impl TransitReading {
    /// Compute and seal a transit reading.
    ///
    /// # Errors
    ///
    /// Invalid settings, a window out of range or too long, or a snapshot
    /// instant without a chart.
    pub fn seal(
        natal: NatalReference,
        settings: TransitSettings,
        form: TransitForm,
        created_at_ms: u64,
        nonce: String,
    ) -> Result<Self, String> {
        let (facts, work) = compute(&natal, &settings, &form)?;
        within_work_limit(work, true)?;
        let mut value = Self {
            schema: TRANSITS_FACET.into(),
            id: String::new(),
            created_at_ms,
            nonce,
            natal,
            settings,
            form,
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
        if self.schema != TRANSITS_FACET || !sealed(&self.nonce, &self.id, self) {
            return Err("invalid transit reading identity".into());
        }
        verified_once(&self.id, || {
            let (facts, work) = compute(&self.natal, &self.settings, &self.form)?;
            within_work_limit(work, false)?;
            if facts == self.facts {
                Ok(())
            } else {
                Err("Transit facts differ from their inputs".into())
            }
        })
    }
}

impl TimingRecord for TransitReading {
    const FACET: &'static str = TRANSITS_FACET;
    const PATH: &'static str = "transits";
    const TITLE: &'static str = "Transits";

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
        TransitReading::validate(self)
    }
}

/// The facts and the work they took.
fn compute(
    natal: &NatalReference,
    settings: &TransitSettings,
    form: &TransitForm,
) -> Result<(TransitFacts, u64), String> {
    natal.validate()?;
    settings.validate()?;
    if natal.birth.is_none() {
        return Err("Transits need a natal chart at an exact or stated time".into());
    }
    let fixed = natal.aspect_points(&settings.natal_points)?;
    match form {
        TransitForm::Snapshot {
            instant,
            place,
            chart: chart_settings,
        } => {
            if !instant.in_chart_range() {
                return Err("A transit instant must lie from 1885 to 2098".into());
            }
            let place = place.as_ref().map(|place| ChartPlace {
                latitude_microdegrees: place.latitude_microdegrees,
                longitude_microdegrees: place.longitude_microdegrees,
            });
            let receipt = chart::exact(instant, place, chart_settings, None)?;
            let ChartOutcome::Exact(exact) = &receipt.outcome else {
                return Err("A transit snapshot needs a chart at its instant".into());
            };
            let moving: Vec<AspectPoint> = exact
                .points
                .iter()
                .filter(|point| {
                    settings.transiting.is_empty() || settings.transiting.contains(&point.id)
                })
                .map(|point| AspectPoint {
                    id: point.id.clone(),
                    longitude_microdegrees: point.tropical_longitude_microdegrees,
                    declination_microdegrees: point.declination_microdegrees,
                    speed_microdegrees_per_day: point.speed_microdegrees_per_day,
                })
                .collect();
            let (hits, parallels) =
                aspects_v2::cross(&settings.aspects, &moving, &fixed, natal.has_declinations())?;
            // One chart: negligible beside any search.
            Ok((
                TransitFacts::Snapshot {
                    chart: Box::new(receipt),
                    method: TRANSIT_ASPECTS_METHOD.into(),
                    hits,
                    parallels,
                },
                0,
            ))
        },
        TransitForm::Search {
            start_unix_milliseconds: start,
            end_unix_milliseconds: end,
        } => {
            if !in_range(*start, *end) {
                return Err("A transit window must run forward from 1885 to 2098".into());
            }
            if end - start > i64::from(settings.longest_window_days) * DAY_MILLISECONDS {
                return Err(format!(
                    "This window is longer than the {} days the settings allow",
                    settings.longest_window_days
                ));
            }
            let mut events = Vec::new();
            let mut stopped = Vec::new();
            let mut work = 0;
            for id in settings.moving_ids() {
                let span = Span::new(
                    *start,
                    *end,
                    settings.step_for(&id),
                    settings.tolerance_seconds,
                )?;
                let moving = MovingPoint::new(&id)?;
                let found = search::events_for(&moving, &fixed, &settings.aspects, &span);
                work += moving.evaluations() * work_per_evaluation(&id);
                match found {
                    Ok(found) => events.extend(found),
                    Err(reason) => stopped.push(StoppedPoint { id, reason }),
                }
            }
            search::sort(&mut events);
            Ok((
                TransitFacts::Search {
                    method: TRANSIT_SEARCH_METHOD.into(),
                    events,
                    stopped,
                },
                work,
            ))
        },
    }
}
