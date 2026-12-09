// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Fixed stars in the settings panel: on or off, the traditional set, stars
//! added by name or number, and the contact orb.

use cambium::button;

use super::{choice, note, row, text};
use crate::chart::stars::{StarSettings, TRADITIONAL_STARS};
use crate::ui::chart_settings_state::SettingsText;
use crate::ui::state::ConsultationUi;
use crate::ui::view::ConsultationView;

pub(super) fn star_rows(ui: &ConsultationUi) -> Vec<ConsultationView> {
    let state = &ui.chart_settings;
    let catalogue = turquet::stars::bundled();
    let mut views = vec![note(&format!(
        "Fixed stars from the {} catalogue, {} stars to magnitude 5. A star is in contact with a point within the orb in longitude. Stars need an exact birth time.",
        catalogue.id(),
        catalogue.stars().len()
    ))];
    views.push(row(
        "choice-row",
        "Fixed stars",
        vec![
            choice(
                if state.stars.enabled {
                    "Stars on".into()
                } else {
                    "Stars off".into()
                },
                "chart-settings-stars".into(),
                state.stars.enabled,
                |ui| {
                    let stars = &mut ui.chart_settings.stars;
                    stars.enabled = !stars.enabled;
                },
            ),
            choice(
                format!(
                    "Use the traditional {} ({})",
                    TRADITIONAL_STARS.len(),
                    TRADITIONAL_STARS.join(", ")
                ),
                "chart-settings-stars-traditional".into(),
                false,
                |ui| {
                    ui.chart_settings.stars = StarSettings::traditional(turquet::stars::bundled());
                },
            ),
        ],
    ));
    for (index, id) in state.stars.stars.iter().enumerate() {
        let star = catalogue.by_point_id(id);
        let label = match star.and_then(|star| star.name()) {
            Some(name) => format!("{name} (HR {})", star.map_or(0, |s| s.number())),
            None => format!("HR {}", star.map_or(0, |s| s.number())),
        };
        let id = id.clone();
        views.push(Box::new(
            button(
                format!("Remove {label}"),
                move |ui: &mut ConsultationUi, _| {
                    ui.chart_settings.stars.stars.retain(|kept| *kept != id);
                },
            )
            .attr("data-key", format!("chart-settings-star-remove-{index}")),
        ));
    }
    views.push(row(
        "settings-row",
        "Add a star",
        vec![
            text(
                ui,
                "Add a star (IAU name or HR number)",
                SettingsText::StarAdd,
            ),
            Box::new(
                button("Add star", |ui: &mut ConsultationUi, _| {
                    if let Err(error) = ui.chart_settings.add_star() {
                        ui.error = Some(error);
                    }
                })
                .attr("data-key", "chart-settings-star-add"),
            ),
            text(ui, "Star orb (degrees)", SettingsText::StarOrb),
        ],
    ));
    views
}
