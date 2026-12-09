// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! When sealed records recompute their facts. A record's id is the digest
//! of the whole record, so a record this build has recomputed and found
//! equal cannot change: native validation recomputes each identity once per
//! process.
//!
//! The sandboxed checker starts fresh on every call and cannot afford to
//! recompute every stored record on every save (astrology gaps plan Q11).
//! Its whole-graph pass runs [`without_recomputation`], checking identities
//! and references only; its before/after pass runs [`with_admitted`] over
//! the records the admitted graph already held, so only new or changed
//! records are recomputed. Both last for one call, so nothing they skip is
//! remembered.

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;
use std::sync::{Mutex, OnceLock};

/// Identities whose facts this process has recomputed and found equal.
static VERIFIED: OnceLock<Mutex<BTreeSet<String>>> = OnceLock::new();

thread_local! {
    static RECOMPUTE: Cell<bool> = const { Cell::new(true) };
    /// Identities an admitted graph held, for the length of one check.
    static ADMITTED: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
}

/// Run `f` checking identities and references but not recomputing facts.
pub fn without_recomputation<T>(f: impl FnOnce() -> T) -> T {
    struct Restore(bool);
    impl Drop for Restore {
        fn drop(&mut self) {
            RECOMPUTE.with(|flag| flag.set(self.0));
        }
    }
    let _restore = Restore(RECOMPUTE.with(|flag| flag.replace(false)));
    f()
}

/// Run `f` treating these identities as recomputed: the records of a graph
/// that was admitted before. An identity is the digest of the whole record,
/// so the same id in a candidate is the same record.
pub fn with_admitted<T>(ids: BTreeSet<String>, f: impl FnOnce() -> T) -> T {
    struct Restore(BTreeSet<String>);
    impl Drop for Restore {
        fn drop(&mut self) {
            ADMITTED.with(|set| *set.borrow_mut() = std::mem::take(&mut self.0));
        }
    }
    let _restore = Restore(ADMITTED.with(|set| set.replace(ids)));
    f()
}

/// Run `check` once per process for each identity. The id is the digest of
/// the whole record, so a record this build has recomputed cannot change.
///
/// # Errors
///
/// Whatever `check` refuses.
pub fn verified_once(id: &str, check: impl FnOnce() -> Result<(), String>) -> Result<(), String> {
    if !RECOMPUTE.with(Cell::get) || ADMITTED.with(|set| set.borrow().contains(id)) {
        return Ok(());
    }
    let verified = VERIFIED.get_or_init(Default::default);
    if verified.lock().is_ok_and(|set| set.contains(id)) {
        return Ok(());
    }
    check()?;
    if let Ok(mut set) = verified.lock() {
        set.insert(id.to_string());
    }
    Ok(())
}
