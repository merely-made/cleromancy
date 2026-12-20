use apparent::{self, ApparentBody, ApparentError, ANALYTICAL_APPARENT};
use std::convert::Infallible;

use foundation::{Accuracy, JulianDate, Model, State, TerrestrialTime, TrueEclipticEquinoxOfDate};
use observer::EarthOrientation;

pub trait GeocentricPositionProvider {
    type Error;

    fn model(&self) -> Model;

    fn data_snapshot(&self) -> Option<&str> {
        None
    }

    fn accuracy(&self) -> Option<Accuracy> {
        None
    }

    fn position(
        &self,
        body: ApparentBody,
        epoch: JulianDate<TerrestrialTime>,
    ) -> Result<State<TrueEclipticEquinoxOfDate>, Self::Error>;
}

pub trait EarthOrientationProvider {
    type Error;

    fn authority(&self) -> &str;

    fn data_snapshot(&self) -> &str;

    fn at(&self, epoch: JulianDate<TerrestrialTime>) -> Result<EarthOrientation, Self::Error>;
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConstantOffsetEarthOrientation {
    reference_epoch: JulianDate<TerrestrialTime>,
    reference: EarthOrientation,
}

impl ConstantOffsetEarthOrientation {
    pub fn new(reference_epoch: JulianDate<TerrestrialTime>, reference: EarthOrientation) -> Self {
        Self {
            reference_epoch,
            reference,
        }
    }

    pub fn reference_epoch(&self) -> JulianDate<TerrestrialTime> {
        self.reference_epoch
    }

    pub fn reference(&self) -> &EarthOrientation {
        &self.reference
    }
}

impl EarthOrientationProvider for ConstantOffsetEarthOrientation {
    type Error = Infallible;

    fn authority(&self) -> &str {
        self.reference.authority()
    }

    fn data_snapshot(&self) -> &str {
        self.reference.snapshot()
    }

    fn at(&self, epoch: JulianDate<TerrestrialTime>) -> Result<EarthOrientation, Self::Error> {
        let elapsed_days = epoch.day() - self.reference_epoch.day();
        let ut1 = self
            .reference
            .ut1()
            .offset_days(elapsed_days)
            .expect("finite typed epochs have a finite elapsed interval");
        Ok(EarthOrientation::new(
            ut1,
            self.reference.polar_motion_x(),
            self.reference.polar_motion_y(),
            self.reference.authority(),
            self.reference.snapshot(),
        ))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnalyticalEphemeris;

impl GeocentricPositionProvider for AnalyticalEphemeris {
    type Error = ApparentError;

    fn model(&self) -> Model {
        ANALYTICAL_APPARENT
    }

    fn accuracy(&self) -> Option<Accuracy> {
        Some(apparent::analytical_accuracy())
    }

    fn position(
        &self,
        body: ApparentBody,
        epoch: JulianDate<TerrestrialTime>,
    ) -> Result<State<TrueEclipticEquinoxOfDate>, Self::Error> {
        apparent::position(body, epoch).map(|position| position.into_value())
    }
}

pub const ANALYTICAL_EPHEMERIS: AnalyticalEphemeris = AnalyticalEphemeris;

#[cfg(feature = "verify")]
impl GeocentricPositionProvider for ::verify::JplVerifier {
    type Error = ::verify::VerifyError;

    fn model(&self) -> Model {
        ::verify::JPL_SPK_VERIFIER
    }

    fn data_snapshot(&self) -> Option<&str> {
        Some(self.kernel_snapshot())
    }

    fn position(
        &self,
        body: ApparentBody,
        epoch: JulianDate<TerrestrialTime>,
    ) -> Result<State<TrueEclipticEquinoxOfDate>, Self::Error> {
        self.geocent_apparent_state(&body, epoch)
    }
}
