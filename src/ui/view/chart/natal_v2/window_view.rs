// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A reading over the span an inexact birth time allows.

use cambium::{button, el};

use super::super::settings::{degrees, point_name};
use super::form::utc_label;
use super::provenance_sentence;
use crate::aspects_v2::ParallelKind;
use crate::aspects_v2::window::{AspectHold, WindowAspectReceipt};
use crate::chart::window::{Angles, StatedTime, WindowChart, WindowedPoint};
use crate::civil_time::window::{TimeWindow, WindowBasis};
use crate::natal_v2::NatalReadingV2;
use crate::ui::state::ConsultationUi;
use crate::ui::view::{ConsultationView, short_digest};

fn p(text: String) -> ConsultationView {
    Box::new(el("p", text))
}

fn unix_label(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms)
        .map_or_else(|| ms.to_string(), |t| utc_label(&t.to_rfc3339()))
}

fn hours(window: &TimeWindow) -> String {
    let ms = window.duration_milliseconds();
    if ms % 3_600_000 == 0 {
        format!("{} hours", ms / 3_600_000)
    } else {
        format!("{:.2} hours", ms as f64 / 3_600_000.0)
    }
}

/// One sentence on the window and where its ends came from.
pub(super) fn window_sentence(window: &TimeWindow) -> String {
    let span = format!(
        "{} to {} ({})",
        utc_label(&window.start.utc),
        utc_label(&window.end.utc),
        hours(window)
    );
    match &window.basis {
        WindowBasis::CivilDay {} => format!(
            "The birth time is unknown, so the reading spans the whole civil day, {span}. The day starts {}.",
            provenance_sentence(&window.start)
        ),
        WindowBasis::CivilDayAnyZone {} => format!(
            "The birth time and its zone are unknown, so the reading spans the date wherever it could have been, from UTC+14 to UTC−12: {span}."
        ),
        WindowBasis::Approximate {
            uncertainty_seconds,
        } => format!(
            "The birth time is approximate, give or take {} minutes, so the reading spans {span}: {}.",
            uncertainty_seconds / 60,
            provenance_sentence(&window.start)
        ),
    }
}

fn zodiac_position(longitude_microdegrees: u32) -> String {
    format!(
        "{:?} {:.3}°",
        crate::chart::sign_of(longitude_microdegrees),
        f64::from(longitude_microdegrees % 30_000_000) / 1e6
    )
}

fn point_line(point: &WindowedPoint) -> String {
    let name = point_name(&point.id);
    let mut line = match point.certain_sign() {
        Some(sign) => format!(
            "{name} in {sign:?} throughout, {} to {}.",
            zodiac_position(point.at_start.longitude_microdegrees),
            zodiac_position(point.at_end.longitude_microdegrees)
        ),
        None => {
            let changes = point
                .sign_changes
                .iter()
                .map(|c| {
                    format!(
                        "from {:?} to {:?} between {} and {}",
                        c.from,
                        c.to,
                        unix_label(c.earliest_unix_milliseconds),
                        unix_label(c.latest_unix_milliseconds)
                    )
                })
                .collect::<Vec<_>>()
                .join("; then ");
            format!(
                "{name} changes sign inside the window: {changes}. Which sign holds depends on the birth time."
            )
        },
    };
    if point.station_inside {
        line.push_str(" It turns (stations) inside the window, so its direction is uncertain too.");
    }
    line
}

fn angles_line(label: &str, angles: Option<&Angles>) -> Option<String> {
    angles.map(|a| {
        format!(
            "At the window's {label}, ascendant {} and midheaven {}.",
            zodiac_position(a.ascendant_microdegrees),
            zodiac_position(a.midheaven_microdegrees)
        )
    })
}

fn stated(stated: &StatedTime) -> Vec<ConsultationView> {
    let mut views: Vec<ConsultationView> = vec![Box::new(el("h3", "At the stated time"))];
    views.push(p(format!(
        "Read at the stated time, {}, which may be off by {} minutes either way. These positions are approximate.",
        utc_label(&stated.chart.instant.utc),
        stated.uncertainty_seconds / 60
    )));
    for point in &stated.chart.points {
        views.push(p(format!(
            "{} near {}.",
            point_name(&point.id),
            zodiac_position(point.longitude_microdegrees)
        )));
    }
    views.extend(
        [
            angles_line("start", stated.angles_at_start.as_ref()),
            angles_line("end", stated.angles_at_end.as_ref()),
        ]
        .into_iter()
        .flatten()
        .map(p),
    );
    vec![Box::new(
        el("section", views)
            .attr("class", "natal-v2-stated")
            .attr("data-key", "natal-v2-stated"),
    )]
}

