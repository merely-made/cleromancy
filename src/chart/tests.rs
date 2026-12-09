// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::*;
use crate::chart_settings::{
    APPARENT_POINTS, BODY_POINTS, HouseSystemChoice, PolarFallback, first_edition_match,
};
use crate::civil_time::{CivilBirth, CivilTimeBasis, OffsetSource, resolve};
use crate::natal::FoldChoice;
use turquet::apparent::APPARENT_BODIES;
use turquet::minor_body::MINOR_BODIES;

fn instant(text: &str) -> ResolvedInstant {
    let birth = CivilBirth {
        local: chrono::NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S").unwrap(),
        zone: None,
        longitude_microdegrees: None,
    };
    let basis = CivilTimeBasis::ExplicitOffset {
        offset_seconds: 0,
        source: OffsetSource::StatedByPerson,
        note: "UTC".into(),
    };
    resolve(&birth, &basis, FoldChoice::Refuse).unwrap()
}

const NEW_YORK: ChartPlace = ChartPlace {
    latitude_microdegrees: 40_712_800,
    longitude_microdegrees: -74_006_000,
};

#[test]
fn chart_bodies_are_the_apparent_pipeline_then_the_minor_bodies_in_order() {
    let names: Vec<_> = APPARENT_BODIES.iter().map(|body| body.name()).collect();
    assert_eq!(names, APPARENT_POINTS);
    let minor: Vec<_> = MINOR_BODIES.iter().map(|body| body.id).collect();
    assert_eq!(BODY_POINTS[..10], APPARENT_POINTS);
    assert_eq!(BODY_POINTS[10..], minor[..]);
}

#[test]
fn integer_house_membership_includes_the_leading_cusp_and_wraps() {
    let cusps: [u32; 12] = std::array::from_fn(|i| ((345 + 30 * i as u32) % 360) * 1_000_000);
    assert_eq!(house_of(&cusps, 345_000_000), 1);
    assert_eq!(house_of(&cusps, 359_999_999), 1);
    assert_eq!(house_of(&cusps, 0), 1);
    assert_eq!(house_of(&cusps, 14_999_999), 1);
    assert_eq!(house_of(&cusps, 15_000_000), 2);
    assert_eq!(house_of(&cusps, 344_999_999), 12);
    let unequal =
        [10, 40, 65, 90, 120, 160, 190, 220, 245, 270, 300, 340].map(|d: u32| d * 1_000_000);
    assert_eq!(house_of(&unequal, 64_999_999), 2);
    assert_eq!(house_of(&unequal, 65_000_000), 3);
    assert_eq!(house_of(&unequal, 5_000_000), 12);
}

#[test]
fn pluto_is_omitted_past_its_series_while_nine_bodies_stand() {
    // Julian year 2099.0 is JD 2487704.75 TT; a day later Pluto's series refuses.
    let tt = JulianDate::<TerrestrialTime>::from_parts(2_487_705.75, 0.0).unwrap();
    let ids: Vec<String> = APPARENT_POINTS.iter().map(|id| id.to_string()).collect();
    let (points, omitted) = bodies(tt, &ids);
    assert_eq!(points.len(), 9);
    assert_eq!(omitted.len(), 1);
    assert_eq!(omitted[0].id, "pluto");
    assert!(
        omitted[0].reason.contains("pluto") || omitted[0].reason.contains("Pluto"),
        "{}",
        omitted[0].reason
    );
    assert!(points.windows(2).all(|pair| pair[0].id < pair[1].id));
}

#[test]
fn motion_classes_use_the_retained_integer_rate() {
    assert_eq!(motion_class(1_000), MotionClass::NearStation);
    assert_eq!(motion_class(-1_000), MotionClass::NearStation);
    assert_eq!(motion_class(1_001), MotionClass::Direct);
    assert_eq!(motion_class(-1_001), MotionClass::Retrograde);
}

