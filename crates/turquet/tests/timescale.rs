// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

extern crate turquet;

use turquet::compat::time::delta_t as compat_delta_t;
use turquet::foundation::{
    JulianDate, ScaleAwareEpoch, TerrestrialTime, TimeOffset, UniversalTime1,
};
use turquet::timescale::{
    END_SUPPORTED_UNIX_MILLISECONDS, FIRST_SUPPORTED_UNIX_MILLISECONDS, ScaleError,
    UNIVERSAL_TIME_DELTA_T, UTC_LEAP_ERA_START_UNIX_MILLISECONDS, UTC_LEAP_SECOND_SCALE, Ut1Basis,
    decimal_year, espenak_meeus_delta_t, scales_at,
};

fn label(year: i32, month: u8, day: u8, hour: u8, minute: u8, second: u8) -> i64 {
    ScaleAwareEpoch::from_gregorian_utc(year, month, day, hour, minute, second, 0)
        .to_unix_milliseconds()
        .round() as i64
}

fn same_bits(left: (f64, f64), right: (f64, f64)) -> bool {
    left.0.to_bits() == right.0.to_bits() && left.1.to_bits() == right.1.to_bits()
}

/// The published Espenak and Meeus expressions, in the page's power form.
fn published_delta_t(y: f64) -> f64 {
    if y < 1900.0 {
        let t = y - 1860.0;
        7.62 + 0.5737 * t - 0.251754 * t.powi(2) + 0.01680668 * t.powi(3) - 0.0004473624 * t.powi(4)
            + t.powi(5) / 233174.0
    } else if y < 1920.0 {
        let t = y - 1900.0;
        -2.79 + 1.494119 * t - 0.0598939 * t.powi(2) + 0.0061966 * t.powi(3) - 0.000197 * t.powi(4)
    } else if y < 1941.0 {
        let t = y - 1920.0;
        21.20 + 0.84493 * t - 0.076100 * t.powi(2) + 0.0020936 * t.powi(3)
    } else if y < 1961.0 {
        let t = y - 1950.0;
        29.07 + 0.407 * t - t.powi(2) / 233.0 + t.powi(3) / 2547.0
    } else {
        let t = y - 1975.0;
        45.45 + 1.067 * t - t.powi(2) / 260.0 - t.powi(3) / 718.0
    }
}

#[test]
fn labels_from_1972_take_the_existing_path_bit_for_bit() {
    let mut labels = vec![
        UTC_LEAP_ERA_START_UNIX_MILLISECONDS,
        label(1972, 6, 30, 23, 59, 59) + 999,
        label(1972, 7, 1, 0, 0, 0),
        label(2016, 12, 31, 23, 59, 59) + 999,
        label(2017, 1, 1, 0, 0, 0),
        END_SUPPORTED_UNIX_MILLISECONDS - 1,
    ];
    let mut next = UTC_LEAP_ERA_START_UNIX_MILLISECONDS;
    while next < END_SUPPORTED_UNIX_MILLISECONDS {
        labels.push(next);
        next += 13 * 86_400_000 + 1_234_567;
    }
    let observed = TimeOffset::from_seconds(0.3).unwrap();
    for &milliseconds in &labels {
        let epoch = ScaleAwareEpoch::from_unix_milliseconds(milliseconds as f64);
        let tt = JulianDate::<TerrestrialTime>::from_epoch(epoch);
        let zero = TimeOffset::from_seconds(0.0).unwrap();
        let scales = scales_at(milliseconds, None).unwrap();
        assert!(same_bits(scales.tt().parts(), tt.parts()));
        assert!(same_bits(
            scales.ut1().parts(),
            JulianDate::<UniversalTime1>::from_utc_epoch(epoch, zero).parts()
        ));
        assert_eq!(scales.model(), UTC_LEAP_SECOND_SCALE);
        assert_eq!(scales.ut1_basis(), Ut1Basis::TakenAsUtc);
        let with_offset = scales_at(milliseconds, Some(observed)).unwrap();
        assert!(same_bits(with_offset.tt().parts(), tt.parts()));
        assert!(same_bits(
            with_offset.ut1().parts(),
            JulianDate::<UniversalTime1>::from_utc_epoch(epoch, observed).parts()
        ));
        assert_eq!(with_offset.ut1_basis(), Ut1Basis::Observed(observed));
    }
    let first = scales_at(UTC_LEAP_ERA_START_UNIX_MILLISECONDS, None).unwrap();
    assert_eq!(first.tt_minus_ut().seconds(), 42.184);
    let late = scales_at(label(2024, 4, 8, 18, 0, 0), None).unwrap();
    assert_eq!(late.tt_minus_ut().seconds(), 69.184);
}

