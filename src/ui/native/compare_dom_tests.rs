// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Synastry and composites through the retained DOM (astrology gaps plan,
//! P13): choosing a second reading, the three buttons, the executor, and
//! the sealed comparisons listed under the reading they start from.

use dramatis::birth::BirthTime;

use super::natal_v2_form_tests::{App, app, birth, birth_at, click, has, state, text_at};
use crate::civil_time::CivilTimeBasis;
use crate::natal_v2::{NATAL_V2_FACET, NatalReadingV2};
use crate::timing::composite::{AscendantLatitude, CompositeAngles, CompositeMethod};
use crate::ui::ConsultationAction;
use crate::ui::state::ConsultationStatus;
use crate::ui::worker::{WorkerUpdate, execute};

fn natal(label: &str, birth: ::personal_facts::BirthResource, nonce: &str) -> NatalReadingV2 {
    NatalReadingV2::seal(crate::natal_v2::NatalDraft {
        persona: "acting-persona".into(),
        subject_label: label.into(),
        birth,
        question: "Which themes can I reflect on?".into(),
        time_basis: CivilTimeBasis::LocalMeanTime {},
        fold: crate::natal::FoldChoice::Refuse,
        settings: crate::chart_settings::modern_western(),
        orientation: None,
        created_at_ms: 1_792_149_302_000,
        nonce: nonce.into(),
    })
    .unwrap()
}

fn pair() -> (NatalReadingV2, NatalReadingV2) {
    let second = birth_at(
        (1932, 8, 20),
        BirthTime::Known {
            hour: 6,
            minute: 30,
            second: 0,
        },
    );
    (
        natal("Ada", birth(), "0000000000000000000000000000000d"),
        natal("Ben", second, "0000000000000000000000000000000e"),
    )
}

fn opened(readings: Vec<NatalReadingV2>) -> App {
    let mut ui = state();
    ui.catalog.natal_v2_readings = readings;
    app(ui)
}

fn recorded(h: &mut App, key: &str) -> ConsultationAction {
    let action = click(h, key).unwrap_or_else(|| panic!("{key} recorded nothing"));
    h.update(|ui| ui.status = ConsultationStatus::Ready);
    action
}

#[test]
fn a_chosen_reading_is_compared_three_ways_and_listed() {
    let (ada, ben) = pair();
    let mut h = opened(vec![ada.clone(), ben.clone()]);
    assert!(has(&h, "natal-compare"));
    assert!(click(&mut h, "compare-synastry").is_none());
    let mut error = None;
    h.update(|ui| error = ui.error.take());
    assert_eq!(error.as_deref(), Some("Choose a reading to compare with"));

    assert!(click(&mut h, &format!("compare-with-{}", ben.id)).is_none());
    assert!(click(&mut h, "compare-composite-angles-3").is_none());
    let synastry = recorded(&mut h, "compare-synastry");
    let ConsultationAction::CreateSynastry {
        first,
        second,
        settings,
    } = &synastry
    else {
        panic!("{synastry:?}")
    };
    assert_eq!(first, &(NATAL_V2_FACET.to_string(), ada.id.clone()));
    assert_eq!(second, &(NATAL_V2_FACET.to_string(), ben.id.clone()));
    assert!(settings.angles && settings.overlays);
    let midpoint = recorded(&mut h, "compare-midpoint");
    let ConsultationAction::CreateComposite { settings, .. } = &midpoint else {
        panic!("{midpoint:?}")
    };
    assert_eq!(settings.method, CompositeMethod::Midpoint);
    assert_eq!(
        settings.angles,
        CompositeAngles::DerivedAscendant {
            latitude: AscendantLatitude::Mean
        }
    );
    let davison = recorded(&mut h, "compare-davison");

    let host = crate::CleromancyHost::empty(muniment::MemoryBackend::new());
    let mut consultation = crate::consultation::Consultation::new(host);
    for reading in [&ada, &ben] {
        consultation
            .host_mut_candidate()
            .insert_natal_v2(reading)
            .unwrap();
    }
    execute(&mut consultation, synastry).unwrap();
    execute(&mut consultation, midpoint).unwrap();
    let WorkerUpdate::Catalog(catalog) = execute(&mut consultation, davison).unwrap() else {
        panic!("the executor did not return the catalog");
    };
    assert_eq!(catalog.timing.synastry.len(), 1);
    assert_eq!(catalog.timing.composites.len(), 2);

    let mut ui = state();
    ui.catalog = catalog.clone();
    ui.catalog.natal_v2_readings = vec![ada, ben];
    let h = app(ui);
    let synastry = text_at(&h, &format!("synastry-{}", catalog.timing.synastry[0].id));
    assert!(synastry.starts_with("Synastry: Ada and Ben"), "{synastry}");
    assert!(synastry.contains("Ada's Sun"), "{synastry}");
    assert!(synastry.contains("in Ben's house"), "{synastry}");
    assert!(synastry.contains("Ben's Moon in Ada's house"), "{synastry}");
    let texts: Vec<String> = catalog
        .timing
        .composites
        .iter()
        .map(|r| text_at(&h, &format!("composite-{}", r.id)))
        .collect();
    let midpoint = texts
        .iter()
        .find(|t| t.starts_with("Midpoint composite: Ada and Ben"))
        .unwrap_or_else(|| panic!("{texts:?}"));
    assert!(midpoint.contains("Ascendant"), "{midpoint}");
    let davison = texts
        .iter()
        .find(|t| t.starts_with("Davison chart: Ada and Ben, 1931-"))
        .unwrap_or_else(|| panic!("{texts:?}"));
    assert!(
        davison.contains("halfway between the birthplaces"),
        "{davison}"
    );
}

#[test]
fn a_lone_reading_asks_for_another() {
    let window = natal(
        "Ada",
        birth_at((1930, 5, 1), BirthTime::Unknown),
        "0000000000000000000000000000000d",
    );
    let h = opened(vec![window]);
    let text = text_at(&h, "natal-compare");
    assert!(
        text.contains("Seal another natal reading to compare with this one."),
        "{text}"
    );
    assert!(!has(&h, "compare-synastry"));
}
