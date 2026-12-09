// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Second-edition natal readings, saved chart settings and remembered civil
//! time bases through the wasm authority guest (astrology gaps plan, P2, and
//! P3's window readings, P10's transits): two applications share the
//! admitted records, and a reading whose facts or inputs changed under a
//! forged seal and address is refused by replay, as is a transit reading
//! sealed over natal points its natal reading does not hold. P11's
//! progressions and P12's returns, a solar return found from an exact birth
//! and one spanning a day from a birth without a time, travel the same way,
//! as do P13's synastry (one chart over its window) and composites, a
//! midpoint and a Davison chart. P9's fixed stars and P7's Lahiri zodiac
//! ride on the second reading; a forged star contact or ayanamsa is refused.

#[allow(dead_code)]
#[path = "common/fixture_wallet.rs"]
mod fixture_wallet;
mod common {
    #[allow(dead_code)]
    pub mod authority_pack {
        include!("common/authority_pack.rs");
    }
}
#[allow(dead_code)]
#[path = "common/divination_route.rs"]
mod divination_route;
use divination_route::*;

use cleromancy::chart::ChartOutcome;
use cleromancy::chart::stars::StarSettings;
use cleromancy::chart_settings::{ChartSettings, SavedChartSettings, Zodiac, modern_western};
use cleromancy::civil_time::{
    CIVIL_TIME_BASIS_FACET, CivilTimeBasis, OffsetSource, RememberedBasis,
};
use cleromancy::natal::FoldChoice;
use cleromancy::natal_v2::{NATAL_V2_FACET, NatalDraft, NatalReadingV2};
use cleromancy::timing::composite::{
    COMPOSITE_FACET, CompositeMethod, CompositeReading, CompositeSettings,
};
use cleromancy::timing::progressions::{
    PROGRESSIONS_FACET, ProgressionReading, ProgressionSettings,
};
use cleromancy::timing::returns::{
    RETURNS_FACET, ReturnBody, ReturnOutcome, ReturnReading, ReturnSettings,
};
use cleromancy::timing::synastry::{SYNASTRY_FACET, SynastryReading, SynastrySettings};
use cleromancy::timing::transits::{TRANSITS_FACET, TransitForm, TransitReading, TransitSettings};
use cleromancy::timing::{NatalReference, utc_instant};
use graphshell_host::endpoint_catalog::ResidentEndpointSession;
use kernel::graph::{CapturedDelta, Graph};
use serde_json::json;

fn reading() -> NatalReadingV2 {
    seal(
        json!({"year": 1930, "month": 5, "day": 1}),
        json!({"Known": {"hour": 12, "minute": 0, "second": 0}}),
        CivilTimeBasis::ExplicitOffset {
            offset_seconds: -14_400,
            source: OffsetSource::BirthRecord,
            note: "Eastern Daylight Time, as the certificate states".into(),
        },
    )
}

/// A second exact birth, for composites, with the traditional stars on at
/// a 3 degree orb: the Sun stands about two degrees short of Regulus.
fn second_reading() -> NatalReadingV2 {
    let mut settings = modern_western();
    settings.zodiac = Zodiac::Sidereal {
        ayanamsa: cleromancy::chart::zodiac::named()[0].clone(),
    };
    settings.stars = StarSettings {
        orb_microdegrees: 3_000_000,
        ..StarSettings::traditional(turquet::stars::bundled())
    };
    seal_with(
        settings,
        json!({"year": 1932, "month": 8, "day": 20}),
        json!({"Known": {"hour": 6, "minute": 30, "second": 0}}),
        CivilTimeBasis::ExplicitOffset {
            offset_seconds: -14_400,
            source: OffsetSource::BirthRecord,
            note: "Eastern Daylight Time, as the certificate states".into(),
        },
    )
}

/// An unknown time: the reading spans the civil day.
fn window_reading() -> NatalReadingV2 {
    seal(
        json!({"year": 2000, "month": 1, "day": 2}),
        json!("Unknown"),
        CivilTimeBasis::ZoneDatabase {
            accept_pre_1970_history: false,
        },
    )
}

fn seal(
    date: serde_json::Value,
    time: serde_json::Value,
    time_basis: CivilTimeBasis,
) -> NatalReadingV2 {
    seal_with(modern_western(), date, time, time_basis)
}

