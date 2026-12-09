// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Chart bodies: the ten of Turquet's apparent pipeline, then Chiron and the
//! four largest main-belt asteroids from its fitted tables (astrology gaps
//! plan P5). Each gives a position with its speed, a longitude source for
//! searches, and its stations.

use turquet::apparent::{APPARENT_BODIES, ApparentBody, ApparentSky};
use turquet::events::{
    ApproachSearch, EventInterval, LongitudeMotion, SearchWindow, StationSearch,
    ecliptic_longitude_stations, longitude_closest_approaches,
};
use turquet::foundation::{
    Angle, JulianDate, Longitude, Model, Modelled, State, TerrestrialTime,
    TrueEclipticEquinoxOfDate,
};
use turquet::longitude::{BodyLongitude, FixedLongitude, LongitudeSource};
use turquet::minor_body::{MinorBody, MinorBodyLongitude, named};
use turquet::motion;
use turquet::provider::{ANALYTICAL_EPHEMERIS, AnalyticalEphemeris};

use crate::chart_settings::BODY_POINTS;

#[derive(Clone, Copy)]
pub enum ChartBody {
    Apparent(ApparentBody),
    Minor(&'static MinorBody),
}

/// A chart body's longitude, for any search that takes a source.
pub enum BodySource {
    Apparent(BodyLongitude<'static, AnalyticalEphemeris>),
    Minor(MinorBodyLongitude),
}

impl LongitudeSource for BodySource {
    type Error = String;

    fn model(&self) -> Model {
        match self {
            Self::Apparent(source) => source.model(),
            Self::Minor(source) => source.model(),
        }
    }

    fn longitude(&self, epoch: JulianDate<TerrestrialTime>) -> Result<Longitude, String> {
        match self {
            Self::Apparent(source) => source.longitude(epoch).map_err(|e| e.to_string()),
            Self::Minor(source) => source.longitude(epoch).map_err(|e| e.to_string()),
        }
    }
}

impl ChartBody {
    /// The body a chart point id names, if it is one.
    pub fn of(id: &str) -> Option<Self> {
        let index = BODY_POINTS.iter().position(|body| *body == id)?;
        APPARENT_BODIES
            .get(index)
            .copied()
            .map(Self::Apparent)
            .or_else(|| named(id).map(Self::Minor))
    }

    pub fn source(self) -> BodySource {
        match self {
            Self::Apparent(body) => {
                BodySource::Apparent(BodyLongitude::new(&ANALYTICAL_EPHEMERIS, body))
            },
            Self::Minor(body) => BodySource::Minor(MinorBodyLongitude(body)),
        }
    }

    /// The apparent state and its longitude speed in degrees a day.
    ///
    /// # Errors
    ///
    /// An epoch outside the body's model.
    pub fn position(
        self,
        sky: ApparentSky,
    ) -> Result<(Modelled<State<TrueEclipticEquinoxOfDate>>, f64), String> {
        match self {
            Self::Apparent(body) => {
                let position = sky.position(body).map_err(|e| e.to_string())?;
                let rate = motion::analytical_longitude_motion(body, sky.epoch())
                    .map_err(|e| e.to_string())?;
                Ok((position, rate.rate().degrees_per_day()))
            },
            Self::Minor(body) => {
                let position = body.position(sky).map_err(|e| e.to_string())?;
                let rate = body
                    .longitude_rate(sky.epoch())
                    .map_err(|e| e.to_string())?;
                Ok((position, rate))
            },
        }
    }

    /// Whether the body ever stands still: every one but the Sun and Moon.
    pub fn stations_ever(self) -> bool {
        !matches!(
            self,
            Self::Apparent(ApparentBody::Sun) | Self::Apparent(ApparentBody::Moon)
        )
    }

    /// Each station in `window`, as the interval that holds it and the
    /// motion after it. A minor body's stations are the turns of its
    /// longitude against a fixed degree: their rate is its speed.
    ///
    /// # Errors
    ///
    /// A span the search refuses, or an epoch outside the body's model.
    pub fn stations(
        self,
        window: SearchWindow,
        span_days: f64,
    ) -> Result<Vec<(EventInterval, LongitudeMotion)>, String> {
        match self {
            Self::Apparent(body) => {
                let search = StationSearch::new(window, span_days).map_err(|e| e.to_string())?;
                Ok(
                    ecliptic_longitude_stations(&ANALYTICAL_EPHEMERIS, body, search)
                        .map_err(|e| e.to_string())?
                        .iter()
                        .map(|station| (station.interval(), station.motion_after()))
                        .collect(),
                )
            },
            Self::Minor(body) => {
                let search = ApproachSearch::new(window, span_days).map_err(|e| e.to_string())?;
                let still =
                    FixedLongitude::new(Longitude::from_degrees(0.0).expect("zero is a longitude"));
                let zero = Angle::from_degrees(0.0).expect("zero is an angle");
                Ok(
                    longitude_closest_approaches(&MinorBodyLongitude(body), &still, zero, search)
                        .map_err(|e| e.to_string())?
                        .iter()
                        .map(|turn| (turn.interval(), turn.motion_after()))
                        .collect(),
                )
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tt(day: f64) -> JulianDate<TerrestrialTime> {
        JulianDate::from_julian_day(day).unwrap()
    }

    #[test]
    fn every_chart_point_id_names_a_body() {
        for id in BODY_POINTS {
            assert!(ChartBody::of(id).is_some(), "{id}");
        }
        assert!(ChartBody::of("mean_node").is_none());
        assert!(!ChartBody::of("moon").unwrap().stations_ever());
        assert!(ChartBody::of("chiron").unwrap().stations_ever());
    }

    #[test]
    fn chirons_stations_in_2024_turn_its_speed() {
        let chiron = ChartBody::of("chiron").unwrap();
        // 2024-01-01 to 2025-01-01 TT.
        let window = SearchWindow::new(tt(2_460_310.5), tt(2_460_676.5), 1.0, 1e-4).unwrap();
        let stations = chiron.stations(window, 1.0 / 24.0).unwrap();
        let turns: Vec<_> = stations.iter().map(|(_, turn)| *turn).collect();
        assert_eq!(
            turns,
            [LongitudeMotion::Retrograde, LongitudeMotion::Direct]
        );
        for (interval, turn) in stations {
            let speed = |offset: f64| {
                let sky = ApparentSky::at(tt(interval.midpoint().day() + offset));
                chiron.position(sky).unwrap().1
            };
            let (before, after) = (speed(-5.0), speed(5.0));
            match turn {
                LongitudeMotion::Retrograde => assert!(before > 0.0 && after < 0.0),
                LongitudeMotion::Direct => assert!(before < 0.0 && after > 0.0),
            }
        }
    }
}
