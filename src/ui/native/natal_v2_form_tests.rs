// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The second-edition natal form and reading through the retained DOM: a
//! 1930 birth is refused under the zone database, typed into an explicit
//! offset through the production text slot, and sealed into the action. An
//! unknown time previews its civil day and reads as a window with the
//! Moon's sign change flagged.

use super::*;
use cambium_genet_winit_host::{Harness, KeyPress, Modifiers, NamedKey, inert_hooks};
use dramatis::birth::*;
use genet_scripted_dom::{NodeId, ScriptedDom};
use layout_dom_api::{LocalName, Namespace, NodeKind};
use mere_resident::personal_facts::{PersonalFactsCatalog, SubjectSummary};
use taproot::Selector;

use crate::civil_time::{CivilTimeBasis, OffsetSource};
use crate::ui::ConsultationAction;

pub(super) type App = Harness<ConsultationUi, Logic, ConsultationView>;

fn subject() -> dramatis::subject::SubjectRef {
    dramatis::subject::SubjectRef::Profile {
        id: personae::ProfileId("synthetic-subject".into()),
    }
}

pub(super) fn birth() -> ::personal_facts::BirthResource {
    birth_at(
        (1930, 5, 1),
        BirthTime::Known {
            hour: 12,
            minute: 0,
            second: 0,
        },
    )
}

pub(super) fn birth_at(date: (i32, u8, u8), time: BirthTime) -> ::personal_facts::BirthResource {
    let facts = BirthFacts {
        schema: BIRTH_FACTS_SCHEMA.into(),
        subject: subject(),
        date: CivilDate::new(date.0, date.1, date.2).unwrap(),
        time,
        place: Some(BirthPlace {
            label: "Public New York coordinate fixture".into(),
            latitude_microdegrees: Some(40_712_800),
            longitude_microdegrees: Some(-74_006_000),
            precision: "Public synthetic".into(),
        }),
        timezone: Some("America/New_York".into()),
        source: FactSource {
            label: "Public synthetic birth fixture".into(),
            reference: None,
        },
    };
    ::personal_facts::birth_resource(&facts).unwrap()
}

pub(super) fn app(state: ConsultationUi) -> App {
    let hooks: HostHooks<ConsultationUi, Logic, ConsultationView> = HostHooks {
        focused_text: Box::new(consultation_focused_text),
        ..inert_hooks()
    };
    let mut harness = Harness::with_hooks(
        Init {
            state,
            logic: crate::consultation_view as Logic,
            sheet: include_str!("../consultation.css").to_string(),
            fonts: Vec::new(),
            images: Vec::new(),
        },
        hooks,
    );
    harness.layout_at(1600.0, 12000.0);
    harness
}

pub(super) fn state() -> ConsultationUi {
    state_with(birth())
}

fn state_with(birth: ::personal_facts::BirthResource) -> ConsultationUi {
    let mut ui = ConsultationUi::new(empty_catalog());
    crate::ui::screen::select_surface(
        &mut ui.surface_tabs,
        crate::ui::screen::ConsultationScreen::Chart,
    );
    ui.natal.birth_catalog = Some(PersonalFactsCatalog {
        persona: "acting-persona".into(),
        subjects: vec![SubjectSummary {
            subject: subject(),
            label: "Synthetic subject".into(),
        }],
        births: vec![birth],
        associations: Vec::new(),
    });
    ui
}

fn attr<'a>(dom: &'a ScriptedDom, node: NodeId, name: &str) -> Option<&'a str> {
    dom.attribute(node, &Namespace::from(""), &LocalName::from(name))
}

fn find(dom: &ScriptedDom, node: NodeId, name: &str, value: &str) -> Option<NodeId> {
    if attr(dom, node, name) == Some(value) {
        return Some(node);
    }
    dom.dom_children(node)
        .find_map(|child| find(dom, child, name, value))
}

fn text(dom: &ScriptedDom, node: NodeId) -> String {
    let mut out = match dom.kind(node) {
        NodeKind::Text => dom.text(node).unwrap_or_default().to_string(),
        _ => String::new(),
    };
    for child in dom.dom_children(node) {
        out.push_str(&text(dom, child));
    }
    out
}

