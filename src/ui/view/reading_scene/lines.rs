// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Route directed edges through the gaps between cards.

use super::{ConsultationUi, ConsultationView, Slot, TableLayout};
use crate::ui::table::Lines;
use cambium::el;

pub(super) fn draw(table: &TableLayout, mode: Lines, focus: &str) -> Vec<ConsultationView> {
    let mut lines = Vec::new();
    if mode == Lines::Off {
        return lines;
    }
    for from in &table.slots {
        for edge in &from.outgoing {
            if mode == Lines::OnFocus && from.id != focus && edge.to != focus {
                continue;
            }
            let Some(to) = table.slots.iter().find(|s| s.id == edge.to) else {
                continue;
            };
            let label = format!("{} → {}: {}", from.id, to.id, edge.label);
            lines.push(Box::new(
                el::<_, ConsultationUi, ()>("div", route(table, from, to))
                    .attr("class", "relation")
                    .attr("data-from", from.id.clone())
                    .attr("data-to", to.id.clone())
                    .attr("role", "img")
                    .attr("aria-label", label),
            ) as ConsultationView);
        }
    }
    lines
}

fn route(table: &TableLayout, from: &Slot, to: &Slot) -> Vec<ConsultationView> {
    let w = table.width / 2.;
    let h = table.height / 2.;
    let dx = (to.x - from.x).signum();
    let dy = (to.y - from.y).signum();
    let (points, direction) = if (to.y - from.y).abs() < h && (to.x - from.x).abs() < 3. * w {
        let y = (from.y + to.y) / 2.;
        (
            vec![(from.x + dx * w, y), (to.x - dx * w, y)],
            if dx > 0. { "right" } else { "left" },
        )
    } else if from.x == to.x && (to.y - from.y).abs() < 3. * h {
        (
            vec![(from.x, from.y + dy * h), (to.x, to.y - dy * h)],
            if dy > 0. { "down" } else { "up" },
        )
    } else {
        let start = from.y - h;
        let end = to.y - h;
        let lane = h * 0.16;
        let x = from.x + dx * w * 1.13;
        (
            vec![
                (from.x, start),
                (from.x, start - lane),
                (x, start - lane),
                (x, end - lane),
                (to.x, end - lane),
                (to.x, end),
            ],
            "down",
        )
    };
    let mut parts = Vec::new();
    for pair in points.windows(2) {
        let [(x, y), (u, v)] = [pair[0], pair[1]];
        let style = format!(
            "left:{}%;top:{}%;width:{}%;height:{}%;",
            x.min(u) * 100.,
            y.min(v) * 100.,
            (x - u).abs() * 100.,
            (y - v).abs() * 100.
        );
        parts.push(Box::new(
            el::<_, ConsultationUi, ()>("span", ())
                .attr("class", "relation-stroke")
                .attr("style", style),
        ) as ConsultationView);
    }
    let (x, y) = points.last().unwrap();
    parts.push(Box::new(
        el::<_, ConsultationUi, ()>("span", ())
            .attr("class", format!("relation-tip {direction}"))
            .attr("style", format!("left:{}%;top:{}%", x * 100., y * 100.)),
    ));
    parts
}
