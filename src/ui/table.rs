// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Table preferences persist. Personal arrangement and reveal are keyed by session, not by a result.

use super::ConsultationUi;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, time::Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CardSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl CardSize {
    pub(crate) fn scale(self) -> f32 {
        match self {
            Self::Small => 0.8,
            Self::Medium => 1.,
            Self::Large => 1.25,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Reversal {
    Turn,
    Mark,
    #[default]
    Both,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkyBand {
    Off,
    Signs,
    #[default]
    SignsAndPlanets,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SkyLabels {
    Glyphs,
    #[default]
    Names,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Lines {
    All,
    #[default]
    OnFocus,
    Off,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum FaceStyle {
    #[default]
    Pips,
    Glyph,
    Text,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Overlay {
    #[default]
    Deck,
    BookT,
    Thierens,
    Compare,
}

pub(crate) mod personal;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TableSettings {
    pub card_size: CardSize,
    pub face: FaceStyle,
    pub overlay: Overlay,
    pub reversal: Reversal,
    pub animate_flip: bool,
    pub sky_band: SkyBand,
    pub sky_labels: SkyLabels,
    pub relation_lines: Lines,
}

impl Default for TableSettings {
    fn default() -> Self {
        Self {
            face: FaceStyle::default(),
            overlay: Overlay::default(),
            card_size: CardSize::default(),
            reversal: Reversal::default(),
            animate_flip: true,
            sky_band: SkyBand::default(),
            sky_labels: SkyLabels::default(),
            relation_lines: Lines::default(),
        }
    }
}

const TURN_SECONDS: f32 = 0.42;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TableState {
    settings: TableSettings,
    pub(crate) local: personal::Local,
    pub(crate) ink: super::card_art::Ink,
    pub(crate) keyboard: Option<String>,
    // None is a completed turn. Repeated results still turn independently.
    turns: BTreeMap<String, Option<Instant>>,
    frame: Option<Instant>,
}

impl TableState {
    pub(super) fn clear(&mut self) {
        self.turns.clear();
        self.local.cancel();
        self.keyboard = None;
        self.frame = None;
    }

    pub(super) fn moving(&self) -> bool {
        self.turns.values().any(Option::is_some)
    }

    pub(super) fn tick(&mut self, now: Instant, motion: tabard::Motion) {
        self.frame = Some(now);
        for start in self.turns.values_mut() {
            if motion != tabard::Motion::Full
                || start.is_some_and(|t| now.duration_since(t).as_secs_f32() >= TURN_SECONDS)
            {
                *start = None;
            }
        }
    }

    pub(super) fn angle(&self, position: &str) -> f32 {
        let Some(Some(start)) = self.turns.get(position) else {
            return 180.;
        };
        let t = (self
            .frame
            .unwrap_or(*start)
            .saturating_duration_since(*start)
            .as_secs_f32()
            / TURN_SECONDS)
            .min(1.);
        180. * t * t * (3. - 2. * t)
    }
}

impl ConsultationUi {
    pub fn table_settings(&self) -> TableSettings {
        self.today.table.settings
    }

    pub fn set_table_settings(&mut self, settings: TableSettings) {
        self.today.table.settings = settings;
        if !settings.animate_flip {
            for turn in self.today.table.turns.values_mut() {
                *turn = None;
            }
        }
    }

    pub(super) fn face_up(&self, position: &str) -> bool {
        self.detail
            .as_ref()
            .is_some_and(|d| d.field.rules == crate::UNIFORM_DIE_RULE)
            || self
                .detail
                .as_ref()
                .is_some_and(|d| self.today.table.local.visible(&d.session.id, position))
    }

    pub(super) fn turn_card(&mut self, position: &str) {
        let Some(d) = &self.detail else { return };
        if !d.session.placements.iter().any(|p| p.position == position) {
            return;
        }
        if self.face_up(position) {
            return;
        }
        self.today.table.local.reveal(&d.session.id, position);
        let animate = self.table_settings().animate_flip;
        self.today
            .table
            .turns
            .entry(position.into())
            .or_insert_with(|| animate.then(Instant::now));
    }

    pub(super) fn show_spread(&mut self) {
        if let Some(detail) = &self.detail {
            let now = self.table_settings().animate_flip.then(Instant::now);
            for placement in &detail.session.placements {
                if self.face_up(&placement.position) {
                    continue;
                }
                self.today
                    .table
                    .local
                    .reveal(&detail.session.id, &placement.position);
                self.today
                    .table
                    .turns
                    .entry(placement.position.clone())
                    .or_insert(now);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reduced_motion_finishes_on_the_first_frame() {
        for motion in [tabard::Motion::Reduced, tabard::Motion::None] {
            let mut state = TableState::default();
            let start = Instant::now();
            state.turns.insert("focus".into(), Some(start));
            state.tick(start, motion);
            assert_eq!(state.angle("focus"), 180.);
            assert!(!state.moving());
        }
    }

    #[test]
    fn flip_crosses_edge_on_then_stops_requesting_frames() {
        let mut state = TableState::default();
        let start = Instant::now();
        state.turns.insert("focus".into(), Some(start));
        assert!(state.moving());
        assert_eq!(state.angle("focus"), 0.);
        state.tick(
            start + std::time::Duration::from_millis(210),
            tabard::Motion::Full,
        );
        assert!((state.angle("focus") - 90.).abs() < 0.01);
        state.tick(
            start + std::time::Duration::from_millis(425),
            tabard::Motion::Full,
        );
        assert_eq!(state.angle("focus"), 180.);
        assert!(!state.moving());
    }
}
