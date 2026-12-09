// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! The points beyond the bodies (astrology gaps plan, P4): the Moon's nodes
//! and apogee, the Part of Fortune by sect, and the angles as points, in
//! exact and window readings.

use cleromancy::chart::ChartOutcome;
use cleromancy::chart::points::fortune;
use cleromancy::chart_settings::{
    BODY_POINTS, ChartSettings, FortuneChoice, LilithChoice, MeanLilithLongitude, NodeChoice,
    modern_western,
};
use cleromancy::natal::FoldChoice;
use cleromancy::natal_houses::HouseOutcome;
use dramatis::birth::*;

#[path = "common/natal_v2_fixture.rs"]
mod fixture;
use fixture::*;

const DEG: u32 = 1_000_000;

fn everything() -> ChartSettings {
    let mut settings = modern_western();
    settings.label = "Every point".into();
    settings.points.node = NodeChoice::Both;
    settings.points.south_nodes = true;
    settings.points.lilith = LilithChoice::Both;
    settings.points.fortune = FortuneChoice::BySect;
    settings.points.angles_as_points = true;
    settings
}

#[test]
fn the_part_of_fortune_takes_the_formula_of_its_sect() {
    let by_sect = FortuneChoice::BySect;
    let (longitude, model) = fortune(by_sect, true, 100 * DEG, 40 * DEG, 200 * DEG);
    assert_eq!(longitude, 260 * DEG);
    assert!(model.contains("day chart") && model.contains("ascendant + Moon - Sun"));
    let (longitude, model) = fortune(by_sect, false, 100 * DEG, 150 * DEG, 20 * DEG);
    assert_eq!(longitude, 230 * DEG);
    assert!(model.contains("night chart") && model.contains("ascendant + Sun - Moon"));
    // The same night chart under the day formula.
    let (longitude, model) = fortune(
        FortuneChoice::DayFormulaAlways,
        false,
        100 * DEG,
        150 * DEG,
        20 * DEG,
    );
    assert_eq!(longitude, 330 * DEG);
    assert!(model.contains("night chart") && model.contains("day formula always"));
    // Wrapping past 0 degrees, both ways.
    assert_eq!(
        fortune(by_sect, false, 350 * DEG, 10 * DEG, 355 * DEG).0,
        5 * DEG
    );
    assert_eq!(
        fortune(by_sect, true, 10 * DEG, 355 * DEG, 340 * DEG).0,
        355 * DEG
    );
}

/// Placidus puts a Sun above the horizon in houses 7 to 12; sect must agree,
/// near sunrise and sunset, north and south.
#[test]
fn sect_agrees_with_the_suns_house_in_both_hemispheres() {
    let cases = [
        // New York, around sunrise and sunset on 2024-06-21 (EDT).
        (
            "America/New_York",
            (40_712_800, -74_006_000),
            (2024, 6, 21),
            [(5, 0), (5, 50), (20, 0), (20, 50)],
        ),
        // Sydney, around sunrise and sunset on 2024-06-21 (AEST, winter).
        (
            "Australia/Sydney",
            (-33_868_800, 151_209_300),
            (2024, 6, 21),
            [(6, 30), (7, 20), (16, 30), (17, 20)],
        ),
    ];
    for (zone, place, date, times) in cases {
        for (hour, minute) in times {
            let time = BirthTime::Known {
                hour,
                minute,
                second: 0,
            };
            let reading = seal(
                birth(date, time, zone, Some(place)),
                ZONE_FROM_1970,
                FoldChoice::Refuse,
                everything(),
            )
            .unwrap();
            let chart = reading.exact().unwrap();
            let sun = chart.points.iter().find(|p| p.id == "sun").unwrap();
            let fortune = chart
                .points
                .iter()
                .find(|p| p.id == "part_of_fortune")
                .unwrap();
            let above = matches!(sun.house, Some(7..=12));
            assert_eq!(
                fortune.model.contains("day chart"),
                above,
                "{zone} {hour}:{minute:02}: Sun in house {:?}; {}",
                sun.house,
                fortune.model
            );
            reopen(&reading);
        }
    }
}

