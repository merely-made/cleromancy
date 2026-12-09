// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::*;

fn civil<'a>(text: &str, zone: Option<&'a str>, longitude: Option<i32>) -> CivilBirth<'a> {
    CivilBirth {
        local: NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S").unwrap(),
        zone,
        longitude_microdegrees: longitude,
    }
}

fn explicit(offset_seconds: i32, note: &str) -> CivilTimeBasis {
    CivilTimeBasis::ExplicitOffset {
        offset_seconds,
        source: OffsetSource::BirthRecord,
        note: note.into(),
    }
}

const ZONE: CivilTimeBasis = CivilTimeBasis::ZoneDatabase {
    accept_pre_1970_history: false,
};
const ZONE_ACCEPTED: CivilTimeBasis = CivilTimeBasis::ZoneDatabase {
    accept_pre_1970_history: true,
};

#[test]
fn an_explicit_half_hour_offset_moves_the_instant_by_exactly_that() {
    let birth = civil("1930-06-01 12:00:00", None, None);
    let instant = resolve(
        &birth,
        &explicit(19_800, "Madras time on the record"),
        FoldChoice::Refuse,
    )
    .unwrap();
    assert_eq!(instant.offset_seconds, 19_800);
    assert_eq!(instant.utc, "1930-06-01T06:30:00+00:00");
    assert_eq!(instant.calendar, PROLEPTIC_GREGORIAN);
    assert_eq!(
        instant.unix_milliseconds,
        NaiveDateTime::parse_from_str("1930-06-01 06:30:00", "%Y-%m-%d %H:%M:%S")
            .unwrap()
            .and_utc()
            .timestamp_millis()
    );
    assert!(matches!(
        instant.provenance,
        OffsetProvenance::Explicit {
            source: OffsetSource::BirthRecord,
            ..
        }
    ));
    assert_eq!(instant.tzdb(), None);
    let west = resolve(&birth, &explicit(-34_200, "Marquesas"), FoldChoice::Refuse).unwrap();
    assert_eq!(west.utc, "1930-06-01T21:30:00+00:00");
}

#[test]
fn an_explicit_offset_needs_a_note_and_at_most_sixteen_hours() {
    let birth = civil("1930-06-01 12:00:00", None, None);
    assert!(resolve(&birth, &explicit(3600, "  "), FoldChoice::Refuse).is_err());
    assert!(resolve(&birth, &explicit(57_601, "far"), FoldChoice::Refuse).is_err());
    assert!(resolve(&birth, &explicit(-57_601, "far"), FoldChoice::Refuse).is_err());
    resolve(&birth, &explicit(57_600, "edge"), FoldChoice::Refuse).unwrap();
    resolve(&birth, &explicit(-57_600, "edge"), FoldChoice::Refuse).unwrap();
}

#[test]
fn local_mean_time_is_240_seconds_per_degree_at_both_antimeridian_signs() {
    assert_eq!(local_mean_offset_seconds(180_000_000), 43_200);
    assert_eq!(local_mean_offset_seconds(-180_000_000), -43_200);
    assert_eq!(local_mean_offset_seconds(0), 0);
    // 80.2707 degrees east is 5 h 21 m 4.968 s, which rounds to 19265 s.
    assert_eq!(local_mean_offset_seconds(80_270_700), 19_265);
    assert_eq!(local_mean_offset_seconds(-2_083), 0);
    assert_eq!(local_mean_offset_seconds(-2_084), -1);
    for (longitude, utc) in [
        (180_000_000, "1900-01-01T00:00:00+00:00"),
        (-180_000_000, "1900-01-02T00:00:00+00:00"),
    ] {
        let instant = resolve(
            &civil("1900-01-01 12:00:00", None, Some(longitude)),
            &CivilTimeBasis::LocalMeanTime {},
            FoldChoice::Refuse,
        )
        .unwrap();
        assert_eq!(instant.utc, utc);
        assert_eq!(
            instant.provenance,
            OffsetProvenance::LocalMeanTime {
                longitude_microdegrees: longitude
            }
        );
    }
    assert!(
        resolve(
            &civil("1900-01-01 12:00:00", None, None),
            &CivilTimeBasis::LocalMeanTime {},
            FoldChoice::Refuse
        )
        .is_err()
    );
}

#[test]
fn a_repeated_hour_needs_a_choice_and_honours_each() {
    let birth = civil("2021-11-07 01:30:00", Some("America/New_York"), None);
    assert!(resolve(&birth, &ZONE, FoldChoice::Refuse).is_err());
    let earlier = resolve(&birth, &ZONE, FoldChoice::Earlier).unwrap();
    let later = resolve(&birth, &ZONE, FoldChoice::Later).unwrap();
    assert_eq!(earlier.offset_seconds, -14_400);
    assert_eq!(later.offset_seconds, -18_000);
    assert_eq!(
        later.unix_milliseconds - earlier.unix_milliseconds,
        3_600_000
    );
    let OffsetProvenance::ZoneDatabase {
        zone,
        tzdb,
        era,
        fold,
    } = &later.provenance
    else {
        panic!("zone provenance");
    };
    assert_eq!(
        (zone.as_str(), tzdb.as_str(), *era, *fold),
        (
            "America/New_York",
            chrono_tz::IANA_TZDB_VERSION,
            ZoneEra::From1970,
            FoldChoice::Later
        )
    );
}

#[test]
fn a_skipped_hour_is_refused_whatever_the_fold() {
    let birth = civil("2021-03-14 02:30:00", Some("America/New_York"), None);
    for fold in [FoldChoice::Refuse, FoldChoice::Earlier, FoldChoice::Later] {
        assert!(resolve(&birth, &ZONE, fold).unwrap_err().contains("gap"));
    }
}

