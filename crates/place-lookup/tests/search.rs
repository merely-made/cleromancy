// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The embedded index against rows of the GeoNames dump it was built from.

use std::time::Instant;

use place_lookup::PlaceIndex;
use place_lookup::format::{self, DecodeError};

/// (query, GeoNames id, latitude, longitude, zone), each as the dump gives it.
const FIRST_HITS: [(&str, u32, i32, i32, &str); 6] = [
    ("London", 2_643_743, 51_508_530, -125_740, "Europe/London"),
    ("tokyo", 1_850_147, 35_689_500, 139_691_710, "Asia/Tokyo"),
    ("Nairobi", 184_745, -1_283_330, 36_816_670, "Africa/Nairobi"),
    (
        "Sao Paulo",
        3_448_439,
        -23_547_500,
        -46_636_110,
        "America/Sao_Paulo",
    ),
    (
        "Chicago",
        4_887_398,
        41_850_030,
        -87_650_050,
        "America/Chicago",
    ),
    (
        "Sydney",
        2_147_714,
        -33_867_850,
        151_207_320,
        "Australia/Sydney",
    ),
];

fn first(query: &str) -> place_lookup::Place<'static> {
    *PlaceIndex::embedded()
        .search(query, 5)
        .first()
        .unwrap_or_else(|| panic!("{query} finds a place"))
}

#[test]
fn cities_on_five_continents_come_first_with_their_coordinates_and_zone() {
    for (query, id, latitude, longitude, zone) in FIRST_HITS {
        let place = first(query);
        assert_eq!(place.source_id, id, "{query}");
        assert_eq!(place.latitude_microdegrees, latitude, "{query}");
        assert_eq!(place.longitude_microdegrees, longitude, "{query}");
        assert_eq!(place.zone, zone, "{query}");
    }
    assert_eq!(first("São Paulo").country, "Brazil");
    assert_eq!(first("Chicago").region, Some("Illinois"));
}

#[test]
fn places_beside_the_date_line_keep_their_sign() {
    assert_eq!(first("Suva").longitude_microdegrees, 178_425_310);
    assert_eq!(first("Anadyr").longitude_microdegrees, 177_510_300);
    assert_eq!(first("Apia").longitude_microdegrees, -171_766_660);
}

#[test]
fn alternate_names_find_places_in_other_scripts_and_spellings() {
    assert_eq!(first("東京").source_id, 1_850_147);
    assert_eq!(first("Москва").source_id, 524_901);
    assert_eq!(first("münchen").source_id, 2_867_714);
    assert_eq!(first("MUNCHEN").source_id, 2_867_714);
}

#[test]
fn a_comma_narrows_by_region_or_country() {
    assert_eq!(first("Portland").source_id, 5_746_545);
    assert_eq!(first("Portland, Maine").source_id, 4_975_802);
    assert_eq!(first("Portland, conn").source_id, 4_841_001);
    assert_eq!(first("London, CA").country_code, "CA");
}

#[test]
fn an_exact_name_outranks_a_larger_prefix_match() {
    let hits = PlaceIndex::embedded().search("York", 50);
    assert_eq!(hits[0].name, "York");
    let exact = hits.iter().position(|p| p.name == "York").expect("York");
    let larger = hits
        .iter()
        .position(|p| p.name == "New York City")
        .expect("New York City by the word inside its name");
    assert!(exact < larger);
}

#[test]
fn a_word_inside_a_name_starts_a_match() {
    let hits = PlaceIndex::embedded().search("aires", 3);
    assert_eq!(hits[0].name, "Buenos Aires");
}

#[test]
fn empty_queries_and_limits_find_nothing() {
    let index = PlaceIndex::embedded();
    assert!(index.search("  ,  ", 5).is_empty());
    assert!(index.search("London", 0).is_empty());
    assert!(index.search("qqqqzzzz", 5).is_empty());
}

#[test]
fn the_index_names_its_source_and_size() {
    let index = PlaceIndex::embedded();
    assert_eq!(index.len(), 70_204);
    assert!(index.data_version().contains("GeoNames cities5000"));
    assert!(index.data_version().contains("CC BY 4.0"));
    assert_eq!(
        index.by_source_id(2_643_743).map(|p| p.name),
        Some("London")
    );
}

#[test]
fn bytes_that_are_not_an_index_are_refused() {
    assert_eq!(
        PlaceIndex::from_bytes(b"not an index").err(),
        Some(DecodeError::NotAnIndex)
    );
    let mut other = format::MAGIC.to_vec();
    other.extend_from_slice(&2u16.to_le_bytes());
    assert_eq!(
        PlaceIndex::from_bytes(&other).err(),
        Some(DecodeError::Version(2))
    );
    let mut broken = format::MAGIC.to_vec();
    broken.extend_from_slice(&format::FORMAT_VERSION.to_le_bytes());
    broken.extend_from_slice(b"\xff\xff");
    assert!(PlaceIndex::from_bytes(&broken).is_err());
}

#[test]
fn loading_and_searching_are_timed() {
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/data/places.bin"))
        .expect("the index file is readable");
    let start = Instant::now();
    let index = PlaceIndex::from_bytes(&bytes).expect("the index decodes");
    let loaded = start.elapsed();
    let start = Instant::now();
    for query in ["l", "lo", "lon", "lond", "londo", "london"] {
        index.search(query, 10);
    }
    let typed = start.elapsed() / 6;
    println!("index load {loaded:?}, search per keystroke {typed:?}");
}
