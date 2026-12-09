// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Progressions and solar arc (astrology gaps plan, P11): the age arithmetic
//! at exact birthdays under both year lengths, a birth shortly before a
//! Mercury station, both angle methods against the textbook formulas, a
//! solar arc of zero at birth, and storage against the natal reading.

use chrono::{TimeZone, Utc};
use cleromancy::chart_settings::modern_western;
use cleromancy::natal::FoldChoice;
use cleromancy::timing::progressions::{
    NAIBOD_DEGREES_PER_YEAR, ProgressedAngles, ProgressionMethod, ProgressionReading,
    ProgressionSettings, SolarArcKind, YearLength,
};
use cleromancy::timing::{NatalAngles, NatalBirth, NatalPoint, NatalReference};
use turquet::timescale;

#[path = "common/natal_v2_fixture.rs"]
mod fixture;
use fixture::*;

const NONCE: &str = "0123456789abcdef0123456789abcdef";

fn ms(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> i64 {
    Utc.with_ymd_and_hms(y, mo, d, h, mi, 0)
        .unwrap()
        .timestamp_millis()
}

/// The Unix millisecond `days` of TT after `from`.
fn after_tt(from: i64, days: f64) -> i64 {
    let start = timescale::scales_at(from, None).unwrap().tt();
    let target = turquet::foundation::JulianDate::from_julian_day(start.day() + days).unwrap();
    cleromancy::chart::unix_from_tt(target, start, from, false).unwrap()
}

fn synthetic(birth: i64, latitude: i32) -> NatalReference {
    NatalReference {
        facet: "cleromancy.natal-reading/v2".into(),
        id: "b".repeat(64),
        persona: "acting-persona".into(),
        subject_label: "Synthetic subject".into(),
        points: vec![NatalPoint {
            id: "sun".into(),
            longitude_microdegrees: 0,
            declination_microdegrees: Some(0),
        }],
        birth: Some(NatalBirth {
            unix_milliseconds: birth,
            latitude_microdegrees: Some(latitude),
            longitude_microdegrees: Some(0),
            approximate: false,
        }),
        angles: Some(NatalAngles {
            ascendant_microdegrees: 90_000_000,
            midheaven_microdegrees: 0,
            cusps_microdegrees: None,
        }),
        window: None,
    }
}

fn settings(method: ProgressionMethod) -> ProgressionSettings {
    ProgressionSettings {
        method,
        ..ProgressionSettings::secondary(&modern_western())
    }
}

fn seal(natal: NatalReference, settings: ProgressionSettings, target: i64) -> ProgressionReading {
    ProgressionReading::seal(natal, settings, target, 1, NONCE.into()).unwrap()
}

#[test]
fn exact_birthdays_are_whole_years_under_both_lengths() {
    let birth = ms(1990, 6, 15, 12, 0);
    for (year, days) in [
        (YearLength::Tropical, 365.242_19),
        (YearLength::Julian, 365.25),
    ] {
        let target = after_tt(birth, 30.0 * days);
        let reading = seal(
            synthetic(birth, 0),
            ProgressionSettings {
                year,
                ..settings(ProgressionMethod::SecondaryDayForYear)
            },
            target,
        );
        assert!(
            (reading.facts.age_microyears - 30_000_000).abs() <= 1,
            "{year:?}: {}",
            reading.facts.age_microyears
        );
        let progressed = reading.facts.progressed_unix_milliseconds.unwrap();
        assert!((progressed - after_tt(birth, 30.0)).abs() <= 1, "{year:?}");
    }
}

#[test]
fn a_birth_before_a_mercury_station_shows_it_at_the_right_age() {
    let birth = ms(2024, 3, 15, 0, 0);
    let reading = seal(
        synthetic(birth, 0),
        settings(ProgressionMethod::SecondaryDayForYear),
        ms(2060, 1, 1, 0, 0),
    );
    let mercury: Vec<_> = reading
        .facts
        .stations
        .iter()
        .filter(|s| s.body == "mercury")
        .collect();
    assert_eq!(mercury.len(), 1, "{:?}", reading.facts.stations);
    assert_eq!(mercury[0].turns, "retrograde");
    // Mercury stationed retrograde on 2024-04-01 near 22:14 UTC.
    let published = ms(2024, 4, 1, 22, 14);
    assert!(
        (mercury[0].progressed_unix_milliseconds - published).abs() < 30 * 60_000,
        "{}",
        mercury[0].progressed_unix_milliseconds - published
    );
    let days = (mercury[0].progressed_unix_milliseconds - birth) as f64 / 86_400_000.0;
    let life = after_tt(birth, days * 365.242_19);
    assert!((mercury[0].life_unix_milliseconds - life).abs() < 60_000);
}

/// The ascendant for a right ascension of the midheaven, by the textbook
/// formula, independent of Turquet's horizon intersection.
fn ascendant(ramc: f64, obliquity: f64, latitude: f64) -> f64 {
    let (r, e, p) = (
        ramc.to_radians(),
        obliquity.to_radians(),
        latitude.to_radians(),
    );
    r.cos()
        .atan2(-(r.sin() * e.cos() + p.tan() * e.sin()))
        .to_degrees()
        .rem_euclid(360.0)
}

fn moved(reading: &ProgressionReading, id: &str) -> f64 {
    let point = reading.facts.points.iter().find(|p| p.id == id).unwrap();
    f64::from(point.longitude_microdegrees) / 1e6
}

fn close(a: f64, b: f64) -> bool {
    ((a - b + 180.0).rem_euclid(360.0) - 180.0).abs() < 2e-6
}

#[test]
fn both_angle_methods_follow_the_textbook_formulas() {
    let birth = ms(1990, 6, 15, 12, 0);
    let target = ms(2020, 6, 15, 12, 0);
    let tt = timescale::scales_at(birth, None).unwrap().tt();
    let obliquity = turquet::orientation::true_obliquity(tt)
        .into_value()
        .degrees();
    let latitude = 51.5;
    let natal = synthetic(birth, 51_500_000);

    let arc_reading = seal(
        natal.clone(),
        settings(ProgressionMethod::SecondaryDayForYear),
        target,
    );
    let arc = arc_reading.facts.arc_microdegrees as f64 / 1e6;
    assert!((arc - 29.5).abs() < 1.5, "{arc}");
    let mc = moved(&arc_reading, "progressed_midheaven");
    assert!(close(mc, arc), "{mc} vs {arc}");
    let ramc = (mc.to_radians().sin() * obliquity.to_radians().cos())
        .atan2(mc.to_radians().cos())
        .to_degrees();
    assert!(close(
        moved(&arc_reading, "progressed_ascendant"),
        ascendant(ramc, obliquity, latitude)
    ));

    let naibod = seal(
        natal,
        ProgressionSettings {
            angles: ProgressedAngles::NaibodInRightAscension,
            ..settings(ProgressionMethod::SecondaryDayForYear)
        },
        target,
    );
    let years = naibod.facts.age_microyears as f64 / 1e6;
    let ramc = NAIBOD_DEGREES_PER_YEAR * years;
    let mc = ramc
        .to_radians()
        .sin()
        .atan2(ramc.to_radians().cos() * obliquity.to_radians().cos())
        .to_degrees();
    assert!(close(moved(&naibod, "progressed_midheaven"), mc));
    assert!(close(
        moved(&naibod, "progressed_ascendant"),
        ascendant(ramc, obliquity, latitude)
    ));
}

#[test]
fn a_solar_arc_at_birth_moves_nothing() {
    let reading = seal(
        birth_reference(),
        ProgressionSettings {
            solar_arc: SolarArcKind::TrueSun,
            ..settings(ProgressionMethod::SolarArc)
        },
        ms(1995, 3, 1, 17, 0),
    );
    assert_eq!(reading.facts.arc_microdegrees, 0);
    for point in &reading.natal.points {
        assert_eq!(
            moved(&reading, &point.id),
            f64::from(point.longitude_microdegrees) / 1e6
        );
    }
    let mean = seal(
        birth_reference(),
        ProgressionSettings {
            solar_arc: SolarArcKind::NaibodMean,
            ..settings(ProgressionMethod::SolarArc)
        },
        ms(2025, 3, 1, 17, 0),
    );
    let years = mean.facts.age_microyears as f64 / 1e6;
    assert!(
        (mean.facts.arc_microdegrees as f64 / 1e6 - NAIBOD_DEGREES_PER_YEAR * years).abs() < 1e-6
    );
}

fn birth_reference() -> NatalReference {
    let reading = seal_natal();
    NatalReference::of_v2(&reading).unwrap()
}

fn seal_natal() -> cleromancy::natal_v2::NatalReadingV2 {
    fixture::seal(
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
    .unwrap()
}

#[test]
fn a_window_reading_and_an_early_target_are_refused() {
    let mut natal = birth_reference();
    let target = natal.birth.as_ref().unwrap().unix_milliseconds - 1;
    let early = ProgressionReading::seal(
        natal.clone(),
        settings(ProgressionMethod::SecondaryDayForYear),
        target,
        1,
        NONCE.into(),
    );
    assert!(early.is_err());
    natal.birth = None;
    let window = ProgressionReading::seal(
        natal,
        settings(ProgressionMethod::SecondaryDayForYear),
        ms(2020, 1, 1, 0, 0),
        1,
        NONCE.into(),
    )
    .unwrap_err();
    assert!(window.contains("birth time"), "{window}");
}

#[test]
fn stored_progressions_need_their_natal_reading() {
    let reading = seal_natal();
    let natal = NatalReference::of_v2(&reading).unwrap();
    let sealed = seal(
        natal,
        settings(ProgressionMethod::SecondaryDayForYear),
        ms(2025, 1, 1, 0, 0),
    );
    let text = serde_json::to_string(&sealed).unwrap();
    let back: ProgressionReading = serde_json::from_str(&text).unwrap();
    cleromancy::timing::TimingRecord::validate(&back).unwrap();
    let mut host = cleromancy::CleromancyHost::empty(muniment::MemoryBackend::new());
    assert!(host.insert_timing(&sealed).is_err());
    host.insert_natal_v2(&reading).unwrap();
    host.insert_timing(&sealed).unwrap();
    assert_eq!(
        host.timing_readings::<ProgressionReading>().unwrap(),
        vec![sealed.clone()]
    );
    let mut forged = sealed;
    forged.facts.arc_microdegrees += 1;
    assert!(cleromancy::timing::TimingRecord::validate(&forged).is_err());
}
