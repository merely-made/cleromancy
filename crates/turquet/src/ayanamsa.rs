// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

//! The general precession in longitude.
//!
//! `p_A` is the IAU 2006 expression (Capitaine, Wallace and Chapront 2003)
//! as SOFA's `p06e` evaluates it, through sofars: the motion of the mean
//! equinox along the moving ecliptic since J2000.0. A degree held fixed
//! against the stars moves forward in tropical longitude by the difference
//! of `p_A` between two epochs.
//!
//! An ayanamsa is data the caller supplies: a value at an epoch carried by
//! that precession, or an author's linear rule. Turquet evaluates either.

use foundation::{Angle, JulianDate, Model, TerrestrialTime};
use orientation;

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

pub const LINEAR_AYANAMSA: Model = Model::new(
    "linear ayanamsa rule over Julian years of TT, 2000.0 at J2000.0",
    "1",
);

/// The equinox a published ayanamsa value is measured from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Equinox {
    Mean,
    True,
}

/// An ayanamsa fixed at one epoch and carried by the general precession.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PrecessedAyanamsa {
    pub reference_epoch: JulianDate<TerrestrialTime>,
    pub value_at_reference: Angle,
    pub published_from: Equinox,
}

impl PrecessedAyanamsa {
    /// IAU 2000A nutation in longitude at the reference epoch when the value
    /// was published from the true equinox, else zero.
    pub fn reference_nutation(&self) -> Angle {
        match self.published_from {
            Equinox::Mean => Angle::from_radians(0.0).expect("zero is finite"),
            Equinox::True => orientation::nutation(self.reference_epoch)
                .value()
                .longitude(),
        }
    }

    /// The mean ayanamsa at `tt`: the published value, less the reference
    /// epoch's nutation when it was a true value, plus the general
    /// precession since then.
    pub fn mean_at(&self, tt: JulianDate<TerrestrialTime>) -> Angle {
        let radians = self.value_at_reference.radians() - self.reference_nutation().radians()
            + precession_between(self.reference_epoch, tt).radians();
        Angle::from_radians(radians).expect("a sum of finite angles is finite")
    }
}

/// An author's linear rule: zero in `zero_year`, growing by `rate_per_year`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinearAyanamsa {
    pub zero_year: f64,
    pub rate_per_year: Angle,
}

impl LinearAyanamsa {
    pub fn at(&self, tt: JulianDate<TerrestrialTime>) -> Angle {
        Angle::from_radians((julian_year(tt) - self.zero_year) * self.rate_per_year.radians())
            .expect("a finite epoch gives a finite ayanamsa")
    }
}

/// The Julian year of a TT epoch, 2000.0 at J2000.0.
pub fn julian_year(tt: JulianDate<TerrestrialTime>) -> f64 {
    2000.0 + (tt.day() - J2000_JD) / 365.25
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

    #[test]
    fn a_true_value_is_reduced_to_the_mean_at_its_own_epoch() {
        let reference = epoch(2_435_553.5);
        let value = Angle::from_degrees(23.25).unwrap();
        let mean = PrecessedAyanamsa {
            reference_epoch: reference,
            value_at_reference: value,
            published_from: Equinox::Mean,
        };
        let true_value = PrecessedAyanamsa {
            published_from: Equinox::True,
            ..mean
        };
        assert_eq!(mean.mean_at(reference).degrees(), 23.25);
        let nutation = true_value.reference_nutation().degrees() * 3600.0;
        assert!(nutation > 16.0 && nutation < 17.5, "{}", nutation);
        let gap =
            (mean.mean_at(reference).degrees() - true_value.mean_at(reference).degrees()) * 3600.0;
        assert!((gap - nutation).abs() < 1e-9);
        let later = epoch(J2000_JD);
        let carried = mean.mean_at(later).degrees() - 23.25;
        assert!((carried - precession_between(reference, later).degrees()).abs() < 1e-12);
    }

    #[test]
    fn a_linear_rule_is_zero_in_its_year_and_grows_at_its_rate() {
        let raman = LinearAyanamsa {
            zero_year: 397.0,
            rate_per_year: Angle::from_arcseconds(151.0 / 3.0).unwrap(),
        };
        let zero = epoch(J2000_JD - 1603.0 * 365.25);
        assert!(raman.at(zero).degrees().abs() < 1e-12);
        assert!((raman.at(epoch(J2000_JD)).degrees() * 3600.0 - 1603.0 * 151.0 / 3.0).abs() < 1e-6);
        assert_eq!(julian_year(epoch(J2000_JD + 365.25)), 2001.0);
    }
}
