// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Saved natal v1 editions keep validating and keep their bytes (astrology
//! gaps plan, rule R1). `edition-shapes-v1.json` was generated from the tree
//! before that plan changed any source; regenerate it only under a ruling:
//! `CLEROMANCY_WRITE_NATAL_SHAPES=1 cargo test --test natal_replay`.
use cleromancy::natal::*;
use cleromancy::natal_aspects::AspectRules;
use cleromancy::natal_cap::HouseChoice;
use cleromancy::natal_houses::HouseSystem;
use dramatis::{birth::*, subject::SubjectRef};

const SHAPES: &str = include_str!("fixtures/natal/edition-shapes-v1.json");
const HARDENED: &str = include_str!("fixtures/natal/c8_natal_hardened-exact-readings-05.json");
const HOUSES: &str = include_str!("fixtures/natal/natal_houses-exact-readings.json");
const NATIVE: &str = include_str!("fixtures/natal/developer_id_native-reopen-01-receipt.json");

fn stored() -> Vec<serde_json::Value> {
    let mut all = Vec::new();
    for text in [SHAPES, HARDENED, HOUSES] {
        let value: serde_json::Value = serde_json::from_str(text).unwrap();
        all.extend(value.as_array().unwrap().iter().cloned());
    }
    let native: serde_json::Value = serde_json::from_str(NATIVE).unwrap();
    all.extend(native["readings"].as_array().unwrap().iter().cloned());
    all
}

/// Validate, compare with the stored value, and check stable reserialization.
fn replay(select: impl Fn(&NatalReading) -> bool) -> usize {
    let mut count = 0;
    for value in stored() {
        let reading: NatalReading = serde_json::from_value(value.clone()).unwrap();
        if !select(&reading) {
            continue;
        }
        reading.validate().unwrap();
        assert_eq!(serde_json::to_value(&reading).unwrap(), value);
        let bytes = serde_json::to_vec(&reading).unwrap();
        let again: NatalReading = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(serde_json::to_vec(&again).unwrap(), bytes);
        count += 1;
    }
    count
}

#[test]
fn base_v1_editions_replay() {
    assert_eq!(replay(|_| true), 22);
    assert_eq!(replay(|r| matches!(r.outcome, NatalOutcome::Unavailable { .. })), 3);
}

#[test]
fn house_v1_receipts_replay() {
    assert_eq!(replay(|r| r.houses.is_some()), 9);
}

#[test]
fn supplement_v1_receipts_replay() {
    assert_eq!(replay(|r| r.supplement.is_some()), 15);
}

#[test]
fn aspect_v1_receipts_replay() {
    assert_eq!(replay(|r| r.aspects.is_some()), 8);
}

fn facts(
    date: (i32, u8, u8),
    time: BirthTime,
    zone: Option<&str>,
    place: Option<(i32, i32)>,
) -> personal_facts::BirthResource {
    let f = BirthFacts {
        schema: BIRTH_FACTS_SCHEMA.into(),
        subject: SubjectRef::Profile {
            id: personae::ProfileId("synthetic-subject".into()),
        },
        date: CivilDate::new(date.0, date.1, date.2).unwrap(),
        time,
        place: place.map(|(lat, lon)| BirthPlace {
            label: "Public synthetic coordinate fixture".into(),
            latitude_microdegrees: Some(lat),
            longitude_microdegrees: Some(lon),
            precision: "Public synthetic".into(),
        }),
        timezone: zone.map(Into::into),
        source: FactSource {
            label: "Public synthetic birth fixture".into(),
            reference: None,
        },
    };
    personal_facts::birth_resource(&f).unwrap()
}

fn known(hour: u8, minute: u8, second: u8) -> BirthTime {
    BirthTime::Known {
        hour,
        minute,
        second,
    }
}

const NEW_YORK: (i32, i32) = (40_712_800, -74_006_000);
const TROMSO: (i32, i32) = (69_649_200, 18_955_300);

