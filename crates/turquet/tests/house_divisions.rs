// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT
//! Internal checks for the house divisions beyond Whole Sign, Equal and
//! Placidus: each against its own definition, computed here independently.
//! The Swiss reference cusps join when their vectors are generated.
extern crate turquet;

use std::f64::consts::PI;
use turquet::foundation::*;
use turquet::houses::*;
use turquet::orientation;

const QUADRANT: [HouseSystem; 6] = [
    HouseSystem::Porphyry,
    HouseSystem::Koch,
    HouseSystem::Regiomontanus,
    HouseSystem::Campanus,
    HouseSystem::Alcabitius,
    HouseSystem::Topocentric,
];
const MIDDLE_LATITUDES: [f64; 9] = [-60.0, -45.0, -30.0, -10.0, 0.0, 10.0, 30.0, 45.0, 60.0];

/// 64 epochs about 13 degrees of sidereal angle apart, from J2000.
fn epochs() -> impl Iterator<Item = (JulianDate<TerrestrialTime>, JulianDate<UniversalTime1>)> {
    (0..64).map(|k| {
        let jd = 2451545.0 + k as f64 * 0.0371 + k as f64 * 37.0;
        (
            JulianDate::<TerrestrialTime>::from_julian_day(jd).unwrap(),
            JulianDate::<UniversalTime1>::from_julian_day(jd - 64.0 / 86400.0).unwrap(),
        )
    })
}

fn at(
    tt: JulianDate<TerrestrialTime>,
    ut1: JulianDate<UniversalTime1>,
    latitude: f64,
    system: HouseSystem,
) -> Result<Houses, HouseError> {
    calculate(
        tt,
        ut1,
        Latitude::from_degrees(latitude).unwrap(),
        EastLongitude::from_degrees(-74.0).unwrap(),
        system,
    )
}

fn epsilon(tt: JulianDate<TerrestrialTime>) -> f64 {
    orientation::true_obliquity(tt).into_value().radians()
}

/// Right ascension of an ecliptic longitude.
fn ascension(lambda: f64, eps: f64) -> f64 {
    (lambda.sin() * eps.cos()).atan2(lambda.cos())
}

/// Signed difference in degrees, in [-180, 180).
fn gap(a: f64, b: f64) -> f64 {
    (a - b + 180.0).rem_euclid(360.0) - 180.0
}

#[test]
fn quadrant_systems_open_on_the_angles_and_assign_each_cusp_its_house() {
    for (tt, ut1) in epochs() {
        for &latitude in MIDDLE_LATITUDES.iter() {
            for &system in QUADRANT.iter() {
                let h = at(tt, ut1, latitude, system).unwrap();
                assert_eq!(h.system(), system);
                assert_eq!(h.model(), DIVISION_HOUSE_GEOMETRY);
                assert_eq!(h.cusps()[0], h.ascendant());
                assert_eq!(h.cusps()[9], h.midheaven());
                for (i, cusp) in h.cusps().iter().enumerate() {
                    let inside = Longitude::from_degrees(cusp.degrees() + 0.001).unwrap();
                    assert_eq!(h.house_of(inside), i as u8 + 1, "{:?} {}", system, latitude);
                    let opposite = h.cusps()[(i + 6) % 12];
                    assert!(gap(opposite.degrees(), cusp.degrees() + 180.0).abs() < 1e-9);
                }
            }
        }
    }
}

#[test]
fn at_the_equator_six_systems_agree() {
    for (tt, ut1) in epochs() {
        let meridian = at(tt, ut1, 0.0, HouseSystem::Meridian).unwrap();
        for &system in [
            HouseSystem::Koch,
            HouseSystem::Regiomontanus,
            HouseSystem::Campanus,
            HouseSystem::Alcabitius,
            HouseSystem::Topocentric,
        ]
        .iter()
        {
            let h = at(tt, ut1, 0.0, system).unwrap();
            for i in 0..12 {
                let d = gap(h.cusps()[i].degrees(), meridian.cusps()[i].degrees());
                assert!(d.abs() < 1e-9, "{:?} cusp {}: {}", system, i + 1, d);
            }
        }
    }
}

