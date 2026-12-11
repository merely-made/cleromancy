// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The second natal edition: a birth from 1885 to 2098 on a recorded civil
//! time basis, sealed with a full copy of the chart settings it used.
//! Inputs, numerical facts and interpretation are separate fields, and
//! validation recomputes every fact from the inputs. An unknown or
//! approximate birth time is read over the window it allows.

use dramatis::birth::BirthTime;
use personal_facts::BirthResource;
use serde::{Deserialize, Serialize};

use crate::aspects_v2::window::{AspectHold, WindowAspectReceipt, window_receipt};
use crate::aspects_v2::{self, AspectReceiptV2, major_kind};
use crate::chart::stars::StarReceipt;
use crate::chart::{self, ChartOutcome, ChartPlace, ChartReceipt};
use crate::chart_settings::ChartSettings;
use crate::civil_time::window::{self, WindowResolution};
use crate::civil_time::{self, CivilBirth, CivilTimeBasis, ResolvedInstant};
use crate::natal::{FoldChoice, NatalPrompt};
use crate::natal_cap::{MotionClass, OrientationSnapshot};
use crate::{AstrologyAspect, AstrologyPlacement};

pub const NATAL_V2_FACET: &str = "cleromancy.natal-reading/v2";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NatalReadingV2 {
    pub schema: String,
    pub id: String,
    pub created_at_ms: u64,
    pub nonce: String,
    pub persona: String,
    pub subject_label: String,
    pub birth: BirthResource,
    pub question: String,
    pub time_basis: CivilTimeBasis,
    pub fold: FoldChoice,
    pub settings: ChartSettings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orientation: Option<OrientationSnapshot>,
    pub chart: ChartReceipt,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aspects: Option<AspectReceiptV2>,
    /// Aspects over the window an unknown or approximate time allows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_aspects: Option<WindowAspectReceipt>,
    /// Fixed stars and their contacts, for an exact chart with stars on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stars: Option<StarReceipt>,
    pub prompts: PromptReceipt,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PromptReceipt {
    pub edition: String,
    pub edition_digest: String,
    pub prompts: Vec<NatalPrompt>,
}

/// Everything a person chooses before a reading is sealed.
#[derive(Clone, Debug)]
pub struct NatalDraft {
    pub persona: String,
    pub subject_label: String,
    pub birth: BirthResource,
    pub question: String,
    pub time_basis: CivilTimeBasis,
    pub fold: FoldChoice,
    pub settings: ChartSettings,
    pub orientation: Option<OrientationSnapshot>,
    pub created_at_ms: u64,
    pub nonce: String,
}

struct Facts {
    chart: ChartReceipt,
    aspects: Option<AspectReceiptV2>,
    window_aspects: Option<WindowAspectReceipt>,
    stars: Option<StarReceipt>,
    prompts: PromptReceipt,
}

impl NatalReadingV2 {
    /// Compute and seal a reading.
    ///
    /// # Errors
    ///
    /// Any refused input: a changed birth snapshot, an unknown birth time, a
    /// civil time the basis cannot resolve, or invalid settings.
    pub fn seal(draft: NatalDraft) -> Result<Self, String> {
        let facts = compute(
            &draft.birth,
            &draft.time_basis,
            draft.fold,
            &draft.settings,
            draft.orientation.as_ref(),
            None,
        )?;
        let mut value = Self {
            schema: NATAL_V2_FACET.into(),
            id: String::new(),
            created_at_ms: draft.created_at_ms,
            nonce: draft.nonce,
            persona: draft.persona,
            subject_label: draft.subject_label,
            birth: draft.birth,
            question: draft.question,
            time_basis: draft.time_basis,
            fold: draft.fold,
            settings: draft.settings,
            orientation: draft.orientation,
            chart: facts.chart,
            aspects: facts.aspects,
            window_aspects: facts.window_aspects,
            stars: facts.stars,
            prompts: facts.prompts,
        };
        value.id = value.identity();
        value.validate()?;
        Ok(value)
    }

    fn identity(&self) -> String {
        let mut value = serde_json::to_value(self).expect("serializable natal reading");
        value.as_object_mut().expect("a record").remove("id");
        crate::context::canonical_digest(&value)
    }

    /// The node this reading is stored at.
    pub fn address(&self) -> String {
        format!("cleromancy://natal-v2/{}", self.id)
    }

    /// The exact chart, when there is one.
    pub fn exact(&self) -> Option<&chart::ExactChart> {
        match &self.chart.outcome {
            ChartOutcome::Exact(exact) => Some(exact),
            ChartOutcome::Window(_) | ChartOutcome::Unavailable { .. } => None,
        }
    }

    /// Check identity and scope, then recompute every fact from the inputs,
    /// once per process for each identity ([`crate::recompute`]).
    /// A zone database update that only relabels the resolution is accepted
    /// and the stored label kept; a changed offset is refused naming both.
    ///
    /// # Errors
    ///
    /// A broken identity, a contact from another persona, or any fact that
    /// differs from its recomputation.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != NATAL_V2_FACET
            || self.persona.trim().is_empty()
            || self.subject_label.trim().is_empty()
            || self.question.trim().is_empty()
            || self.nonce.len() != 32
            || !self.nonce.bytes().all(|c| c.is_ascii_hexdigit())
            || self.id != self.identity()
        {
            return Err("invalid natal reading identity".into());
        }
        if let dramatis::subject::SubjectRef::Contact { scope, .. } = &self.birth.facts.subject
            && scope.as_str() != self.persona
        {
            return Err("Birth contact belongs to a different source persona".into());
        }
        crate::recompute::verified_once(&self.id, || self.recomputes_equal())
    }

    /// The facts recompute equal under the stored tzdb label, or the
    /// refusal names the difference.
    fn recomputes_equal(&self) -> Result<(), String> {
        let stored_label = self.chart.outcome.tzdb();
        let fresh = self.recompute(stored_label)?;
        if self.chart == fresh.chart
            && self.aspects == fresh.aspects
            && self.window_aspects == fresh.window_aspects
            && self.stars == fresh.stars
            && self.prompts == fresh.prompts
        {
            return Ok(());
        }
        let running = self.recompute(None)?;
        let running_label = running.chart.outcome.tzdb();
        Err(match (stored_label, running_label) {
            (Some(stored), Some(running)) if stored != running => format!(
                "Natal chart differs from its receipt: sealed under tzdb {stored}; this build resolves with tzdb {running} and disagrees"
            ),
            _ if self.chart != fresh.chart => "Natal chart differs from its receipt".into(),
            _ if self.aspects != fresh.aspects || self.window_aspects != fresh.window_aspects => {
                "Natal aspects differ from their retained settings and chart".into()
            },
            _ if self.stars != fresh.stars => {
                "Natal star places or contacts differ from their retained settings and chart".into()
            },
            _ => "Natal prompts differ from their retained edition".into(),
        })
    }

    fn recompute(&self, tzdb_label: Option<&str>) -> Result<Facts, String> {
        compute(
            &self.birth,
            &self.time_basis,
            self.fold,
            &self.settings,
            self.orientation.as_ref(),
            tzdb_label,
        )
    }
}

