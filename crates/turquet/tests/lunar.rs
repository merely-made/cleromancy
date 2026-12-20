#![allow(non_snake_case)]

extern crate turquet;
use turquet::compat::*;

#[test]
fn geocent_ecl_pos() {
    let (moon_eq_point, rad_vec) = lunar::geocent_ecl_pos(2448724.5);

    assert_eq!(
        util::round_upto_digits(moon_eq_point.long.to_degrees(), 6),
        133.162655
    );
    assert_eq!(
        util::round_upto_digits(moon_eq_point.lat.to_degrees(), 6),
        -3.229126
    );
    assert_eq!(util::round_upto_digits(rad_vec, 1), 368409.7);
}

#[test]
#[allow(unused_variables)]
fn time_of_passage_through_nodes() {
    let date = time::Date {
        year: 1987,
        month: time::Month::May,
        decimal_day: 15.0,
        cal_type: time::CalType::Gregorian,
    };

    let (ascend_JD, desend_JD) = lunar::time_of_passage_through_nodes(&date);

    assert_eq!(util::round_upto_digits(ascend_JD, 5), 2446938.76803);
}

#[test]
fn liberations() {
    let day_of_month = time::DayOfMonth {
        day: 12,
        hr: 0,
        min: 0,
        sec: 0.0,
        time_zone: 0.0,
    };
    let date = time::Date {
        year: 1992,
        month: time::Month::Apr,
        decimal_day: time::decimal_day(&day_of_month),
        cal_type: time::CalType::Gregorian,
    };

    let (opt_long, opt_lat) = lunar::optical_libr(
        time::julian_day(&date),
        133.162655_f64.to_radians(),
        -3.229126_f64.to_radians(),
    );
    assert_eq!(
        util::round_upto_digits(opt_long.to_degrees(), 3),
        angle::limit_to_360(-1.206)
    );
    assert_eq!(util::round_upto_digits(opt_lat.to_degrees(), 3), 4.194);

    let (phy_long, phys_lat) = lunar::physical_libr(
        time::julian_day(&date),
        133.162655_f64.to_radians(),
        -3.229126_f64.to_radians(),
        opt_lat,
    );
    assert_eq!(util::round_upto_digits(phy_long.to_degrees(), 3), -0.025);
    assert_eq!(util::round_upto_digits(phys_lat.to_degrees(), 3), 0.006);
}

#[test]
fn phases() {
    let date_last_quarter = time::Date {
        year: 2044,
        month: time::Month::Jan,
        decimal_day: 0.0,
        cal_type: time::CalType::Gregorian,
    };
    let JD_last_quarter = lunar::time_of_phase(&date_last_quarter, &lunar::Phase::Last);
    assert_eq!(util::round_upto_digits(JD_last_quarter, 5), 2467636.49186);

    let date_new_moon = time::Date {
        year: 1977,
        month: time::Month::Feb,
        decimal_day: 0.0,
        cal_type: time::CalType::Gregorian,
    };
    let JD_new_moon = lunar::time_of_phase(&date_new_moon, &lunar::Phase::New);
    assert_eq!(util::round_upto_digits(JD_new_moon, 5), 2443192.65118);
}

#[test]
fn quarter_phase_uses_the_complete_meeus_correction() {
    let date = time::Date {
        year: 2044,
        month: time::Month::Jan,
        decimal_day: 1.0,
        cal_type: time::CalType::Gregorian,
    };
    let actual_jde_tt = lunar::time_of_phase(&date, &lunar::Phase::Last);
    let expected_jde_tt = 2467636.491863426;
    let error_seconds = (actual_jde_tt - expected_jde_tt).abs() * 86_400.0;

    assert!(
        error_seconds <= 0.1,
        "expected the independent Meeus implementation within 0.1 second, error was {:.6} seconds",
        error_seconds
    );
}

#[test]
fn quarter_phase_matches_nasa_phase_catalog() {
    let date = time::Date {
        year: 2000,
        month: time::Month::Jan,
        decimal_day: 1.0,
        cal_type: time::CalType::Gregorian,
    };
    let actual_jde_tt = lunar::time_of_phase(&date, &lunar::Phase::First);
    let nasa_jde_tt = apparent::jde_tt_frm_utc(2000, 1, 14, 13, 34, 0.0).unwrap();
    let error_seconds = (actual_jde_tt - nasa_jde_tt).abs() * 86_400.0;

    assert!(
        error_seconds <= 45.0,
        "expected the NASA phase within its minute-resolution interval, error was {:.6} seconds",
        error_seconds
    );
}

#[test]
fn phase_selection_uses_the_nearest_lunation_before_2000() {
    let date = time::Date {
        year: 1999,
        month: time::Month::Jan,
        decimal_day: 20.0,
        cal_type: time::CalType::Gregorian,
    };
    let actual_jde_tt = lunar::time_of_phase(&date, &lunar::Phase::New);
    let nasa_jde_tt = apparent::jde_tt_frm_utc(1999, 1, 17, 15, 46, 0.0).unwrap();
    let error_seconds = (actual_jde_tt - nasa_jde_tt).abs() * 86_400.0;

    assert!(
        error_seconds <= 45.0,
        "expected the nearest NASA lunation, error was {:.6} seconds",
        error_seconds
    );
}
