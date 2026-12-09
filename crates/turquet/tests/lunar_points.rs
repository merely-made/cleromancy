// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

//! Mean lunar node and apogee against the IERS 2003 fundamental arguments,
//! the two apogee readings against each other, and the osculating points
//! held near their mean values. The osculating gate against JPL Horizons
//! waits on its reference data.

extern crate sofars;
extern crate turquet;

use std::f64::consts::{PI, TAU};
use turquet::foundation::{JulianDate, TerrestrialTime};
use turquet::lunar_points::{
    ApogeeLongitude, ApogeeModel, LunarPointError, NodeModel, apogee, ascending_node,
};
use turquet::orientation;

const J2000_JD: f64 = 2_451_545.0;

/// 64 epochs evenly spread over Julian years 1885 to 2099.
fn epochs() -> Vec<JulianDate<TerrestrialTime>> {
    (0..64)
        .map(|i| {
            let year = 1885.0 + 214.0 * f64::from(i) / 63.0;
            JulianDate::from_julian_day(J2000_JD + (year - 2000.0) * 365.25).unwrap()
        })
        .collect()
}

/// The smallest signed difference between two longitudes, in degrees.
fn apart(a: f64, b: f64) -> f64 {
    ((a - b + PI).rem_euclid(TAU) - PI).to_degrees()
}

fn centuries(tt: JulianDate<TerrestrialTime>) -> f64 {
    (tt.day() - J2000_JD) / 36_525.0
}

fn nutation(tt: JulianDate<TerrestrialTime>) -> f64 {
    orientation::nutation(tt).value().longitude().radians()
}

#[test]
fn the_mean_node_matches_iers_faom03() {
    let mut worst = 0.0_f64;
    for tt in epochs() {
        let ours = ascending_node(NodeModel::Mean, tt).unwrap();
        let reference = sofars::fundargs::faom03(centuries(tt)) + nutation(tt);
        let off = apart(ours.value().longitude().radians(), reference).abs();
        assert_eq!(ours.value().latitude().radians(), 0.0);
        worst = worst.max(off);
    }
    println!("mean node worst {worst:.6} degrees");
    assert!(worst < 0.001, "{}", worst);
}

#[test]
fn the_mean_apogee_matches_the_iers_arguments_along_the_orbit() {
    let mut worst = 0.0_f64;
    let mut widest = 0.0_f64;
    for tt in epochs() {
        let t = centuries(tt);
        // L = F + Ω and ϖ = L - l, so the apogee is F + Ω - l + 180°.
        let reference = sofars::fundargs::faf03(t) + sofars::fundargs::faom03(t)
            - sofars::fundargs::fal03(t)
            + PI
            + nutation(tt);
        let along = apogee(ApogeeModel::Mean, ApogeeLongitude::AlongOrbit, tt).unwrap();
        let projected =
            apogee(ApogeeModel::Mean, ApogeeLongitude::ProjectedOnEcliptic, tt).unwrap();
        worst = worst.max(apart(along.value().longitude().radians(), reference).abs());
        widest = widest.max(
            apart(
                along.value().longitude().radians(),
                projected.value().longitude().radians(),
            )
            .abs(),
        );
        assert_eq!(along.value().latitude(), projected.value().latitude());
        assert!(along.value().latitude().degrees().abs() <= 5.146);
    }
    println!("mean apogee worst {worst:.6} degrees; readings differ by up to {widest:.4}");
    assert!(worst < 0.002, "{}", worst);
    assert!(widest > 0.05 && widest < 0.12, "{}", widest);
}

#[test]
fn osculating_points_stay_near_their_mean_values() {
    let (mut node, mut lilith) = (0.0_f64, 0.0_f64);
    for tt in epochs() {
        let mean = ascending_node(NodeModel::Mean, tt).unwrap();
        let true_node = ascending_node(NodeModel::Osculating, tt).unwrap();
        node = node.max(
            apart(
                true_node.value().longitude().radians(),
                mean.value().longitude().radians(),
            )
            .abs(),
        );
        let mean = apogee(ApogeeModel::Mean, ApogeeLongitude::ProjectedOnEcliptic, tt).unwrap();
        let osculating = apogee(
            ApogeeModel::Osculating,
            ApogeeLongitude::ProjectedOnEcliptic,
            tt,
        )
        .unwrap();
        lilith = lilith.max(
            apart(
                osculating.value().longitude().radians(),
                mean.value().longitude().radians(),
            )
            .abs(),
        );
        assert!(osculating.value().latitude().degrees().abs() <= 5.4);
    }
    println!("osculating node within {node:.3} and apogee within {lilith:.3} degrees of mean");
    // The true node swings about 1.7 degrees about the mean; the osculating
    // apogee up to about 30.
    assert!(node > 0.5 && node < 2.0, "{}", node);
    assert!(lilith > 5.0 && lilith < 35.0, "{}", lilith);
}

#[test]
fn epochs_outside_1885_to_2099_are_refused() {
    for year in [1884.5, 2099.5] {
        let tt = JulianDate::from_julian_day(J2000_JD + (year - 2000.0) * 365.25).unwrap();
        assert!(matches!(
            ascending_node(NodeModel::Mean, tt),
            Err(LunarPointError::OutsideRange { .. })
        ));
        assert!(
            apogee(ApogeeModel::Osculating, ApogeeLongitude::AlongOrbit, tt).is_err()
        );
    }
}
