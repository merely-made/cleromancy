// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Solar and lunar returns from a natal reading: the form and the sealed
//! returns.

use cambium::{button, el};

use super::settings::{choice, degrees, row};
use crate::chart::ChartOutcome;
use crate::timing::returns::{
    ReturnBody, ReturnOutcome, ReturnPlace, ReturnReading, ReturnSearch, ReturnTarget,
};
use crate::ui::action::ConsultationAction;
use crate::ui::state::ConsultationUi;
use crate::ui::view::{ConsultationView, labelled_text, short_digest};

const NOTE: &str = "A return is the moment the Sun or the Moon comes back to its natal degree, recomputed from the birth instant, and the chart cast for that moment. A precession-corrected return follows the degree as it is fixed against the stars. Houses follow the current chart settings. Dates are UTC.";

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
        |at| at.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
    )
}

fn body_label(body: ReturnBody) -> &'static str {
    match body {
        ReturnBody::Sun => "Solar return",
        ReturnBody::Moon => "Lunar return",
    }
}

fn target_label(target: ReturnTarget) -> &'static str {
    match target {
        ReturnTarget::Tropical => "Tropical degree",
        ReturnTarget::PrecessionCorrected => "Precession-corrected degree",
    }
}

fn search_label(search: ReturnSearch) -> &'static str {
    match search {
        ReturnSearch::NextAfter => "Next after the date",
        ReturnSearch::Nearest => "Nearest the date",
        ReturnSearch::PreviousBefore => "Last before the date",
    }
}

/// A chart's points and angles.
pub(super) fn chart_lines(exact: &crate::chart::ExactChart) -> Vec<ConsultationView> {
    let mut views: Vec<ConsultationView> = Vec::new();
    for point in &exact.points {
        views.push(p(format!(
            "{} {}°",
            super::settings::point_name(&point.id),
            degrees(point.longitude_microdegrees)
        )));
    }
    match &exact.houses.outcome {
        crate::natal_houses::HouseOutcome::Calculated {
            ascendant_microdegrees,
            midheaven_microdegrees,
            ..
        } => views.push(p(format!(
            "Ascendant {}°, midheaven {}°{}.",
            degrees(*ascendant_microdegrees),
            degrees(*midheaven_microdegrees),
            if exact.houses.fallback_applied {
                ", from the polar fallback"
            } else {
                ""
            }
        ))),
        crate::natal_houses::HouseOutcome::Unavailable { reason } => {
            views.push(p(format!("No houses here: {reason}.")));
        },
    }
    views
}

fn reading_view(ui: &ConsultationUi, reading: &ReturnReading) -> ConsultationView {
    let settings = &reading.settings;
    let title = body_label(settings.body);
    let mut views: Vec<ConsultationView> = Vec::new();
    match &reading.facts.outcome {
        ReturnOutcome::Found {
            natal_longitude_microdegrees,
            precession_microdegrees,
            return_unix_milliseconds,
            approximate,
            uncertainty,
            chart,
            time_scale,
            ..
        } => {
            views.push(Box::new(el(
                "h4",
                format!("{title} at {}", date(*return_unix_milliseconds)),
            )));
            let mut lead = format!("Natal degree {}°", degrees(*natal_longitude_microdegrees));
            if let Some(precession) = precession_microdegrees {
                lead.push_str(&format!(
                    ", carried forward {}° by precession",
                    degrees(precession.unsigned_abs() as u32)
                ));
            }
            lead.push('.');
            if *approximate {
                lead.push_str(" From the stated time of an approximate birth.");
            }
            views.push(p(lead));
            views.push(p(format!(
                "Good to about {} s from the position model; {}.",
                uncertainty.model_seconds, uncertainty.note
            )));
            if let ChartOutcome::Exact(exact) = &chart.outcome {
                views.extend(chart_lines(exact));
            }
            if ui.natal.details {
                views.push(p(format!(
                    "Return reading {} · {} · {} · interval {} ms · {time_scale}.",
                    short_digest(&reading.id),
                    target_label(settings.target),
                    search_label(settings.search),
                    uncertainty.interval_milliseconds
                )));
            }
        },
        ReturnOutcome::Interval {
            earliest_unix_milliseconds,
            latest_unix_milliseconds,
            reason,
            ..
        } => {
            views.push(Box::new(el(
                "h4",
                format!(
                    "{title} between {} and {}",
                    date(*earliest_unix_milliseconds),
                    date(*latest_unix_milliseconds)
                ),
            )));
            views.push(p(format!("{reason}.")));
        },
        ReturnOutcome::Unavailable { reason } => {
            views.push(Box::new(el("h4", format!("{title}: none found"))));
            views.push(p(format!("{reason}.")));
        },
    }
    if let ReturnPlace::Other { place } = &settings.place {
        views.push(p(format!("Cast for {}.", place.label)));
    }
    Box::new(
        el("section", views)
            .attr("class", "return-reading")
            .attr("data-key", format!("returns-{}", reading.id)),
    )
}

