use std::convert::Infallible;

use apparent::ApparentBody;
use foundation::{JulianDate, Longitude, Model, TerrestrialTime};
use provider::GeocentricPositionProvider;

pub trait LongitudeSource {
    type Error;

    fn model(&self) -> Model;

    fn data_snapshot(&self) -> Option<&str> {
        None
    }

    fn longitude(&self, epoch: JulianDate<TerrestrialTime>) -> Result<Longitude, Self::Error>;
}

#[derive(Clone, Copy, Debug)]
pub struct BodyLongitude<'a, P: 'a> {
    provider: &'a P,
    body: ApparentBody,
}

impl<'a, P: 'a> BodyLongitude<'a, P> {
    pub fn new(provider: &'a P, body: ApparentBody) -> Self {
        Self { provider, body }
    }

    pub fn body(&self) -> ApparentBody {
        self.body
    }
}

impl<'a, P: GeocentricPositionProvider + 'a> LongitudeSource for BodyLongitude<'a, P> {
    type Error = P::Error;

    fn model(&self) -> Model {
        self.provider.model()
    }

    fn data_snapshot(&self) -> Option<&str> {
        self.provider.data_snapshot()
    }

    fn longitude(&self, epoch: JulianDate<TerrestrialTime>) -> Result<Longitude, Self::Error> {
        self.provider
            .position(self.body, epoch)
            .map(|state| state.direction().longitude())
    }
}

pub const FIXED_TROPICAL_LONGITUDE: Model = Model::new("fixed tropical longitude", "1");

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FixedLongitude(Longitude);

impl FixedLongitude {
    pub fn new(longitude: Longitude) -> Self {
        FixedLongitude(longitude)
    }
}

impl LongitudeSource for FixedLongitude {
    type Error = Infallible;

    fn model(&self) -> Model {
        FIXED_TROPICAL_LONGITUDE
    }

    fn longitude(&self, _epoch: JulianDate<TerrestrialTime>) -> Result<Longitude, Self::Error> {
        Ok(self.0)
    }
}
