// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The chart settings panel: presets, saved profiles, and the working settings
//! a new second-edition natal reading is sealed with.

use cambium::{button, el};

use super::super::{ConsultationView, labelled_text, short_digest};
use crate::aspects_v2::{BUILT_IN_ASPECTS, OrbCombine};
use crate::chart_settings::{
    BODY_POINTS, ChartSettings, FortuneChoice, HouseSystemChoice, LilithChoice,
    MeanLilithLongitude, NodeChoice, PointSettings, presets,
};
use crate::ui::action::ConsultationAction;
use crate::ui::chart_settings_state::{CUSTOM_SLOTS, SettingsText};
use crate::ui::state::ConsultationUi;

mod stars;
mod zodiac;

/// The point options beyond the bodies.
fn point_options(ui: &ConsultationUi) -> Vec<ConsultationView> {
    let options = &ui.chart_settings.point_options;
    let mut views = vec![note(
        "Points beyond the bodies. The true node and osculating Lilith follow the Moon's actual orbit; the mean ones smooth it. The Part of Fortune and the angles need a known time, a birthplace and a house system.",
    )];
    let pick = |key: &str, label: &str, pressed: bool, on: Box<dyn Fn(&mut PointSettings)>| {
        choice(label.to_string(), key.to_string(), pressed, move |ui| {
            on(&mut ui.chart_settings.point_options)
        })
    };
    views.push(row(
        "choice-row",
        "Lunar nodes",
        NodeChoice::ALL
            .into_iter()
            .enumerate()
            .map(|(i, value)| {
                pick(
                    &format!("chart-settings-node-{i}"),
                    value.label(),
                    options.node == value,
                    Box::new(move |p| p.node = value),
                )
            })
            .chain([pick(
                "chart-settings-south-nodes",
                "South nodes too",
                options.south_nodes,
                Box::new(|p| p.south_nodes = !p.south_nodes),
            )])
            .collect(),
    ));
    views.push(row(
        "choice-row",
        "Black Moon Lilith",
        LilithChoice::ALL
            .into_iter()
            .enumerate()
            .map(|(i, value)| {
                pick(
                    &format!("chart-settings-lilith-{i}"),
                    value.label(),
                    options.lilith == value,
                    Box::new(move |p| p.lilith = value),
                )
            })
            .collect(),
    ));
    views.push(row(
        "choice-row",
        "Mean Lilith longitude",
        MeanLilithLongitude::ALL
            .into_iter()
            .enumerate()
            .map(|(i, value)| {
                pick(
                    &format!("chart-settings-mean-lilith-{i}"),
                    value.label(),
                    options.mean_lilith_longitude == value,
                    Box::new(move |p| p.mean_lilith_longitude = value),
                )
            })
            .collect(),
    ));
    views.push(row(
        "choice-row",
        "Part of Fortune and angles",
        FortuneChoice::ALL
            .into_iter()
            .enumerate()
            .map(|(i, value)| {
                pick(
                    &format!("chart-settings-fortune-{i}"),
                    value.label(),
                    options.fortune == value,
                    Box::new(move |p| p.fortune = value),
                )
            })
            .chain([pick(
                "chart-settings-angles",
                "Angles as points",
                options.angles_as_points,
                Box::new(|p| p.angles_as_points = !p.angles_as_points),
            )])
            .collect(),
    ));
    views
}

/// `true_node` as "True node".
pub(super) fn point_name(id: &str) -> String {
    let named = match id {
        "mean_lilith" => Some("Mean Lilith"),
        "osculating_lilith" => Some("Osculating Lilith"),
        "part_of_fortune" => Some("Part of Fortune"),
        "imum_coeli" => Some("Imum coeli"),
        _ => None,
    };
    if let Some(name) = named {
        return name.into();
    }
    let spaced = id.replace('_', " ");
    let mut chars = spaced.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().chain(chars).collect())
        .unwrap_or_default()
}

