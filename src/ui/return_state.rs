// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Form state for solar and lunar returns.

use cambium::TextInput;

use crate::chart_settings::ChartSettings;
use crate::timing::returns::{ReturnBody, ReturnPlace, ReturnSearch, ReturnSettings, ReturnTarget};
use crate::timing::transits::TransitPlace;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct ReturnState {
    /// UTC `YYYY-MM-DD` or `YYYY-MM-DD HH:MM`; empty for now.
    pub(super) around: TextInput,
    pub(super) body: ReturnBody,
    pub(super) target: ReturnTarget,
    pub(super) search: ReturnSearch,
    /// Cast for another place than the birthplace.
    pub(super) elsewhere: bool,
    pub(super) place_label: TextInput,
    /// Decimal degrees, north positive.
    pub(super) latitude: TextInput,
    /// Decimal degrees, east positive.
    pub(super) longitude: TextInput,
    pub(super) tolerance_seconds: TextInput,
}

impl ReturnState {
    pub(super) fn new() -> Self {
        Self {
            around: TextInput::default(),
            body: ReturnBody::Sun,
            target: ReturnTarget::Tropical,
            search: ReturnSearch::NextAfter,
            elsewhere: false,
            place_label: TextInput::default(),
            latitude: TextInput::default(),
            longitude: TextInput::default(),
            tolerance_seconds: TextInput::new("1"),
        }
    }

    /// # Errors
    ///
    /// A place or tolerance that does not parse.
    pub(super) fn settings(&self, chart: &ChartSettings) -> Result<ReturnSettings, String> {
        let microdegrees = |field: &TextInput, limit: f64, name: &str| -> Result<i32, String> {
            let value: f64 = field
                .text()
                .trim()
                .parse()
                .map_err(|_| format!("Enter the {name} in decimal degrees"))?;
            if value.abs() > limit {
                return Err(format!("The {name} runs to {limit} degrees either way"));
            }
            Ok((value * 1e6).round() as i32)
        };
        let place = if self.elsewhere {
            ReturnPlace::Other {
                place: TransitPlace {
                    label: self.place_label.text().trim().to_string(),
                    latitude_microdegrees: microdegrees(&self.latitude, 90.0, "latitude")?,
                    longitude_microdegrees: microdegrees(&self.longitude, 180.0, "longitude")?,
                },
            }
        } else {
            ReturnPlace::Natal
        };
        let tolerance_seconds = self
            .tolerance_seconds
            .text()
            .trim()
            .parse()
            .map_err(|_| "Enter the interval width in whole seconds".to_string())?;
        Ok(ReturnSettings {
            target: self.target,
            search: self.search,
            place,
            tolerance_seconds,
            ..ReturnSettings::new(self.body, chart)
        })
    }

    /// # Errors
    ///
    /// A date that does not parse.
    pub(super) fn around(&self, now_ms: i64) -> Result<i64, String> {
        super::transit_state::instant(self.around.text(), now_ms)
    }
}
