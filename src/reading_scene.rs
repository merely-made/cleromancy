// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A saved occasion projected into Mere's scene contract. The same sealed
//! result may occur in several positions; occurrence identity remains local
//! to the session, while the source is interned once, as in Woodshed's Stage.

use crate::ConsultationDetail;
use sceno::{
    Footprint, ProjectedItem, Rect, Representation, Scene, Size2, SourceRef, Transform2, Vec2,
};

use serde::{Deserialize, Serialize};

pub const CARD_WIDTH: f32 = 154.0;
pub const CARD_HEIGHT: f32 = 250.0;
pub const GAP: f32 = 36.0;

/// Centres and extents in fractions of the cloth. Order is draw order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TableLayout {
    pub slots: Vec<Slot>,
    pub width: f32,
    pub height: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slot {
    pub id: String,
    pub x: f32,
    pub y: f32,
    pub rotation_degrees: f32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub outgoing: Vec<Connection>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Connection {
    pub to: String,
    pub label: String,
}

impl TableLayout {
    pub fn for_reading(detail: &ConsultationDetail) -> Self {
        let placements = &detail.session.placements;
        let count = placements.len();
        let columns = match count {
            4 => 2,
            _ => count.clamp(1, 3),
        };
        let rows = count.div_ceil(columns).max(1);
        let fixed = detail.spread_template.is_none()
            && placements
                .iter()
                .map(|p| p.position.as_str())
                .eq(crate::ThreeCardPosition::ALL.map(|p| p.as_str()));
        // The fixed spread has its own two authored relations. An editor
        // template with the same names must never inherit them.
        let slots = placements
            .iter()
            .enumerate()
            .map(|(index, p)| {
                let mut outgoing = Vec::new();
                if let Some(template) = &detail.spread_template {
                    for relation in &template.relations {
                        if let Some((from, to, _)) = relation.reading()
                            && from == p.position
                        {
                            outgoing.push(Connection {
                                to: to.into(),
                                label: relation.label.clone(),
                            });
                        }
                    }
                } else if fixed {
                    for (from, to, _, label) in crate::spread::THREE_CARD_RELATIONS {
                        if from.as_str() == p.position {
                            outgoing.push(Connection {
                                to: to.as_str().into(),
                                label: label.into(),
                            });
                        }
                    }
                }
                let (y, rotation_degrees) = if fixed {
                    [(0.53, -3.0), (0.47, 0.0), (0.53, 3.0)][index]
                } else {
                    (((index / columns) as f32 + 0.5) / rows as f32, 0.0)
                };
                Slot {
                    id: p.position.clone(),
                    x: ((index % columns) as f32 + 0.5) / columns as f32,
                    y,
                    rotation_degrees,
                    outgoing,
                }
            })
            .collect();
        Self {
            slots,
            width: CARD_WIDTH / (CARD_WIDTH + GAP) / columns as f32,
            height: CARD_HEIGHT / (CARD_HEIGHT + GAP * 1.5) / rows as f32,
        }
    }

    pub fn size(&self) -> Size2 {
        Size2::new(CARD_WIDTH / self.width, CARD_HEIGHT / self.height)
    }
}

pub struct ReadingScene {
    pub session_id: String,
    pub scene: Scene,
    pub table: TableLayout,
    /// Dense scene instance -> immutable session position.
    pub positions: Vec<String>,
}

pub fn reading_scene(detail: &ConsultationDetail) -> ReadingScene {
    reading_scene_with_layout(detail, TableLayout::for_reading(detail))
}

pub(crate) fn reading_scene_with_layout(
    detail: &ConsultationDetail,
    table: TableLayout,
) -> ReadingScene {
    let mut scene = Scene::new();
    let mut positions = Vec::new();
    for (slot, placement) in table.slots.iter().zip(&detail.session.placements) {
        let source =
            scene.intern_source(SourceRef::new("cleromancy.reading", &placement.reading_id));
        scene.items.push(ProjectedItem {
            source,
            space: Scene::WORLD,
            transform: Transform2 {
                translate: Vec2::new(slot.x * table.size().w, slot.y * table.size().h),
                rotate: slot.rotation_degrees.to_radians(),
                ..Transform2::IDENTITY
            },
            footprint: Footprint::Rect {
                size: Size2::new(CARD_WIDTH, CARD_HEIGHT),
            },
            representation: Representation::Card,
            layer: 0,
            visible: true,
            hit: None,
            channels: Vec::new(),
        });
        positions.push(placement.position.clone());
    }
    scene.bounds = Rect::new(Vec2::ZERO, table.size());
    ReadingScene {
        table,
        session_id: detail.session.id.clone(),
        scene,
        positions,
    }
}

/// A readable fallback for a stored name that has no saved label.
pub fn position_label(position: &str) -> String {
    let label = position.replace('_', " ");
    let mut chars = label.chars();
    chars
        .next()
        .map(|first| first.to_uppercase().to_string() + chars.as_str())
        .unwrap_or(label)
}
