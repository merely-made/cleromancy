// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The sidereal zodiac in a natal reading (astrology gaps plan, P7): every
//! longitude less the stored shift, aspects unchanged, Whole Sign cusps on
//! sidereal sign boundaries, replay, forged values refused, sidereal sign
//! changes over a window, and tropical angles for timing.

use cleromancy::ZodiacSign;
use cleromancy::chart::zodiac::{self, AyanamsaChoice, EquinoxChoice, named};
use cleromancy::chart::{ChartOutcome, ExactChart};
use cleromancy::chart_settings::{
    ChartSettings, HouseSystemChoice, Zodiac, modern_western, traditional,
};
use cleromancy::natal::FoldChoice;
use cleromancy::natal_houses::HouseOutcome;
use cleromancy::natal_v2::NatalReadingV2;
use cleromancy::timing::NatalReference;
use dramatis::birth::BirthTime;

#[path = "common/natal_v2_fixture.rs"]
mod fixture;
use fixture::*;

fn lahiri() -> Zodiac {
    Zodiac::Sidereal {
        ayanamsa: named()[0].clone(),
    }
}

fn in_zodiac(mut settings: ChartSettings, zodiac: Zodiac) -> ChartSettings {
    settings.label = format!("{} in {}", settings.label, zodiac.label());
    settings.zodiac = zodiac;
    settings
}

fn reading(settings: ChartSettings, time: BirthTime) -> NatalReadingV2 {
    seal(
        birth((2000, 8, 22), time, "UTC", Some(NEW_YORK)),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        settings,
    )
    .unwrap()
}

fn exact(reading: &NatalReadingV2) -> &ExactChart {
    match &reading.chart.outcome {
        ChartOutcome::Exact(chart) => chart,
        other => panic!("expected an exact chart, got {other:?}"),
    }
}

fn cusps(chart: &ExactChart) -> [u32; 12] {
    match &chart.houses.outcome {
        HouseOutcome::Calculated {
            cusps_microdegrees, ..
        } => *cusps_microdegrees,
        HouseOutcome::Unavailable { reason } => panic!("{reason}"),
    }
}

#[test]
fn a_sidereal_reading_shifts_every_longitude_and_keeps_every_aspect() {
    let tropical = reading(modern_western(), known(12, 0, 0));
    let sidereal = reading(in_zodiac(modern_western(), lahiri()), known(12, 0, 0));
    let (t, s) = (exact(&tropical), exact(&sidereal));
    assert_eq!(s.zodiac.zodiac, lahiri());
    let shift = zodiac::shift(&s.zodiac).unwrap();
    // Lahiri in 2000: 23 degrees 51 minutes, give or take.
    assert!((23_840_000..23_870_000).contains(&shift), "{shift}");
    assert!(s.zodiac.nutation_in_longitude_microdegrees.is_some());
    assert!(s.zodiac.reference_nutation_microdegrees.is_some());
    assert_eq!(t.points.len(), s.points.len());
    for (a, b) in t.points.iter().zip(&s.points) {
        assert_eq!(
            a.tropical_longitude_microdegrees,
            b.tropical_longitude_microdegrees
        );
        assert_eq!(
            b.longitude_microdegrees,
            zodiac::less(a.longitude_microdegrees, shift)
        );
        assert_eq!(b.sign, cleromancy::chart::sign_of(b.longitude_microdegrees));
    }
    assert!(
        t.points
            .iter()
            .zip(&s.points)
            .any(|(a, b)| a.sign != b.sign)
    );
    assert_eq!(
        tropical.aspects.as_ref().unwrap().hits,
        sidereal.aspects.as_ref().unwrap().hits
    );
    let (tc, sc) = (cusps(t), cusps(s));
    for (a, b) in tc.iter().zip(&sc) {
        assert_eq!(*b, zodiac::less(*a, shift));
    }
    assert_eq!(reopen(&sidereal).chart, sidereal.chart);
    let natal = NatalReference::of_v2(&sidereal).unwrap();
    assert_eq!(natal, {
        let mut plain = NatalReference::of_v2(&tropical).unwrap();
        plain.id = natal.id.clone();
        plain.subject_label = natal.subject_label.clone();
        plain
    });
}

