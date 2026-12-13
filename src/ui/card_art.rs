// Copyright 2026 Mark AB (markik)
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A small vector vocabulary for the two saved decks. No lookup by display
//! name or mutable deck index. The host paints paths; captions stay in DOM.
use crate::cards::{CardKey, Rank, Suit, Trump};
use cambium_genet_winit_host::VectorImage;
use paint_list_api::{ColorF, CommonPlacement, LayoutRect, PaintCmd, PathItem};
use sprigging::{Path, PathData, round_stroke};
use std::{
    f32::consts::{PI, TAU},
    sync::Arc,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Ink(pub [u8; 3], pub [u8; 3]);
impl Default for Ink {
    fn default() -> Self {
        Self([228, 207, 159], [189, 148, 84])
    }
}

#[derive(Debug)]
struct Print {
    key: Option<CardKey>,
    ink: Ink,
    single: bool,
}
pub(crate) fn source(key: Option<CardKey>, ink: Ink, single: bool) -> String {
    let mut url = String::from("table:");
    for channel in ink.0.into_iter().chain(ink.1) {
        use std::fmt::Write;
        write!(url, "{channel:02x}").unwrap();
    }
    url.push(if single { 's' } else { 'p' });
    url.push_str(&serde_json::to_string(&key).unwrap());
    url
}
pub(crate) fn resolve(url: &str, _scale: f32) -> Option<Arc<dyn VectorImage>> {
    let s = url.strip_prefix("table:")?;
    let mut channels = [0; 6];
    for (i, out) in channels.iter_mut().enumerate() {
        *out = u8::from_str_radix(s.get(2 * i..2 * i + 2)?, 16).ok()?;
    }
    let [r, g, b, u, v, w] = channels;
    Some(Arc::new(Print {
        key: serde_json::from_str(s.get(13..)?).ok()?,
        single: s.as_bytes()[12] == b's',
        ink: Ink([r, g, b], [u, v, w]),
    }))
}
impl VectorImage for Print {
    fn intrinsic_size(&self) -> (f32, f32) {
        (100., 130.)
    }
    fn paint(&self, rect: LayoutRect) -> Vec<PaintCmd> {
        let unit = (rect.width() / 100.).min(rect.height() / 130.);
        if unit <= 0. {
            return vec![];
        }
        let mut plate = Plate {
            rect,
            unit,
            ink: self.ink,
            items: vec![],
        };
        plate.draw(self.key, self.single);
        plate.items
    }
}
struct Plate {
    rect: LayoutRect,
    unit: f32,
    ink: Ink,
    items: Vec<PaintCmd>,
}
impl Plate {
    fn point(&self, x: f32, y: f32) -> (f32, f32) {
        (
            self.rect.center().x + x * self.unit,
            self.rect.center().y + y * self.unit,
        )
    }
    fn add(&mut self, path: PathData, width: f32, accent: bool) {
        let [r, g, b] = if accent { self.ink.1 } else { self.ink.0 };
        let color = ColorF::new(r as f32 / 255., g as f32 / 255., b as f32 / 255., 1.);
        self.items.push(PaintCmd::DrawPath(PathItem {
            placement: CommonPlacement::new(self.rect),
            path,
            stroke: (width > 0.).then(|| round_stroke(color, (width * self.unit).max(0.8))),
            fill: (width == 0.).then_some(color),
        }));
    }
    fn line(&mut self, pts: &[(f32, f32)], width: f32, accent: bool) {
        let pts = pts
            .iter()
            .map(|&(x, y)| self.point(x, y))
            .collect::<Vec<_>>();
        self.add(Path::polyline(&pts), width, accent);
    }
    fn circle(&mut self, x: f32, y: f32, r: f32, width: f32, accent: bool) {
        let (x, y) = self.point(x, y);
        self.add(Path::circle(x, y, r * self.unit), width, accent);
    }
    fn star(&mut self, x: f32, y: f32, r: f32, n: usize, accent: bool) {
        let points = (0..=2 * n)
            .map(|i| {
                let a = i as f32 * PI / n as f32;
                let rr = if i % 2 == 0 { r } else { r * 0.36 };
                (x + a.sin() * rr, y - a.cos() * rr)
            })
            .collect::<Vec<_>>();
        self.line(&points, 1.5, accent);
    }
    fn pip(&mut self, suit: Suit, x: f32, y: f32, r: f32) {
        let stroke = (r * 0.13).clamp(1.25, 2.4);
        let mut shape = |points: &[(i8, i8)], accent: bool| {
            let pts = points
                .iter()
                .map(|&(u, v)| (x + r * u as f32 / 10., y + r * v as f32 / 10.))
                .collect::<Vec<_>>();
            self.line(&pts, stroke, accent);
        };
        match suit {
            Suit::Cups => {
                shape(
                    &[(-9, -8), (9, -8), (7, 0), (0, 4), (-7, 0), (-9, -8)],
                    false,
                );
                shape(&[(0, 4), (0, 9), (-6, 9), (6, 9)], false);
                shape(&[(-6, -4), (6, -4)], true);
            },
            Suit::Coins => {
                self.circle(x, y, r, stroke, false);
                self.star(x, y, r * 0.79, 5, true);
            },
            Suit::Wands => {
                shape(&[(-3, 10), (2, -10), (4, -8), (-1, 10), (-3, 10)], false);
                shape(&[(1, 3), (8, -3), (7, 1), (1, 3)], true);
                shape(&[(0, -2), (-6, -4), (-7, -9), (0, -2)], true);
            },
            Suit::Swords => {
                shape(
                    &[(0, -11), (-2, -5), (-2, 5), (2, 5), (2, -5), (0, -11)],
                    false,
                );
                shape(&[(-7, 4), (0, 6), (7, 4)], true);
                shape(&[(0, 6), (0, 10), (-2, 10), (2, 10)], false);
            },
        }
    }
    fn draw(&mut self, key: Option<CardKey>, single: bool) {
        match key {
            None => {
                for y in [-1., 1.] {
                    self.line(&[(-44., y * 61.), (0., y * 20.), (44., y * 61.)], 1., true);
                    self.line(&[(-44., y * 42.), (0., y * 58.), (44., y * 42.)], 1., false);
                    self.star(0., y * 46., 8., 4, false);
                }
                self.circle(0., 0., 34., 1., true);
                self.circle(0., 0., 29., 1., false);
                self.star(0., 0., 40., 8, true);
                self.star(0., 0., 20., 4, false);
                self.circle(0., 0., 4., 0., false);
            },
            Some(CardKey::Minor { suit, rank }) => {
                if single || rank.number() == Some(1) {
                    self.circle(0., 0., 38., 1., true);
                    self.pip(suit, 0., 0., 26.);
                } else if let Some(n) = rank.number() {
                    let rows = n.div_ceil(2);
                    let r = if rows <= 2 {
                        17.
                    } else {
                        (52. / rows as f32).min(15.)
                    };
                    for row in 0..rows {
                        let y = (row as f32 + 0.5 - rows as f32 * 0.5) * 114. / rows as f32;
                        if n % 2 == 1 && row == rows / 2 {
                            self.pip(suit, 0., y, r);
                        } else {
                            for x in [-21., 21.] {
                                self.pip(suit, x, y, r);
                            }
                        }
                    }
                } else {
                    let points = match rank {
                        Rank::Page => 3,
                        Rank::Knight => 4,
                        Rank::Queen => 5,
                        _ => 6,
                    };
                    let crown = (0..=2 * points)
                        .map(|i| {
                            (
                                -31. + 31. * i as f32 / points as f32,
                                if i % 2 == 0 { -45. } else { -28. },
                            )
                        })
                        .collect::<Vec<_>>();
                    self.line(&crown, 2., false);
                    self.line(
                        &[(-31., -45.), (-25., -21.), (25., -21.), (31., -45.)],
                        2.,
                        true,
                    );
                    self.pip(suit, 0., 21., 25.);
                }
            },
            Some(CardKey::Major { trump }) => self.trump(trump),
        }
    }
    fn trump(&mut self, trump: Trump) {
        // A dial of 22 stations; the illuminated station uses the identity,
        // never the number printed in a particular edition.
        for i in 0..22 {
            let a = i as f32 * TAU / 22.;
            let (x, y) = (a.sin() * 43., -a.cos() * 43.);
            if i == trump as usize {
                self.star(x, y, 5., 4, false);
            } else {
                self.circle(x, y, 1.2, 0., true);
            }
        }
        self.circle(0., 0., 36., 1., true);
        use Trump::*;
        match trump {
            Sun | Star | WheelOfFortune | World | Fool => {
                let n = match trump {
                    Sun => 12,
                    Star => 8,
                    WheelOfFortune => 6,
                    World => 4,
                    _ => 5,
                };
                self.star(0., 0., 30., n, false);
                self.circle(0., 0., if trump == Fool { 22. } else { 10. }, 2., true);
            },
            Moon | HighPriestess => {
                self.circle(-4., 0., 21., 2., false);
                self.circle(6., -4., 18., 1.5, true);
                self.star(18., -18., 6., 4, false);
                if trump == HighPriestess {
                    self.line(&[(-26., 20.), (26., 20.)], 2., false);
                }
            },
            Justice => {
                self.line(&[(0., -25.), (0., 22.), (-11., 22.), (11., 22.)], 2., false);
                self.line(&[(-24., -12.), (24., -12.)], 2., false);
                for x in [-17., 17.] {
                    self.line(
                        &[(x, -12.), (x - 9., 7.), (x, 11.), (x + 9., 7.), (x, -12.)],
                        1.6,
                        true,
                    );
                }
            },
            Lovers | Temperance => {
                self.circle(-10., 0., 17., 2., false);
                self.circle(10., 0., 17., 2., true);
                if trump == Temperance {
                    self.line(&[(0., -24.), (0., 24.)], 2., false);
                }
            },
            Tower | Death | Devil => {
                self.line(
                    &[
                        (8., -29.),
                        (-13., 3.),
                        (5., 0.),
                        (-8., 29.),
                        (17., -6.),
                        (0., -3.),
                        (8., -29.),
                    ],
                    2.,
                    false,
                );
                if trump == Tower {
                    self.line(
                        &[(-19., -16.), (-22., 20.), (21., 20.), (18., -16.)],
                        2.,
                        true,
                    );
                }
                if trump == Devil {
                    self.star(0., 0., 25., 5, true);
                }
            },
            _ => {
                let n = 3 + (trump as usize % 7);
                let pts = (0..=n)
                    .map(|i| {
                        let a = i as f32 * TAU / n as f32;
                        (a.sin() * 27., -a.cos() * 27.)
                    })
                    .collect::<Vec<_>>();
                self.line(&pts, 1.8, false);
                self.star(0., 0., 18., n, true);
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_editions_have_complete_path_sets_in_both_sizes() {
        use paint_list_api::LayoutPoint;
        let decks = crate::cards::builtin_decks();
        assert_eq!(decks.len(), 2);
        for deck in decks {
            assert_eq!(deck.cards.len(), 78);
            for card in &deck.cards {
                for single in [true, false] {
                    let key = source(Some(card.key), Ink::default(), single);
                    let image = resolve(&key, 1.).unwrap();
                    for scale in [0.6, 1.5] {
                        let bounds = LayoutRect::new(
                            LayoutPoint::new(4., 5.),
                            LayoutPoint::new(4. + 100. * scale, 5. + 130. * scale),
                        );
                        let commands = image.paint(bounds);
                        assert!(!commands.is_empty(), "{}", card.title);
                        for cmd in commands {
                            let PaintCmd::DrawPath(item) = cmd else {
                                panic!("not a path")
                            };
                            assert!(!item.path.commands.is_empty());
                        }
                    }
                }
            }
        }
        assert!(resolve("https://example.com/", 1.).is_none());
        assert!(resolve("table:bad", 1.).is_none());
    }
}
