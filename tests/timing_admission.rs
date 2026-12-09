// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0
//! How the sandboxed checker treats timing records (plan Q11): the whole
//! graph pass checks identities and references without recomputing facts,
//! the before/after pass recomputes only records the admitted graph did not
//! hold, and neither leaves anything behind for the native check.

#[path = "common/natal_v2_fixture.rs"]
mod fixture;
use fixture::*;

use cleromancy::CleromancyHost;
use cleromancy::chart_settings::modern_western;
use cleromancy::host::{admit_divination_graph, validate_divination_graph};
use cleromancy::natal::FoldChoice;
use cleromancy::recompute::without_recomputation;
use cleromancy::timing::NatalReference;
use cleromancy::timing::transits::{TRANSITS_FACET, TransitForm, TransitReading, TransitSettings};
use kernel::graph::{CapturedDelta, Graph, replay_captured_deltas_onto};
use muniment::MemoryBackend;

const NONCE: &str = "0123456789abcdef0123456789abcdef";
const DAY: i64 = 86_400_000;

fn stored_at(graph: &mut Graph, reading: &TransitReading) {
    let url = reading.address();
    let node_id = Graph::node_namespace_id(&url).to_string();
    replay_captured_deltas_onto(
        graph,
        [
            CapturedDelta::ReplayAddNodeWithIdIfMissing {
                id: node_id.clone(),
                url,
                position: [0.0, 0.0],
            },
            CapturedDelta::ReplaySetNodeFacetById {
                node_id,
                facet: TRANSITS_FACET.into(),
                value_json: serde_json::to_string(reading).unwrap(),
            },
        ],
    );
}

/// A transit reading sealed honestly, then given an event a day late and a
/// fresh identity over the changed facts.
fn forged(reference: NatalReference) -> TransitReading {
    let start = 1_735_689_600_000;
    let honest = TransitReading::seal(
        reference,
        TransitSettings {
            transiting: vec!["sun".into()],
            ..TransitSettings::default()
        },
        TransitForm::Search {
            start_unix_milliseconds: start,
            end_unix_milliseconds: start + 10 * DAY,
        },
        1,
        NONCE.into(),
    )
    .unwrap();
    let mut value = serde_json::to_value(&honest).unwrap();
    let at = &mut value["facts"]["events"][0]["earliest_unix_milliseconds"];
    *at = serde_json::json!(at.as_i64().unwrap() + DAY);
    value.as_object_mut().unwrap().remove("id");
    value["id"] = serde_json::json!(cleromancy_draw::canonical_digest(&value));
    serde_json::from_value(value).unwrap()
}

#[test]
fn only_records_new_to_the_admitted_graph_are_recomputed() {
    let natal = fixture::seal(
        birth(
            (1995, 3, 1),
            known(12, 0, 0),
            "America/New_York",
            Some(NEW_YORK),
        ),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap();
    let mut host = CleromancyHost::empty(MemoryBackend::new());
    host.insert_natal_v2(&natal).unwrap();
    let before = host.graph().clone();
    let bad = forged(NatalReference::of_v2(&natal).unwrap());
    let mut after = before.clone();
    stored_at(&mut after, &bad);

    let refusal = validate_divination_graph(&after).unwrap_err().to_string();
    assert!(refusal.contains("differ"), "{refusal}");
    // The whole-graph pass checks the identity and the natal reference only.
    without_recomputation(|| validate_divination_graph(&after)).unwrap();
    // New to the admitted graph: recomputed and refused.
    assert!(admit_divination_graph(&before, &after).is_err());
    // Already held by the admitted graph: not recomputed.
    admit_divination_graph(&after, &after).unwrap();
    // Neither pass is remembered.
    assert!(validate_divination_graph(&after).is_err());
    assert!(admit_divination_graph(&before, &after).is_err());
}

#[test]
fn a_search_too_large_for_one_record_is_refused_with_what_to_narrow() {
    let natal = fixture::seal(
        birth(
            (1995, 3, 1),
            known(12, 0, 0),
            "America/New_York",
            Some(NEW_YORK),
        ),
        ZONE_FROM_1970,
        FoldChoice::Refuse,
        modern_western(),
    )
    .unwrap();
    let start = 1_735_689_600_000;
    let refusal = TransitReading::seal(
        NatalReference::of_v2(&natal).unwrap(),
        TransitSettings::default(),
        TransitForm::Search {
            start_unix_milliseconds: start,
            end_unix_milliseconds: start + 120 * DAY,
        },
        1,
        NONCE.into(),
    )
    .unwrap_err();
    assert!(refusal.contains("too large to store"), "{refusal}");
    assert!(refusal.contains("shorter window"), "{refusal}");
}
