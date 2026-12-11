# Reading table

**Status (2026-12-11): S0 in progress.** Rulings D1-D3 below. Soothsayer
follows later; its Reddit hackathon closed 2026-12-08.

## Problem

A reading is a form beside a column of text. The casting form
(`src/ui/view/consultation.rs`) stays in a left column for the whole
reading. The spread (`src/ui/view/reading_scene.rs`) is a row of bordered
buttons with a position label and a card name. Below it every panel is open
at once: focused card, narration, how the reading was made, situation,
inferences, reflections. There is no card art.

References for structure: Golden Thread Tarot and Co-Star, "references, not
blueprints". One idea is taken from them: the reading owns the screen, and
asking is its own step.

## What exists

- Cambium views are DOM built in Rust and drawn by Genet's livery. Livery
  implements CSS Transforms 2 with `preserve-3d`, depth sort and backface
  culling (`genet/components/genet-livery/tests/transforms_3d.rs`), so a
  real card flip is plain CSS. Embedders can draw vector pictures through
  livery's `VectorImage` (`tests/inline_vector_images.rs`).
- `src/reading_scene.rs` builds a `sceno::Scene` (fixed 3-column grid).
  `sceno` depends on `serde` and `serde_json` only; per-item state can ride
  in its named `channels`.
- Cambium draws a read-only ecliptic strip for Chart.
- Authored spread templates hold 1-12 named positions with no geometry.

## Phases

### S0. Screen structure

Today has two states. **Ask**: question, deck, spread and mode, centred,
with advanced controls (context, derived seed, layout authoring, chart
link) folded. **Reading**: full width. A one-line summary of how it was cast
sits under the question with **New reading** and **Edit**. Selecting a card
opens its detail; narration, how it was made, situation, inferences and
reflections are folded sections, closed by default.

Done when:

- Casting from Ask lands on Reading with the same saved reading as today.
- Reopening a reading from the Journal lands on Reading.
- Every existing `data-key` still exists and is reachable, so scenarios
  only gain steps that open folded sections, and that change is listed.
- Setting **Keep the casting form beside the reading** restores the
  two-column layout and survives a restart.
- Compact width shows Ask and Reading in one column without horizontal
  scrolling.

### S1. The table

A cloth replaces the button row. Each position is a slot placed by layout
data: slot id, position and rotation on a unit cloth, optional relations to
other slots. Templates without layout get a generated row or grid. Cards are
face down until revealed, then turn over in 3D; reversed cards are turned
180 degrees. A thin sky band runs around the cloth from the cast moment's
positions when a chart is saved with the reading.

Done when:

- One-card, three-card and every bundled authored template draw in slots,
  and saved readings reopen with each card in the same slot.
- Layout data serialises and a test pins the layout of each bundled spread.
- Revealing a card flips it; reduced motion swaps without animation.
- Cards stay buttons with the same accessible names and keyboard order.
- The sky band shows only when a chart is linked and can be hidden.

### S2. Generated card faces

Faces are drawn from card data, not images. Minors: suit sign repeated by
number in a fixed pip arrangement. Courts: rank mark over the suit sign.
Majors: a numeral with the card's Golden Dawn / Book T sign or planet glyph
where the deck states one. Element sets the colour. One function returns
path data, so a browser can draw the same face as SVG later.

Done when:

- All 78 cards of both bundled decks have a face, upright and reversed,
  and a test renders each without error.
- A card without typed identity falls back to a named text face.
- Colours come from theme tokens and a face style setting
  (pips, glyph only, text) changes every card.
- A capture of a three-card reading is in the receipts.

### Later. Soothsayer

The table's layout data and face function serve Soothsayer's booth in a
browser, as DOM and SVG. Not scheduled.

## Settings

Casting form beside the reading; card size; reversal display (turn, mark,
both); flip animation (on, off); sky band (off, signs, signs and planets;
glyphs or names); relation lines (all, on focus, off); face style (pips,
glyph only, text).

## Open questions

- Relation lines between slots: which relations Cleromancy shows (none are
  stored today besides "consulted together").
- Whether slots can later be dragged and saved as a template's layout.

## Decisions

- **reading_table D1 (2026-12-10).** Scene direction: "Table only", over
  zoom levels, booth first and orb first. Outcome: new.
- **reading_table D2 (2026-12-11).** Card faces for the first table:
  "Generated vector faces", over voxel faces now and text faces. Outcome:
  new.
- **reading_table D3 (2026-12-11).** Priority: "not make the layout a bunch
  of text and buttons", with Golden Thread Tarot and Co-Star as "references,
  not blueprints". Outcome: Cleromancy first; structure pass (S0) before the
  table.
