# Readings, Vocabulary, and Natal Editions

## Reading at the table

On **Today**, enter a question, pick a deck, layout, and selection mode, and
cast. **More options** opens the chart link and layout editor. Casting saves
the full draw immediately; click individual positions to turn them or choose
**Reveal all** (opening narration, inferences, or workings also reveals the
spread). **Journal** reopens saved readings, preserving half-turned spreads on
the current profile.

- **Tradition overlays:** **Deck only** shows the printed edition. Switch to
  **Book T**, **Thierens**, or **Compare** to inspect correspondence overlays
  on the same cards, including source dates and explicit gaps where an author
  left an axis unstated. Select a sign, planet, or element to browse matching
  cards in that tradition, then choose **Return to drawn card**.
- **Arranging positions:** **Arrange** drags positions by pointer or moves an
  activated position with the four keyboard direction buttons. **Save
  arrangement** stores the layout for that reading without altering draw order,
  meanings, or receipts (**Reset** restores the template).
- **Appearance:** card size, face style, reversal mark or rotation, animation,
  relation lines, and the sky band live in local `today.json` preferences,
  separate from the journal graph.

## Tarot JSON-LD vocabulary

The Tarot reading view projects a JSON-LD graph linking each sealed result to
its drawn card and saved deck, using terms from
[TAR-O](https://w3id.org/taro/ontology) plus two Cleromancy terms for the
reading and draw.

Set `CLEROMANCY_ONTOLOGY_DIR` to a local directory to select a custom lens at
startup. Copy [`assets/ontology/lens.toml`](../assets/ontology/lens.toml) there
and edit its `select` list to combine or replace bundled packs with local
`*.toml` files (an empty list omits the Tarot projection). Each term's `family`
field in [`assets/ontology/tarot.toml`](../assets/ontology/tarot.toml) binds to
the underlying projected fact, preserving deck and card fragment identifiers
across lenses.

## Second-edition natal readings (`cleromancy.natal-reading/v2`)

Implemented in the [astrology gaps plan](../design_docs/2026-12-08_astrology_gaps_plan.md)
beside the frozen v1 edition (which still replays byte for byte), a v2 reading:

- Resolves births from 1885 to 2098 (pre-1970 via a remembered explicit UTC
  offset) and spans the day or stated uncertainty when birth time is unknown or
  approximate.
- Computes under a chart settings profile: ten primary bodies, Chiron, optional
  asteroids (Ceres, Pallas, Juno, Vesta), lunar nodes, Lilith, Part of Fortune
  and angles, eleven house systems with polar fallback, aspect and parallel orb
  rules, tropical or sidereal frames (Lahiri, Fagan-Bradley, Raman,
  Krishnamurti, or custom ayanamsa), and fixed stars from the Yale Bright Star
  Catalogue.
- Resolves birthplaces through offline GeoNames search (`crates/place-lookup`).
- Feeds separate records for transits, progressions, solar and lunar returns,
  synastry, and composites, and seals prompts from `natal-reflective-v2`.

### Sync upgrade requirement

The device resident admits a divination graph only when every `cleromancy.`
record kind in it is known to its installed authority guest
(`src/host/domain.rs`). Update the authority guest on every synced device
before syncing graphs that contain v2 natal, settings, civil-time, timing, or
star records.
