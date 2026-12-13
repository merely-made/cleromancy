// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The persisted Today layout setting, written by the program as JSON beside
//! the window placement.

use super::{ApplicationUi, Child, ConsultationCtx};
use crate::{ConsultationUi, ui::table::*};
use cambium::{PointerClick, button, el, text};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct TodaySettings {
    keep_form_beside: bool,
    #[serde(default)]
    table: TableSettings,
}

pub(super) struct TodayLayoutStore {
    path: Option<PathBuf>,
    saved: TodaySettings,
}

impl TodayLayoutStore {
    /// `None` keeps the setting in memory only (scenario runs).
    pub(super) fn load(path: Option<PathBuf>) -> Self {
        let saved = path.as_deref().map(read).unwrap_or_default();
        Self { path, saved }
    }

    pub(super) fn apply(&self, ui: &mut ConsultationUi) {
        ui.set_keep_form_beside(self.saved.keep_form_beside);
        ui.set_table_settings(self.saved.table);
    }

    pub(super) fn sync(&mut self, ui: &ConsultationUi) {
        let settings = TodaySettings {
            keep_form_beside: ui.keep_form_beside(),
            table: ui.table_settings(),
        };
        if settings == self.saved {
            return;
        }
        let Some(path) = &self.path else { return };
        let result = serde_json::to_vec(&settings)
            .map_err(std::io::Error::other)
            .and_then(|bytes| muniment::atomic_file::write_bytes_atomic(path, &bytes));
        if let Err(error) = result {
            eprintln!("Cleromancy could not save its Today layout: {error}");
        } else {
            self.saved = settings;
        }
    }
}

fn read(path: &Path) -> TodaySettings {
    std::fs::File::open(path)
        .ok()
        .and_then(|file| serde_json::from_reader(file).ok())
        .unwrap_or_default()
}

pub(super) fn animate(ctx: &mut ConsultationCtx<'_>) -> bool {
    if !ctx.runner.state().consultation.today.table.moving() {
        return false;
    }
    ctx.runner.update(|s| {
        let motion = s
            .appearance
            .applied()
            .map_or(tabard::Motion::Full, |t| t.measures.motion);
        s.consultation
            .today
            .table
            .tick(std::time::Instant::now(), motion);
    });
    ctx.runner.state().consultation.today.table.moving()
}

fn choices<T: Copy + Eq + 'static>(
    name: &'static str,
    current: T,
    options: &[(T, &'static str)],
    set: fn(&mut TableSettings, T),
) -> Child {
    let mut items: Vec<Child> = vec![Box::new(el("strong", text(name)))];
    items.extend(options.iter().map(|&(value, label)| {
        Box::new(
            button(label, move |state: &mut ApplicationUi, _: PointerClick| {
                let mut settings = state.consultation.table_settings();
                set(&mut settings, value);
                state.consultation.set_table_settings(settings);
            })
            .attr("aria-label", format!("{name}: {label}"))
            .attr("aria-pressed", (value == current).to_string()),
        ) as Child
    }));
    Box::new(
        el("div", items)
            .attr("class", "cleromancy-appearance-options")
            .attr("role", "group")
            .attr("aria-label", name),
    )
}

pub(super) fn controls(ui: &ConsultationUi) -> Vec<Child> {
    let s = ui.table_settings();
    vec![
        Box::new(el("h3", text("Reading table"))),
        choices(
            "Card size",
            s.card_size,
            &[
                (CardSize::Small, "Small"),
                (CardSize::Medium, "Medium"),
                (CardSize::Large, "Large"),
            ],
            |s, v| s.card_size = v,
        ),
        choices(
            "Reversals",
            s.reversal,
            &[
                (Reversal::Turn, "Turn"),
                (Reversal::Mark, "Mark"),
                (Reversal::Both, "Both"),
            ],
            |s, v| s.reversal = v,
        ),
        choices(
            "Flip animation",
            s.animate_flip,
            &[(true, "On"), (false, "Off")],
            |s, v| s.animate_flip = v,
        ),
        choices(
            "Sky band",
            s.sky_band,
            &[
                (SkyBand::Off, "Off"),
                (SkyBand::Signs, "Signs"),
                (SkyBand::SignsAndPlanets, "Signs and planets"),
            ],
            |s, v| s.sky_band = v,
        ),
        choices(
            "Sky labels",
            s.sky_labels,
            &[(SkyLabels::Glyphs, "Glyphs"), (SkyLabels::Names, "Names")],
            |s, v| s.sky_labels = v,
        ),
        choices(
            "Relation lines",
            s.relation_lines,
            &[
                (Lines::All, "All"),
                (Lines::OnFocus, "On focus"),
                (Lines::Off, "Off"),
            ],
            |s, v| s.relation_lines = v,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn setting_survives_relaunch_and_ignores_damage() {
        let root = tempfile::tempdir().unwrap();
        let path = root.path().join("today.json");
        let mut ui = ConsultationUi::new(super::super::empty_catalog());
        std::fs::write(&path, r#"{"keep_form_beside":true}"#).unwrap();
        let mut store = TodayLayoutStore::load(Some(path.clone()));
        store.apply(&mut ui);
        assert!(ui.keep_form_beside());
        assert_eq!(ui.table_settings(), TableSettings::default());
        let table = TableSettings {
            card_size: CardSize::Large,
            reversal: Reversal::Mark,
            animate_flip: false,
            sky_band: SkyBand::Off,
            sky_labels: SkyLabels::Glyphs,
            relation_lines: Lines::Off,
        };
        ui.set_table_settings(table);
        store.sync(&ui);
        assert_eq!(
            TodayLayoutStore::load(Some(path.clone())).saved,
            TodaySettings {
                keep_form_beside: true,
                table
            }
        );
        ui.set_keep_form_beside(false);
        store.sync(&ui);
        assert!(
            !TodayLayoutStore::load(Some(path.clone()))
                .saved
                .keep_form_beside
        );
        std::fs::write(&path, b"partial").unwrap();
        assert_eq!(
            TodayLayoutStore::load(Some(path)).saved,
            TodaySettings::default()
        );
    }
}