/// Above the Arctic Circle at midsummer midnight the Sun never sets; the
/// ecliptic test must still call it a day chart.
#[test]
fn the_midnight_sun_is_a_day_chart() {
    let mut settings = everything();
    settings.houses.system = Some(cleromancy::chart_settings::HouseSystemChoice::WholeSign);
    let reading = seal(
        birth(
            (2024, 6, 21),
            BirthTime::Known {
                hour: 0,
                minute: 30,
                second: 0,
            },
            "Europe/Oslo",
            Some((69_649_200, 18_955_300)),
        ),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        settings,
    )
    .unwrap();
    let fortune = reading
        .exact()
        .unwrap()
        .points
        .iter()
        .find(|p| p.id == "part_of_fortune")
        .unwrap();
    assert!(fortune.model.contains("day chart"), "{}", fortune.model);
    reopen(&reading);
}

#[test]
fn every_point_option_seals_and_each_one_off_changes_the_digest() {
    let facts = birth(
        (2000, 6, 15),
        BirthTime::Known {
            hour: 14,
            minute: 0,
            second: 0,
        },
        "America/New_York",
        Some(NEW_YORK),
    );
    let all = seal(
        facts.clone(),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        everything(),
    )
    .unwrap();
    let chart = all.exact().unwrap();
    let ids: Vec<&str> = chart.points.iter().map(|p| p.id.as_str()).collect();
    for id in [
        "mean_node",
        "true_node",
        "mean_south_node",
        "true_south_node",
        "mean_lilith",
        "osculating_lilith",
        "part_of_fortune",
        "ascendant",
        "midheaven",
        "descendant",
        "imum_coeli",
        "chiron",
    ] {
        assert!(ids.contains(&id), "missing {id}");
    }
    assert_eq!(chart.points.len(), 22);
    assert!(chart.omitted.is_empty());
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted, "points are sorted by id");
    let point = |id: &str| chart.points.iter().find(|p| p.id == id).unwrap();
    let mean = point("mean_node");
    assert_eq!(
        (mean.longitude_microdegrees + 180 * DEG) % (360 * DEG),
        point("mean_south_node").longitude_microdegrees
    );
    // The mean node regresses about 0.053 degrees a day.
    let speed = mean.speed_microdegrees_per_day.unwrap();
    assert!((-53_500..-52_500).contains(&speed), "{speed}");
    let HouseOutcome::Calculated {
        ascendant_microdegrees,
        ..
    } = chart.houses.outcome
    else {
        panic!("houses at a known time and place");
    };
    assert_eq!(
        point("ascendant").longitude_microdegrees,
        ascendant_microdegrees
    );
    assert_eq!(point("ascendant").house, Some(1));
    assert_eq!(point("descendant").house, Some(7));
    assert!(
        all.aspects
            .as_ref()
            .unwrap()
            .hits
            .iter()
            .any(|h| h.first.contains("node") || h.second.contains("node"))
    );
    reopen(&all);

    let turned_off: [fn(&mut ChartSettings); 5] = [
        |s| s.points.node = NodeChoice::Mean,
        |s| s.points.south_nodes = false,
        |s| s.points.lilith = LilithChoice::Osculating,
        |s| s.points.fortune = FortuneChoice::Off,
        |s| s.points.angles_as_points = false,
    ];
    for change in turned_off {
        let mut settings = everything();
        change(&mut settings);
        let fewer = seal(facts.clone(), ZONE_FROM_1970, FoldChoice::Refuse, settings).unwrap();
        assert!(fewer.exact().unwrap().points.len() < 22);
        assert_ne!(fewer.id, all.id);
        assert_ne!(fewer.chart.digest(), all.chart.digest());
    }
    // The other mean Lilith reading moves the point by under 0.12 degrees.
    let mut settings = everything();
    settings.points.mean_lilith_longitude = MeanLilithLongitude::ProjectedOnEcliptic;
    let projected = seal(facts, ZONE_FROM_1970, FoldChoice::Refuse, settings).unwrap();
    let other = projected
        .exact()
        .unwrap()
        .points
        .iter()
        .find(|p| p.id == "mean_lilith")
        .unwrap();
    let gap = i64::from(other.longitude_microdegrees)
        - i64::from(point("mean_lilith").longitude_microdegrees);
    assert!(gap != 0 && gap.abs() < 120_000, "{gap}");
}

