// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Second-edition natal readings (astrology gaps plan, P2): parity with every
//! saved first-edition chart, a 1930 birth under each civil time basis, the
//! range edges and the scale seam, and refusal of a changed input.

use cleromancy::chart::ChartOutcome;
use cleromancy::chart_settings::{first_edition_match, modern_western};
use cleromancy::civil_time::{CivilTimeBasis, OffsetSource};
use cleromancy::natal::{FoldChoice, NatalOutcome, NatalReading};
use cleromancy::natal_houses::HouseOutcome;
use cleromancy::natal_v2::{NatalDraft, NatalReadingV2};
use dramatis::{birth::*, subject::SubjectRef};

const SHAPES: &str = include_str!("fixtures/natal/edition-shapes-v1.json");
const HARDENED: &str = include_str!("fixtures/natal/c8_natal_hardened-exact-readings-05.json");
const HOUSES: &str = include_str!("fixtures/natal/natal_houses-exact-readings.json");
const NATIVE: &str = include_str!("fixtures/natal/developer_id_native-reopen-01-receipt.json");

const ZONE_FROM_1970: CivilTimeBasis = CivilTimeBasis::ZoneDatabase {
    accept_pre_1970_history: false,
};
const ZONE_ACCEPTED: CivilTimeBasis = CivilTimeBasis::ZoneDatabase {
    accept_pre_1970_history: true,
};

fn stored() -> Vec<NatalReading> {
    let mut all = Vec::new();
    for text in [SHAPES, HARDENED, HOUSES] {
        all.extend(serde_json::from_str::<Vec<NatalReading>>(text).unwrap());
    }
    let native: serde_json::Value = serde_json::from_str(NATIVE).unwrap();
    all.extend(serde_json::from_value::<Vec<NatalReading>>(native["readings"].clone()).unwrap());
    all
}

fn birth(
    date: (i32, u8, u8),
    time: BirthTime,
    zone: &str,
    place: Option<(i32, i32)>,
) -> personal_facts::BirthResource {
    let facts = BirthFacts {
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
        timezone: Some(zone.into()),
        source: FactSource {
            label: "Public synthetic birth fixture".into(),
            reference: None,
        },
    };
    personal_facts::birth_resource(&facts).unwrap()
}

fn known(hour: u8, minute: u8, second: u8) -> BirthTime {
    BirthTime::Known {
        hour,
        minute,
        second,
    }
}

const NEW_YORK: (i32, i32) = (40_712_800, -74_006_000);

fn seal(
    birth: personal_facts::BirthResource,
    basis: CivilTimeBasis,
    fold: FoldChoice,
    settings: cleromancy::chart_settings::ChartSettings,
) -> Result<NatalReadingV2, String> {
    seal_as("acting-persona", birth, basis, fold, settings)
}

fn seal_as(
    persona: &str,
    birth: personal_facts::BirthResource,
    basis: CivilTimeBasis,
    fold: FoldChoice,
    settings: cleromancy::chart_settings::ChartSettings,
) -> Result<NatalReadingV2, String> {
    NatalReadingV2::seal(NatalDraft {
        persona: persona.into(),
        subject_label: "Synthetic subject".into(),
        birth,
        question: "How might I reflect on this occasion?".into(),
        time_basis: basis,
        fold,
        settings,
        orientation: None,
        created_at_ms: 1_792_149_302_000,
        nonce: "00000000000000000000000000000009".into(),
    })
}

/// The id a tamperer would compute, so validation must catch the change by
/// recomputing the facts rather than by the digest.
fn reidentified(mut reading: NatalReadingV2) -> NatalReadingV2 {
    let mut value = serde_json::to_value(&reading).unwrap();
    value.as_object_mut().unwrap().remove("id");
    reading.id = cleromancy_draw::canonical_digest(&value);
    reading
}

fn reopen(reading: &NatalReadingV2) -> NatalReadingV2 {
    let bytes = serde_json::to_vec(reading).unwrap();
    let reopened: NatalReadingV2 = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(&reopened, reading);
    assert_eq!(serde_json::to_vec(&reopened).unwrap(), bytes);
    reopened.validate().unwrap();
    reopened
}

/// Both editions round the same apparent longitude: v1 to millidegrees, v2
/// to microdegrees. Two correct roundings of one value differ by at most
/// 500 microdegrees, so that is the bound rather than equality after a second
/// rounding, which can split a value lying within half a microdegree of a
/// millidegree boundary.
#[test]
fn every_first_edition_chart_matches_within_rounding() {
    let mut charts = 0;
    for v1 in stored() {
        let NatalOutcome::Calculated {
            chart, resolution, ..
        } = &v1.outcome
        else {
            continue;
        };
        let v2 = seal_as(
            &v1.persona,
            v1.birth.clone(),
            ZONE_FROM_1970,
            v1.fold,
            first_edition_match(),
        )
        .unwrap();
        let exact = v2.exact().expect("an exact second-edition chart");
        assert_eq!(exact.instant.utc, resolution.utc);
        assert_eq!(exact.instant.offset_seconds, resolution.offset_seconds);
        assert_eq!(exact.points.len(), 10);
        assert_eq!(chart.positions.len(), 10);
        for position in &chart.positions {
            let point = exact
                .points
                .iter()
                .find(|point| point.id == position.body)
                .unwrap_or_else(|| panic!("{} is missing", position.body));
            let gap = (i64::from(point.longitude_microdegrees)
                - 1000 * i64::from(position.longitude_millidegrees))
            .rem_euclid(360_000_000);
            let gap = gap.min(360_000_000 - gap);
            assert!(
                gap <= 500,
                "{} at {}: {} µdeg against {} mdeg",
                position.body,
                resolution.utc,
                point.longitude_microdegrees,
                position.longitude_millidegrees
            );
        }
        charts += 1;
    }
    assert_eq!(charts, 19);
}

