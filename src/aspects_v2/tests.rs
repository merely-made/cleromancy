// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::*;

const DEG: u32 = 1_000_000;

fn settings(aspects: Vec<AspectRule>) -> AspectSettings {
    AspectSettings {
        aspects,
        combine: OrbCombine::AspectOnly,
        bodies: Vec::new(),
        default_body: BodyOrbValue {
            orb_microdegrees: 0,
            widening_permille: 1000,
        },
        nearest_only: false,
        parallels: ParallelSettings {
            enabled: false,
            orb_microdegrees: 0,
        },
    }
}

fn point(id: &str, longitude: u32, speed: Option<i64>) -> AspectPoint {
    AspectPoint {
        id: id.into(),
        longitude_microdegrees: longitude,
        declination_microdegrees: 0,
        speed_microdegrees_per_day: speed,
    }
}

fn hits(settings: &AspectSettings, points: &[AspectPoint]) -> Vec<AspectHit> {
    derive(settings, points).unwrap().0
}

#[test]
fn sevenths_round_to_the_nearest_microdegree_and_the_table_is_sorted() {
    for (k, id) in [(1u64, "septile"), (2, "biseptile"), (3, "triseptile")] {
        let exact = (360_000_000 * k * 2 + 7) / 14;
        assert_eq!(
            built_in_rule(id, 0).unwrap().angle_microdegrees as u64,
            exact
        );
    }
    assert!(
        BUILT_IN_ASPECTS
            .windows(2)
            .all(|pair| pair[0].1 < pair[1].1)
    );
    let all = BUILT_IN_ASPECTS
        .iter()
        .map(|(id, _)| built_in_rule(id, DEG).unwrap())
        .collect();
    settings(all).validate().unwrap();
}

#[test]
fn every_built_in_aspect_is_inclusive_at_its_orb_edge() {
    for (id, angle) in BUILT_IN_ASPECTS {
        let rules = settings(vec![built_in_rule(id, DEG).unwrap()]);
        for (offset, expected) in [(0i64, true), (1_000_000, true), (1_000_001, false)] {
            for sign in [1i64, -1] {
                let separation = i64::from(angle) + sign * offset;
                if !(0..=180_000_000).contains(&separation) {
                    continue;
                }
                let found = hits(
                    &rules,
                    &[
                        point("a", 10 * DEG, None),
                        point("b", (10 * i64::from(DEG) + separation) as u32, None),
                    ],
                );
                assert_eq!(!found.is_empty(), expected, "{id} at {separation}");
                if let Some(hit) = found.first() {
                    assert_eq!(hit.deviation_microdegrees as i64, offset);
                    assert_eq!(hit.allowed_microdegrees, DEG);
                }
            }
        }
    }
}

#[test]
fn separation_wraps_through_zero() {
    let rules = settings(vec![built_in_rule("conjunction", 2 * DEG).unwrap()]);
    let found = hits(
        &rules,
        &[point("a", 359 * DEG, None), point("b", DEG / 2, None)],
    );
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].separation_microdegrees, 1_500_000);
    assert_eq!(signed_difference(359 * DEG, DEG / 2), -1_500_000);
    assert_eq!(signed_difference(0, 180 * DEG), 180_000_000);
}

#[test]
fn combine_modes_use_integer_floor_arithmetic() {
    let mut rules = settings(vec![AspectRule {
        scale_permille: 750,
        ..built_in_rule("trine", 6 * DEG).unwrap()
    }]);
    rules.bodies = vec![
        BodyOrb {
            point: "moon".into(),
            value: BodyOrbValue {
                orb_microdegrees: 12 * DEG,
                widening_permille: 1250,
            },
        },
        BodyOrb {
            point: "sun".into(),
            value: BodyOrbValue {
                orb_microdegrees: 15 * DEG,
                widening_permille: 1333,
            },
        },
    ];
    rules.default_body = BodyOrbValue {
        orb_microdegrees: 7_000_001,
        widening_permille: 1000,
    };
    let rule = rules.aspects[0].clone();
    assert_eq!(rules.allowed_microdegrees(&rule, "sun", "moon"), 6 * DEG);
    rules.combine = OrbCombine::AspectWidenedByBody;
    assert_eq!(rules.allowed_microdegrees(&rule, "sun", "moon"), 7_998_000);
    assert_eq!(rules.allowed_microdegrees(&rule, "mars", "venus"), 6 * DEG);
    rules.combine = OrbCombine::Moiety;
    // (15 + 12) / 2 = 13.5 degrees, times 750 per mille.
    assert_eq!(rules.allowed_microdegrees(&rule, "sun", "moon"), 10_125_000);
    // (7.000001 + 7.000001) / 2 floors to 7.000001, times 0.75 floors.
    assert_eq!(
        rules.allowed_microdegrees(&rule, "mars", "venus"),
        5_250_000
    );
    rules.default_body.orb_microdegrees = 180 * DEG;
    rules.aspects[0].scale_permille = 10_000;
    let rule = rules.aspects[0].clone();
    assert_eq!(
        rules.allowed_microdegrees(&rule, "mars", "venus"),
        MAX_ORB_MICRODEGREES
    );
}

