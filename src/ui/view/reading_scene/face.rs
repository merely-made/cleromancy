// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{ConsultationUi, ConsultationView};
use crate::cards::{CardKey, Correspondence, TypedCard};
use crate::ui::{
    card_art,
    table::{FaceStyle, Overlay},
};
use cambium::el;

pub(super) fn art(ui: &ConsultationUi, key: Option<CardKey>) -> ConsultationView {
    let src = card_art::source(
        key,
        ui.today.table.ink,
        ui.table_settings().face == FaceStyle::Glyph,
    );
    Box::new(
        el::<_, ConsultationUi, ()>("img", ())
            .attr("src", src)
            .attr("class", "card-art")
            .attr("alt", ""),
    )
}
fn numeral(n: u8) -> String {
    if n == 0 {
        return "0".into();
    }
    let mut v = n;
    let mut s = String::new();
    for (value, mark) in [(10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while v >= value {
            v -= value;
            s.push_str(mark);
        }
    }
    s
}
fn attributes(row: &Correspondence) -> String {
    let mut tags = Vec::new();
    for e in &row.elements {
        tags.push(format!("{e:?}"));
    }
    for p in &row.planets {
        tags.push(format!("{} {p:?}", super::sky::glyph(&format!("{p:?}"))));
    }
    for s in &row.signs {
        tags.push(format!(
            "{} {s:?}",
            char::from_u32(0x2648 + *s as u32).unwrap()
        ));
    }
    tags.join(" · ")
}
pub(super) fn sources(
    card: &TypedCard,
    overlay: Overlay,
) -> Vec<(&'static str, &'static str, String, String)> {
    let mut rows = Vec::new();
    for (source, name, mode) in [
        ("book-t", "Book T", Overlay::BookT),
        ("thierens-1930", "Thierens", Overlay::Thierens),
    ] {
        if overlay != mode && overlay != Overlay::Compare {
            continue;
        }
        let row = card.correspondences.iter().find(|c| c.source_id == source);
        let terms = row
            .map(attributes)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Unstated".into());
        let class = row
            .and_then(|r| r.elements.first())
            .map(|e| format!("element-{e:?}"))
            .unwrap_or_default();
        rows.push((source, name, terms, class));
    }
    rows
}
pub(super) fn front(
    ui: &ConsultationUi,
    reading: &crate::Reading,
    index: usize,
    position: &str,
) -> Vec<ConsultationView> {
    let card = ui
        .detail
        .as_ref()
        .and_then(|d| d.field.tarot.as_ref())
        .and_then(|deck| deck.card(&reading.candidate_id));
    plate(
        ui,
        card,
        &reading.title,
        reading.orientation(),
        index,
        position,
    )
}

fn plate(
    ui: &ConsultationUi,
    card: Option<&TypedCard>,
    title: &str,
    orientation: crate::Orientation,
    index: usize,
    position: &str,
) -> Vec<ConsultationView> {
    let mut items: Vec<ConsultationView> = vec![];
    let settings = ui.table_settings();
    let turn = orientation == crate::Orientation::Reversed
        && settings.reversal != crate::ui::table::Reversal::Mark;
    if let Some(c) = card
        && settings.face != FaceStyle::Text
    {
        let badge = match c.key {
            CardKey::Major { .. } => c.number.map(numeral).unwrap_or_default(),
            CardKey::Minor { rank, .. } => rank
                .number()
                .map(|n| n.to_string())
                .unwrap_or_else(|| format!("{rank:?}")),
        };
        items.push(Box::new(
            el::<_, ConsultationUi, ()>("span", badge).attr("class", "plate-number"),
        ));
        items.push(art(ui, Some(c.key)));
    }
    items.push(Box::new(
        el::<_, ConsultationUi, ()>("span", title.to_owned())
            .attr("class", "scene-title")
            .attr(
                "data-key",
                if index == 0 {
                    "result-title".into()
                } else {
                    format!("result-title:{position}")
                },
            ),
    ));
    // The comparison belongs to the reader, not to the printed edition.
    // Keep it upright even when the physical card is reversed.
    let mut front: Vec<ConsultationView> = vec![Box::new(
        el::<_, ConsultationUi, ()>("span", items)
            .attr("class", "plate")
            .attr("data-key", format!("plate:{position}"))
            .attr(
                "style",
                if turn {
                    "transform: rotate(180deg)"
                } else {
                    "transform:none"
                },
            ),
    )];
    if let Some(c) = card {
        for (source, name, terms, class) in sources(c, settings.overlay) {
            front.push(Box::new(
                el::<_, ConsultationUi, ()>("span", format!("{name}: {terms}"))
                    .attr("class", format!("card-source {class}"))
                    .attr("data-key", format!("face:{position}:{source}")),
            ));
        }
    }
    front
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        CleromancyHost, Consultation, Orientation,
        cards::{Trump, builtin_decks},
    };
    #[test]
    fn both_orientations_and_named_overlays_use_saved_editions() {
        let c = Consultation::new(CleromancyHost::empty(muniment::MemoryBackend::new()));
        let mut ui = ConsultationUi::new(c.catalog().unwrap());
        let mut justice = Vec::new();
        let mut fool = Vec::new();
        let mut faces = 0;
        for deck in builtin_decks() {
            let mut disagreements = 0;
            for card in &deck.cards {
                match card.key {
                    CardKey::Major {
                        trump: Trump::Justice,
                    } => justice.push(card.number.map(numeral)),
                    CardKey::Major { trump: Trump::Fool } => fool.push(card.number.map(numeral)),
                    _ => {},
                }
                let pair = sources(card, Overlay::Compare);
                assert_eq!(pair.len(), 2);
                assert_eq!(sources(card, Overlay::BookT), pair[..1]);
                assert_eq!(sources(card, Overlay::Thierens), pair[1..]);
                assert!(sources(card, Overlay::Deck).is_empty());
                if card.key.suit().is_some()
                    && !pair[0].3.is_empty()
                    && !pair[1].3.is_empty()
                    && pair[0].3 != pair[1].3
                {
                    disagreements += 1;
                }
                for orientation in [Orientation::Upright, Orientation::Reversed] {
                    for face in [FaceStyle::Pips, FaceStyle::Glyph, FaceStyle::Text] {
                        let mut settings = ui.table_settings();
                        settings.face = face;
                        settings.overlay = Overlay::Compare;
                        ui.set_table_settings(settings);
                        let _front = plate(&ui, Some(card), &card.title, orientation, 0, "focus");
                    }
                    faces += 1;
                }
            }
            assert!(disagreements > 0);
        }
        assert_eq!(faces, 312);
        assert!(justice.contains(&Some("VIII".into())) && justice.contains(&Some("XI".into())));
        assert!(fool.contains(&None) && fool.contains(&Some("0".into())));
        let mut card = builtin_decks()[0].cards[0].clone();
        card.correspondences.clear();
        assert!(
            sources(&card, Overlay::Compare)
                .iter()
                .all(|r| r.2 == "Unstated" && r.3.is_empty())
        );
        let _fallback = plate(
            &ui,
            None,
            "An untyped card",
            Orientation::Upright,
            0,
            "focus",
        );
    }
}
