// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Accessible DOM realization of the shared scene, preserving its placement
//! and source/occurrence distinction without making the saved reading mutable.
use super::ConsultationView;
use crate::narrative::reading_layout;
use crate::reading_scene::reading_scene_with_layout;
use crate::reading_scene::{Slot, TableLayout};
use crate::ui::state::ConsultationUi;
use crate::ui::table::Reversal;
use cambium::{FocusPhase, HoverPhase, button_with, el, on_focus, on_hover};

mod controls;
mod face;
mod lines;
mod sky;

fn placement(table: &TableLayout, slot: &Slot) -> String {
    format!(
        "left:{}%;top:{}%;width:{}%;height:{}%;",
        (slot.x - table.width / 2.) * 100.,
        (slot.y - table.height / 2.) * 100.,
        table.width * 100.,
        table.height * 100.
    )
}

fn sides(
    ui: &ConsultationUi,
    reading: &crate::Reading,
    slot: &Slot,
    index: usize,
) -> ConsultationView {
    let position = &slot.id;
    let up = ui.face_up(position);
    let angle = if up {
        ui.today.table.angle(position)
    } else {
        0.
    };
    let reversed = reading.orientation() == crate::Orientation::Reversed;
    let reversal = ui.table_settings().reversal;
    let mark = reversed && reversal != Reversal::Turn;
    let mut face = Vec::new();
    if up {
        face.extend(face::front(ui, reading, index, position));
    }
    if mark && up {
        face.push(Box::new(
            el::<_, ConsultationUi, ()>("span", "Reversed").attr("class", "reversal-mark"),
        ));
    }
    let back = el::<_, ConsultationUi, ()>("span", face::art(ui, None))
        .attr("class", "card-side card-back")
        .attr("style", format!("transform:rotateY({angle}deg)"));
    let front = el::<_, ConsultationUi, ()>("span", face)
        .attr("class", "card-side card-front")
        .attr("data-key", format!("card-front:{position}"))
        .attr("style", format!("transform:rotateY({}deg)", angle - 180.));
    Box::new(
        el::<_, ConsultationUi, ()>(
            "span",
            vec![Box::new(back) as ConsultationView, Box::new(front)],
        )
        .attr("class", "card-turn")
        .attr("aria-hidden", "true")
        .attr(
            "style",
            format!("transform:rotate({}deg)", slot.rotation_degrees),
        ),
    )
}

