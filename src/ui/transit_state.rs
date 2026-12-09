// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Form state for transits from a natal reading.

use cambium::TextInput;
use chrono::{NaiveDate, NaiveDateTime};

use crate::chart_settings::{APPARENT_POINTS, BODY_POINTS, ChartSettings};
use crate::timing::sources::MOVING_LUNAR_POINTS;
use crate::timing::transits::{TransitForm, TransitPlace, TransitSettings};
use crate::timing::utc_instant;

/// Events shown per reading before "Show more".
pub(super) const EVENT_PAGE: usize = 200;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct TransitState {
    /// UTC `YYYY-MM-DD HH:MM`; empty for now.
    pub(super) at: TextInput,
    /// UTC `YYYY-MM-DD` or `YYYY-MM-DD HH:MM`; empty for now.
    pub(super) start: TextInput,
    pub(super) days: TextInput,
    pub(super) step_hours: TextInput,
    pub(super) planet_step_hours: TextInput,
    pub(super) tolerance_seconds: TextInput,
    pub(super) longest_days: TextInput,
    /// Moving point ids, in the order the toggles show them.
    pub(super) moving: Vec<String>,
    pub(super) birthplace_houses: bool,
    /// Events shown for each reading id.
    pub(super) shown: std::collections::BTreeMap<String, usize>,
}

impl TransitState {
    pub(super) fn new() -> Self {
        let defaults = TransitSettings::default();
        Self {
            at: TextInput::default(),
            start: TextInput::default(),
            days: TextInput::new("30"),
            step_hours: TextInput::new(format!("{}", f64::from(defaults.step_seconds) / 3600.0)),
            planet_step_hours: TextInput::new(format!(
                "{}",
                f64::from(defaults.planet_step_seconds) / 3600.0
            )),
            tolerance_seconds: TextInput::new(defaults.tolerance_seconds.to_string()),
            longest_days: TextInput::new(defaults.longest_window_days.to_string()),
            moving: APPARENT_POINTS.iter().map(|id| (*id).to_string()).collect(),
            birthplace_houses: false,
            shown: std::collections::BTreeMap::new(),
        }
    }

    /// Every point a transit can move, bodies first.
    pub(super) fn movable() -> impl Iterator<Item = &'static str> {
        BODY_POINTS
            .iter()
            .chain(MOVING_LUNAR_POINTS.iter())
            .copied()
    }

    pub(super) fn toggle(&mut self, id: &str) {
        if let Some(index) = self.moving.iter().position(|m| m == id) {
            self.moving.remove(index);
        } else {
            self.moving.push(id.into());
            let order: Vec<&str> = Self::movable().collect();
            self.moving
                .sort_by_key(|m| order.iter().position(|o| o == m));
        }
    }

    /// # Errors
    ///
    /// A field that does not parse or settings that do not validate.
    pub(super) fn settings(&self, chart: &ChartSettings) -> Result<TransitSettings, String> {
        if self.moving.is_empty() {
            return Err("Choose at least one moving point".into());
        }
        let seconds = |field: &TextInput| -> Result<u32, String> {
            let hours: f64 = field
                .text()
                .trim()
                .parse()
                .map_err(|_| "A step is a number of hours")?;
            Ok((hours * 3600.0).round() as u32)
        };
        let settings = TransitSettings {
            transiting: self.moving.clone(),
            natal_points: Vec::new(),
            aspects: chart.aspects.clone(),
            step_seconds: seconds(&self.step_hours)?,
            planet_step_seconds: seconds(&self.planet_step_hours)?,
            tolerance_seconds: number(&self.tolerance_seconds, "The interval width")?,
            longest_window_days: number(&self.longest_days, "The longest window")?,
        };
        settings.validate()?;
        Ok(settings)
    }

    /// # Errors
    ///
    /// An instant that does not parse or lies out of range.
    pub(super) fn snapshot(
        &self,
        chart: &ChartSettings,
        birthplace: Option<TransitPlace>,
        now_ms: i64,
    ) -> Result<TransitForm, String> {
        let at = instant(self.at.text(), now_ms)?;
        Ok(TransitForm::Snapshot {
            instant: utc_instant(at)?,
            place: if self.birthplace_houses {
                Some(birthplace.ok_or("This birth has no recorded place for houses")?)
            } else {
                None
            },
            chart: Box::new(chart.clone()),
        })
    }

    /// # Errors
    ///
    /// A start or length that does not parse.
    pub(super) fn search(&self, now_ms: i64) -> Result<TransitForm, String> {
        let start = instant(self.start.text(), now_ms)?;
        let days: u32 = number(&self.days, "The number of days")?;
        Ok(TransitForm::Search {
            start_unix_milliseconds: start,
            end_unix_milliseconds: start + i64::from(days) * 86_400_000,
        })
    }
}

fn number(input: &TextInput, what: &str) -> Result<u32, String> {
    input
        .text()
        .trim()
        .parse()
        .map_err(|_| format!("{what} is a whole number"))
}

/// UTC `YYYY-MM-DD`, `YYYY-MM-DD HH:MM` or `YYYY-MM-DD HH:MM:SS`; empty is now.
pub(super) fn instant(text: &str, now_ms: i64) -> Result<i64, String> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(now_ms);
    }
    let parsed = ["%Y-%m-%d %H:%M:%S", "%Y-%m-%d %H:%M"]
        .iter()
        .find_map(|format| NaiveDateTime::parse_from_str(text, format).ok())
        .or_else(|| {
            NaiveDate::parse_from_str(text, "%Y-%m-%d")
                .ok()
                .and_then(|date| date.and_hms_opt(0, 0, 0))
        })
        .ok_or("Write the UTC time as YYYY-MM-DD HH:MM")?;
    Ok(parsed.and_utc().timestamp_millis())
}
