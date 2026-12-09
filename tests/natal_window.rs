// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Readings over the window an unknown or approximate birth time allows
//! (astrology gaps plan, P3): civil days of 23, 24, 25 and 50 hours, sign
//! changes checked against the ephemeris, both approximate-time settings,
//! a skipped date, the range edge and tamper refusal.

use cleromancy::ZodiacSign;
use cleromancy::chart::ChartOutcome;
use cleromancy::chart::window::WindowChart;
use cleromancy::chart_settings::{ApproximateTime, modern_western};
use cleromancy::civil_time::window::WindowBasis;
use cleromancy::natal::FoldChoice;
use cleromancy::natal_v2::NatalReadingV2;
use dramatis::birth::*;
use turquet::apparent::ApparentBody;
use turquet::longitude::{BodyLongitude, LongitudeSource};
use turquet::provider::ANALYTICAL_EPHEMERIS;

#[path = "common/natal_v2_fixture.rs"]
mod fixture;
use fixture::*;

const HOUR: i64 = 3_600_000;

fn window(reading: &NatalReadingV2) -> &WindowChart {
    match &reading.chart.outcome {
        ChartOutcome::Window(window) => window,
        other => panic!("expected a window, got {other:?}"),
    }
}

fn unknown_in(date: (i32, u8, u8), zone: &str) -> NatalReadingV2 {
    seal(
        birth(date, BirthTime::Unknown, zone, Some(NEW_YORK)),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap()
}

fn moon_sign_at(unix_milliseconds: i64) -> ZodiacSign {
    let tt = turquet::timescale::scales_at(unix_milliseconds, None)
        .unwrap()
        .tt();
    let longitude = BodyLongitude::new(&ANALYTICAL_EPHEMERIS, ApparentBody::Moon)
        .longitude(tt)
        .unwrap()
        .degrees();
    let index = (longitude / 30.0).floor() as usize % 12;
    [
        ZodiacSign::Aries,
        ZodiacSign::Taurus,
        ZodiacSign::Gemini,
        ZodiacSign::Cancer,
        ZodiacSign::Leo,
        ZodiacSign::Virgo,
        ZodiacSign::Libra,
        ZodiacSign::Scorpio,
        ZodiacSign::Sagittarius,
        ZodiacSign::Capricorn,
        ZodiacSign::Aquarius,
        ZodiacSign::Pisces,
    ][index]
}

#[test]
fn an_unknown_time_spans_its_civil_day_and_brackets_each_sign_change() {
    let mut moon_changes = 0;
    for day in 1..=4 {
        let reading = unknown_in((2000, 1, day), "UTC");
        let chart = window(&reading);
        assert_eq!(chart.window.basis, WindowBasis::CivilDay {});
        assert_eq!(chart.window.duration_milliseconds(), 24 * HOUR);
        assert_eq!(chart.points.len(), 11, "the ten bodies and Chiron");
        assert!(chart.unavailable.iter().any(|item| item == "houses"));
        assert!(reading.aspects.is_none());
        for point in &chart.points {
            let Some(first) = point.sign_changes.first() else {
                assert_eq!(point.at_start.sign, point.at_end.sign, "{}", point.id);
                assert_eq!(point.certain_sign(), Some(point.at_start.sign));
                continue;
            };
            assert_eq!(first.from, point.at_start.sign, "{}", point.id);
            assert_eq!(point.sign_changes.last().unwrap().to, point.at_end.sign);
            assert!(point.certain_sign().is_none());
            for change in &point.sign_changes {
                let width = change.latest_unix_milliseconds - change.earliest_unix_milliseconds;
                assert!((0..=1_002).contains(&width), "{}: {width} ms", point.id);
                assert!(change.earliest_unix_milliseconds >= chart.window.start.unix_milliseconds);
                assert!(change.latest_unix_milliseconds <= chart.window.end.unix_milliseconds);
            }
            if point.id == "moon" {
                moon_changes += 1;
                let change = first;
                assert_eq!(moon_sign_at(change.earliest_unix_milliseconds), change.from);
                assert_eq!(moon_sign_at(change.latest_unix_milliseconds), change.to);
            }
        }
        let sun = chart.points.iter().find(|p| p.id == "sun").unwrap();
        assert_eq!(sun.certain_sign(), Some(ZodiacSign::Capricorn));
        // Prompts speak only of signs that hold all day.
        for prompt in &reading.prompts.prompts {
            let body = prompt.key.trim_start_matches("astrology-prompt:");
            if let Some(point) = chart.points.iter().find(|p| p.id == body) {
                assert!(point.certain_sign().is_some(), "{body}");
            }
        }
        reopen(&reading);
    }
    // The Moon spends about two and a half days in a sign.
    assert!(moon_changes >= 1);
}

#[test]
fn daylight_saving_days_run_twenty_three_and_twenty_five_hours() {
    for (date, hours) in [((2024, 3, 10), 23), ((2024, 11, 3), 25), ((2024, 6, 1), 24)] {
        let reading = unknown_in(date, "America/New_York");
        let chart = window(&reading);
        assert_eq!(
            chart.window.duration_milliseconds(),
            hours * HOUR,
            "{date:?}"
        );
        // Hourly from the start, plus the end.
        let aspects = reading.window_aspects.as_ref().unwrap();
        assert_eq!(i64::from(aspects.samples), hours + 1, "{date:?}");
        reopen(&reading);
    }
}

/// Over a day the Moon moves about 13 degrees, so its aspects can hold for
/// part of the window; the slow outer pairs hold throughout or not at all.
#[test]
fn window_aspects_hold_throughout_or_in_part() {
    use cleromancy::aspects_v2::window::AspectHold;
    let reading = unknown_in((2024, 6, 1), "America/New_York");
    let aspects = reading.window_aspects.as_ref().unwrap();
    assert!(aspects.hits.iter().any(|h| h.holds == AspectHold::Whole));
    for hit in &aspects.hits {
        assert!(hit.least_deviation_microdegrees <= hit.greatest_deviation_microdegrees);
        assert!(hit.greatest_deviation_microdegrees <= hit.allowed_microdegrees);
        let outer = ["jupiter", "saturn", "uranus", "neptune", "pluto"];
        if outer.contains(&hit.first.as_str()) && outer.contains(&hit.second.as_str()) {
            assert_eq!(hit.holds, AspectHold::Whole, "{hit:?}");
        }
    }
    let mut forged = serde_json::to_value(&reading).unwrap();
    forged["window_aspects"]["hits"][0]["greatest_deviation_microdegrees"] = serde_json::json!(0);
    let forged: NatalReadingV2 = serde_json::from_value(forged).unwrap();
    assert!(forged.validate().is_err());
}

#[test]
fn no_zone_spans_the_date_at_every_offset_in_use() {
    let reading = seal(
        birth_in((2000, 1, 2), BirthTime::Unknown, None, None),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap();
    let chart = window(&reading);
    assert_eq!(chart.window.basis, WindowBasis::CivilDayAnyZone {});
    assert_eq!(chart.window.duration_milliseconds(), 50 * HOUR);
    assert_eq!(chart.window.start.utc, "2000-01-01T10:00:00+00:00");
    assert_eq!(chart.window.end.utc, "2000-01-03T12:00:00+00:00");
    reopen(&reading);
    // Near the range edge the widened day falls outside it.
    let edge = seal(
        birth_in((1885, 1, 1), BirthTime::Unknown, None, None),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap();
    let ChartOutcome::Unavailable { reason } = &edge.chart.outcome else {
        panic!("1885-01-01 at UTC+14 starts in 1884");
    };
    assert!(reason.contains("not wholly inside"), "{reason}");
    reopen(&edge);
}

#[test]
fn an_approximate_time_reads_its_window_and_the_stated_time_only_when_asked() {
    let approximate = BirthTime::Approximate {
        hour: 14,
        minute: 0,
        second: 0,
        uncertainty_seconds: 7_200,
    };
    let facts = birth(
        (2000, 6, 15),
        approximate,
        "America/New_York",
        Some(NEW_YORK),
    );
    let window_only = seal(
        facts.clone(),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap();
    let chart = window(&window_only);
    assert_eq!(
        chart.window.basis,
        WindowBasis::Approximate {
            uncertainty_seconds: 7_200
        }
    );
    assert_eq!(chart.window.duration_milliseconds(), 4 * HOUR);
    assert_eq!(chart.window.start.utc, "2000-06-15T16:00:00+00:00");
    assert!(chart.stated.is_none());
    reopen(&window_only);
    let mut settings = modern_western();
    settings.approximate_time = ApproximateTime::StatedTimeWithWindow;
    let with_stated = seal(facts, ZONE_FROM_1970, FoldChoice::Refuse, settings).unwrap();
    let chart = window(&with_stated);
    let stated = chart.stated.as_ref().expect("the stated time is read");
    assert_eq!(stated.chart.instant.utc, "2000-06-15T18:00:00+00:00");
    assert_eq!(stated.chart.points.len(), 11);
    let (start, end) = (
        stated.angles_at_start.expect("angles at the start"),
        stated.angles_at_end.expect("angles at the end"),
    );
    assert_ne!(start.ascendant_microdegrees, end.ascendant_microdegrees);
    reopen(&with_stated);
    // The default setting leaves the record's settings bytes as they were.
    let text = serde_json::to_string(&window_only.settings).unwrap();
    assert!(!text.contains("approximate_time"));
}

#[test]
fn a_date_the_zone_skipped_is_unavailable_and_the_day_before_ends_after_the_gap() {
    let skipped = unknown_in((2011, 12, 30), "Pacific/Apia");
    let ChartOutcome::Unavailable { reason } = &skipped.chart.outcome else {
        panic!("Samoa skipped 2011-12-30");
    };
    assert!(reason.contains("does not exist"), "{reason}");
    reopen(&skipped);
    let before = unknown_in((2011, 12, 29), "Pacific/Apia");
    assert_eq!(window(&before).window.duration_milliseconds(), 24 * HOUR);
    reopen(&before);
}

#[test]
fn a_changed_sign_change_is_refused() {
    let reading = unknown_in((2000, 1, 1), "UTC");
    let mut changed = reading.clone();
    let ChartOutcome::Window(chart) = &mut changed.chart.outcome else {
        unreachable!()
    };
    chart.points[0].at_end.longitude_microdegrees += 1;
    assert!(reidentified(changed).validate().is_err());
}
