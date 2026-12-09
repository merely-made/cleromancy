// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Transits from a natal reading: the form and the sealed transit readings.

use cambium::{button, el};

use super::natal_v2::phase_label;
use super::settings::{choice, degrees, point_name};
use crate::timing::search::{TransitEvent, TransitEventKind};
use crate::timing::transits::{TransitFacts, TransitForm, TransitPlace, TransitReading};
use crate::ui::action::ConsultationAction;
use crate::ui::state::ConsultationUi;
use crate::ui::transit_state::{EVENT_PAGE, TransitState};
use crate::ui::view::{ConsultationView, labelled_text, short_digest};

const NOTE: &str = "Transits compare where the moving points are with the natal points, under the aspects of the current chart settings. A snapshot reads one instant; a search lists every time a moving point enters orb, is exact, turns short of exact, or leaves orb. Times are UTC.";

fn p(text: String) -> ConsultationView {
    Box::new(el("p", text))
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64)
}

fn utc(ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(ms).map_or_else(
        || format!("{ms} ms"),
        |at| at.format("%Y-%m-%d %H:%M:%S UTC").to_string(),
    )
}

fn event_line(event: &TransitEvent) -> String {
    let what = match event.kind {
        TransitEventKind::InOrbAtStart => "in orb when the window opens".to_string(),
        TransitEventKind::EntersOrb => "enters orb".into(),
        TransitEventKind::Exact => "exact".into(),
        TransitEventKind::ClosestApproach => format!(
            "turns {}° short of exact",
            degrees(event.remaining_microdegrees.unwrap_or(0))
        ),
        TransitEventKind::LeavesOrb => "leaves orb".into(),
    };
    format!(
        "{} · {} {} natal {} · {what} · {}",
        utc(event.earliest_unix_milliseconds),
        point_name(&event.transiting),
        event.aspect,
        point_name(&event.natal),
        event.motion.label()
    )
}

fn heading(reading: &TransitReading) -> String {
    match &reading.form {
        TransitForm::Snapshot { instant, .. } => {
            format!("Transits at {}", utc(instant.unix_milliseconds))
        },
        TransitForm::Search {
            start_unix_milliseconds,
            end_unix_milliseconds,
        } => format!(
            "Transits from {} to {}",
            utc(*start_unix_milliseconds),
            utc(*end_unix_milliseconds)
        ),
    }
}

fn reading_view(ui: &ConsultationUi, reading: &TransitReading) -> ConsultationView {
    let mut views: Vec<ConsultationView> = vec![Box::new(el("h4", heading(reading)))];
    match &reading.facts {
        TransitFacts::Snapshot {
            hits, parallels, ..
        } => {
            if hits.is_empty() && parallels.is_empty() {
                views.push(p("No moving point meets these aspect rules.".into()));
            }
            for hit in hits {
                views.push(p(format!(
                    "{} {} natal {}: {}° from exact, allowed {}°, {}.",
                    point_name(&hit.first),
                    hit.aspect,
                    point_name(&hit.second),
                    degrees(hit.deviation_microdegrees),
                    degrees(hit.allowed_microdegrees),
                    phase_label(hit.phase)
                )));
            }
            for hit in parallels {
                views.push(p(format!(
                    "{} {:?} natal {}: declinations {}° apart.",
                    point_name(&hit.first),
                    hit.kind,
                    point_name(&hit.second),
                    degrees(hit.deviation_microdegrees)
                )));
            }
        },
        TransitFacts::Search {
            events, stopped, ..
        } => {
            let shown = ui
                .transits
                .shown
                .get(&reading.id)
                .copied()
                .unwrap_or(EVENT_PAGE);
            if events.is_empty() {
                views.push(p("No event in this window.".into()));
            }
            for event in events.iter().take(shown) {
                views.push(p(event_line(event)));
            }
            for point in stopped {
                views.push(p(format!(
                    "{} could not be followed: {}",
                    point_name(&point.id),
                    point.reason
                )));
            }
            if events.len() > shown {
                let id = reading.id.clone();
                views.push(Box::new(
                    button(
                        format!("Show more ({} not shown)", events.len() - shown),
                        move |ui: &mut ConsultationUi, _| {
                            *ui.transits.shown.entry(id.clone()).or_insert(EVENT_PAGE) +=
                                EVENT_PAGE;
                        },
                    )
                    .attr("data-key", format!("transits-more-{}", reading.id)),
                ));
            }
        },
    }
    if ui.natal.details {
        views.push(p(format!(
            "Transit reading {} · {} natal points · steps {} s and {} s · interval {} s.",
            short_digest(&reading.id),
            reading.natal.points.len(),
            reading.settings.step_seconds,
            reading.settings.planet_step_seconds,
            reading.settings.tolerance_seconds
        )));
    }
    Box::new(
        el("section", views)
            .attr("class", "transit-reading")
            .attr("data-key", format!("transits-{}", reading.id)),
    )
}