#[test]
fn labels_before_1972_add_delta_t_to_civil_universal_time() {
    let milliseconds = label(1950, 6, 15, 12, 0, 0);
    let scales = scales_at(milliseconds, None).unwrap();
    assert_eq!(scales.model(), UNIVERSAL_TIME_DELTA_T);
    assert_eq!(scales.ut1_basis(), Ut1Basis::CivilUniversalTime);
    let label_day = 2_440_587.5 + milliseconds as f64 / 86_400_000.0;
    assert!((scales.ut1().day() - label_day).abs() < 1e-9);
    let delta_t = scales.tt_minus_ut().seconds();
    assert!((delta_t - published_delta_t(decimal_year(milliseconds))).abs() < 1e-9);
    assert!((29.0..29.5).contains(&delta_t), "1950 delta-T {}", delta_t);
    let elapsed = (scales.tt().day() - scales.ut1().day()) * 86_400.0;
    assert!((elapsed - delta_t).abs() < 1e-4);
    assert_eq!(
        scales_at(milliseconds, Some(TimeOffset::from_seconds(0.1).unwrap())),
        Err(ScaleError::ObservedOffsetBeforeUtc)
    );
}

#[test]
fn the_1972_seam_moves_tt_by_less_than_a_second() {
    let after = scales_at(UTC_LEAP_ERA_START_UNIX_MILLISECONDS, None).unwrap();
    let before = scales_at(UTC_LEAP_ERA_START_UNIX_MILLISECONDS - 1, None).unwrap();
    let jump = (after.tt().day() - before.tt().day()) * 86_400.0 - 0.001;
    eprintln!("TT jump across 1972-01-01: {:+.4} s", jump);
    assert!(jump.abs() < 1.0);
}

#[test]
fn every_civil_instant_from_1885_through_2099_is_accepted() {
    let first = scales_at(FIRST_SUPPORTED_UNIX_MILLISECONDS, None).unwrap();
    assert_eq!(
        FIRST_SUPPORTED_UNIX_MILLISECONDS,
        label(1885, 1, 1, 0, 0, 0)
    );
    assert!(first.tt_minus_ut().seconds() < 0.0);
    assert!(scales_at(END_SUPPORTED_UNIX_MILLISECONDS - 1, None).is_ok());
    assert_eq!(END_SUPPORTED_UNIX_MILLISECONDS, label(2100, 1, 1, 0, 0, 0));
    for &outside in &[
        FIRST_SUPPORTED_UNIX_MILLISECONDS - 1,
        END_SUPPORTED_UNIX_MILLISECONDS,
    ] {
        assert_eq!(
            scales_at(outside, None),
            Err(ScaleError::OutsideSupportedRange {
                unix_milliseconds: outside
            })
        );
    }
}

#[test]
fn delta_t_follows_the_published_polynomials() {
    let samples = [
        1885.0, 1890.3, 1899.99, 1900.0, 1910.5, 1919.99, 1920.0, 1930.7, 1940.99, 1941.0, 1950.2,
        1960.99, 1961.0, 1971.99,
    ];
    for &year in &samples {
        let ours = espenak_meeus_delta_t(year).unwrap().seconds();
        let published = published_delta_t(year);
        assert!(
            (ours - published).abs() < 1e-9 * published.abs().max(1.0),
            "{}: {} against {}",
            year,
            ours,
            published
        );
    }
    for &boundary in &[1900.0, 1920.0, 1941.0, 1961.0] {
        let below = espenak_meeus_delta_t(boundary - 1e-9).unwrap().seconds();
        let above = espenak_meeus_delta_t(boundary).unwrap().seconds();
        assert!((above - below).abs() < 0.1, "jump at {}", boundary);
    }
    for year in 1920..1986 {
        for month in 1..13u8 {
            let middle = year as f64 + (month as f64 - 0.5) / 12.0;
            let ours = espenak_meeus_delta_t(middle).unwrap().seconds();
            assert_eq!(ours.to_bits(), compat_delta_t(year, month).to_bits());
        }
    }
    assert_eq!(espenak_meeus_delta_t(1859.999), None);
    assert_eq!(espenak_meeus_delta_t(1986.0), None);
}

#[test]
fn decimal_years_count_the_elapsed_part_of_each_gregorian_year() {
    assert_eq!(decimal_year(0), 1970.0);
    assert_eq!(decimal_year(label(1885, 1, 1, 0, 0, 0)), 1885.0);
    let leap_middle = decimal_year(label(1972, 7, 2, 0, 0, 0));
    assert!((leap_middle - (1972.0 + 183.0 / 366.0)).abs() < 1e-12);
    let common_middle = decimal_year(label(1900, 7, 2, 12, 0, 0));
    assert!((common_middle - (1900.0 + 182.5 / 365.0)).abs() < 1e-12);
    assert!(decimal_year(label(1899, 12, 31, 23, 59, 59)) < 1900.0);
}
