extern crate turquet;

use std::collections::BTreeMap;

use turquet::apparent::ApparentSky;
use turquet::foundation::{JulianDate, TerrestrialTime};
use turquet::longitude::LongitudeSource;
use turquet::minor_body::{named, MinorBodyError, MinorBodyLongitude, CHIRON, MINOR_BODIES};

const HELD_OUT: &str = include_str!("vectors/minor_bodies_held_out.tsv");
const COHORT: &str = include_str!("vectors/minor_bodies_horizons.tsv");

const HELD_OUT_AU: f64 = 2e-6;
const COHORT_DEGREES: f64 = 0.001;

fn rows(text: &str) -> impl Iterator<Item = Vec<&str>> {
    text.lines()
        .filter(|line| !line.starts_with('#') && !line.trim().is_empty())
        .map(|line| line.split('\t').collect())
}

fn tt(day: f64) -> JulianDate<TerrestrialTime> {
    JulianDate::from_julian_day(day).expect("finite epoch")
}

#[test]
fn the_tables_hold_the_vectors_they_never_saw() {
    let mut worst: BTreeMap<&str, f64> = BTreeMap::new();
    for fields in rows(HELD_OUT) {
        let body = named(fields[0]).expect("a known body");
        let jd: f64 = fields[1].parse().unwrap();
        let expected: Vec<f64> = fields[2..5].iter().map(|v| v.parse().unwrap()).collect();
        let got = body.heliocentric_icrf(jd).unwrap();
        let error = (0..3)
            .map(|axis| (got[axis] - expected[axis]).abs())
            .fold(0.0, f64::max);
        let entry = worst.entry(body.id).or_insert(0.0);
        *entry = entry.max(error);
    }
    assert_eq!(worst.len(), MINOR_BODIES.len());
    for (body, error) in &worst {
        assert!(*error <= HELD_OUT_AU, "{} held-out error {:e} AU", body, error);
    }
}

#[test]
fn apparent_positions_match_horizons_across_the_range() {
    let mut worst: BTreeMap<&str, (f64, f64)> = BTreeMap::new();
    let mut compared = 0;
    for fields in rows(COHORT) {
        let body = named(fields[0]).expect("a known body");
        let jd: f64 = fields[1].parse().unwrap();
        let longitude: f64 = fields[2].parse().unwrap();
        let latitude: f64 = fields[3].parse().unwrap();
        let distance: f64 = fields[4].parse().unwrap();
        let state = body.position(ApparentSky::at(tt(jd))).unwrap();
        let direction = state.value().direction();
        let mut dl = direction.longitude().degrees() - longitude;
        if dl > 180.0 {
            dl -= 360.0;
        } else if dl < -180.0 {
            dl += 360.0;
        }
        let db = direction.latitude().degrees() - latitude;
        let dr = state.value().distance().astronomical_units() - distance;
        assert!(dr.abs() < 1e-5, "{} at {}: distance off {}", body.id, jd, dr);
        let entry = worst.entry(body.id).or_insert((0.0, 0.0));
        entry.0 = entry.0.max(dl.abs());
        entry.1 = entry.1.max(db.abs());
        compared += 1;
    }
    assert!(compared > 2_600, "{}", compared);
    for (body, (dl, db)) in &worst {
        println!("{}: longitude {:.6} deg, latitude {:.6} deg", body, dl, db);
        assert!(*dl <= COHORT_DEGREES && *db <= COHORT_DEGREES, "{} {} {}", body, dl, db);
    }
}

#[test]
fn epochs_outside_the_range_are_refused() {
    let early = tt(2_409_000.5);
    let late = tt(2_488_500.5);
    for epoch in [early, late].iter() {
        match CHIRON.position(ApparentSky::at(*epoch)) {
            Err(MinorBodyError::OutsideTable { body, .. }) => assert_eq!(body, "chiron"),
            other => panic!("{:?}", other.map(|_| ())),
        }
    }
    assert!(named("eris").is_none());
}

#[test]
fn a_minor_body_is_a_longitude_source() {
    let source = MinorBodyLongitude(&CHIRON);
    let epoch = tt(2_451_545.0);
    let longitude = source.longitude(epoch).unwrap();
    let state = CHIRON.position(ApparentSky::at(epoch)).unwrap();
    assert_eq!(longitude, state.value().direction().longitude());
    assert_eq!(source.model(), turquet::minor_body::FITTED_MINOR_BODY);
}

#[test]
fn speed_follows_the_longitude() {
    let epoch = tt(2_451_545.0);
    let longitude = |day: f64| {
        CHIRON
            .position(ApparentSky::at(tt(day)))
            .unwrap()
            .value()
            .direction()
            .longitude()
            .degrees()
    };
    let rate = CHIRON.longitude_rate(epoch).unwrap();
    let spanned = longitude(2_451_545.5) - longitude(2_451_544.5);
    assert!((spanned - rate).abs() < 1e-5, "{} {}", spanned, rate);
    for body in MINOR_BODIES.iter() {
        assert!(body.longitude_rate(epoch).unwrap().abs() < 1.0, "{}", body.id);
    }
}
