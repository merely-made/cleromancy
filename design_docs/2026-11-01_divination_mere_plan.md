# Cleromancy: the divination mere, open work

**Date:** 2026-11-01
**Status (2026-11-01):** cut from [the divination plan](archive_docs/2026-11-01/2026-09-23_divination_mere_plan.md), archived whole with the history, rulings and receipts. C1 to C8 (first die) and the natal, aspects and packaging slices have bounded qualification; **no phase is accepted**, which is Mark's verdict to give. Open work follows.

**Design status (2026-12-20):** comparative atlas, claim-level annotations
and selective admission in design (D7, O9–O10). Earlier acceptance
status unchanged.

## Decisions

### divination D1: cut the plan, draft first (2026-11-01)

Mark, 2026-11-01: "Cut it, draft first". The 1,319-line divination plan is cut under DOC_POLICY §8: its open, deferred and follow-on items become this plan; the old plan is archived whole after this draft is reviewed.

Links: area divination mere · replaces 2026-09-23_divination_mere_plan · summary old plan cut to open work and archived whole

### divination D2: one plan for every open Cleromancy item (2026-11-01)

Mark, 2026-11-01: "New divination plan". The extracted leftovers (headed items 5-7, the Forms-family gate, legible scroll jank, spatial authoring and camera persistence, handoff L13/P8) do not get their own plans. L13/P8 sits in the duplication plan beside its Graphshell-port row (handoff D1); everything else is below.

Links: area divination mere · draws on headed D1, handoff D1 · summary all open Cleromancy items live in this plan

### divination D3: receipts leave the repository (2026-11-01)

Mark, 2026-11-01: "Move everything", refined after compiled-in scenarios were found to "Scenarios to repo dir, rest out". The 76 `.scn` files are source: they live in `scenarios/` (14 are `include_str!`-ed by `src/ui/native/scenario_driver.rs`, 7 are read by `appearance_tests.rs`). The other 1,281 tracked receipt files and the 175-file tabard folder live in `Code/testing/cleromancy/receipts/` and `Code/testing/cleromancy/tabard_20261011/`; `receipts/` is a gitignored local output directory.

Links: area receipts · applies DOC_POLICY §8 · summary scenarios to scenarios/, all other receipts to Code/testing/cleromancy

### divination D4: old hashes (2026-11-01)

Mark, 2026-11-01: "Rewrite live docs only". Live plans cite hashes as they are on main; archived plans and receipts keep the hashes they were written with. The mapping from each pre-merge hash to its main hash is a table in `archive_docs/receipts/2026-09-23_divination_mere_plan_receipts.md`.

Links: area documentation · summary live docs cite main hashes; archived docs keep old ones; mapping table in the receipts file

### divination D5: frozen-replay fixtures stay in the repository (2026-11-01)

Mark, 2026-11-01: "tests/fixtures/natal/". Three receipt files are read at compile time by `tests/natal.rs`; they moved to `tests/fixtures/natal/` (flattened, names kept recognizable) instead of leaving with the receipts. They are also in the Code/testing copy.

Links: area receipts · refines divination D3 · summary three natal replay fixtures live in tests/fixtures/natal/

### divination D6: the move to a causal-log mere starts fresh (2026-11-06)

Mark ruled in Mere's domain contract (`mere/design_docs/mere_docs/technical_architecture/2026-11-06_domain_contract.md`, O8 and C1) that every mere becomes one Stickleback causal operation log, and that Cleromancy's existing `divination` and `personal-facts` meres are not converted: "Fresh start". When Mere lands the causal-log store, the new meres begin empty, and the linear-journal stores stay on disk untouched and are no longer opened. Retiring them is Mark's call. `validate_divination_graph` carries over unchanged as the admission policy.

The contract check (same document, "Cleromancy against the contract") found Cleromancy conforming through the route, with two changes on this side: the theme choice in `appearance.json` moves to the person's settings (Mere adoption plan D7), and the `reading-workspace` view splits so its layout replicates while selection and focus stay on the device (contract C7). Neither is scheduled.

Links: area divination mere · follows mere domain contract O8, C1 · summary new causal-log meres start empty; old stores kept, not converted

- **D7, the reader is a peer studying traditions.** (2026-12-13) Mark chose an
  atlas to accomplish both a personal study and a contemporary reading
  experience: "B, to accomplish A and C. but esoteric, well, more like,
  treating the person as a peer analyzing the tradition(s) instead of a
  consumer. and as a bonus, that atlas should be a useful reference for
  soothsayer! a relationship between those two seems as natural as woodshed
  and hocket." Outcome: new. The atlas organizes the product. The table is a
  place to consult it, the journal a place to develop one's own reading.

  Links: area divination mere · summary a comparative atlas for fellow interpreters, a personal study and a reference for Soothsayer

