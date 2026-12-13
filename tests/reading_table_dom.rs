// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

#[path = "support/cleromancy_dom.rs"]
mod dom;
use cambium_genet_winit_host::{KeyPress, NamedKey};
use cleromancy::{
    CleromancyHost, Consultation, ConsultationDetail, ContextDraft, SelectionMode, SpreadRelation,
    SpreadTemplateDraft,
    reading_scene::{TableLayout, reading_scene},
    ui::table::{CardSize, Lines},
};
use dom::{attr_at_key, harness, rect_at_key};
use pollster::block_on;

type Store = Consultation<muniment::MemoryBackend>;

#[test]
fn pointer_moves_the_slot_without_turning_a_card() {
    let (mut c, context, field) = store();
    let detail = block_on(c.read_three_card(&context, &field)).unwrap();
    let catalog = c.catalog().unwrap();
    let mut h = harness(catalog.clone());
    h.update(|ui| ui.present_reading(catalog, detail.clone()));
    assert!(dom::click_key(&mut h, "arrange-table").is_none());
    let key = "scene-card:tension";
    let (x, y, w, height) = rect_at_key(&h, key);
    let (u, v) = (x + w / 2., y + height / 2.);
    h.press_at(u, v);
    assert!(h.pointer_capture().is_some());
    h.move_to(u + 18., v + 10.);
    h.relayout();
    h.release_at(u + 18., v + 10.);
    assert!(h.pointer_capture().is_none());
    assert!(dom::click_key(&mut h, "save-table").is_none());
    let (left, top, _, _) = rect_at_key(&h, key);
    assert!(
        (left - x - 18.).abs() < 2. && (top - y - 10.).abs() < 2.,
        "{x},{y} -> {left},{top}"
    );
    assert_eq!(attr_at_key(&h, key, "data-face").as_deref(), Some("down"));
    assert_eq!(h.state().detail(), Some(&detail));
}

fn store() -> (Store, String, String) {
    let mut c = Consultation::new(CleromancyHost::empty(muniment::MemoryBackend::new()));
    let field = block_on(c.install_builtin_tarot_at(1)).unwrap();
    let context =
        block_on(c.save_context_at(ContextDraft::new("Table", "What holds?", ""), 2)).unwrap();
    (c, context, field)
}

fn pin(
    c: &Store,
    detail: ConsultationDetail,
    expected: &[(&str, f32, f32, f32)],
    edges: &[(&str, &str)],
) {
    let scene = reading_scene(&detail);
    let layout = &scene.table;
    let json = serde_json::to_string(layout).unwrap();
    assert_eq!(&serde_json::from_str::<TableLayout>(&json).unwrap(), layout);
    assert_eq!(
        layout
            .slots
            .iter()
            .map(|s| (s.id.as_str(), s.x, s.y, s.rotation_degrees))
            .collect::<Vec<_>>(),
        expected
    );
    assert_eq!(
        layout
            .slots
            .iter()
            .flat_map(|s| s.outgoing.iter().map(|e| (s.id.as_str(), e.to.as_str())))
            .collect::<Vec<_>>(),
        edges
    );
    let reopened = c.detail(&detail.session.id).unwrap();
    assert_eq!(reopened.session.placements, detail.session.placements);
    assert_eq!(reading_scene(&reopened).table, *layout);
    let catalog = c.catalog().unwrap();
    let mut h = harness(catalog.clone());
    h.update(move |ui| ui.present_session(catalog, reopened));
    for width in [1160., 420.] {
        h.layout_at(width, 4000.);
        let (x, y, w, b) = rect_at_key(&h, "reading-scene");
        let mut right = x;
        for (slot, p) in layout.slots.iter().zip(&detail.session.placements) {
            let key = format!("scene-card:{}", slot.id);
            assert_eq!(p.position, slot.id);
            let reading = detail
                .readings
                .iter()
                .find(|r| r.id == p.reading_id)
                .unwrap();
            assert!(
                attr_at_key(&h, &key, "aria-label")
                    .unwrap()
                    .ends_with(&format!(
                        "{} · {}",
                        reading.title,
                        reading.orientation().label()
                    ))
            );
            let (left, top, card, height) = rect_at_key(&h, &key);
            assert!(
                left >= right - 1.
                    && left + card <= x + w + 1.
                    && card > 40.
                    && top >= y
                    && top + height <= y + b + 1.
                    && height > 100.,
                "{key}: {left} {top} {card} {height} within {x} {y} {w} {b}"
            );
            right = left + card;
        }
    }
}

