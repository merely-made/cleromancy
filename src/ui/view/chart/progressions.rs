// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Progressions and solar arc directions from a natal reading: the form and
//! the sealed readings.

use cambium::{button, el};

use super::natal_v2::phase_label;
use super::settings::{choice, degrees, point_name, row};
use crate::timing::progressions::{
    ProgressedAngles, ProgressionMethod, ProgressionReading, SolarArcKind, YearLength,
};
use crate::timing::transits::TransitPlace;
use crate::ui::action::ConsultationAction;
use crate::ui::state::ConsultationUi;
use crate::ui::view::{ConsultationView, labelled_text, short_digest};

const NOTE: &str = "A secondary progression reads the sky one day after birth for each year of life; a solar arc direction moves every natal point by the Sun's progressed arc. Points and aspects follow the current chart settings. Dates are UTC.";

fn p(text: String) -> ConsultationView {
    Box::new(el("p", text))
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

fn date(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms).map_or_else(
        || format!("{ms} ms"),
        |at| at.format("%Y-%m-%d %H:%M UTC").to_string(),
    )
}

fn method_label(method: ProgressionMethod) -> &'static str {
    match method {
        ProgressionMethod::SecondaryDayForYear => "Secondary progression (a day for a year)",
        ProgressionMethod::SolarArc => "Solar arc direction",
    }
}

fn year_label(year: YearLength) -> &'static str {
    match year {
        YearLength::Tropical => "Tropical year (365.24219 days)",
        YearLength::Julian => "Julian year (365.25 days)",
    }
}

fn angles_label(angles: ProgressedAngles) -> &'static str {
    match angles {
        ProgressedAngles::SolarArcInLongitude => "Angles by solar arc in longitude",
        ProgressedAngles::NaibodInRightAscension => "Angles by Naibod in right ascension",
        ProgressedAngles::None => "No progressed angles",
    }
}

fn arc_label(kind: SolarArcKind) -> &'static str {
    match kind {
        SolarArcKind::TrueSun => "True solar arc",
        SolarArcKind::NaibodMean => "Naibod mean arc (0.98565° a year)",
    }
}

fn heading(reading: &ProgressionReading) -> String {
    let age = reading.facts.age_microyears as f64 / 1e6;
    let what = match reading.settings.method {
        ProgressionMethod::SecondaryDayForYear => "Progressed".to_string(),
        ProgressionMethod::SolarArc => {
            format!(
                "Directed ({})",
                arc_label(reading.settings.solar_arc).to_lowercase()
            )
        },
    };
    format!(
        "{what} to {} · age {age:.2}",
        date(reading.target_unix_milliseconds)
    )
}

fn reading_view(ui: &ConsultationUi, reading: &ProgressionReading) -> ConsultationView {
    let facts = &reading.facts;
    let mut views: Vec<ConsultationView> = vec![Box::new(el("h4", heading(reading)))];
    let mut lead = format!(
        "Arc {}°.",
        degrees(facts.arc_microdegrees.unsigned_abs() as u32)
    );
    if let Some(at) = facts.progressed_unix_milliseconds {
        lead.push_str(&format!(" The sky of {} stands for this date.", date(at)));
    }
    if facts.approximate {
        lead.push_str(" From the stated time of an approximate birth.");
    }
    views.push(p(lead));
    for point in &facts.points {
        views.push(p(format!(
            "{} {}°",
            point_name(&point.id),
            degrees(point.longitude_microdegrees)
        )));
    }
    for id in &facts.unavailable {
        views.push(p(format!(
            "{} has no progressed place here.",
            point_name(id)
        )));
    }
    for hit in &facts.to_natal {
        views.push(p(format!(
            "{} {} natal {}: {}° from exact, {}.",
            point_name(&hit.first),
            hit.aspect,
            point_name(&hit.second),
            degrees(hit.deviation_microdegrees),
            phase_label(hit.phase)
        )));
    }
    for hit in &facts.among {
        views.push(p(format!(
            "{} {} {}: {}° from exact.",
            point_name(&hit.first),
            hit.aspect,
            point_name(&hit.second),
            degrees(hit.deviation_microdegrees)
        )));
    }
    for station in &facts.stations {
        views.push(p(format!(
            "{} turns {} at {}, standing for {}.",
            point_name(&station.body),
            station.turns,
            date(station.progressed_unix_milliseconds),
            date(station.life_unix_milliseconds)
        )));
    }
    if ui.natal.details {
        views.push(p(format!(
            "Progression reading {} · {} · {}.",
            short_digest(&reading.id),
            year_label(reading.settings.year),
            angles_label(reading.settings.angles)
        )));
    }
    Box::new(
        el("section", views)
            .attr("class", "progression-reading")
            .attr("data-key", format!("progressions-{}", reading.id)),
    )
}