pub(super) fn text_at(h: &App, key: &str) -> String {
    h.with_dom(|dom| {
        let node = find(dom, dom.document(), "data-key", key)
            .unwrap_or_else(|| panic!("missing data-key {key}"));
        text(dom, node)
    })
}

pub(super) fn has(h: &App, key: &str) -> bool {
    h.with_dom(|dom| find(dom, dom.document(), "data-key", key).is_some())
}

pub(super) fn click(h: &mut App, key: &str) -> Option<ConsultationAction> {
    assert!(
        h.click_on(&Selector::role("button").with_attr("data-key", key)),
        "missing button {key}"
    );
    let mut action = None;
    h.update(|ui| action = ui.take_pending_action());
    action
}

/// Type through the same text slot and keyboard path a person uses.
pub(super) fn type_into(h: &mut App, id: &str, value: &str) {
    let node = h.with_dom(|dom| {
        let group = find(dom, dom.document(), "id", id).unwrap_or_else(|| panic!("missing {id}"));
        find(dom, group, "role", "textbox")
            .or_else(|| {
                dom.dom_children(group).find(|&child| {
                    dom.element_name(child)
                        .is_some_and(|name| matches!(name.local.as_ref(), "input" | "textarea"))
                })
            })
            .unwrap_or_else(|| panic!("missing text field in {id}"))
    });
    let (x, y, width, height) = h.painted_rect(node).expect("painted text field");
    h.click_at(x + width / 2.0, y + height / 2.0);
    assert!(
        consultation_focused_text(h.runner()).is_some(),
        "{id} did not acquire a production text slot"
    );
    h.press_key(&KeyPress::character("a").with_modifiers(Modifiers {
        meta: true,
        ..Default::default()
    }));
    h.press_key(&KeyPress::named(NamedKey::Backspace));
    h.key_injected(value);
}

#[test]
fn a_1930_birth_moves_from_refusal_to_a_sealed_explicit_offset() {
    let mut h = app(state());
    assert!(has(&h, "chart-settings-working"));
    assert!(has(&h, "natal-civil-time"));
    let refused = text_at(&h, "natal-civil-time-preview");
    assert!(refused.starts_with("Not yet: Before 1970"), "{refused}");

    assert!(click(&mut h, "natal-accept-pre-1970").is_none());
    let accepted = text_at(&h, "natal-civil-time-preview");
    assert!(
        accepted.starts_with("Resolves to 1930-05-01 16:00:00 UTC"),
        "{accepted}"
    );

    assert!(click(&mut h, "natal-basis-1").is_none());
    type_into(&mut h, "cleromancy-natal-offset", "-05:00");
    type_into(
        &mut h,
        "cleromancy-natal-offset-note",
        "A synthetic certificate",
    );
    assert!(click(&mut h, "natal-offset-source-0").is_none());
    let explicit = text_at(&h, "natal-civil-time-preview");
    assert!(
        explicit.starts_with("Resolves to 1930-05-01 17:00:00 UTC"),
        "{explicit}"
    );

    let Some(ConsultationAction::CreateNatalV2 {
        basis, settings, ..
    }) = click(&mut h, "natal-v2-read")
    else {
        panic!("the create button did not record a second-edition action");
    };
    let CivilTimeBasis::ExplicitOffset {
        offset_seconds,
        source,
        note,
    } = basis
    else {
        panic!("expected an explicit offset, got {basis:?}");
    };
    assert_eq!(offset_seconds, -5 * 3600);
    assert_eq!(source, OffsetSource::BirthRecord);
    assert_eq!(note, "A synthetic certificate");
    assert_eq!(settings, crate::chart_settings::modern_western());
}