/// Where the ecliptic meets the great circle through the horizon's north and
/// south points and `point`, on `point`'s side of that axis.
fn through_north_south(theta: f64, eps: f64, phi: f64, point: [f64; 3]) -> f64 {
    let (st, ct) = theta.sin_cos();
    let (sp, cp) = phi.sin_cos();
    let north = [-sp * ct, -sp * st, cp];
    let n = [
        north[1] * point[2] - north[2] * point[1],
        north[2] * point[0] - north[0] * point[2],
        north[0] * point[1] - north[1] * point[0],
    ];
    let along = point[0] * north[0] + point[1] * north[1] + point[2] * north[2];
    let side: Vec<f64> = (0..3).map(|i| point[i] - along * north[i]).collect();
    let lambda = (-n[0]).atan2(n[1] * eps.cos() + n[2] * eps.sin());
    let e = |l: f64| [l.cos(), l.sin() * eps.cos(), l.sin() * eps.sin()];
    let toward = |l: f64| {
        let v = e(l);
        v[0] * side[0] + v[1] * side[1] + v[2] * side[2]
    };
    if toward(lambda) > 0.0 {
        lambda
    } else {
        lambda + PI
    }
}

#[test]
fn regiomontanus_and_campanus_follow_their_great_circles() {
    let offsets: [(usize, f64); 4] = [(10, 30.0), (11, 60.0), (1, 120.0), (2, 150.0)];
    for (tt, ut1) in epochs() {
        let eps = epsilon(tt);
        for &latitude in MIDDLE_LATITUDES.iter() {
            let phi = latitude.to_radians();
            let regio = at(tt, ut1, latitude, HouseSystem::Regiomontanus).unwrap();
            let campanus = at(tt, ut1, latitude, HouseSystem::Campanus).unwrap();
            let theta = ascension(regio.midheaven().radians(), eps);
            let (st, ct) = theta.sin_cos();
            let (sp, cp) = phi.sin_cos();
            let zenith = [cp * ct, cp * st, sp];
            let east = [-st, ct, 0.0];
            for &(index, degrees) in offsets.iter() {
                let h = degrees.to_radians();
                let equator = [(theta + h).cos(), (theta + h).sin(), 0.0];
                let prime_vertical: Vec<f64> =
                    (0..3).map(|i| h.cos() * zenith[i] + h.sin() * east[i]).collect();
                for &(houses, point) in [
                    (&regio, equator),
                    (
                        &campanus,
                        [prime_vertical[0], prime_vertical[1], prime_vertical[2]],
                    ),
                ]
                .iter()
                {
                    let expected = through_north_south(theta, eps, phi, point).to_degrees();
                    let d = gap(houses.cusps()[index].degrees(), expected);
                    assert!(
                        d.abs() < 1e-8,
                        "{:?} cusp {} at {}: {}",
                        houses.system(),
                        index + 1,
                        latitude,
                        d
                    );
                }
            }
        }
    }
}

