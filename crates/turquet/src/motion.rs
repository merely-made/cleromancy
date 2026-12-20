use apparent::{ApparentBody, ApparentError};
use foundation::{JulianDate, Model, TerrestrialTime, ValueError};
use provider::{ANALYTICAL_EPHEMERIS, GeocentricPositionProvider};
use std::error::Error;
use std::fmt;

pub const SAMPLE_HALF_INTERVAL_DAYS: f64 = 0.01;
pub const NEAR_STATION_DEGREES_PER_DAY: f64 = 0.001;

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct LongitudeRate(f64);

impl LongitudeRate {
    pub fn from_degrees_per_day(value: f64) -> Result<Self, ValueError> {
        if !value.is_finite() {
            return Err(ValueError::NotFinite("longitude rate in degrees/day"));
        }
        Ok(Self(value))
    }

    pub fn degrees_per_day(self) -> f64 {
        self.0
    }

    pub fn classification(self) -> MotionClass {
        if self.0.abs() <= NEAR_STATION_DEGREES_PER_DAY {
            MotionClass::NearStation
        } else if self.0 < 0.0 {
            MotionClass::Retrograde
        } else {
            MotionClass::Direct
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionClass {
    Direct,
    Retrograde,
    NearStation,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LongitudeMotion {
    body: ApparentBody,
    epoch: JulianDate<TerrestrialTime>,
    rate: LongitudeRate,
    model: Model,
    data_snapshot: Option<String>,
}

impl LongitudeMotion {
    pub fn body(&self) -> ApparentBody {
        self.body
    }

    pub fn epoch(&self) -> JulianDate<TerrestrialTime> {
        self.epoch
    }

    pub fn rate(&self) -> LongitudeRate {
        self.rate
    }

    pub fn classification(&self) -> MotionClass {
        self.rate.classification()
    }

    pub fn model(&self) -> Model {
        self.model
    }

    pub fn data_snapshot(&self) -> Option<&str> {
        self.data_snapshot.as_deref()
    }

    pub fn sample_interval_days(&self) -> f64 {
        2.0 * SAMPLE_HALF_INTERVAL_DAYS
    }

    pub fn near_station_threshold_degrees_per_day(&self) -> f64 {
        NEAR_STATION_DEGREES_PER_DAY
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum MotionError<E> {
    Provider(E),
    UnresolvableInterval,
    SampleEpochMismatch {
        requested: JulianDate<TerrestrialTime>,
        returned: JulianDate<TerrestrialTime>,
    },
    AmbiguousHalfTurn,
}

impl<E: fmt::Display> fmt::Display for MotionError<E> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MotionError::Provider(error) => write!(f, "motion position sample: {}", error),
            MotionError::UnresolvableInterval => {
                f.write_str("TT epoch cannot resolve motion samples")
            },
            MotionError::SampleEpochMismatch {
                requested,
                returned,
            } => write!(
                f,
                "motion sample requested TT JD {}, provider returned {}",
                requested.day(),
                returned.day()
            ),
            MotionError::AmbiguousHalfTurn => {
                f.write_str("motion samples differ by exactly 180 degrees")
            },
        }
    }
}

impl<E: Error + 'static> Error for MotionError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            MotionError::Provider(error) => Some(error),
            _ => None,
        }
    }
}

pub fn longitude_motion<P: GeocentricPositionProvider + ?Sized>(
    provider: &P,
    body: ApparentBody,
    epoch: JulianDate<TerrestrialTime>,
) -> Result<LongitudeMotion, MotionError<P::Error>> {
    let before_epoch = epoch
        .offset_days(-SAMPLE_HALF_INTERVAL_DAYS)
        .map_err(|_| MotionError::UnresolvableInterval)?;
    let after_epoch = epoch
        .offset_days(SAMPLE_HALF_INTERVAL_DAYS)
        .map_err(|_| MotionError::UnresolvableInterval)?;
    if !epoch.day().is_finite()
        || !(before_epoch.day() < epoch.day() && epoch.day() < after_epoch.day())
    {
        return Err(MotionError::UnresolvableInterval);
    }
    let sample = |at| {
        let state = provider.position(body, at).map_err(MotionError::Provider)?;
        let (requested1, requested2) = at.parts();
        let (returned1, returned2) = state.epoch().parts();
        if (returned1 - requested1) + (returned2 - requested2) != 0.0 {
            return Err(MotionError::SampleEpochMismatch {
                requested: at,
                returned: state.epoch(),
            });
        }
        Ok(state.direction().longitude().degrees())
    };
    let before = sample(before_epoch)?;
    let after = sample(after_epoch)?;
    let delta = (after - before + 180.0).rem_euclid(360.0) - 180.0;
    if delta.abs() == 180.0 {
        return Err(MotionError::AmbiguousHalfTurn);
    }
    Ok(LongitudeMotion {
        body,
        epoch,
        rate: LongitudeRate(delta / (2.0 * SAMPLE_HALF_INTERVAL_DAYS)),
        model: provider.model(),
        data_snapshot: provider.data_snapshot().map(str::to_owned),
    })
}

pub fn analytical_longitude_motion(
    body: ApparentBody,
    epoch: JulianDate<TerrestrialTime>,
) -> Result<LongitudeMotion, MotionError<ApparentError>> {
    longitude_motion(&ANALYTICAL_EPHEMERIS, body, epoch)
}
