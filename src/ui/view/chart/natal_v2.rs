// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Second-edition natal readings: the civil time group of the form, the
//! sealed reading, and what both editions share in the history and the
//! reflection controls.

mod form;
mod reading;
mod stars_view;
mod window_view;

use cambium::{TextInput, button, el};

pub(super) use form::{civil_time_group, create_button, select_birth_revision};
pub(super) use reading::{phase_label, reading_view};

use crate::civil_time::{OffsetProvenance, ResolvedInstant, ZoneEra};
use crate::natal::NatalReading;
use crate::natal_v2::NatalReadingV2;
use crate::ui::action::ConsultationAction;
pub(super) use crate::ui::natal_state::offset_text;
use crate::ui::state::ConsultationUi;
use crate::ui::view::{ConsultationView, labelled_text};

pub(super) enum Selected<'a> {
    First(&'a NatalReading),
    Second(&'a NatalReadingV2),
}

/// The selected reading of either edition, or the newest.
pub(super) fn selected(ui: &ConsultationUi) -> Option<Selected<'_>> {
    let catalog = &ui.catalog;
    if let Some(id) = &ui.natal.selected {
        if let Some(reading) = catalog.natal_v2_readings.iter().find(|r| &r.id == id) {
            return Some(Selected::Second(reading));
        }
        if let Some(reading) = catalog.natal_readings.iter().find(|r| &r.id == id) {
            return Some(Selected::First(reading));
        }
    }
    match (
        catalog.natal_readings.first(),
        catalog.natal_v2_readings.first(),
    ) {
        (Some(first), Some(second)) if first.created_at_ms > second.created_at_ms => {
            Some(Selected::First(first))
        },
        (_, Some(second)) => Some(Selected::Second(second)),
        (first, None) => first.map(Selected::First),
    }
}

/// Buttons opening each sealed reading, newest first.
pub(super) fn history(ui: &ConsultationUi) -> Vec<ConsultationView> {
    let first = ui
        .catalog
        .natal_readings
        .iter()
        .map(|r| (r.created_at_ms, &r.id, &r.subject_label, ""));
    let second = ui.catalog.natal_v2_readings.iter().map(|r| {
        (
            r.created_at_ms,
            &r.id,
            &r.subject_label,
            " · second edition",
        )
    });
    let mut rows = first.chain(second).collect::<Vec<_>>();
    rows.sort_by(|a, b| (b.0, b.1).cmp(&(a.0, a.1)));
    rows.into_iter()
        .map(|(created_at_ms, id, subject, edition)| {
            let target = id.clone();
            Box::new(
                button(
                    format!(
                        "Open natal occasion for {subject} · {}{edition}",
                        crate::situation::utc_label(created_at_ms)
                    ),
                    move |ui: &mut ConsultationUi, _| ui.natal.selected = Some(target.clone()),
                )
                .attr("data-key", format!("natal-select-{id}")),
            ) as ConsultationView
        })
        .collect()
}

/// Reflections on a reading of either edition, and the controls to add one.
pub(super) fn reflection_block(
    ui: &ConsultationUi,
    id: &str,
    question: &str,
) -> Vec<ConsultationView> {
    let mut views: Vec<ConsultationView> = ui
        .catalog
        .natal_reflections
        .iter()
        .filter(|r| r.session_id == id)
        .map(|r| Box::new(el("p", format!("Reflection: {}", r.body))) as ConsultationView)
        .collect();
    let example =
        format!("Thinking about {question}: what in my experience speaks to this reading?");
    views.push(Box::new(
        button(
            "Use a reflection example",
            move |ui: &mut ConsultationUi, _| {
                ui.natal.reflection = TextInput::new(example.clone());
            },
        )
        .attr("data-key", format!("natal-example-{id}")),
    ));
    views.push(labelled_text(
        "Reflection on this natal occasion",
        "cleromancy-natal-reflection",
        true,
        &ui.natal.reflection,
        |ui: &mut ConsultationUi| &mut ui.natal.reflection,
    ));
    let target = id.to_string();
    views.push(Box::new(
        button(
            "Save natal reflection",
            move |ui: &mut ConsultationUi, _| {
                let action = ConsultationAction::ReflectNatal {
                    id: target.clone(),
                    body: ui.natal.reflection.text().to_string(),
                };
                ui.record_action(Some(action));
            },
        )
        .attr("data-key", format!("natal-reflect-{id}")),
    ));
    views
}

pub(super) fn signed_degrees(microdegrees: i32) -> String {
    format!("{:+.6}", f64::from(microdegrees) / 1e6)
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}

/// Where a resolved instant's offset came from, as a clause.
pub(super) fn provenance_sentence(instant: &ResolvedInstant) -> String {
    let offset = offset_text(instant.offset_seconds);
    match &instant.provenance {
        OffsetProvenance::ZoneDatabase {
            zone, tzdb, era, ..
        } => {
            let era = match era {
                ZoneEra::From1970 => "",
                ZoneEra::Before1970 => ", from its history before 1970",
                ZoneEra::LocalMeanTimeRow => ", from its local mean time entry",
            };
            format!("UTC offset {offset} from the zone database ({tzdb}) for {zone}{era}")
        },
        OffsetProvenance::Explicit { source, note } => {
            format!(
                "UTC offset {offset} as supplied ({}): {note}",
                source.label()
            )
        },
        OffsetProvenance::LocalMeanTime {
            longitude_microdegrees,
        } => format!(
            "UTC offset {offset}, local mean time at longitude {}°",
            signed_degrees(*longitude_microdegrees)
        ),
        OffsetProvenance::AnyZone {} => {
            format!("UTC offset {offset}, the furthest in civil use on that side")
        },
    }
}
