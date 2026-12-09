// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Transits (astrology gaps plan, P10): a retrograde loop's three passes,
//! the 2024 March equinox, an orb open at the window's start, a station
//! short of its target, a Saturn return, snapshots of either natal edition,
//! the range and length refusals, and storage against the natal reading.

use chrono::{TimeZone, Utc};
use cleromancy::aspects_v2::AspectSettings;
use cleromancy::chart_settings::modern_western;
use cleromancy::civil_time::CivilTimeBasis;
use cleromancy::natal::{FoldChoice, NatalReading};
use cleromancy::natal_cap::MotionClass;
use cleromancy::timing::search::{TransitEvent, TransitEventKind};
use cleromancy::timing::transits::{TransitFacts, TransitForm, TransitReading, TransitSettings};
use cleromancy::timing::{NatalBirth, NatalPoint, NatalReference, utc_instant};
use turquet::apparent::ApparentBody;
use turquet::events::{SearchWindow, StationSearch, ecliptic_longitude_stations};
use turquet::longitude::{BodyLongitude, LongitudeSource};
use turquet::provider::ANALYTICAL_EPHEMERIS;
use turquet::timescale;

#[path = "common/natal_v2_fixture.rs"]
mod fixture;
use fixture::*;

const SHAPES: &str = include_str!("fixtures/natal/edition-shapes-v1.json");
const NONCE: &str = "0123456789abcdef0123456789abcdef";
const DEG: i64 = 1_000_000;