fn compute(
    birth: &BirthResource,
    basis: &CivilTimeBasis,
    fold: FoldChoice,
    settings: &ChartSettings,
    orientation: Option<&OrientationSnapshot>,
    tzdb_label: Option<&str>,
) -> Result<Facts, String> {
    if personal_facts::birth_resource(&birth.facts)? != *birth {
        return Err("birth snapshot does not match the shared resource revision".into());
    }
    let facts = &birth.facts;
    let place = ChartPlace::of_birth(facts);
    let relabel = |instant: ResolvedInstant| match tzdb_label {
        Some(label) => instant.relabelled(label),
        None => instant,
    };
    let chart = if let BirthTime::Known {
        hour,
        minute,
        second,
    } = facts.time
    {
        let civil = CivilBirth::from_facts(facts, hour, minute, second)?;
        let instant = relabel(civil_time::resolve(&civil, basis, fold)?);
        chart::exact(&instant, place, settings, orientation)?
    } else {
        if orientation.is_some() {
            return Err("Observed Earth orientation needs a known birth time".into());
        }
        match window::resolve_window(facts, basis, fold)? {
            WindowResolution::Missing { reason } => ChartReceipt::unavailable(reason),
            WindowResolution::Window { window, stated } => {
                let window = match tzdb_label {
                    Some(label) => window.relabelled(label),
                    None => *window,
                };
                let stated = stated.map(relabel);
                chart::windowed(&window, stated.as_ref(), place, settings)?
            },
        }
    };
    let aspects = match &chart.outcome {
        ChartOutcome::Exact(exact) => Some(aspects_v2::receipt(
            &settings.aspects,
            chart.digest(),
            &exact.aspect_points(),
        )?),
        ChartOutcome::Window(_) | ChartOutcome::Unavailable { .. } => None,
    };
    let window_aspects = match &chart.outcome {
        ChartOutcome::Window(window) => Some(window_receipt(
            &settings.aspects,
            chart.digest(),
            &chart::window::aspect_samples(window, settings)?,
        )?),
        ChartOutcome::Exact(_) | ChartOutcome::Unavailable { .. } => None,
    };
    let stars = match &chart.outcome {
        ChartOutcome::Exact(exact) => chart::stars::receipt(
            &settings.stars,
            turquet::stars::bundled(),
            chart.digest(),
            turquet::timescale::scales_at(exact.instant.unix_milliseconds, None)
                .map_err(|e| e.to_string())?
                .tt(),
            chart::zodiac::shift(&exact.zodiac),
            &exact.points,
        )?,
        ChartOutcome::Window(_) | ChartOutcome::Unavailable { .. } => None,
    };
    let prompts = prompts(&chart, aspects.as_ref(), window_aspects.as_ref());
    Ok(Facts {
        chart,
        aspects,
        window_aspects,
        stars,
        prompts,
    })
}