fn seal_with(
    settings: ChartSettings,
    date: serde_json::Value,
    time: serde_json::Value,
    time_basis: CivilTimeBasis,
) -> NatalReadingV2 {
    let facts: dramatis::birth::BirthFacts = serde_json::from_value(json!({
        "schema": "dramatis.birth-facts/v1",
        "subject": {"Profile": {"id": "public-natal-subject"}},
        "date": date,
        "time": time,
        "place": {
            "label": "Public coordinate fixture",
            "latitude_microdegrees": 40712800,
            "longitude_microdegrees": -74006000,
            "precision": "Public synthetic"
        },
        "timezone": "America/New_York",
        "source": {"label": "Public product-authority fixture", "reference": null}
    }))
    .unwrap();
    NatalReadingV2::seal(NatalDraft {
        persona: "public-source-persona".into(),
        subject_label: "Public natal subject".into(),
        birth: personal_facts::birth_resource(&facts).unwrap(),
        question: "A synthetic natal question".into(),
        time_basis,
        fold: FoldChoice::Refuse,
        settings,
        orientation: None,
        created_at_ms: 1_792_149_302_000,
        nonce: "0000000000000000000000000000000a".into(),
    })
    .unwrap()
}

const TRANSIT_NONCE: &str = "0000000000000000000000000000000c";

/// A snapshot at the 2024 eclipse and a ten-day search of the Sun.
fn transits(record: &NatalReadingV2) -> [TransitReading; 2] {
    let natal = NatalReference::of_v2(record).unwrap();
    let snapshot = TransitForm::Snapshot {
        instant: utc_instant(1_712_599_200_000).unwrap(),
        place: None,
        chart: Box::new(modern_western()),
    };
    let search = TransitForm::Search {
        start_unix_milliseconds: 1_710_892_800_000,
        end_unix_milliseconds: 1_711_756_800_000,
    };
    let sun = TransitSettings {
        transiting: vec!["sun".into()],
        ..TransitSettings::default()
    };
    [(snapshot, TransitSettings::default()), (search, sun)].map(|(form, settings)| {
        TransitReading::seal(
            natal.clone(),
            settings,
            form,
            record.created_at_ms + 2,
            TRANSIT_NONCE.into(),
        )
        .unwrap()
    })
}

fn by_id<T>(mut records: Vec<T>, id: impl Fn(&T) -> &String) -> Vec<T> {
    records.sort_by(|a, b| id(a).cmp(id(b)));
    records
}

/// A content seal recomputed over the changed record, as a forger would.
fn forge<T: serde::de::DeserializeOwned>(mut value: serde_json::Value) -> T {
    value.as_object_mut().unwrap().remove("id");
    value["id"] = json!(cleromancy_draw::canonical_digest(&value));
    serde_json::from_value(value).unwrap()
}

/// The edits that store a record at its own node.
fn stored_at(url: String, facet: &str, record: &impl serde::Serialize) -> Vec<CapturedDelta> {
    let node_id = Graph::node_namespace_id(&url).to_string();
    vec![
        CapturedDelta::ReplayAddNodeWithIdIfMissing {
            id: node_id.clone(),
            url,
            position: [0.0, 0.0],
        },
        CapturedDelta::ReplaySetNodeFacetById {
            node_id,
            facet: facet.into(),
            value_json: serde_json::to_string(record).unwrap(),
        },
    ]
}

/// Replay refuses the edits with `refusal` and the shared graph is unchanged.
fn refused(
    other: &mut ResidentEndpointSession,
    current: &impl serde::Serialize,
    edits: Vec<CapturedDelta>,
    refusal: &str,
    label: &str,
) {
    let before = graph(other);
    let result = other.invoke(apply(&before, edits)).unwrap();
    assert!(
        matches!(&result, IntentResult::Rejected { reason } if reason.contains(refusal)),
        "{label}: {result:?}"
    );
    let after = graph(other);
    assert_eq!(after.scene.revision, before.scene.revision, "{label}");
    assert_eq!(
        serde_json::to_value(disclosed_graph(other, &after)).unwrap(),
        serde_json::to_value(current).unwrap(),
        "{label}"
    );
}

/// A transit reading carrying one forged fact.
fn faulty_transit(fault: &str, [snapshot, search]: &[TransitReading; 2]) -> serde_json::Value {
    if fault == "transit-hit" {
        let mut value = serde_json::to_value(snapshot).unwrap();
        value["facts"]["hits"][0]["deviation_microdegrees"] = json!(0);
        value
    } else {
        let mut value = serde_json::to_value(search).unwrap();
        let at = &mut value["facts"]["events"][0]["earliest_unix_milliseconds"];
        *at = json!(at.as_i64().unwrap() - 60_000);
        value
    }
}

