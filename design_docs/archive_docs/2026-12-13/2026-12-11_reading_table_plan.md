# Reading table

**Status (2026-12-13): S0-S2 landed.** D4-D7 refine the
original table decisions.
The table is one way into the [comparative atlas](../../2026-11-01_divination_mere_plan.md#o9-comparative-atlas-and-personal-practice).
Selecting a card should let the reader compare accounts and return to the
same question, position and reading.

## Problem

Before S0 a reading was a form beside a column of text. The casting form
(`src/ui/view/consultation.rs`) stays in a left column for the whole
reading. The spread (`src/ui/view/reading_scene.rs`) is a row of bordered
buttons with a position label and a card name. Below it every panel is open
at once: focused card, narration, how the reading was made, situation,
inferences, reflections. There is no card art.

References for structure: Golden Thread Tarot and Co-Star, "references, not
blueprints". One idea is taken from them: the reading owns the screen, and
asking is its own step.

## Starting point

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
  They already carry directed relations (`src/spread.rs`). Use
  `SpreadRelation::reading()` to recover direction even for old `next_step`
  records, as `src/narrative.rs` does.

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
face down until revealed, then turn over in 3D; reversed cards can turn
180 degrees. The sky band uses the linked chart's own time and positions.
Reveal and personal arrangement belong to a local view of a particular
session and position, never to the sealed result or the shared template.

Done when:

- One-card, three-card and every bundled authored template draw in slots,
  and saved readings reopen with each card in the same slot.
- Layout data serialises and a test pins the layout of each bundled spread.
- Revealing a card flips it; reduced motion swaps without animation.
- Cards stay buttons in draw order. Before reveal, announce the position
  and reveal action; after reveal, include the original title and orientation.
  A prompt or a label must not give away an unturned card.
- Individual and all-card turns survive restart, including an unfinished
  hand. A completed reading reopens face up. A die stays a die.
- Authored links show on focus by default. Dragging and an equivalent
  keyboard operation change only the personal layout. Save, reopen and
  reset it without changing the session, placement order or receipt.
- The sky band labels the stored chart time, shows only when linked and
  can be hidden. Test a chart whose time differs from the casting time.

### S2. Generated card faces

Faces are drawn from card data, not images. Minors: suit sign repeated by
number in a fixed pip arrangement. Courts: rank mark over the suit sign.
Majors: respect the saved edition's number or lack of one. Deck identity
stands alone by default. A named overlay can add a source's glyphs and
element colours. Keep the two sources distinct in comparison. One function
returns path data, so a browser can draw the same face as SVG later.

Done when:

- All 78 cards of both bundled decks have a face, upright and reversed,
  and a test renders each without error.
- A card without typed identity falls back to a named text face.
- Colours come from theme tokens and a face style setting
  (pips, glyph only, text) changes every card.
- Deck only, Book T, Thierens and compare work on both editions. Check
  Justice, the unnumbered Fool and suit disagreements. An absent attribution
  stays absent. A three-card capture is retained under Code/testing.

### Later. Soothsayer

The [booth](../../2026-11-11_fortune_teller_plan.md) can consult the same atlas.
Sharing layout data or the SVG face function remains a proposal; the game's
own voxel art direction stands.

## Settings

Casting form beside the reading; card size; reversal display (turn, mark,
both); flip animation (on, off); sky band (off, signs, signs and planets;
glyphs or names); relation lines (all, on focus, off); face style (pips,
glyph only, text).

## Findings

- 2026-12-13. The comparison and the arrangement have different scopes.
  `ui/table.rs` keeps a reader's preferred overlay. `ui/table/personal.rs`
  stores revealed positions and optional centres per session in the local
  Today settings. An absent entry denotes a pre-table reading, open face
  up. A new cast stores an explicit empty set. Position names distinguish
  repeated copies of one result. A die has neither a back nor an orientation.
- 2026-12-13. `reading_scene.rs` owns the unit cloth, shared by Sceno and
  the button view. Fixed positions use the same directed relations as
  the spread definition. Templates keep their own relations even if the
  position names coincide. `ui/card_art.rs` emits vector paths; the
  edition number, name and separate source labels remain text. The linked
  strip in `ui/view/reading_scene/sky.rs` resolves stored chart positions
  by concurrence rather than using the time the session was saved.
- 2026-12-13. In each bundled deck in `src/content/tarot-decks-v1.json`,
  comparing nonempty entries on the same axis gives 42 different element
  assignments, seven different signs and two different planets. The deck
  descriptions explicitly identify these as independent overlays. A
  selected chart in `src/ui/view/consultation.rs` can predate the draw.

## Progress

- 2026-12-11. S0 separated Ask and Reading, folded the working sections
  and retained a side-by-side setting.
- 2026-12-13. S1 added local reveals, authored arrows, saved arrangements
  and the linked sky. S2 added generated faces and named comparisons.
  The C3 typed scenarios select the focus card before using its sources.
  The table scenarios stop and resume between turns and after saving.
  See the [verification notes](../receipts/2026-12-11_reading_table_plan_receipts.md).

## Decisions

- **D1, scene direction.** (2026-12-10) "Table only", over
  zoom levels, booth first and orb first. Outcome: new.

  Links: area reading table · summary table only

- **D2, card faces.** (2026-12-11) Card faces for the first table:
  "Generated vector faces", over voxel faces now and text faces. Outcome:
  new.

  Links: area reading table · summary generate vector faces from the saved deck

- **D3, structure.** (2026-12-11) Priority: "not make the layout a bunch
  of text and buttons", with Golden Thread Tarot and Co-Star as "references,
  not blueprints". Outcome: Cleromancy first; structure pass (S0) before the
  table.

  Links: area reading table · summary give the reading the screen

- **D4, deck identity and named overlays.** (2026-12-13) "Deck identity plus a
  named, switchable overlay: deck only, Book T, Thierens or compare. Start
  deck only." Outcome: refines D2.

  Links: area reading table · amends reading-table D2 · summary separate deck identity from the chosen correspondence tradition

- **D5, reveal and return.** (2026-12-13) "Reveal individually or all,
  remember unfinished reveals locally, and reopen completed readings face up."
  Outcome: new.

  Links: area reading table · summary remember individual and complete reveals locally

- **D6, personal arrangement.** (2026-12-13) "Show authored links on focus,
  allow dragging positions and saving a personal arrangement, preserve the
  original draw." Outcome: new.

  Links: area reading table · summary personal slot arrangement and focus links preserve the draw

- **D7, linked sky.** (2026-12-13) "Use the linked chart's actual positions
  and label its time, hidden when unlinked." Outcome: new.

  Links: area reading table · summary show the linked chart at its own time