fn create(ui: &mut ConsultationUi, facet: &str, id: &str) {
    let result = ui.chart_settings.to_settings().and_then(|chart| {
        Ok(ConsultationAction::CreateProgressions {
            natal_facet: facet.into(),
            natal_id: id.into(),
            settings: ui.progressions.settings(&chart),
            target_unix_milliseconds: ui.progressions.target(now_ms())?,
        })
    });
    match result {
        Ok(action) => ui.record_action(Some(action)),
        Err(error) => ui.error = Some(error),
    }
}

fn form(ui: &ConsultationUi, facet: &'static str, id: &str) -> Vec<ConsultationView> {
    let state = &ui.progressions;
    let mut views: Vec<ConsultationView> = vec![
        Box::new(el("h3", "Progressions and directions")),
        p(NOTE.into()),
        labelled_text(
            "Date (UTC, YYYY-MM-DD; empty for now)",
            "cleromancy-progression-target",
            false,
            &state.target,
            |ui: &mut ConsultationUi| &mut ui.progressions.target,
        ),
    ];
    let methods = [
        ProgressionMethod::SecondaryDayForYear,
        ProgressionMethod::SolarArc,
    ]
    .into_iter()
    .map(|method| {
        choice(
            method_label(method).into(),
            format!("progressions-method-{method:?}"),
            state.method == method,
            move |ui| ui.progressions.method = method,
        )
    })
    .collect();
    views.push(row("progression-method", "Method", methods));
    let years = [YearLength::Tropical, YearLength::Julian]
        .into_iter()
        .map(|year| {
            choice(
                year_label(year).into(),
                format!("progressions-year-{year:?}"),
                state.year == year,
                move |ui| ui.progressions.year = year,
            )
        })
        .collect();
    views.push(row("progression-year", "Year", years));
    if state.method == ProgressionMethod::SolarArc {
        let arcs = [SolarArcKind::TrueSun, SolarArcKind::NaibodMean]
            .into_iter()
            .map(|kind| {
                choice(
                    arc_label(kind).into(),
                    format!("progressions-arc-{kind:?}"),
                    state.solar_arc == kind,
                    move |ui| ui.progressions.solar_arc = kind,
                )
            })
            .collect();
        views.push(row("progression-arc", "Arc", arcs));
    } else {
        let angles = [
            ProgressedAngles::SolarArcInLongitude,
            ProgressedAngles::NaibodInRightAscension,
            ProgressedAngles::None,
        ]
        .into_iter()
        .map(|angles| {
            choice(
                angles_label(angles).into(),
                format!("progressions-angles-{angles:?}"),
                state.angles == angles,
                move |ui| ui.progressions.angles = angles,
            )
        })
        .collect();
        views.push(row("progression-angles", "Angles", angles));
    }
    let target = id.to_string();
    views.push(Box::new(
        button(
            "Progress to this date",
            move |ui: &mut ConsultationUi, _| {
                create(ui, facet, &target);
            },
        )
        .attr("data-key", "progressions-create"),
    ));
    views
}

/// Transits, progressions, directions and returns under one natal reading.
pub(super) fn timing_blocks(
    ui: &ConsultationUi,
    facet: &'static str,
    id: &str,
    birthplace: Option<TransitPlace>,
) -> Vec<ConsultationView> {
    let mut views = super::transits::transits_block(ui, facet, id, birthplace);
    let mut progressions = form(ui, facet, id);
    progressions.extend(
        ui.catalog
            .timing
            .progressions
            .iter()
            .filter(|reading| reading.natal.id == id)
            .map(|reading| reading_view(ui, reading)),
    );
    views.push(Box::new(
        el("section", progressions)
            .attr("class", "natal-progressions")
            .attr("data-key", "natal-progressions"),
    ));
    views.push(super::returns::returns_block(ui, facet, id));
    views
}
