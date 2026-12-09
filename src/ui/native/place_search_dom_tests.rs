// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The birthplace search through the retained DOM: typing finds a place, a
//! result fills the fields, and the saved precision names GeoNames until a
//! filled coordinate is edited.

use super::natal_v2_form_tests::{App, app, click, has, state, text_at, type_into};
use crate::ui::ConsultationAction;
use crate::ui::state::ConsultationStatus;

fn fields(h: &mut App) -> [String; 5] {
    let mut found = Default::default();
    h.update(|ui| {
        found = [
            &ui.natal.place,
            &ui.natal.latitude,
            &ui.natal.longitude,
            &ui.natal.zone,
            &ui.natal.place_search,
        ]
        .map(|input| input.text().to_string());
    });
    found
}

/// Saves, then stands the form ready again as a finished save would.
fn saved_precision(h: &mut App) -> String {
    let action = click(h, "natal-save-birth");
    let mut error = None;
    h.update(|ui| {
        error = ui.error.clone();
        ui.status = ConsultationStatus::Ready;
    });
    match action {
        Some(ConsultationAction::SaveBirthFacts { facts }) => {
            facts.place.expect("a birthplace").precision
        },
        other => panic!("expected a save, got {other:?}; error {error:?}"),
    }
}

#[test]
fn a_search_result_fills_the_birthplace_and_names_its_source() {
    let mut h = app(state());
    type_into(&mut h, "cleromancy-natal-date", "1990-05-01");
    type_into(&mut h, "cleromancy-natal-time", "12:00:00");
    type_into(&mut h, "cleromancy-natal-source", "Synthetic test birth");
    assert!(!has(&h, "natal-place-source"));
    type_into(&mut h, "cleromancy-natal-place-search", "Tokyo");
    assert!(text_at(&h, "natal-place-source").contains("GeoNames"));
    assert!(text_at(&h, "natal-place-result-0").starts_with("Tokyo, Tokyo, Japan"));
    assert!(click(&mut h, "natal-place-result-0").is_none());
    assert_eq!(
        fields(&mut h),
        [
            "Tokyo, Tokyo, Japan",
            "35.689500",
            "139.691710",
            "Asia/Tokyo",
            ""
        ]
        .map(String::from)
    );
    assert_eq!(
        saved_precision(&mut h),
        "City centre from GeoNames 1850147, dump of 2026-12-09"
    );
    type_into(&mut h, "cleromancy-natal-latitude", "35.7");
    assert_eq!(
        saved_precision(&mut h),
        "User supplied; coordinate rounding to microdegrees"
    );
}

#[test]
fn a_search_with_no_match_says_so() {
    let mut h = app(state());
    type_into(&mut h, "cleromancy-natal-place-search", "qqqqzzzz");
    assert!(has(&h, "natal-place-none"));
    assert!(!has(&h, "natal-place-result-0"));
}

#[test]
fn every_zone_the_index_gives_is_in_the_zone_database() {
    let index = place_lookup::PlaceIndex::embedded();
    let unknown: Vec<&str> = index
        .zones()
        .filter(|zone| zone.parse::<chrono_tz::Tz>().is_err())
        .collect();
    assert!(index.zones().count() > 300);
    assert!(unknown.is_empty(), "unknown zones: {unknown:?}");
}

#[test]
fn a_geonames_birthplace_is_credited_in_the_facts_line() {
    use crate::ui::view::chart::natal::place_search::place_sentence;
    let mut facts = super::natal_v2_form_tests::birth().facts;
    assert!(!place_sentence(&facts).contains("GeoNames"));
    facts.place.as_mut().unwrap().precision =
        "City centre from GeoNames 5128581, dump of 2026-12-09".into();
    let line = place_sentence(&facts);
    assert!(line.contains("at 40.7128, -74.0060"), "{line}");
    assert!(line.contains("CC BY 4.0"), "{line}");
}
