// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Comparing a natal reading with another of the persona's: the form, and
//! the sealed synastry and composite readings that start from it.

use cambium::{button, el};

use super::settings::{choice, row};
use crate::natal_v2::{NATAL_V2_FACET, NatalReadingV2};
use crate::timing::composite::{AscendantLatitude, CompositeAngles, CompositeMethod};
use crate::ui::action::ConsultationAction;
use crate::ui::state::ConsultationUi;
use crate::ui::view::ConsultationView;

const NOTE: &str = "Synastry reads the aspects between two charts and where each chart's points fall in the other's houses; a chart without a birth time takes part over its window. A midpoint composite and a Davison chart need both birth times. Aspects follow the current chart settings.";

fn p(text: String) -> ConsultationView {
    Box::new(el("p", text))
}

/// `Ada · 1990-06-15`.
pub(super) fn reading_label(reading: &NatalReadingV2) -> String {
    let d = &reading.birth.facts.date;
    format!(
        "{} · {}-{:02}-{:02}",
        reading.subject_label, d.year, d.month, d.day
    )
}

fn angles_label(angles: CompositeAngles) -> &'static str {
    match angles {
        CompositeAngles::Midpoints => "Midpoints of the angles",
        CompositeAngles::DerivedAscendant {
            latitude: AscendantLatitude::First,
        } => "Ascendant derived at this birthplace",
        CompositeAngles::DerivedAscendant {
            latitude: AscendantLatitude::Second,
        } => "Ascendant derived at the other birthplace",
        CompositeAngles::DerivedAscendant {
            latitude: AscendantLatitude::Mean,
        } => "Ascendant derived at the mean latitude",
    }
}

enum Kind {
    Synastry,
    Composite(CompositeMethod),
}

fn create(ui: &mut ConsultationUi, from: &str, kind: &Kind) {
    let Some(other) = ui.compare.other(from).map(str::to_string) else {
        ui.error = Some("Choose a reading to compare with".into());
        return;
    };
    let result = ui.chart_settings.to_settings().map(|chart| {
        let (first, second) = (
            (NATAL_V2_FACET.to_string(), from.to_string()),
            (NATAL_V2_FACET.to_string(), other),
        );
        match kind {
            Kind::Synastry => ConsultationAction::CreateSynastry {
                first,
                second,
                settings: ui.compare.synastry(&chart),
            },
            Kind::Composite(method) => ConsultationAction::CreateComposite {
                first,
                second,
                settings: ui.compare.composite(*method, &chart),
            },
        }
    });
    match result {
        Ok(action) => ui.record_action(Some(action)),
        Err(error) => ui.error = Some(error),
    }
}

fn toggles(ui: &ConsultationUi) -> Vec<ConsultationView> {
    let state = &ui.compare;
    let synastry = vec![
        choice(
            "Angles as points".into(),
            "compare-angles".into(),
            state.angles,
            |ui| ui.compare.angles = !ui.compare.angles,
        ),
        choice(
            "House overlays".into(),
            "compare-overlays".into(),
            state.overlays,
            |ui| ui.compare.overlays = !ui.compare.overlays,
        ),
    ];
    let angles = [
        CompositeAngles::Midpoints,
        CompositeAngles::DerivedAscendant {
            latitude: AscendantLatitude::First,
        },
        CompositeAngles::DerivedAscendant {
            latitude: AscendantLatitude::Second,
        },
        CompositeAngles::DerivedAscendant {
            latitude: AscendantLatitude::Mean,
        },
    ]
    .into_iter()
    .enumerate()
    .map(|(index, angles)| {
        choice(
            angles_label(angles).into(),
            format!("compare-composite-angles-{index}"),
            state.composite_angles == angles,
            move |ui| ui.compare.composite_angles = angles,
        )
    })
    .collect();
    vec![
        row("compare-synastry-options", "Synastry", synastry),
        row("compare-composite-angles", "Composite angles", angles),
    ]
}

fn form(ui: &ConsultationUi, from: &NatalReadingV2) -> Vec<ConsultationView> {
    let mut views: Vec<ConsultationView> = vec![
        Box::new(el("h3", "Compare with another reading")),
        p(NOTE.into()),
    ];
    let chosen = ui.compare.other(&from.id);
    let others: Vec<ConsultationView> = ui
        .catalog
        .natal_v2_readings
        .iter()
        .filter(|other| other.id != from.id && other.persona == from.persona)
        .map(|other| {
            let pair = (from.id.clone(), other.id.clone());
            choice(
                reading_label(other),
                format!("compare-with-{}", other.id),
                chosen == Some(other.id.as_str()),
                move |ui| ui.compare.pair = Some(pair.clone()),
            )
        })
        .collect();
    if others.is_empty() {
        views.push(p(
            "Seal another natal reading to compare with this one.".into()
        ));
        return views;
    }
    views.push(row("compare-with", "Compare with", others));
    views.extend(toggles(ui));
    for (label, key, kind) in [
        ("Synastry", "compare-synastry", Kind::Synastry),
        (
            "Midpoint composite",
            "compare-midpoint",
            Kind::Composite(CompositeMethod::Midpoint),
        ),
        (
            "Davison chart",
            "compare-davison",
            Kind::Composite(CompositeMethod::Davison),
        ),
    ] {
        let from = from.id.clone();
        views.push(Box::new(
            button(label, move |ui: &mut ConsultationUi, _| {
                create(ui, &from, &kind);
            })
            .attr("data-key", key),
        ));
    }
    views
}

/// The comparison form and the comparisons that start from `from`.
pub(super) fn compare_block(ui: &ConsultationUi, from: &NatalReadingV2) -> ConsultationView {
    let mut views = form(ui, from);
    views.extend(super::compare_list::comparisons(ui, &from.id));
    Box::new(
        el("section", views)
            .attr("class", "natal-compare")
            .attr("data-key", "natal-compare"),
    )
}
