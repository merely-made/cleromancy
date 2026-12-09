// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Synastry and composite charts (astrology gaps plan, P13): cross-aspects
//! the same both ways, house overlays by the other chart's cusps, a reading
//! without a birth time over its window, midpoint composites with either
//! kind of angles, Davison charts at the midpoint in time and place, the
//! refusals, and storage against both natal readings.

use cleromancy::CleromancyHost;
use cleromancy::chart::ChartOutcome;
use cleromancy::chart_settings::modern_western;
use cleromancy::natal::FoldChoice;
use cleromancy::natal_v2::NatalReadingV2;
use cleromancy::timing::NatalReference;
use cleromancy::timing::composite::{
    AscendantLatitude, CompositeAngles, CompositeFacts, CompositeMethod, CompositeReading,
    CompositeSettings, great_circle_midpoint, midpoint,
};
use cleromancy::timing::synastry::{
    Side, SynastryAspects, SynastryReading, SynastrySettings, house_of,
};
use dramatis::birth::BirthTime;
use muniment::MemoryBackend;

#[path = "common/natal_v2_fixture.rs"]
mod fixture;
use fixture::*;

const NONCE: &str = "0123456789abcdef0123456789abcdef";
const LONDON: (i32, i32) = (51_507_400, -127_800);

fn ada() -> NatalReadingV2 {
    seal(
        birth(
            (1990, 6, 15),
            known(12, 0, 0),
            "America/New_York",
            Some(NEW_YORK),
        ),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap()
}

fn ben_at(time: BirthTime, place: Option<(i32, i32)>) -> NatalReadingV2 {
    seal(
        birth((1992, 11, 3), time, "Europe/London", place),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap()
}

fn ben() -> NatalReadingV2 {
    ben_at(known(8, 30, 0), Some(LONDON))
}

fn reference(reading: &NatalReadingV2) -> NatalReference {
    NatalReference::of_v2(reading).unwrap()
}

fn synastry(first: &NatalReadingV2, second: &NatalReadingV2) -> SynastryReading {
    SynastryReading::seal(
        reference(first),
        reference(second),
        SynastrySettings::new(&modern_western()),
        1,
        NONCE.into(),
    )
    .unwrap()
}

fn composite(
    first: &NatalReadingV2,
    second: &NatalReadingV2,
    method: CompositeMethod,
    angles: CompositeAngles,
) -> Result<CompositeReading, String> {
    let mut settings = CompositeSettings::new(method, &modern_western());
    settings.angles = angles;
    CompositeReading::seal(
        reference(first),
        reference(second),
        settings,
        1,
        NONCE.into(),
    )
}

#[test]
fn cross_aspects_read_the_same_both_ways() {
    let (a, b) = (ada(), ben());
    let forward = synastry(&a, &b);
    let backward = synastry(&b, &a);
    let (
        SynastryAspects::Exact { hits, parallels },
        SynastryAspects::Exact {
            hits: back_hits,
            parallels: back_parallels,
        },
    ) = (&forward.facts.aspects, &backward.facts.aspects)
    else {
        panic!("two exact charts give exact aspects")
    };
    assert!(hits.len() > 10, "{}", hits.len());
    assert!(!parallels.is_empty());
    let key = |first: &str, second: &str, aspect: &str| {
        (first.to_string(), second.to_string(), aspect.to_string())
    };
    let mut there: Vec<_> = hits
        .iter()
        .map(|h| {
            (
                key(&h.first, &h.second, &h.aspect),
                h.deviation_microdegrees,
            )
        })
        .collect();
    let mut back: Vec<_> = back_hits
        .iter()
        .map(|h| {
            (
                key(&h.second, &h.first, &h.aspect),
                h.deviation_microdegrees,
            )
        })
        .collect();
    there.sort();
    back.sort();
    assert_eq!(there, back);
    assert_eq!(parallels.len(), back_parallels.len());
    // The angles take part as points.
    assert!(
        hits.iter()
            .any(|h| h.first == "ascendant" || h.second == "midheaven")
    );
}

#[test]
fn each_chart_points_fall_in_the_other_charts_houses() {
    let (a, b) = (ada(), ben());
    let reading = synastry(&a, &b);
    let (ra, rb) = (reference(&a), reference(&b));
    let cusps = |r: &NatalReference| r.angles.unwrap().cusps_microdegrees.unwrap();
    for overlay in &reading.facts.overlays {
        let (own, other) = match overlay.of {
            Side::First => (&ra, &rb),
            Side::Second => (&rb, &ra),
        };
        let point = own.points.iter().find(|p| p.id == overlay.point).unwrap();
        assert_eq!(
            overlay.houses,
            vec![house_of(point.longitude_microdegrees, &cusps(other)).unwrap()]
        );
    }
    let count = |side| {
        reading
            .facts
            .overlays
            .iter()
            .filter(|o| o.of == side)
            .count()
    };
    assert_eq!(count(Side::First), ra.points.len());
    assert_eq!(count(Side::Second), rb.points.len());
}

#[test]
fn a_birth_without_a_time_takes_part_over_its_window() {
    let window = ben_at(BirthTime::Unknown, Some(LONDON));
    let reading = synastry(&ada(), &window);
    let SynastryAspects::Window { samples, hits, .. } = &reading.facts.aspects else {
        panic!("{:?}", reading.facts.aspects)
    };
    assert_eq!(samples[0], 1);
    assert!(samples[1] >= 24, "{samples:?}");
    use cleromancy::aspects_v2::window::AspectHold;
    assert!(hits.iter().any(|h| h.holds == AspectHold::Whole));
    assert!(hits.iter().any(|h| h.holds == AspectHold::Part));
    // Only the timed chart has houses; the Moon may cross a cusp in a day.
    assert!(reading.facts.overlays.iter().all(|o| o.of == Side::Second));
    let moon = reading
        .facts
        .overlays
        .iter()
        .find(|o| o.point == "moon")
        .unwrap();
    assert!((1..=2).contains(&moon.houses.len()), "{:?}", moon.houses);

    let refused = composite(
        &ada(),
        &window,
        CompositeMethod::Midpoint,
        CompositeAngles::Midpoints,
    );
    assert!(refused.unwrap_err().contains("exact time"));
}

#[test]
fn a_midpoint_composite_takes_each_pair_on_the_shorter_arc() {
    let (a, b) = (ada(), ben());
    let (ra, rb) = (reference(&a), reference(&b));
    let reading = composite(
        &a,
        &b,
        CompositeMethod::Midpoint,
        CompositeAngles::Midpoints,
    )
    .unwrap();
    let CompositeFacts::Midpoint {
        points,
        angles,
        aspects,
        ..
    } = &reading.facts
    else {
        panic!("{:?}", reading.facts)
    };
    assert_eq!(points.len(), 11, "the ten bodies and Chiron");
    for point in points {
        let longitude = |r: &NatalReference| {
            r.points
                .iter()
                .find(|p| p.id == point.id)
                .unwrap()
                .longitude_microdegrees
        };
        assert_eq!(
            (point.longitude_microdegrees, point.opposed),
            midpoint(longitude(&ra), longitude(&rb))
        );
    }
    let angles = angles.as_ref().unwrap();
    let (x, y) = (ra.angles.unwrap(), rb.angles.unwrap());
    assert_eq!(
        angles.midheaven_microdegrees,
        midpoint(x.midheaven_microdegrees, y.midheaven_microdegrees).0
    );
    let east = (i64::from(angles.ascendant_microdegrees)
        - i64::from(angles.midheaven_microdegrees))
    .rem_euclid(360_000_000);
    assert_eq!(angles.far_side, east == 0 || east >= 180_000_000);
    assert!(!aspects.is_empty());

    let derived = composite(
        &a,
        &b,
        CompositeMethod::Midpoint,
        CompositeAngles::DerivedAscendant {
            latitude: AscendantLatitude::Mean,
        },
    )
    .unwrap();
    let CompositeFacts::Midpoint {
        angles: Some(derived),
        ..
    } = &derived.facts
    else {
        panic!("{:?}", derived.facts)
    };
    assert_eq!(
        derived.midheaven_microdegrees,
        angles.midheaven_microdegrees
    );
    assert_eq!(
        derived.latitude_microdegrees,
        Some((NEW_YORK.0 + LONDON.0) / 2)
    );
    // Derived from its own midheaven, the ascendant lies east of it.
    assert!(!derived.far_side);
}

#[test]
fn a_davison_chart_sits_between_the_births_in_time_and_place() {
    let (a, b) = (ada(), ben());
    let (ra, rb) = (reference(&a), reference(&b));
    let reading = composite(&a, &b, CompositeMethod::Davison, CompositeAngles::Midpoints).unwrap();
    let CompositeFacts::Davison {
        unix_milliseconds,
        latitude_microdegrees,
        longitude_microdegrees,
        chart,
        aspects,
        ..
    } = &reading.facts
    else {
        panic!("{:?}", reading.facts)
    };
    let (ta, tb) = (
        ra.birth.unwrap().unix_milliseconds,
        rb.birth.unwrap().unix_milliseconds,
    );
    assert_eq!(*unix_milliseconds, ta + (tb - ta) / 2);
    assert_eq!(
        Some((*latitude_microdegrees, *longitude_microdegrees)),
        great_circle_midpoint(NEW_YORK, LONDON)
    );
    let ChartOutcome::Exact(exact) = &chart.outcome else {
        panic!("{:?}", chart.outcome)
    };
    assert_eq!(exact.instant.unix_milliseconds, *unix_milliseconds);
    assert!(!aspects.as_ref().unwrap().hits.is_empty());

    let placeless = ben_at(known(8, 30, 0), None);
    let none = composite(
        &a,
        &placeless,
        CompositeMethod::Davison,
        CompositeAngles::Midpoints,
    )
    .unwrap();
    assert!(matches!(none.facts, CompositeFacts::Unavailable { .. }));
    let antipodes = seal(
        birth(
            (1992, 11, 3),
            known(8, 30, 0),
            "Asia/Shanghai",
            Some((-NEW_YORK.0, NEW_YORK.1 + 180_000_000)),
        ),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap();
    let CompositeFacts::Unavailable { reason } = composite(
        &a,
        &antipodes,
        CompositeMethod::Davison,
        CompositeAngles::Midpoints,
    )
    .unwrap()
    .facts
    else {
        panic!("antipodal places have no midpoint")
    };
    assert!(reason.contains("antipodal"), "{reason}");
}

#[test]
fn comparisons_store_against_both_readings_and_refuse_forgeries() {
    let (a, b) = (ada(), ben());
    let same = SynastryReading::seal(
        reference(&a),
        reference(&a),
        SynastrySettings::new(&modern_western()),
        1,
        NONCE.into(),
    );
    assert!(same.is_err());
    let stranger = seal_as(
        "another-persona",
        birth(
            (1992, 11, 3),
            known(8, 30, 0),
            "Europe/London",
            Some(LONDON),
        ),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap();
    let crossed = SynastryReading::seal(
        reference(&a),
        reference(&stranger),
        SynastrySettings::new(&modern_western()),
        1,
        NONCE.into(),
    );
    assert!(crossed.unwrap_err().contains("persona"));

    let reading = synastry(&a, &b);
    let davison = composite(&a, &b, CompositeMethod::Davison, CompositeAngles::Midpoints).unwrap();
    let mut host = CleromancyHost::empty(MemoryBackend::new());
    host.insert_natal_v2(&a).unwrap();
    assert!(host.insert_timing(&reading).is_err());
    host.insert_natal_v2(&b).unwrap();
    host.insert_timing(&reading).unwrap();
    host.insert_timing(&davison).unwrap();
    let catalog = host.timing_catalog().unwrap();
    assert_eq!(catalog.synastry, vec![reading.clone()]);
    assert_eq!(catalog.composites, vec![davison.clone()]);

    let mut value = serde_json::to_value(&reading).unwrap();
    let deviation = &mut value["facts"]["aspects"]["hits"][0]["deviation_microdegrees"];
    *deviation = serde_json::json!(deviation.as_u64().unwrap() + 1);
    value.as_object_mut().unwrap().remove("id");
    value["id"] = serde_json::json!(cleromancy_draw::canonical_digest(&value));
    let forged: SynastryReading = serde_json::from_value(value).unwrap();
    assert!(forged.validate().unwrap_err().contains("differ"));
}