#[test]
fn an_exact_chart_round_trips_and_derives_from_its_integers() {
    let mut settings = first_edition_match();
    settings.houses.system = Some(HouseSystemChoice::Placidus);
    let receipt = exact(
        &instant("1930-06-01 12:00:00"),
        Some(NEW_YORK),
        &settings,
        None,
    )
    .unwrap();
    let text = serde_json::to_string(&receipt).unwrap();
    assert!(
        text.contains(r#""outcome":{"kind":"exact","instant""#),
        "{text}"
    );
    assert_eq!(
        serde_json::from_str::<ChartReceipt>(&text).unwrap(),
        receipt
    );
    let ChartOutcome::Exact(chart) = &receipt.outcome else {
        panic!("an exact chart");
    };
    assert_eq!(chart.points.len(), 10);
    assert!(chart.omitted.is_empty());
    assert_eq!(chart.scales.ut1_basis, BEFORE_UTC);
    assert_eq!(chart.scales.ut1_minus_utc_microseconds, 0);
    // Delta-T in mid 1930 is about 24 seconds.
    assert!((23_000_000..25_000_000).contains(&chart.scales.tt_minus_ut_microseconds));
    let crate::natal_houses::HouseOutcome::Calculated {
        cusps_microdegrees,
        placements,
        ..
    } = &chart.houses.outcome
    else {
        panic!("houses at New York");
    };
    assert_eq!(chart.houses.used, Some(HouseSystemChoice::Placidus));
    for point in &chart.points {
        assert_eq!(point.sign, sign_of(point.longitude_microdegrees));
        assert_eq!(
            point.house,
            Some(house_of(cusps_microdegrees, point.longitude_microdegrees))
        );
        assert!(
            placements
                .iter()
                .any(|p| p.body == point.id && Some(p.house) == point.house)
        );
        assert!(point.declination_microdegrees.unsigned_abs() < 30_000_000);
    }
}

#[test]
fn polar_placidus_refuses_or_falls_back_as_chosen() {
    let arctic = ChartPlace {
        latitude_microdegrees: 70_000_000,
        longitude_microdegrees: 25_000_000,
    };
    let mut settings = first_edition_match();
    settings.houses.system = Some(HouseSystemChoice::Placidus);
    let at = |settings: &ChartSettings| {
        let receipt = exact(
            &instant("2000-06-21 12:00:00"),
            Some(arctic),
            settings,
            None,
        )
        .unwrap();
        let ChartOutcome::Exact(chart) = receipt.outcome else {
            panic!("an exact chart");
        };
        chart.houses
    };
    let refused = at(&settings);
    assert!(matches!(
        refused.outcome,
        crate::natal_houses::HouseOutcome::Unavailable { .. }
    ));
    assert!(!refused.fallback_applied);
    assert_eq!(refused.used, None);
    settings.houses.polar_fallback = PolarFallback::Use {
        system: HouseSystemChoice::WholeSign,
    };
    let fell_back = at(&settings);
    assert!(fell_back.fallback_applied);
    assert_eq!(fell_back.used, Some(HouseSystemChoice::WholeSign));
    assert!(fell_back.fallback_reason.unwrap().contains("Placidus"));
    assert!(matches!(
        fell_back.outcome,
        crate::natal_houses::HouseOutcome::Calculated { .. }
    ));
}

#[test]
fn outside_the_range_is_unavailable_and_orientation_inputs_are_checked() {
    let settings = first_edition_match();
    let before = exact(&instant("1884-12-31 23:59:59"), None, &settings, None).unwrap();
    assert!(
        matches!(&before.outcome, ChartOutcome::Unavailable { reason } if reason.contains("1884-12-31T23:59:59"))
    );
    let snapshot = OrientationSnapshot {
        finals2000a: String::new(),
    };
    assert!(
        exact(
            &instant("2000-01-01 12:00:00"),
            Some(NEW_YORK),
            &settings,
            Some(&snapshot)
        )
        .is_err()
    );
    let mut with_houses = settings.clone();
    with_houses.houses.system = Some(HouseSystemChoice::Equal);
    let error = exact(
        &instant("1971-12-31 23:59:59"),
        Some(NEW_YORK),
        &with_houses,
        Some(&snapshot),
    )
    .unwrap_err();
    assert!(error.contains("1972"), "{error}");
}

#[test]
fn the_scale_seam_at_1972_moves_tt_by_the_leap_second_count() {
    let settings = first_edition_match();
    let scales = |text: &str| {
        let ChartOutcome::Exact(chart) = exact(&instant(text), None, &settings, None)
            .unwrap()
            .outcome
        else {
            panic!("an exact chart");
        };
        chart.scales
    };
    let before = scales("1971-12-31 23:59:59");
    let after = scales("1972-01-01 00:00:00");
    assert_eq!(before.ut1_basis, BEFORE_UTC);
    assert_eq!(after.ut1_basis, crate::natal_houses::EARTH_ROTATION);
    assert_eq!(after.tt_minus_ut_microseconds, 42_184_000);
    // Delta-T at the end of 1971 is about 42.2 s, so the seam is continuous.
    assert!((before.tt_minus_ut_microseconds - after.tt_minus_ut_microseconds).abs() < 1_000_000);
}

#[test]
fn every_house_system_draws_new_york_and_koch_falls_back_in_the_arctic() {
    let mut settings = first_edition_match();
    let at = |settings: &ChartSettings, place: ChartPlace, when: &str| {
        let receipt = exact(&instant(when), Some(place), settings, None).unwrap();
        let ChartOutcome::Exact(chart) = receipt.outcome else {
            panic!("an exact chart");
        };
        chart.houses
    };
    for system in HouseSystemChoice::ALL {
        settings.houses.system = Some(system);
        let houses = at(&settings, NEW_YORK, "2000-06-21 12:00:00");
        assert_eq!(houses.used, Some(system));
        assert!(
            matches!(
                houses.outcome,
                crate::natal_houses::HouseOutcome::Calculated { .. }
            ),
            "{system:?}"
        );
    }
    // At 70 degrees north with the midheaven near Cancer, its degree never sets.
    let arctic = ChartPlace {
        latitude_microdegrees: 70_000_000,
        longitude_microdegrees: 0,
    };
    settings.houses.system = Some(HouseSystemChoice::Koch);
    let refused = at(&settings, arctic, "2000-06-21 12:00:00");
    let crate::natal_houses::HouseOutcome::Unavailable { reason } = &refused.outcome else {
        panic!("Koch should refuse here");
    };
    assert!(reason.contains("Koch"), "{reason}");
    settings.houses.polar_fallback = PolarFallback::Use {
        system: HouseSystemChoice::Porphyry,
    };
    let fell_back = at(&settings, arctic, "2000-06-21 12:00:00");
    assert!(fell_back.fallback_applied);
    assert_eq!(fell_back.used, Some(HouseSystemChoice::Porphyry));
    assert!(fell_back.fallback_reason.unwrap().contains("Koch"));
}
