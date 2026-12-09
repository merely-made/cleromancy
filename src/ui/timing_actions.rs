// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Sealing timing records from a stored natal reading.

use super::action::ConsultationAction;
use super::worker::WorkerUpdate;
use crate::consultation::{Consultation, ConsultationError};
use crate::timing::composite::CompositeReading;
use crate::timing::progressions::ProgressionReading;
use crate::timing::returns::ReturnReading;
use crate::timing::synastry::SynastryReading;
use crate::timing::transits::TransitReading;
use crate::timing::{NatalReference, TimingRecord};

fn nonce() -> String {
    let mut nonce = [0u8; 16];
    getrandom::fill(&mut nonce).expect("OS randomness available");
    nonce.iter().map(|b| format!("{b:02x}")).collect()
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

/// Seal against the stored natal reading and store; a refused input is the
/// form's to fix.
fn seal_and_store<B: muniment::Backend, R: TimingRecord>(
    consultation: &mut Consultation<B>,
    (facet, id): (&str, &str),
    seal: impl FnOnce(NatalReference, u64, String) -> Result<R, String>,
) -> Result<WorkerUpdate, ConsultationError> {
    let host = consultation.host_mut_candidate();
    match host
        .natal_reference(facet, id)
        .and_then(|natal| seal(natal, now_ms(), nonce()))
    {
        Ok(record) => {
            host.insert_timing(&record)?;
            Ok(WorkerUpdate::Catalog(consultation.catalog()?))
        },
        Err(message) => Ok(WorkerUpdate::Error {
            catalog: None,
            message,
        }),
    }
}

/// As [`seal_and_store`], for a record that joins two natal readings.
fn seal_pair_and_store<B: muniment::Backend, R: TimingRecord>(
    consultation: &mut Consultation<B>,
    (first, second): (&(String, String), &(String, String)),
    seal: impl FnOnce(NatalReference, NatalReference, u64, String) -> Result<R, String>,
) -> Result<WorkerUpdate, ConsultationError> {
    let host = consultation.host_mut_candidate();
    let sealed = host.natal_reference(&first.0, &first.1).and_then(|a| {
        let b = host.natal_reference(&second.0, &second.1)?;
        seal(a, b, now_ms(), nonce())
    });
    match sealed {
        Ok(record) => {
            host.insert_timing(&record)?;
            Ok(WorkerUpdate::Catalog(consultation.catalog()?))
        },
        Err(message) => Ok(WorkerUpdate::Error {
            catalog: None,
            message,
        }),
    }
}

pub(super) fn execute<B: muniment::Backend>(
    consultation: &mut Consultation<B>,
    action: ConsultationAction,
) -> Result<WorkerUpdate, ConsultationError> {
    match action {
        ConsultationAction::CreateTransits {
            natal_facet,
            natal_id,
            settings,
            form,
        } => seal_and_store(
            consultation,
            (&natal_facet, &natal_id),
            |natal, at, nonce| TransitReading::seal(natal, settings, form, at, nonce),
        ),
        ConsultationAction::CreateProgressions {
            natal_facet,
            natal_id,
            settings,
            target_unix_milliseconds,
        } => seal_and_store(
            consultation,
            (&natal_facet, &natal_id),
            |natal, at, nonce| {
                ProgressionReading::seal(natal, settings, target_unix_milliseconds, at, nonce)
            },
        ),
        ConsultationAction::CreateReturn {
            natal_facet,
            natal_id,
            settings,
            around_unix_milliseconds,
        } => seal_and_store(
            consultation,
            (&natal_facet, &natal_id),
            |natal, at, nonce| {
                ReturnReading::seal(natal, settings, around_unix_milliseconds, at, nonce)
            },
        ),
        ConsultationAction::CreateSynastry {
            first,
            second,
            settings,
        } => seal_pair_and_store(consultation, (&first, &second), |a, b, at, nonce| {
            SynastryReading::seal(a, b, settings, at, nonce)
        }),
        ConsultationAction::CreateComposite {
            first,
            second,
            settings,
        } => seal_pair_and_store(consultation, (&first, &second), |a, b, at, nonce| {
            CompositeReading::seal(a, b, settings, at, nonce)
        }),
        _ => unreachable!("only timing actions reach here"),
    }
}
