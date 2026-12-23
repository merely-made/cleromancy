# Cleromancy

Cleromancy is an experimental local-first divination journal for Tarot, dice,
and astrology, built on [Graphshell](https://github.com/merely-made/graphshell)
and [Mere](https://github.com/merely-made/mere). Readings are cast from
cryptographic randomness or replayed deterministically from a public seed, and
each reading keeps an inspectable record separating numerical facts, selection,
and authored or model-generated interpretation.

## Workspace

| Path | Package | Role |
| --- | --- | --- |
| `Cargo.toml` | `cleromancy` | Desktop consultation app over the resident-held divination mere |
| `core/` | `cleromancy-core` | Portable domain types, validation, and replayable reading records |
| `authority-guest/` | `cleromancy-authority-guest` | Wasm authority guest validating and recomputing `cleromancy.*` records in the resident |
| `crates/cleromancy-draw` | `cleromancy-draw` | Deterministic and seeded deck/die draw primitives (also used by Soothsayer) |
| `crates/cleromancy-sky` | `cleromancy-sky` | Shared daily sky and named-zone timeline library (also embedded by Turnstone) |
| `crates/turquet`, `crates/turquet/embedded` | `turquet`, `turquet-embedded` | Local analytic ephemeris and embedded astronomical tables |
| `crates/place-lookup` | `place-lookup` | Offline GeoNames birthplace lookup for natal charts |

## Status

Active prototype. Plans, historical qualification ledgers, and open gates are
indexed in [`design_docs/DOC_README.md`](design_docs/DOC_README.md).

- **Surfaces:** Today, Journal, Sky, and Chart views run over the device
  resident's divination mere, with authored 1 to 12 position spread templates,
  six-sided die casts, and replay-verified narration.
- **Decks and overlays:** 78-card Rider-Waite-Smith and Marseille-structure
  text decks ship with separate Golden Dawn / Book T and Thierens correspondence
  overlays and cross-deck lookup.
- **Astrology and sky:** `analytic-ephemeris` and `sky-timeline` compute local
  planetary positions, solar twilight, and lunar phases through Turquet without
  downloaded kernels. Both v1 and v2 natal reading records (`1885` to `2098`,
  eleven house systems, tropical/sidereal frames, offline GeoNames, fixed
  stars, and timing records) validate and replay through the authority guest.
- **Open work:** comparative atlas annotations, selective admission performance,
  and macOS notarization / public packaging remain open in
  [`design_docs/2026-11-01_divination_mere_plan.md`](design_docs/2026-11-01_divination_mere_plan.md)
  and [`design_docs/2026-10-17_aspects_unlock_packaging_plan.md`](design_docs/2026-10-17_aspects_unlock_packaging_plan.md).

## Build and run

Family repositories (`mere`, `graphshell`, `cambium`, `genet`, `netrender`)
resolve from git on `main`. `Cargo.lock` is untracked; inspect or restore a
commit's recorded resolution with `house resolved show <commit>` (`--write`).

```powershell
cargo run --bin cleromancy                                              # local consultation window
cargo run --features analytic-ephemeris,sky-timeline --bin cleromancy   # chart calculator and Sky timeline
cargo test                                                              # workspace test suite
cargo test --features sky-timeline --test sky_timeline                  # daily sky consumer tests
cargo run --features dev-guest --bin cleromancy -- dev-approve-guest <shared-root>
```

`MERE_ROOT` and `CLEROMANCY_VAULT_DIR` select the shared reservoir and vault
paths; `CLEROMANCY_ROOT` selects local UI preferences (`today.json`). Normal
startup uses a provisioned persona. Enable commit checks with `prek install`
and run `prek run --all-files`.

## Guides

- [Readings, vocabulary, and natal editions](docs/readings_and_vocabulary.md):
  table controls, tradition comparison, JSON-LD ontology lenses
  (`CLEROMANCY_ONTOLOGY_DIR`), v2 natal capabilities, and multi-device guest
  upgrade notes.
- [Design document index](design_docs/DOC_README.md): active plans and working
  principles.

## License

MIT OR Apache-2.0. Optional `analytic-ephemeris` and `sky-timeline` features
link third-party astronomical and data dependencies listed in
[`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md).

---

*This readme is periodically refreshed with an automated workflow. I edit as needed but take it with a grain of salt!*