#[test]
fn bundled_slots_and_bindings_survive_reopen() {
    let (mut c, context, field) = store();
    let single = block_on(c.read(&context, &field, SelectionMode::Calculated)).unwrap();
    pin(&c, single, &[("focus", 0.5, 0.5, 0.)], &[]);
    let three = block_on(c.read_three_card(&context, &field)).unwrap();
    pin(
        &c,
        three,
        &[
            ("foundation", 1. / 6., 0.53, -3.),
            ("tension", 0.5, 0.47, 0.),
            ("next_step", 5. / 6., 0.53, 3.),
        ],
        &[("tension", "foundation"), ("tension", "next_step")],
    );
    let authored = block_on(c.save_spread_template_at(SpreadTemplateDraft::new("C2 Letting go",
        "foundation | What I must release\ntension | What resists\nnext_step | What I can try")
        .with_relations("tension | rel:questions | foundation | presses on what I hold"),3)).unwrap();
    let detail = block_on(c.read_spread(&context, &field, &authored)).unwrap();
    pin(
        &c,
        detail,
        &[
            ("foundation", 1. / 6., 0.5, 0.),
            ("tension", 0.5, 0.5, 0.),
            ("next_step", 5. / 6., 0.5, 0.),
        ],
        &[("tension", "foundation")],
    );
}

#[test]
fn generated_slots_fit_one_through_twelve_and_follow_only_stored_directions() {
    let (mut c, context, field) = store();
    for n in 1..=12 {
        let positions = (0..n)
            .map(|i| format!("slot{i} | Place {i}"))
            .collect::<Vec<_>>()
            .join("\n");
        let id = block_on(c.save_spread_template_at(
            SpreadTemplateDraft::new(format!("Grid {n}"), positions),
            3 + n,
        ))
        .unwrap();
        let mut detail = block_on(c.read_spread(&context, &field, &id)).unwrap();
        let table = TableLayout::for_reading(&detail);
        assert_eq!(table.slots.len(), n as usize);
        for (i, s) in table.slots.iter().enumerate() {
            assert!(s.outgoing.is_empty());
            assert_eq!(s.id, format!("slot{i}"));
            assert!((table.width / 2. ..=1. - table.width / 2.).contains(&s.x));
            assert!((table.height / 2. ..=1. - table.height / 2.).contains(&s.y));
            assert!(
                table.slots[..i]
                    .iter()
                    .all(|t| (s.x - t.x).abs() >= table.width || (s.y - t.y).abs() >= table.height)
            );
        }
        assert_eq!(
            TableLayout::for_reading(&c.detail(&detail.session.id).unwrap()),
            table
        );
        if n != 12 {
            continue;
        }
        detail.spread_template.as_mut().unwrap().relations =
            vec![SpreadRelation::new("slot11", "next_step", "slot0", "old")];
        let table = TableLayout::for_reading(&detail);
        assert_eq!(table.slots[0].outgoing[0].to, "slot11");
        assert!(table.slots[11].outgoing.is_empty());
        let catalog = c.catalog().unwrap();
        let mut h = harness(catalog.clone());
        h.update(move |ui| ui.present_session(catalog, detail));
        h.layout_at(420., 6000.);
        let (_, first, _, _) = rect_at_key(&h, "scene-card:slot0");
        let (x, last, w, _) = rect_at_key(&h, "scene-card:slot11");
        assert!(last > first + 500. && x + w <= 420.);
        assert!(dom::has_attr(&h, "data-to", "slot11"));
        assert!(!dom::has_attr(&h, "data-to", "slot0"));
    }
}

