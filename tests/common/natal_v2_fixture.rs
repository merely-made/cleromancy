// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! Synthetic births and the seal, reopen and tamper helpers for natal v2 tests.
#![allow(dead_code)]

use cleromancy::civil_time::CivilTimeBasis;
use cleromancy::natal::FoldChoice;
use cleromancy::natal_v2::{NatalDraft, NatalReadingV2};
use dramatis::{birth::*, subject::SubjectRef};

pub const ZONE_FROM_1970: CivilTimeBasis = CivilTimeBasis::ZoneDatabase {
    accept_pre_1970_history: false,
};
pub const ZONE_ACCEPTED: CivilTimeBasis = CivilTimeBasis::ZoneDatabase {
    accept_pre_1970_history: true,
};

pub fn birth(
    date: (i32, u8, u8),
    time: BirthTime,
    zone: &str,
    place: Option<(i32, i32)>,
) -> personal_facts::BirthResource {
    birth_in(date, time, Some(zone), place)
}

pub fn birth_in(
    date: (i32, u8, u8),
    time: BirthTime,
    zone: Option<&str>,
    place: Option<(i32, i32)>,
) -> personal_facts::BirthResource {
    let facts = BirthFacts {
        schema: BIRTH_FACTS_SCHEMA.into(),
        subject: SubjectRef::Profile {
            id: personae::ProfileId("synthetic-subject".into()),
        },
        date: CivilDate::new(date.0, date.1, date.2).unwrap(),
        time,
        place: place.map(|(lat, lon)| BirthPlace {
            label: "Public synthetic coordinate fixture".into(),
            latitude_microdegrees: Some(lat),
            longitude_microdegrees: Some(lon),
            precision: "Public synthetic".into(),
        }),
        timezone: zone.map(Into::into),
        source: FactSource {
            label: "Public synthetic birth fixture".into(),
            reference: None,
        },
    };
    personal_facts::birth_resource(&facts).unwrap()
}

pub fn known(hour: u8, minute: u8, second: u8) -> BirthTime {
    BirthTime::Known {
        hour,
        minute,
        second,
    }
}

pub const NEW_YORK: (i32, i32) = (40_712_800, -74_006_000);

pub fn seal(
    birth: personal_facts::BirthResource,
    basis: CivilTimeBasis,
    fold: FoldChoice,
    settings: cleromancy::chart_settings::ChartSettings,
) -> Result<NatalReadingV2, String> {
    seal_as("acting-persona", birth, basis, fold, settings)
}

pub fn seal_as(
    persona: &str,
    birth: personal_facts::BirthResource,
    basis: CivilTimeBasis,
    fold: FoldChoice,
    settings: cleromancy::chart_settings::ChartSettings,
) -> Result<NatalReadingV2, String> {
    NatalReadingV2::seal(NatalDraft {
        persona: persona.into(),
        subject_label: "Synthetic subject".into(),
        birth,
        question: "How might I reflect on this occasion?".into(),
        time_basis: basis,
        fold,
        settings,
        orientation: None,
        created_at_ms: 1_792_149_302_000,
        nonce: "00000000000000000000000000000009".into(),
    })
}

/// The id a tamperer would compute, so validation must catch the change by
/// recomputing the facts rather than by the digest.
pub fn reidentified(mut reading: NatalReadingV2) -> NatalReadingV2 {
    let mut value = serde_json::to_value(&reading).unwrap();
    value.as_object_mut().unwrap().remove("id");
    reading.id = cleromancy_draw::canonical_digest(&value);
    reading
}

pub fn reopen(reading: &NatalReadingV2) -> NatalReadingV2 {
    let bytes = serde_json::to_vec(reading).unwrap();
    let reopened: NatalReadingV2 = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(&reopened, reading);
    assert_eq!(serde_json::to_vec(&reopened).unwrap(), bytes);
    reopened.validate().unwrap();
    reopened
}
