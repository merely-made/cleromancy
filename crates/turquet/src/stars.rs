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

pub const STAR_ASTROMETRY: Model = Model::new(
    "SOFA atci13 star astrometry, equation of the origins, IAU 2006 true ecliptic",
    "SOFA 2023-10-11 via sofars 0.6.1",
);

pub fn bundled() -> &'static Catalogue {
    static BUNDLED: OnceLock<Catalogue> = OnceLock::new();
    BUNDLED.get_or_init(|| {
        Catalogue::parse(include_str!("../data/stars/bsc5.tsv"))
            .expect("the bundled star catalogue parses")
    })
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ApparentStar {
    pub ecliptic: Direction<TrueEclipticEquinoxOfDate>,
    pub equator: Direction<TrueEquatorEquinoxOfDate>,
}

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

pub fn conformance_accuracy() -> Accuracy {
    Accuracy::new(
        Angle::from_radians(1e-11).expect("positive finite tolerance"),
        AccuracyEvidence::Conformance,
        "IAU SOFA validation vectors, issue 2023-10-11",
        "published atci13 vector through apparent_place; excludes catalogue error",
    )
    .expect("positive conformance tolerance")
}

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
