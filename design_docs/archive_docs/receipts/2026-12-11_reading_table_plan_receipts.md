# Reading table checks

## 2026-12-13

Local logs and synthetic captures: `Code/testing/cleromancy/table-20261213/`.
The earlier S0 fresh-profile run is under `Code/testing/cleromancy/guest-approval-2026-12-12/`.
Only development profiles used the debug guest command. Release installation
and pack approval remain open in divination O8.

- `run-a` (intermediate build) timed out waiting for a reflection while the
  machine was under load. The new process in `run-b` found the three readings
  and one reflection. The early compact comparison clipped labels and the
  title bar crowded the window controls. Retain these as failure evidence.
- `run-cast`, `run-resume` and `run-integrated`: native Windows runs on a
  separate desktop, all `RESULT ok`. Start a new synthetic profile, approve
  the guest before starting the serving resident, then use
  `scenarios/reading-table.scn` (first), `reading-table-resume.scn` and
  `reading-table-reopen.scn` (both reopen). Cast, save a reflection, turn
  one position with Enter, restart, reveal the remainder, compare sources,
  nudge and save the foundation, restart. The same single session, three
  results and reflection reopened. All three `shuffled-reading.json` files
  have SHA-256 `f754a8f28b7e99865f84c4bec63b6aac9614fac1f4233016e9379959f29d6ed0`.
  See `run-cast/one-turned.png`, `run-resume/resumed-partial.png`,
  `run-integrated/reopened-table.png` and `run-integrated/reopened-compact.png`.
  The final build keeps the overlays upright on reversed cards.
- `suite.log`: `cargo test --offline --features dev-guest --no-fail-fast -j 4`
  passed 330 tests. Windows refused to start `typed_cards_dom` (sharing
  violation 32) while a focused build was linking. `integrated.log` reran
  the library and the reading table, typed cards, narrative, shuffle,
  headed consultation, chart surface and dice DOM targets on the integrated
  tree. All 176 passed, including the four missed tests and three restored
  S1 checks. Union by target and test name: 337 passing. Dragging and
  reduced motion were checked in the harness, not by hand.
