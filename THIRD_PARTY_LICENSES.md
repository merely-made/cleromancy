# Third-party licenses

## TAR-O

The default [tarot vocabulary](assets/ontology/tarot.toml) adapts four class
names and one property from Mikey Hogarth’s TAR-O. Cleromancy adds its own
reading terms and projection families. [TAR-O](https://w3id.org/taro/ontology)
is licensed under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).

## Analytic ephemeris

Cleromancy acquires no data file. The JPL DE440s kernel lane, and with it
ANISE and the download machinery, moved to Turquet's opt-in `verify` feature,
where it generates golden vectors as maintainer tooling. Turquet records that
lane's licenses and the kernel's NASA/NAIF provenance.

## turquet 0.17.0 (`sky-timeline`, `analytic-ephemeris`)

- License: MIT
- Source: Git, <https://github.com/merely-made/turquet>
- Pinned revision: `30875f30e83909f3030bc01237a5046e14cde29b`
- Provenance: an unpublished consumer dependency pinned to an exact
  repository revision, kept at `crates/turquet`; a history-preserving
  adoption of Saurav Sachidanand's MIT-licensed
  [`astro-rust`](https://github.com/saurvs/astro-rust), see Turquet's
  PROVENANCE.md
- Cleromancy modifications: none

The `analytic-ephemeris` chart calculator takes Turquet's `compat::apparent`
surface (VSOP87D, the partial ELP-2000/82 lunar theory, the analytical Pluto
series, nutation and precession, with no data file). Until 2026-11-30 it took
the registry `turquet 0.1.0` instead.

The `sky-timeline` feature consumes Turquet's public event APIs and stores
Cleromancy-owned, serde-safe facts rather than Turquet values. It does not
turn caller-selected airless altitude crossings into a default visibility,
refraction, limb, horizon-dip, or weather model.
