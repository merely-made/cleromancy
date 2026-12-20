use std::f64::consts::PI;
use std::marker::PhantomData;

pub use hifitime::Epoch as ScaleAwareEpoch;
use hifitime::{Duration, TimeScale};

const AU_METERS: f64 = 149_597_870_700.0;
const J2000_JD: f64 = 2_451_545.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ValueError {
    NotFinite(&'static str),
    OutOfRange {
        field: &'static str,
        value: f64,
        minimum: f64,
        maximum: f64,
    },
    Negative(&'static str),
    ZeroVector,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TerrestrialTime {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UniversalTime1 {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JulianDate<Scale> {
    day1: f64,
    day2: f64,
    scale: PhantomData<Scale>,
}

impl<Scale> JulianDate<Scale> {
    pub fn from_parts(day1: f64, day2: f64) -> Result<Self, ValueError> {
        require_finite("Julian Date first part", day1)?;
        require_finite("Julian Date second part", day2)?;
        Ok(Self {
            day1,
            day2,
            scale: PhantomData,
        })
    }

    pub fn from_julian_day(day: f64) -> Result<Self, ValueError> {
        require_finite("Julian Date", day)?;
        Self::from_parts(J2000_JD, day - J2000_JD)
    }

    pub fn parts(self) -> (f64, f64) {
        (self.day1, self.day2)
    }

    pub fn day(self) -> f64 {
        self.day1 + self.day2
    }

    pub fn offset_days(self, days: f64) -> Result<Self, ValueError> {
        require_finite("day offset", days)?;
        Self::from_parts(self.day1, self.day2 + days)
    }
}

impl JulianDate<TerrestrialTime> {
    pub fn from_epoch(epoch: ScaleAwareEpoch) -> Self {
        let day = epoch.to_jde_tt_days();
        Self::from_parts(J2000_JD, day - J2000_JD)
            .expect("hifitime epochs produce finite TT Julian Dates")
    }

    pub fn to_epoch(self) -> ScaleAwareEpoch {
        ScaleAwareEpoch::from_jde_in_time_scale(self.day1, TimeScale::TT)
            + Duration::from_days(self.day2)
    }
}

impl JulianDate<UniversalTime1> {
    pub fn from_utc_epoch(epoch: ScaleAwareEpoch, ut1_minus_utc: TimeOffset) -> Self {
        Self::from_parts(
            J2000_JD,
            epoch.to_jde_utc_days() - J2000_JD + ut1_minus_utc.days(),
        )
        .expect("a finite UTC epoch and offset produce a finite UT1 Julian Date")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct TimeOffset(f64);

impl TimeOffset {
    pub fn from_seconds(seconds: f64) -> Result<Self, ValueError> {
        require_finite("time offset", seconds)?;
        Ok(Self(seconds))
    }

    pub fn seconds(self) -> f64 {
        self.0
    }

    pub fn days(self) -> f64 {
        self.0 / 86_400.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Angle(f64);

impl Angle {
    pub fn from_radians(radians: f64) -> Result<Self, ValueError> {
        require_finite("angle", radians)?;
        Ok(Self(radians))
    }

    pub fn from_degrees(degrees: f64) -> Result<Self, ValueError> {
        require_finite("angle", degrees)?;
        Self::from_radians(degrees.to_radians())
    }

    pub fn from_arcseconds(arcseconds: f64) -> Result<Self, ValueError> {
        require_finite("angle", arcseconds)?;
        Self::from_degrees(arcseconds / 3_600.0)
    }

    pub fn radians(self) -> f64 {
        self.0
    }

    pub fn degrees(self) -> f64 {
        self.0.to_degrees()
    }

    pub fn arcseconds(self) -> f64 {
        self.degrees() * 3_600.0
    }

    pub fn abs(self) -> Self {
        Self(self.0.abs())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Longitude(Angle);

impl Longitude {
    pub fn from_radians(radians: f64) -> Result<Self, ValueError> {
        let angle = Angle::from_radians(radians)?;
        Ok(Self(Angle(angle.radians().rem_euclid(2.0 * PI))))
    }

    pub fn from_degrees(degrees: f64) -> Result<Self, ValueError> {
        let angle = Angle::from_degrees(degrees)?;
        Self::from_radians(angle.radians())
    }

    pub fn angle(self) -> Angle {
        self.0
    }

    pub fn radians(self) -> f64 {
        self.0.radians()
    }

    pub fn degrees(self) -> f64 {
        self.0.degrees()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EastLongitude(Angle);

impl EastLongitude {
    pub fn from_radians(radians: f64) -> Result<Self, ValueError> {
        let angle = Angle::from_radians(radians)?;
        let normalized = (angle.radians() + PI).rem_euclid(2.0 * PI) - PI;
        Ok(Self(Angle(normalized)))
    }

    pub fn from_degrees(degrees: f64) -> Result<Self, ValueError> {
        let angle = Angle::from_degrees(degrees)?;
        Self::from_radians(angle.radians())
    }

    pub fn angle(self) -> Angle {
        self.0
    }

    pub fn radians(self) -> f64 {
        self.0.radians()
    }

    pub fn degrees(self) -> f64 {
        self.0.degrees()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Latitude(Angle);

impl Latitude {
    pub fn from_radians(radians: f64) -> Result<Self, ValueError> {
        let angle = Angle::from_radians(radians)?;
        if !(-PI / 2.0..=PI / 2.0).contains(&radians) {
            return Err(ValueError::OutOfRange {
                field: "latitude",
                value: radians,
                minimum: -PI / 2.0,
                maximum: PI / 2.0,
            });
        }
        Ok(Self(angle))
    }

    pub fn from_degrees(degrees: f64) -> Result<Self, ValueError> {
        let angle = Angle::from_degrees(degrees)?;
        Self::from_radians(angle.radians())
    }

    pub fn angle(self) -> Angle {
        self.0
    }

    pub fn radians(self) -> f64 {
        self.0.radians()
    }

    pub fn degrees(self) -> f64 {
        self.0.degrees()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Length(f64);

impl Length {
    pub fn from_meters(meters: f64) -> Result<Self, ValueError> {
        require_finite("length", meters)?;
        Ok(Self(meters))
    }

    pub fn meters(self) -> f64 {
        self.0
    }

    pub fn kilometers(self) -> f64 {
        self.0 / 1_000.0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Distance(Length);

impl Distance {
    pub fn from_meters(meters: f64) -> Result<Self, ValueError> {
        if meters < 0.0 {
            return Err(ValueError::Negative("distance"));
        }
        Ok(Self(Length::from_meters(meters)?))
    }

    pub fn from_kilometers(kilometers: f64) -> Result<Self, ValueError> {
        require_finite("distance", kilometers)?;
        Self::from_meters(kilometers * 1_000.0)
    }

    pub fn from_astronomical_units(astronomical_units: f64) -> Result<Self, ValueError> {
        require_finite("distance", astronomical_units)?;
        Self::from_meters(astronomical_units * AU_METERS)
    }

    pub fn meters(self) -> f64 {
        self.0.meters()
    }

    pub fn kilometers(self) -> f64 {
        self.0.kilometers()
    }

    pub fn astronomical_units(self) -> f64 {
        self.meters() / AU_METERS
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Observer {
    longitude: EastLongitude,
    latitude: Latitude,
    height: Length,
}

impl Observer {
    pub fn new(longitude: EastLongitude, latitude: Latitude, height: Length) -> Self {
        Self {
            longitude,
            latitude,
            height,
        }
    }

    pub fn longitude(self) -> EastLongitude {
        self.longitude
    }

    pub fn latitude(self) -> Latitude {
        self.latitude
    }

    pub fn height(self) -> Length {
        self.height
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Gcrs {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrueEquatorEquinoxOfDate {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrueEclipticEquinoxOfDate {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TopocentricTrueEquatorEquinoxOfDate {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TopocentricHorizon {}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Direction<Frame> {
    longitude: Longitude,
    latitude: Latitude,
    frame: PhantomData<Frame>,
}

impl<Frame> Direction<Frame> {
    pub fn new(longitude: Longitude, latitude: Latitude) -> Self {
        Self {
            longitude,
            latitude,
            frame: PhantomData,
        }
    }

    pub fn longitude(self) -> Longitude {
        self.longitude
    }

    pub fn latitude(self) -> Latitude {
        self.latitude
    }

    pub fn to_unit_vector(self) -> UnitVector<Frame> {
        let longitude = self.longitude.radians();
        let latitude = self.latitude.radians();
        UnitVector {
            components: [
                latitude.cos() * longitude.cos(),
                latitude.cos() * longitude.sin(),
                latitude.sin(),
            ],
            frame: PhantomData,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnitVector<Frame> {
    components: [f64; 3],
    frame: PhantomData<Frame>,
}

impl<Frame> UnitVector<Frame> {
    pub fn new(components: [f64; 3]) -> Result<Self, ValueError> {
        for component in components.iter() {
            require_finite("vector component", *component)?;
        }
        let norm = (components[0] * components[0]
            + components[1] * components[1]
            + components[2] * components[2])
            .sqrt();
        if norm == 0.0 {
            return Err(ValueError::ZeroVector);
        }
        Ok(Self {
            components: [
                components[0] / norm,
                components[1] / norm,
                components[2] / norm,
            ],
            frame: PhantomData,
        })
    }

    pub fn components(self) -> [f64; 3] {
        self.components
    }

    pub fn to_direction(self) -> Direction<Frame> {
        let longitude = Longitude::from_radians(self.components[1].atan2(self.components[0]))
            .expect("finite normalized vector longitude");
        let latitude = Latitude::from_radians(self.components[2].clamp(-1.0, 1.0).asin())
            .expect("finite normalized vector latitude");
        Direction::new(longitude, latitude)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotation<From, To> {
    matrix: [[f64; 3]; 3],
    frames: PhantomData<(From, To)>,
}

impl<From, To> Rotation<From, To> {
    pub(crate) fn from_matrix(matrix: [[f64; 3]; 3]) -> Result<Self, ValueError> {
        for row in matrix.iter() {
            for element in row.iter() {
                require_finite("rotation matrix element", *element)?;
            }
        }
        Ok(Self {
            matrix,
            frames: PhantomData,
        })
    }

    pub fn matrix(self) -> [[f64; 3]; 3] {
        self.matrix
    }

    pub fn apply(self, vector: UnitVector<From>) -> UnitVector<To> {
        let input = vector.components();
        UnitVector::new([
            self.matrix[0][0] * input[0]
                + self.matrix[0][1] * input[1]
                + self.matrix[0][2] * input[2],
            self.matrix[1][0] * input[0]
                + self.matrix[1][1] * input[1]
                + self.matrix[1][2] * input[2],
            self.matrix[2][0] * input[0]
                + self.matrix[2][1] * input[1]
                + self.matrix[2][2] * input[2],
        ])
        .expect("a finite rotation of a unit vector remains nonzero")
    }

    pub fn inverse(self) -> Rotation<To, From> {
        Rotation {
            matrix: [
                [self.matrix[0][0], self.matrix[1][0], self.matrix[2][0]],
                [self.matrix[0][1], self.matrix[1][1], self.matrix[2][1]],
                [self.matrix[0][2], self.matrix[1][2], self.matrix[2][2]],
            ],
            frames: PhantomData,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State<Frame> {
    epoch: JulianDate<TerrestrialTime>,
    direction: Direction<Frame>,
    distance: Distance,
}

impl<Frame> State<Frame> {
    pub fn new(
        epoch: JulianDate<TerrestrialTime>,
        direction: Direction<Frame>,
        distance: Distance,
    ) -> Self {
        Self {
            epoch,
            direction,
            distance,
        }
    }

    pub fn epoch(self) -> JulianDate<TerrestrialTime> {
        self.epoch
    }

    pub fn direction(self) -> Direction<Frame> {
        self.direction
    }

    pub fn distance(self) -> Distance {
        self.distance
    }
}

fn require_finite(field: &'static str, value: f64) -> Result<(), ValueError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(ValueError::NotFinite(field))
    }
}

mod provenance;

pub use self::provenance::{Accuracy, AccuracyEvidence, Model, Modelled};
