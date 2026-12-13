// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{ConsultationUi, ConsultationView, TableLayout};
use crate::ui::table::Overlay;
use cambium::{button, el};

pub(super) fn bar(ui: &ConsultationUi, table: &TableLayout) -> ConsultationView {
    let d = ui.detail.as_ref().unwrap();
    let sid = &d.session.id;
    let mut row: Vec<ConsultationView> = Vec::new();
    let editing = ui.today.table.local.draft.is_some();
    if !editing {
        if table.slots.iter().any(|s| !ui.face_up(&s.id)) {
            let id = sid.clone();
            row.push(Box::new(
                button("Reveal all", move |ui: &mut ConsultationUi, _| {
                    if ui.detail.as_ref().is_some_and(|d| d.session.id == id) {
                        ui.show_spread();
                    }
                })
                .attr("data-key", "turn-all"),
            ));
        }
        if d.field.tarot.is_some() {
            row.push(Box::new(
                el::<_, ConsultationUi, ()>("span", "Tradition").attr("class", "table-label"),
            ));
            for (overlay, label) in [
                (Overlay::Deck, "Deck only"),
                (Overlay::BookT, "Book T"),
                (Overlay::Thierens, "Thierens"),
                (Overlay::Compare, "Compare"),
            ] {
                row.push(Box::new(
                    button(label, move |ui: &mut ConsultationUi, _| {
                        let mut settings = ui.table_settings();
                        settings.overlay = overlay;
                        ui.set_table_settings(settings);
                    })
                    .attr("data-key", format!("overlay:{overlay:?}"))
                    .attr(
                        "aria-pressed",
                        (ui.table_settings().overlay == overlay).to_string(),
                    ),
                ));
            }
        }
        row.push(Box::new(
            button("Arrange", |ui: &mut ConsultationUi, _| {
                if let Some(d) = &ui.detail {
                    ui.today
                        .table
                        .local
                        .begin(&d.session.id, TableLayout::for_reading(d));
                }
            })
            .attr("data-key", "arrange-table"),
        ));
    } else {
        let size = [table.width, table.height];
        let target = ui.focused_position(d);
        row.push(Box::new(
            el::<_, ConsultationUi, ()>("span", "Drag or select a position to move it.")
                .attr("class", "table-label"),
        ));
        for (label, x, y) in [
            ("Left", -350, 0),
            ("Right", 350, 0),
            ("Up", 0, -350),
            ("Down", 0, 350),
        ] {
            let p = target.clone();
            row.push(Box::new(
                button(label, move |ui: &mut ConsultationUi, _| {
                    ui.today.table.local.nudge(&p, [x, y], size);
                })
                .attr("data-key", format!("move:{label}"))
                .attr("aria-label", format!("Move {target} {label}")),
            ));
        }
        row.push(Box::new(
            button("Reset", |ui: &mut ConsultationUi, _| {
                if let Some(d) = &ui.detail {
                    ui.today.table.local.reset(&TableLayout::for_reading(d));
                }
            })
            .attr("data-key", "reset-table"),
        ));
        row.push(Box::new(
            button("Cancel", |ui: &mut ConsultationUi, _| {
                ui.today.table.local.cancel()
            })
            .attr("data-key", "cancel-table"),
        ));
        row.push(Box::new(
            button("Save arrangement", |ui: &mut ConsultationUi, _| {
                if let Some(d) = &ui.detail {
                    ui.today.table.local.save(&d.session.id);
                }
            })
            .attr("data-key", "save-table"),
        ));
    }
    Box::new(
        el::<_, ConsultationUi, ()>("div", row)
            .attr("class", "table-tools")
            .attr("role", "group")
            .attr("aria-label", "Reading table"),
    )
}