#[test]
fn phase_follows_the_unfolded_difference_at_both_ends() {
    // Conjunction: a behind b and faster, closing.
    assert_eq!(
        phase(-2 * DEG as i64, 0, Some(13 * DEG as i64), Some(DEG as i64)),
        AspectPhase::Applying
    );
    assert_eq!(
        phase(2 * DEG as i64, 0, Some(13 * DEG as i64), Some(DEG as i64)),
        AspectPhase::Separating
    );
    // Direct and retrograde: b moving back toward a.
    assert_eq!(
        phase(2 * DEG as i64, 0, Some(DEG as i64), Some(-500_000)),
        AspectPhase::Separating
    );
    assert_eq!(
        phase(-2 * DEG as i64, 0, Some(DEG as i64), Some(-500_000)),
        AspectPhase::Applying
    );
    // Opposition approached from either side of 180.
    assert_eq!(
        phase(
            178 * DEG as i64,
            180 * DEG,
            Some(13 * DEG as i64),
            Some(DEG as i64)
        ),
        AspectPhase::Applying
    );
    assert_eq!(
        phase(
            -178 * DEG as i64,
            180 * DEG,
            Some(13 * DEG as i64),
            Some(DEG as i64)
        ),
        AspectPhase::Separating
    );
    assert_eq!(
        phase(180 * DEG as i64, 179 * DEG, Some(DEG as i64), Some(0)),
        AspectPhase::Applying
    );
    assert_eq!(
        phase(0, 2 * DEG, Some(-(DEG as i64)), Some(0)),
        AspectPhase::Applying
    );
    // Exact, stationary and fixed points.
    assert_eq!(
        phase(60 * DEG as i64, 60 * DEG, Some(DEG as i64), Some(0)),
        AspectPhase::Exact
    );
    assert_eq!(
        phase(61 * DEG as i64, 60 * DEG, Some(999), None),
        AspectPhase::Indeterminate
    );
    assert_eq!(
        phase(61 * DEG as i64, 60 * DEG, Some(401), Some(-599)),
        AspectPhase::Separating
    );
    assert_eq!(
        phase(61 * DEG as i64, 60 * DEG, None, Some(DEG as i64)),
        AspectPhase::Applying
    );
    assert_eq!(
        phase(61 * DEG as i64, 60 * DEG, None, None),
        AspectPhase::Indeterminate
    );
}

#[test]
fn nearest_only_keeps_the_smallest_deviation_and_then_the_smaller_angle() {
    let mut rules = settings(vec![
        built_in_rule("semisquare", 10 * DEG).unwrap(),
        built_in_rule("sextile", 10 * DEG).unwrap(),
    ]);
    let points = [point("a", 0, None), point("b", 53 * DEG, None)];
    assert_eq!(hits(&rules, &points).len(), 2);
    rules.nearest_only = true;
    let found = hits(&rules, &points);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].aspect, "sextile");
    let tie = [point("a", 0, None), point("b", 52_500_000, None)];
    let found = hits(&rules, &tie);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].aspect, "semisquare");
}

#[test]
fn derived_partners_are_never_paired_and_pairs_are_lexical() {
    let rules = settings(vec![built_in_rule("opposition", DEG).unwrap()]);
    let points = [
        point("true_node", 10 * DEG, None),
        point("true_south_node", 190 * DEG, None),
        point("midheaven", 100 * DEG, None),
        point("imum_coeli", 280 * DEG, None),
        point("ascendant", 280 * DEG, None),
    ];
    let found = hits(&rules, &points);
    assert_eq!(found.len(), 1);
    assert_eq!(
        (found[0].first.as_str(), found[0].second.as_str()),
        ("ascendant", "midheaven")
    );
    assert!(derive(&rules, &[point("sun", 0, None), point("sun", 1, None)]).is_err());
}