#[test]
fn defaults_leave_earlier_settings_bytes_unchanged() {
    let text = serde_json::to_string(&modern_western()).unwrap();
    for field in [
        "node",
        "lilith",
        "fortune",
        "angles_as_points",
        "south_nodes",
    ] {
        assert!(!text.contains(field), "{field} in {text}");
    }
}

#[test]
fn without_an_ascendant_the_part_and_angles_are_omitted_with_a_reason() {
    let facts = birth(
        (2000, 6, 15),
        BirthTime::Known {
            hour: 14,
            minute: 0,
            second: 0,
        },
        "America/New_York",
        None,
    );
    let reading = seal(facts, ZONE_FROM_1970, FoldChoice::Refuse, everything()).unwrap();
    let chart = reading.exact().unwrap();
    for id in ["part_of_fortune", "ascendant", "imum_coeli"] {
        let omitted = chart.omitted.iter().find(|o| o.id == id).unwrap();
        assert!(omitted.reason.contains("ascendant"), "{}", omitted.reason);
    }
    assert!(chart.points.iter().any(|p| p.id == "true_node"));
    reopen(&reading);
}

#[test]
fn a_window_reading_follows_the_nodes_and_lilith_but_not_the_angles() {
    let reading = seal(
        birth((2000, 1, 2), BirthTime::Unknown, "UTC", Some(NEW_YORK)),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        everything(),
    )
    .unwrap();
    let ChartOutcome::Window(chart) = &reading.chart.outcome else {
        panic!("an unknown time reads as a window");
    };
    for id in ["mean_node", "true_south_node", "osculating_lilith"] {
        let point = chart.points.iter().find(|p| p.id == id).unwrap();
        assert_ne!(
            point.at_start.longitude_microdegrees, point.at_end.longitude_microdegrees,
            "{id}"
        );
    }
    assert!(
        !chart
            .points
            .iter()
            .any(|p| p.id == "ascendant" || p.id == "part_of_fortune")
    );
    for id in ["houses", "ascendant", "part_of_fortune"] {
        assert!(chart.unavailable.iter().any(|u| u == id), "{id}");
    }
    reopen(&reading);
}

#[test]
fn chiron_and_the_four_asteroids_take_speed_declination_and_house() {
    let mut settings = modern_western();
    settings.label = "Every body".into();
    settings.points.bodies = BODY_POINTS.iter().map(|id| id.to_string()).collect();
    let facts = birth(
        (2000, 6, 15),
        BirthTime::Known {
            hour: 14,
            minute: 0,
            second: 0,
        },
        "America/New_York",
        Some(NEW_YORK),
    );
    let reading = seal(facts, ZONE_FROM_1970, FoldChoice::Refuse, settings).unwrap();
    reading.validate().unwrap();
    let chart = reading.exact().unwrap();
    assert!(chart.omitted.is_empty(), "{:?}", chart.omitted);
    for id in ["chiron", "ceres", "pallas", "juno", "vesta"] {
        let point = chart.points.iter().find(|p| p.id == id).expect(id);
        let speed = point.speed_microdegrees_per_day.expect("a speed");
        assert!(speed != 0 && speed.abs() < DEG as i64, "{id} {speed}");
        assert!(point.motion.is_some(), "{id}");
        assert!(
            point.house.is_some_and(|house| (1..=12).contains(&house)),
            "{id}"
        );
        assert!(
            point.declination_microdegrees.unsigned_abs() < 90 * DEG,
            "{id}"
        );
        assert!(
            point.model.starts_with("Turquet minor bodies"),
            "{}",
            point.model
        );
    }
}
