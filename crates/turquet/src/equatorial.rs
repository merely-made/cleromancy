// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

//! Right ascension and declination of a true-ecliptic direction.

use foundation::{
    Direction, JulianDate, Modelled, TerrestrialTime, TrueEclipticEquinoxOfDate,
    TrueEquatorEquinoxOfDate,
};
use orientation;

/// The same direction on the true equator and equinox of date.
///
/// The result's longitude is right ascension and its latitude is
/// declination. The rotation is the true obliquity of
/// [`orientation::true_ecliptic_to_true_equator`], whose model and accuracy
/// the result carries.
pub fn declination_and_right_ascension(
    direction: Direction<TrueEclipticEquinoxOfDate>,
    epoch: JulianDate<TerrestrialTime>,
) -> Modelled<Direction<TrueEquatorEquinoxOfDate>> {
    let rotation = orientation::true_ecliptic_to_true_equator(epoch);
    let (model, accuracy) = (rotation.model(), rotation.accuracy());
    let equatorial = rotation
        .into_value()
        .apply(direction.to_unit_vector())
        .to_direction();
    Modelled::new(equatorial, model, accuracy)
}
