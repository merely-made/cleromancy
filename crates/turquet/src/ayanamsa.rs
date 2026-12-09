// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

//! The general precession in longitude.
//!
//! `p_A` is the IAU 2006 expression (Capitaine, Wallace and Chapront 2003)
//! as SOFA's `p06e` evaluates it, through sofars: the motion of the mean
//! equinox along the moving ecliptic since J2000.0. A degree held fixed
//! against the stars moves forward in tropical longitude by the difference
//! of `p_A` between two epochs.

use foundation::{Angle, JulianDate, Model, TerrestrialTime};

const J2000_JD: f64 = 2_451_545.0;

pub const IAU2006_GENERAL_PRECESSION: Model = Model::new(
    "IAU 2006 general precession in longitude, p_A of SOFA p06e",
    "1",
);

/// `p_A` at `tt`, measured from J2000.0; negative before it.
pub fn general_precession(tt: JulianDate<TerrestrialTime>) -> Angle {
    let (.., pa, _, _, _) = ::sofars::pnp::p06e(J2000_JD, tt.day() - J2000_JD);
    Angle::from_radians(pa).expect("a finite epoch gives a finite precession")
}

/// The general precession accumulated from `from` to `to`; negative when
/// `to` is earlier.
pub fn precession_between(
    from: JulianDate<TerrestrialTime>,
    to: JulianDate<TerrestrialTime>,
) -> Angle {
    Angle::from_radians(general_precession(to).radians() - general_precession(from).radians())
        .expect("the difference of two finite angles is finite")
}

#[cfg(test)]
mod tests {
    use super::*;
    use precess::precess_ecl_coords;

    fn epoch(day: f64) -> JulianDate<TerrestrialTime> {
        JulianDate::from_julian_day(day).unwrap()
    }

    /// On the ecliptic, Meeus's rigorous reduction (Lieske 1977 angles)
    /// moves a longitude by the general precession alone; its `p` differs
    /// from IAU 2006 by about 0.3 arcseconds a century.
    #[test]
    fn agrees_with_the_meeus_reduction_on_the_ecliptic() {
        let spans = [
            (2_449_778.5, 2_460_736.5),
            (J2000_JD, 2_487_434.5),
            (2_409_542.5, J2000_JD),
        ];
        for &(from, to) in spans.iter() {
            for &longitude in [0.0f64, 1.0, 2.5, 4.0, 5.5].iter() {
                let (moved, _) = precess_ecl_coords(longitude, 0.0, from, to);
                let meeus = (moved - longitude).to_degrees() * 3600.0;
                let iau = precession_between(epoch(from), epoch(to)).degrees() * 3600.0;
                let centuries = (to - from).abs() / 36_525.0;
                assert!(
                    (meeus - iau).abs() < 0.35 * centuries + 0.01,
                    "{} {} {} {}",
                    from,
                    longitude,
                    meeus,
                    iau
                );
            }
        }
        assert_eq!(general_precession(epoch(J2000_JD)).radians(), 0.0);
    }
}
