// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! One line on how the open reading was cast, with the ways back to Ask.

use cambium::{button, el};

use super::{ConsultationView, mode_label};
use crate::ConsultationDetail;
use crate::ui::state::ConsultationUi;

pub(super) fn summary(detail: &ConsultationDetail) -> ConsultationView {
    Box::new(
        el::<_, ConsultationUi, ()>(
            "div",
            vec![
                Box::new(
                    el::<_, ConsultationUi, ()>("p", cast_summary(detail))
                        .attr("class", "reading-cast-summary")
                        .attr("data-key", "reading-cast-summary"),
                ) as ConsultationView,
                Box::new(
                    button("New reading", |ui: &mut ConsultationUi, _| {
                        ui.begin_new_reading();
                    })
                    .attr("data-key", "new-reading"),
                ),
                Box::new(
                    button("Edit", |ui: &mut ConsultationUi, _| ui.edit_reading())
                        .attr("data-key", "edit-reading")
                        .attr("aria-label", "Edit this reading's question and choices"),
                ),
            ],
        )
        .attr("class", "reading-actions")
        .attr("data-key", "reading-actions"),
    )
}

/// Spread · mode · deck, from the saved reading rather than the form.
pub(super) fn cast_summary(detail: &ConsultationDetail) -> String {
    let count = detail.session.placements.len();
    let spread = match &detail.spread_template {
        Some(template) => template.label.clone(),
        None if count == 1 => "Single card".to_string(),
        None if detail
            .session
            .placements
            .iter()
            .map(|placement| placement.position.as_str())
            .eq(["foundation", "tension", "next_step"]) =>
        {
            "Three cards".to_string()
        },
        None => format!("{count} positions"),
    };
    let spread = if detail.field.rules == crate::UNIFORM_DIE_RULE {
        if count == 1 {
            "One roll".to_string()
        } else {
            format!("{count} rolls")
        }
    } else {
        spread
    };
    let mut parts = vec![spread];
    if let Some(reading) = detail.readings.first() {
        parts.push(mode_label(reading.receipt.mode).to_string());
    }
    parts.push(super::consultation::field_label(&detail.field));
    parts.join(" · ")
}
