// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The working chart settings: what the settings panel edits and what a new
//! second-edition reading is sealed with.

use cambium::TextInput;

use crate::aspects_v2::{
    AspectRule, AspectSettings, BUILT_IN_ASPECTS, BodyOrb, BodyOrbValue, OrbCombine,
    ParallelSettings,
};
use crate::chart::stars::StarSettings;
use crate::chart_settings::{
    ApproximateTime, BODY_POINTS, CHART_SETTINGS_SCHEMA, ChartSettings, HouseSettings,
    HouseSystemChoice, PointSettings, PolarFallback, SavedChartSettings, Zodiac, modern_western,
};

pub(super) const CUSTOM_SLOTS: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct AspectRow {
    pub(super) enabled: bool,
    pub(super) orb: TextInput,
    pub(super) scale: TextInput,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct CustomRow {
    pub(super) enabled: bool,
    pub(super) id: TextInput,
    pub(super) angle: TextInput,
    pub(super) orb: TextInput,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct BodyRow {
    pub(super) enabled: bool,
    pub(super) orb: TextInput,
    pub(super) widening: TextInput,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct ChartSettingsState {
    pub(super) editing: bool,
    /// Set once the person loads, edits into or saves a profile; from then on
    /// a catalog refresh no longer offers one.
    pub(super) chosen: bool,
    /// The settings last loaded or saved; a catalog refresh offers a newer
    /// profile only while the panel still matches these.
    pub(super) loaded: ChartSettings,
    pub(super) label: TextInput,
    pub(super) house_system: Option<HouseSystemChoice>,
    pub(super) fallback: Option<HouseSystemChoice>,
    pub(super) bodies: [BodyRow; BODY_POINTS.len()],
    pub(super) aspects: [AspectRow; 18],
    pub(super) custom: [CustomRow; CUSTOM_SLOTS],
    pub(super) combine: OrbCombine,
    pub(super) default_orb: TextInput,
    pub(super) default_widening: TextInput,
    pub(super) nearest_only: bool,
    pub(super) parallels: bool,
    pub(super) parallel_orb: TextInput,
    pub(super) approximate_time: ApproximateTime,
    /// Nodes, Lilith, the Part of Fortune and angles; its `bodies` is unused.
    pub(super) point_options: PointSettings,
    /// Whether stars are on and which; its orb is the text field's.
    pub(super) stars: StarSettings,
    pub(super) star_orb: TextInput,
    /// A star to add, by IAU name or HR number.
    pub(super) star_add: TextInput,
}

fn degrees_text(microdegrees: u32) -> String {
    let text = format!(
        "{}.{:06}",
        microdegrees / 1_000_000,
        microdegrees % 1_000_000
    );
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

fn microdegrees(label: &str, text: &str) -> Result<u32, String> {
    let value = super::chart_input::degrees(text, 6).map_err(|e| format!("{label}: {e}"))?;
    value
        .parse::<u32>()
        .map_err(|_| format!("{label}: enter a number of degrees, at least 0."))
}

fn permille(label: &str, text: &str) -> Result<u32, String> {
    text.trim()
        .parse::<u32>()
        .map_err(|_| format!("{label}: enter a whole number per mille, such as 1000."))
}

impl ChartSettingsState {
    pub(super) fn new() -> Self {
        let blank = || TextInput::default();
        let mut state = Self {
            editing: false,
            chosen: false,
            loaded: modern_western(),
            label: blank(),
            house_system: None,
            fallback: None,
            bodies: std::array::from_fn(|_| BodyRow {
                enabled: false,
                orb: blank(),
                widening: blank(),
            }),
            aspects: std::array::from_fn(|_| AspectRow {
                enabled: false,
                orb: blank(),
                scale: blank(),
            }),
            custom: std::array::from_fn(|_| CustomRow {
                enabled: false,
                id: blank(),
                angle: blank(),
                orb: blank(),
            }),
            combine: OrbCombine::AspectOnly,
            default_orb: blank(),
            default_widening: blank(),
            nearest_only: false,
            parallels: false,
            parallel_orb: blank(),
            approximate_time: ApproximateTime::WindowOnly,
            point_options: PointSettings::default(),
            stars: StarSettings::default(),
            star_orb: blank(),
            star_add: blank(),
        };
        state.load(&modern_western());
        state
    }

    /// Fill every field from `settings`. Rules beyond the custom slots are
    /// dropped from the panel; the profile itself is unchanged.
    pub(super) fn load(&mut self, settings: &ChartSettings) {
        let aspects = &settings.aspects;
        self.loaded = settings.clone();
        self.label = TextInput::new(settings.label.clone());
        self.house_system = settings.houses.system;
        self.approximate_time = settings.approximate_time;
        self.point_options = PointSettings {
            bodies: Vec::new(),
            ..settings.points.clone()
        };
        self.fallback = match &settings.houses.polar_fallback {
            PolarFallback::Refuse {} => None,
            PolarFallback::Use { system } => Some(*system),
        };
        for (row, id) in self.bodies.iter_mut().zip(BODY_POINTS) {
            let orb = aspects.bodies.iter().find(|body| body.point == id);
            row.enabled = settings.points.bodies.iter().any(|body| body == id);
            row.orb = TextInput::new(
                orb.map(|b| degrees_text(b.value.orb_microdegrees))
                    .unwrap_or_default(),
            );
            row.widening = TextInput::new(
                orb.map(|b| b.value.widening_permille.to_string())
                    .unwrap_or_default(),
            );
        }
        for (row, (id, angle)) in self.aspects.iter_mut().zip(BUILT_IN_ASPECTS) {
            let rule = aspects
                .aspects
                .iter()
                .find(|rule| rule.id == id && rule.angle_microdegrees == angle);
            row.enabled = rule.is_some_and(|rule| rule.enabled);
            row.orb = TextInput::new(
                rule.map(|r| degrees_text(r.orb_microdegrees))
                    .unwrap_or_default(),
            );
            row.scale = TextInput::new(rule.map_or(1000, |r| r.scale_permille).to_string());
        }
        let mut custom = aspects.aspects.iter().filter(|rule| {
            !BUILT_IN_ASPECTS.contains(&(rule.id.as_str(), rule.angle_microdegrees))
        });
        for row in &mut self.custom {
            let rule = custom.next();
            row.enabled = rule.is_some_and(|rule| rule.enabled);
            row.id = TextInput::new(rule.map(|r| r.id.clone()).unwrap_or_default());
            row.angle = TextInput::new(
                rule.map(|r| degrees_text(r.angle_microdegrees))
                    .unwrap_or_default(),
            );
            row.orb = TextInput::new(
                rule.map(|r| degrees_text(r.orb_microdegrees))
                    .unwrap_or_default(),
            );
        }
        self.combine = aspects.combine;
        self.default_orb = TextInput::new(degrees_text(aspects.default_body.orb_microdegrees));
        self.default_widening = TextInput::new(aspects.default_body.widening_permille.to_string());
        self.nearest_only = aspects.nearest_only;
        self.parallels = aspects.parallels.enabled;
        self.parallel_orb = TextInput::new(degrees_text(aspects.parallels.orb_microdegrees));
        self.stars = settings.stars.clone();
        self.star_orb = TextInput::new(degrees_text(settings.stars.orb_microdegrees));
        self.star_add = TextInput::default();
    }

    /// The settings the panel describes, validated.
    pub(super) fn to_settings(&self) -> Result<ChartSettings, String> {
        let default_body = BodyOrbValue {
            orb_microdegrees: microdegrees("Default body orb", self.default_orb.text())?,
            widening_permille: permille("Default body widening", self.default_widening.text())?,
        };
        let mut rules = Vec::new();
        for (row, (id, angle)) in self.aspects.iter().zip(BUILT_IN_ASPECTS) {
            if row.enabled || !row.orb.text().trim().is_empty() {
                rules.push(AspectRule {
                    id: id.into(),
                    angle_microdegrees: angle,
                    orb_microdegrees: microdegrees(id, row.orb.text())?,
                    scale_permille: permille(id, row.scale.text())?,
                    enabled: row.enabled,
                });
            }
        }
        for row in &self.custom {
            let id = row.id.text().trim();
            if id.is_empty() {
                continue;
            }
            rules.push(AspectRule {
                id: id.into(),
                angle_microdegrees: microdegrees(id, row.angle.text())?,
                orb_microdegrees: microdegrees(id, row.orb.text())?,
                scale_permille: 1000,
                enabled: row.enabled,
            });
        }
        rules.sort_by(|a, b| (a.angle_microdegrees, &a.id).cmp(&(b.angle_microdegrees, &b.id)));
        let mut bodies = Vec::new();
        for (row, id) in self.bodies.iter().zip(BODY_POINTS) {
            let (orb, widening) = (row.orb.text().trim(), row.widening.text().trim());
            if orb.is_empty() && widening.is_empty() {
                continue;
            }
            bodies.push(BodyOrb {
                point: id.into(),
                value: BodyOrbValue {
                    orb_microdegrees: if orb.is_empty() {
                        default_body.orb_microdegrees
                    } else {
                        microdegrees(id, orb)?
                    },
                    widening_permille: if widening.is_empty() {
                        default_body.widening_permille
                    } else {
                        permille(id, widening)?
                    },
                },
            });
        }
        bodies.sort_by(|a, b| a.point.cmp(&b.point));
        let settings = ChartSettings {
            schema: CHART_SETTINGS_SCHEMA.into(),
            label: self.label.text().trim().to_string(),
            zodiac: Zodiac::Tropical {},
            houses: HouseSettings {
                system: self.house_system,
                polar_fallback: self.fallback.map_or(PolarFallback::Refuse {}, |system| {
                    PolarFallback::Use { system }
                }),
            },
            points: PointSettings {
                bodies: self
                    .bodies
                    .iter()
                    .zip(BODY_POINTS)
                    .filter(|(row, _)| row.enabled)
                    .map(|(_, id)| id.to_string())
                    .collect(),
                ..self.point_options.clone()
            },
            aspects: AspectSettings {
                aspects: rules,
                combine: self.combine,
                bodies,
                default_body,
                nearest_only: self.nearest_only,
                parallels: ParallelSettings {
                    enabled: self.parallels,
                    orb_microdegrees: microdegrees("Parallel orb", self.parallel_orb.text())?,
                },
            },
            approximate_time: self.approximate_time,
            stars: StarSettings {
                orb_microdegrees: microdegrees("Star orb", self.star_orb.text())?,
                ..self.stars.clone()
            },
        };
        settings.validate()?;
        Ok(settings)
    }

    /// Add the star the add field names, by IAU name or HR number, in
    /// catalogue order; the field clears.
    pub(super) fn add_star(&mut self) -> Result<(), String> {
        let catalogue = turquet::stars::bundled();
        let wanted = self.star_add.text().trim();
        let star = match wanted.parse::<u32>() {
            Ok(number) => catalogue.star(number),
            Err(_) => catalogue.named(wanted),
        }
        .ok_or_else(|| {
            format!(
                "No star named or numbered \"{wanted}\" in the bundled catalogue (to magnitude 5)."
            )
        })?;
        let id = catalogue.point_id(star);
        if !self.stars.stars.contains(&id) {
            self.stars.stars.push(id);
            self.stars.stars.sort_by_key(|id| {
                catalogue
                    .by_point_id(id)
                    .map_or(u32::MAX, |star| star.number())
            });
        }
        self.stars.enabled = true;
        self.star_add = TextInput::default();
        Ok(())
    }

    /// The person picked a preset or a saved profile.
    pub(super) fn choose(&mut self, settings: &ChartSettings) {
        self.load(settings);
        self.chosen = true;
    }

    /// Offer the newest saved profile, or the default preset, until the
    /// person picks one or changes the panel.
    pub(super) fn offer(&mut self, profiles: &[SavedChartSettings]) {
        let target = profiles
            .first()
            .map_or_else(modern_western, |saved| saved.settings.clone());
        if !self.chosen && target != self.loaded && self.to_settings().as_ref() == Ok(&self.loaded)
        {
            self.load(&target);
        }
    }
}

/// A text field of the settings panel, named by its element id so the native
/// host can route typing to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SettingsText {
    Label,
    DefaultOrb,
    DefaultWidening,
    ParallelOrb,
    StarOrb,
    StarAdd,
    BodyOrb(usize),
    BodyWidening(usize),
    AspectOrb(usize),
    AspectScale(usize),
    CustomName(usize),
    CustomAngle(usize),
    CustomOrb(usize),
}

const TEXT_ID_PREFIX: &str = "cleromancy-settings-";

impl SettingsText {
    fn name(self) -> (&'static str, Option<usize>) {
        match self {
            Self::Label => ("label", None),
            Self::DefaultOrb => ("default-orb", None),
            Self::DefaultWidening => ("default-widening", None),
            Self::ParallelOrb => ("parallel-orb", None),
            Self::StarOrb => ("star-orb", None),
            Self::StarAdd => ("star-add", None),
            Self::BodyOrb(i) => ("body-orb", Some(i)),
            Self::BodyWidening(i) => ("body-widening", Some(i)),
            Self::AspectOrb(i) => ("aspect-orb", Some(i)),
            Self::AspectScale(i) => ("aspect-scale", Some(i)),
            Self::CustomName(i) => ("custom-name", Some(i)),
            Self::CustomAngle(i) => ("custom-angle", Some(i)),
            Self::CustomOrb(i) => ("custom-orb", Some(i)),
        }
    }

    pub(super) fn id(self) -> String {
        match self.name() {
            (name, Some(index)) => format!("{TEXT_ID_PREFIX}{name}-{index}"),
            (name, None) => format!("{TEXT_ID_PREFIX}{name}"),
        }
    }

    pub(super) fn parse(id: &str) -> Option<Self> {
        let rest = id.strip_prefix(TEXT_ID_PREFIX)?;
        let fixed = [
            Self::Label,
            Self::DefaultOrb,
            Self::DefaultWidening,
            Self::ParallelOrb,
            Self::StarOrb,
            Self::StarAdd,
        ];
        if let Some(slot) = fixed.into_iter().find(|slot| slot.name().0 == rest) {
            return Some(slot);
        }
        let (name, index) = rest.rsplit_once('-')?;
        let index = index.parse::<usize>().ok()?;
        let (slot, count) = match name {
            "body-orb" => (Self::BodyOrb(index), BODY_POINTS.len()),
            "body-widening" => (Self::BodyWidening(index), BODY_POINTS.len()),
            "aspect-orb" => (Self::AspectOrb(index), BUILT_IN_ASPECTS.len()),
            "aspect-scale" => (Self::AspectScale(index), BUILT_IN_ASPECTS.len()),
            "custom-name" => (Self::CustomName(index), CUSTOM_SLOTS),
            "custom-angle" => (Self::CustomAngle(index), CUSTOM_SLOTS),
            "custom-orb" => (Self::CustomOrb(index), CUSTOM_SLOTS),
            _ => return None,
        };
        (index < count).then_some(slot)
    }

    pub(super) fn get(self, state: &ChartSettingsState) -> &TextInput {
        match self {
            Self::Label => &state.label,
            Self::DefaultOrb => &state.default_orb,
            Self::DefaultWidening => &state.default_widening,
            Self::ParallelOrb => &state.parallel_orb,
            Self::StarOrb => &state.star_orb,
            Self::StarAdd => &state.star_add,
            Self::BodyOrb(i) => &state.bodies[i].orb,
            Self::BodyWidening(i) => &state.bodies[i].widening,
            Self::AspectOrb(i) => &state.aspects[i].orb,
            Self::AspectScale(i) => &state.aspects[i].scale,
            Self::CustomName(i) => &state.custom[i].id,
            Self::CustomAngle(i) => &state.custom[i].angle,
            Self::CustomOrb(i) => &state.custom[i].orb,
        }
    }

    pub(super) fn get_mut(self, state: &mut ChartSettingsState) -> &mut TextInput {
        match self {
            Self::Label => &mut state.label,
            Self::DefaultOrb => &mut state.default_orb,
            Self::DefaultWidening => &mut state.default_widening,
            Self::ParallelOrb => &mut state.parallel_orb,
            Self::StarOrb => &mut state.star_orb,
            Self::StarAdd => &mut state.star_add,
            Self::BodyOrb(i) => &mut state.bodies[i].orb,
            Self::BodyWidening(i) => &mut state.bodies[i].widening,
            Self::AspectOrb(i) => &mut state.aspects[i].orb,
            Self::AspectScale(i) => &mut state.aspects[i].scale,
            Self::CustomName(i) => &mut state.custom[i].id,
            Self::CustomAngle(i) => &mut state.custom[i].angle,
            Self::CustomOrb(i) => &mut state.custom[i].orb,
        }
    }
}

#[cfg(test)]
mod tests {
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
}
