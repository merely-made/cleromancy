use super::*;

impl SkyPositionFact {
    pub fn body(&self) -> ApparentBody {
        self.body
    }

    pub fn epoch(&self) -> JulianDate<TerrestrialTime> {
        self.epoch
    }

    pub fn observation(&self) -> &Modelled<Observation> {
        &self.observation
    }
}