#[test]
fn equatorial_systems_step_by_right_ascension() {
    for (tt, ut1) in epochs() {
        let eps = epsilon(tt);
        for &latitude in MIDDLE_LATITUDES.iter() {
            let alcabitius = at(tt, ut1, latitude, HouseSystem::Alcabitius).unwrap();
            let theta = ascension(alcabitius.midheaven().radians(), eps).to_degrees();
            let ra = |h: &Houses, i: usize| ascension(h.cusps()[i].radians(), eps).to_degrees();
            let diurnal = gap(ra(&alcabitius, 0), theta).rem_euclid(360.0);
            assert!(diurnal > 0.0 && diurnal < 180.0);
            let nocturnal = 180.0 - diurnal;
            for &(i, expected) in [
                (10, diurnal / 3.0),
                (11, 2.0 * diurnal / 3.0),
                (1, diurnal + nocturnal / 3.0),
                (2, diurnal + 2.0 * nocturnal / 3.0),
            ]
            .iter()
            {
                assert!(gap(ra(&alcabitius, i) - theta, expected).abs() < 1e-8);
            }

            let meridian = at(tt, ut1, latitude, HouseSystem::Meridian).unwrap();
            let morinus = at(tt, ut1, latitude, HouseSystem::Morinus).unwrap();
            assert_eq!(meridian.ascendant(), alcabitius.ascendant());
            for i in 0..12 {
                let step = ((i + 3) % 12) as f64 * 30.0;
                assert!(gap(ra(&meridian, i) - theta, step).abs() < 1e-8);
                // A Morinus cusp is the ecliptic longitude of an equator point.
                let lambda = morinus.cusps()[i].radians();
                let point = lambda.sin().atan2(lambda.cos() * eps.cos()).to_degrees();
                assert!(gap(point - theta, step).abs() < 1e-8);
            }
        }
    }
}

#[test]
fn porphyry_trisects_the_ecliptic_between_the_angles() {
    for (tt, ut1) in epochs() {
        for &latitude in MIDDLE_LATITUDES.iter() {
            let h = at(tt, ut1, latitude, HouseSystem::Porphyry).unwrap();
            let c = |i: usize| h.cusps()[i].degrees();
            let upper = (c(0) - c(9)).rem_euclid(360.0);
            assert!(gap(c(10), c(9) + upper / 3.0).abs() < 1e-9);
            assert!(gap(c(11), c(9) + 2.0 * upper / 3.0).abs() < 1e-9);
            assert!(gap(c(1), c(0) + (180.0 - upper) / 3.0).abs() < 1e-9);
            assert!(gap(c(2), c(0) + 2.0 * (180.0 - upper) / 3.0).abs() < 1e-9);
        }
    }
}

/// Inside the polar circles: Koch refuses exactly when the midheaven's degree
/// is circumpolar; the oblique-horizon systems either keep zodiacal order or
/// refuse; the four built from the angles or the equator never fail.
#[test]
fn polar_latitudes_refuse_by_rule_and_never_reorder() {
    let mut counts = [0usize; 3];
    for (tt, ut1) in epochs() {
        let eps = epsilon(tt);
        for &latitude in [-80.0_f64, -70.0, 67.0, 70.0, 75.0, 80.0].iter() {
            let phi = latitude.to_radians();
            let base = at(tt, ut1, latitude, HouseSystem::Equal).unwrap();
            let declination = (eps.sin() * base.midheaven().radians().sin()).asin();
            let circumpolar = (phi.tan() * declination.tan()).abs() >= 1.0;
            match at(tt, ut1, latitude, HouseSystem::Koch) {
                Err(HouseError::KochUnavailable) => assert!(circumpolar),
                Ok(_) | Err(HouseError::UnorderedCusps) => assert!(!circumpolar),
                Err(other) => panic!("{:?}", other),
            }
            for &system in [
                HouseSystem::Regiomontanus,
                HouseSystem::Campanus,
                HouseSystem::Topocentric,
            ]
            .iter()
            {
                match at(tt, ut1, latitude, system) {
                    Ok(_) => counts[0] += 1,
                    Err(HouseError::UnorderedCusps) => counts[1] += 1,
                    Err(other) => panic!("{:?} {:?}", system, other),
                }
            }
            for &system in [
                HouseSystem::Porphyry,
                HouseSystem::Alcabitius,
                HouseSystem::Meridian,
                HouseSystem::Morinus,
            ]
            .iter()
            {
                assert!(at(tt, ut1, latitude, system).is_ok());
                counts[2] += 1;
            }
        }
    }
    println!(
        "oblique-horizon systems inside the polar circles: {} ordered, {} refused",
        counts[0], counts[1]
    );
    assert!(counts[0] > 0 && counts[1] > 0);
}
