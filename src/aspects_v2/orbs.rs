// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The built-in aspect angles. Sevenths round to the nearest microdegree.

use super::AspectRule;

/// Id and exact angle in microdegrees, sorted by angle.
pub const BUILT_IN_ASPECTS: [(&str, u32); 18] = [
    ("conjunction", 0),
    ("semisextile", 30_000_000),
    ("decile", 36_000_000),
    ("novile", 40_000_000),
    ("semisquare", 45_000_000),
    ("septile", 51_428_571),
    ("sextile", 60_000_000),
    ("quintile", 72_000_000),
    ("binovile", 80_000_000),
    ("square", 90_000_000),
    ("biseptile", 102_857_143),
    ("tredecile", 108_000_000),
    ("trine", 120_000_000),
    ("sesquiquadrate", 135_000_000),
    ("biquintile", 144_000_000),
    ("quincunx", 150_000_000),
    ("triseptile", 154_285_714),
    ("opposition", 180_000_000),
];

/// A built-in aspect with an orb, enabled, at full moiety scale.
pub fn built_in_rule(id: &str, orb_microdegrees: u32) -> Option<AspectRule> {
    BUILT_IN_ASPECTS
        .iter()
        .find(|(name, _)| *name == id)
        .map(|&(name, angle)| AspectRule {
            id: name.to_string(),
            angle_microdegrees: angle,
            orb_microdegrees,
            scale_permille: 1000,
            enabled: true,
        })
}

/// The five aspects the first editions name, with their v1 kind.
pub fn major_kind(id: &str) -> Option<crate::AspectKind> {
    Some(match id {
        "conjunction" => crate::AspectKind::Conjunction,
        "sextile" => crate::AspectKind::Sextile,
        "square" => crate::AspectKind::Square,
        "trine" => crate::AspectKind::Trine,
        "opposition" => crate::AspectKind::Opposition,
        _ => return None,
    })
}
