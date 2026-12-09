// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Form state for progressions and solar arc directions.

use cambium::TextInput;

use crate::chart_settings::ChartSettings;
use crate::timing::progressions::{
    ProgressedAngles, ProgressionMethod, ProgressionSettings, SolarArcKind, YearLength,
};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct ProgressionState {
    /// UTC `YYYY-MM-DD` or `YYYY-MM-DD HH:MM`; empty for now.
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

    /// The chosen method over the points and aspects of the chart settings.
    pub(super) fn settings(&self, chart: &ChartSettings) -> ProgressionSettings {
        ProgressionSettings {
            method: self.method,
            year: self.year,
            angles: self.angles,
            solar_arc: self.solar_arc,
            ..ProgressionSettings::secondary(chart)
        }
    }

    /// # Errors
    ///
    /// A date that does not parse.
    pub(super) fn target(&self, now_ms: i64) -> Result<i64, String> {
        super::transit_state::instant(self.target.text(), now_ms)
    }
}
