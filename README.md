# Cleromancy

Cleromancy is a local-first divination journal (Tarot, dice, astrology
context) built as a Graphshell product cut over Mere. Every reading is
deterministic, securely cast, or derived from a public seed, and every result
keeps a replayable receipt that separates context, qualification, selection,
and interpretation.

## Reading at the table

On **Today**, enter the question, pick a deck, layout and mode, and cast.
More options includes the chart link and layout editor. Casting saves
the entire draw. Turn a position by selecting it, or use **Reveal all**.
Opening the narration, inferences or workings also reveals the spread.
**Journal** lets you return to a reading. On this profile, a half-turned
spread stays half-turned. Older readings open face up.

**Deck only** shows the printed edition. Choose **Book T**, **Thierens**
or **Compare** to see attributions on the same cards. Select a face for
its prompt, source notes and links to corresponding cards. An unstated
attribution is a gap in that account. The other account does not fill it.

**Arrange** lets you drag positions, or activate a position and use the
four direction buttons with the keyboard. **Save arrangement** keeps it
for this reading. To restore the original, choose **Reset** and save.
The lines follow the authored relations. Moving a position preserves its
meaning, draw order and receipt.

In **Appearance**, choose the card size, face style, reversal mark or
rotation, animation, relation lines and sky band. A linked chart supplies
its own time and positions. You can also keep the casting form beside a
reading. These preferences, reveals and arrangements live in the local
`today.json`, separately from the journal.

## Tarot vocabulary

