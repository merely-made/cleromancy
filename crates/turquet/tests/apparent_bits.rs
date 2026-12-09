// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT
//! Bit-for-bit snapshot of the calculations that saved natal editions replay:
//! apparent positions, longitude motion and the three original house systems.
//! A refactor must leave every bit unchanged. Regenerate only for a ruled
//! numerical change: `TURQUET_WRITE_BITS=1 cargo test --test apparent_bits`.
// The shared house vectors also carry observed cases this test does not use.
#![allow(dead_code)]

extern crate turquet;

use std::fmt::Write;
use turquet::apparent::{ApparentSky, APPARENT_BODIES};
use turquet::foundation::*;
use turquet::{houses, motion};

include!("vectors/placidus_swiss.inc");

const SNAPSHOT: &str = "tests/vectors/apparent_bits.tsv";

fn epochs() -> Vec<f64> {
    // 64 TT epochs from 1885.25 to 2097.875 in steps of 3.375 Julian years.
    (0..64)
        .map(|i| 2_451_545.0 + (1885.25 + i as f64 * 3.375 - 2000.0) * 365.25)
        .collect()
}

fn bits(value: f64) -> String {
    format!("{:016x}", value.to_bits())
}

fn snapshot() -> String {
    let mut out = String::new();
    for jd in epochs() {
        let tt = JulianDate::<TerrestrialTime>::from_julian_day(jd).unwrap();
        let sky = ApparentSky::at(tt);
        for body in APPARENT_BODIES.iter() {
            let position = match sky.position(*body) {
                Ok(p) => {
                    let s = p.into_value();
                    format!(
                        "{}\t{}\t{}",
                        bits(s.direction().longitude().radians()),
                        bits(s.direction().latitude().radians()),
                        bits(s.distance().meters())
                    )
                }
                Err(e) => format!("error\t{}", e),
            };
            let rate = match motion::analytical_longitude_motion(*body, tt) {
                Ok(m) => bits(m.rate().degrees_per_day()),
                Err(e) => format!("error {}", e),
            };
            writeln!(out, "body\t{}\t{}\t{}\t{}", bits(jd), body.name(), position, rate).unwrap();
        }
    }
    let systems = [
        houses::HouseSystem::WholeSign,
        houses::HouseSystem::Equal,
        houses::HouseSystem::Placidus,
    ];
    let unavailable = PLACIDUS_UNAVAILABLE.iter().map(|&(tt, ut1, lat, lon)| (tt, ut1, lat, lon));
    let cases = PLACIDUS_SWISS
        .iter()
        .map(|&(tt, ut1, lat, lon, _, _, _)| (tt, ut1, lat, lon))
        .chain(unavailable);
    for (tt, ut1, lat, lon) in cases {
        for system in systems.iter() {
            let result = houses::calculate(
                JulianDate::<TerrestrialTime>::from_julian_day(tt).unwrap(),
                JulianDate::<UniversalTime1>::from_julian_day(ut1).unwrap(),
                Latitude::from_degrees(lat).unwrap(),
                EastLongitude::from_degrees(lon).unwrap(),
                *system,
            );
            let text = match result {
                Ok(h) => {
                    let mut t = format!("{}\t{}", bits(h.ascendant().radians()), bits(h.midheaven().radians()));
                    for cusp in h.cusps().iter() {
                        write!(t, "\t{}", bits(cusp.radians())).unwrap();
                    }
                    t
                }
                Err(e) => format!("error\t{}", e),
            };
            writeln!(
                out,
                "houses\t{}\t{}\t{}\t{}\t{:?}\t{}",
                bits(tt),
                bits(ut1),
                bits(lat),
                bits(lon),
                system,
                text
            )
            .unwrap();
        }
    }
    out
}

#[test]
fn original_editions_reproduce_bit_for_bit() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(SNAPSHOT);
    let current = snapshot();
    if std::env::var_os("TURQUET_WRITE_BITS").is_some() {
        std::fs::write(&path, &current).unwrap();
        return;
    }
    let saved = std::fs::read_to_string(&path)
        .expect("committed snapshot; regenerate only for a ruled numerical change")
        .replace("\r\n", "\n");
    for (line, (now, then)) in current.lines().zip(saved.lines()).enumerate() {
        assert_eq!(now, then, "snapshot line {} changed", line + 1);
    }
    assert_eq!(current.lines().count(), saved.lines().count());
}
