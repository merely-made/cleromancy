// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Storage for readings that look from a natal chart to another time. Each
//! record's natal reference must match the natal reading it names.

use super::*;
use crate::natal::NATAL_FACET;
use crate::natal_v2::NATAL_V2_FACET;
use crate::timing::NatalReference;
use crate::timing::transits::{TRANSITS_FACET, TransitReading};

fn invalid(facet: &'static str, reason: impl std::fmt::Display) -> HostError {
    HostError::InvalidStoredFacet {
        facet,
        reason: reason.to_string(),
    }
}

impl<B: Backend> CleromancyHost<B> {
    /// The reference a stored natal reading gives, to compare with a record's.
    ///
    /// # Errors
    ///
    /// No stored reading of that facet and id, or one without an exact chart.
    pub fn natal_reference(&self, facet: &str, id: &str) -> Result<NatalReference, String> {
        let found = match facet {
            NATAL_V2_FACET => self
                .natal_v2_readings()
                .map_err(|e| e.to_string())?
                .into_iter()
                .find(|r| r.id == id)
                .map(|r| NatalReference::of_v2(&r)),
            NATAL_FACET => self
                .natal_readings()
                .map_err(|e| e.to_string())?
                .into_iter()
                .find(|r| r.id == id)
                .map(|r| NatalReference::of_v1(&r)),
            _ => None,
        };
        found.ok_or_else(|| format!("No stored natal reading {id}"))?
    }

    fn check_reference(&self, natal: &NatalReference) -> Result<(), String> {
        if self.natal_reference(&natal.facet, &natal.id)? != *natal {
            return Err("The natal reference differs from the reading it names".into());
        }
        Ok(())
    }

    /// # Errors
    ///
    /// A reading that does not validate or names no stored natal reading.
    pub fn insert_transits(&mut self, reading: &TransitReading) -> Result<NodeKey, HostError> {
        reading.validate().map_err(|e| invalid(TRANSITS_FACET, e))?;
        self.check_reference(&reading.natal)
            .map_err(|e| invalid(TRANSITS_FACET, e))?;
        let key = self.upsert_node(
            &reading.address(),
            &format!("Transits for {}", reading.natal.subject_label),
            ["transits", "reading"],
        );
        let value = serde_json::to_value(reading).map_err(|e| invalid(TRANSITS_FACET, e))?;
        self.set_facet(key, TRANSITS_FACET, value)?;
        Ok(key)
    }

    /// Every transit reading, validated against its natal reading, newest
    /// first.
    ///
    /// # Errors
    ///
    /// A record at the wrong address, one that no longer validates, or one
    /// whose natal reading is gone or differs.
    pub fn transit_readings(&self) -> Result<Vec<TransitReading>, HostError> {
        let mut records = self.canonical_facet_values(
            TRANSITS_FACET,
            |reading: &TransitReading| reading.id.clone(),
            |id| format!("cleromancy://transits/{id}"),
        )?;
        for record in &records {
            record.validate().map_err(|e| invalid(TRANSITS_FACET, e))?;
            self.check_reference(&record.natal)
                .map_err(|e| invalid(TRANSITS_FACET, e))?;
        }
        records.sort_by(|a, b| (b.created_at_ms, &b.id).cmp(&(a.created_at_ms, &a.id)));
        Ok(records)
    }
}
