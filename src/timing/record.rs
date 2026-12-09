// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! What every timing record shares: a content identity, a nonce, natal
//! references the store checks, validation that recomputes the facts through
//! [`crate::recompute::verified_once`], and a work limit so one record's
//! recomputation fits one call of the sandboxed checker.

use serde::Serialize;
use serde::de::DeserializeOwned;

use super::NatalReference;

/// A sealed record that looks from one or two natal readings.
pub trait TimingRecord: Clone + Serialize + DeserializeOwned {
    const FACET: &'static str;
    /// The address path: `cleromancy://<PATH>/<id>`.
    const PATH: &'static str;
    /// The node title's lead, such as `Transits`.
    const TITLE: &'static str;

    fn id(&self) -> &str;
    fn created_at_ms(&self) -> u64;
    /// The natal readings the record names, each checked by the store.
    fn natal(&self) -> Vec<&NatalReference>;

    /// # Errors
    ///
    /// A broken identity or any fact that differs from its recomputation.
    fn validate(&self) -> Result<(), String>;

    fn address(&self) -> String {
        format!("cleromancy://{}/{}", Self::PATH, self.id())
    }

    /// `Transits for Ada`, or `Synastry for Ada and Ben`.
    fn title(&self) -> String {
        let names: Vec<&str> = self
            .natal()
            .iter()
            .map(|natal| natal.subject_label.as_str())
            .collect();
        format!("{} for {}", Self::TITLE, names.join(" and "))
    }
}

/// The canonical digest of a record without its `id`.
///
/// # Panics
///
/// For a value that does not serialize to a JSON object, which no timing
/// record does.
pub fn identity(record: &impl Serialize) -> String {
    let mut value = serde_json::to_value(record).expect("a serializable record");
    value.as_object_mut().expect("a record").remove("id");
    crate::context::canonical_digest(&value)
}

/// A 32-digit hex nonce and an id equal to the record's digest.
pub fn sealed(nonce: &str, id: &str, record: &impl Serialize) -> bool {
    nonce.len() == 32 && nonce.bytes().all(|c| c.is_ascii_hexdigit()) && id == identity(record)
}

/// The work one record may take to recompute, in the units of
/// [`super::sources::work_per_evaluation`]: about 1.4e10 fuel, under three
/// quarters of the 2e10 the sandboxed checker spends on one call.
pub const WORK_LIMIT: u64 = 20_000;

/// Whether a record's work fits: a new record must leave a tenth of the
/// limit spare, so a replay on another device that counts a little more
/// still fits.
///
/// # Errors
///
/// Work over the limit, with what to change.
pub fn within_work_limit(work: u64, sealing: bool) -> Result<(), String> {
    let limit = if sealing {
        WORK_LIMIT / 10 * 9
    } else {
        WORK_LIMIT
    };
    if work <= limit {
        Ok(())
    } else {
        Err(format!(
            "This search is too large to store: it needs {}% of the work one record may take. Choose fewer moving points, fewer natal points or a shorter window.",
            work * 100 / WORK_LIMIT
        ))
    }
}
