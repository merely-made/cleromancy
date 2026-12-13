// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Personal views contain only position identifiers and geometry. The sealed
//! results, order and template have no write path here.
use crate::reading_scene::TableLayout;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Saved {
    revealed: BTreeSet<String>,
    centres: BTreeMap<String, [i32; 2]>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Local {
    pub(crate) saved: BTreeMap<String, Saved>,
    pub(crate) draft: Option<BTreeMap<String, [i32; 2]>>,
    drag: Option<(String, [i32; 2])>,
}
fn centres(t: &TableLayout) -> BTreeMap<String, [i32; 2]> {
    t.slots
        .iter()
        .map(|s| {
            (
                s.id.clone(),
                [(s.x * 10000.).round() as i32, (s.y * 10000.).round() as i32],
            )
        })
        .collect()
}
impl Local {
    pub(crate) fn reveal(&mut self, id: &str, position: &str) {
        self.saved
            .entry(id.into())
            .or_default()
            .revealed
            .insert(position.into());
    }
    pub(crate) fn visible(&self, id: &str, p: &str) -> bool {
        // Older readings predate the local ritual. Only a new cast creates
        // an empty record; a missing record means a completed reading.
        self.saved.get(id).is_none_or(|s| s.revealed.contains(p))
    }
    pub(crate) fn apply(&self, id: &str, t: &mut TableLayout) {
        let Some(map) = self
            .draft
            .as_ref()
            .or_else(|| self.saved.get(id).map(|s| &s.centres))
        else {
            return;
        };
        if map.len() != t.slots.len() || t.slots.iter().any(|slot| !map.contains_key(&slot.id)) {
            return;
        }
        for s in &mut t.slots {
            let [x, y] = map[&s.id];
            if (s.x * 10000.).round() as i32 == x && (s.y * 10000.).round() as i32 == y {
                continue;
            }
            s.x = (x as f32 / 10000.).clamp(t.width / 2., 1. - t.width / 2.);
            s.y = (y as f32 / 10000.).clamp(t.height / 2., 1. - t.height / 2.);
        }
    }
    pub(crate) fn begin(&mut self, id: &str, mut t: TableLayout) {
        self.apply(id, &mut t);
        self.saved.entry(id.into()).or_insert_with(|| Saved {
            revealed: t.slots.iter().map(|s| s.id.clone()).collect(),
            ..Default::default()
        });
        self.draft = Some(centres(&t));
    }
    pub(crate) fn cancel(&mut self) {
        self.drag = None;
        self.draft = None;
    }
    pub(crate) fn save(&mut self, id: &str) {
        if let Some(map) = self.draft.take() {
            self.saved.entry(id.into()).or_default().centres = map;
        }
        self.drag = None;
    }
    pub(crate) fn reset(&mut self, t: &TableLayout) {
        self.draft = Some(centres(t));
        self.drag = None;
    }
    pub(crate) fn nudge(&mut self, id: &str, delta: [i32; 2], size: [f32; 2]) {
        let Some(map) = &mut self.draft else { return };
        let Some(mut next) = map.get(id).copied() else {
            return;
        };
        for i in 0..2 {
            let half = (size[i] * 5000.).ceil() as i32;
            next[i] = (next[i] + delta[i]).clamp(half, 10000 - half);
        }
        map.insert(id.into(), next);
    }
    pub(crate) fn pointer(&mut self, id: &str, size: [f32; 2], e: cambium::PointerEvent) {
        use cambium::PointerPhase::*;
        if self.draft.is_none() || e.button != cambium::PointerButton::Primary {
            return;
        }
        let at = [
            (e.local.0 / e.size.0.max(1.) * size[0] * 10000.) as i32,
            (e.local.1 / e.size.1.max(1.) * size[1] * 10000.) as i32,
        ];
        match e.phase {
            Down => self.drag = Some((id.to_owned(), at)),
            Move | Up => {
                // local is relative to the moving slot, so retain the grip point,
                // rather than accumulating screen deltas on each relayout.
                if let Some((target, start)) = &self.drag
                    && target == id
                {
                    self.nudge(id, [at[0] - start[0], at[1] - start[1]], size);
                }
                if e.phase == Up {
                    self.drag = None;
                }
            },
            Cancel => self.drag = None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reading_scene::Slot;
    use cambium::{PointerEvent, PointerPhase};
    fn table() -> TableLayout {
        TableLayout {
            width: 0.25,
            height: 0.6,
            slots: vec![
                Slot {
                    id: "left".into(),
                    x: 0.25,
                    y: 0.5,
                    rotation_degrees: 0.,
                    outgoing: vec![],
                },
                Slot {
                    id: "right".into(),
                    x: 0.75,
                    y: 0.5,
                    rotation_degrees: 0.,
                    outgoing: vec![],
                },
            ],
        }
    }
    #[test]
    fn drag_is_relative_to_its_grip_and_only_committed_by_save() {
        let mut local = Local::default();
        local.saved.entry("a".into()).or_default();
        let mut layout = table();
        local.begin("a", layout.clone());
        let event = |phase, x| PointerEvent::new(phase, (x, 60.), (100., 120.));
        local.pointer("left", [0.25, 0.6], event(PointerPhase::Down, 50.));
        local.pointer("left", [0.25, 0.6], event(PointerPhase::Move, 90.));
        local.pointer("left", [0.25, 0.6], event(PointerPhase::Up, 50.));
        local.apply("a", &mut layout);
        assert_eq!(layout.slots[0].x, 0.35);
        assert_eq!(layout.slots[1], table().slots[1]);
        assert_eq!(local.saved["a"], Saved::default());
        local.save("a");
        local.begin("a", table());
        local.nudge("left", [-30000, 40000], [0.25, 0.6]);
        local.cancel();
        let mut other = table();
        local.apply("b", &mut other);
        assert_eq!(other, table());
        local.apply("a", &mut other);
        assert_eq!(other, layout);
    }
}
