use apparent::{apparent_from, ApparentSky};
use foundation::{
    Accuracy, AccuracyEvidence, Angle, Direction, JulianDate, Latitude, Longitude, Model,
    Modelled, State, TerrestrialTime, TrueEclipticEquinoxOfDate,
};
use longitude::LongitudeSource;
use std::fmt;

mod ceres;
mod chiron;
mod juno;
mod pallas;
mod vesta;

const J2000_JD: f64 = 2_451_545.0;
const RANGE_YEARS: (f64, f64) = (1885.0, 2100.0);

pub const FITTED_MINOR_BODY: Model = Model::new(
    "Turquet minor bodies, Chebyshev fits to JPL Horizons vectors",
    "1",
);

pub struct ChebyshevTable {
    pub start_jd_tdb: f64,
    pub segment_days: f64,
    pub degree: usize,
    pub segments: usize,
    pub coefficients: &'static [f32],
}

impl ChebyshevTable {
    fn position(&self, jd: f64) -> Option<[f64; 3]> {
        let offset = jd - self.start_jd_tdb;
        let span = self.segment_days * self.segments as f64;
        if !(0.0..=span).contains(&offset) {
            return None;
        }
        let index = ((offset / self.segment_days) as usize).min(self.segments - 1);
        let x = 2.0 * (offset - index as f64 * self.segment_days) / self.segment_days - 1.0;
        let terms = self.degree + 1;
        let base = index * 3 * terms;
        let mut out = [0.0; 3];
        for (axis, value) in out.iter_mut().enumerate() {
            let at = base + axis * terms;
            *value = clenshaw(&self.coefficients[at..at + terms], x);
        }
        Some(out)
    }
}

fn clenshaw(coefficients: &[f32], x: f64) -> f64 {
    let (mut next, mut after) = (0.0_f64, 0.0_f64);
    for &c in coefficients.iter().skip(1).rev() {
        let current = 2.0 * x * next - after + f64::from(c);
        after = next;
        next = current;
    }
    x * next - after + f64::from(coefficients[0])
}

pub struct MinorBody {
    pub id: &'static str,
    pub name: &'static str,
    pub designation: &'static str,
    table: &'static ChebyshevTable,
}

pub static CHIRON: MinorBody = MinorBody {
    id: "chiron",
    name: "Chiron",
    designation: "2060",
    table: &chiron::TABLE,
};
pub static CERES: MinorBody = MinorBody {
    id: "ceres",
    name: "Ceres",
    designation: "1",
    table: &ceres::TABLE,
};
pub static PALLAS: MinorBody = MinorBody {
    id: "pallas",
    name: "Pallas",
    designation: "2",
    table: &pallas::TABLE,
};
pub static JUNO: MinorBody = MinorBody {
    id: "juno",
    name: "Juno",
    designation: "3",
    table: &juno::TABLE,
};
pub static VESTA: MinorBody = MinorBody {
    id: "vesta",
    name: "Vesta",
    designation: "4",
    table: &vesta::TABLE,
};

pub static MINOR_BODIES: [&MinorBody; 5] = [&CHIRON, &CERES, &PALLAS, &JUNO, &VESTA];

pub fn named(id: &str) -> Option<&'static MinorBody> {
    MINOR_BODIES.iter().copied().find(|body| body.id == id)
}

#[derive(Clone, Debug, PartialEq)]
pub enum MinorBodyError {
    OutsideTable {
        body: &'static str,
        julian_year: f64,
    },
}

impl fmt::Display for MinorBodyError {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            MinorBodyError::OutsideTable { body, julian_year } => write!(
                formatter,
                "{} is outside its fitted table at Julian year {:.6}",
                body, julian_year
            ),
        }
    }
}

impl ::std::error::Error for MinorBodyError {}

pub fn fitted_accuracy() -> Accuracy {
    Accuracy::new(
        Angle::from_degrees(0.001).expect("positive finite tolerance"),
        AccuracyEvidence::ExternalComparison,
        "NASA/JPL Horizons",
        "five bodies at 149-day steps across 1885-2099; angular only",
    )
    .expect("positive minor-body accuracy")
}

impl MinorBody {
    pub fn heliocentric_icrf(&self, jd: f64) -> Result<[f64; 3], MinorBodyError> {
        let julian_year = 2000.0 + (jd - J2000_JD) / 365.25;
        if julian_year < RANGE_YEARS.0 || julian_year > RANGE_YEARS.1 {
            return Err(MinorBodyError::OutsideTable {
                body: self.id,
                julian_year,
            });
        }
        Ok(self
            .table
            .position(jd)
            .expect("the table covers the supported range with margin"))
    }

    pub fn position(
        &self,
        sky: ApparentSky,
    ) -> Result<Modelled<State<TrueEclipticEquinoxOfDate>>, MinorBodyError> {
        let epoch = sky.epoch();
        let jde = epoch.day();
        self.heliocentric_icrf(jde)?;
        let rotation = ::sofars::coords::ecm06(J2000_JD, jde - J2000_JD);
        let (longitude, latitude, distance) = apparent_from(
            |at| {
                let icrf = self
                    .table
                    .position(at)
                    .expect("the table covers the supported range with margin");
                rotate(&rotation, icrf)
            },
            true,
            jde,
            sky.nutation_longitude(),
        );
        let direction = Direction::new(
            Longitude::from_radians(longitude).expect("fitted longitude is finite"),
            Latitude::from_radians(latitude).expect("fitted latitude is finite and physical"),
        );
        Ok(Modelled::new(
            State::new(epoch, direction, distance),
            FITTED_MINOR_BODY,
            fitted_accuracy(),
        ))
    }
}

impl MinorBody {
    pub fn longitude_rate(
        &self,
        epoch: JulianDate<TerrestrialTime>,
    ) -> Result<f64, MinorBodyError> {
        let step = ::motion::SAMPLE_HALF_INTERVAL_DAYS;
        let sample = |days: f64| {
            let at = epoch
                .offset_days(days)
                .expect("a finite epoch offset by a finite step is finite");
            self.position(ApparentSky::at(at))
                .map(|state| state.value().direction().longitude().degrees())
        };
        let before = sample(-step)?;
        let after = sample(step)?;
        let delta = (after - before + 180.0).rem_euclid(360.0) - 180.0;
        Ok(delta / (2.0 * step))
    }
}

fn rotate(matrix: &[[f64; 3]; 3], vector: [f64; 3]) -> [f64; 3] {
    let mut out = [0.0; 3];
    for (row, value) in matrix.iter().zip(out.iter_mut()) {
        *value = row[0] * vector[0] + row[1] * vector[1] + row[2] * vector[2];
    }
    out
}

#[derive(Clone, Copy)]
pub struct MinorBodyLongitude(pub &'static MinorBody);

impl LongitudeSource for MinorBodyLongitude {
    type Error = MinorBodyError;

    fn model(&self) -> Model {
        FITTED_MINOR_BODY
    }

    fn longitude(&self, epoch: JulianDate<TerrestrialTime>) -> Result<Longitude, Self::Error> {
        self.0
            .position(ApparentSky::at(epoch))
            .map(|state| state.value().direction().longitude())
    }
}
