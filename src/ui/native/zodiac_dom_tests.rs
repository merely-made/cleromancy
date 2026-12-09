// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The zodiac picker through the retained DOM: a custom ayanamsa typed into
//! the panel and a named one both reach the action, and a sidereal reading
//! names its ayanamsa.

use super::natal_v2_form_tests::{app, birth, click, has, state, text_at, type_into};
use crate::chart::zodiac::{AyanamsaRule, EquinoxChoice, named};
use crate::chart_settings::Zodiac;
use crate::civil_time::CivilTimeBasis;
use crate::ui::ConsultationAction;
use crate::ui::state::ConsultationStatus;

#[test]
fn a_custom_and_a_named_ayanamsa_reach_the_action_and_the_reading() {
    let mut h = app(state());
    assert!(click(&mut h, "chart-settings-edit").is_none());
    assert!(!has(&h, "chart-settings-zodiac-equinox-true"));
    assert!(click(&mut h, "chart-settings-zodiac-custom").is_none());
    type_into(&mut h, "cleromancy-settings-ayanamsa-value", "24.1");
    assert!(click(&mut h, "chart-settings-zodiac-equinox-true").is_none());
    let Some(ConsultationAction::CreateNatalV2 { settings, .. }) = click(&mut h, "natal-v2-read")
    else {
        panic!("the create button did not record a second-edition action");
    };
    let Zodiac::Sidereal { ayanamsa } = &settings.zodiac else {
        panic!("{:?}", settings.zodiac)
    };
    assert_eq!(
        ayanamsa.rule,
        AyanamsaRule::Precessed {
            reference_epoch_tt_jd: "2451545.0".into(),
            value_microarcseconds: 86_760_000_000,
            equinox: EquinoxChoice::True,
        }
    );

    h.update(|ui| ui.status = ConsultationStatus::Ready);
    assert!(click(&mut h, "chart-settings-zodiac-lahiri").is_none());
    let Some(ConsultationAction::CreateNatalV2 { settings, .. }) = click(&mut h, "natal-v2-read")
    else {
        panic!("the create button did not record a second-edition action");
    };
    assert_eq!(
        settings.zodiac,
        Zodiac::Sidereal {
            ayanamsa: named()[0].clone()
        }
    );
    let reading = crate::natal_v2::NatalReadingV2::seal(crate::natal_v2::NatalDraft {
        persona: "acting-persona".into(),
        subject_label: "Synthetic subject".into(),
        birth: birth(),
        question: "Which themes can I reflect on?".into(),
        time_basis: CivilTimeBasis::LocalMeanTime {},
        fold: crate::natal::FoldChoice::Refuse,
        settings,
        orientation: None,
        created_at_ms: 1_792_149_302_000,
        nonce: "0000000000000000000000000000000f".into(),
    })
    .unwrap();
    let mut ui = state();
    ui.catalog.natal_v2_readings = vec![reading];
    let h = app(ui);
    let narration = text_at(&h, "natal-v2-narration");
    assert!(narration.contains("in the sidereal zodiac"), "{narration}");
    assert!(narration.contains("Lahiri ayanamsa of date"), "{narration}");
}