#[test]
fn whole_sign_cusps_move_to_sidereal_sign_boundaries() {
    let sidereal = reading(in_zodiac(traditional(), lahiri()), known(12, 0, 0));
    let chart = exact(&sidereal);
    assert_eq!(chart.houses.used, Some(HouseSystemChoice::WholeSign));
    let HouseOutcome::Calculated {
        ascendant_microdegrees,
        ..
    } = &chart.houses.outcome
    else {
        panic!()
    };
    let whole = cusps(chart);
    assert_eq!(whole[0], ascendant_microdegrees / 30_000_000 * 30_000_000);
    assert!(whole.iter().all(|cusp| cusp % 30_000_000 == 0));
    let tropical = reading(traditional(), known(12, 0, 0));
    let shifted = zodiac::less(
        cusps(exact(&tropical))[0],
        zodiac::shift(&chart.zodiac).unwrap(),
    );
    assert_ne!(whole[0], shifted);
    for point in &chart.points {
        assert_eq!(
            point.house,
            Some(cleromancy::chart::house_of(
                &whole,
                point.longitude_microdegrees
            ))
        );
    }
    reopen(&sidereal);
}

#[test]
fn forged_shifts_and_altered_definitions_are_refused() {
    let sidereal = reading(in_zodiac(modern_western(), lahiri()), known(12, 0, 0));
    let mut forged = sidereal.clone();
    let ChartOutcome::Exact(chart) = &mut forged.chart.outcome else {
        panic!()
    };
    *chart.zodiac.ayanamsa_microdegrees.as_mut().unwrap() += 1;
    assert!(reidentified(forged).validate().is_err());
    let mut renamed = named()[1].clone();
    renamed.label = "Fagan".into();
    let error = in_zodiac(modern_western(), Zodiac::Sidereal { ayanamsa: renamed })
        .validate()
        .unwrap_err();
    assert!(error.contains("custom"), "{error}");
    let custom = AyanamsaChoice::custom("2451545.0".into(), 85_000_000_000, EquinoxChoice::Mean);
    let settings = in_zodiac(modern_western(), Zodiac::Sidereal { ayanamsa: custom });
    let mine = reading(settings, known(12, 0, 0));
    let shift = zodiac::shift(&exact(&mine).zodiac).unwrap();
    assert!(shift.abs_diff(23_611_111) < 20_000, "{shift}");
    reopen(&mine);
}

#[test]
fn a_window_finds_the_sun_entering_a_sidereal_sign() {
    let day = |zodiac| {
        let settings = in_zodiac(modern_western(), zodiac);
        let reading = seal(
            birth((2000, 8, 16), BirthTime::Unknown, "UTC", Some(NEW_YORK)),
            ZONE_FROM_1970,
            FoldChoice::Refuse,
            settings,
        )
        .unwrap();
        reopen(&reading);
        reading
    };
    let sidereal = day(lahiri());
    let ChartOutcome::Window(window) = &sidereal.chart.outcome else {
        panic!()
    };
    let sun = window.points.iter().find(|p| p.id == "sun").unwrap();
    assert_eq!(sun.certain_sign(), None);
    assert_eq!(sun.sign_changes.len(), 1);
    assert_eq!(
        (sun.sign_changes[0].from, sun.sign_changes[0].to),
        (ZodiacSign::Cancer, ZodiacSign::Leo)
    );
    assert!(window.zodiac_at_end.is_some());
    let end_shift = zodiac::shift(window.zodiac_at_end.as_ref().unwrap()).unwrap();
    assert_eq!(
        sun.at_end.longitude_microdegrees,
        zodiac::less(sun.at_end.tropical_longitude_microdegrees, end_shift)
    );
    let tropical = day(Zodiac::Tropical {});
    let ChartOutcome::Window(window) = &tropical.chart.outcome else {
        panic!()
    };
    let sun = window.points.iter().find(|p| p.id == "sun").unwrap();
    assert_eq!(sun.certain_sign(), Some(ZodiacSign::Leo));
    assert!(window.zodiac_at_end.is_none());
}
