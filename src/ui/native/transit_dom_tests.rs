// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Transits and progressions through the retained DOM (astrology gaps plan,
//! P10 and P11): what is typed into each form becomes an action, the
//! executor seals and stores it against the natal reading, and the sealed
//! list renders.

use super::natal_v2_form_tests::{App, app, birth, click, has, state, text_at, type_into};
use crate::civil_time::CivilTimeBasis;
use crate::timing::transits::{TransitFacts, TransitForm};
use crate::ui::ConsultationAction;
use crate::ui::worker::{WorkerUpdate, execute};

fn natal() -> crate::natal_v2::NatalReadingV2 {
    crate::natal_v2::NatalReadingV2::seal(crate::natal_v2::NatalDraft {
        persona: "acting-persona".into(),
        subject_label: "Synthetic subject".into(),
        birth: birth(),
        question: "Which themes can I reflect on?".into(),
        time_basis: CivilTimeBasis::LocalMeanTime {},
        fold: crate::natal::FoldChoice::Refuse,
        settings: crate::chart_settings::modern_western(),
        orientation: None,
        created_at_ms: 1_792_149_302_000,
        nonce: "0000000000000000000000000000000c".into(),
    })
    .unwrap()
}

fn opened(reading: &crate::natal_v2::NatalReadingV2) -> App {
    let mut ui = state();
    ui.catalog.natal_v2_readings = vec![reading.clone()];
    app(ui)
}

#[test]
fn a_typed_snapshot_and_search_are_sealed_and_listed() {
    let reading = natal();
    let mut h = opened(&reading);
    assert!(has(&h, "natal-transits"));

    type_into(&mut h, "cleromancy-transit-at", "2024-04-08 18:00");
    assert!(click(&mut h, "transits-birthplace").is_none());
    let Some(snapshot @ ConsultationAction::CreateTransits { .. }) =
        click(&mut h, "transits-snapshot")
    else {
        panic!("the snapshot button did not record a transit action");
    };
    let ConsultationAction::CreateTransits {
        natal_facet,
        natal_id,
        settings,
        form,
    } = &snapshot
    else {
        unreachable!()
    };
    assert_eq!(natal_facet, crate::natal_v2::NATAL_V2_FACET);
    assert_eq!(natal_id, &reading.id);
    assert_eq!(settings.transiting.len(), 10);
    assert_eq!(
        settings.aspects,
        crate::chart_settings::modern_western().aspects
    );
    let TransitForm::Snapshot { instant, place, .. } = form else {
        panic!("{form:?}")
    };
    assert_eq!(instant.unix_milliseconds, 1_712_599_200_000);
    assert!(place.as_ref().unwrap().label.contains("New York"));

    // The worker's answer would end the saving state.
    h.update(|ui| ui.status = crate::ui::state::ConsultationStatus::Ready);
    assert!(click(&mut h, "transits-moving-moon").is_none());
    type_into(&mut h, "cleromancy-transit-start", "2024-03-15");
    type_into(&mut h, "cleromancy-transit-days", "10");
    let Some(search @ ConsultationAction::CreateTransits { .. }) = click(&mut h, "transits-search")
    else {
        panic!("the search button did not record a transit action");
    };
    let ConsultationAction::CreateTransits { settings, form, .. } = &search else {
        unreachable!()
    };
    assert!(!settings.transiting.iter().any(|id| id == "moon"));
    assert_eq!(
        form,
        &TransitForm::Search {
            start_unix_milliseconds: 1_710_460_800_000,
            end_unix_milliseconds: 1_711_324_800_000,
        }
    );

    let host = crate::CleromancyHost::empty(muniment::MemoryBackend::new());
    let mut consultation = crate::consultation::Consultation::new(host);
    consultation
        .host_mut_candidate()
        .insert_natal_v2(&reading)
        .unwrap();
    execute(&mut consultation, snapshot).unwrap();
    let WorkerUpdate::Catalog(catalog) = execute(&mut consultation, search).unwrap() else {
        panic!("the executor did not return the catalog");
    };
    assert_eq!(catalog.timing.transits.len(), 2);
    let sealed = catalog
        .timing
        .transits
        .iter()
        .find(|r| matches!(r.facts, TransitFacts::Search { .. }))
        .unwrap()
        .clone();

    let mut ui = state();
    ui.catalog = catalog;
    ui.catalog.natal_v2_readings = vec![reading];
    let h = app(ui);
    let listed = text_at(&h, &format!("transits-{}", sealed.id));
    assert!(
        listed.starts_with("Transits from 2024-03-15 00:00:00 UTC"),
        "{listed}"
    );
    assert!(listed.contains("Sun conjunction natal"), "{listed}");
}