/// The record carrying one forged fact.
fn faulty(fault: &str, record: &NatalReadingV2, window: &NatalReadingV2) -> serde_json::Value {
    let mut value = serde_json::to_value(if fault.starts_with("window") {
        window
    } else {
        record
    })
    .unwrap();
    match fault {
        "offset" => value["time_basis"]["offset_seconds"] = json!(-18_000),
        "longitude" => {
            let longitude = &mut value["chart"]["outcome"]["points"][0]["longitude_microdegrees"];
            *longitude = json!(longitude.as_u64().unwrap() + 1);
        },
        "aspect" => value["aspects"]["hits"][0]["deviation_microdegrees"] = json!(0),
        "phase" => {
            let phase = &mut value["aspects"]["hits"][0]["phase"];
            *phase = json!(if phase == "applying" {
                "separating"
            } else {
                "applying"
            });
        },
        "window-aspect" => {
            let holds = &mut value["window_aspects"]["hits"][0]["holds"];
            *holds = json!(if holds == "whole" { "part" } else { "whole" });
        },
        _ => {
            let longitude =
                &mut value["chart"]["outcome"]["points"][0]["at_end"]["longitude_microdegrees"];
            *longitude = json!(longitude.as_u64().unwrap() + 1);
        },
    }
    value
}

