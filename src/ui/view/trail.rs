use cambium::el;

use super::ConsultationView;
use super::shared::{reflection_editor, saved_reflections, session_row};
use crate::ui::state::ConsultationUi;

pub(super) const TRAIL_LIMIT: usize = 5;

pub(super) fn trail_region(ui: &ConsultationUi) -> ConsultationView {
    let mut children: Vec<ConsultationView> =
        vec![Box::new(el::<_, ConsultationUi, ()>("h2", "Recent"))];
    reflection_editor(ui, &mut children);
    saved_reflections(ui, &mut children);

    children.push(Box::new(el::<_, ConsultationUi, ()>(
        "h3",
        "Recent sessions",
    )));
    if ui.catalog.session_summaries.is_empty() {
        children.push(Box::new(el::<_, ConsultationUi, ()>(
            "p",
            "No saved sessions yet.",
        )));
    } else {
        for summary in ui.catalog.session_summaries.iter().take(TRAIL_LIMIT) {
            children.push(session_row(summary, ui.journal.now_ms, ui));
        }
    }
    children.push(Box::new(
        el::<_, ConsultationUi, ()>(
            "p",
            format!(
                "This trail shows at most {TRAIL_LIMIT} recent sessions. The full archive is on \
                 the Journal surface."
            ),
        )
        .attr("class", "trail-explanation")
        .attr("data-key", "trail-bound"),
    ));

    Box::new(
        el::<_, ConsultationUi, ()>("section", children)
            .attr("role", "region")
            .attr("aria-label", "Recent")
            .attr("data-key", "region:trail")
            .attr("id", "cleromancy-region-trail"),
    )
}
