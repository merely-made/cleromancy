// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Solar and lunar returns (astrology gaps plan, P12): the body back on its
//! recomputed natal degree, the three search directions, a natal Sun just
//! short of 0 Aries, a 29 February birth, the precession correction, a
//! return on either side of 1972, the 2098 edge, a polar place, a reading
//! without a birth time, and storage against the natal reading.

use chrono::{TimeZone, Utc};
use cleromancy::CleromancyHost;
use cleromancy::chart::ChartOutcome;
use cleromancy::chart_settings::modern_western;
use cleromancy::natal::FoldChoice;
use cleromancy::natal_v2::NatalReadingV2;
use cleromancy::timing::NatalReference;
use cleromancy::timing::returns::{
    ReturnBody, ReturnOutcome, ReturnPlace, ReturnReading, ReturnSearch, ReturnSettings,
    ReturnTarget,
};
use cleromancy::timing::transits::TransitPlace;
use dramatis::birth::BirthTime;
use muniment::MemoryBackend;
use turquet::apparent::ApparentBody;
use turquet::longitude::{BodyLongitude, LongitudeSource};
use turquet::provider::ANALYTICAL_EPHEMERIS;
use turquet::timescale;

#[path = "common/natal_v2_fixture.rs"]
mod fixture;
use fixture::*;

const NONCE: &str = "0123456789abcdef0123456789abcdef";
const HOUR: i64 = 3_600_000;
const DAY: i64 = 24 * HOUR;

fn ms(y: i32, mo: u32, d: u32) -> i64 {
    Utc.with_ymd_and_hms(y, mo, d, 0, 0, 0)
        .unwrap()
        .timestamp_millis()
}