#[tokio::test(flavor = "multi_thread")]
async fn second_edition_records_cross_apps_and_forged_facts_are_refused() {
    let fixture = fixture().await;
    let mut product = fixture.attach("turnstone").await;
    let mut other = fixture.attach("knot-editor").await;
    let initial = graph(&mut product);
    let mut candidate = disclosed_graph(&mut product, &initial)
        .into_graph()
        .unwrap();
    let captured = Arc::new(std::sync::Mutex::new(Vec::new()));
    let held = captured.clone();
    candidate.set_recorder(Some(Arc::new(move |delta| {
        held.lock().unwrap().push(delta.clone())
    })));
    let record = reading();
    let window = window_reading();
    assert!(matches!(window.chart.outcome, ChartOutcome::Window(_)));
    let exact = record.exact().expect("an exact chart");
    assert_eq!(exact.points.len(), 11, "the ten bodies and Chiron");
    assert!(!record.aspects.as_ref().unwrap().hits.is_empty());
    let settings = SavedChartSettings {
        settings: modern_western(),
        saved_at_ms: 1_792_149_301_000,
    };
    let basis = RememberedBasis {
        schema: CIVIL_TIME_BASIS_FACET.into(),
        birth_revision: record.birth.resource.revision.clone(),
        basis: record.time_basis.clone(),
        fold: record.fold,
        saved_at_ms: record.created_at_ms,
    };
    let reflection = cleromancy::Reflection::new(
        record.id.clone(),
        record.created_at_ms + 1,
        "0000000000000000000000000000000b",
        "A synthetic reflection",
    )
    .unwrap();
    let mut host = cleromancy::CleromancyHost::candidate(candidate).unwrap();
    host.insert_natal_v2(&record).unwrap();
    host.insert_natal_v2(&window).unwrap();
    let second = second_reading();
    host.insert_natal_v2(&second).unwrap();
    host.save_chart_settings(&settings).unwrap();
    host.remember_basis(&basis).unwrap();
    host.insert_natal_reflection(&reflection).unwrap();
    let transit = transits(&record);
    for reading in &transit {
        host.insert_transits(reading).unwrap();
    }
    // The product saves one reading per action. These records go in three
    // saves, as a person would make them, so one checker call does not
    // recompute every record of this test at once (2e10 fuel by default).
    let saved = std::mem::take(&mut *captured.lock().unwrap());
    assert_eq!(
        product.invoke(apply(&initial, saved)).unwrap(),
        IntentResult::Accepted
    );
    let saved_once = graph(&mut product);
    let progression = ProgressionReading::seal(
        NatalReference::of_v2(&record).unwrap(),
        ProgressionSettings::secondary(&modern_western()),
        1_577_836_800_000,
        record.created_at_ms + 3,
        TRANSIT_NONCE.into(),
    )
    .unwrap();
    assert!(!progression.facts.stations.is_empty());
    host.insert_timing(&progression).unwrap();
    let returns = [&record, &window].map(|natal| {
        ReturnReading::seal(
            NatalReference::of_v2(natal).unwrap(),
            ReturnSettings::new(ReturnBody::Sun, &modern_western()),
            1_577_836_800_000,
            record.created_at_ms + 4,
            TRANSIT_NONCE.into(),
        )
        .unwrap()
    });
    assert!(matches!(
        returns[0].facts.outcome,
        ReturnOutcome::Found { .. }
    ));
    assert!(matches!(
        returns[1].facts.outcome,
        ReturnOutcome::Interval { .. }
    ));
    for reading in &returns {
        host.insert_timing(reading).unwrap();
    }
    let saved = std::mem::take(&mut *captured.lock().unwrap());
    assert_eq!(
        product.invoke(apply(&saved_once, saved)).unwrap(),
        IntentResult::Accepted
    );
    let saved_twice = graph(&mut product);
    let reference = |natal: &NatalReadingV2| NatalReference::of_v2(natal).unwrap();
    let synastry = SynastryReading::seal(
        reference(&record),
        reference(&window),
        SynastrySettings::new(&modern_western()),
        record.created_at_ms + 5,
        TRANSIT_NONCE.into(),
    )
    .unwrap();
    host.insert_timing(&synastry).unwrap();
    let composites = [CompositeMethod::Midpoint, CompositeMethod::Davison].map(|method| {
        CompositeReading::seal(
            reference(&record),
            reference(&second),
            CompositeSettings::new(method, &modern_western()),
            record.created_at_ms + 6,
            TRANSIT_NONCE.into(),
        )
        .unwrap()
    });
    for reading in &composites {
        host.insert_timing(reading).unwrap();
    }
    assert_eq!(
        product
            .invoke(apply(&saved_twice, captured.lock().unwrap().clone()))
            .unwrap(),
        IntentResult::Accepted
    );
    let shared = graph(&mut other);
    let current = disclosed_graph(&mut other, &shared);
    let host =
        cleromancy::CleromancyHost::candidate(current.clone().into_graph().unwrap()).unwrap();
    assert_eq!(
        by_id(host.natal_v2_readings().unwrap(), |r| &r.id),
        by_id(vec![record.clone(), window.clone(), second.clone()], |r| &r
            .id)
    );
    assert_eq!(host.chart_settings_profiles().unwrap(), vec![settings]);
    assert_eq!(host.remembered_bases().unwrap(), vec![basis]);
    assert_eq!(
        host.natal_reflections(&record.id).unwrap(),
        vec![reflection]
    );
    assert_eq!(
        by_id(host.transit_readings().unwrap(), |r| &r.id),
        by_id(transit.to_vec(), |r| &r.id)
    );
    assert_eq!(
        host.timing_readings::<ProgressionReading>().unwrap(),
        vec![progression.clone()]
    );
    assert_eq!(
        by_id(host.timing_readings::<ReturnReading>().unwrap(), |r| &r.id),
        by_id(returns.to_vec(), |r| &r.id)
    );
    assert_eq!(
        host.timing_readings::<SynastryReading>().unwrap(),
        vec![synastry.clone()]
    );
    assert_eq!(
        by_id(host.timing_readings::<CompositeReading>().unwrap(), |r| &r
            .id),
        by_id(composites.to_vec(), |r| &r.id)
    );

    assert!(!window.window_aspects.as_ref().unwrap().hits.is_empty());
    for fault in [
        "offset",
        "longitude",
        "aspect",
        "phase",
        "window",
        "window-aspect",
    ] {
        let bad: NatalReadingV2 = forge(faulty(fault, &record, &window));
        let refusal = bad.validate().unwrap_err();
        let edits = stored_at(bad.address(), NATAL_V2_FACET, &bad);
        refused(&mut other, &current, edits, &refusal, fault);
    }
    let stars = second.stars.as_ref().expect("the second reading has stars");
    assert!(stars.contacts.iter().any(|c| c.point == "sun"));
    let mut value = serde_json::to_value(&second).unwrap();
    let deviation = &mut value["stars"]["contacts"][0]["deviation_microdegrees"];
    *deviation = json!(deviation.as_i64().unwrap() + 1);
    let bad: NatalReadingV2 = forge(value);
    let refusal = bad.validate().unwrap_err();
    assert!(refusal.contains("star"), "{refusal}");
    let edits = stored_at(bad.address(), NATAL_V2_FACET, &bad);
    refused(&mut other, &current, edits, &refusal, "star-contact");
    let mut value = serde_json::to_value(&second).unwrap();
    let ayanamsa = &mut value["chart"]["outcome"]["zodiac"]["ayanamsa_microdegrees"];
    *ayanamsa = json!(ayanamsa.as_u64().expect("the second reading is sidereal") + 1);
    let bad: NatalReadingV2 = forge(value);
    let refusal = bad.validate().unwrap_err();
    let edits = stored_at(bad.address(), NATAL_V2_FACET, &bad);
    refused(&mut other, &current, edits, &refusal, "ayanamsa");
    forged_timing_is_refused(&mut other, &current, &transit, &progression);
    for (fault, reading) in [("return-time", &returns[0]), ("return-span", &returns[1])] {
        let mut value = serde_json::to_value(reading).unwrap();
        let field = if fault == "return-time" {
            "return_unix_milliseconds"
        } else {
            "earliest_unix_milliseconds"
        };
        let at = &mut value["facts"]["outcome"][field];
        *at = json!(at.as_i64().unwrap() + 60_000);
        let bad: ReturnReading = forge(value);
        let refusal = bad.validate().unwrap_err();
        let edits = stored_at(bad.address(), RETURNS_FACET, &bad);
        refused(&mut other, &current, edits, &refusal, fault);
    }
    let mut value = serde_json::to_value(&synastry).unwrap();
    let least = &mut value["facts"]["aspects"]["hits"][0]["least_deviation_microdegrees"];
    *least = json!(least.as_u64().unwrap() + 1);
    let bad: SynastryReading = forge(value);
    let refusal = bad.validate().unwrap_err();
    let edits = stored_at(bad.address(), SYNASTRY_FACET, &bad);
    refused(&mut other, &current, edits, &refusal, "synastry-hit");
    for (fault, reading, field) in [
        (
            "composite-point",
            &composites[0],
            "/facts/points/0/longitude_microdegrees",
        ),
        (
            "davison-place",
            &composites[1],
            "/facts/latitude_microdegrees",
        ),
    ] {
        let mut value = serde_json::to_value(reading).unwrap();
        let at = value.pointer_mut(field).unwrap();
        *at = json!(at.as_i64().unwrap() + 1);
        let bad: CompositeReading = forge(value);
        let refusal = bad.validate().unwrap_err();
        let edits = stored_at(bad.address(), COMPOSITE_FACET, &bad);
        refused(&mut other, &current, edits, &refusal, fault);
    }
}