#[test]
fn a_refused_window_reaches_the_form_as_an_error() {
    let reading = natal();
    let host = crate::CleromancyHost::empty(muniment::MemoryBackend::new());
    let mut consultation = crate::consultation::Consultation::new(host);
    consultation
        .host_mut_candidate()
        .insert_natal_v2(&reading)
        .unwrap();
    let action = ConsultationAction::CreateTransits {
        natal_facet: crate::natal_v2::NATAL_V2_FACET.into(),
        natal_id: reading.id.clone(),
        settings: crate::timing::transits::TransitSettings::default(),
        form: TransitForm::Search {
            start_unix_milliseconds: 4_070_908_800_000,
            end_unix_milliseconds: 4_102_444_800_000,
        },
    };
    let WorkerUpdate::Error { message, .. } = execute(&mut consultation, action).unwrap() else {
        panic!("a window past 2098 was sealed");
    };
    assert!(message.contains("2098"), "{message}");
}

#[test]
fn a_typed_progression_and_direction_are_sealed_and_listed() {
    use crate::timing::progressions::{ProgressedAngles, ProgressionMethod, SolarArcKind};
    let reading = natal();
    let mut h = opened(&reading);
    assert!(has(&h, "natal-progressions"));

    type_into(&mut h, "cleromancy-progression-target", "2020-06-01");
    assert!(click(&mut h, "progressions-angles-NaibodInRightAscension").is_none());
    let Some(progressed @ ConsultationAction::CreateProgressions { .. }) =
        click(&mut h, "progressions-create")
    else {
        panic!("the progression button did not record an action");
    };
    let ConsultationAction::CreateProgressions {
        natal_id,
        settings,
        target_unix_milliseconds,
        ..
    } = &progressed
    else {
        unreachable!()
    };
    assert_eq!(natal_id, &reading.id);
    assert_eq!(*target_unix_milliseconds, 1_590_969_600_000);
    assert_eq!(settings.method, ProgressionMethod::SecondaryDayForYear);
    assert_eq!(settings.angles, ProgressedAngles::NaibodInRightAscension);

    h.update(|ui| ui.status = crate::ui::state::ConsultationStatus::Ready);
    assert!(click(&mut h, "progressions-method-SolarArc").is_none());
    assert!(click(&mut h, "progressions-arc-NaibodMean").is_none());
    let Some(directed @ ConsultationAction::CreateProgressions { .. }) =
        click(&mut h, "progressions-create")
    else {
        panic!("the direction button did not record an action");
    };
    let ConsultationAction::CreateProgressions { settings, .. } = &directed else {
        unreachable!()
    };
    assert_eq!(settings.method, ProgressionMethod::SolarArc);
    assert_eq!(settings.solar_arc, SolarArcKind::NaibodMean);

    let host = crate::CleromancyHost::empty(muniment::MemoryBackend::new());
    let mut consultation = crate::consultation::Consultation::new(host);
    consultation
        .host_mut_candidate()
        .insert_natal_v2(&reading)
        .unwrap();
    execute(&mut consultation, progressed).unwrap();
    let WorkerUpdate::Catalog(catalog) = execute(&mut consultation, directed).unwrap() else {
        panic!("the executor did not return the catalog");
    };
    assert_eq!(catalog.timing.progressions.len(), 2);

    let mut ui = state();
    ui.catalog = catalog.clone();
    ui.catalog.natal_v2_readings = vec![reading];
    let h = app(ui);
    for sealed in &catalog.timing.progressions {
        let listed = text_at(&h, &format!("progressions-{}", sealed.id));
        assert!(listed.contains("to 2020-06-01 00:00 UTC"), "{listed}");
        assert!(listed.contains("Sun "), "{listed}");
    }
}

#[test]
fn a_progression_past_150_years_reaches_the_form_as_an_error() {
    let reading = natal();
    let host = crate::CleromancyHost::empty(muniment::MemoryBackend::new());
    let mut consultation = crate::consultation::Consultation::new(host);
    consultation
        .host_mut_candidate()
        .insert_natal_v2(&reading)
        .unwrap();
    let action = ConsultationAction::CreateProgressions {
        natal_facet: crate::natal_v2::NATAL_V2_FACET.into(),
        natal_id: reading.id.clone(),
        settings: crate::timing::progressions::ProgressionSettings::secondary(
            &crate::chart_settings::modern_western(),
        ),
        // 2098-01-01: 168 years after the 1930 birth.
        target_unix_milliseconds: 4_039_372_800_000,
    };
    let WorkerUpdate::Error { message, .. } = execute(&mut consultation, action).unwrap() else {
        panic!("a progression past 150 years was sealed");
    };
    assert!(message.contains("150 years"), "{message}");
}
