extern crate turquet;

use std::f64::consts::PI;
use turquet::compat::coords;

fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {:.16}, got {:.16}",
        expected,
        actual
    );
}

#[test]
fn east_positive_longitude_advances_local_sidereal_time() {
    let greenwich_sidereal = 1.0;
    let east_longitude = 0.25;
    let right_ascension = 0.75;

    assert_close(
        coords::hr_angl_frm_observer_long(greenwich_sidereal, east_longitude, right_ascension),
        0.5,
        1e-15,
    );
}

#[test]
fn equatorial_to_horizontal_matches_sofa_validation_vector() {
    let hour_angle = 1.1;
    let declination = 1.2;
    let latitude = 0.3;

    assert_close(
        coords::az_frm_eq(hour_angle, declination, latitude),
        5.916889243730066194 - PI,
        1e-13,
    );
    assert_close(
        coords::alt_frm_eq(hour_angle, declination, latitude),
        0.4472186304990486228,
        1e-14,
    );
}

#[test]
fn horizontal_to_equatorial_matches_sofa_validation_vector() {
    let azimuth = 5.5 - PI;
    let altitude = 1.1;
    let latitude = 0.7;

    assert_close(
        coords::hr_angl_frm_hz(azimuth, altitude, latitude),
        0.5933291115507309663,
        1e-14,
    );
    assert_close(
        coords::dec_frm_hz(azimuth, altitude, latitude),
        0.9613934761647817620,
        1e-14,
    );
}
