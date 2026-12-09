// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

use super::{
    AltitudeCrossingKind, AltitudeExtremumKind, AltitudeSample, AltitudeThresholdState, Angle,
    JulianDate, MeridianTransitKind, TerrestrialTime, classify_altitude_threshold,
    exact_crossing_kind, exact_extremum_kind, exact_meridian_crossing,
    meridian_components_from_angles, meridian_transit_kind,
};
use std::f64::consts::PI;

#[test]
fn exact_sample_requires_crossing_signs_in_the_interior() {
    assert_eq!(
        exact_crossing_kind(Some(-1.0), Some(1.0)),
        Some(AltitudeCrossingKind::Ascending)
    );
    assert_eq!(
        exact_crossing_kind(Some(1.0), Some(-1.0)),
        Some(AltitudeCrossingKind::Descending)
    );
    assert_eq!(exact_crossing_kind(Some(1.0), Some(1.0)), None);
    assert_eq!(exact_crossing_kind(Some(-1.0), Some(-1.0)), None);
}

#[test]
fn search_boundary_zero_uses_the_available_one_sided_sign() {
    assert_eq!(
        exact_crossing_kind(None, Some(1.0)),
        Some(AltitudeCrossingKind::Ascending)
    );
    assert_eq!(
        exact_crossing_kind(Some(1.0), None),
        Some(AltitudeCrossingKind::Descending)
    );
    assert_eq!(exact_crossing_kind(None, None), None);
}

#[test]
fn exact_derivative_zero_requires_two_sided_motion_reversal() {
    assert_eq!(
        exact_extremum_kind(Some(1.0), Some(-1.0)),
        Some(AltitudeExtremumKind::Maximum)
    );
    assert_eq!(
        exact_extremum_kind(Some(-1.0), Some(1.0)),
        Some(AltitudeExtremumKind::Minimum)
    );
    assert_eq!(exact_extremum_kind(Some(1.0), Some(1.0)), None);
    assert_eq!(exact_extremum_kind(None, Some(-1.0)), None);
    assert_eq!(exact_extremum_kind(Some(1.0), None), None);
}

#[test]
fn near_threshold_sample_without_an_extremum_is_unresolved() {
    let epoch = JulianDate::<TerrestrialTime>::from_julian_day(2_460_000.0).unwrap();
    let samples = [AltitudeSample {
        epoch,
        altitude: 0.001,
    }];
    let state = classify_altitude_threshold(
        &samples,
        &[],
        &[],
        Angle::from_radians(0.0).unwrap(),
        Angle::from_radians(0.01).unwrap(),
    );
    assert!(matches!(state, AltitudeThresholdState::Unresolved { .. }));
}

#[test]
fn meridian_exact_root_requires_a_single_zero_sample_and_a_crossing() {
    assert!(exact_meridian_crossing(1, Some(-1.0), Some(1.0)));
    assert!(exact_meridian_crossing(1, None, Some(1.0)));
    assert!(!exact_meridian_crossing(1, Some(1.0), Some(1.0)));
    assert!(!exact_meridian_crossing(2, Some(-1.0), Some(1.0)));
}

#[test]
fn meridian_pole_is_a_zero_plateau_not_a_transit() {
    assert_eq!(meridian_components_from_angles(PI / 2.0, -1.0), (0.0, 0.0));
    assert_eq!(meridian_components_from_angles(-PI / 2.0, 1.0), (0.0, 0.0));
    assert_eq!(meridian_transit_kind(0.0), None);
    assert_eq!(meridian_transit_kind(1.0), Some(MeridianTransitKind::Upper));
    assert_eq!(
        meridian_transit_kind(-1.0),
        Some(MeridianTransitKind::Lower)
    );
}
