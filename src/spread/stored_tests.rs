// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Layouts stored before L7 still validate and read (declared-lens D40, D42).

use serde::Serialize;
use serde_json::json;

use super::*;

/// A relation as the pre-L7 identity serialized it: the kind by its old
/// name, in the struct's field order.
#[derive(Serialize)]
struct OldRelation<'a, P> {
    from: P,
    to: P,
    kind: &'a str,
    label: &'a str,
}

#[derive(Serialize)]
struct OldTemplateIdentity<'a> {
    schema: &'a str,
    label: &'a str,
    positions: &'a [SpreadPosition],
    relations: &'a [OldRelation<'a, &'a str>],
}

#[derive(Serialize)]
struct OldThreeCardIdentity<'a> {
    schema: &'a str,
    session_id: &'a str,
    placements: &'a [ThreeCardPlacement],
    relations: &'a [OldRelation<'a, ThreeCardPosition>],
}

const SESSION: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const READING: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// A pre-L7 template as its JSON stored it: kinds by old name, in the old
/// enum's canonical order (supports before questions for one pair), and the
/// id the old code took over that JSON.
fn stored_template() -> serde_json::Value {
    let positions = [
        SpreadPosition::new("east", "East"),
        SpreadPosition::new("north", "North"),
        SpreadPosition::new("south", "South"),
    ];
    let old = |from, to, kind, label| OldRelation {
        from,
        to,
        kind,
        label,
    };
    let relations = [
        old("east", "north", "supports", "holds the north"),
        old("east", "north", "questions", "tests the north"),
        old("south", "east", "next_step", "answers the east"),
    ];
    let id = canonical_digest(&OldTemplateIdentity {
        schema: SPREAD_TEMPLATE_SCHEMA,
        label: "Old directions",
        positions: &positions,
        relations: &relations,
    });
    json!({
        "schema": SPREAD_TEMPLATE_SCHEMA,
        "id": id,
        "label": "Old directions",
        "positions": positions,
        "relations": relations,
    })
}

#[test]
fn a_template_stored_before_l7_validates_and_reads_its_old_names() {
    let stored = stored_template();
    let template: SpreadTemplate = serde_json::from_value(stored.clone()).unwrap();
    template
        .validate()
        .expect("the stored id and order still hold (D40)");
    assert_eq!(serde_json::to_value(&template).unwrap(), stored);
    let readings = template
        .relations
        .iter()
        .map(|relation| relation.reading().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(
        readings,
        [
            ("east", "north", ids::REL_SUPPORTS),
            ("east", "north", ids::REL_QUESTIONS),
            // An old next_step ran from the later card to the earlier (D42).
            ("east", "south", ids::REL_NEXT_STEP),
        ]
    );
}

#[test]
fn a_three_card_spread_stored_before_l7_validates() {
    let placements = ThreeCardPosition::ALL.map(|position| ThreeCardPlacement {
        position,
        reading_id: READING.to_string(),
    });
    let relations = [
        OldRelation {
            from: ThreeCardPosition::Tension,
            to: ThreeCardPosition::Foundation,
            kind: "questions",
            label: "tests the foundation",
        },
        OldRelation {
            from: ThreeCardPosition::NextStep,
            to: ThreeCardPosition::Tension,
            kind: "next_step",
            label: "answers the tension",
        },
    ];
    let id = canonical_digest(&OldThreeCardIdentity {
        schema: THREE_CARD_SPREAD_SCHEMA,
        session_id: SESSION,
        placements: &placements,
        relations: &relations,
    });
    let stored = json!({
        "schema": THREE_CARD_SPREAD_SCHEMA,
        "id": id,
        "session_id": SESSION,
        "placements": placements,
        "relations": relations,
    });
    let spread: ThreeCardSpread = serde_json::from_value(stored).unwrap();
    spread.validate().expect("the stored id still holds (D40)");
    assert_eq!(
        spread.relations[1].resolved(),
        Some((
            ThreeCardPosition::Tension,
            ThreeCardPosition::NextStep,
            ids::REL_NEXT_STEP
        ))
    );
}

#[test]
fn a_layout_naming_a_relation_by_curie_resolves_to_its_id() {
    let template = SpreadTemplate::new(
        "New directions",
        [
            SpreadPosition::new("east", "East"),
            SpreadPosition::new("north", "North"),
        ],
        [SpreadRelation::new(
            "east",
            "rel:supports",
            "north",
            "holds the north",
        )],
    )
    .unwrap();
    assert_eq!(
        template.relations[0].reading(),
        Some(("east", "north", ids::REL_SUPPORTS))
    );
    assert!(
        SpreadTemplate::new(
            "Unknown relation",
            [
                SpreadPosition::new("east", "East"),
                SpreadPosition::new("north", "North"),
            ],
            [SpreadRelation::new(
                "east",
                "rel:nothing",
                "north",
                "names nothing"
            )],
        )
        .is_err()
    );
}