pub(super) fn degrees(microdegrees: u32) -> String {
    let text = format!("{:.6}", f64::from(microdegrees) / 1e6);
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub(super) fn choice(
    label: String,
    key: String,
    pressed: bool,
    on: impl Fn(&mut ConsultationUi) + 'static,
) -> ConsultationView {
    Box::new(
        button(label, move |ui: &mut ConsultationUi, _| on(ui))
            .attr("class", "choice")
            .attr("aria-pressed", pressed.to_string())
            .attr("data-key", key),
    )
}

pub(super) fn row(class: &str, label: &str, children: Vec<ConsultationView>) -> ConsultationView {
    Box::new(
        el("div", children)
            .attr("class", class.to_string())
            .attr("role", "group")
            .attr("aria-label", label.to_string()),
    )
}

fn text(ui: &ConsultationUi, label: &str, slot: SettingsText) -> ConsultationView {
    labelled_text(
        label,
        &slot.id(),
        false,
        slot.get(&ui.chart_settings),
        move |ui: &mut ConsultationUi| slot.get_mut(&mut ui.chart_settings),
    )
}

fn note(text: &str) -> ConsultationView {
    Box::new(el("p", text.to_string()))
}

pub(super) fn panel(ui: &ConsultationUi) -> Vec<ConsultationView> {
    let state = &ui.chart_settings;
    let working = state.to_settings();
    let mut views: Vec<ConsultationView> = vec![
        Box::new(el("h2", "Chart settings")),
        note(
            "Settings choose the bodies, houses and aspects of a new natal reading. A sealed reading keeps its own copy, so changing or saving settings never alters a reading.",
        ),
        Box::new(
            el(
                "p",
                match &working {
                    Ok(settings) => format!(
                        "New readings use {} · {}.",
                        settings.label,
                        short_digest(&settings.digest())
                    ),
                    Err(error) => format!("These settings cannot be used yet: {error}"),
                },
            )
            .attr("data-key", "chart-settings-working"),
        ),
    ];
    let pressed = |settings: &ChartSettings| working.as_ref().is_ok_and(|w| w == settings);
    let preset_choices = presets()
        .into_iter()
        .enumerate()
        .map(|(index, preset)| {
            choice(
                format!("Preset: {}", preset.label),
                format!("chart-settings-preset-{index}"),
                pressed(&preset),
                move |ui| ui.chart_settings.choose(&preset),
            )
        })
        .collect();
    views.push(row("choice-row", "Presets", preset_choices));
    if !ui.catalog.chart_settings.is_empty() {
        let saved_choices = ui
            .catalog
            .chart_settings
            .iter()
            .map(|saved| {
                let settings = saved.settings.clone();
                choice(
                    format!(
                        "Saved: {} · {}",
                        settings.label,
                        crate::situation::utc_label(saved.saved_at_ms)
                    ),
                    format!("chart-settings-saved-{}", short_digest(&settings.digest())),
                    pressed(&settings),
                    move |ui| ui.chart_settings.choose(&settings),
                )
            })
            .collect();
        views.push(row("choice-row", "Saved profiles", saved_choices));
    }
    views.push(Box::new(
        button(
            if state.editing {
                "Hide the settings editor"
            } else {
                "Edit settings"
            },
            |ui: &mut ConsultationUi, _| {
                let settings = &mut ui.chart_settings;
                settings.editing = !settings.editing;
                settings.chosen = true;
            },
        )
        .attr("data-key", "chart-settings-edit")
        .attr("aria-expanded", state.editing.to_string()),
    ));
    if state.editing {
        views.extend(editor(ui));
    }
    vec![Box::new(
        el("section", views)
            .attr("class", "chart-settings")
            .attr("data-key", "chart-settings"),
    )]
}

/// The house system and the polar fallback.
fn house_rows(ui: &ConsultationUi) -> Vec<ConsultationView> {
    let state = &ui.chart_settings;
    let mut views = Vec::new();
    views.push(note(
        "House system. Without one, a reading has placements in signs only.",
    ));
    let systems = [(None, "No houses")]
        .into_iter()
        .chain(HouseSystemChoice::ALL.map(|system| (Some(system), system.label())))
        .enumerate()
        .map(|(index, (system, label))| {
            choice(
                label.to_string(),
                format!("chart-settings-houses-{index}"),
                state.house_system == system,
                move |ui| ui.chart_settings.house_system = system,
            )
        })
        .collect();
    views.push(row("choice-row", "House system", systems));
    views.push(note(
        "When the house system cannot be drawn, as with Placidus near the poles:",
    ));
    let fallbacks = [(None, "Refuse and say why".to_string())]
        .into_iter()
        .chain(
            HouseSystemChoice::ALL.map(|system| (Some(system), format!("Use {}", system.label()))),
        )
        .enumerate()
        .map(|(index, (system, label))| {
            choice(
                label,
                format!("chart-settings-fallback-{index}"),
                state.fallback == system,
                move |ui| ui.chart_settings.fallback = system,
            )
        })
        .collect();
    views.push(row("choice-row", "Polar fallback", fallbacks));
    views
}

/// The aspect table, the orb rule and parallels.
fn aspect_rows(ui: &ConsultationUi) -> Vec<ConsultationView> {
    let state = &ui.chart_settings;
    let mut views = Vec::new();
    views.push(note("How an aspect's allowed orb is set: the aspect's own orb; that orb widened by the two bodies' widening; or the mean of the two bodies' orbs (moiety), scaled by the aspect."));
    let combines = OrbCombine::ALL
        .into_iter()
        .enumerate()
        .map(|(index, combine)| {
            choice(
                combine.label().to_string(),
                format!("chart-settings-combine-{index}"),
                state.combine == combine,
                move |ui| ui.chart_settings.combine = combine,
            )
        })
        .collect();
    views.push(row("choice-row", "Orb rule", combines));

    views.push(note(
        "Aspects. Orbs are inclusive; the scale applies to the moiety rule.",
    ));
    for (index, (id, angle)) in BUILT_IN_ASPECTS.into_iter().enumerate() {
        let name = point_name(id);
        views.push(row(
            "settings-row",
            &name,
            vec![
                choice(
                    format!("{name} {}°", degrees(angle)),
                    format!("chart-settings-aspect-{id}"),
                    state.aspects[index].enabled,
                    move |ui| {
                        let aspect = &mut ui.chart_settings.aspects[index];
                        aspect.enabled = !aspect.enabled;
                    },
                ),
                text(
                    ui,
                    &format!("{name} orb (degrees)"),
                    SettingsText::AspectOrb(index),
                ),
                text(
                    ui,
                    &format!("{name} scale (per mille)"),
                    SettingsText::AspectScale(index),
                ),
            ],
        ));
    }
    views.extend(custom_aspect_rows(ui));
    views
}

/// The person's own aspects.
fn custom_aspect_rows(ui: &ConsultationUi) -> Vec<ConsultationView> {
    let state = &ui.chart_settings;
    let mut views = Vec::new();
    views.push(note(
        "Your own aspects: a name of letters and dashes, an exact angle and an orb.",
    ));
    for index in 0..CUSTOM_SLOTS {
        let number = index + 1;
        views.push(row(
            "settings-row",
            &format!("Own aspect {number}"),
            vec![
                choice(
                    format!("Use own aspect {number}"),
                    format!("chart-settings-custom-{index}"),
                    state.custom[index].enabled,
                    move |ui| {
                        let custom = &mut ui.chart_settings.custom[index];
                        custom.enabled = !custom.enabled;
                    },
                ),
                text(
                    ui,
                    &format!("Own aspect {number} name"),
                    SettingsText::CustomName(index),
                ),
                text(
                    ui,
                    &format!("Own aspect {number} angle (degrees)"),
                    SettingsText::CustomAngle(index),
                ),
                text(
                    ui,
                    &format!("Own aspect {number} orb (degrees)"),
                    SettingsText::CustomOrb(index),
                ),
            ],
        ));
    }
    views.push(row(
        "settings-row",
        "Pairs and parallels",
        vec![
            choice(
                "Keep only the nearest aspect for each pair".into(),
                "chart-settings-nearest".into(),
                state.nearest_only,
                |ui| ui.chart_settings.nearest_only = !ui.chart_settings.nearest_only,
            ),
            choice(
                "Find parallels and contraparallels".into(),
                "chart-settings-parallels".into(),
                state.parallels,
                |ui| ui.chart_settings.parallels = !ui.chart_settings.parallels,
            ),
            text(ui, "Parallel orb (degrees)", SettingsText::ParallelOrb),
        ],
    ));
    views
}

fn editor(ui: &ConsultationUi) -> Vec<ConsultationView> {
    let state = &ui.chart_settings;
    let mut views = vec![text(ui, "Profile name", SettingsText::Label)];

    views.extend(zodiac::zodiac_rows(ui));
    views.extend(house_rows(ui));

    views.push(note("Bodies, each with its own orb and widening for the orb rules that use them. A blank value uses the default."));
    for (index, id) in BODY_POINTS.into_iter().enumerate() {
        let name = point_name(id);
        views.push(row(
            "settings-row",
            &name,
            vec![
                choice(
                    name.clone(),
                    format!("chart-settings-body-{id}"),
                    state.bodies[index].enabled,
                    move |ui| {
                        let body = &mut ui.chart_settings.bodies[index];
                        body.enabled = !body.enabled;
                    },
                ),
                text(
                    ui,
                    &format!("{name} orb (degrees)"),
                    SettingsText::BodyOrb(index),
                ),
                text(
                    ui,
                    &format!("{name} widening (per mille)"),
                    SettingsText::BodyWidening(index),
                ),
            ],
        ));
    }
    views.extend(point_options(ui));
    views.extend(stars::star_rows(ui));
    views.push(row(
        "settings-row",
        "Default body orb",
        vec![
            text(ui, "Default body orb (degrees)", SettingsText::DefaultOrb),
            text(
                ui,
                "Default widening (per mille)",
                SettingsText::DefaultWidening,
            ),
        ],
    ));

    views.extend(aspect_rows(ui));
    views.push(row(
        "settings-row",
        "Approximate birth time",
        crate::chart_settings::ApproximateTime::ALL
            .into_iter()
            .enumerate()
            .map(|(index, choice_value)| {
                choice(
                    choice_value.label().into(),
                    format!("chart-settings-approximate-{index}"),
                    state.approximate_time == choice_value,
                    move |ui| ui.chart_settings.approximate_time = choice_value,
                )
            })
            .collect(),
    ));
    views.push(Box::new(
        button("Save as a profile", |ui: &mut ConsultationUi, _| {
            match ui.chart_settings.to_settings() {
                Ok(settings) => {
                    ui.chart_settings.loaded = settings.clone();
                    ui.record_action(Some(ConsultationAction::SaveChartSettings { settings }));
                },
                Err(error) => ui.error = Some(error),
            }
        })
        .attr("data-key", "chart-settings-save"),
    ));
    views
}
