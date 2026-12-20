use serde::{Deserialize, Serialize};

use super::*;
use crate::{Reading, SelectionMode};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SummaryPlacement {
    pub position: String,
    pub title: String,
    pub candidate_id: String,
    pub mode: SelectionMode,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionSummary {
    pub session_id: String,
    pub created_at_ms: u64,
    pub context_label: String,
    pub question: Option<String>,
    pub tags: Vec<String>,
    pub context_digest: String,
    pub field_digest: String,
    pub placements: Vec<SummaryPlacement>,
}

impl SessionSummary {
    pub fn placement_count(&self) -> usize {
        self.placements.len()
    }

    pub fn modes(&self) -> Vec<SelectionMode> {
        let mut modes = Vec::new();
        for mode in [
            SelectionMode::Calculated,
            SelectionMode::Cast,
            SelectionMode::Derived,
        ] {
            if self
                .placements
                .iter()
                .any(|placement| placement.mode == mode)
            {
                modes.push(mode);
            }
        }
        modes
    }
}

pub fn summarize(
    session: &ReadingSession,
    context: &ContextSnapshot,
    readings: &[Reading],
) -> SessionSummary {
    let placements = session
        .placements
        .iter()
        .filter_map(|placement| {
            let reading = readings
                .iter()
                .find(|reading| reading.id == placement.reading_id)?;
            Some(SummaryPlacement {
                position: placement.position.clone(),
                title: reading.display_title(),
                candidate_id: reading.candidate_id.clone(),
                mode: reading.receipt.mode,
            })
        })
        .collect();
    SessionSummary {
        session_id: session.id.clone(),
        created_at_ms: session.created_at_ms,
        context_label: context.label.clone(),
        question: context.facts.get("question").cloned(),
        tags: context.tags.iter().cloned().collect(),
        context_digest: session.context_digest.clone(),
        field_digest: session.field_digest.clone(),
        placements,
    }
}

impl<B: Backend> CleromancyHost<B> {
    pub fn session_summaries(&self) -> Result<Vec<SessionSummary>, HostError> {
        let sessions = self.canonical_facet_values(
            SESSION_FACET,
            |session: &ReadingSession| session.id.clone(),
            |id| format!("cleromancy://session/{id}"),
        )?;
        let mut summaries = Vec::with_capacity(sessions.len());
        for session in &sessions {
            session.validate()?;
            let context = self.context_for_digest(&session.context_digest)?;
            let mut readings = Vec::with_capacity(session.placements.len());
            for placement in &session.placements {
                readings.push(self.stored_facet::<Reading>(
                    &format!("cleromancy://reading/{}", placement.reading_id),
                    READING_FACET,
                    "reading",
                    &placement.reading_id,
                )?);
            }
            summaries.push(summarize(session, &context, &readings));
        }
        summaries.sort_by(|left, right| {
            right
                .created_at_ms
                .cmp(&left.created_at_ms)
                .then_with(|| left.session_id.cmp(&right.session_id))
        });
        Ok(summaries)
    }
}
