// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A closed-by-default section. The content stays in the tree while hidden,
//! so every `data-key` inside it still exists; opening it makes it reachable.

use cambium::{button, el};

use super::ConsultationView;
use crate::ui::state::ConsultationUi;
use crate::ui::today_state::Fold;

pub(super) fn fold(
    ui: &ConsultationUi,
    fold: Fold,
    content: Vec<ConsultationView>,
) -> ConsultationView {
    let open = ui.today.is_open(fold);
    let panel_id = fold.panel_id();
    let trigger = button(fold.label(), move |ui: &mut ConsultationUi, _| {
        ui.today.toggle(fold);
    })
    .attr("class", "disclosure-trigger fold-trigger")
    .attr("data-key", fold.key())
    .attr("aria-expanded", if open { "true" } else { "false" })
    .attr("aria-controls", panel_id.clone());
    let mut panel = el::<_, ConsultationUi, ()>("div", content)
        .attr("id", panel_id)
        .attr("class", "fold-panel");
    if !open {
        panel = panel.attr("hidden", "true");
    }
    Box::new(
        el::<_, ConsultationUi, ()>(
            "div",
            vec![Box::new(trigger) as ConsultationView, Box::new(panel)],
        )
        .attr("class", if open { "fold open" } else { "fold" }),
    )
}