fn ms(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> i64 {
    Utc.with_ymd_and_hms(y, mo, d, h, mi, 0)
        .unwrap()
        .timestamp_millis()
}

/// A reference with fixed points, for searches that need no stored reading.
fn reference(points: &[(&str, i64)]) -> NatalReference {
    let mut points: Vec<NatalPoint> = points
        .iter()
        .map(|(id, micro)| NatalPoint {
            id: (*id).into(),
            longitude_microdegrees: micro.rem_euclid(360 * DEG) as u32,
            declination_microdegrees: Some(0),
        })
        .collect();
    points.sort_by(|a, b| a.id.cmp(&b.id));
    NatalReference {
        facet: "cleromancy.natal-reading/v2".into(),
        id: "a".repeat(64),
        persona: "acting-persona".into(),
        subject_label: "Synthetic subject".into(),
        points,
        // A synthetic birth: these searches read only the points.
        birth: Some(NatalBirth {
            unix_milliseconds: 0,
            latitude_microdegrees: None,
            longitude_microdegrees: None,
            approximate: false,
        }),
        angles: None,
        window: None,
    }
}

fn only(aspect: &str) -> AspectSettings {
    let mut aspects = modern_western().aspects;
    for rule in &mut aspects.aspects {
        rule.enabled = rule.id == aspect;
    }
    aspects
}

fn search(
    natal: NatalReference,
    transiting: &[&str],
    aspects: AspectSettings,
    (start, end): (i64, i64),
) -> Vec<TransitEvent> {
    let settings = TransitSettings {
        transiting: transiting.iter().map(|id| (*id).into()).collect(),
        aspects,
        longest_window_days: 800,
        // These cases check times to the second.
        tolerance_seconds: 1,
        ..TransitSettings::default()
    };
    let form = TransitForm::Search {
        start_unix_milliseconds: start,
        end_unix_milliseconds: end,
    };
    let reading = TransitReading::seal(natal, settings, form, 1, NONCE.into()).unwrap();
    match reading.facts {
        TransitFacts::Search {
            events, stopped, ..
        } => {
            assert!(stopped.is_empty(), "{stopped:?}");
            events
        },
        TransitFacts::Snapshot { .. } => unreachable!(),
    }
}

fn of_kind(events: &[TransitEvent], kind: TransitEventKind) -> Vec<&TransitEvent> {
    events.iter().filter(|e| e.kind == kind).collect()
}

/// The body's longitude at the middle of an event, in degrees.
fn longitude_at(body: ApparentBody, event: &TransitEvent) -> f64 {
    let middle = (event.earliest_unix_milliseconds + event.latest_unix_milliseconds) / 2;
    let tt = timescale::scales_at(middle, None).unwrap().tt();
    BodyLongitude::new(&ANALYTICAL_EPHEMERIS, body)
        .longitude(tt)
        .unwrap()
        .degrees()
}

fn folded(a: f64, b: f64) -> f64 {
    (a - b + 180.0).rem_euclid(360.0) - 180.0
}

#[test]
fn mercury_passes_one_degree_three_times_in_2024() {
    let natal = reference(&[("mercury", 20 * DEG)]);
    let events = search(
        natal,
        &["mercury"],
        only("conjunction"),
        (ms(2024, 3, 1, 0, 0), ms(2024, 5, 31, 0, 0)),
    );
    let exact = of_kind(&events, TransitEventKind::Exact);
    assert_eq!(exact.len(), 3, "{exact:#?}");
    let motions: Vec<MotionClass> = exact.iter().map(|e| e.motion).collect();
    assert_eq!(
        motions,
        [
            MotionClass::Direct,
            MotionClass::Retrograde,
            MotionClass::Direct
        ]
    );
    for event in exact {
        assert!(event.latest_unix_milliseconds - event.earliest_unix_milliseconds <= 2_000);
        let off = folded(longitude_at(ApparentBody::Mercury, event), 20.0);
        assert!(off.abs() < 1e-4, "{off}");
    }
}

#[test]
fn the_sun_reaches_zero_aries_at_the_2024_equinox() {
    let aspects = only("conjunction");
    let allowed = i64::from(aspects.allowed_microdegrees(&aspects.aspects[0], "sun", "point"));
    let natal = reference(&[("point", 0)]);
    let events = search(
        natal,
        &["sun"],
        aspects,
        (ms(2024, 3, 1, 0, 0), ms(2024, 4, 10, 0, 0)),
    );
    let exact = of_kind(&events, TransitEventKind::Exact);
    assert_eq!(exact.len(), 1);
    // Published as 2024-03-20 03:06 UTC, to the nearest minute.
    let published = ms(2024, 3, 20, 3, 6);
    assert!(
        (exact[0].earliest_unix_milliseconds - published).abs() <= 60_000,
        "{}",
        exact[0].earliest_unix_milliseconds - published
    );
    let enters = of_kind(&events, TransitEventKind::EntersOrb);
    let leaves = of_kind(&events, TransitEventKind::LeavesOrb);
    assert_eq!((enters.len(), leaves.len()), (1, 1));
    let before = exact[0].earliest_unix_milliseconds - enters[0].earliest_unix_milliseconds;
    let after = leaves[0].earliest_unix_milliseconds - exact[0].earliest_unix_milliseconds;
    // About a degree a day either side; the Sun runs a little slower in spring.
    let days = allowed as f64 / 1e6;
    for span in [before, after] {
        let span_days = span as f64 / 86_400_000.0;
        assert!((span_days - days).abs() < 0.5, "{span_days} vs {days}");
    }
}

#[test]
fn a_window_across_1972_names_each_event_s_time_scale() {
    let natal = reference(&[("solstice", 270 * DEG), ("later", 300 * DEG)]);
    let events = search(
        natal,
        &["sun"],
        only("conjunction"),
        (ms(1971, 12, 1, 0, 0), ms(1972, 2, 10, 0, 0)),
    );
    let exact = of_kind(&events, TransitEventKind::Exact);
    assert_eq!(exact.len(), 2);
    assert!(
        exact[0].time_scale.contains("delta-T"),
        "{}",
        exact[0].time_scale
    );
    assert!(
        exact[1].time_scale.contains("leap seconds"),
        "{}",
        exact[1].time_scale
    );
    for (event, target) in exact.iter().zip([270.0, 300.0]) {
        let off = folded(longitude_at(ApparentBody::Sun, event), target);
        assert!(off.abs() < 1e-5, "{off}");
    }
}

#[test]
fn an_orb_open_at_the_start_is_flagged_without_an_entry() {
    let natal = reference(&[("point", 0)]);
    let start = ms(2024, 3, 18, 0, 0);
    let events = search(
        natal,
        &["sun"],
        only("conjunction"),
        (start, ms(2024, 3, 25, 0, 0)),
    );
    let open = of_kind(&events, TransitEventKind::InOrbAtStart);
    assert_eq!(open.len(), 1);
    assert!((open[0].earliest_unix_milliseconds - start).abs() <= 1);
    assert!(of_kind(&events, TransitEventKind::EntersOrb).is_empty());
    assert_eq!(of_kind(&events, TransitEventKind::Exact).len(), 1);
}

#[test]
fn a_station_short_of_the_target_is_a_closest_approach() {
    let (from, to) = (ms(2024, 3, 20, 0, 0), ms(2024, 4, 12, 0, 0));
    let tt = |ms| timescale::scales_at(ms, None).unwrap().tt();
    let window = SearchWindow::new(tt(from), tt(to), 1.0, 1.0 / 86_400.0).unwrap();
    let stations = ecliptic_longitude_stations(
        &ANALYTICAL_EPHEMERIS,
        ApparentBody::Mercury,
        StationSearch::new(window, 1.0 / 24.0).unwrap(),
    )
    .unwrap();
    assert_eq!(stations.len(), 1);
    let station = (stations[0].longitude().degrees() * 1e6).round() as i64;
    let natal = reference(&[("point", station + DEG / 2)]);
    let events = search(natal, &["mercury"], only("conjunction"), (from, to));
    assert!(of_kind(&events, TransitEventKind::Exact).is_empty());
    let closest = of_kind(&events, TransitEventKind::ClosestApproach);
    assert_eq!(closest.len(), 1, "{events:#?}");
    let remaining = i64::from(closest[0].remaining_microdegrees.unwrap());
    assert!((remaining - DEG / 2).abs() < 2_000, "{remaining}");
    assert_eq!(closest[0].motion, MotionClass::NearStation);
}

#[test]
fn saturn_returns_to_its_natal_place() {
    let reading = seal(
        birth(
            (1995, 3, 1),
            known(12, 0, 0),
            "America/New_York",
            Some(NEW_YORK),
        ),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap();
    let natal = NatalReference::of_v2(&reading).unwrap();
    let saturn = natal
        .points
        .iter()
        .find(|p| p.id == "saturn")
        .unwrap()
        .longitude_microdegrees;
    let mut natal_saturn = natal.clone();
    natal_saturn.points.retain(|p| p.id == "saturn");
    let events = search(
        natal_saturn,
        &["saturn"],
        only("conjunction"),
        (ms(2024, 1, 1, 0, 0), ms(2025, 12, 31, 0, 0)),
    );
    let exact = of_kind(&events, TransitEventKind::Exact);
    assert!(matches!(exact.len(), 1 | 3), "{exact:#?}");
    for event in exact {
        let off = folded(
            longitude_at(ApparentBody::Saturn, event),
            f64::from(saturn) / 1e6,
        );
        assert!(off.abs() < 1e-5, "{off}");
    }
}

#[test]
fn a_snapshot_seals_and_refuses_a_forged_hit() {
    let reading = seal(
        birth(
            (1995, 3, 1),
            known(12, 0, 0),
            "America/New_York",
            Some(NEW_YORK),
        ),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap();
    let natal = NatalReference::of_v2(&reading).unwrap();
    let form = TransitForm::Snapshot {
        instant: utc_instant(ms(2024, 4, 8, 18, 0)).unwrap(),
        place: None,
        chart: Box::new(modern_western()),
    };
    let sealed =
        TransitReading::seal(natal, TransitSettings::default(), form, 7, NONCE.into()).unwrap();
    let TransitFacts::Snapshot { hits, .. } = &sealed.facts else {
        panic!("a snapshot")
    };
    assert!(!hits.is_empty());
    let natal_ids: Vec<&str> = sealed.natal.points.iter().map(|p| p.id.as_str()).collect();
    assert!(
        hits.iter()
            .all(|hit| natal_ids.contains(&hit.second.as_str()))
    );
    let text = serde_json::to_string(&sealed).unwrap();
    let back: TransitReading = serde_json::from_str(&text).unwrap();
    back.validate().unwrap();

    let mut forged = sealed.clone();
    if let TransitFacts::Snapshot { hits, .. } = &mut forged.facts {
        hits[0].deviation_microdegrees += 1;
    }
    assert!(forged.validate().is_err());
}

#[test]
fn a_first_edition_reading_is_transited_without_parallels() {
    let v1: Vec<NatalReading> = serde_json::from_str(SHAPES).unwrap();
    let natal = v1
        .iter()
        .find_map(|r| NatalReference::of_v1(r).ok())
        .unwrap();
    assert!(!natal.has_declinations());
    assert!(
        natal
            .points
            .iter()
            .all(|p| p.longitude_microdegrees % 1000 == 0)
    );
    let form = TransitForm::Snapshot {
        instant: utc_instant(ms(2024, 1, 1, 0, 0)).unwrap(),
        place: None,
        chart: Box::new(modern_western()),
    };
    let sealed =
        TransitReading::seal(natal, TransitSettings::default(), form, 7, NONCE.into()).unwrap();
    let TransitFacts::Snapshot {
        hits, parallels, ..
    } = &sealed.facts
    else {
        panic!("a snapshot")
    };
    assert!(!hits.is_empty());
    assert!(parallels.is_empty());
}

#[test]
fn the_range_and_window_length_are_refused() {
    let natal = reference(&[("point", 0)]);
    let seal_window = |start, end, longest| {
        TransitReading::seal(
            natal.clone(),
            TransitSettings {
                transiting: vec!["sun".into()],
                longest_window_days: longest,
                ..TransitSettings::default()
            },
            TransitForm::Search {
                start_unix_milliseconds: start,
                end_unix_milliseconds: end,
            },
            1,
            NONCE.into(),
        )
    };
    assert!(seal_window(ms(2098, 6, 1, 0, 0), ms(2099, 6, 1, 0, 0), 800).is_err());
    assert!(seal_window(ms(2024, 2, 1, 0, 0), ms(2024, 1, 1, 0, 0), 800).is_err());
    let long = seal_window(ms(2024, 1, 1, 0, 0), ms(2024, 3, 1, 0, 0), 30).unwrap_err();
    assert!(long.contains("30 days"), "{long}");
    let unknown = TransitSettings {
        transiting: vec!["vulcan".into()],
        ..TransitSettings::default()
    };
    assert!(unknown.validate().is_err());
}

#[test]
fn stored_transits_need_their_natal_reading() {
    let reading = seal(
        birth(
            (1995, 3, 1),
            known(12, 0, 0),
            "America/New_York",
            Some(NEW_YORK),
        ),
        CivilTimeBasis::ZoneDatabase {
            accept_pre_1970_history: false,
        },
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap();
    let natal = NatalReference::of_v2(&reading).unwrap();
    let form = TransitForm::Snapshot {
        instant: utc_instant(ms(2024, 4, 8, 18, 0)).unwrap(),
        place: None,
        chart: Box::new(modern_western()),
    };
    let sealed = TransitReading::seal(
        natal.clone(),
        TransitSettings::default(),
        form.clone(),
        7,
        NONCE.into(),
    )
    .unwrap();
    let mut host = cleromancy::CleromancyHost::empty(muniment::MemoryBackend::new());
    assert!(host.insert_transits(&sealed).is_err());
    host.insert_natal_v2(&reading).unwrap();
    host.insert_transits(&sealed).unwrap();
    assert_eq!(host.transit_readings().unwrap(), vec![sealed]);

    let mut moved = natal;
    moved.points[0].longitude_microdegrees += 1;
    let other =
        TransitReading::seal(moved, TransitSettings::default(), form, 8, NONCE.into()).unwrap();
    let refusal = host.insert_transits(&other).unwrap_err().to_string();
    assert!(refusal.contains("differs"), "{refusal}");
}