The tarot reading view exposes a JSON-LD graph linking each sealed result to
its drawn card and that card to the saved deck. It uses the saved card name,
the deck name when available, and the result’s display title as RDF labels.
Typed decks also identify the major or minor arcana. The default pack
uses terms from [TAR-O](https://w3id.org/taro/ontology) and two Cleromancy
terms for the reading and draw.

Set `CLEROMANCY_ONTOLOGY_DIR` to a local directory to choose another lens at
startup. Copy [lens.toml](assets/ontology/lens.toml) there and edit its
`select` list. It can select the bundled tarot vocabulary and additional
`*.toml` packs in that directory. A local vocabulary with the same pack ID
replaces the bundled copy. Selecting an empty list omits the tarot projection.

The `family` field in [tarot.toml](assets/ontology/tarot.toml) binds each term to
the values Cleromancy can project. Use the same family on another term to
express the same fact in your vocabulary. The deck and card identifiers are
fragments of the saved field, so choosing a different lens preserves them.

## Status (2026-10-17)

Personal natal readings use shared subjects and retained birth revisions. They
support Whole Sign, Equal House and Placidus, apparent direct/retrograde motion,
and explicitly supplied observed Earth orientation. New occasions can also retain
editable conjunction, opposition, trine, square and sextile orb rules, with the
computed separation and deviation for each matching pair. Earlier reading
editions and their identities remain intact.

The natal-aspects qualification (`Code/testing/cleromancy/receipts/natal-aspects-qualification_20261017.json`)
binds 150/199 product tests, core 59/60/61, native wide/compact presentation and
exact offline fresh-process reopening. A verified Apple Silicon app archive is
available as a local development candidate. A separate Developer ID signed archive (`Code/testing/cleromancy/receipts/developer-id-native-qualification_20261017.json`) now passes two native graphical launch/reopen processes, six capture reviews and exact retained reading/shared-resource checks. The final extracted launcher now
passes production graphical unlock and retry (`Code/testing/cleromancy/receipts/graphical-unlock-qualification_20261017.json`),
with six readings and two reflections reopened exactly. Notarization and public distribution readiness remain open gates;
see the [follow-up plan](design_docs/2026-10-17_aspects_unlock_packaging_plan.md).

The ordinary product opens the resident-held divination mere; its old private
snapshot authority is confined to the explicit `legacy-receipts` harness.
C1/C2 are merged on main and consume the extracted application door, serving
views and mere route from their stack crates. Family dependencies use canonical
Git URLs with `branch = "main"`; the committed locks record the tested revisions.
The original native C2 intake at Mere `8b08c98b2` and the later family software
checks have separate scopes. Full shared cutover qualification remains open. The
family intake receipt (`Code/testing/cleromancy/receipts/family-intake_20261015.json`) records the
completed software checks and personal-sync compatibility follow-up.

C2 narrates each card's computation, keeps authored position labels and
meanings, shows context with the reading and offers reflection examples.
Cards reflow at compact widths. Chart entry accepts ordinary UTC dates/times
and decimal degrees, converted exactly at the calculation boundary. Bounded
native authoring and fresh-process reopening preserve the saved reading and
reflection identities. The C2 receipt (`Code/testing/cleromancy/receipts/c2-reading-qualification_20261015.json`)
records source, gates, capture reviews and qualification limits; the
[divination plan](design_docs/2026-11-01_divination_mere_plan.md) owns open work; phase history is in the
[archived plan](design_docs/archive_docs/2026-11-01/2026-09-23_divination_mere_plan.md).

C3 is implemented and bounded native qualification passes: complete Rider–Waite–Smith and
Marseille-structure text decks, 78 cards each, with typed identities, suits,
numbers and ranks. A fresh reading session starts with RWS; **Add tarot decks**
adds the second choice. A focused card discloses Golden Dawn / Book T and
Thierens correspondences separately, with source dates and untranscribed axes
explicit. Select a sign, planet, or element to see the cards assigned to it in
that deck by the same source, tradition, and transcription version. Open a
matching card to inspect both sources, then use **Return to drawn card**.
Cross-deck inspection also preserves the saved reading. New fields retain
their full card and position-definition editions; previous fields keep their
original encoding. The new fixed minor prompts disclose model-assisted
editorial provenance. The C3 software receipt (`Code/testing/cleromancy/receipts/c3-software-qualification_20261016.json`)
records passing software gates. The C3 native receipt (`Code/testing/cleromancy/receipts/c3-native-qualification_20261016.json`)
records creation, compact presentation, crosswalk inspection and fresh-process
reopening: eight reviewed originals, exact reading identities and byte-equal
card payload. The publication and receiving ledger (`Code/testing/cleromancy/receipts/c3-publication-intake_20261016.json`)
records the published source and Mere’s qualified standalone-validator intake.

- The A0-A25 proof ledger is complete (2026-08-02 through 2026-08-07):
  single readings, sealed receipts with replay, field provenance, a 22-card
  Major Arcana pack, a fixed three-card spread, reading sessions and
  reflections, astrology chart and facts nodes, cross-system "consulted
  together" occasions, a resident multi-session authority, explicit
  persistence, and opt-in selected personal sync with durable local consent.
- The headed local consultation now presents Today, Journal, Sky, and Chart
  surfaces over one local fact graph. The Journal opens complete saved
  readings; Sky and Chart expose provenance-bearing facts in DOM-legible
  tables and lists.
- Chart pairs replay-verified astrology facts with their stored chart, keeps
  manual import available in default builds, and renders longitudes through
  Cambium's read-only ecliptic strip while retaining the full positions grid.
  A view-local aspect selector adds a read-only dimension projection beside
  the complete aspects grid, and a controlled stored-chart range scrubber adds
  UTC/digest pins. Scrubber selection is retained application UI state across
  rerender and tab switches, not durable graph storage.
- Derived readings replay byte-equal on independent engines from a public
  seed and domain (2026-08-08 contract).
- Authored spread templates (1-12 positions, reusable, content-addressed)
  with selected sync and explicit astrology chart input are landed.
- The `analytic-ephemeris` feature calculates Sun, Moon, and planetary
  positions locally through Turquet, saving the engine identity with each
  chart. The chart calculator needs no downloaded kernel.
- Today starts in Cast mode. Read sits above optional context metadata;
  derived seed controls appear when selected, and layout authoring is folded
  away. Results show the saved question, selectable placements and a focused
  card interpretation.
- The optional `sky-timeline` feature is the first daily astronomy consumer.
  It normalizes Turquet's New Moon and caller-threshold airless solar
  twilight facts for a UTC civil day and WGS84 observer. Numerical facts keep
  their policy and provenance; authored interpretation packs remain a
  separate, replayable layer. Refraction, limb, horizon-dip, weather, and
  general visibility policy remain caller-owned.

The canonical plan index is [design_docs/DOC_README.md](design_docs/DOC_README.md).
Natal houses use separately retained Turquet editions; topocentric planetary
positions remain outside the current natal surface. C7 supplies labelled formula
prompts and stored local-model outputs with retained inputs and method/model
identity. Optional model inference requires a separately configured model.

## Second-edition natal readings (2026-12-09)

The [astrology gaps plan](design_docs/2026-12-08_astrology_gaps_plan.md)
adds `cleromancy.natal-reading/v2` beside the frozen first edition, which
still replays byte for byte. A second-edition reading:

- resolves births from 1885 to 2098, before 1970 through a remembered
  explicit UTC offset, and spans the day or the stated uncertainty when the
  time is unknown or approximate;
- is computed under a chart settings profile: bodies (the ten, Chiron, and
  Ceres, Pallas, Juno and Vesta off by default), lunar nodes, Lilith, the
  Part of Fortune and angles, eleven house systems with a polar fallback,
  aspect rules with orbs and parallels, the tropical zodiac or a sidereal one
  (Lahiri, Fagan-Bradley, Raman, Krishnamurti or a custom ayanamsa), and
  fixed stars from the Yale Bright Star Catalogue;
- takes its birthplace from an offline GeoNames search;
- feeds transits, progressions, solar and lunar returns, synastry and
  composites, each a record of its own;
- seals prompts from its own pack, `natal-reflective-v2`, whose intro names
  no zodiac; first-edition readings keep `natal-reflective-v1`.

The authority guest recomputes every new record kind; it is 7.5 MB, under
its 16 MiB cap.

### Upgrade notes

The resident admits a divination graph only when every `cleromancy.` record
in it is a kind its guest knows (`src/host/domain.rs`). A device whose
resident still holds an older guest therefore refuses a synced graph that
contains any second-edition, settings, civil-time, timing or star record.
Update the guest on every device before syncing readings made with this
edition. Sync consent is now set in the shared reservoir owner, so the
matching note on its consent surface belongs to that repository.

## Use

Building requires access to the merely-made mere, genet, and netrender
repos (git dependencies).

```powershell
cargo run --bin cleromancy         # the local consultation window
cargo run --features analytic-ephemeris,sky-timeline --bin cleromancy # chart calculator and stored Sky facts
cargo test --features sky-timeline --test sky_timeline # daily timeline consumer
cargo test                         # the proof wall
cargo run --features dev-guest --bin cleromancy -- dev-approve-guest <shared-root> # debug builds: let a development profile cast

# Per-slice receipt binaries, e.g.
cargo run --features legacy-receipts --bin cleromancy_receipt -- receipts/a0.html

# Historical sync-consent receipt harness (ordinary consent is resident-owned)
cargo run --features legacy-receipts,personal-sync --bin cleromancy -- sync-consent show
```

`MERE_ROOT` selects the shared reservoir and identity root;
`CLEROMANCY_VAULT_DIR` selects its vault. `CLEROMANCY_ROOT` selects local
application preferences and the historical harness directory. Normal resident
startup requires a provisioned persona; qualification uses an isolated public
synthetic identity.

## License

Cleromancy is MIT OR Apache-2.0. The optional `analytic-ephemeris` and
`sky-timeline` features link third-party dependencies; see
`THIRD_PARTY_LICENSES.md`.

---

*This README was generated by AI and will be edited by the author upon
release.*

## Local checks

Enable the commit checks with `prek install --allow-missing-config`; run
`prek run --all-files` alongside the existing local gates. Check definitions
live in `.pre-commit-config.yaml`, with source-size exclusions and exceptions
in `line-ceiling.toml`. Shared house style and rollout: `mere/design_docs/mere_docs/implementation_strategy/2026-10-30_house_style_plan.md`.
