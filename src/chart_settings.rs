use serde::{Deserialize, Serialize};

use crate::aspects_v2::AspectSettings;
use crate::chart::stars::StarSettings;
use crate::chart::zodiac::AyanamsaChoice;

mod presets;
pub use presets::{first_edition_match, modern_western, presets, traditional};

pub const CHART_SETTINGS_SCHEMA: &str = "cleromancy.chart-settings/v1";
pub const CHART_SETTINGS_FACET: &str = "cleromancy.chart-settings/v1";
pub const APPARENT_POINTS: [&str; 10] = [
    "sun", "moon", "mercury", "venus", "mars", "jupiter", "saturn", "uranus", "neptune", "pluto",
];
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
    #[serde(default, skip_serializing_if = "ApproximateTime::is_window_only")]
    pub approximate_time: ApproximateTime,
    #[serde(default, skip_serializing_if = "StarSettings::is_default")]
    pub stars: StarSettings,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApproximateTime {
    #[default]
    WindowOnly,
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
    Tropical {},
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
    pub system: Option<HouseSystemChoice>,
    pub polar_fallback: PolarFallback,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum PolarFallback {
    Refuse {},
    Use { system: HouseSystemChoice },
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PointSettings {
    pub bodies: Vec<String>,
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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeChoice {
    #[default]
    Off,
    Mean,
    True,
    Both,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LilithChoice {
    #[default]
    Off,
    Mean,
    Osculating,
    Both,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeanLilithLongitude {
    #[default]
    AlongOrbit,
    ProjectedOnEcliptic,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FortuneChoice {
    #[default]
    Off,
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
