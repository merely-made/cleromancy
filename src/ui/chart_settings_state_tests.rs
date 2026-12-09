use super::*;
use crate::chart_settings::presets;

#[test]
fn every_preset_survives_the_panel_unchanged() {
    let mut state = ChartSettingsState::new();
    for preset in presets() {
        state.load(&preset);
        assert_eq!(state.to_settings(), Ok(preset));
    }
}

#[test]
fn a_newer_profile_is_offered_only_to_an_untouched_panel() {
    let mut state = ChartSettingsState::new();
    let mut saved = crate::chart_settings::traditional();
    saved.label = "Mine".into();
    let profiles = [SavedChartSettings {
        settings: saved.clone(),
        saved_at_ms: 1,
    }];
    state.label = TextInput::new("Being edited");
    state.offer(&profiles);
    assert_eq!(state.label.text(), "Being edited");
    state.load(&modern_western());
    state.offer(&profiles);
    assert_eq!(state.to_settings(), Ok(saved));
    let first = crate::chart_settings::first_edition_match();
    state.choose(&first);
    state.offer(&profiles);
    assert_eq!(state.to_settings(), Ok(first));
}

#[test]
fn every_text_slot_round_trips_through_its_element_id() {
    let mut state = ChartSettingsState::new();
    let mut slots = vec![
        SettingsText::Label,
        SettingsText::DefaultOrb,
        SettingsText::DefaultWidening,
        SettingsText::ParallelOrb,
        SettingsText::StarOrb,
        SettingsText::StarAdd,
        SettingsText::AyanamsaEpoch,
        SettingsText::AyanamsaValue,
    ];
    for i in 0..BODY_POINTS.len() {
        slots.extend([SettingsText::BodyOrb(i), SettingsText::BodyWidening(i)]);
    }
    for i in 0..BUILT_IN_ASPECTS.len() {
        slots.extend([SettingsText::AspectOrb(i), SettingsText::AspectScale(i)]);
    }
    for i in 0..CUSTOM_SLOTS {
        slots.extend([
            SettingsText::CustomName(i),
            SettingsText::CustomAngle(i),
            SettingsText::CustomOrb(i),
        ]);
    }
    let mut ids = std::collections::BTreeSet::new();
    for (n, slot) in slots.iter().enumerate() {
        assert_eq!(SettingsText::parse(&slot.id()), Some(*slot));
        assert!(ids.insert(slot.id()));
        *slot.get_mut(&mut state) = TextInput::new(n.to_string());
    }
    for (n, slot) in slots.iter().enumerate() {
        assert_eq!(slot.get(&state).text(), n.to_string());
    }
    for id in [
        "cleromancy-settings-body-orb-15",
        "cleromancy-settings-aspect-orb-18",
        "cleromancy-settings-custom-name-3",
        "cleromancy-settings-orb-1",
        "cleromancy-natal-name",
    ] {
        assert_eq!(SettingsText::parse(id), None);
    }
}

#[test]
fn custom_rows_and_body_orbs_parse_from_degrees() {
    let mut state = ChartSettingsState::new();
    state.custom[0] = CustomRow {
        enabled: true,
        id: TextInput::new("undecile"),
        angle: TextInput::new("32.727273"),
        orb: TextInput::new("1"),
    };
    state.bodies[0].orb = TextInput::new("12.5");
    let settings = state.to_settings().unwrap();
    let rule = settings
        .aspects
        .aspects
        .iter()
        .find(|r| r.id == "undecile")
        .unwrap();
    assert_eq!(
        (rule.angle_microdegrees, rule.orb_microdegrees),
        (32_727_273, 1_000_000)
    );
    let sun = settings
        .aspects
        .bodies
        .iter()
        .find(|b| b.point == "sun")
        .unwrap();
    assert_eq!(sun.value.orb_microdegrees, 12_500_000);
    state.custom[0].angle = TextInput::new("-3");
    assert!(state.to_settings().is_err());
}

#[test]
fn stars_are_added_by_name_or_number_in_catalogue_order() {
    let mut state = ChartSettingsState::new();
    for wanted in ["Spica", "3982", "regulus"] {
        state.star_add = TextInput::new(wanted);
        state.add_star().unwrap();
    }
    assert_eq!(state.stars.stars, ["star:bsc5:3982", "star:bsc5:5056"]);
    assert!(state.stars.enabled && state.star_add.text().is_empty());
    state.star_add = TextInput::new("Nowhere");
    assert!(state.add_star().unwrap_err().contains("Nowhere"));
    state.star_orb = TextInput::new("2.5");
    let settings = state.to_settings().unwrap();
    assert_eq!(settings.stars.orb_microdegrees, 2_500_000);
    state.load(&settings);
    assert_eq!(state.to_settings(), Ok(settings));
}

#[test]
fn a_custom_ayanamsa_is_read_from_its_fields_and_loads_back() {
    let mut state = ChartSettingsState::new();
    state.zodiac = Zodiac::Sidereal {
        ayanamsa: crate::chart::zodiac::named()[3].clone(),
    };
    let named = state.to_settings().unwrap();
    assert_eq!(named.zodiac, state.zodiac);
    state.choose_custom_ayanamsa();
    state.ayanamsa_value = TextInput::new("23.5");
    state.ayanamsa_equinox = EquinoxChoice::True;
    let custom = state.to_settings().unwrap();
    let Zodiac::Sidereal { ayanamsa } = &custom.zodiac else {
        panic!()
    };
    assert_eq!(
        ayanamsa.rule,
        AyanamsaRule::Precessed {
            reference_epoch_tt_jd: "2451545.0".into(),
            value_microarcseconds: 84_600_000_000,
            equinox: EquinoxChoice::True,
        }
    );
    state.load(&modern_western());
    assert_eq!(state.zodiac, Zodiac::Tropical {});
    state.load(&custom);
    assert_eq!(state.to_settings(), Ok(custom));
    state.ayanamsa_value = TextInput::new("NaN");
    assert!(state.to_settings().is_err());
    state.ayanamsa_value = TextInput::new("1");
    state.ayanamsa_epoch = TextInput::new("2.4e6");
    assert!(state.to_settings().is_err());
}
