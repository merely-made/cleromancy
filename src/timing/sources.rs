use std::cell::RefCell;
use std::collections::HashMap;

use turquet::foundation::{JulianDate, Longitude, Model, TerrestrialTime};
use turquet::longitude::LongitudeSource;
use turquet::lunar_points::{ApogeeLongitude, ApogeeModel, LunarPoint, NodeModel};

use crate::chart::bodies::{BodySource, ChartBody};
use crate::chart::points::Tracked;

pub fn work_per_evaluation(id: &str) -> u64 {
    match id {
        "sun" => 5,
        "mercury" => 10,
        "venus" | "mars" | "jupiter" | "saturn" | "uranus" | "neptune" | "pluto" => 6,
        "chiron" | "ceres" | "pallas" | "juno" | "vesta" => 6,
        _ => 2,
    }
}

pub const FAST_POINTS: [&str; 3] = ["moon", "true_node", "osculating_lilith"];

pub const MOVING_LUNAR_POINTS: [&str; 4] =
    ["mean_node", "true_node", "mean_lilith", "osculating_lilith"];

enum Inner {
    Body(BodySource),
    Lunar(Tracked),
}

pub struct MovingPoint {
    id: String,
    inner: Inner,
    cache: RefCell<HashMap<(u64, u64), Longitude>>,
    evaluations: std::cell::Cell<u64>,
}

impl MovingPoint {
    pub fn new(id: &str) -> Result<Self, String> {
        let inner = if let Some(body) = ChartBody::of(id) {
            Inner::Body(body.source())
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

    pub fn evaluations(&self) -> u64 {
        self.evaluations.get()
    }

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
            Inner::Body(body) => body.longitude(epoch),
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
