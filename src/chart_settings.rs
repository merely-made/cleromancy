// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a chart computes and how. A saved profile is a content-addressed
//! record; every receipt keeps a full copy, so editing or deleting a profile
//! never changes a reading.

use serde::{Deserialize, Serialize};

use crate::aspects_v2::AspectSettings;
use crate::chart::stars::StarSettings;
use crate::chart::zodiac::AyanamsaChoice;

mod presets;
pub use presets::{first_edition_match, modern_western, presets, traditional};

pub const CHART_SETTINGS_SCHEMA: &str = "cleromancy.chart-settings/v1";
/// A saved profile: [`SavedChartSettings`] at `cleromancy://chart-settings/<digest>`.
pub const CHART_SETTINGS_FACET: &str = "cleromancy.chart-settings/v1";
/// The ten bodies of Turquet's apparent pipeline, in chart order.
pub const APPARENT_POINTS: [&str; 10] = [
    "sun", "moon", "mercury", "venus", "mars", "jupiter", "saturn", "uranus", "neptune", "pluto",
];
/// Every chart body in chart order: the ten, then Chiron and the four
/// largest main-belt asteroids from Turquet's fitted tables.
pub const BODY_POINTS: [&str; 15] = [
    "sun", "moon", "mercury", "venus", "mars", "jupiter", "saturn", "uranus", "neptune", "pluto",
    "chiron", "ceres", "pallas", "juno", "vesta",
];
const MAX_LABEL_CHARS: usize = 120;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChartSettings {
    pub schema: String,
    pub label: String,
    pub zodiac: Zodiac,
    pub houses: HouseSettings,
    pub points: PointSettings,
    pub aspects: AspectSettings,
    /// Left out of the record at its default, so earlier records keep their bytes.
    #[serde(default, skip_serializing_if = "ApproximateTime::is_window_only")]
    pub approximate_time: ApproximateTime,
    /// Fixed stars from Turquet's bundled catalogue; left out while off.
    #[serde(default, skip_serializing_if = "StarSettings::is_default")]
    pub stars: StarSettings,
}

/// How an approximate birth time is read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApproximateTime {
    /// The window alone.
    #[default]
    WindowOnly,
    /// The window, plus a chart at the stated time marked approximate and
    /// the angles at both ends of the window.
    StatedTimeWithWindow,
}

impl ApproximateTime {
    pub const ALL: [Self; 2] = [Self::WindowOnly, Self::StatedTimeWithWindow];

