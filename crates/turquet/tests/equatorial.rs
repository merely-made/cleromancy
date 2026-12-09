// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

extern crate sofars;
extern crate turquet;

use turquet::equatorial::declination_and_right_ascension;
use turquet::foundation::{
    Direction, JulianDate, Latitude, Longitude, TerrestrialTime, TrueEclipticEquinoxOfDate,
};
use turquet::orientation::{IAU_2006_2000A, true_obliquity};

const J2000: f64 = 2_451_545.0;

fn direction(longitude: f64, latitude: f64) -> Direction<TrueEclipticEquinoxOfDate> {
    Direction::new(
        Longitude::from_degrees(longitude).unwrap(),
        Latitude::from_degrees(latitude).unwrap(),
    )
}

fn unit(longitude: f64, latitude: f64) -> [f64; 3] {
    [
        latitude.cos() * longitude.cos(),
        latitude.cos() * longitude.sin(),
        latitude.sin(),
    ]
}

fn separation(left: [f64; 3], right: [f64; 3]) -> f64 {
    let cross = [
        left[1] * right[2] - left[2] * right[1],
        left[2] * right[0] - left[0] * right[2],
        left[0] * right[1] - left[1] * right[0],
    ];
    let dot = left[0] * right[0] + left[1] * right[1] + left[2] * right[2];
    (cross[0].powi(2) + cross[1].powi(2) + cross[2].powi(2))
        .sqrt()
        .atan2(dot)
}

/// SOFA's own route: true ecliptic of date back to the mean equinox with
/// `nut06a`, to ICRS with `eceq06`, then to the true equator with `pnm06a`.
fn sofa_true_equator(day2: f64, longitude: f64, latitude: f64) -> [f64; 3] {
    let (nutation_in_longitude, _) = sofars::pnp::nut06a(J2000, day2);
    let (right_ascension, declination) =
        sofars::coords::eceq06(J2000, day2, longitude - nutation_in_longitude, latitude);
    let icrs = unit(right_ascension, declination);
    let matrix = sofars::pnp::pnm06a(J2000, day2);
    let mut result = [0.0; 3];
    for row in 0..3 {
        result[row] = (0..3)
            .map(|column| matrix[row][column] * icrs[column])
            .sum();
    }
    result
}

#[test]
fn true_equator_matches_the_sofa_ecliptic_and_nutation_route() {
    let mut worst: f64 = 0.0;
    for &year in &[1885.3, 1950.0, 2000.0, 2024.6, 2099.5] {
        let day2 = (year - 2000.0) * 365.25;
        let epoch = JulianDate::<TerrestrialTime>::from_parts(J2000, day2).unwrap();
        for index in 0..16 {
            let longitude = 3.7 + 22.5 * index as f64;
            let latitude = [-80.0, -30.0, -5.0, 0.0, 5.0, 30.0, 80.0, 0.5][index % 8];
            let ours = declination_and_right_ascension(direction(longitude, latitude), epoch);
            assert_eq!(ours.model(), IAU_2006_2000A);
            let ours = ours.into_value();
            let sofa = sofa_true_equator(day2, longitude.to_radians(), latitude.to_radians());
            let difference = separation(
                unit(ours.longitude().radians(), ours.latitude().radians()),
                sofa,
            );
            worst = worst.max(difference);
        }
    }
    eprintln!("worst separation from the SOFA route: {:.3e} rad", worst);
    assert!(worst < 1e-12);
}

#[test]
fn the_equinox_and_solstice_points_land_where_the_obliquity_puts_them() {
    let epoch = JulianDate::<TerrestrialTime>::from_julian_day(2_460_409.5).unwrap();
    let obliquity = true_obliquity(epoch).into_value().degrees();
    let equinox = declination_and_right_ascension(direction(0.0, 0.0), epoch).into_value();
    assert!(equinox.latitude().degrees().abs() < 1e-12);
    let solstice = declination_and_right_ascension(direction(90.0, 0.0), epoch).into_value();
    assert!((solstice.longitude().degrees() - 90.0).abs() < 1e-9);
    assert!((solstice.latitude().degrees() - obliquity).abs() < 1e-9);
    let pole = declination_and_right_ascension(direction(0.0, 90.0), epoch).into_value();
    assert!((pole.latitude().degrees() - (90.0 - obliquity)).abs() < 1e-9);
    assert!((pole.longitude().degrees() - 270.0).abs() < 1e-6);
}
