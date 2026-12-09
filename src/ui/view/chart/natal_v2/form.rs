// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The civil time group of the natal form and the button that seals a
//! second-edition reading.

use cambium::{button, el};

use super::super::settings::{choice, row};
use super::{offset_text, provenance_sentence};
use crate::civil_time::{self, CivilBirth, CivilTimeBasis, OffsetSource};
use crate::ui::action::ConsultationAction;
use crate::ui::natal_state::{BasisChoice, fold_choice, fold_text};
use crate::ui::state::ConsultationUi;
use crate::ui::view::{ConsultationView, labelled_text, short_digest};

const NOTE: &str = "How the recorded clock time becomes universal time. The zone database knows offsets well from 1970. For an earlier birth, accept its history, give the offset in force at the birth, or use local mean time at the birthplace. War time, double summer time and local ordinances belong in a supplied offset. Dates are proleptic Gregorian: convert a birth recorded in the Julian calendar (Russia before 1918, Greece before 1923) before saving it.";

pub(in crate::ui::view::chart) fn select_birth_revision(ui: &mut ConsultationUi, index: usize) {
    ui.natal.birth_revision = index;
    ui.natal.offer_remembered(&ui.catalog.civil_time_bases);
}

fn basis_label(basis: &CivilTimeBasis) -> String {
    match basis {
        CivilTimeBasis::ZoneDatabase {
            accept_pre_1970_history: false,
        } => "the zone database".into(),
        CivilTimeBasis::ZoneDatabase { .. } => {
            "the zone database, history before 1970 accepted".into()
        },
        CivilTimeBasis::ExplicitOffset {
            offset_seconds,
            source,
            note,
        } => format!(
            "offset {} ({}): {note}",
            offset_text(*offset_seconds),
            source.label()
        ),
        CivilTimeBasis::LocalMeanTime {} => "local mean time".into(),
    }
}

/// What the form would resolve to now, or why it would be refused.
fn preview(ui: &ConsultationUi) -> String {
    let Some(birth) = ui.natal.selected_birth() else {
        return "Choose a saved birth revision to see its universal time.".into();
    };
    let dramatis::birth::BirthTime::Known {
        hour,
        minute,
        second,
    } = birth.facts.time
    else {
        return window_preview(ui, birth);
    };
    let resolved = ui.natal.civil_time_basis().and_then(|basis| {
        let fold = fold_choice(ui.natal.fold.text())?;
        let civil = CivilBirth::from_facts(&birth.facts, hour, minute, second)?;
        civil_time::resolve(&civil, &basis, fold)
    });
    match resolved {
        Ok(instant) if !instant.in_chart_range() => format!(
            "Resolves to {}, outside the 1885 to 2098 range charts cover.",
            utc_label(&instant.utc)
        ),
        Ok(instant) => format!(
            "Resolves to {}: {}.",
            utc_label(&instant.utc),
            provenance_sentence(&instant)
        ),
        Err(reason) => format!("Not yet: {reason}"),
    }
}

/// An unknown or approximate time previews the window it would be read over.
fn window_preview(ui: &ConsultationUi, birth: &personal_facts::BirthResource) -> String {
    let resolved = ui.natal.civil_time_basis().and_then(|basis| {
        let fold = fold_choice(ui.natal.fold.text())?;
        civil_time::window::resolve_window(&birth.facts, &basis, fold)
    });
    match resolved {
        Ok(civil_time::window::WindowResolution::Missing { reason }) => reason,
        Ok(civil_time::window::WindowResolution::Window { window, .. }) => {
            let sentence = super::window_view::window_sentence(&window);
            if window.in_chart_range() {
                sentence
            } else {
                format!("{sentence} It is not wholly inside the 1885 to 2098 range charts cover.")
            }
        },
        Err(reason) => format!("Not yet: {reason}"),
    }
}

pub(super) fn utc_label(utc: &str) -> String {
    utc.replace('T', " ").replace("+00:00", " UTC")
}

