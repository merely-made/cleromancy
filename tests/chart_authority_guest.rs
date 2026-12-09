// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Second-edition natal readings, saved chart settings and remembered civil
//! time bases through the wasm authority guest (astrology gaps plan, P2, and
//! P3's window readings): two applications share the admitted records, and a
//! reading whose facts or inputs changed under a forged seal and address is
//! refused by replay.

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
use cleromancy::chart_settings::{SavedChartSettings, modern_western};
use cleromancy::civil_time::{
    CIVIL_TIME_BASIS_FACET, CivilTimeBasis, OffsetSource, RememberedBasis,
};
use cleromancy::natal::FoldChoice;
use cleromancy::natal_v2::{NATAL_V2_FACET, NatalDraft, NatalReadingV2};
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
        settings: modern_western(),
        orientation: None,
        created_at_ms: 1_792_149_302_000,
        nonce: "0000000000000000000000000000000a".into(),
    })
    .unwrap()
}

/// A content seal recomputed over the changed record, as a forger would.
fn forge(mut value: serde_json::Value) -> NatalReadingV2 {
    value.as_object_mut().unwrap().remove("id");
    value["id"] = json!(cleromancy_draw::canonical_digest(&value));
    serde_json::from_value(value).unwrap()
}

/// The edits that store a record at its own node.
fn stored_at_its_address(record: &NatalReadingV2) -> Vec<CapturedDelta> {
    let url = record.address();
    let node_id = Graph::node_namespace_id(&url).to_string();
    vec![
        CapturedDelta::ReplayAddNodeWithIdIfMissing {
            id: node_id.clone(),
            url,
            position: [0.0, 0.0],
        },
        CapturedDelta::ReplaySetNodeFacetById {
            node_id,
            facet: NATAL_V2_FACET.into(),
            value_json: serde_json::to_string(record).unwrap(),
        },
    ]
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
    assert_eq!(exact.points.len(), 10);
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
    host.save_chart_settings(&settings).unwrap();
    host.remember_basis(&basis).unwrap();
    host.insert_natal_reflection(&reflection).unwrap();
    assert_eq!(
        product
            .invoke(apply(&initial, captured.lock().unwrap().clone()))
            .unwrap(),
        IntentResult::Accepted
    );
    let shared = graph(&mut other);
    let current = disclosed_graph(&mut other, &shared);
    let host =
        cleromancy::CleromancyHost::candidate(current.clone().into_graph().unwrap()).unwrap();
    let mut shared_readings = host.natal_v2_readings().unwrap();
    shared_readings.sort_by(|a, b| a.id.cmp(&b.id));
    let mut expected = vec![record.clone(), window.clone()];
    expected.sort_by(|a, b| a.id.cmp(&b.id));
    assert_eq!(shared_readings, expected);
    assert_eq!(host.chart_settings_profiles().unwrap(), vec![settings]);
    assert_eq!(host.remembered_bases().unwrap(), vec![basis]);
    assert_eq!(
        host.natal_reflections(&record.id).unwrap(),
        vec![reflection]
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
        let bad = forge(faulty(fault, &record, &window));
        let refusal = bad.validate().unwrap_err();
        let before = graph(&mut other);
        let result = other
            .invoke(apply(&before, stored_at_its_address(&bad)))
            .unwrap();
        assert!(
            matches!(&result, IntentResult::Rejected { reason } if reason.contains(&refusal)),
            "{fault}: {result:?}"
        );
        let after = graph(&mut other);
        assert_eq!(after.scene.revision, before.scene.revision, "{fault}");
        assert_eq!(
            serde_json::to_value(disclosed_graph(&mut other, &after)).unwrap(),
            serde_json::to_value(&current).unwrap(),
            "{fault}"
        );
    }
}
