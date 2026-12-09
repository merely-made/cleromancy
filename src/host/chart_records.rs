// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Storage for the chart surface: second-edition natal readings, saved chart
//! settings, and the civil time basis last used for each birth revision.

use super::*;
use crate::chart_settings::{CHART_SETTINGS_FACET, SavedChartSettings};
use crate::civil_time::{CIVIL_TIME_BASIS_FACET, RememberedBasis};
use crate::natal_v2::{NATAL_V2_FACET, NatalReadingV2};

fn invalid(facet: &'static str, reason: impl std::fmt::Display) -> HostError {
    HostError::InvalidStoredFacet {
        facet,
        reason: reason.to_string(),
    }
}

impl<B: Backend> CleromancyHost<B> {
    /// # Errors
    ///
    /// A reading that does not validate.
    pub fn insert_natal_v2(&mut self, reading: &NatalReadingV2) -> Result<NodeKey, HostError> {
        reading.validate().map_err(|e| invalid(NATAL_V2_FACET, e))?;
        let key = self.upsert_node(
            &reading.address(),
            &format!("Natal reading for {}", reading.subject_label),
            ["natal", "reading"],
        );
        let value = serde_json::to_value(reading).map_err(|e| invalid(NATAL_V2_FACET, e))?;
        self.set_facet(key, NATAL_V2_FACET, value)?;
        Ok(key)
    }

    /// Every second-edition reading, validated, newest first.
    ///
    /// # Errors
    ///
    /// A record at the wrong address or one that no longer validates.
    pub fn natal_v2_readings(&self) -> Result<Vec<NatalReadingV2>, HostError> {
        let mut records = self.canonical_facet_values(
            NATAL_V2_FACET,
            |reading: &NatalReadingV2| reading.id.clone(),
            |id| format!("cleromancy://natal-v2/{id}"),
        )?;
        for record in &records {
            record.validate().map_err(|e| invalid(NATAL_V2_FACET, e))?;
        }
        records.sort_by(|a, b| (b.created_at_ms, &b.id).cmp(&(a.created_at_ms, &a.id)));
        Ok(records)
    }

    /// Save a profile. The same settings saved again keep their node and take
    /// the newer time.
    ///
    /// # Errors
    ///
    /// Settings that do not validate.
    pub fn save_chart_settings(
        &mut self,
        saved: &SavedChartSettings,
    ) -> Result<NodeKey, HostError> {
        saved
            .settings
            .validate()
            .map_err(|e| invalid(CHART_SETTINGS_FACET, e))?;
        let key = self.upsert_node(
            &saved.address(),
            &format!("Chart settings: {}", saved.settings.label),
            ["chart-settings"],
        );
        let value = serde_json::to_value(saved).map_err(|e| invalid(CHART_SETTINGS_FACET, e))?;
        self.set_facet(key, CHART_SETTINGS_FACET, value)?;
        Ok(key)
    }

    /// Saved profiles, most recently saved first.
    ///
    /// # Errors
    ///
    /// A profile at the wrong address or one that no longer validates.
    pub fn chart_settings_profiles(&self) -> Result<Vec<SavedChartSettings>, HostError> {
        let mut records = self.canonical_facet_values(
            CHART_SETTINGS_FACET,
            |saved: &SavedChartSettings| saved.settings.digest(),
            |id| format!("cleromancy://chart-settings/{id}"),
        )?;
        for record in &records {
            record
                .settings
                .validate()
                .map_err(|e| invalid(CHART_SETTINGS_FACET, e))?;
        }
        records.sort_by_cached_key(|saved| {
            (
                std::cmp::Reverse(saved.saved_at_ms),
                saved.settings.digest(),
            )
        });
        Ok(records)
    }

    /// Remember the basis used for a birth revision, replacing the last one.
    ///
    /// # Errors
    ///
    /// A record that does not validate.
    pub fn remember_basis(&mut self, record: &RememberedBasis) -> Result<NodeKey, HostError> {
        record
            .validate()
            .map_err(|e| invalid(CIVIL_TIME_BASIS_FACET, e))?;
        let key = self.upsert_node(
            &RememberedBasis::address(&record.birth_revision),
            "Civil time basis",
            ["civil-time-basis"],
        );
        let value = serde_json::to_value(record).map_err(|e| invalid(CIVIL_TIME_BASIS_FACET, e))?;
        self.set_facet(key, CIVIL_TIME_BASIS_FACET, value)?;
        Ok(key)
    }

    /// # Errors
    ///
    /// A record at the wrong address or one that does not validate.
    pub fn remembered_bases(&self) -> Result<Vec<RememberedBasis>, HostError> {
        let records = self.canonical_facet_values(
            CIVIL_TIME_BASIS_FACET,
            |record: &RememberedBasis| record.birth_revision.clone(),
            RememberedBasis::address,
        )?;
        for record in &records {
            record
                .validate()
                .map_err(|e| invalid(CIVIL_TIME_BASIS_FACET, e))?;
        }
        Ok(records)
    }

    /// Whether `id` names a sealed natal reading of either edition.
    pub(super) fn is_natal_reading(&self, id: &str) -> Result<bool, HostError> {
        Ok(self.natal_readings()?.iter().any(|r| r.id == id)
            || self.natal_v2_readings()?.iter().any(|r| r.id == id))
    }
}