#[test]
fn zone_history_before_1970_is_refused_until_accepted() {
    let birth = civil("1930-06-01 12:00:00", Some("America/New_York"), None);
    assert!(
        resolve(&birth, &ZONE, FoldChoice::Refuse)
            .unwrap_err()
            .contains("1970")
    );
    let accepted = resolve(&birth, &ZONE_ACCEPTED, FoldChoice::Refuse).unwrap();
    assert!(matches!(
        accepted.provenance,
        OffsetProvenance::ZoneDatabase {
            era: ZoneEra::Before1970,
            ..
        }
    ));
    let edge = civil("1970-01-01 00:00:00", Some("Europe/London"), None);
    let instant = resolve(&edge, &ZONE, FoldChoice::Refuse).unwrap();
    assert!(matches!(
        instant.provenance,
        OffsetProvenance::ZoneDatabase {
            era: ZoneEra::From1970,
            ..
        }
    ));
    let eve = civil("1969-12-31 23:59:59", Some("Europe/London"), None);
    assert!(resolve(&eve, &ZONE, FoldChoice::Refuse).is_err());
}

#[test]
fn a_local_mean_time_row_is_named_as_such() {
    let birth = civil("1880-01-01 12:00:00", Some("America/New_York"), None);
    assert!(
        resolve(&birth, &ZONE, FoldChoice::Refuse)
            .unwrap_err()
            .contains("local mean time")
    );
    let accepted = resolve(&birth, &ZONE_ACCEPTED, FoldChoice::Refuse).unwrap();
    assert!(matches!(
        accepted.provenance,
        OffsetProvenance::ZoneDatabase {
            era: ZoneEra::LocalMeanTimeRow,
            ..
        }
    ));
    // tzdb's New York local mean time is -4:56:02.
    assert_eq!(accepted.offset_seconds, -17_762);
}

#[test]
fn the_zone_database_needs_a_known_zone() {
    assert!(
        resolve(
            &civil("2000-01-01 12:00:00", None, None),
            &ZONE,
            FoldChoice::Refuse
        )
        .is_err()
    );
    assert!(
        resolve(
            &civil("2000-01-01 12:00:00", Some("Mars/Olympus"), None),
            &ZONE,
            FoldChoice::Refuse
        )
        .is_err()
    );
}

#[test]
fn the_chart_range_runs_from_1885_through_2098_by_utc_label() {
    let at = |text: &str| {
        resolve(
            &civil(text, None, None),
            &explicit(0, "UTC"),
            FoldChoice::Refuse,
        )
        .unwrap()
        .in_chart_range()
    };
    assert!(at("1885-01-01 00:00:00"));
    assert!(!at("1884-12-31 23:59:59"));
    assert!(at("2098-12-31 23:59:59"));
    assert!(!at("2099-01-01 00:00:00"));
    let first = resolve(
        &civil("1885-01-01 00:00:00", None, None),
        &explicit(0, "UTC"),
        FoldChoice::Refuse,
    )
    .unwrap();
    assert_eq!(first.unix_milliseconds, FIRST_CHART_UNIX_MILLISECONDS);
    let end = resolve(
        &civil("2099-01-01 00:00:00", None, None),
        &explicit(0, "UTC"),
        FoldChoice::Refuse,
    )
    .unwrap();
    assert_eq!(end.unix_milliseconds, END_CHART_UNIX_MILLISECONDS);
}

#[test]
fn a_relabel_changes_only_the_zone_database_label() {
    let birth = civil("2000-01-01 12:00:00", Some("UTC"), None);
    let instant = resolve(&birth, &ZONE, FoldChoice::Refuse).unwrap();
    let relabelled = instant.relabelled("2099z");
    assert_eq!(relabelled.tzdb(), Some("2099z"));
    assert_eq!(relabelled.relabelled(chrono_tz::IANA_TZDB_VERSION), instant);
    let explicit = resolve(&birth, &explicit(0, "UTC"), FoldChoice::Refuse).unwrap();
    assert_eq!(explicit.relabelled("2099z"), explicit);
}

#[test]
fn bases_round_trip_with_their_tags() {
    for basis in [
        ZONE,
        ZONE_ACCEPTED,
        explicit(-12_600, "St. John's"),
        CivilTimeBasis::LocalMeanTime {},
    ] {
        let text = serde_json::to_string(&basis).unwrap();
        assert_eq!(
            serde_json::from_str::<CivilTimeBasis>(&text).unwrap(),
            basis
        );
    }
    assert_eq!(
        serde_json::to_string(&CivilTimeBasis::LocalMeanTime {}).unwrap(),
        r#"{"kind":"local_mean_time"}"#
    );
    assert!(
        serde_json::from_str::<CivilTimeBasis>(r#"{"kind":"local_mean_time","extra":1}"#).is_err()
    );
}

#[test]
fn a_remembered_basis_is_checked_like_the_form() {
    let mut record = RememberedBasis {
        schema: CIVIL_TIME_BASIS_FACET.into(),
        birth_revision: "0123456789abcdef".into(),
        basis: explicit(3600, "birth record"),
        fold: FoldChoice::Refuse,
        saved_at_ms: 1,
    };
    record.validate().unwrap();
    assert_eq!(
        RememberedBasis::address(&record.birth_revision),
        "cleromancy://civil-time-basis/0123456789abcdef"
    );
    record.basis = explicit(3600, "");
    assert!(record.validate().is_err());
    record.basis = CivilTimeBasis::LocalMeanTime {};
    record.birth_revision = "a/b".into();
    assert!(record.validate().is_err());
}