/// The second-edition pack's prompts for the chart's bodies and its five major aspects.
fn prompts(
    chart: &ChartReceipt,
    aspects: Option<&AspectReceiptV2>,
    window_aspects: Option<&WindowAspectReceipt>,
) -> PromptReceipt {
    let pack = crate::content::natal_v2_pack();
    let prompts = match &chart.outcome {
        ChartOutcome::Unavailable { .. } => Vec::new(),
        // Only a sign or aspect that holds across the whole window gets a prompt.
        ChartOutcome::Window(window) => {
            let placements: Vec<AstrologyPlacement> = window
                .points
                .iter()
                .filter_map(|point| {
                    let sign = point.certain_sign()?;
                    let motion = (!point.station_inside
                        && point.at_start.motion == point.at_end.motion)
                        .then_some(point.at_start.motion)
                        .flatten();
                    Some(AstrologyPlacement {
                        body: point.id.clone(),
                        sign,
                        degree_millidegrees: (point.at_start.longitude_microdegrees % 30_000_000)
                            / 1000,
                        latitude_millidegrees: point.at_start.latitude_microdegrees / 1000,
                        retrograde: motion.map(|motion| motion == MotionClass::Retrograde),
                    })
                })
                .collect();
            let majors: Vec<AstrologyAspect> = window_aspects
                .iter()
                .flat_map(|receipt| &receipt.hits)
                .filter(|hit| hit.holds == AspectHold::Whole)
                .filter_map(|hit| {
                    major_kind(&hit.aspect).map(|kind| AstrologyAspect {
                        first: hit.first.clone(),
                        second: hit.second.clone(),
                        kind,
                        exact_millidegrees: hit.exact_microdegrees / 1000,
                        separation_millidegrees: hit.exact_microdegrees / 1000,
                        orb_millidegrees: hit.greatest_deviation_microdegrees / 1000,
                    })
                })
                .collect();
            pack.prompts_for(&placements, &majors)
                .into_iter()
                .map(|prompt| NatalPrompt {
                    key: prompt.key,
                    title: prompt.title,
                    text: prompt.text,
                })
                .collect()
        },
        ChartOutcome::Exact(exact) => {
            let placements: Vec<AstrologyPlacement> = exact
                .points
                .iter()
                .map(|point| AstrologyPlacement {
                    body: point.id.clone(),
                    sign: point.sign,
                    degree_millidegrees: (point.longitude_microdegrees % 30_000_000) / 1000,
                    latitude_millidegrees: point.latitude_microdegrees / 1000,
                    retrograde: point.motion.map(|motion| motion == MotionClass::Retrograde),
                })
                .collect();
            let majors: Vec<AstrologyAspect> = aspects
                .iter()
                .flat_map(|receipt| &receipt.hits)
                .filter_map(|hit| {
                    major_kind(&hit.aspect).map(|kind| AstrologyAspect {
                        first: hit.first.clone(),
                        second: hit.second.clone(),
                        kind,
                        exact_millidegrees: hit.exact_microdegrees / 1000,
                        separation_millidegrees: hit.separation_microdegrees / 1000,
                        orb_millidegrees: hit.deviation_microdegrees / 1000,
                    })
                })
                .collect();
            pack.prompts_for(&placements, &majors)
                .into_iter()
                .map(|prompt| NatalPrompt {
                    key: prompt.key,
                    title: prompt.title,
                    text: prompt.text,
                })
                .collect()
        },
    };
    PromptReceipt {
        edition: pack.id.clone(),
        edition_digest: pack.digest(),
        prompts,
    }
}