    pub fn is_window_only(&self) -> bool {
        *self == Self::WindowOnly
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::WindowOnly => "Window only",
            Self::StatedTimeWithWindow => "Stated time with window",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Zodiac {
    /// Struct variants throughout: strict decoding then refuses a stray field.
    Tropical {},
    /// A sidereal zodiac: every longitude less the ayanamsa (P7).
    Sidereal { ayanamsa: AyanamsaChoice },
}

impl Zodiac {
    pub fn label(&self) -> String {
        match self {
            Self::Tropical {} => "Tropical".into(),
            Self::Sidereal { ayanamsa } => format!("Sidereal, {}", ayanamsa.label),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HouseSystemChoice {
    WholeSign,
    Equal,
    Placidus,
    Porphyry,
    Koch,
    Regiomontanus,
    Campanus,
    Alcabitius,
    Morinus,
    Topocentric,
    Meridian,
}

impl HouseSystemChoice {
    pub const ALL: [Self; 11] = [
        Self::WholeSign,
        Self::Equal,
        Self::Placidus,
        Self::Porphyry,
        Self::Koch,
        Self::Regiomontanus,
        Self::Campanus,
        Self::Alcabitius,
        Self::Morinus,
        Self::Topocentric,
        Self::Meridian,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::WholeSign => "Whole Sign",
            Self::Equal => "Equal House",
            Self::Placidus => "Placidus",
            Self::Porphyry => "Porphyry",
            Self::Koch => "Koch",
            Self::Regiomontanus => "Regiomontanus",
            Self::Campanus => "Campanus",
            Self::Alcabitius => "Alcabitius",
            Self::Morinus => "Morinus",
            Self::Topocentric => "Topocentric",
            Self::Meridian => "Meridian",
        }
    }

    pub(crate) fn engine(self) -> turquet::houses::HouseSystem {
        use turquet::houses::HouseSystem;
        match self {
            Self::WholeSign => HouseSystem::WholeSign,
            Self::Equal => HouseSystem::Equal,
            Self::Placidus => HouseSystem::Placidus,
            Self::Porphyry => HouseSystem::Porphyry,
            Self::Koch => HouseSystem::Koch,
            Self::Regiomontanus => HouseSystem::Regiomontanus,
            Self::Campanus => HouseSystem::Campanus,
            Self::Alcabitius => HouseSystem::Alcabitius,
            Self::Morinus => HouseSystem::Morinus,
            Self::Topocentric => HouseSystem::Topocentric,
            Self::Meridian => HouseSystem::Meridian,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HouseSettings {
    /// `None` computes no houses.
    pub system: Option<HouseSystemChoice>,
    pub polar_fallback: PolarFallback,
}

/// What to do when the requested system has no answer at this latitude.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PolarFallback {
    Refuse {},
    Use { system: HouseSystemChoice },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PointSettings {
    /// Bodies in chart order.
    pub bodies: Vec<String>,
    // Each point option is left out of the record when off, so earlier
    // records keep their bytes.
    #[serde(default, skip_serializing_if = "is_default")]
    pub node: NodeChoice,
    #[serde(default, skip_serializing_if = "is_default")]
    pub south_nodes: bool,
    #[serde(default, skip_serializing_if = "is_default")]
    pub lilith: LilithChoice,
    #[serde(default, skip_serializing_if = "is_default")]
    pub mean_lilith_longitude: MeanLilithLongitude,
    #[serde(default, skip_serializing_if = "is_default")]
    pub fortune: FortuneChoice,
    #[serde(default, skip_serializing_if = "is_default")]
    pub angles_as_points: bool,
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

/// Which lunar node: the mean node, the true (osculating) node, or both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeChoice {
    #[default]
    Off,
    Mean,
    True,
    Both,
}

/// Which Black Moon Lilith: the mean apogee, the osculating apogee, or both.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LilithChoice {
    #[default]
    Off,
    Mean,
    Osculating,
    Both,
}

/// How the mean apogee's longitude is read; published tables differ.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeanLilithLongitude {
    #[default]
    AlongOrbit,
    ProjectedOnEcliptic,
}

/// Whether the Part of Fortune is drawn, and with which formula at night.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FortuneChoice {
    #[default]
    Off,
    /// Day: ascendant + Moon - Sun; night: ascendant + Sun - Moon.
    BySect,
    DayFormulaAlways,
}

impl NodeChoice {
    pub const ALL: [Self; 4] = [Self::Off, Self::Mean, Self::True, Self::Both];

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "No nodes",
            Self::Mean => "Mean node",
            Self::True => "True node",
            Self::Both => "Both nodes",
        }
    }
}

impl LilithChoice {
    pub const ALL: [Self; 4] = [Self::Off, Self::Mean, Self::Osculating, Self::Both];

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "No Lilith",
            Self::Mean => "Mean Lilith",
            Self::Osculating => "Osculating Lilith",
            Self::Both => "Both Liliths",
        }
    }
}

impl MeanLilithLongitude {
    pub const ALL: [Self; 2] = [Self::AlongOrbit, Self::ProjectedOnEcliptic];

    pub fn label(self) -> &'static str {
        match self {
            Self::AlongOrbit => "Along the orbit",
            Self::ProjectedOnEcliptic => "Projected on the ecliptic",
        }
    }
}

impl FortuneChoice {
    pub const ALL: [Self; 3] = [Self::Off, Self::BySect, Self::DayFormulaAlways];

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "No Part of Fortune",
            Self::BySect => "Part of Fortune by sect",
            Self::DayFormulaAlways => "Part of Fortune, day formula always",
        }
    }
}

impl PointSettings {
    pub fn with_bodies(ids: &[&str]) -> Self {
        Self {
            bodies: ids.iter().map(|id| id.to_string()).collect(),
            ..Self::default()
        }
    }
}

impl ChartSettings {
    pub fn digest(&self) -> String {
        crate::context::canonical_digest(self)
    }

    /// # Errors
    ///
    /// An unknown schema, an empty or overlong name, unknown or unordered
    /// bodies or stars, a star orb over its ceiling, or invalid aspect
    /// settings.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != CHART_SETTINGS_SCHEMA {
            return Err("Unknown chart settings schema".into());
        }
        if self.label.trim().is_empty() || self.label.chars().count() > MAX_LABEL_CHARS {
            return Err("A chart settings profile needs a name of at most 120 characters".into());
        }
        let mut last = None;
        for body in &self.points.bodies {
            let index = BODY_POINTS
                .iter()
                .position(|id| id == body)
                .ok_or_else(|| format!("Unknown chart body {body}"))?;
            if last.is_some_and(|previous| previous >= index) {
                return Err("Chart bodies must be listed once each, in chart order".into());
            }
            last = Some(index);
        }
        if let Zodiac::Sidereal { ayanamsa } = &self.zodiac {
            ayanamsa.validate()?;
        }
        self.stars.validate(turquet::stars::bundled())?;
        self.aspects.validate()
    }
}

/// A profile the person saved. Its address is the digest of its settings, so
/// saving the same settings again only moves its time.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedChartSettings {
    pub settings: ChartSettings,
    pub saved_at_ms: u64,
}

impl SavedChartSettings {
    pub fn address(&self) -> String {
        format!("cleromancy://chart-settings/{}", self.settings.digest())
    }
}
