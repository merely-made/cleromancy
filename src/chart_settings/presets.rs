// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Built-in settings. Compiled constants, never stored; their contents are
//! astrological choices to edit freely.

use super::*;
use crate::aspects_v2::{
    AspectRule, BodyOrb, BodyOrbValue, OrbCombine, ParallelSettings, built_in_rule,
};
use crate::chart::stars::StarSettings;

const DEG: u32 = 1_000_000;

fn rules(rows: &[(&str, u32)]) -> Vec<AspectRule> {
    let mut rules: Vec<AspectRule> = rows
        .iter()
        .map(|&(id, orb)| built_in_rule(id, orb).expect("built-in aspect"))
        .collect();
    rules.sort_by(|a, b| (a.angle_microdegrees, &a.id).cmp(&(b.angle_microdegrees, &b.id)));
    rules
}

fn body(point: &str, orb_microdegrees: u32, widening_permille: u32) -> BodyOrb {
    BodyOrb {
        point: point.into(),
        value: BodyOrbValue {
            orb_microdegrees,
            widening_permille,
        },
    }
}

const PLAIN_BODY: BodyOrbValue = BodyOrbValue {
    orb_microdegrees: 0,
    widening_permille: 1000,
};

/// Tropical, no houses, the ten bodies and the v1 explicit-rule orbs.
pub fn first_edition_match() -> ChartSettings {
    ChartSettings {
        schema: CHART_SETTINGS_SCHEMA.into(),
        label: "First edition match".into(),
        zodiac: Zodiac::Tropical {},
        houses: HouseSettings {
            system: None,
            polar_fallback: PolarFallback::Refuse {},
        },
        points: PointSettings::with_bodies(&APPARENT_POINTS),
        aspects: AspectSettings {
            aspects: rules(&[
                ("conjunction", 8 * DEG),
                ("sextile", 4 * DEG),
                ("square", 6 * DEG),
                ("trine", 6 * DEG),
                ("opposition", 8 * DEG),
            ]),
            combine: OrbCombine::AspectOnly,
            bodies: Vec::new(),
            default_body: PLAIN_BODY,
            nearest_only: false,
            parallels: ParallelSettings {
                enabled: false,
                orb_microdegrees: DEG,
            },
        },
        approximate_time: ApproximateTime::WindowOnly,
        stars: StarSettings::default(),
    }
}

/// Placidus, the ten bodies and Chiron, majors and six minors, the
/// luminaries' orbs a quarter wider.
pub fn modern_western() -> ChartSettings {
    ChartSettings {
        schema: CHART_SETTINGS_SCHEMA.into(),
        label: "Modern western".into(),
        zodiac: Zodiac::Tropical {},
        houses: HouseSettings {
            system: Some(HouseSystemChoice::Placidus),
            polar_fallback: PolarFallback::Refuse {},
        },
        points: PointSettings::with_bodies(&BODY_POINTS[..11]),
        aspects: AspectSettings {
            aspects: rules(&[
                ("conjunction", 8 * DEG),
                ("semisextile", 2 * DEG),
                ("semisquare", 2 * DEG),
                ("sextile", 5 * DEG),
                ("quintile", 2 * DEG),
                ("square", 7 * DEG),
                ("trine", 7 * DEG),
                ("sesquiquadrate", 2 * DEG),
                ("biquintile", 2 * DEG),
                ("quincunx", 3 * DEG),
                ("opposition", 8 * DEG),
            ]),
            combine: OrbCombine::AspectWidenedByBody,
            bodies: vec![body("moon", 0, 1250), body("sun", 0, 1250)],
            default_body: PLAIN_BODY,
            nearest_only: false,
            parallels: ParallelSettings {
                enabled: true,
                orb_microdegrees: DEG,
            },
        },
        approximate_time: ApproximateTime::WindowOnly,
        stars: StarSettings::default(),
    }
}

/// Whole Sign, Sun to Saturn, majors by Lilly's moieties.
pub fn traditional() -> ChartSettings {
    ChartSettings {
        schema: CHART_SETTINGS_SCHEMA.into(),
        label: "Traditional".into(),
        zodiac: Zodiac::Tropical {},
        houses: HouseSettings {
            system: Some(HouseSystemChoice::WholeSign),
            polar_fallback: PolarFallback::Refuse {},
        },
        points: PointSettings {
            bodies: BODY_POINTS[..7].iter().map(|id| id.to_string()).collect(),
            ..PointSettings::default()
        },
        aspects: AspectSettings {
            aspects: rules(&[
                ("conjunction", 0),
                ("sextile", 0),
                ("square", 0),
                ("trine", 0),
                ("opposition", 0),
            ]),
            combine: OrbCombine::Moiety,
            bodies: vec![
                body("jupiter", 9 * DEG, 1000),
                body("mars", 7_500_000, 1000),
                body("mercury", 7 * DEG, 1000),
                body("moon", 12 * DEG, 1000),
                body("saturn", 9 * DEG, 1000),
                body("sun", 15 * DEG, 1000),
                body("venus", 7 * DEG, 1000),
            ],
            default_body: PLAIN_BODY,
            nearest_only: false,
            parallels: ParallelSettings {
                enabled: false,
                orb_microdegrees: DEG,
            },
        },
        approximate_time: ApproximateTime::WindowOnly,
        stars: StarSettings::default(),
    }
}

/// Every built-in preset, the default for a new reading first.
pub fn presets() -> Vec<ChartSettings> {
    vec![modern_western(), first_edition_match(), traditional()]
}

#[cfg(test)]
mod tests {
    #[test]
    fn presets_validate_and_differ() {
        let all = super::presets();
        for preset in &all {
            preset.validate().unwrap();
        }
        let mut digests: Vec<_> = all.iter().map(|p| p.digest()).collect();
        digests.dedup();
        assert_eq!(digests.len(), all.len());
    }
}