#[test]
fn a_1930_birth_seals_under_each_basis_and_refuses_a_changed_offset_or_note() {
    let new_york = || {
        birth(
            (1930, 5, 1),
            known(12, 0, 0),
            "America/New_York",
            Some(NEW_YORK),
        )
    };
    let refused = seal(
        new_york(),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap_err();
    assert!(refused.contains("1970"), "{refused}");
    let explicit = CivilTimeBasis::ExplicitOffset {
        offset_seconds: -14_400,
        source: OffsetSource::BirthRecord,
        note: "Eastern Daylight Time, as the certificate states".into(),
    };
    let lmt = (-74.006_f64 * 240.0).round() as i32;
    assert_eq!(lmt, -17_761);
    for (basis, offset) in [
        (ZONE_ACCEPTED, -14_400),
        (explicit.clone(), -14_400),
        (CivilTimeBasis::LocalMeanTime {}, lmt),
    ] {
        let reading = seal(new_york(), basis, FoldChoice::Refuse, modern_western()).unwrap();
        let exact = reading.exact().unwrap();
        assert_eq!(exact.instant.offset_seconds, offset);
        assert_eq!(exact.points.len(), 10);
        assert!(exact.scales.ut1_basis.contains("no leap-second UTC"));
        assert!(matches!(
            exact.houses.outcome,
            HouseOutcome::Calculated { .. }
        ));
        assert!(reading.aspects.is_some());
        reopen(&reading);
    }

    let reading = seal(new_york(), explicit, FoldChoice::Refuse, modern_western()).unwrap();
    let mut changed = reading.clone();
    let CivilTimeBasis::ExplicitOffset { offset_seconds, .. } = &mut changed.time_basis else {
        unreachable!()
    };
    *offset_seconds = -18_000;
    assert!(changed.validate().is_err());
    assert!(reidentified(changed).validate().is_err());
    let mut changed = reading.clone();
    let CivilTimeBasis::ExplicitOffset { note, .. } = &mut changed.time_basis else {
        unreachable!()
    };
    *note = "Eastern Standard Time".into();
    assert!(changed.validate().is_err());
    let error = reidentified(changed).validate().unwrap_err();
    assert!(error.contains("differs"), "{error}");
    // A profile name changes no fact, so a fresh seal accepts it; the seal
    // moves the record to another address, which the stored node refuses.
    let mut changed = reading.clone();
    changed.settings.label = "Renamed after sealing".into();
    let changed = reidentified(changed);
    changed.validate().unwrap();
    assert_ne!(changed.address(), reading.address());
}

#[test]
fn the_range_edges_and_the_scale_seam_seal_and_validate() {
    let utc = |date, time| birth(date, time, "UTC", None);
    for (date, time, exact) in [
        ((1884, 12, 31), known(23, 59, 59), false),
        ((1885, 1, 1), known(0, 0, 0), true),
        ((1971, 12, 31), known(23, 59, 59), true),
        ((1972, 1, 1), known(0, 0, 0), true),
        ((2098, 12, 31), known(23, 59, 59), true),
        ((2099, 1, 1), known(0, 0, 0), false),
    ] {
        let reading = seal(
            utc(date, time),
            ZONE_ACCEPTED,
            FoldChoice::Refuse,
            modern_western(),
        )
        .unwrap();
        match &reading.chart.outcome {
            ChartOutcome::Exact(chart) => {
                assert!(exact, "{date:?} should be outside the range");
                assert_eq!(chart.points.len(), 10, "{date:?}");
                assert!(chart.omitted.is_empty(), "{date:?}");
            },
            ChartOutcome::Unavailable { reason } => {
                assert!(!exact, "{date:?}: {reason}");
                assert!(reason.contains("1885"), "{reason}");
                assert!(reading.aspects.is_none());
            },
        }
        reopen(&reading);
    }
}

#[test]
fn folds_gaps_and_unknown_times_follow_the_form() {
    let fold = birth(
        (2021, 11, 7),
        known(1, 30, 0),
        "America/New_York",
        Some(NEW_YORK),
    );
    assert!(
        seal(
            fold.clone(),
            ZONE_FROM_1970,
            FoldChoice::Refuse,
            modern_western()
        )
        .is_err()
    );
    let earlier = seal(
        fold.clone(),
        ZONE_FROM_1970,
        FoldChoice::Earlier,
        modern_western(),
    )
    .unwrap();
    let later = seal(fold, ZONE_FROM_1970, FoldChoice::Later, modern_western()).unwrap();
    assert_eq!(earlier.exact().unwrap().instant.offset_seconds, -14_400);
    assert_eq!(later.exact().unwrap().instant.offset_seconds, -18_000);
    reopen(&earlier);
    reopen(&later);
    let gap = birth(
        (2021, 3, 14),
        known(2, 30, 0),
        "America/New_York",
        Some(NEW_YORK),
    );
    for choice in [FoldChoice::Refuse, FoldChoice::Earlier, FoldChoice::Later] {
        assert!(seal(gap.clone(), ZONE_FROM_1970, choice, modern_western()).is_err());
    }
    let unknown = birth((2000, 1, 1), BirthTime::Unknown, "UTC", None);
    let error = seal(
        unknown,
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap_err();
    assert!(error.contains("known birth time"), "{error}");
}
