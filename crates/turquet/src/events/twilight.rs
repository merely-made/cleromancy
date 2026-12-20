use apparent::ApparentBody;
use foundation::{Model, Observer};
use provider::{EarthOrientationProvider, GeocentricPositionProvider};

use super::{
    airless_altitude_crossings, AirlessAltitudeCrossing, AltitudeCrossingError,
    AltitudeCrossingKind, AltitudeCrossingSearch,
};

pub const AIRLESS_SOLAR_TWILIGHT_NAMING: Model =
    Model::new("caller-threshold airless solar twilight naming", "1");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolarTwilightKind {
    Dawn,
    Dusk,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SolarTwilightEvent {
    kind: SolarTwilightKind,
    crossing: AirlessAltitudeCrossing,
    naming_model: Model,
}

impl SolarTwilightEvent {
    pub fn kind(&self) -> SolarTwilightKind {
        self.kind
    }

    pub fn crossing(&self) -> &AirlessAltitudeCrossing {
        &self.crossing
    }

    pub fn naming_model(&self) -> Model {
        self.naming_model
    }
}

pub type SolarTwilightError<P, E> = AltitudeCrossingError<P, E>;

pub fn airless_solar_twilight_events<P, E>(
    positions: &P,
    earth_orientation: &E,
    observer: Observer,
    search: AltitudeCrossingSearch,
) -> Result<Vec<SolarTwilightEvent>, SolarTwilightError<P::Error, E::Error>>
where
    P: GeocentricPositionProvider,
    E: EarthOrientationProvider,
{
    airless_altitude_crossings(
        positions,
        earth_orientation,
        observer,
        ApparentBody::Sun,
        search,
    )
    .map(|crossings| {
        crossings
            .into_iter()
            .map(|crossing| SolarTwilightEvent {
                kind: match crossing.kind() {
                    AltitudeCrossingKind::Ascending => SolarTwilightKind::Dawn,
                    AltitudeCrossingKind::Descending => SolarTwilightKind::Dusk,
                },
                crossing,
                naming_model: AIRLESS_SOLAR_TWILIGHT_NAMING,
            })
            .collect()
    })
}
