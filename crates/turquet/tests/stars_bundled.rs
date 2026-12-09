// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

//! The bundled catalogue: what it holds, and two coarse checks of its
//! places against long-known facts. The precision gate is the SOFA vector
//! in `tests/stars.rs`; this file checks the data, not the pipeline.

extern crate turquet;

use turquet::foundation::{JulianDate, TerrestrialTime};
use turquet::stars::{apparent_place, bundled};

fn year(y: f64) -> JulianDate<TerrestrialTime> {
    JulianDate::from_julian_day(2_451_545.0 + (y - 2000.0) * 365.25).expect("finite")
}

fn longitude(name: &str, y: f64) -> f64 {
    let star = bundled().named(name).expect("a named star");
    apparent_place(star, year(y))
        .into_value()
        .ecliptic
        .longitude()
        .degrees()
}

#[test]
fn the_bundled_catalogue_is_the_bright_star_catalogue_to_magnitude_five() {
    let catalogue = bundled();
    assert_eq!(catalogue.id(), "bsc5");
    assert_eq!(catalogue.header("frame"), Some("FK5 J2000"));
    assert_eq!(catalogue.stars().len(), 1630);
    assert!(catalogue.stars().iter().all(|star| star.magnitude() <= 5.0));
    let named = catalogue.stars().iter().filter(|s| s.name().is_some());
    assert_eq!(named.count(), 307);
    for (name, number) in [
        ("Algol", 936),
        ("Alcyone", 1165),
        ("Aldebaran", 1457),
        ("Sirius", 2491),
        ("Regulus", 3982),
        ("Spica", 5056),
        ("Antares", 6134),
        ("Deneb Algedi", 8322),
        ("Fomalhaut", 8728),
    ] {
        let star = catalogue.named(name).expect(name);
        assert_eq!(star.number(), number, "{name}");
        let id = catalogue.point_id(star);
        assert_eq!(catalogue.by_point_id(&id).map(|s| s.number()), Some(number));
    }
}

#[test]
fn regulus_passes_into_virgo_in_the_early_2010s() {
    assert!(longitude("Regulus", 2010.0) < 150.0);
    assert!(longitude("Regulus", 2014.0) > 150.0);
}

#[test]
fn a_star_moves_along_the_ecliptic_at_the_rate_of_precession() {
    // 50 years of general precession, about 50.29 arcseconds a year; the
    // star's own motion, nutation and aberration stay inside the margin.
    for name in ["Spica", "Aldebaran", "Fomalhaut"] {
        let moved = longitude(name, 2050.0) - longitude(name, 2000.0);
        assert!(
            (moved - 50.0 * 50.29 / 3600.0).abs() < 0.02,
            "{name} {moved}"
        );
    }
}