pub(super) fn window_view(chart: &WindowChart) -> Vec<ConsultationView> {
    let mut points = chart.points.iter().collect::<Vec<_>>();
    points.sort_by_key(|point| crate::chart::points::listing_rank(&point.id));
    let mut views: Vec<ConsultationView> = vec![
        Box::new(el("h3", "Placements over the window")),
        p(crate::chart::zodiac::describe(&chart.zodiac)),
    ];
    views.extend(points.into_iter().map(|point| {
        Box::new(
            el("p", point_line(point)).attr("data-key", format!("natal-v2-window-{}", point.id)),
        ) as ConsultationView
    }));
    for point in &chart.omitted {
        views.push(p(format!(
            "{} is left out: {}.",
            point_name(&point.id),
            point.reason
        )));
    }
    views.push(p(
        "No houses, ascendant or midheaven: they turn through every sign in a day and need an exact time. None was invented.".into(),
    ));
    let mut out = vec![Box::new(
        el("section", views)
            .attr("class", "natal-v2-window")
            .attr("data-key", "natal-v2-window"),
    ) as ConsultationView];
    if let Some(s) = &chart.stated {
        out.extend(stated(s));
    }
    out
}

/// The narration, details toggle, receipt and placements of a window reading.
pub(super) fn window_reading(
    reading: &NatalReadingV2,
    chart: &WindowChart,
    details: bool,
) -> Vec<ConsultationView> {
    let mut views: Vec<ConsultationView> = Vec::new();
    views.push(Box::new(
        el(
            "p",
            format!(
                "{} {}",
                window_sentence(&chart.window),
                crate::content::natal_v2_pack().intro
            ),
        )
        .attr("class", "natal-narration")
        .attr("data-key", "natal-v2-narration"),
    ));
    views.push(Box::new(
        button(
            if details {
                "Hide calculation details"
            } else {
                "Show calculation details"
            },
            |ui: &mut ConsultationUi, _| ui.natal.details = !ui.natal.details,
        )
        .attr("data-key", "natal-v2-details"),
    ));
    views.push(Box::new(
        el(
            "p",
            if details {
                format!(
                    "Birth resource {} at revision {}; calendar {}. Terrestrial time ran {:.3} s ahead of universal time at the window's start ({}). {}. Chart {} by {}, {}. Settings {} · {}. Prompts {} · {}.",
                    reading.birth.resource.id,
                    reading.birth.resource.revision,
                    chart.window.start.calendar,
                    chart.scales_at_start.tt_minus_ut_microseconds as f64 / 1e6,
                    chart.scales_at_start.model,
                    chart.search,
                    reading.chart.method,
                    reading.chart.supplier,
                    reading.chart.schema,
                    reading.settings.label,
                    short_digest(&reading.settings.digest()),
                    reading.prompts.edition,
                    short_digest(&reading.prompts.edition_digest),
                )
            } else {
                String::new()
            },
        )
        .attr("data-key", "natal-v2-receipt"),
    ));
    views.extend(window_view(chart));
    if let Some(receipt) = &reading.window_aspects {
        views.extend(window_aspects(receipt));
    }
    views
}

fn hold_label(holds: AspectHold) -> &'static str {
    match holds {
        AspectHold::Whole => "throughout the window",
        AspectHold::Part => "for part of the window",
    }
}

/// Aspects and parallels over the window, with how much of it each holds.
fn window_aspects(receipt: &WindowAspectReceipt) -> Vec<ConsultationView> {
    let mut views: Vec<ConsultationView> = vec![Box::new(el("h3", "Aspects over the window"))];
    views.push(p(format!(
        "Checked every {} minutes across the window and at its end, {} times in all; the closest approach between checks is not looked for, and no applying or separating is given.",
        receipt.sample_seconds / 60,
        receipt.samples
    )));
    if receipt.hits.is_empty() && receipt.parallels.is_empty() {
        views.push(p(
            "No pairs meet these aspect rules at any time in the window.".into(),
        ));
    }
    for hit in &receipt.hits {
        views.push(p(format!(
            "{} {} {}, {}: {}° to {}° from exact {}°, allowed {}°.",
            point_name(&hit.first),
            hit.aspect,
            point_name(&hit.second),
            hold_label(hit.holds),
            degrees(hit.least_deviation_microdegrees),
            degrees(hit.greatest_deviation_microdegrees),
            degrees(hit.exact_microdegrees),
            degrees(hit.allowed_microdegrees),
        )));
    }
    for hit in &receipt.parallels {
        let kind = match hit.kind {
            ParallelKind::Parallel => "parallel",
            ParallelKind::Contraparallel => "contraparallel",
        };
        views.push(p(format!(
            "{} {kind} {}, {}: declinations {}° to {}° apart.",
            point_name(&hit.first),
            point_name(&hit.second),
            hold_label(hit.holds),
            degrees(hit.least_deviation_microdegrees),
            degrees(hit.greatest_deviation_microdegrees),
        )));
    }
    vec![Box::new(
        el("section", views)
            .attr("class", "natal-v2-aspects")
            .attr("data-key", "natal-v2-window-aspects"),
    )]
}
