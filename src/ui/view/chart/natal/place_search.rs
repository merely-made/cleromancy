// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Birthplace search over the embedded GeoNames index. A result fills the
//! place label, coordinates and zone; each stays editable, and the saved
//! precision names GeoNames only while the filled coordinates stand.

use super::*;
use crate::ui::natal_state::PickedPlace;
use place_lookup::{Place, PlaceIndex};

const RESULTS: usize = 6;
pub(in crate::ui) const TYPED_PRECISION: &str =
    "User supplied; coordinate rounding to microdegrees";

pub(super) fn views(ui: &ConsultationUi) -> Vec<ConsultationView> {
    let mut views: Vec<ConsultationView> = vec![labelled_text(
        "Find a birthplace (a town, then optionally a comma and its region or country)",
        "cleromancy-natal-place-search",
        false,
        &ui.natal.place_search,
        place_search,
    )];
    let query = ui.natal.place_search.text();
    if query.trim().is_empty() {
        return views;
    }
    let index = PlaceIndex::embedded();
    let found = index.search(query, RESULTS);
    if found.is_empty() {
        views.push(Box::new(
            el(
                "p",
                "No place found. Type the label, coordinates and zone below.",
            )
            .attr("data-key", "natal-place-none"),
        ));
    }
    for (rank, place) in found.into_iter().enumerate() {
        let source_id = place.source_id;
        views.push(Box::new(
            button(describe(&place), move |ui: &mut ConsultationUi, _| {
                pick(ui, source_id)
            })
            .attr("data-key", format!("natal-place-result-{rank}")),
        ));
    }
    views.push(Box::new(
        el(
            "p",
            format!(
                "Places from {}. A zone is the place's zone today; before 1970 check it against the birth record.",
                index.data_version()
            ),
        )
        .attr("data-key", "natal-place-source"),
    ));
    views
}

fn place_search(ui: &mut ConsultationUi) -> &mut TextInput {
    &mut ui.natal.place_search
}

fn label(place: &Place<'_>) -> String {
    match place.region {
        Some(region) => format!("{}, {}, {}", place.name, region, place.country),
        None => format!("{}, {}", place.name, place.country),
    }
}

fn describe(place: &Place<'_>) -> String {
    format!(
        "{} · {:.4}, {:.4} · {}",
        label(place),
        f64::from(place.latitude_microdegrees) / 1e6,
        f64::from(place.longitude_microdegrees) / 1e6,
        if place.zone.is_empty() {
            "no zone given"
        } else {
            place.zone
        }
    )
}

pub(in crate::ui) fn pick(ui: &mut ConsultationUi, source_id: u32) {
    let index = PlaceIndex::embedded();
    let Some(place) = index.by_source_id(source_id) else {
        return;
    };
    let latitude = format!("{:.6}", f64::from(place.latitude_microdegrees) / 1e6);
    let longitude = format!("{:.6}", f64::from(place.longitude_microdegrees) / 1e6);
    ui.natal.place = TextInput::new(label(&place));
    ui.natal.latitude = TextInput::new(latitude.clone());
    ui.natal.longitude = TextInput::new(longitude.clone());
    if place.zone.parse::<chrono_tz::Tz>().is_ok() {
        ui.natal.zone = TextInput::new(place.zone);
    } else {
        ui.natal.zone = TextInput::default();
        ui.error = Some(format!(
            "GeoNames gives the zone \"{}\" for {}, which this build's zone database does not know. Enter a zone.",
            place.zone, place.name
        ));
    }
    ui.natal.picked_place = Some(PickedPlace {
        source_id,
        latitude,
        longitude,
    });
    ui.natal.place_search = TextInput::default();
}

/// The precision to save: GeoNames while the picked coordinates stand,
/// otherwise the typed-coordinates note.
pub(in crate::ui) fn precision(ui: &ConsultationUi) -> String {
    match &ui.natal.picked_place {
        Some(picked)
            if picked.latitude == ui.natal.latitude.text().trim()
                && picked.longitude == ui.natal.longitude.text().trim() =>
        {
            let version = PlaceIndex::embedded().data_version();
            let dump = version
                .split("dump of ")
                .nth(1)
                .and_then(|rest| rest.split(';').next())
                .unwrap_or("unstated");
            format!(
                "City centre from GeoNames {}, dump of {dump}",
                picked.source_id
            )
        },
        _ => TYPED_PRECISION.into(),
    }
}

/// The saved birthplace for a reading's facts line, crediting GeoNames when
/// the coordinates came from it.
pub(in crate::ui) fn place_sentence(facts: &dramatis::birth::BirthFacts) -> String {
    let Some(place) = &facts.place else {
        return String::new();
    };
    let at = match (place.latitude_microdegrees, place.longitude_microdegrees) {
        (Some(lat), Some(lon)) => format!(
            " at {:.4}, {:.4}",
            f64::from(lat) / 1e6,
            f64::from(lon) / 1e6
        ),
        _ => String::new(),
    };
    let credit = if place.precision.contains("GeoNames") {
        " Place data from GeoNames (geonames.org), CC BY 4.0."
    } else {
        ""
    };
    format!(
        " Birthplace {}{at} ({}).{credit}",
        place.label, place.precision
    )
}
