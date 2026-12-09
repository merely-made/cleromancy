// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The zodiac in the settings panel: tropical, a named ayanamsa, or a
//! custom one entered as a value at an epoch from the mean or true equinox.

use super::{choice, note, row, text};
use crate::chart::zodiac::{CUSTOM, EquinoxChoice, named};
use crate::chart_settings::Zodiac;
use crate::ui::chart_settings_state::SettingsText;
use crate::ui::state::ConsultationUi;
use crate::ui::view::ConsultationView;

pub(super) fn zodiac_rows(ui: &ConsultationUi) -> Vec<ConsultationView> {
    let state = &ui.chart_settings;
    let chosen = match &state.zodiac {
        Zodiac::Tropical {} => None,
        Zodiac::Sidereal { ayanamsa } => Some(ayanamsa.id.as_str()),
    };
    let mut choices = vec![choice(
        "Tropical".into(),
        "chart-settings-zodiac-tropical".into(),
        chosen.is_none(),
        |ui| ui.chart_settings.zodiac = Zodiac::Tropical {},
    )];
    for ayanamsa in named() {
        let pressed = chosen == Some(ayanamsa.id.as_str());
        let key = format!("chart-settings-zodiac-{}", ayanamsa.id);
        let label = format!("Sidereal, {}", ayanamsa.label);
        choices.push(choice(label, key, pressed, move |ui| {
            ui.chart_settings.zodiac = Zodiac::Sidereal {
                ayanamsa: ayanamsa.clone(),
            };
        }));
    }
    choices.push(choice(
        "Sidereal, custom".into(),
        "chart-settings-zodiac-custom".into(),
        chosen == Some(CUSTOM),
        |ui| ui.chart_settings.choose_custom_ayanamsa(),
    ));
    let mut views = vec![
        note(
            "A sidereal zodiac takes the ayanamsa off every longitude, and for a mean ayanamsa the nutation of date too. Aspects are unchanged; signs, and Whole Sign cusps, move.",
        ),
        row("choice-row", "Zodiac", choices),
    ];
    if let Zodiac::Sidereal { ayanamsa } = &state.zodiac {
        if ayanamsa.id == CUSTOM {
            let equinoxes = [EquinoxChoice::Mean, EquinoxChoice::True]
                .into_iter()
                .map(|equinox| {
                    choice(
                        format!("From the {}", equinox.label()),
                        format!("chart-settings-zodiac-equinox-{equinox:?}").to_lowercase(),
                        state.ayanamsa_equinox == equinox,
                        move |ui| ui.chart_settings.ayanamsa_equinox = equinox,
                    )
                })
                .collect::<Vec<_>>();
            views.push(row(
                "settings-row",
                "Custom ayanamsa",
                vec![
                    text(
                        ui,
                        "Reference epoch (Julian day, TT)",
                        SettingsText::AyanamsaEpoch,
                    ),
                    text(
                        ui,
                        "Ayanamsa at that epoch (degrees)",
                        SettingsText::AyanamsaValue,
                    ),
                ],
            ));
            views.push(row("choice-row", "Measured from", equinoxes));
        } else {
            views.push(note(&ayanamsa.source));
        }
    }
    views
}