/// Forged transit and progression facts, and a transit sealed over a natal
/// point the stored reading does not hold, are refused by replay.
fn forged_timing_is_refused(
    other: &mut ResidentEndpointSession,
    current: &impl serde::Serialize,
    transit: &[TransitReading; 2],
    progression: &ProgressionReading,
) {
    for fault in ["transit-hit", "transit-event"] {
        let bad: TransitReading = forge(faulty_transit(fault, transit));
        let refusal = bad.validate().unwrap_err();
        let edits = stored_at(bad.address(), TRANSITS_FACET, &bad);
        refused(other, current, edits, &refusal, fault);
    }
    // Sealed honestly over a natal point the stored reading does not hold.
    let mut moved = transit[0].natal.clone();
    moved.points[0].longitude_microdegrees += 1;
    let [snapshot, _] = transit;
    let bad = TransitReading::seal(
        moved,
        snapshot.settings.clone(),
        snapshot.form.clone(),
        snapshot.created_at_ms,
        TRANSIT_NONCE.into(),
    )
    .unwrap();
    let edits = stored_at(bad.address(), TRANSITS_FACET, &bad);
    refused(
        other,
        current,
        edits,
        "natal reference differs",
        "reference",
    );
    for fault in ["progression-arc", "progression-station"] {
        let mut value = serde_json::to_value(progression).unwrap();
        if fault == "progression-arc" {
            let arc = &mut value["facts"]["arc_microdegrees"];
            *arc = json!(arc.as_i64().unwrap() + 1);
        } else {
            let at = &mut value["facts"]["stations"][0]["life_unix_milliseconds"];
            *at = json!(at.as_i64().unwrap() + 86_400_000);
        }
        let bad: ProgressionReading = forge(value);
        let refusal = bad.validate().unwrap_err();
        let edits = stored_at(bad.address(), PROGRESSIONS_FACET, &bad);
        refused(other, current, edits, &refusal, fault);
    }
}