pub(super) fn spread_view(
    ui: &ConsultationUi,
    chart: Option<&crate::StoredAstrologyChart>,
) -> ConsultationView {
    let detail = ui
        .detail
        .as_ref()
        .expect("reading scene needs a saved reading");
    let mut layout = TableLayout::for_reading(detail);
    ui.today.table.local.apply(&detail.session.id, &mut layout);
    let projection = reading_scene_with_layout(detail, layout);
    let editing = ui.today.table.local.draft.is_some();
    let layout = reading_layout(detail);
    let selected = ui.focused_position(detail);
    let die = detail.field.rules == crate::UNIFORM_DIE_RULE;
    let mut cards: Vec<ConsultationView> = Vec::new();
    let table = &projection.table;
    for (index, (slot, meaning)) in table.slots.iter().zip(&layout.positions).enumerate() {
        let position = &slot.id;
        let Some(reading) = detail
            .readings
            .iter()
            .find(|reading| reading.id == detail.session.placements[index].reading_id)
        else {
            continue;
        };
        let session = projection.session_id.clone();
        let target = position.clone();
        let label = meaning.label.clone();
        let content: Vec<ConsultationView> = vec![
            Box::new(
                el::<_, ConsultationUi, ()>("span", label.clone())
                    .attr("class", "scene-position")
                    .attr("data-key", format!("reading-position:{position}")),
            ),
            if die {
                Box::new(
                    el::<_, ConsultationUi, ()>("span", reading.title.clone())
                        .attr("class", "die-face")
                        .attr("data-key", "result-title"),
                )
            } else {
                sides(ui, reading, slot, index)
            },
        ];
        let card = button_with(content, move |ui: &mut ConsultationUi, _| {
            // A queued event for an older session cannot select the current one.
            if ui
                .detail
                .as_ref()
                .is_some_and(|detail| detail.session.id == session)
            {
                if ui
                    .ambient
                    .context
                    .as_ref()
                    .is_some_and(|c| c.data.position != target)
                {
                    ui.ambient.close();
                }
                ui.set_card_preview(None);
                if !editing {
                    ui.turn_card(&target);
                }
                ui.reading_focus.insert(session.clone(), target.clone());
            }
        })
        .attr("class", "scene-card")
        .attr("style", placement(table, slot))
        .attr(
            "data-face",
            if ui.face_up(position) { "up" } else { "down" },
        )
        .attr(
            "data-orientation",
            if die {
                "none"
            } else if ui.face_up(position) {
                reading.orientation().label()
            } else {
                "hidden"
            },
        )
        .attr("data-key", format!("scene-card:{position}"))
        .attr(
            "aria-label",
            if die {
                format!("{label}: {}", reading.title)
            } else if editing {
                format!("Move {label}")
            } else if ui.face_up(position) {
                format!(
                    "{label}: {} · {}",
                    reading.title,
                    reading.orientation().label()
                )
            } else {
                format!("Reveal {label}")
            },
        )
        .attr("title", meaning.meaning.clone())
        .attr(
            "aria-pressed",
            if *position == selected && ui.face_up(position) {
                "true"
            } else {
                "false"
            },
        );
        let session = projection.session_id.clone();
        let focused = position.clone();
        let card = on_focus(card, move |ui: &mut ConsultationUi, event| {
            ui.today.table.keyboard = (event.phase == FocusPhase::Gained).then(|| focused.clone());
        });
        let drag_position = position.clone();
        let size = [table.width, table.height];
        let card = cambium::on_pointer(card, move |ui: &mut ConsultationUi, e| {
            if editing && ui.today.table.local.draft.is_some() {
                if e.phase == cambium::PointerPhase::Down
                    && let Some(d) = &ui.detail
                {
                    ui.reading_focus
                        .insert(d.session.id.clone(), drag_position.clone());
                }
                ui.today.table.local.pointer(&drag_position, size, e);
            }
        });
        let hovered = position.clone();
        cards.push(Box::new(on_hover(
            card,
            move |ui: &mut ConsultationUi, event| match event.phase {
                HoverPhase::Enter => {
                    ui.position_hover = Some((session.clone(), hovered.clone()));
                },
                HoverPhase::Leave => {
                    if ui
                        .position_hover
                        .as_ref()
                        .is_some_and(|(_, position)| position == &hovered)
                    {
                        ui.position_hover = None;
                    }
                },
                HoverPhase::Move => {},
            },
        )));
    }

    // The meaning of the hovered position, or of the focused one when the
    // pointer is elsewhere. Keyboard and assistive users reach the same text
    // through focus and the narration below.
    let shown = ui
        .position_hover
        .as_ref()
        .filter(|(session, _)| *session == projection.session_id)
        .map(|(_, position)| position.clone())
        .or_else(|| ui.today.table.keyboard.clone())
        .unwrap_or(selected);
    let meaning = layout
        .positions
        .iter()
        .find(|position| position.name == shown)
        .map(|position| {
            Box::new(
                el::<_, ConsultationUi, ()>(
                    "p",
                    vec![
                        Box::new(
                            el::<_, ConsultationUi, ()>("strong", position.label.clone())
                                .attr("class", "position-meaning-label"),
                        ) as ConsultationView,
                        Box::new(el::<_, ConsultationUi, ()>(
                            "span",
                            position.meaning.clone(),
                        )),
                    ],
                )
                .attr("class", "position-meaning")
                .attr("data-key", "position-meaning")
                .attr("data-position", position.name.clone()),
            ) as ConsultationView
        });

    let settings = ui.table_settings();
    let focus = ui.today.table.keyboard.as_deref().unwrap_or(&shown);
    let edges = lines::draw(table, settings.relation_lines, focus);
    // Keep the buttons at stable DOM indices when the focused edges change.
    cards.push(Box::new(
        el::<_, ConsultationUi, ()>("div", edges)
            .attr("class", "spread-lines")
            .attr("aria-label", "Authored position relations"),
    ));
    let scale = settings.card_size.scale();
    let width = table.size().w * scale;
    let height = table.size().h * scale;
    let cloth = Box::new(
        el::<_, ConsultationUi, ()>("div", cards)
            .attr("class", "reading-spread-cards")
            .attr("style", format!("max-width:{width}px;height:{height}px")),
    ) as ConsultationView;
    let mut children: Vec<ConsultationView> = vec![Box::new(
        el::<_, ConsultationUi, ()>("div", sky::surround(cloth, chart, settings, height))
            .attr("class", "reading-scene")
            .attr("role", "group")
            .attr("aria-label", "Reading spread")
            .attr("data-key", "reading-scene"),
    )];
    if !die {
        children.push(controls::bar(ui, table));
    }
    children.extend(meaning);
    Box::new(el::<_, ConsultationUi, ()>("div", children).attr("class", "reading-spread"))
}