/// Edition shapes the native fixtures do not cover, built by v1 code alone.
fn shapes() -> Vec<NatalReading> {
    let mut nonce = 0x0a_u32;
    let mut read = |birth, fold| {
        nonce += 1;
        NatalReading::new(
            "acting-persona".into(),
            "Other synthetic person".into(),
            birth,
            "How might I reflect on this occasion?".into(),
            fold,
            1_792_149_302_000,
            format!("{nonce:032x}"),
        )
        .unwrap()
    };
    let mut out = Vec::new();
    let approximate = BirthTime::Approximate {
        hour: 12,
        minute: 0,
        second: 0,
        uncertainty_seconds: 3600,
    };
    for time in [BirthTime::Unknown, approximate] {
        let birth = facts((1990, 6, 15), time, Some("America/New_York"), Some(NEW_YORK));
        let r = read(birth, FoldChoice::Refuse)
            .with_houses(HouseSystem::WholeSign)
            .and_then(|r| r.with_supplement(Some(HouseChoice::Placidus), None))
            .and_then(|r| r.with_aspects(AspectRules::default()))
            .unwrap();
        out.push(r);
    }
    let no_zone = facts((1990, 6, 15), known(10, 0, 0), None, Some(NEW_YORK));
    out.push(read(no_zone, FoldChoice::Refuse).with_houses(HouseSystem::Equal).unwrap());
    for fold in [FoldChoice::Earlier, FoldChoice::Later] {
        let birth = facts((2024, 11, 3), known(1, 30, 0), Some("America/New_York"), Some(NEW_YORK));
        let r = read(birth, fold)
            .with_supplement(Some(HouseChoice::Equal), None)
            .and_then(|r| r.with_aspects(AspectRules::default()))
            .unwrap();
        out.push(r);
    }
    for (date, time) in [((1972, 1, 1), known(0, 0, 0)), ((2098, 12, 31), known(23, 59, 59))] {
        let birth = facts(date, time, Some("UTC"), Some(NEW_YORK));
        let r = read(birth, FoldChoice::Refuse)
            .with_houses(HouseSystem::Equal)
            .and_then(|r| r.with_supplement(Some(HouseChoice::Placidus), None))
            .unwrap();
        out.push(r);
    }
    let placed = facts((1990, 6, 15), known(9, 30, 0), Some("America/New_York"), Some(NEW_YORK));
    out.push(
        read(placed.clone(), FoldChoice::Refuse)
            .with_supplement(Some(HouseChoice::WholeSign), None)
            .unwrap(),
    );
    let polar = facts((1990, 6, 15), known(9, 30, 0), Some("Europe/Oslo"), Some(TROMSO));
    out.push(
        read(polar, FoldChoice::Refuse)
            .with_supplement(Some(HouseChoice::Placidus), None)
            .unwrap(),
    );
    let unplaced = facts((1990, 6, 15), known(9, 30, 0), Some("America/New_York"), None);
    out.push(
        read(unplaced, FoldChoice::Refuse)
            .with_houses(HouseSystem::Equal)
            .and_then(|r| r.with_supplement(Some(HouseChoice::Equal), None))
            .unwrap(),
    );
    for orb in [0, 180_000] {
        let rules = AspectRules {
            conjunction_millidegrees: orb,
            opposition_millidegrees: orb,
            trine_millidegrees: orb,
            square_millidegrees: orb,
            sextile_millidegrees: orb,
        };
        out.push(read(placed.clone(), FoldChoice::Refuse).with_aspects(rules).unwrap());
    }
    out
}

#[test]
fn edition_shapes_fixture_matches_v1_code() {
    let fresh = serde_json::to_value(shapes()).unwrap();
    if std::env::var_os("CLEROMANCY_WRITE_NATAL_SHAPES").is_some() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file!());
        let path = dir.parent().unwrap().join("fixtures/natal/edition-shapes-v1.json");
        std::fs::write(path, serde_json::to_string_pretty(&fresh).unwrap() + "\n").unwrap();
        return;
    }
    let saved: serde_json::Value = serde_json::from_str(SHAPES).unwrap();
    assert_eq!(fresh, saved);
    let readings: Vec<NatalReading> = serde_json::from_value(saved).unwrap();
    let polar = readings.iter().filter(|r| {
        r.supplement.as_ref().is_some_and(|s| {
            s.house_system == Some(HouseChoice::Placidus)
                && matches!(s.houses, Some(cleromancy::natal_houses::HouseOutcome::Unavailable { .. }))
        })
    });
    assert!(polar.count() >= 3);
}

fn reseal(value: &mut serde_json::Value) {
    let mut content = value.clone();
    content.as_object_mut().unwrap().remove("id");
    let digest = blake3::hash(&serde_json::to_vec(&content).unwrap());
    value["id"] = digest.to_hex().to_string().into();
}

#[test]
fn a_zone_database_update_relabels_without_refusing() {
    let raw: serde_json::Value = serde_json::from_str(HOUSES).unwrap();
    let mut value = raw[0].clone();
    value["outcome"]["resolution"]["tzdb"] = "2019a".into();
    reseal(&mut value);
    let relabelled: NatalReading = serde_json::from_value(value.clone()).unwrap();
    relabelled.validate().unwrap();
    assert_eq!(serde_json::to_value(&relabelled).unwrap(), value);
    // A changed offset under another label refuses and names both labels.
    value["outcome"]["resolution"]["offset_seconds"] = 3600.into();
    reseal(&mut value);
    let moved: NatalReading = serde_json::from_value(value).unwrap();
    let error = moved.validate().unwrap_err();
    assert!(error.contains("2019a") && error.contains(chrono_tz::IANA_TZDB_VERSION), "{error}");
}