pub(in crate::ui::view::chart) fn civil_time_group(ui: &ConsultationUi) -> Vec<ConsultationView> {
    let natal = &ui.natal;
    let mut views: Vec<ConsultationView> =
        vec![Box::new(el("h3", "Civil time")), Box::new(el("p", NOTE))];
    let bases = [
        (BasisChoice::ZoneDatabase, "Zone database"),
        (BasisChoice::ExplicitOffset, "Offset in force at the birth"),
        (BasisChoice::LocalMeanTime, "Local mean time"),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (basis, label))| {
        choice(
            label.into(),
            format!("natal-basis-{index}"),
            natal.basis == basis,
            move |ui| ui.natal.basis = basis,
        )
    })
    .collect();
    views.push(row("choice-row", "Civil time basis", bases));
    match natal.basis {
        BasisChoice::ZoneDatabase => views.push(choice(
            "Accept the zone database's history before 1970".into(),
            "natal-accept-pre-1970".into(),
            natal.accept_pre_1970,
            |ui| ui.natal.accept_pre_1970 = !ui.natal.accept_pre_1970,
        )),
        BasisChoice::ExplicitOffset => {
            views.push(labelled_text(
                "Offset east of UTC (+HH:MM or +HH:MM:SS)",
                "cleromancy-natal-offset",
                false,
                &natal.offset,
                |ui: &mut ConsultationUi| &mut ui.natal.offset,
            ));
            let sources = OffsetSource::ALL
                .into_iter()
                .enumerate()
                .map(|(index, source)| {
                    choice(
                        format!("Source: {}", source.label()),
                        format!("natal-offset-source-{index}"),
                        natal.offset_source == source,
                        move |ui| ui.natal.offset_source = source,
                    )
                })
                .collect();
            views.push(row("choice-row", "Offset source", sources));
            views.push(labelled_text(
                "Where the offset comes from",
                "cleromancy-natal-offset-note",
                false,
                &natal.offset_note,
                |ui: &mut ConsultationUi| &mut ui.natal.offset_note,
            ));
        },
        BasisChoice::LocalMeanTime => views.push(Box::new(el(
            "p",
            "The offset is the birthplace longitude at four minutes of time per degree, so it needs the recorded longitude.",
        ))),
    }
    let remembered = natal.selected_birth().and_then(|birth| {
        ui.catalog
            .civil_time_bases
            .iter()
            .find(|r| r.birth_revision == birth.resource.revision)
    });
    if let Some(record) = remembered {
        let current = natal.civil_time_basis();
        if current.as_ref() != Ok(&record.basis) {
            let basis = record.basis.clone();
            let fold = record.fold;
            views.push(Box::new(
                button(
                    format!(
                        "Use the basis last used for this birth: {}, repeated time {}",
                        basis_label(&basis),
                        fold_text(fold)
                    ),
                    move |ui: &mut ConsultationUi, _| {
                        ui.natal.offer_basis(&basis);
                        ui.natal.fold = cambium::TextInput::new(fold_text(fold));
                    },
                )
                .attr("data-key", "natal-remembered-basis"),
            ));
        }
    }
    views.push(Box::new(
        el("p", preview(ui)).attr("data-key", "natal-civil-time-preview"),
    ));
    vec![Box::new(
        el("section", views)
            .attr("class", "civil-time")
            .attr("data-key", "natal-civil-time"),
    )]
}

fn create_action(ui: &ConsultationUi) -> Result<ConsultationAction, String> {
    let birth = ui
        .natal
        .selected_birth()
        .ok_or("Choose a saved birth revision")?;
    let eop = ui.natal.eop.text();
    Ok(ConsultationAction::CreateNatalV2 {
        resource: birth.resource.clone(),
        question: ui.natal.question.text().to_string(),
        basis: ui.natal.civil_time_basis()?,
        fold: fold_choice(ui.natal.fold.text())?,
        settings: ui.chart_settings.to_settings()?,
        orientation: (!eop.trim().is_empty()).then(|| crate::natal_cap::OrientationSnapshot {
            finals2000a: eop.to_string(),
        }),
    })
}

pub(in crate::ui::view::chart) fn create_button(ui: &ConsultationUi) -> Vec<ConsultationView> {
    let settings = match ui.chart_settings.to_settings() {
        Ok(settings) => format!(
            "Sealed with the chart settings {} · {}. Change them under Chart settings; a change applies to the next reading without saving a profile.",
            settings.label,
            short_digest(&settings.digest())
        ),
        Err(error) => format!("The chart settings cannot be used yet: {error}"),
    };
    vec![
        Box::new(el("p", settings).attr("data-key", "natal-v2-settings")),
        Box::new(
            button(
                "Create natal reading",
                |ui: &mut ConsultationUi, _| match create_action(ui) {
                    Ok(action) => ui.record_action(Some(action)),
                    Err(error) => ui.error = Some(error),
                },
            )
            .attr("data-key", "natal-v2-read"),
        ),
    ]
}