#[test]
fn tab_and_enter_reveal_in_draw_order_and_filter_authored_arrows() {
    let (mut c, context, field) = store();
    let detail = block_on(c.read_three_card(&context, &field)).unwrap();
    let saved = detail.clone();
    let catalog = c.catalog().unwrap();
    let mut h = harness(catalog.clone());
    h.update(move |ui| ui.present_reading(catalog, detail));
    assert_eq!(
        attr_at_key(&h, "table-detail", "hidden").as_deref(),
        Some("true")
    );
    assert!(!dom::has_key(&h, "reflection-examples"));
    let fronts =
        h.with_dom(|dom| taproot::matching_classes(dom, &taproot::Selector::class("card-front")));
    assert_eq!(fronts.len(), 3);
    for front in fronts {
        assert!(
            h.painted_rect(front)
                .is_none_or(|(_, _, w, h)| w == 0. || h == 0.),
            "a named face must not paint before reveal"
        );
    }
    let mut settings = h.state().table_settings();
    settings.animate_flip = false;
    settings.relation_lines = Lines::OnFocus;
    h.update(|ui| ui.set_table_settings(settings));
    let mut found = false;
    for _ in 0..30 {
        h.tab(true);
        if h.focus().and_then(|node| dom::accessible_label(&h, node))
            == attr_at_key(&h, "scene-card:foundation", "aria-label")
        {
            found = true;
            break;
        }
    }
    assert!(found);
    for (i, p) in saved.session.placements.iter().enumerate() {
        let key = format!("scene-card:{}", p.position);
        if i > 0 {
            h.tab(true);
        }
        let label = cleromancy::narrative::position_meaning(&saved, &p.position).label;
        let name = format!(
            "{label}: {} · {}",
            saved.readings[i].title,
            saved.readings[i].orientation().label()
        );
        assert_eq!(
            h.focus().and_then(|node| dom::accessible_label(&h, node)),
            Some(format!("Reveal {label}"))
        );
        assert_eq!(attr_at_key(&h, &key, "data-face").as_deref(), Some("down"));
        assert_eq!(dom::has_attr(&h, "data-to", "foundation"), i != 2);
        assert_eq!(dom::has_attr(&h, "data-to", "next_step"), i != 0);
        h.press_key(&KeyPress::named(NamedKey::Enter));
        h.relayout();
        assert_eq!(attr_at_key(&h, &key, "data-face").as_deref(), Some("up"));
        assert_eq!(attr_at_key(&h, &key, "aria-label"), Some(name));
        assert_eq!(
            attr_at_key(&h, &format!("card-front:{}", p.position), "style").as_deref(),
            Some("transform:rotateY(0deg)")
        );
        assert_eq!(attr_at_key(&h, "table-detail", "hidden"), None);
    }
    assert!(dom::has_key(&h, "reflection-examples"));
    let (_, _, before, _) = rect_at_key(&h, "scene-card:tension");
    settings.card_size = CardSize::Large;
    settings.relation_lines = Lines::Off;
    h.update(|ui| ui.set_table_settings(settings));
    assert!(rect_at_key(&h, "scene-card:tension").2 > before);
    assert!(!dom::has_attr(&h, "data-from", "tension"));
    settings.relation_lines = Lines::All;
    h.update(|ui| ui.set_table_settings(settings));
    assert!(
        dom::has_attr(&h, "data-to", "foundation") && dom::has_attr(&h, "data-to", "next_step")
    );
    assert_eq!(h.state().detail(), Some(&saved));
}

#[test]
fn reversal_options_preserve_the_name_and_turn_only_the_face() {
    use cleromancy::{DerivedSelection, Orientation, ui::table::Reversal};
    let (mut c, context, _) = store();
    let field = block_on(c.install_typed_tarot_at(4)).unwrap()[0].clone();
    let seed = DerivedSelection::new("C5 public deck", "cleromancy.c5/qualification").unwrap();
    let detail = block_on(c.read_seeded_spread(&context, &field, None, &seed)).unwrap();
    let index = detail
        .readings
        .iter()
        .position(|r| r.orientation() == Orientation::Reversed)
        .unwrap();
    let position = &detail.session.placements[index].position;
    let button = format!("scene-card:{position}");
    let title = format!("plate:{position}");
    let front = format!("card-front:{position}");
    let catalog = c.catalog().unwrap();
    let mut h = harness(catalog.clone());
    h.update(move |ui| ui.present_reading(catalog, detail));
    assert!(dom::click_key(&mut h, &button).is_none());
    let name = attr_at_key(&h, &button, "aria-label");
    assert_eq!(
        attr_at_key(&h, &front, "style").as_deref(),
        Some("transform:rotateY(-180deg)")
    );
    for reversal in [Reversal::Mark, Reversal::Both, Reversal::Turn] {
        h.update(|ui| {
            let mut settings = ui.table_settings();
            settings.animate_flip = false;
            settings.reversal = reversal;
            ui.set_table_settings(settings);
        });
        assert_eq!(
            attr_at_key(&h, &front, "style").as_deref(),
            Some("transform:rotateY(0deg)")
        );
        assert_eq!(
            attr_at_key(&h, &title, "style")
                .unwrap()
                .contains("rotate(180deg)"),
            reversal != Reversal::Mark
        );
        assert_eq!(
            dom::text_at_key(&h, &front).contains("Reversed"),
            reversal != Reversal::Turn
        );
        assert_eq!(attr_at_key(&h, &button, "aria-label"), name);
    }
}