fn create(
    ui: &mut ConsultationUi,
    facet: &str,
    id: &str,
    form: impl Fn(&TransitState, &crate::chart_settings::ChartSettings) -> Result<TransitForm, String>,
) {
    let result = ui.chart_settings.to_settings().and_then(|chart| {
        Ok(ConsultationAction::CreateTransits {
            natal_facet: facet.into(),
            natal_id: id.into(),
            settings: ui.transits.settings(&chart)?,
            form: form(&ui.transits, &chart)?,
        })
    });
    match result {
        Ok(action) => ui.record_action(Some(action)),
        Err(error) => ui.error = Some(error),
    }
}

fn search_field(ui: &mut ConsultationUi, input: usize) -> &mut cambium::TextInput {
    let t = &mut ui.transits;
    match input {
        0 => &mut t.start,
        1 => &mut t.days,
        2 => &mut t.step_hours,
        5 => &mut t.planet_step_hours,
        3 => &mut t.tolerance_seconds,
        _ => &mut t.longest_days,
    }
}

fn form(
    ui: &ConsultationUi,
    facet: &'static str,
    id: &str,
    birthplace: Option<TransitPlace>,
) -> Vec<ConsultationView> {
    let state = &ui.transits;
    let mut views: Vec<ConsultationView> = vec![
        Box::new(el("h3", "Transits")),
        p(NOTE.into()),
        labelled_text(
            "Snapshot instant (UTC, YYYY-MM-DD HH:MM; empty for now)",
            "cleromancy-transit-at",
            false,
            &state.at,
            |ui: &mut ConsultationUi| &mut ui.transits.at,
        ),
        choice(
            "Houses at the birthplace".into(),
            "transits-birthplace".into(),
            state.birthplace_houses,
            |ui| ui.transits.birthplace_houses = !ui.transits.birthplace_houses,
        ),
    ];
    let target = id.to_string();
    let place = birthplace.clone();
    views.push(Box::new(
        button(
            "Read transits at this instant",
            move |ui: &mut ConsultationUi, _| {
                let place = place.clone();
                create(ui, facet, &target, move |state, chart| {
                    state.snapshot(chart, place.clone(), now_ms())
                });
            },
        )
        .attr("data-key", "transits-snapshot"),
    ));
    for (label, key, input) in [
        (
            "Search start (UTC, YYYY-MM-DD; empty for now)",
            "cleromancy-transit-start",
            0,
        ),
        ("Days", "cleromancy-transit-days", 1),
        ("Moon step in hours", "cleromancy-transit-step", 2),
        ("Planet step in hours", "cleromancy-transit-planet-step", 5),
        ("Interval width in seconds", "cleromancy-transit-width", 3),
        ("Longest window in days", "cleromancy-transit-longest", 4),
    ] {
        let current = match input {
            0 => &state.start,
            1 => &state.days,
            2 => &state.step_hours,
            5 => &state.planet_step_hours,
            3 => &state.tolerance_seconds,
            _ => &state.longest_days,
        };
        views.push(labelled_text(label, key, false, current, move |ui| {
            search_field(ui, input)
        }));
    }
    let toggles = TransitState::movable()
        .map(|point| {
            choice(
                point_name(point),
                format!("transits-moving-{point}"),
                state.moving.iter().any(|m| m == point),
                move |ui| ui.transits.toggle(point),
            )
        })
        .collect::<Vec<_>>();
    views.push(super::settings::row(
        "transit-moving",
        "Moving points",
        toggles,
    ));
    let target = id.to_string();
    views.push(Box::new(
        button("Search transits", move |ui: &mut ConsultationUi, _| {
            create(ui, facet, &target, |state, _| state.search(now_ms()));
        })
        .attr("data-key", "transits-search"),
    ));
    views
}

/// A birth's recorded place, for a snapshot's houses.
pub(super) fn birthplace(facts: &dramatis::birth::BirthFacts) -> Option<TransitPlace> {
    let place = facts.place.as_ref()?;
    Some(TransitPlace {
        label: place.label.clone(),
        latitude_microdegrees: place.latitude_microdegrees?,
        longitude_microdegrees: place.longitude_microdegrees?,
    })
}

/// The transit form and the sealed transit readings of one natal reading.
pub(super) fn transits_block(
    ui: &ConsultationUi,
    facet: &'static str,
    id: &str,
    birthplace: Option<TransitPlace>,
) -> Vec<ConsultationView> {
    let mut views = form(ui, facet, id, birthplace);
    views.extend(
        ui.catalog
            .timing
            .transits
            .iter()
            .filter(|reading| reading.natal.id == id)
            .map(|reading| reading_view(ui, reading)),
    );
    vec![Box::new(
        el("section", views)
            .attr("class", "natal-transits")
            .attr("data-key", "natal-transits"),
    )]
}
