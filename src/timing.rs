use serde::{Deserialize, Serialize};

use crate::aspects_v2::AspectPoint;
use crate::chart::{ChartOutcome, ChartPlace, ExactChart};
use crate::civil_time::{self, CivilBirth, CivilTimeBasis, OffsetSource, ResolvedInstant};
use crate::natal::{FoldChoice, NATAL_FACET, NatalOutcome, NatalReading};
use crate::natal_houses::HouseOutcome;
use crate::natal_v2::{NATAL_V2_FACET, NatalReadingV2};

pub mod composite;
pub mod progressions;
pub mod record;
pub mod returns;
pub mod search;
pub mod sources;
pub mod synastry;
pub mod transits;

pub use record::{TimingRecord, WORK_LIMIT, identity, sealed, within_work_limit};

pub const TIMING_FACETS: [&str; 5] = [
    transits::TRANSITS_FACET,
    progressions::PROGRESSIONS_FACET,
    returns::RETURNS_FACET,
    synastry::SYNASTRY_FACET,
    composite::COMPOSITE_FACET,
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimingCatalog {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub transits: Vec<transits::TransitReading>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub progressions: Vec<progressions::ProgressionReading>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub returns: Vec<returns::ReturnReading>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub synastry: Vec<synastry::SynastryReading>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub composites: Vec<composite::CompositeReading>,
}

impl TimingCatalog {
    pub fn is_empty(&self) -> bool {
        self.transits.is_empty()
            && self.progressions.is_empty()
            && self.returns.is_empty()
            && self.synastry.is_empty()
            && self.composites.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NatalBirth {
    pub unix_milliseconds: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latitude_microdegrees: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub longitude_microdegrees: Option<i32>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub approximate: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NatalWindow {
    pub start_unix_milliseconds: i64,
    pub end_unix_milliseconds: i64,
    pub points: crate::chart_settings::PointSettings,
    pub ids: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NatalAngles {
    pub ascendant_microdegrees: u32,
    pub midheaven_microdegrees: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cusps_microdegrees: Option<[u32; 12]>,
}

impl NatalAngles {
    fn of(outcome: &HouseOutcome) -> Option<Self> {
        match outcome {
            HouseOutcome::Calculated {
                ascendant_microdegrees,
                midheaven_microdegrees,
                cusps_microdegrees,
                ..
            } => Some(Self {
                ascendant_microdegrees: *ascendant_microdegrees,
                midheaven_microdegrees: *midheaven_microdegrees,
                cusps_microdegrees: Some(*cusps_microdegrees),
            }),
            HouseOutcome::Unavailable { .. } => None,
        }
    }

    fn tropical(mut self, zodiac: &crate::chart::ZodiacReceipt) -> Self {
        if let Some(shift) = crate::chart::zodiac::shift(zodiac) {
            let back = |value: u32| crate::chart::zodiac::more(value, shift);
            self.ascendant_microdegrees = back(self.ascendant_microdegrees);
            self.midheaven_microdegrees = back(self.midheaven_microdegrees);
            self.cusps_microdegrees = self.cusps_microdegrees.map(|cusps| cusps.map(back));
        }
        self
    }
}

fn birth_of(
    facts: &dramatis::birth::BirthFacts,
    unix_milliseconds: i64,
    approximate: bool,
) -> NatalBirth {
    let place = ChartPlace::of_birth(facts);
    NatalBirth {
        unix_milliseconds,
        latitude_microdegrees: place.map(|p| p.latitude_microdegrees),
        longitude_microdegrees: place.map(|p| p.longitude_microdegrees),
        approximate,
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NatalPoint {
    pub id: String,
    pub longitude_microdegrees: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub declination_microdegrees: Option<i32>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NatalReference {
    pub facet: String,
    pub id: String,
    pub persona: String,
    pub subject_label: String,
    pub points: Vec<NatalPoint>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birth: Option<NatalBirth>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub angles: Option<NatalAngles>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<NatalWindow>,
}

impl NatalReference {
    pub fn of_v2(reading: &NatalReadingV2) -> Result<Self, String> {
        let (stated, window) = match &reading.chart.outcome {
            ChartOutcome::Window(window) => (
                window.stated.as_deref().map(|s| &s.chart),
                Some(NatalWindow {
                    start_unix_milliseconds: window.window.start.unix_milliseconds,
                    end_unix_milliseconds: window.window.end.unix_milliseconds,
                    points: reading.settings.points.clone(),
                    ids: window.points.iter().map(|point| point.id.clone()).collect(),
                }),
            ),
            _ => (None, None),
        };
        let (chart, approximate): (&ExactChart, bool) = match (reading.exact(), stated, window) {
            (Some(chart), ..) => (chart, false),
            (None, Some(chart), _) => (chart, true),
            (None, None, Some(window)) => {
                return Ok(Self {
                    facet: NATAL_V2_FACET.into(),
                    id: reading.id.clone(),
                    persona: reading.persona.clone(),
                    subject_label: reading.subject_label.clone(),
                    points: Vec::new(),
                    birth: None,
                    angles: None,
                    window: Some(window),
                });
            },
            (None, None, None) => return Err("Timing needs a natal chart".into()),
        };
        let mut points: Vec<NatalPoint> = chart
            .points
            .iter()
            .map(|point| NatalPoint {
                id: point.id.clone(),
                longitude_microdegrees: point.tropical_longitude_microdegrees,
                declination_microdegrees: Some(point.declination_microdegrees),
            })
            .collect();
        points.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Self {
            facet: NATAL_V2_FACET.into(),
            id: reading.id.clone(),
            persona: reading.persona.clone(),
            subject_label: reading.subject_label.clone(),
            points,
            birth: Some(birth_of(
                &reading.birth.facts,
                chart.instant.unix_milliseconds,
                approximate,
            )),
            angles: NatalAngles::of(&chart.houses.outcome)
                .map(|angles| angles.tropical(&chart.zodiac)),
            window: None,
        })
    }

    pub fn of_v1(reading: &NatalReading) -> Result<Self, String> {
        let NatalOutcome::Calculated {
            chart, resolution, ..
        } = &reading.outcome
        else {
            return Err("Timing needs a calculated natal chart".into());
        };
        let at = chrono::DateTime::parse_from_rfc3339(&resolution.utc)
            .map_err(|e| e.to_string())?
            .timestamp_millis();
        let mut points: Vec<NatalPoint> = chart
            .positions
            .iter()
            .map(|position| NatalPoint {
                id: position.body.clone(),
                longitude_microdegrees: position.longitude_millidegrees * 1000,
                declination_microdegrees: None,
            })
            .collect();
        points.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(Self {
            facet: NATAL_FACET.into(),
            id: reading.id.clone(),
            persona: reading.persona.clone(),
            subject_label: reading.subject_label.clone(),
            points,
            birth: Some(birth_of(&reading.birth.facts, at, false)),
            angles: reading
                .houses
                .as_ref()
                .and_then(|houses| NatalAngles::of(&houses.outcome)),
            window: None,
        })
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.facet != NATAL_FACET && self.facet != NATAL_V2_FACET {
            return Err(format!("{} is not a natal reading", self.facet));
        }
        if self.id.len() != 64 || !self.id.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("A natal reference names its reading by its digest".into());
        }
        match (&self.birth, &self.window) {
            (Some(_), None) if !self.points.is_empty() => {},
            (None, Some(window)) if self.points.is_empty() && self.angles.is_none() => {
                if window.start_unix_milliseconds >= window.end_unix_milliseconds {
                    return Err("A natal window must run forward".into());
                }
            },
            _ => {
                return Err(
                    "A natal reference holds a birth time and its points, or a birth window alone"
                        .into(),
                );
            },
        }
        if self.points.windows(2).any(|pair| pair[0].id >= pair[1].id) {
            return Err("Natal points must be sorted and distinct".into());
        }
        if self
            .points
            .iter()
            .any(|point| point.longitude_microdegrees >= 360_000_000)
        {
            return Err("A natal longitude is out of range".into());
        }
        Ok(())
    }

    pub fn angle_points(&self) -> Vec<(&'static str, u32)> {
        self.angles.map_or_else(Vec::new, |angles| {
            vec![
                ("ascendant", angles.ascendant_microdegrees),
                ("midheaven", angles.midheaven_microdegrees),
            ]
        })
    }

    pub fn has_declinations(&self) -> bool {
        self.points
            .iter()
            .all(|point| point.declination_microdegrees.is_some())
    }

    pub fn aspect_points(&self, chosen: &[String]) -> Result<Vec<AspectPoint>, String> {
        let points: Vec<&NatalPoint> = if chosen.is_empty() {
            self.points.iter().collect()
        } else {
            chosen
                .iter()
                .map(|id| {
                    self.points
                        .iter()
                        .find(|point| &point.id == id)
                        .ok_or_else(|| format!("The natal chart has no point {id}"))
                })
                .collect::<Result<_, _>>()?
        };
        Ok(points
            .into_iter()
            .map(|point| AspectPoint {
                id: point.id.clone(),
                longitude_microdegrees: point.longitude_microdegrees,
                declination_microdegrees: point.declination_microdegrees.unwrap_or(0),
                speed_microdegrees_per_day: None,
            })
            .collect())
    }
}

pub fn utc_instant(unix_milliseconds: i64) -> Result<ResolvedInstant, String> {
    let local = chrono::DateTime::from_timestamp_millis(unix_milliseconds)
        .ok_or("An instant outside the calendar")?
        .naive_utc();
    let birth = CivilBirth {
        local,
        zone: None,
        longitude_microdegrees: None,
    };
    let basis = CivilTimeBasis::ExplicitOffset {
        offset_seconds: 0,
        source: OffsetSource::StatedByPerson,
        note: "UTC".into(),
    };
    civil_time::resolve(&birth, &basis, FoldChoice::Refuse)
}

pub fn in_range(start_unix_milliseconds: i64, end_unix_milliseconds: i64) -> bool {
    start_unix_milliseconds < end_unix_milliseconds
        && utc_instant(start_unix_milliseconds).is_ok_and(|i| i.in_chart_range())
        && utc_instant(end_unix_milliseconds).is_ok_and(|i| i.in_chart_range())
}
