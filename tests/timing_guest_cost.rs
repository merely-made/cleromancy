// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the wasm authority spends on natal and timing records: one natal
//! reading alone, then with each kind of record beside it, against the
//! resident's per-call fuel budget of 2e10 (astrology gaps plan F32).
//! Ignored: it builds the guest.

mod common {
    #[allow(dead_code)]
    pub mod authority_pack {
        include!("common/authority_pack.rs");
    }
}
#[path = "common/natal_v2_fixture.rs"]
mod fixture;
use fixture::*;

use cleromancy::CleromancyHost;
use cleromancy::chart_settings::modern_western;
use cleromancy::natal::FoldChoice;
use cleromancy::natal_v2::NatalReadingV2;
use cleromancy::timing::NatalReference;
use cleromancy::timing::progressions::{ProgressionReading, ProgressionSettings};
use cleromancy::timing::transits::{TransitFacts, TransitForm, TransitReading, TransitSettings};
use kernel::graph::Graph;
use mere_resident::authority_guest::GuestStore;
use mere_resident::domain_registry::Authority;
use muniment::MemoryBackend;

const NONCE: &str = "0123456789abcdef0123456789abcdef";
const DAY: i64 = 86_400_000;

/// The divination guest's runtime, fresh.
fn runtime() -> std::sync::Arc<mere_resident::authority_guest::GuestRuntime> {
    let persona = personae::PersonaId::from_uuid(uuid::Uuid::from_u128(0x4155_5448));
    let root = tempfile::tempdir().unwrap();
    common::authority_pack::install_divination_guest(root.path(), persona);
    let registration = GuestStore::at(root.path(), persona)
        .registrations()
        .remove(0);
    let Authority::Guest(guest) = &registration.authority else {
        unreachable!()
    };
    guest.runtime().unwrap().clone()
}

type Row = (String, (u64, bool));

/// The fuel the guest's before/after check spends admitting `after` over
/// `before`.
fn fuel(before: &Graph, after: &Graph) -> (u64, bool) {
    let runtime = runtime();
    let verdict = runtime.admit(before, after);
    if let Err(e) = &verdict {
        eprintln!(
            "GUEST-COST refusal tail: {}",
            &e[e.len().saturating_sub(400)..]
        );
    }
    (runtime.stats().max_fuel, verdict.is_ok())
}

fn host_with(natal: &[&NatalReadingV2]) -> CleromancyHost<MemoryBackend> {
    let mut host = CleromancyHost::empty(MemoryBackend::new());
    for reading in natal {
        host.insert_natal_v2(reading).unwrap();
    }
    host
}

/// A reading over an unknown birth time added, then the whole-graph pass
/// over both natal readings.
fn window_rows(natal: &NatalReadingV2) -> Vec<Row> {
    let window = fixture::seal(
        birth(
            (2000, 1, 2),
            dramatis::birth::BirthTime::Unknown,
            "America/New_York",
            Some(NEW_YORK),
        ),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap();
    let both = host_with(&[natal, &window]);
    let runtime = runtime();
    let ok = runtime.validate(both.graph()).is_ok();
    vec![
        (
            "+ a reading over an unknown birth time".to_string(),
            fuel(host_with(&[natal]).graph(), both.graph()),
        ),
        (
            "whole-graph pass over both".to_string(),
            (runtime.stats().max_fuel, ok),
        ),
    ]
}

fn search_row(natal: &NatalReadingV2, days: i64, moving: &[&str]) -> Row {
    let reference = NatalReference::of_v2(natal).unwrap();
    let start = 1_735_689_600_000; // 2025-01-01
    let points = reference.points.len();
    let reading = TransitReading::seal(
        reference,
        TransitSettings {
            transiting: moving.iter().map(|id| id.to_string()).collect(),
            ..TransitSettings::default()
        },
        TransitForm::Search {
            start_unix_milliseconds: start,
            end_unix_milliseconds: start + days * DAY,
        },
        1,
        NONCE.into(),
    )
    .unwrap();
    let events = match &reading.facts {
        TransitFacts::Search { events, .. } => events.len(),
        TransitFacts::Snapshot { .. } => 0,
    };
    let mut host = host_with(&[natal]);
    host.insert_timing(&reading).unwrap();
    (
        format!(
            "+ transit search {days} days, {}, {events} events, {points} natal points",
            if moving.is_empty() {
                "ten bodies".to_string()
            } else {
                moving.join(", ")
            }
        ),
        fuel(host_with(&[natal]).graph(), host.graph()),
    )
}

fn progression_row(natal: &NatalReadingV2, years: i64) -> Row {
    let reading = ProgressionReading::seal(
        NatalReference::of_v2(natal).unwrap(),
        ProgressionSettings::secondary(&modern_western()),
        794_070_000_000 + years * 365 * DAY,
        1,
        NONCE.into(),
    )
    .unwrap();
    let mut host = host_with(&[natal]);
    host.insert_timing(&reading).unwrap();
    (
        format!("+ secondary progression at {years} years"),
        fuel(host_with(&[natal]).graph(), host.graph()),
    )
}

#[test]
#[ignore = "builds the wasm guest"]
fn timing_records_against_the_guest_budget() {
    let natal = fixture::seal(
        birth(
            (1995, 3, 1),
            known(12, 0, 0),
            "America/New_York",
            Some(NEW_YORK),
        ),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap();
    let mut rows = vec![(
        "natal alone".to_string(),
        fuel(&Graph::new(), host_with(&[&natal]).graph()),
    )];
    rows.extend(window_rows(&natal));
    rows.push(search_row(&natal, 30, &[]));
    // One moving point each, for its work per evaluation beside a planet's.
    for id in ["jupiter", "chiron", "vesta"] {
        rows.push(search_row(&natal, 365, &[id]));
    }
    rows.extend([25, 90].map(|years| progression_row(&natal, years)));
    for (label, (fuel, ok)) in &rows {
        eprintln!(
            "GUEST-COST {label}: {:.2e} fuel{}",
            *fuel as f64,
            if *ok { "" } else { " (refused)" }
        );
    }
}