#[test]
fn a_sealed_second_edition_reading_renders_its_sections() {
    let reading = crate::natal_v2::NatalReadingV2::seal(crate::natal_v2::NatalDraft {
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
    .unwrap();
    let mut ui = state();
    ui.catalog.natal_v2_readings = vec![reading];
    let mut h = app(ui);
    for key in [
        "natal-v2-narration",
        "natal-v2-placements",
        "natal-v2-houses",
        "natal-v2-aspects",
    ] {
        assert!(has(&h, key), "missing {key}");
    }
    let narration = text_at(&h, "natal-v2-narration");
    assert!(narration.contains("local mean time"), "{narration}");
    assert!(click(&mut h, "natal-v2-details").is_none());
    assert!(has(&h, "natal-v2-receipt"));
}

fn seal_window(
    birth: ::personal_facts::BirthResource,
    settings: crate::chart_settings::ChartSettings,
) -> crate::natal_v2::NatalReadingV2 {
    crate::natal_v2::NatalReadingV2::seal(crate::natal_v2::NatalDraft {
        persona: "acting-persona".into(),
        subject_label: "Synthetic subject".into(),
        birth,
        question: "Which themes can I reflect on?".into(),
        time_basis: CivilTimeBasis::ZoneDatabase {
            accept_pre_1970_history: false,
        },
        fold: crate::natal::FoldChoice::Refuse,
        settings,
        orientation: None,
        created_at_ms: 1_792_149_302_000,
        nonce: "0000000000000000000000000000000d".into(),
    })
    .unwrap()
}

#[test]
fn an_unknown_time_previews_its_day_and_reads_with_the_moon_flagged() {
    let mut h = app(state_with(birth_at((2000, 1, 2), BirthTime::Unknown)));
    let preview = text_at(&h, "natal-civil-time-preview");
    assert!(
        preview.contains("spans the whole civil day, 2000-01-02 05:00:00 UTC to 2000-01-03 05:00:00 UTC (24 hours)"),
        "{preview}"
    );
    let Some(ConsultationAction::CreateNatalV2 { .. }) = click(&mut h, "natal-v2-read") else {
        panic!("an unknown time should still record a second-edition action");
    };

    // The Moon spends about two and a half days in a sign, so one of four
    // consecutive days holds a change.
    let reading = (1..=4)
        .map(|day| {
            seal_window(
                birth_at((2000, 1, day), BirthTime::Unknown),
                crate::chart_settings::modern_western(),
            )
        })
        .find(|reading| match &reading.chart.outcome {
            crate::chart::ChartOutcome::Window(chart) => chart
                .points
                .iter()
                .any(|p| p.id == "moon" && !p.sign_changes.is_empty()),
            _ => false,
        })
        .expect("a day with a Moon sign change");
    let mut ui = state();
    ui.catalog.natal_v2_readings = vec![reading];
    let mut h = app(ui);
    let narration = text_at(&h, "natal-v2-narration");
    assert!(narration.contains("whole civil day"), "{narration}");
    let moon = text_at(&h, "natal-v2-window-moon");
    assert!(moon.contains("changes sign inside the window"), "{moon}");
    let sun = text_at(&h, "natal-v2-window-sun");
    assert!(sun.contains("in Capricorn throughout"), "{sun}");
    assert!(text_at(&h, "natal-v2-window").contains("No houses"));
    assert!(!has(&h, "natal-v2-houses"));
    assert!(click(&mut h, "natal-v2-details").is_none());
    assert!(text_at(&h, "natal-v2-receipt").contains("longitude crossings"));
}

#[test]
fn the_stated_time_setting_reaches_the_action_and_the_reading() {
    let approximate = BirthTime::Approximate {
        hour: 14,
        minute: 0,
        second: 0,
        uncertainty_seconds: 7_200,
    };
    let mut h = app(state_with(birth_at((2000, 6, 15), approximate)));
    let preview = text_at(&h, "natal-civil-time-preview");
    assert!(preview.contains("give or take 120 minutes"), "{preview}");
    assert!(click(&mut h, "chart-settings-edit").is_none());
    assert!(click(&mut h, "chart-settings-approximate-1").is_none());
    let Some(ConsultationAction::CreateNatalV2 { settings, .. }) = click(&mut h, "natal-v2-read")
    else {
        panic!("the create button did not record a second-edition action");
    };
    assert_eq!(
        settings.approximate_time,
        crate::chart_settings::ApproximateTime::StatedTimeWithWindow
    );
    let mut ui = state();
    ui.catalog.natal_v2_readings =
        vec![seal_window(birth_at((2000, 6, 15), approximate), settings)];
    let h = app(ui);
    let stated = text_at(&h, "natal-v2-stated");
    assert!(stated.contains("2000-06-15 18:00:00 UTC"), "{stated}");
    assert!(stated.contains("ascendant"), "{stated}");
}

#[test]
fn point_options_reach_the_action_and_the_reading_lists_them() {
    let mut h = app(state());
    assert!(click(&mut h, "chart-settings-edit").is_none());
    for key in [
        "chart-settings-node-2",
        "chart-settings-south-nodes",
        "chart-settings-lilith-1",
        "chart-settings-fortune-1",
        "chart-settings-angles",
    ] {
        assert!(click(&mut h, key).is_none(), "{key}");
    }
    let Some(ConsultationAction::CreateNatalV2 { settings, .. }) = click(&mut h, "natal-v2-read")
    else {
        panic!("the create button did not record a second-edition action");
    };
    let points = &settings.points;
    assert_eq!(points.node, crate::chart_settings::NodeChoice::True);
    assert!(points.south_nodes && points.angles_as_points);
    assert_eq!(points.lilith, crate::chart_settings::LilithChoice::Mean);
    assert_eq!(points.fortune, crate::chart_settings::FortuneChoice::BySect);
    assert_eq!(points.bodies.len(), 11, "the ten bodies and Chiron");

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
        nonce: "0000000000000000000000000000000e".into(),
    })
    .unwrap();
    let mut ui = state();
    ui.catalog.natal_v2_readings = vec![reading];
    let h = app(ui);
    let placements = text_at(&h, "natal-v2-placements");
    for name in [
        "True node",
        "True south node",
        "Mean Lilith",
        "Part of Fortune",
        "Imum coeli",
    ] {
        assert!(
            placements.contains(name),
            "{name} missing from {placements}"
        );
    }
    let (pluto, node) = (
        placements.find("Pluto").unwrap(),
        placements.find("True node").unwrap(),
    );
    assert!(pluto < node, "bodies list before points");
}

