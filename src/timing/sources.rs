// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Moving points as longitude sources: the ten bodies and the lunar points,
//! each remembering the longitudes it has given, so every search over one
//! window samples a point once per step however many targets it is tried
//! against.

use std::cell::RefCell;
use std::collections::HashMap;

use turquet::apparent::APPARENT_BODIES;
use turquet::foundation::{JulianDate, Longitude, Model, TerrestrialTime};
use turquet::longitude::{BodyLongitude, LongitudeSource};
use turquet::lunar_points::{ApogeeLongitude, ApogeeModel, LunarPoint, NodeModel};
use turquet::provider::ANALYTICAL_EPHEMERIS;

use crate::chart::points::Tracked;
use crate::chart_settings::BODY_POINTS;

/// Lunar points a timing search can move: the nodes and both Liliths.
/// Work for one model evaluation of a point, in units of about 7e5 fuel
/// in the sandboxed checker, measured per point by
/// `tests/timing_guest_cost.rs`: the Moon 1.4e6, the Sun 3.4e6, Mercury
/// 7.3e6 and the other planets 3.9e6 on average.
pub fn work_per_evaluation(id: &str) -> u64 {
    match id {
        "sun" => 5,
        "mercury" => 10,
        "venus" | "mars" | "jupiter" | "saturn" | "uranus" | "neptune" | "pluto" => 6,
        _ => 2,
    }
}

/// Points sampled at the fast step: the Moon and the lunar points whose
/// osculating models swing by degrees within days.
pub const FAST_POINTS: [&str; 3] = ["moon", "true_node", "osculating_lilith"];

pub const MOVING_LUNAR_POINTS: [&str; 4] =
    ["mean_node", "true_node", "mean_lilith", "osculating_lilith"];

#[derive(Clone, Copy)]
enum Inner {
    Body(BodyLongitude<'static, turquet::provider::AnalyticalEphemeris>),
    Lunar(Tracked),
}

/// A moving point with a cache of the longitudes it has given.
pub struct MovingPoint {
    id: String,
    inner: Inner,
    cache: RefCell<HashMap<(u64, u64), Longitude>>,
    evaluations: std::cell::Cell<u64>,
}

impl MovingPoint {
    /// # Errors
    ///
    /// An id that is neither a body nor a moving lunar point.
    pub fn new(id: &str) -> Result<Self, String> {
        let inner = if let Some(index) = BODY_POINTS.iter().position(|body| *body == id) {
            Inner::Body(BodyLongitude::new(
                &ANALYTICAL_EPHEMERIS,
                APPARENT_BODIES[index],
            ))
        } else {
            let point = match id {
                "mean_node" => LunarPoint::AscendingNode(NodeModel::Mean),
                "true_node" => LunarPoint::AscendingNode(NodeModel::Osculating),
                "mean_lilith" => LunarPoint::Apogee(ApogeeModel::Mean, ApogeeLongitude::AlongOrbit),
                "osculating_lilith" => {
                    LunarPoint::Apogee(ApogeeModel::Osculating, ApogeeLongitude::AlongOrbit)
                },
                _ => return Err(format!("{id} cannot move in a timing search")),
            };
            Inner::Lunar(Tracked {
                point,
                opposite: false,
            })
        };
        Ok(Self {
            id: id.into(),
            inner,
            cache: RefCell::new(HashMap::new()),
            evaluations: std::cell::Cell::new(0),
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }

    /// How many times the model has been evaluated, cached or not.
    pub fn evaluations(&self) -> u64 {
        self.evaluations.get()
    }

    /// Microdegrees a day from a central difference of a quarter hour each
    /// way, outside the cache.
    ///
    /// # Errors
    ///
    /// An epoch the model refuses.
    pub fn speed(&self, tt: JulianDate<TerrestrialTime>) -> Result<i64, String> {
        const HALF: f64 = 1.0 / 96.0;
        let at = |offset: f64| {
            JulianDate::from_julian_day(tt.day() + offset)
                .map_err(|e| format!("{e:?}"))
                .and_then(|epoch| self.uncached(epoch))
        };
        let (before, after) = (at(-HALF)?.degrees(), at(HALF)?.degrees());
        let step = (after - before + 180.0).rem_euclid(360.0) - 180.0;
        Ok((step / (2.0 * HALF) * 1e6).round() as i64)
    }

    fn uncached(&self, epoch: JulianDate<TerrestrialTime>) -> Result<Longitude, String> {
        self.evaluations.set(self.evaluations.get() + 1);
        match &self.inner {
            Inner::Body(body) => body.longitude(epoch).map_err(|e| format!("{e:?}")),
            Inner::Lunar(point) => point.longitude(epoch).map_err(|e| e.to_string()),
        }
    }
}

impl LongitudeSource for MovingPoint {
    type Error = String;

    fn model(&self) -> Model {
        match &self.inner {
            Inner::Body(body) => body.model(),
            Inner::Lunar(point) => point.model(),
        }
    }

    fn longitude(&self, epoch: JulianDate<TerrestrialTime>) -> Result<Longitude, String> {
        let (a, b) = epoch.parts();
        let key = (a.to_bits(), b.to_bits());
        if let Some(longitude) = self.cache.borrow().get(&key) {
            return Ok(*longitude);
        }
        let longitude = self.uncached(epoch)?;
        self.cache.borrow_mut().insert(key, longitude);
        Ok(longitude)
    }
}
