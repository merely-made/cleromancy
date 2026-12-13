// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Controls rendered identically by more than one surface.
//!
//! The reflection editor and the session row appear on both `Today`'s trail and
//! the `Journal`. They are defined once here so the two surfaces cannot drift
//! into two different controls carrying the same `data-key`.

use cambium::{TextInput, button, button_with, el};

use super::{ConsultationView, labelled_text};
use crate::ui::state::ConsultationUi;
use crate::{SessionSummary, format_relative_date};

/// The append-only reflection editor: field, control, and its explanation.
pub(super) fn reflection_editor(ui: &ConsultationUi, children: &mut Vec<ConsultationView>) {
    if let Some(detail) = &ui.detail
        && detail
            .session
            .placements
            .iter()
            .all(|p| ui.face_up(&p.position))
    {
        reflection_examples(detail, &ui.focused_position(detail), children);
    }
    children.push(labelled_text(
        "Reflection",
        "cleromancy-reflection",
        true,
        &ui.reflection,
        reflection_state,
    ));
    children.push(Box::new(
        button("Add reflection", |ui: &mut ConsultationUi, _| {
            let action = ui.request_reflection();
            ui.record_action(action);
        })
        .attr("data-key", "save-reflection")
        .attr("aria-label", "Add reflection"),
    ));
    children.push(Box::new(
        el::<_, ConsultationUi, ()>("p", "Each follow-up is saved as a separate immutable note.")
            .attr("class", "reflection-explanation"),
    ));
}

/// Starting points taken from the open reading, never a blank box. Choosing
/// one only fills the editor; nothing is saved until the person adds it.
fn reflection_examples(
    detail: &crate::ConsultationDetail,
    focused: &str,
    children: &mut Vec<ConsultationView>,
) {
    let examples = crate::narrative::reflection_examples(detail, focused);
    if examples.is_empty() {
        return;
    }
    let rows = examples
        .into_iter()
        .enumerate()
        .map(|(index, example)| {
            let text = example.clone();
            Box::new(
                el::<_, ConsultationUi, ()>(
                    "li",
                    vec![
                        Box::new(
                            el::<_, ConsultationUi, ()>("span", example.clone())
                                .attr("class", "reflection-example-text"),
                        ) as ConsultationView,
                        Box::new(
                            button("Start from this", move |ui: &mut ConsultationUi, _| {
                                ui.reflection = TextInput::new(text.clone());
                            })
                            .attr("data-key", format!("use-reflection-example:{index}"))
                            .attr("aria-label", format!("Start from this example: {example}")),
                        ),
                    ],
                )
                .attr("class", "reflection-example")
                .attr("data-key", format!("reflection-example:{index}")),
            ) as ConsultationView
        })
        .collect::<Vec<_>>();
    children.push(Box::new(
        el::<_, ConsultationUi, ()>(
            "div",
            vec![
                Box::new(
                    el::<_, ConsultationUi, ()>("p", "Something to riff on, from this reading:")
                        .attr("class", "control-label"),
                ) as ConsultationView,
                Box::new(el::<_, ConsultationUi, ()>("ul", rows)),
            ],
        )
        .attr("class", "reflection-examples")
        .attr("data-key", "reflection-examples"),
    ));
}

/// The current detail's saved reflections, newest first as the catalog orders
/// them.
pub(super) fn saved_reflections(ui: &ConsultationUi, children: &mut Vec<ConsultationView>) {
    let Some(detail) = &ui.detail else { return };
    for reflection in &detail.reflections {
        children.push(Box::new(
            el::<_, ConsultationUi, ()>("article", reflection.body.clone())
                .attr("data-key", format!("reflection:{}", reflection.id))
                .attr("aria-label", "Saved reflection"),
        ));
    }
}

/// One saved occasion as an openable row.
pub(super) fn session_row(
    summary: &SessionSummary,
    now_ms: u64,
    ui: &ConsultationUi,
) -> ConsultationView {
    let id = summary.session_id.clone();
    let relative_date = format_relative_date(summary.created_at_ms, now_ms);
    let modes = summary
        .modes()
        .into_iter()
        .map(selection_mode_label)
        .collect::<Vec<_>>();
    let mode_text = modes.join(" and ");
    let placement_count = summary.placement_count();
    let die = ui
        .catalog
        .fields
        .iter()
        .any(|f| f.rules == crate::UNIFORM_DIE_RULE && f.digest() == summary.field_digest);
    let placement_text = if die {
        format!("{placement_count} outcome{}", plural(placement_count))
    } else {
        format!(
            "{placement_count} placement/card{}",
            plural(placement_count)
        )
    };
    let card_text = summary
        .placements
        .iter()
        .map(|placement| {
            let local = &ui.today.table.local;
            if !die && !local.visible(&summary.session_id, &placement.position) {
                format!("{}: face down", placement.position)
            } else {
                format!("{}: {}", placement.position, placement.title)
            }
        })
        .collect::<Vec<_>>()
        .join(", ");
    let visible_label = format!(
        "{} · {} · {} · {}",
        summary
            .question
            .as_deref()
            .filter(|q| !q.is_empty())
            .unwrap_or(&summary.context_label),
        relative_date,
        placement_text,
        mode_text,
    );
    let aria_label = format!(
        "Open session {}. Context: {}. Date: {}. {}. {}: {}. Modes: {}.",
        summary.session_id,
        summary.context_label,
        relative_date,
        placement_text,
        if die { "Outcomes" } else { "Cards" },
        card_text,
        mode_text,
    );
    let mut row: Vec<ConsultationView> = vec![Box::new(
        el::<_, ConsultationUi, ()>("span", visible_label).attr("class", "session-summary"),
    )];
    row.push(Box::new(
        el::<_, ConsultationUi, ()>(
            "span",
            (0..placement_count)
                .map(|_| Box::new(el::<_, ConsultationUi, ()>("span", "▫")) as ConsultationView)
                .collect::<Vec<_>>(),
        )
        .attr("class", "session-pips")
        .attr("data-key", format!("session-pips:{}", summary.session_id))
        .attr("aria-hidden", "true"),
    ));
    Box::new(
        button_with(row, move |ui: &mut ConsultationUi, _| {
            let action = ui.request_session(id.clone());
            ui.record_action(Some(action));
        })
        .attr("data-key", format!("session:{}", summary.session_id))
        .attr("aria-label", aria_label),
    )
}

fn selection_mode_label(mode: crate::SelectionMode) -> &'static str {
    match mode {
        crate::SelectionMode::Calculated => "Calculated",
        crate::SelectionMode::Cast => "Cast",
        crate::SelectionMode::Derived => "Derived",
    }
}

fn plural(count: usize) -> &'static str {
    if count == 1 { "" } else { "s" }
}

/// A surface that is announced but not yet built.
pub(super) fn placeholder_region(
    label: &'static str,
    key: &'static str,
    body: &'static str,
) -> ConsultationView {
    Box::new(
        el::<_, ConsultationUi, ()>(
            "section",
            vec![
                Box::new(el::<_, ConsultationUi, ()>("h2", label)) as ConsultationView,
                Box::new(el::<_, ConsultationUi, ()>("p", body)),
            ],
        )
        .attr("role", "region")
        .attr("aria-label", label)
        .attr("data-key", format!("region:{key}"))
        .attr("id", format!("cleromancy-region-{key}")),
    )
}

pub(super) fn reflection_state(ui: &mut ConsultationUi) -> &mut TextInput {
    &mut ui.reflection
}
