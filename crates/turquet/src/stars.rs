// Copyright 2026 Turquet contributors
// SPDX-License-Identifier: MIT

//! Apparent places of catalogue stars.
//!
//! SOFA `atci13` carries a star's J2000.0 catalogue place to the geocentric
//! CIRS place of date: space motion, parallax, light deflection by the Sun,
//! annual aberration, and IAU 2006/2000A precession-nutation. Subtracting
//! the equation of the origins gives right ascension from the true equinox;
//! the true obliquity then rotates the direction onto the true ecliptic of
//! date, the frame of every chart point. Diurnal aberration and refraction
//! are left out, as for the bodies.
//!
//! Turquet holds the pipeline and the catalogue reader; which stars matter
//! is the consumer's choice.

use foundation::{
    Accuracy, AccuracyEvidence, Angle, Direction, JulianDate, Latitude, Longitude, Model, Modelled,
    TerrestrialTime, TrueEclipticEquinoxOfDate, TrueEquatorEquinoxOfDate,
};
use longitude::LongitudeSource;
use orientation;
use std::convert::Infallible;
use std::sync::OnceLock;

pub mod catalogue;

pub use self::catalogue::{Astrometry, Catalogue, CatalogueError, Star};

/// The model behind every star place.
pub const STAR_ASTROMETRY: Model = Model::new(
    "SOFA atci13 star astrometry, equation of the origins, IAU 2006 true ecliptic",
    "SOFA 2023-10-11 via sofars 0.6.1",
);

/// The bundled catalogue, `bsc5`: the Yale Bright Star Catalogue, 5th
/// revised edition (VizieR V/50), to visual magnitude 5.00, with names from
/// the IAU Catalog of Star Names. `scripts/build_bsc5.py` writes it.
///
/// # Panics
///
/// Never: the file is checked in and read by the tests.
pub fn bundled() -> &'static Catalogue {
    static BUNDLED: OnceLock<Catalogue> = OnceLock::new();
    BUNDLED.get_or_init(|| {
        Catalogue::parse(include_str!("../data/stars/bsc5.tsv"))
            .expect("the bundled star catalogue parses")
    })
}

/// A star's apparent geocentric direction on two frames of date.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ApparentStar {
    /// On the true ecliptic and equinox of date: the chart frame.
    pub ecliptic: Direction<TrueEclipticEquinoxOfDate>,
    /// On the true equator and equinox of date: right ascension and declination.
    pub equator: Direction<TrueEquatorEquinoxOfDate>,
}

/// The apparent place of a star at a TT epoch (read as TDB, a difference
/// under two milliseconds).
///
/// # Panics
///
/// Never: SOFA returns finite angles for finite catalogue values.
pub fn apparent_place(star: &Star, epoch: JulianDate<TerrestrialTime>) -> Modelled<ApparentStar> {
    let (day1, day2) = epoch.parts();
    let at = star.j2000();
    let (cirs_ra, declination, origins) = ::sofars::astro::atci13(
        at.right_ascension,
        at.declination,
        at.right_ascension_rate,
        at.declination_rate,
        at.parallax,
        at.radial_velocity,
        day1,
        day2,
    );
    let equator = Direction::<TrueEquatorEquinoxOfDate>::new(
        Longitude::from_radians(cirs_ra - origins).expect("SOFA returns a finite right ascension"),
        Latitude::from_radians(declination).expect("SOFA returns a physical declination"),
    );
    let ecliptic = orientation::true_ecliptic_to_true_equator(epoch)
        .into_value()
        .inverse()
        .apply(equator.to_unit_vector())
        .to_direction();
    Modelled::new(
        ApparentStar { ecliptic, equator },
        STAR_ASTROMETRY,
        conformance_accuracy(),
    )
}

/// The pipeline's agreement with SOFA; the catalogue's own astrometric
/// error is separate and is the catalogue's to state.
///
/// # Panics
///
/// Never: the tolerance is a positive constant.
pub fn conformance_accuracy() -> Accuracy {
    Accuracy::new(
        Angle::from_radians(1e-11).expect("positive finite tolerance"),
        AccuracyEvidence::Conformance,
        "IAU SOFA validation vectors, issue 2023-10-11",
        "published atci13 vector through apparent_place; excludes catalogue error",
    )
    .expect("positive conformance tolerance")
}

/// A star's apparent longitude, for event searches.
#[derive(Clone, Copy, Debug)]
pub struct StarLongitude<'a>(pub &'a Star);

impl<'a> LongitudeSource for StarLongitude<'a> {
    type Error = Infallible;

    fn model(&self) -> Model {
        STAR_ASTROMETRY
    }

    fn longitude(&self, epoch: JulianDate<TerrestrialTime>) -> Result<Longitude, Self::Error> {
        Ok(apparent_place(self.0, epoch)
            .into_value()
            .ecliptic
            .longitude())
    }
}
