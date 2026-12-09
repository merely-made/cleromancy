// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

use turquet::foundation::JulianDate;
use turquet::stars::Catalogue;

use super::*;
use crate::chart::{POINT_FRAME, sign_of};

const FIXTURE: &str = "# catalogue: test\n# title: Fixture\n# version: 1\n# epoch: 2000.0\n# frame: ICRS\nnumber\tname\tra_deg\tdec_deg\tpm_ra_cosdec_mas_yr\tpm_dec_mas_yr\tparallax_mas\tradial_velocity_km_s\tmagnitude\n10\tRegulus\t152.0\t12.0\t0\t0\t\t\t1.4\n20\tSpica\t201.3\t-11.2\t0\t0\t\t\t0.97\n30\t\t40.0\t5.0\t0\t0\t\t\t4.2\n";

fn catalogue() -> Catalogue {
    Catalogue::parse(FIXTURE).expect("fixture parses")
}

fn point(id: &str, longitude: u32) -> PointPosition {
    PointPosition {
        id: id.into(),
        longitude_microdegrees: longitude,
        tropical_longitude_microdegrees: longitude,
        latitude_microdegrees: 0,
        declination_microdegrees: 0,
        speed_microdegrees_per_day: None,
        motion: None,
        sign: sign_of(longitude),
        house: None,
        model: "test".into(),
        frame: POINT_FRAME.into(),
    }
}

fn star_at(id: &str, longitude: u32) -> StarPosition {
    StarPosition {
        id: id.into(),
        name: None,
        magnitude_millis: 1000,
        longitude_microdegrees: longitude,
        tropical_longitude_microdegrees: longitude,
        latitude_microdegrees: 0,
        declination_microdegrees: 0,
    }
}

#[test]
fn contacts_wrap_the_circle_and_hold_the_orb_inclusive() {
    let stars = [star_at("star:test:10", 359_500_000)];
    let points = [
        point("sun", 400_000),
        point("moon", 500_000),
        point("mars", 500_001),
        point("venus", 358_500_000),
    ];
    let found = contacts(&stars, &points, 1_000_000);
    let summary: Vec<_> = found
        .iter()
        .map(|c| (c.point.as_str(), c.deviation_microdegrees))
        .collect();
    assert_eq!(
        summary,
        [("moon", 1_000_000), ("sun", 900_000), ("venus", -1_000_000)]
    );
}

#[test]
fn opposite_points_take_the_positive_half_circle() {
    let stars = [star_at("star:test:10", 10_000_000)];
    let found = contacts(&stars, &[point("sun", 190_000_000)], 180_000_000);
    assert_eq!(found[0].deviation_microdegrees, 180_000_000);
}

#[test]
fn stars_off_or_empty_give_no_receipt() {
    let tt = JulianDate::from_julian_day(2_460_000.5).expect("finite");
    let cat = catalogue();
    let off = StarSettings::default();
    assert!(off.is_default());
    assert_eq!(receipt(&off, &cat, "c".into(), tt, None, &[]), Ok(None));
    let empty = StarSettings {
        enabled: true,
        ..StarSettings::default()
    };
    assert_eq!(receipt(&empty, &cat, "c".into(), tt, None, &[]), Ok(None));
}

#[test]
fn a_point_on_a_star_is_a_contact_and_a_sidereal_offset_moves_both() {
    let tt = JulianDate::from_julian_day(2_460_000.5).expect("finite");
    let cat = catalogue();
    let settings = StarSettings::traditional(&cat);
    assert_eq!(settings.stars, ["star:test:10", "star:test:20"]);
    let first = receipt(&settings, &cat, "c".into(), tt, None, &[])
        .expect("valid settings")
        .expect("stars on");
    let regulus = first.positions[0].clone();
    assert_eq!(regulus.name.as_deref(), Some("Regulus"));
    assert_eq!(regulus.magnitude_millis, 1400);
    assert_eq!(first.catalogue, "test: Fixture, version 1");
    let on_it = [point("sun", regulus.longitude_microdegrees)];
    let tropical = receipt(&settings, &cat, "c".into(), tt, None, &on_it)
        .expect("valid")
        .expect("on");
    assert_eq!(tropical.contacts.len(), 1);
    assert_eq!(tropical.contacts[0].deviation_microdegrees, 0);

    let sidereal = receipt(&settings, &cat, "c".into(), tt, Some(24_000_000), &[])
        .expect("valid")
        .expect("on");
    let shifted = &sidereal.positions[0];
    assert_eq!(
        shifted.tropical_longitude_microdegrees,
        regulus.longitude_microdegrees
    );
    assert_eq!(
        shifted.longitude_microdegrees,
        regulus.longitude_microdegrees - 24_000_000
    );
}

#[test]
fn settings_the_catalogue_cannot_read_are_refused() {
    let cat = catalogue();
    let with = |stars: &[&str], orb| StarSettings {
        enabled: true,
        stars: stars.iter().map(|s| s.to_string()).collect(),
        orb_microdegrees: orb,
    };
    assert!(
        with(&["star:test:10", "star:test:30"], 1_000_000)
            .validate(&cat)
            .is_ok()
    );
    assert!(with(&["star:test:11"], 1_000_000).validate(&cat).is_err());
    assert!(
        with(&["star:test:20", "star:test:10"], 1_000_000)
            .validate(&cat)
            .is_err()
    );
    assert!(
        with(&["star:test:10", "star:test:10"], 1_000_000)
            .validate(&cat)
            .is_err()
    );
    assert!(with(&["star:test:10"], 10_000_001).validate(&cat).is_err());
}
