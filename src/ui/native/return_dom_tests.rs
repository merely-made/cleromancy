// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Returns through the retained DOM (astrology gaps plan, P12): the form
//! becomes an action, the executor seals and stores it, the sealed returns
//! render, and a reading without a birth time offers only the return form.

use super::natal_v2_form_tests::{
    App, app, birth, birth_at, click, has, state, text_at, type_into,
};
use crate::civil_time::CivilTimeBasis;
use crate::timing::returns::{ReturnBody, ReturnPlace, ReturnSearch, ReturnTarget};
use crate::ui::ConsultationAction;
use crate::ui::worker::{WorkerUpdate, execute};

fn natal(birth: ::personal_facts::BirthResource) -> crate::natal_v2::NatalReadingV2 {
    crate::natal_v2::NatalReadingV2::seal(crate::natal_v2::NatalDraft {
        persona: "acting-persona".into(),
        subject_label: "Synthetic subject".into(),
        birth,
        question: "Which themes can I reflect on?".into(),
        time_basis: CivilTimeBasis::LocalMeanTime {},
        fold: crate::natal::FoldChoice::Refuse,
        settings: crate::chart_settings::modern_western(),
        orientation: None,
        created_at_ms: 1_792_149_302_000,
        nonce: "0000000000000000000000000000000d".into(),
    })
    .unwrap()
}

fn opened(reading: &crate::natal_v2::NatalReadingV2) -> App {
    let mut ui = state();
    ui.catalog.natal_v2_readings = vec![reading.clone()];
    app(ui)
}

fn created(h: &mut App) -> ConsultationAction {
    match click(h, "returns-create") {
        Some(action @ ConsultationAction::CreateReturn { .. }) => action,
        other => panic!("the return button recorded {other:?}"),
    }
}

#[test]
fn typed_returns_are_sealed_and_listed() {
    let reading = natal(birth());
    let mut h = opened(&reading);
    assert!(has(&h, "natal-returns"));

    type_into(&mut h, "cleromancy-return-around", "2020-01-01");
    let solar = created(&mut h);
    let ConsultationAction::CreateReturn {
        natal_id,
        settings,
        around_unix_milliseconds,
        ..
    } = &solar
    else {
        unreachable!()
    };
    assert_eq!(natal_id, &reading.id);
    assert_eq!(*around_unix_milliseconds, 1_577_836_800_000);
    assert_eq!(settings.body, ReturnBody::Sun);
    assert_eq!(settings.search, ReturnSearch::NextAfter);
    assert_eq!(settings.place, ReturnPlace::Natal);

    h.update(|ui| ui.status = crate::ui::state::ConsultationStatus::Ready);
    for key in [
        "returns-body-Moon",
        "returns-target-PrecessionCorrected",
        "returns-search-Nearest",
        "returns-elsewhere-true",
    ] {
        assert!(click(&mut h, key).is_none(), "{key}");
    }
    type_into(&mut h, "cleromancy-return-place", "Tromsø");
    type_into(&mut h, "cleromancy-return-latitude", "69.65");
    type_into(&mut h, "cleromancy-return-longitude", "18.96");
    let lunar = created(&mut h);
    let ConsultationAction::CreateReturn { settings, .. } = &lunar else {
        unreachable!()
    };
    assert_eq!(settings.body, ReturnBody::Moon);
    assert_eq!(settings.target, ReturnTarget::PrecessionCorrected);
    let ReturnPlace::Other { place } = &settings.place else {
        panic!("{:?}", settings.place)
    };
    assert_eq!(place.latitude_microdegrees, 69_650_000);

    let host = crate::CleromancyHost::empty(muniment::MemoryBackend::new());
    let mut consultation = crate::consultation::Consultation::new(host);
    consultation
        .host_mut_candidate()
        .insert_natal_v2(&reading)
        .unwrap();
    execute(&mut consultation, solar).unwrap();
    let WorkerUpdate::Catalog(catalog) = execute(&mut consultation, lunar).unwrap() else {
        panic!("the executor did not return the catalog");
    };
    assert_eq!(catalog.timing.returns.len(), 2);

    let mut ui = state();
    ui.catalog = catalog.clone();
    ui.catalog.natal_v2_readings = vec![reading];
    let h = app(ui);
    let texts: Vec<String> = catalog
        .timing
        .returns
        .iter()
        .map(|r| text_at(&h, &format!("returns-{}", r.id)))
        .collect();
    let solar = texts
        .iter()
        .find(|t| t.starts_with("Solar return at 2020-04-"))
        .unwrap_or_else(|| panic!("{texts:?}"));
    assert!(solar.contains("Ascendant"), "{solar}");
    let lunar = texts
        .iter()
        .find(|t| t.starts_with("Lunar return at"))
        .unwrap();
    assert!(lunar.contains("by precession"), "{lunar}");
    assert!(lunar.contains("Cast for Tromsø"), "{lunar}");
    // Placidus fails at 69.65 N; the chart says so or names its fallback.
    assert!(
        lunar.contains("No houses here") || lunar.contains("polar fallback"),
        "{lunar}"
    );
}

#[test]
fn a_bad_place_stays_in_the_form_and_an_unknown_time_offers_returns() {
    let reading = natal(birth());
    let mut h = opened(&reading);
    assert!(click(&mut h, "returns-elsewhere-true").is_none());
    type_into(&mut h, "cleromancy-return-latitude", "91");
    type_into(&mut h, "cleromancy-return-longitude", "0");
    assert!(click(&mut h, "returns-create").is_none());
    let mut error = None;
    h.update(|ui| error = ui.error.clone());
    assert!(error.unwrap().contains("latitude"));

    let window = natal(birth_at((1930, 5, 1), dramatis::birth::BirthTime::Unknown));
    let h = opened(&window);
    assert!(has(&h, "natal-returns"));
    assert!(!has(&h, "natal-transits"));
    assert!(!has(&h, "natal-progressions"));
}
