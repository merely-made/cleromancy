// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Aspects between chart points: a table of angles, orbs combined per pair,
//! applying or separating from the retained speeds, and declination
//! parallels. All arithmetic is integer microdegrees with floor division, so
//! a receipt replays exactly. v1 aspect editions are untouched.

use serde::{Deserialize, Serialize};

mod orbs;
pub mod window;
pub use orbs::{BUILT_IN_ASPECTS, built_in_rule, major_kind};

pub const ASPECTS_V2_SCHEMA: &str = "cleromancy.aspects/v2";
pub const ASPECTS_V2_METHOD: &str = "cleromancy.aspects/integer-tropical-longitude-orbs/v1; shortest tropical longitude separation; phase from retained speeds, a point without a speed taken as fixed; parallels from retained declinations";
/// Relative speeds slower than this leave the phase indeterminate.
pub const PHASE_THRESHOLD_MICRODEGREES_PER_DAY: i64 = 1_000;
pub const MAX_ORB_MICRODEGREES: u32 = 180_000_000;
const FULL_CIRCLE: i64 = 360_000_000;
const HALF_CIRCLE: i64 = 180_000_000;
/// A point and its derived partner are never paired.
const DERIVED_PARTNERS: [(&str, &str); 4] = [
    ("mean_node", "mean_south_node"),
    ("true_node", "true_south_node"),
    ("ascendant", "descendant"),
    ("midheaven", "imum_coeli"),
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AspectSettings {
    /// Sorted by angle, then id.
    pub aspects: Vec<AspectRule>,
    pub combine: OrbCombine,
    /// Sorted by point id; a point without an entry takes `default_body`.
    pub bodies: Vec<BodyOrb>,
    pub default_body: BodyOrbValue,
    pub nearest_only: bool,
    pub parallels: ParallelSettings,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AspectRule {
    pub id: String,
    pub angle_microdegrees: u32,
    pub orb_microdegrees: u32,
    /// Per-mille scale on the moiety orb; 1000 leaves it as is.
    pub scale_permille: u32,
    pub enabled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrbCombine {
    /// The aspect's own orb.
    AspectOnly,
    /// The aspect's orb times the wider of the two points' widening, per mille.
    AspectWidenedByBody,
    /// The mean of the two points' orbs, times the aspect's scale per mille.
    Moiety,
}

impl OrbCombine {
    pub const ALL: [Self; 3] = [Self::AspectOnly, Self::AspectWidenedByBody, Self::Moiety];

    pub fn label(self) -> &'static str {
        match self {
            Self::AspectOnly => "aspect orb",
            Self::AspectWidenedByBody => "aspect orb widened by body",
            Self::Moiety => "moiety of the two bodies",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BodyOrb {
    pub point: String,
    pub value: BodyOrbValue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BodyOrbValue {
    pub orb_microdegrees: u32,
    pub widening_permille: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParallelSettings {
    pub enabled: bool,
    pub orb_microdegrees: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AspectPhase {
    Applying,
    Separating,
    Exact,
    Indeterminate,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AspectHit {
    pub first: String,
    pub second: String,
    pub aspect: String,
    pub exact_microdegrees: u32,
    pub separation_microdegrees: u32,
    pub deviation_microdegrees: u32,
    pub allowed_microdegrees: u32,
    pub phase: AspectPhase,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParallelKind {
    Parallel,
    Contraparallel,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParallelHit {
    pub first: String,
    pub second: String,
    pub kind: ParallelKind,
    pub deviation_microdegrees: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AspectReceiptV2 {
    pub schema: String,
    pub method: String,
    pub chart_digest: String,
    pub hits: Vec<AspectHit>,
    pub parallels: Vec<ParallelHit>,
}

/// The values an aspect reads from one chart point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AspectPoint {
    pub id: String,
    pub longitude_microdegrees: u32,
    pub declination_microdegrees: i32,
    pub speed_microdegrees_per_day: Option<i64>,
}

impl AspectSettings {
    /// # Errors
    ///
    /// An unsorted, repeated or oversized row.
    pub fn validate(&self) -> Result<(), String> {
        let mut previous: Option<(u32, &str)> = None;
        for rule in &self.aspects {
            if rule.id.trim().is_empty() || !rule.id.bytes().all(|b| b.is_ascii_graphic()) {
                return Err("An aspect needs a printable id".into());
            }
            if rule.angle_microdegrees > MAX_ORB_MICRODEGREES
                || rule.orb_microdegrees > MAX_ORB_MICRODEGREES
            {
                return Err(format!(
                    "Aspect {} needs an angle and orb of at most 180°",
                    rule.id
                ));
            }
            let key = (rule.angle_microdegrees, rule.id.as_str());
            if previous.is_some_and(|p| p >= key) {
                return Err("Aspects must be sorted by angle and id, without repeats".into());
            }
            previous = Some(key);
        }
        if self
            .bodies
            .windows(2)
            .any(|pair| pair[0].point >= pair[1].point)
        {
            return Err("Body orbs must be sorted by point id, without repeats".into());
        }
        let values = self
            .bodies
            .iter()
            .map(|body| body.value)
            .chain([self.default_body]);
        for value in values {
            if value.orb_microdegrees > MAX_ORB_MICRODEGREES || value.widening_permille > 10_000 {
                return Err(
                    "A body orb is at most 180° and a widening at most 10000 per mille".into(),
                );
            }
        }
        if self.parallels.orb_microdegrees > MAX_ORB_MICRODEGREES {
            return Err("The parallel orb is at most 180°".into());
        }
        Ok(())
    }

    fn body(&self, point: &str) -> BodyOrbValue {
        self.bodies
            .binary_search_by(|body| body.point.as_str().cmp(point))
            .map(|index| self.bodies[index].value)
            .unwrap_or(self.default_body)
    }

    /// The largest deviation that counts as a hit for this pair and aspect.
    pub fn allowed_microdegrees(&self, rule: &AspectRule, first: &str, second: &str) -> u32 {
        let (a, b) = (self.body(first), self.body(second));
        let allowed = match self.combine {
            OrbCombine::AspectOnly => u64::from(rule.orb_microdegrees),
            OrbCombine::AspectWidenedByBody => {
                u64::from(rule.orb_microdegrees)
                    * u64::from(a.widening_permille.max(b.widening_permille))
                    / 1000
            },
            OrbCombine::Moiety => {
                (u64::from(a.orb_microdegrees) + u64::from(b.orb_microdegrees)) / 2
                    * u64::from(rule.scale_permille)
                    / 1000
            },
        };
        allowed.min(u64::from(MAX_ORB_MICRODEGREES)) as u32
    }
}

/// Signed longitude difference `a - b` in (-180°, 180°].
pub fn signed_difference(a: u32, b: u32) -> i64 {
    let d = (i64::from(a) - i64::from(b)).rem_euclid(FULL_CIRCLE);
    if d > HALF_CIRCLE { d - FULL_CIRCLE } else { d }
}

fn derived_partners(first: &str, second: &str) -> bool {
    DERIVED_PARTNERS
        .iter()
        .any(|&(a, b)| (first == a && second == b) || (first == b && second == a))
}

/// Applying when the deviation from the exact angle is shrinking.
pub fn phase(
    difference: i64,
    exact: u32,
    first_speed: Option<i64>,
    second_speed: Option<i64>,
) -> AspectPhase {
    let separation = difference.abs();
    let offset = separation - i64::from(exact);
    if offset == 0 {
        return AspectPhase::Exact;
    }
    let relative = first_speed.unwrap_or(0) - second_speed.unwrap_or(0);
    if relative.abs() < PHASE_THRESHOLD_MICRODEGREES_PER_DAY {
        return AspectPhase::Indeterminate;
    }
    // Separation changes at sign(D) * relative, except at the folded ends:
    // from 0 it can only grow and from 180 degrees it can only shrink.
    let separation_rate = if difference == 0 {
        1
    } else if difference == HALF_CIRCLE {
        -1
    } else {
        difference.signum() * relative.signum()
    };
    if offset.signum() * separation_rate < 0 {
        AspectPhase::Applying
    } else {
        AspectPhase::Separating
    }
}

/// Every hit and parallel among `points`, in lexical pair order then angle.
///
/// # Errors
///
/// Invalid settings or a repeated point id.
pub fn derive(
    settings: &AspectSettings,
    points: &[AspectPoint],
) -> Result<(Vec<AspectHit>, Vec<ParallelHit>), String> {
    settings.validate()?;
    let mut sorted: Vec<&AspectPoint> = points.iter().collect();
    sorted.sort_by(|a, b| a.id.cmp(&b.id));
    if sorted.windows(2).any(|pair| pair[0].id == pair[1].id) {
        return Err("A chart point appears twice".into());
    }
    let mut hits = Vec::new();
    let mut parallels = Vec::new();
    for (index, first) in sorted.iter().enumerate() {
        for second in &sorted[index + 1..] {
            if derived_partners(&first.id, &second.id) {
                continue;
            }
            pair(settings, first, second, true, &mut hits, &mut parallels);
        }
    }
    Ok((hits, parallels))
}

/// Every hit and parallel from each point of `moving` to each of `fixed`, in
/// that order of points. `first` is always the moving point. Parallels are
/// looked for only when `declinations` is set, as a first-edition chart
/// keeps none.
///
/// # Errors
///
/// Invalid settings.
pub fn cross(
    settings: &AspectSettings,
    moving: &[AspectPoint],
    fixed: &[AspectPoint],
    declinations: bool,
) -> Result<(Vec<AspectHit>, Vec<ParallelHit>), String> {
    settings.validate()?;
    let mut hits = Vec::new();
    let mut parallels = Vec::new();
    for first in moving {
        for second in fixed {
            pair(
                settings,
                first,
                second,
                declinations,
                &mut hits,
                &mut parallels,
            );
        }
    }
    Ok((hits, parallels))
}

fn pair(
    settings: &AspectSettings,
    first: &AspectPoint,
    second: &AspectPoint,
    declinations: bool,
    hits: &mut Vec<AspectHit>,
    parallels: &mut Vec<ParallelHit>,
) {
    let difference = signed_difference(first.longitude_microdegrees, second.longitude_microdegrees);
    let separation = difference.unsigned_abs() as u32;
    let mut found: Vec<AspectHit> = settings
        .aspects
        .iter()
        .filter(|rule| rule.enabled)
        .filter_map(|rule| {
            let deviation = separation.abs_diff(rule.angle_microdegrees);
            let allowed = settings.allowed_microdegrees(rule, &first.id, &second.id);
            (deviation <= allowed).then(|| AspectHit {
                first: first.id.clone(),
                second: second.id.clone(),
                aspect: rule.id.clone(),
                exact_microdegrees: rule.angle_microdegrees,
                separation_microdegrees: separation,
                deviation_microdegrees: deviation,
                allowed_microdegrees: allowed,
                phase: phase(
                    difference,
                    rule.angle_microdegrees,
                    first.speed_microdegrees_per_day,
                    second.speed_microdegrees_per_day,
                ),
            })
        })
        .collect();
    if settings.nearest_only
        && let Some(best) = found
            .iter()
            .min_by_key(|hit| (hit.deviation_microdegrees, hit.exact_microdegrees))
            .cloned()
    {
        found = vec![best];
    }
    hits.extend(found);
    if settings.parallels.enabled && declinations {
        let (d1, d2) = (
            i64::from(first.declination_microdegrees),
            i64::from(second.declination_microdegrees),
        );
        let orb = i64::from(settings.parallels.orb_microdegrees);
        for (kind, deviation) in [
            (ParallelKind::Parallel, (d1 - d2).abs()),
            (ParallelKind::Contraparallel, (d1 + d2).abs()),
        ] {
            if deviation <= orb {
                parallels.push(ParallelHit {
                    first: first.id.clone(),
                    second: second.id.clone(),
                    kind,
                    deviation_microdegrees: deviation as u32,
                });
            }
        }
    }
}

/// The receipt for one chart's points.
///
/// # Errors
///
/// Invalid settings or a repeated point id.
pub fn receipt(
    settings: &AspectSettings,
    chart_digest: String,
    points: &[AspectPoint],
) -> Result<AspectReceiptV2, String> {
    let (hits, parallels) = derive(settings, points)?;
    Ok(AspectReceiptV2 {
        schema: ASPECTS_V2_SCHEMA.into(),
        method: ASPECTS_V2_METHOD.into(),
        chart_digest,
        hits,
        parallels,
    })
}

#[cfg(test)]
#[path = "aspects_v2/tests.rs"]
mod tests;
