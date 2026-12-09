// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Sealed synastry and composite readings, listed under the reading they
//! start from.

use cambium::el;

use super::settings::{degrees, point_name};
use crate::aspects_v2::window::AspectHold;
use crate::chart::ChartOutcome;
use crate::timing::composite::{CompositeFacts, CompositeReading};
use crate::timing::synastry::{Side, SynastryAspects, SynastryReading};
use crate::ui::state::ConsultationUi;
use crate::ui::view::{ConsultationView, short_digest};

fn p(text: String) -> ConsultationView {
    Box::new(el("p", text))
}

fn date(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms).map_or_else(
        || format!("{ms} ms"),
        |at| at.format("%Y-%m-%d %H:%M UTC").to_string(),
    )
}

fn signed(microdegrees: i32) -> String {
    let sign = if microdegrees < 0 { "-" } else { "" };
    format!("{sign}{}", degrees(microdegrees.unsigned_abs()))
}

fn holds(holds: AspectHold) -> &'static str {
    match holds {
        AspectHold::Whole => "throughout the window",
        AspectHold::Part => "for part of the window",
    }
}

fn synastry_view(ui: &ConsultationUi, reading: &SynastryReading) -> ConsultationView {
    let (a, b) = (&reading.first.subject_label, &reading.second.subject_label);
    let mut views: Vec<ConsultationView> =
        vec![Box::new(el("h4", format!("Synastry: {a} and {b}")))];
    let pair = |first: &str, aspect: &str, second: &str| {
        format!(
            "{a}'s {} {aspect} {b}'s {}",
            point_name(first),
            point_name(second)
        )
    };
    match &reading.facts.aspects {
        SynastryAspects::Exact { hits, parallels } => {
            for hit in hits {
                views.push(p(format!(
                    "{}: {}° from exact.",
                    pair(&hit.first, &hit.aspect, &hit.second),
                    degrees(hit.deviation_microdegrees)
                )));
            }
            for hit in parallels {
                views.push(p(format!(
                    "{}: {}° apart in declination.",
                    pair(
                        &hit.first,
                        &format!("{:?}", hit.kind).to_lowercase(),
                        &hit.second
                    ),
                    degrees(hit.deviation_microdegrees)
                )));
            }
        },
        SynastryAspects::Window {
            hits, parallels, ..
        } => {
            for hit in hits {
                views.push(p(format!(
                    "{} {}, {}° to {}° from exact.",
                    pair(&hit.first, &hit.aspect, &hit.second),
                    holds(hit.holds),
                    degrees(hit.least_deviation_microdegrees),
                    degrees(hit.greatest_deviation_microdegrees)
                )));
            }
            for hit in parallels {
                views.push(p(format!(
                    "{} {}.",
                    pair(
                        &hit.first,
                        &format!("{:?}", hit.kind).to_lowercase(),
                        &hit.second
                    ),
                    holds(hit.holds)
                )));
            }
        },
    }
    for overlay in &reading.facts.overlays {
        let (own, other) = match overlay.of {
            Side::First => (a, b),
            Side::Second => (b, a),
        };
        let houses: Vec<String> = overlay.houses.iter().map(u8::to_string).collect();
        views.push(p(format!(
            "{own}'s {} in {other}'s house {}.",
            point_name(&overlay.point),
            houses.join(", then ")
        )));
    }
    if ui.natal.details {
        views.push(p(format!(
            "Synastry reading {}.",
            short_digest(&reading.id)
        )));
    }
    Box::new(
        el("section", views)
            .attr("class", "synastry-reading")
            .attr("data-key", format!("synastry-{}", reading.id)),
    )
}

fn composite_view(ui: &ConsultationUi, reading: &CompositeReading) -> ConsultationView {
    let (a, b) = (&reading.first.subject_label, &reading.second.subject_label);
    let mut views: Vec<ConsultationView> = Vec::new();
    match &reading.facts {
        CompositeFacts::Midpoint {
            points,
            angles,
            angles_unavailable,
            aspects,
            ..
        } => {
            views.push(Box::new(el(
                "h4",
                format!("Midpoint composite: {a} and {b}"),
            )));
            for point in points {
                views.push(p(format!(
                    "{} {}°{}",
                    point_name(&point.id),
                    degrees(point.longitude_microdegrees),
                    if point.opposed {
                        " (the pair stood exactly opposite; taken a quarter circle on from the first)"
                    } else {
                        ""
                    }
                )));
            }
            if let Some(angles) = angles {
                views.push(p(format!(
                    "Ascendant {}°, midheaven {}°.{}",
                    degrees(angles.ascendant_microdegrees),
                    degrees(angles.midheaven_microdegrees),
                    if angles.far_side {
                        " The ascendant lies on the far side of the midheaven and is kept as computed."
                    } else {
                        ""
                    }
                )));
            }
            if let Some(reason) = angles_unavailable {
                views.push(p(format!("No composite angles: {reason}.")));
            }
            for hit in aspects {
                views.push(p(format!(
                    "{} {} {}: {}° from exact.",
                    point_name(&hit.first),
                    hit.aspect,
                    point_name(&hit.second),
                    degrees(hit.deviation_microdegrees)
                )));
            }
        },
        CompositeFacts::Davison {
            unix_milliseconds,
            latitude_microdegrees,
            longitude_microdegrees,
            chart,
            ..
        } => {
            views.push(Box::new(el(
                "h4",
                format!("Davison chart: {a} and {b}, {}", date(*unix_milliseconds)),
            )));
            views.push(p(format!(
                "Cast at {}°, {}°, halfway between the birthplaces.",
                signed(*latitude_microdegrees),
                signed(*longitude_microdegrees)
            )));
            if let ChartOutcome::Exact(exact) = &chart.outcome {
                views.extend(super::returns::chart_lines(exact));
            }
        },
        CompositeFacts::Unavailable { reason } => {
            views.push(Box::new(el("h4", format!("Composite: {a} and {b}"))));
            views.push(p(format!("{reason}.")));
        },
    }
    if ui.natal.details {
        views.push(p(format!(
            "Composite reading {}.",
            short_digest(&reading.id)
        )));
    }
    Box::new(
        el("section", views)
            .attr("class", "composite-reading")
            .attr("data-key", format!("composite-{}", reading.id)),
    )
}

/// The synastry and composite readings that start from `id`.
pub(super) fn comparisons(ui: &ConsultationUi, id: &str) -> Vec<ConsultationView> {
    let timing = &ui.catalog.timing;
    timing
        .synastry
        .iter()
        .filter(|reading| reading.first.id == id)
        .map(|reading| synastry_view(ui, reading))
        .chain(
            timing
                .composites
                .iter()
                .filter(|reading| reading.first.id == id)
                .map(|reading| composite_view(ui, reading)),
        )
        .collect()
}
