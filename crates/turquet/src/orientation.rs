use foundation::{
    Accuracy, AccuracyEvidence, Angle, Gcrs, JulianDate, Model, Modelled, Rotation,
    TerrestrialTime, TrueEclipticEquinoxOfDate, TrueEquatorEquinoxOfDate,
};

pub const IAU_2006_2000A: Model = Model::new(
    "IAU 2006 precession + IAU 2000A nutation",
    "SOFA 2023-10-11 via sofars 0.6.1",
);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nutation {
    longitude: Angle,
    obliquity: Angle,
}

impl Nutation {
    pub fn longitude(self) -> Angle {
        self.longitude
    }

    pub fn obliquity(self) -> Angle {
        self.obliquity
    }
}

pub fn nutation(epoch: JulianDate<TerrestrialTime>) -> Modelled<Nutation> {
    let (day1, day2) = epoch.parts();
    let (longitude, obliquity) = sofars::pnp::nut06a(day1, day2);
    Modelled::new(
        Nutation {
            longitude: Angle::from_radians(longitude).expect("SOFARS returns a finite angle"),
            obliquity: Angle::from_radians(obliquity).expect("SOFARS returns a finite angle"),
        },
        IAU_2006_2000A,
        conformance_accuracy(),
    )
}

pub fn true_obliquity(epoch: JulianDate<TerrestrialTime>) -> Modelled<Angle> {
    let (day1, day2) = epoch.parts();
    let mean = sofars::pnp::obl06(day1, day2);
    let (_, nutation_in_obliquity) = sofars::pnp::nut06a(day1, day2);
    Modelled::new(
        Angle::from_radians(mean + nutation_in_obliquity)
            .expect("SOFARS returns a finite obliquity"),
        IAU_2006_2000A,
        conformance_accuracy(),
    )
}

pub fn true_ecliptic_to_true_equator(
    epoch: JulianDate<TerrestrialTime>,
) -> Modelled<Rotation<TrueEclipticEquinoxOfDate, TrueEquatorEquinoxOfDate>> {
    let obliquity = true_obliquity(epoch).into_value().radians();
    let (sine, cosine) = obliquity.sin_cos();
    Modelled::new(
        Rotation::from_matrix([[1.0, 0.0, 0.0], [0.0, cosine, -sine], [0.0, sine, cosine]])
            .expect("finite obliquity produces a finite rotation"),
        IAU_2006_2000A,
        conformance_accuracy(),
    )
}

pub fn gcrs_to_true_equator(
    epoch: JulianDate<TerrestrialTime>,
) -> Modelled<Rotation<Gcrs, TrueEquatorEquinoxOfDate>> {
    let (day1, day2) = epoch.parts();
    let matrix = sofars::pnp::pnm06a(day1, day2);
    Modelled::new(
        Rotation::from_matrix(matrix).expect("SOFARS returns a finite rotation matrix"),
        IAU_2006_2000A,
        conformance_accuracy(),
    )
}

fn conformance_accuracy() -> Accuracy {
    Accuracy::new(
        Angle::from_radians(1e-12).expect("positive finite tolerance"),
        AccuracyEvidence::Conformance,
        "IAU SOFA validation vectors, issue 2023-10-11",
        "published nut06a and pnm06a vectors",
    )
    .expect("positive conformance tolerance")
}
