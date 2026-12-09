// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Fixed stars in a natal reading (astrology gaps plan, P9): contacts with
//! the chart's points from the bundled catalogue, replay, a forged contact
//! refused, settings the catalogue refuses, and no stars for a window.

use cleromancy::chart::stars::{STARS_SCHEMA, StarSettings};
use cleromancy::chart_settings::{ChartSettings, modern_western};
use cleromancy::natal::FoldChoice;
use dramatis::birth::BirthTime;

#[path = "common/natal_v2_fixture.rs"]
mod fixture;
use fixture::*;

fn with_stars(stars: StarSettings) -> ChartSettings {
    let mut settings = modern_western();
    settings.label = "With stars".into();
    settings.stars = stars;
    settings
}

fn traditional() -> StarSettings {
    StarSettings::traditional(turquet::stars::bundled())
}

fn late_august_2000() -> personal_facts::BirthResource {
    birth((2000, 8, 22), known(12, 0, 0), "UTC", Some(NEW_YORK))
}

#[test]
fn a_reading_with_the_traditional_stars_lists_contacts_and_replays() {
    let reading = seal(
        late_august_2000(),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        with_stars(traditional()),
    )
    .unwrap();
    let stars = reading.stars.as_ref().expect("stars are on");
    assert_eq!(stars.schema, STARS_SCHEMA);
    assert!(
        stars
            .catalogue
            .starts_with("bsc5: Yale Bright Star Catalogue")
    );
    assert_eq!(stars.positions.len(), 16);
    let regulus = stars
        .positions
        .iter()
        .find(|star| star.name.as_deref() == Some("Regulus"))
        .expect("Regulus is traditional");
    assert_eq!(regulus.id, "star:bsc5:3982");
    // Regulus stood about 10 arcminutes short of Virgo in 2000.
    assert!((149_600_000..150_000_000).contains(&regulus.longitude_microdegrees));
    let sun = stars
        .contacts
        .iter()
        .find(|contact| contact.point == "sun" && contact.star == regulus.id)
        .expect("the Sun is on Regulus in late August 2000");
    assert!(sun.deviation_microdegrees.abs() < 1_000_000);
    assert!(
        stars
            .contacts
            .iter()
            .all(|contact| contact.deviation_microdegrees.abs() <= 1_000_000)
    );
    let reopened = reopen(&reading);
    assert_eq!(reopened.stars, reading.stars);
}

#[test]
fn stars_left_off_leave_the_record_unchanged() {
    let plain = seal(
        late_august_2000(),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        with_stars(StarSettings::default()),
    )
    .unwrap();
    assert!(plain.stars.is_none());
    let bytes = serde_json::to_string(&plain).unwrap();
    assert!(!bytes.contains("\"stars\""));
}

#[test]
fn a_forged_star_contact_is_refused() {
    let reading = seal(
        late_august_2000(),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        with_stars(traditional()),
    )
    .unwrap();
    let mut forged = reading.clone();
    let stars = forged.stars.as_mut().unwrap();
    stars.contacts[0].deviation_microdegrees += 1;
    let error = reidentified(forged).validate().unwrap_err();
    assert!(error.contains("star"), "{error}");
}

#[test]
fn settings_the_catalogue_refuses_are_refused() {
    let mut unknown = traditional();
    unknown.stars.push("star:bsc5:9999".into());
    assert!(
        with_stars(unknown)
            .validate()
            .unwrap_err()
            .contains("Unknown star")
    );
    let mut unordered = traditional();
    unordered.stars.reverse();
    assert!(with_stars(unordered).validate().is_err());
    let wide = StarSettings {
        orb_microdegrees: 10_000_001,
        ..traditional()
    };
    assert!(with_stars(wide).validate().is_err());
}

#[test]
fn a_window_reading_has_no_stars() {
    let reading = seal(
        birth((2000, 8, 22), BirthTime::Unknown, "UTC", Some(NEW_YORK)),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        with_stars(traditional()),
    )
    .unwrap();
    assert!(reading.stars.is_none());
    reopen(&reading);
}
