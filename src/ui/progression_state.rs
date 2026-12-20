use cambium::TextInput;

use crate::chart_settings::ChartSettings;
use crate::timing::progressions::{
    ProgressedAngles, ProgressionMethod, ProgressionSettings, SolarArcKind, YearLength,
};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct ProgressionState {
    pub(super) target: TextInput,
    pub(super) method: ProgressionMethod,
    pub(super) year: YearLength,
    pub(super) angles: ProgressedAngles,
    pub(super) solar_arc: SolarArcKind,
}

impl ProgressionState {
    pub(super) fn new() -> Self {
        Self {
            target: TextInput::default(),
            method: ProgressionMethod::SecondaryDayForYear,
            year: YearLength::Tropical,
            angles: ProgressedAngles::SolarArcInLongitude,
            solar_arc: SolarArcKind::TrueSun,
        }
    }

    pub(super) fn settings(&self, chart: &ChartSettings) -> ProgressionSettings {
        ProgressionSettings {
            method: self.method,
            year: self.year,
            angles: self.angles,
            solar_arc: self.solar_arc,
            ..ProgressionSettings::secondary(chart)
        }
    }

    pub(super) fn target(&self, now_ms: i64) -> Result<i64, String> {
        super::transit_state::instant(self.target.text(), now_ms)
    }
}