#[test]
fn parallels_are_kept_on_both_sides_of_the_equator() {
    let mut rules = settings(Vec::new());
    rules.parallels = ParallelSettings {
        enabled: true,
        orb_microdegrees: DEG,
    };
    let at = |id: &str, declination: i32| AspectPoint {
        declination_microdegrees: declination,
        ..point(id, 0, None)
    };
    let (_, found) = derive(
        &rules,
        &[
            at("a", 20 * DEG as i32),
            at("b", 20_500_000),
            at("c", -19_200_000),
        ],
    )
    .unwrap();
    let kinds: Vec<_> = found
        .iter()
        .map(|hit| {
            (
                hit.first.as_str(),
                hit.second.as_str(),
                hit.kind,
                hit.deviation_microdegrees,
            )
        })
        .collect();
    assert_eq!(
        kinds,
        [
            ("a", "b", ParallelKind::Parallel, 500_000),
            ("a", "c", ParallelKind::Contraparallel, 800_000),
        ]
    );
    let (_, both) = derive(&rules, &[at("a", 300_000), at("b", -200_000)]).unwrap();
    assert_eq!(both.len(), 2);
}

#[test]
fn settings_refuse_unsorted_or_oversized_rows() {
    let mut rules = settings(vec![
        built_in_rule("square", DEG).unwrap(),
        built_in_rule("sextile", DEG).unwrap(),
    ]);
    assert!(rules.validate().is_err());
    rules.aspects.reverse();
    rules.validate().unwrap();
    rules.aspects[0].orb_microdegrees = MAX_ORB_MICRODEGREES + 1;
    assert!(rules.validate().is_err());
}

#[test]
fn window_aspects_hold_whole_or_in_part_with_their_range() {
    use super::window::{AspectHold, window_receipt};
    let trine = vec![built_in_rule("trine", 4 * DEG).unwrap()];
    let mut settings = settings(trine);
    settings.parallels.enabled = true;
    settings.parallels.orb_microdegrees = DEG;
    // The Moon runs past an exact trine with Mars and leaves its orb; the
    // Sun keeps a wide trine with Mars throughout.
    let sample = |moon: u32| {
        vec![
            point("mars", 0, None),
            point("moon", moon, None),
            point("sun", 241 * DEG, None),
        ]
    };
    let samples = [117 * DEG, 120 * DEG, 123 * DEG, 125 * DEG].map(sample);
    let receipt = window_receipt(&settings, "chart".into(), &samples).unwrap();
    assert_eq!(receipt.samples, 4);
    let moon = receipt.hits.iter().find(|h| h.second == "moon").unwrap();
    assert_eq!(moon.holds, AspectHold::Part);
    assert_eq!(moon.least_deviation_microdegrees, 0);
    assert_eq!(moon.greatest_deviation_microdegrees, 3 * DEG);
    let sun = receipt.hits.iter().find(|h| h.second == "sun").unwrap();
    assert_eq!(sun.holds, AspectHold::Whole);
    assert_eq!(sun.least_deviation_microdegrees, DEG);
    assert_eq!(sun.greatest_deviation_microdegrees, DEG);
    // Pairs in lexical order, every point at zero declination: all parallel.
    assert_eq!(receipt.parallels.len(), 6);
    assert!(
        receipt
            .parallels
            .iter()
            .all(|p| p.holds == AspectHold::Whole)
    );
    assert!(window_receipt(&settings, "chart".into(), &[]).is_err());
}

#[test]
fn window_aspects_follow_nearest_only_at_each_sample() {
    use super::window::{AspectHold, window_receipt};
    let mut settings = settings(vec![
        built_in_rule("sextile", 10 * DEG).unwrap(),
        built_in_rule("quintile", 10 * DEG).unwrap(),
    ]);
    settings.nearest_only = true;
    let samples = [62 * DEG, 70 * DEG].map(|b| vec![point("a", 0, None), point("b", b, None)]);
    let receipt = window_receipt(&settings, "chart".into(), &samples).unwrap();
    let ids: Vec<_> = receipt
        .hits
        .iter()
        .map(|h| (h.aspect.as_str(), h.holds))
        .collect();
    assert_eq!(
        ids,
        [
            ("sextile", AspectHold::Part),
            ("quintile", AspectHold::Part)
        ]
    );
}
