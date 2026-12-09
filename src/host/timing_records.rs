// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Storage for readings that look from a natal chart to another time. Each
//! record's natal references must match the natal readings they name.

use super::*;
use crate::natal::NATAL_FACET;
use crate::natal_v2::NATAL_V2_FACET;
use crate::timing::composite::CompositeReading;
use crate::timing::progressions::ProgressionReading;
use crate::timing::returns::ReturnReading;
use crate::timing::synastry::SynastryReading;
use crate::timing::transits::TransitReading;
use crate::timing::{NatalReference, TimingRecord};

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
    /// No stored reading of that facet and id, or one without a timed chart.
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

    fn check_references<R: TimingRecord>(&self, record: &R) -> Result<(), String> {
        for natal in record.natal() {
            if self.natal_reference(&natal.facet, &natal.id)? != *natal {
                return Err("The natal reference differs from the reading it names".into());
            }
        }
        Ok(())
    }

    /// # Errors
    ///
    /// A record that does not validate or names no stored natal reading.
    pub fn insert_timing<R: TimingRecord>(&mut self, record: &R) -> Result<NodeKey, HostError> {
        record.validate().map_err(|e| invalid(R::FACET, e))?;
        self.check_references(record)
            .map_err(|e| invalid(R::FACET, e))?;
        let key = self.upsert_node(&record.address(), &record.title(), [R::PATH, "reading"]);
        let value = serde_json::to_value(record).map_err(|e| invalid(R::FACET, e))?;
        self.set_facet(key, R::FACET, value)?;
        Ok(key)
    }

    /// Every record of one kind, validated against its natal readings,
    /// newest first.
    ///
    /// # Errors
    ///
    /// A record at the wrong address, one that no longer validates, or one
    /// whose natal reading is gone or differs.
    pub fn timing_readings<R: TimingRecord>(&self) -> Result<Vec<R>, HostError> {
        let mut records = self.canonical_facet_values(
            R::FACET,
            |record: &R| record.id().to_string(),
            |id| format!("cleromancy://{}/{id}", R::PATH),
        )?;
        for record in &records {
            record.validate().map_err(|e| invalid(R::FACET, e))?;
            self.check_references(record)
                .map_err(|e| invalid(R::FACET, e))?;
        }
        records.sort_by(|a, b| (b.created_at_ms(), b.id()).cmp(&(a.created_at_ms(), a.id())));
        Ok(records)
    }

    /// # Errors
    ///
    /// As [`Self::insert_timing`].
    pub fn insert_transits(&mut self, reading: &TransitReading) -> Result<NodeKey, HostError> {
        self.insert_timing(reading)
    }

    /// # Errors
    ///
    /// As [`Self::timing_readings`].
    pub fn transit_readings(&self) -> Result<Vec<TransitReading>, HostError> {
        self.timing_readings()
    }

    /// The identities of every record whose facts are recomputed through
    /// [`crate::recompute`], read without validating them.
    pub fn recomputed_record_ids(&self) -> Vec<String> {
        let mut ids = Vec::new();
        for (_, facets) in self.graph.facets().iter() {
            for (facet, value) in facets.iter() {
                if (facet.as_str() == crate::natal_v2::NATAL_V2_FACET
                    || crate::timing::TIMING_FACETS.contains(&facet.as_str()))
                    && let Some(id) = value.get("id").and_then(serde_json::Value::as_str)
                {
                    ids.push(id.to_string());
                }
            }
        }
        ids
    }

    /// Every timing record, by kind, for the catalog.
    ///
    /// # Errors
    ///
    /// As [`Self::timing_readings`].
    pub fn timing_catalog(&self) -> Result<crate::timing::TimingCatalog, HostError> {
        Ok(crate::timing::TimingCatalog {
            transits: self.timing_readings()?,
            progressions: self.timing_readings()?,
            returns: self.timing_readings()?,
            synastry: self.timing_readings()?,
            composites: self.timing_readings()?,
        })
    }

    /// Every kind of timing record, for the resident's domain check.
    pub(super) fn validate_timing_records(&self) -> Result<(), HostError> {
        self.timing_readings::<TransitReading>()?;
        self.timing_readings::<ProgressionReading>()?;
        self.timing_readings::<ReturnReading>()?;
        self.timing_readings::<SynastryReading>()?;
        self.timing_readings::<CompositeReading>()?;
        Ok(())
    }
}
