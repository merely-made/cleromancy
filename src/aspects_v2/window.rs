// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Aspects over a window of possible birth times: which hold at every
//! sample and which at some, with the smallest and largest deviation seen.
//! Samples are hourly from the window's start, plus its end, so the
//! smallest deviation is an upper bound: an exact moment between two
//! samples is not looked for. No phase is given.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{AspectHit, AspectPoint, AspectSettings, ParallelHit, ParallelKind, cross, derive};

pub const WINDOW_ASPECTS_SCHEMA: &str = "cleromancy.window-aspects/v1";
pub const WINDOW_ASPECTS_METHOD: &str = "cleromancy.aspects/integer-tropical-longitude-orbs/v1 at hourly samples from the window's start and at its end; held throughout or in part; no phase";
pub const WINDOW_SAMPLE_SECONDS: u32 = 3_600;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AspectHold {
    /// Within orb at every sample.
    Whole,
    /// Within orb at some samples only.
    Part,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowAspectHit {
    pub first: String,
    pub second: String,
    pub aspect: String,
    pub exact_microdegrees: u32,
    pub allowed_microdegrees: u32,
    pub holds: AspectHold,
    pub least_deviation_microdegrees: u32,
    pub greatest_deviation_microdegrees: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowParallelHit {
    pub first: String,
    pub second: String,
    pub kind: ParallelKind,
    pub holds: AspectHold,
    pub least_deviation_microdegrees: u32,
    pub greatest_deviation_microdegrees: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowAspectReceipt {
    pub schema: String,
    pub method: String,
    pub chart_digest: String,
    pub sample_seconds: u32,
    pub samples: u32,
    pub hits: Vec<WindowAspectHit>,
    pub parallels: Vec<WindowParallelHit>,
}

#[derive(Clone, Copy)]
struct Tally {
    allowed: u32,
    count: usize,
    least: u32,
    greatest: u32,
}

impl Tally {
    fn add(entry: Option<&mut Self>, allowed: u32, deviation: u32) -> Option<Self> {
        match entry {
            Some(tally) => {
                tally.count += 1;
                tally.least = tally.least.min(deviation);
                tally.greatest = tally.greatest.max(deviation);
                None
            },
            None => Some(Self {
                allowed,
                count: 1,
                least: deviation,
                greatest: deviation,
            }),
        }
    }

    fn holds(self, samples: usize) -> AspectHold {
        if self.count == samples {
            AspectHold::Whole
        } else {
            AspectHold::Part
        }
    }
}

/// Every aspect and parallel found at any sample, in lexical pair order then
/// angle, with how much of the window it holds.
///
/// # Errors
///
/// No samples, invalid settings or a repeated point id.
pub fn window_receipt(
    settings: &AspectSettings,
    chart_digest: String,
    samples: &[Vec<AspectPoint>],
) -> Result<WindowAspectReceipt, String> {
    if samples.is_empty() {
        return Err("Aspects over a window need at least one sample".into());
    }
    let (hits, parallels) = tally(samples.iter().map(|points| derive(settings, points)))?;
    Ok(WindowAspectReceipt {
        schema: WINDOW_ASPECTS_SCHEMA.into(),
        method: WINDOW_ASPECTS_METHOD.into(),
        chart_digest,
        sample_seconds: WINDOW_SAMPLE_SECONDS,
        samples: u32::try_from(samples.len()).map_err(|_| "Too many window samples")?,
        hits,
        parallels,
    })
}

/// Every aspect and parallel from a point of `first` to a point of
/// `second` at any pair of their samples, held at every pair or at some.
///
/// # Errors
///
/// A side without samples, or invalid settings.
pub fn cross_samples(
    settings: &AspectSettings,
    first: &[Vec<AspectPoint>],
    second: &[Vec<AspectPoint>],
    declinations: bool,
) -> Result<(Vec<WindowAspectHit>, Vec<WindowParallelHit>), String> {
    if first.is_empty() || second.is_empty() {
        return Err("Aspects over a window need at least one sample".into());
    }
    tally(first.iter().flat_map(|a| {
        second
            .iter()
            .map(move |b| cross(settings, a, b, declinations))
    }))
}

/// Each sample's hits and parallels, gathered with how many samples held them.
fn tally(
    found: impl Iterator<Item = Result<(Vec<AspectHit>, Vec<ParallelHit>), String>>,
) -> Result<(Vec<WindowAspectHit>, Vec<WindowParallelHit>), String> {
    let mut hits: BTreeMap<(String, String, u32, String), Tally> = BTreeMap::new();
    let mut parallels: BTreeMap<(String, String, u8), Tally> = BTreeMap::new();
    let mut count = 0;
    for sample in found {
        let (found, parallel) = sample?;
        count += 1;
        for hit in found {
            let key = (hit.first, hit.second, hit.exact_microdegrees, hit.aspect);
            if let Some(new) = Tally::add(
                hits.get_mut(&key),
                hit.allowed_microdegrees,
                hit.deviation_microdegrees,
            ) {
                hits.insert(key, new);
            }
        }
        for hit in parallel {
            let key = (hit.first, hit.second, hit.kind as u8);
            if let Some(new) = Tally::add(parallels.get_mut(&key), 0, hit.deviation_microdegrees) {
                parallels.insert(key, new);
            }
        }
    }
    Ok((
        hits.into_iter()
            .map(|((first, second, exact, aspect), tally)| WindowAspectHit {
                first,
                second,
                aspect,
                exact_microdegrees: exact,
                allowed_microdegrees: tally.allowed,
                holds: tally.holds(count),
                least_deviation_microdegrees: tally.least,
                greatest_deviation_microdegrees: tally.greatest,
            })
            .collect(),
        parallels
            .into_iter()
            .map(|((first, second, kind), tally)| WindowParallelHit {
                first,
                second,
                kind: if kind == ParallelKind::Parallel as u8 {
                    ParallelKind::Parallel
                } else {
                    ParallelKind::Contraparallel
                },
                holds: tally.holds(count),
                least_deviation_microdegrees: tally.least,
                greatest_deviation_microdegrees: tally.greatest,
            })
            .collect(),
    ))
}