fn create(ui: &mut ConsultationUi, facet: &str, id: &str) {
    let result = ui.chart_settings.to_settings().and_then(|chart| {
        Ok(ConsultationAction::CreateReturn {
            natal_facet: facet.into(),
            natal_id: id.into(),
            settings: ui.returns.settings(&chart)?,
            around_unix_milliseconds: ui.returns.around(now_ms())?,
        })
    });
    match result {
        Ok(action) => ui.record_action(Some(action)),
        Err(error) => ui.error = Some(error),
    }
}

fn choices(ui: &ConsultationUi) -> Vec<ConsultationView> {
    let state = &ui.returns;
    let bodies = [ReturnBody::Sun, ReturnBody::Moon]
        .into_iter()
        .map(|body| {
            choice(
                body_label(body).into(),
                format!("returns-body-{body:?}"),
                state.body == body,
                move |ui| ui.returns.body = body,
            )
        })
        .collect();
    let targets = [ReturnTarget::Tropical, ReturnTarget::PrecessionCorrected]
        .into_iter()
        .map(|target| {
            choice(
                target_label(target).into(),
                format!("returns-target-{target:?}"),
                state.target == target,
                move |ui| ui.returns.target = target,
            )
        })
        .collect();
    let searches = [
        ReturnSearch::NextAfter,
        ReturnSearch::Nearest,
        ReturnSearch::PreviousBefore,
    ]
    .into_iter()
    .map(|search| {
        choice(
            search_label(search).into(),
            format!("returns-search-{search:?}"),
            state.search == search,
            move |ui| ui.returns.search = search,
        )
    })
    .collect();
    let places = [(false, "Birthplace"), (true, "Another place")]
        .into_iter()
        .map(|(elsewhere, label)| {
            choice(
                label.into(),
                format!("returns-elsewhere-{elsewhere}"),
                state.elsewhere == elsewhere,
                move |ui| ui.returns.elsewhere = elsewhere,
            )
        })
        .collect();
    vec![
        row("return-body", "Body", bodies),
        row("return-target", "Degree", targets),
        row("return-search", "Which return", searches),
        row("return-place", "Cast for", places),
    ]
}

fn form(ui: &ConsultationUi, facet: &'static str, id: &str) -> Vec<ConsultationView> {
    let state = &ui.returns;
    let mut views: Vec<ConsultationView> = vec![
        Box::new(el("h3", "Returns")),
        p(NOTE.into()),
        labelled_text(
            "Date (UTC, YYYY-MM-DD; empty for now)",
            "cleromancy-return-around",
            false,
            &state.around,
            |ui: &mut ConsultationUi| &mut ui.returns.around,
        ),
    ];
    views.extend(choices(ui));
    if state.elsewhere {
        views.push(labelled_text(
            "Place name",
            "cleromancy-return-place",
            false,
            &state.place_label,
            |ui: &mut ConsultationUi| &mut ui.returns.place_label,
        ));
        views.push(labelled_text(
            "Latitude (decimal degrees, north positive)",
            "cleromancy-return-latitude",
            false,
            &state.latitude,
            |ui: &mut ConsultationUi| &mut ui.returns.latitude,
        ));
        views.push(labelled_text(
            "Longitude (decimal degrees, east positive)",
            "cleromancy-return-longitude",
            false,
            &state.longitude,
            |ui: &mut ConsultationUi| &mut ui.returns.longitude,
        ));
    }
    views.push(labelled_text(
        "Interval width in seconds",
        "cleromancy-return-width",
        false,
        &state.tolerance_seconds,
        |ui: &mut ConsultationUi| &mut ui.returns.tolerance_seconds,
    ));
    let target = id.to_string();
    views.push(Box::new(
        button("Find the return", move |ui: &mut ConsultationUi, _| {
            create(ui, facet, &target);
        })
        .attr("data-key", "returns-create"),
    ));
    views
}

/// The returns form and the sealed returns of one natal reading.
pub(super) fn returns_block(
    ui: &ConsultationUi,
    facet: &'static str,
    id: &str,
) -> ConsultationView {
    let mut views = form(ui, facet, id);
    views.extend(
        ui.catalog
            .timing
            .returns
            .iter()
            .filter(|reading| reading.natal.id == id)
            .map(|reading| reading_view(ui, reading)),
    );
    Box::new(
        el("section", views)
            .attr("class", "natal-returns")
            .attr("data-key", "natal-returns"),
    )
}