fn natal_at(date: (i32, u8, u8), time: BirthTime, basis_pre_1970: bool) -> NatalReadingV2 {
    seal(
        birth(date, time, "America/New_York", Some(NEW_YORK)),
        if basis_pre_1970 {
            ZONE_ACCEPTED
        } else {
            ZONE_FROM_1970
        },
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap()
}

fn noon(date: (i32, u8, u8)) -> NatalReadingV2 {
    natal_at(date, known(12, 0, 0), false)
}

fn settings(body: ReturnBody) -> ReturnSettings {
    ReturnSettings::new(body, &modern_western())
}

fn sealed(natal: &NatalReadingV2, settings: ReturnSettings, around: i64) -> ReturnReading {
    ReturnReading::seal(
        NatalReference::of_v2(natal).unwrap(),
        settings,
        around,
        1,
        NONCE.into(),
    )
    .unwrap()
}

fn longitude(body: ApparentBody, unix_milliseconds: i64) -> f64 {
    let tt = timescale::scales_at(unix_milliseconds, None).unwrap().tt();
    BodyLongitude::new(&ANALYTICAL_EPHEMERIS, body)
        .longitude(tt)
        .unwrap()
        .degrees()
}

fn folded(a: f64, b: f64) -> f64 {
    (a - b + 180.0).rem_euclid(360.0) - 180.0
}

/// The return instant, after checking the body sits on the sought degree.
fn found_at(reading: &ReturnReading, body: ApparentBody) -> i64 {
    let ReturnOutcome::Found {
        natal_longitude_microdegrees,
        precession_microdegrees,
        earliest_unix_milliseconds,
        latest_unix_milliseconds,
        return_unix_milliseconds,
        uncertainty,
        chart,
        ..
    } = &reading.facts.outcome
    else {
        panic!("{:?}", reading.facts.outcome)
    };
    let sought = f64::from(*natal_longitude_microdegrees) / 1e6
        + precession_microdegrees.map_or(0.0, |p| p as f64 / 1e6);
    let off = folded(longitude(body, *return_unix_milliseconds), sought);
    // Half the final interval at the body's fastest, plus the microdegree
    // rounding of the stored degrees.
    let fastest = if body == ApparentBody::Moon {
        15.5
    } else {
        1.1
    };
    let half = (latest_unix_milliseconds - earliest_unix_milliseconds) as f64 / 2.0;
    assert!(off.abs() < fastest * half / DAY as f64 + 2e-6, "{off}");
    assert!(latest_unix_milliseconds - earliest_unix_milliseconds <= 2_000);
    assert!(uncertainty.model_seconds > 0);
    assert!(matches!(chart.outcome, ChartOutcome::Exact(_)));
    *return_unix_milliseconds
}

#[test]
fn the_sun_and_moon_come_back_to_their_natal_degrees() {
    let natal = noon((1995, 3, 1));
    let solar = sealed(&natal, settings(ReturnBody::Sun), ms(2025, 1, 1));
    let at = found_at(&solar, ApparentBody::Sun);
    assert!((ms(2025, 2, 27)..ms(2025, 3, 3)).contains(&at), "{at}");
    let ReturnOutcome::Found {
        natal_longitude_microdegrees,
        uncertainty,
        ..
    } = &solar.facts.outcome
    else {
        unreachable!()
    };
    // The full-precision natal degree, not the stored one, within rounding.
    let stored = NatalReference::of_v2(&natal)
        .unwrap()
        .points
        .iter()
        .find(|p| p.id == "sun")
        .unwrap()
        .longitude_microdegrees;
    assert!(natal_longitude_microdegrees.abs_diff(stored) <= 1);
    // 3 millidegrees at about a degree a day.
    assert!(
        (200..320).contains(&uncertainty.model_seconds),
        "{}",
        uncertainty.model_seconds
    );

    let lunar = sealed(&natal, settings(ReturnBody::Moon), ms(2025, 1, 1));
    let at = found_at(&lunar, ApparentBody::Moon);
    assert!((ms(2025, 1, 1)..ms(2025, 1, 29)).contains(&at), "{at}");
}

#[test]
fn next_previous_and_nearest_pick_the_right_return() {
    let natal = noon((1995, 3, 1));
    let mut previous = settings(ReturnBody::Sun);
    previous.search = ReturnSearch::PreviousBefore;
    let mut nearest = settings(ReturnBody::Sun);
    nearest.search = ReturnSearch::Nearest;
    let next = found_at(
        &sealed(&natal, settings(ReturnBody::Sun), ms(2025, 1, 1)),
        ApparentBody::Sun,
    );
    let before = found_at(&sealed(&natal, previous, ms(2025, 6, 1)), ApparentBody::Sun);
    let near = found_at(&sealed(&natal, nearest, ms(2025, 4, 1)), ApparentBody::Sun);
    assert_eq!(next, before);
    assert_eq!(next, near);
}

#[test]
fn a_natal_sun_just_short_of_aries_and_a_leap_day_birth_return() {
    // 2000-03-20 02:30 EST: the Sun five minutes short of the equinox.
    let wrap = natal_at((2000, 3, 20), known(2, 30, 0), false);
    let reading = sealed(&wrap, settings(ReturnBody::Sun), ms(2025, 1, 1));
    let ReturnOutcome::Found {
        natal_longitude_microdegrees,
        ..
    } = &reading.facts.outcome
    else {
        panic!("{:?}", reading.facts.outcome)
    };
    assert!(*natal_longitude_microdegrees > 359_990_000);
    let at = found_at(&reading, ApparentBody::Sun);
    assert!((ms(2025, 3, 19)..ms(2025, 3, 22)).contains(&at));

    let leap = noon((1996, 2, 29));
    let at = found_at(
        &sealed(&leap, settings(ReturnBody::Sun), ms(2025, 1, 1)),
        ApparentBody::Sun,
    );
    assert!((ms(2025, 2, 27)..ms(2025, 3, 3)).contains(&at), "{at}");
}

#[test]
fn a_precession_corrected_return_lags_by_the_precession_since_birth() {
    let natal = noon((1995, 3, 1));
    let tropical = sealed(&natal, settings(ReturnBody::Sun), ms(2025, 1, 1));
    let mut corrected = settings(ReturnBody::Sun);
    corrected.target = ReturnTarget::PrecessionCorrected;
    let sidereal = sealed(&natal, corrected, ms(2025, 1, 1));
    let lag_days = (found_at(&sidereal, ApparentBody::Sun) - found_at(&tropical, ApparentBody::Sun))
        as f64
        / DAY as f64;
    let ReturnOutcome::Found {
        precession_microdegrees: Some(precession),
        ..
    } = sidereal.facts.outcome
    else {
        panic!()
    };
    // About 50.3 arcseconds a year for 30 years.
    let degrees = precession as f64 / 1e6;
    assert!((0.41..0.43).contains(&degrees), "{degrees}");
    // The Sun near 10 degrees Pisces moves about 1.0 degree a day.
    let speed = degrees / lag_days;
    assert!((0.99..1.01).contains(&speed), "{speed}");
}

#[test]
fn returns_on_either_side_of_1972_name_their_time_scale() {
    let natal = natal_at((1940, 1, 10), known(12, 0, 0), true);
    let scale = |around| {
        let reading = sealed(&natal, settings(ReturnBody::Sun), around);
        found_at(&reading, ApparentBody::Sun);
        let ReturnOutcome::Found { time_scale, .. } = reading.facts.outcome else {
            unreachable!()
        };
        time_scale
    };
    assert!(scale(ms(1971, 1, 1)).contains("delta-T"));
    assert!(scale(ms(1972, 1, 1)).contains("leap seconds"));
}

#[test]
fn the_2098_edge_a_polar_place_and_the_settings_limits() {
    let natal = noon((1995, 3, 1));
    let edge = sealed(&natal, settings(ReturnBody::Sun), ms(2098, 6, 1));
    let ReturnOutcome::Unavailable { reason } = &edge.facts.outcome else {
        panic!("{:?}", edge.facts.outcome)
    };
    assert!(reason.contains("2098"), "{reason}");

    let mut polar = settings(ReturnBody::Sun);
    polar.place = ReturnPlace::Other {
        place: TransitPlace {
            label: "Longyearbyen".into(),
            latitude_microdegrees: 78_223_000,
            longitude_microdegrees: 15_646_000,
        },
    };
    found_at(&sealed(&natal, polar, ms(2025, 1, 1)), ApparentBody::Sun);

    let mut loose = settings(ReturnBody::Sun);
    loose.tolerance_seconds = 0;
    let reference = NatalReference::of_v2(&natal).unwrap();
    assert!(
        ReturnReading::seal(reference.clone(), loose, ms(2025, 1, 1), 1, NONCE.into()).is_err()
    );
    let early = ReturnReading::seal(
        reference,
        settings(ReturnBody::Sun),
        ms(1880, 1, 1),
        1,
        NONCE.into(),
    );
    assert!(early.is_err());
}

#[test]
fn without_a_birth_time_a_solar_return_spans_a_day_and_a_lunar_one_is_unavailable() {
    let natal = natal_at((1995, 3, 1), BirthTime::Unknown, false);
    let solar = sealed(&natal, settings(ReturnBody::Sun), ms(2025, 1, 1));
    let ReturnOutcome::Interval {
        earliest_unix_milliseconds,
        latest_unix_milliseconds,
        ..
    } = solar.facts.outcome
    else {
        panic!("{:?}", solar.facts.outcome)
    };
    let hours = (latest_unix_milliseconds - earliest_unix_milliseconds) / HOUR;
    assert!((22..=26).contains(&hours), "{hours}");
    assert!((ms(2025, 2, 27)..ms(2025, 3, 3)).contains(&earliest_unix_milliseconds));

    // Corrected for precession the span moves about ten hours later.
    let mut corrected = settings(ReturnBody::Sun);
    corrected.target = ReturnTarget::PrecessionCorrected;
    let later = sealed(&natal, corrected, ms(2025, 1, 1));
    let ReturnOutcome::Interval {
        earliest_unix_milliseconds: shifted,
        ..
    } = later.facts.outcome
    else {
        panic!("{:?}", later.facts.outcome)
    };
    let hours = (shifted - earliest_unix_milliseconds) / HOUR;
    assert!((9..=11).contains(&hours), "{hours}");

    let lunar = sealed(&natal, settings(ReturnBody::Moon), ms(2025, 1, 1));
    let ReturnOutcome::Unavailable { reason } = &lunar.facts.outcome else {
        panic!("{:?}", lunar.facts.outcome)
    };
    assert!(reason.contains("Moon"), "{reason}");

    // Transits and progressions still need a birth time.
    let transit = cleromancy::timing::transits::TransitReading::seal(
        NatalReference::of_v2(&natal).unwrap(),
        cleromancy::timing::transits::TransitSettings::default(),
        cleromancy::timing::transits::TransitForm::Search {
            start_unix_milliseconds: ms(2025, 1, 1),
            end_unix_milliseconds: ms(2025, 1, 5),
        },
        1,
        NONCE.into(),
    );
    assert!(transit.unwrap_err().contains("exact or stated time"));
}

#[test]
fn stored_returns_need_their_natal_reading_and_refuse_forged_times() {
    let natal = noon((1995, 3, 1));
    let reading = sealed(&natal, settings(ReturnBody::Sun), ms(2025, 1, 1));
    let mut host = CleromancyHost::empty(MemoryBackend::new());
    assert!(host.insert_timing(&reading).is_err());
    host.insert_natal_v2(&natal).unwrap();
    host.insert_timing(&reading).unwrap();
    assert_eq!(
        host.timing_readings::<ReturnReading>().unwrap(),
        vec![reading.clone()]
    );
    assert_eq!(host.timing_catalog().unwrap().returns.len(), 1);

    let mut value = serde_json::to_value(&reading).unwrap();
    let at = &mut value["facts"]["outcome"]["return_unix_milliseconds"];
    *at = serde_json::json!(at.as_i64().unwrap() + 60_000);
    value.as_object_mut().unwrap().remove("id");
    value["id"] = serde_json::json!(cleromancy_draw::canonical_digest(&value));
    let forged: ReturnReading = serde_json::from_value(value).unwrap();
    assert!(forged.validate().unwrap_err().contains("differ"));
}