#[test]
fn a_new_house_system_and_its_fallback_reach_the_reading() {
    let mut h = app(state());
    assert!(click(&mut h, "chart-settings-edit").is_none());
    assert!(click(&mut h, "chart-settings-houses-5").is_none());
    assert!(click(&mut h, "chart-settings-fallback-4").is_none());
    let Some(ConsultationAction::CreateNatalV2 { settings, .. }) = click(&mut h, "natal-v2-read")
    else {
        panic!("the create button did not record a second-edition action");
    };
    assert_eq!(
        settings.houses.system,
        Some(crate::chart_settings::HouseSystemChoice::Koch)
    );
    assert_eq!(
        settings.houses.polar_fallback,
        crate::chart_settings::PolarFallback::Use {
            system: crate::chart_settings::HouseSystemChoice::Porphyry
        }
    );

    // Tromso at midsummer, the midheaven near Cancer: Koch cannot be drawn.
    let facts = BirthFacts {
        schema: BIRTH_FACTS_SCHEMA.into(),
        subject: subject(),
        date: CivilDate::new(2000, 6, 21).unwrap(),
        time: BirthTime::Known {
            hour: 12,
            minute: 16,
            second: 0,
        },
        place: Some(BirthPlace {
            label: "Public Tromso coordinate fixture".into(),
            latitude_microdegrees: Some(69_649_200),
            longitude_microdegrees: Some(18_955_300),
            precision: "Public synthetic".into(),
        }),
        timezone: None,
        source: FactSource {
            label: "Public synthetic birth fixture".into(),
            reference: None,
        },
    };
    let reading = crate::natal_v2::NatalReadingV2::seal(crate::natal_v2::NatalDraft {
        persona: "acting-persona".into(),
        subject_label: "Synthetic subject".into(),
        birth: ::personal_facts::birth_resource(&facts).unwrap(),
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
    let houses = text_at(&h, "natal-v2-houses");
    assert!(houses.contains("Porphyry houses"), "{houses}");
    assert!(houses.contains("Koch could not be drawn here"), "{houses}");
}