## Open work

Every item is open as of 2026-11-01. Constraints that bind it: no app-local copies of stack capabilities (sessions, journal, codicils, reservoir and engine registration are Mere's); everything stays replayable and a record that fails replay is refused before it is written; generated material is always labelled; place and network sources never switch on by default; narration claims no more than its receipt supports. The existing proof wall stays green, and headed receipts run at the ordinary window size with painted bounds and native capture.

### O1. Shared one-tree wall (reservoir V2b)

Mere owns it: `mere/design_docs/mere_docs/implementation_strategy/2026-10-28_reservoir_plan.md` and, for the Graphshell cutover, `2026-10-28_graphshell_host_plan.md` beside it (their predecessors, with the V1-V5 history, are under `mere/design_docs/archive_docs/2026-10-28/`). At the last count (2026-10-14) 21 of the 164 original canonical cases were closed, with 43 reviewed originals; the other 143 and the mandatory supplements are open. Cleromancy's bounded C1 proofs (five fresh native runs, Graphshell witness and reopen, Chrome reopen, staged archive and read-only controls) do not close it.

**Done when:** the complete 164-scene wall and its mandatory supplements pass on the current published supplier, with independent reviews and unchanged owner guards, recorded in Mere's plan and cited here.

### O2. Startup, cold-start and performance

Cold startup is bounded and imperfect: a thirty-second inspector timeout and the combined-flow presentation stall (C6, 2026-10-16) remain explicit, as does the first cold epoch 8 to 10 byte failure; successful startup in every environment is unproven; native scroll and frame time are unmeasured (see O6a). Graphical unlock and signing are owned by `2026-10-17_aspects_unlock_packaging_plan.md`; notarization and public release stay there.

**Done when:** Mark names a cold-start budget, and repeated fresh-process cold and warm opens meet it with no timeouts, recorded as a receipt.

### O3. Further systems (C8, not ruled)

Dice is the first system. The 2026-09-23 case ranked, strongest first: geomancy, the I Ching, Lenormand, and sortes for drawing from a chosen work; it argued against runes. None is ruled, and horary charts wait on Turquet houses work.

**Done when:** Mark rules a system in, after which it takes its own dated gate with done-conditions.

### O4. Journal of occasions, card constellation, and deck swatch

Proposals, not gates, recorded in the archived plan's C4 section: the reading-centered scene (2026-10-13), a journal of reading occasions with a contextual constellation around the selected occasion, and a bounded card neighborhood (history, correspondence, situation) on selecting a card; and Mark's deck swatch and dealing proposal (2026-10-16), a deck as an embedded swatch with a floating comparison surface and an interactive reveal backdrop. A dynamics-based cast is a later exploration candidate that would need Mere's G8 and G10 determinism contracts. These depend on shared adoption gates S2 and B1 in Mere and on the dynamics grammar plan (`mere/design_docs/mere_docs/implementation_strategy/2026-10-28_dynamics_grammar_plan.md`).

**Done when:** Mark rules each proposal in or out; if in, it takes its own dated gate.

### O5. Phase acceptance

C1 through C8 (first die) and the natal editions each have a bounded ledger under `Code/testing/cleromancy/receipts/` (indexed in the archived receipts file). None is accepted.

**Done when:** Mark accepts or rejects each phase, recorded as a Progress line here.

### O6. Items extracted from archived plans

- **a. Scroll jank** (legible plan): native scrolling jank in the reading scene is an open performance question. 48 bounded wheel steps pass without reversal or jump; that is not a GPU frame-time measurement. **Done when:** frame time is measured on the native host at the ordinary window size and the jank is bounded or fixed.
- **b. Spatial arrangement authoring and camera persistence** (legible plan): the reading scene uses three fixed columns in authored position order. Per Mark's 2026-09-23 revision, readings are what get arranged, not spreads. **Done when:** a reading arrangement can be authored and its camera persisted, replayably and without changing sealed reading semantics.
- **c. Pattern** (headed item 5): project lived sessions, facts, reflections and concurrence through Scenograph; statistical views disclose method, sample size and missing data; concurrence keeps its narrower meaning. **Done when:** a consumer-backed view passes with those disclosures.
- **d. Private sync controls** (headed item 6): render the existing Cleromancy sync selection once the shared `SettingsProvider` renderer has two converted consumers. **Done when:** that precondition holds and the controls pass a headed receipt.
- **e. Resident catalog** (headed item 7): integrate the installed product route generically with Knot and Cleromancy, retaining Personae and Graphshell authority. **Done when:** both products use one route integration with their receipts unchanged.
- **f. Forms-family adoption** (headed "separate gate"): mechanical compatibility with the existing public pins qualified on 2026-10-08. Adopting Mere's new Forms family needs its own coherent published pins and consumer gates; no labels are added to currently unnamed fields. The F5 scope ruling is `genet/design_docs/2026-10-07_forms_value_validation_submission_plan.md`; the F6 accessibility projection is `cambium/design_docs/cambium_docs/technical_architecture/genet-compatibility.md`. **Done when:** a coherent published family is pinned and the affected native classification and headed DOM fixtures pass on the locked graph.

### O7. Existing automated consultation and ambient-route failures

The Windows baseline for the [H7 source pass](2026-11-03_source_splits_plan.md) finds an absent aria-expanded false attribute in consultation_authoring_dom and a declared app-broker route open returning NotFound in granted_ambient. Both precede and survive the source moves; the existing public-seed golden only needed canonical LF checkout bytes.

**Done when:** the two named integration cases pass on the locked graph while retaining authored-action and live-grant/revocation behavior, with the source plan's external evidence used as the control. This is product follow-up and does not imply phase acceptance.

### O8. Approve the divination guest at install

A new profile cannot cast. The resident serves `divination` only from a guest approved in `<shared root>/authority-guests/<persona>/`, and as of 2026-12-12 only tests and development tools call `AuthorityReview::approve`: no installer, package, `djinn` option or unlock path does. The direction is approval as part of installing, with no runtime approval screen. It takes:

- **A release pack.** `examples/build_authority_pack.rs` signs one with the author's key, which is Mark's to hold. `packaging/macos/package.py` ships neither the pack nor the component, and there is no Windows or Linux package for Cleromancy.
- **An install command in Graphshell's `mere-resident`,** which owns the guest store: given a pack, its address and its component, run `prepare` and `approve` for one persona. It names no application, so every guest domain uses it.
- **A place after the identity exists.** Pins are per persona, so a package unpacked before the first persona has nothing to approve into. The step runs at the end of identity setup, or on first run when a persona exists and the domain has no pin. A second persona needs its own approval.
- **A resident start after it.** Residents read pins when they start. `install-windows.ps1` already stops and starts the resident, so an install step placed between them needs no live registration.

Until then, `dev-approve-guest` (feature `dev-guest`, `src/dev_guest.rs`) approves a test-signed guest into a development profile. Release builds refuse the feature.

**Done when:** installing the resident and Cleromancy on a machine with neither, then setting up an identity, gives a release build that casts and saves with no development tool.

### O9. Comparative atlas and personal practice

Cleromancy owns the reference. A reader can investigate a tradition without
casting, or enter from a particular reading and return to it. Give the reader
the same opportunity to make, compare and question claims as the authors
being studied. Keep the reader's own work recognizable as theirs.
The [table](archive_docs/2026-12-13/2026-12-11_reading_table_plan.md) and
[Soothsayer](2026-11-11_fortune_teller_plan.md) have different uses for the
same reference. O4's particular visualization proposals remain open.

**Reading, not ruled.** Treat a claim as a link with a source, not a property
of a card. A useful comparison lines up the subject, relationship, object,
tradition, source passage and transcription edition. Distinguish a different
answer from a source that is silent or an axis still to be transcribed.
Keep the calculation, the source's interpretation, a reader's annotation and
a game's use of it independently inspectable. A personal disagreement can
cite a claim without replacing it. Journal entries can lead with the question
or context, then show who the reading concerned and what the reader kept.

**Done when:** a reader can compare two accounts, inspect the evidence for
each and keep a dissenting interpretation. From a saved consultation they
can recover the edition they used even after the reference changes. A player
can follow a Soothsayer interpretation to its relevant source or identify it
as game-authored, then resume the same hand. Looking up a term requires
neither access to the private journal nor disclosure of a friend's reading.

#### Record disagreement at the granularity of the claim

**Proposal, 2026-12-20.** Keep the session as the occasion, not the
smallest thing one can answer. Stop relying on the displayed text or
a card name to recover the claim later. The atlas owns the edition and
the passage; the private note owns the reader's response. Retain an
immutable citation even if the edition is corrected or withdrawn.

| Address | Required distinction |
|---|---|
| Atlas claim | Tradition, source, edition and immutable passage key; subject, relationship, target and axis, plus transcription evidence. A shared label on two axes is not one claim. A correction has a new identity and cites what it corrects. |
| Occurrence in a consultation | Occasion kind and ID, ordered position and reading ID where applicable, source or generated account and rule/edition. A relation across two placements points to **both** occurrences in role order, with its method. The same sealed reading in two sessions has different occurrences. |
| Personal annotation | Author, own identity, cited claim or occurrences, actual wording and optional reference to a prior annotation. A note can still concern an entire occasion. A claim studied without casting needs no fictional session. |

Do not append an ignored optional field to the strict v1 reflection or
reinterpret its ID. Specify a versioned shape with the target included
in its canonical identity. Keep real v1 notes addressable, including
the natal route. Reject a target whose position and reading disagree,
a cross-session binding disguised as one occasion, or an invented
edition. If material once available is not resident, show the stable
citation and the absence, not the current edition in its place.
Preserve the account as seen. Store reusable source material once
under its edition, within the applicable rights.

Keep source testimony, calculated facts, captured generated text,
what the reader asserts and what the game does with it distinct.
A Soothsayer lookup can supply an edition and a public passage.
The journal, a friend's details and the fictional character's life
are outside that reference. Any broader exchange remains the explicit
open question in the [game record](2026-11-11_fortune_teller_plan.md).

**Done when:** annotate one claim and one ordered relation, use the same
reading twice, dissent again under a corrected edition, reopen each
account offline and verify the exact references. Test the natal path,
missing material, swapped endpoints, source silence, an absent axis,
a forged target and a private note with no game-visible counterpart.
Compare a standalone study and one reached from a session. Neither may
change the other by replacing an old edition.

### O10. Bound the work of admitting a change

**Proposal, 2026-12-20.** Retire whole-graph transport, reconstruction
and replay **per local edit**. Keep the full validator as the reference
for admission policy (D6), independent audit and recovery. The target is
the same verdict at a cost proportional to the change and the facts it
can invalidate. A private reflection on one reading should not replay
a lifetime of unrelated spreads. A global change really can require a
full check.

#### Change the boundary, not just the loop

The resident owns the graph, transaction and authority invocation.
Cleromancy owns the validity rules and domain dependency declarations.
A resident-supplied delta must be derived from the actual candidate at
the admitted base, never accepted as the writer's list of affected
facts. The proposed call carries a format version, base and candidate
identities, validator and policy editions, canonical changed nodes,
facets, edges and deletions, and an authoritative way to examine the
bounded dependencies. The resident must bind the material checked to
the exact commit. A changed head requires rechecking.

This requires agreement with the resident and a versioned guest contract
beyond [the present interface](../authority-guest/wit/world.wit). Merely
calling a quicker inner function after serializing two graphs leaves a
linear path. Do not implement a parallel Cleromancy graph store, grant a
guest vault access or trust an opaque client assertion of completeness.
Until that capability exists, the full path is the honest baseline.

#### Validate what can change meaning

1. From a known admitted root, expand every edit to **old and new**
   addresses. Inspect namespace, schema, canonical node ID, node/facet
   cardinality and unreferenced records. A replacement can remove a
   dependency as well as supply one. A deletion still has dependants.
2. Maintain rebuildable reverse dependencies for actual reads and
   negative lookups, plus affected membership and uniqueness checks.
   A previously absent record arriving can change the answer. Follow
   dependants to closure with a visited set; distinguish reading an
   unchanged prerequisite from invalidating all of its other consumers.
   A note needs its session. The session need not revalidate every
   other note because a new one refers to it.
3. Apply the same canonical decode, identity, links, replay and numerical
   checks to the affected records. Reuse the existing natal v2 and timing
   distinctions in [recompute](../src/recompute.rs) and the per-domain
   budget in [astrology gaps D7](2026-12-08_astrology_gaps_plan.md).
   An admitted result is reusable only under the policy and inputs that
   justified it. Unknown domain versions remain refusals. A failed or
   exhausted check cannot become an acceptance.
4. Publish the new root and dependency state together. After a restore,
   unknown base, incomplete dependency record, policy change or loss of
   derived state, recover from a verified base or run the full required
   admission checks. The guest's structural `validate` alone is **not**
   proof that new numerical facts were admitted. Never advance the
   trusted base on failure. A writer retry must not create a second note.

**Done when:** native and installed authority agree with the whole policy
on accept/refuse and responsible failure for original and edited graphs.
Extend [the corpus](../tests/authority_corpus.rs) with mixed transactions,
orphan or tampered sealed readings, deleted and reintroduced dependencies,
a valid note on a different occasion, an unsupported facet, stale base,
corrupted dependency state, simultaneous writers and interrupted
publication. Confirm recovery after a cold reopen without trust in an
imported cache. Compare bytes crossing the guest boundary, records
decoded, readings replayed, numerical recomputations, fuel and wall time.
Increase unrelated history by orders of magnitude with the same admitted
base change: an isolated note must not transport either graph, scan every
facet or replay unrelated readings. Then increase **actual** dependants;
show they are all checked, including an invalid last one. A quicker
successful save that admits one malformed candidate fails the target.

## Findings

- 2026-12-20: [Session and reflection](../src/session.rs) use strict
  v1 records. The hash of a reflection covers the occasion, timestamp,
  nonce and body. [Natal notes](../src/host/natal.rs) also use that
  `session_id` slot. Treating every note as a spread note would break them.
- 2026-12-20: [The authority guest](../authority-guest/src/lib.rs)
  restores both JSON snapshots and their facets on `admit`.
  [Domain validation](../src/host/domain.rs) recognizes 26 facet kinds,
  checks the entire candidate and replays sealed readings and spreads.
  The admitted-ID shortcut for natal v2 and timing avoids some numerical
  work, not that transport or traversal. This is a source finding,
  not a measured edit latency.

- 2026-12-13: `src/cards.rs` retains tradition, source and version on
  `Correspondence`. `src/ui/view/typed_card.rs` shows sources and cross-deck
  matches from a reading. `SessionSummary` in `src/host/summary.rs` already
  includes the question. The visible row in `src/ui/view/shared.rs` now leads with
  that question, falling back to the context label. `Reflection` in `src/session.rs` attaches to a session, not to
  an individual source claim.

- 2026-11-01: Isocosm no longer depends on Cleromancy: its commit `9c991e87` ("Remove Cleromancy from the VTT") removed the dependency, and its `Cargo.toml` has no Cleromancy entry. The headed plan's second-consumer item is therefore closed, not open.
- 2026-11-12: `core/`'s test targets do not compile under `cargo check --locked --all-targets` in the `core/` lock root: `tests/common/authority_pack.rs` names `eidetic`, `mere_resident` and `ostiary`, which `core/Cargo.toml` does not declare (its test targets point at `../tests`). Seen during the engine split's P4 relock (`617e005`); a lock cannot change a manifest, so it predates the relock, but it was read, not baselined at the earlier commit. The library check is clean.

## Progress

- 2026-12-20: O9 targets and O10 replacement contract specified. The
  product and guest still use the existing schemas and full-candidate path.

- 2026-11-01: Plan cut from the divination plan; decisions D1 to D5 recorded. Receipts and old-hash mapping live in `archive_docs/receipts/2026-09-23_divination_mere_plan_receipts.md`.
- 2026-11-08: Mere cycle breaks P3 steps 1 and 2 (the validator as a wasm guest; the plan and the measurements are in Mere's `2026-11-06_cycle_breaks_plan.md`, Findings, "P3 spike"). `core/Cargo.toml` no longer names `muniment`'s `redb` feature (only the receipt binary in the root package opens a redb store), which was the whole wasm blocker on `wasm32-wasip2`. `tests/authority_corpus.rs` is the corpus of the seven tests that move from Mere's `embedded_reservoir_validation`, with native verdicts; `spike/wasm-authority` is the throwaway component and its wasmtime harness (own lock root). Not the real guest, held for Mark's review (D15 (h)).
- 2026-11-08: Mere cycle breaks P3 steps 3 to 5 (Mark: "Build the real guest"). `authority-guest/` is the real component (own lock root, `wasm32-wasip2`, 5.15 MiB): `validate_divination_graph` unchanged behind Mere's `domain-authority` WIT, candidate format `mere.graph-snapshot-and-facets/json`, no before/after check. The owner reviews and approves its signed pack into Mere's guest store (`examples/build_authority_pack.rs` signs it; the author's key is Mark's to hold); Cleromancy's compositions keep calling `with_resident_defaults()`, which now loads approved guests, and a machine with no approved guest refuses the `divination` domain (`domain-not-registered`; a revoked or altered guest, `pending: no authority installed`). The product half of Mere's `embedded_reservoir_validation` (7 tests) and the four natal authority tests moved here (`tests/embedded_authority_guest.rs`, `tests/natal_authority_guest.rs`), and `tests/authority_corpus.rs` now also demands the guest's verdict and refusal text equal native (577 of 577). `spike/wasm-authority` is removed. The test and example changes are on branch `agent/p3-guest-conformance` until the root lock can take a Mere with the guest host (webcue and wgpu-cue are moving).
