# Astrology gaps: implementation plan

**Status (2026-12-23): P0 to P15 landed on main, P16 is open.** The first
sixteen phases landed on branch `astrology-gaps`, the headed test passed on a
public synthetic resident (Progress, 2026-12-10), and the branch merged into
main. D1 to D17 are ruled. D17 adds P16, which is not started. Also open: the
data gates whose downloads are not yet approved
(the reference values from the Swiss Ephemeris and pyswisseph, the Horizons
Moon gate, published star places).

This plan closes nine gaps found in a review of Cleromancy's natal charts and
of Turquet, the astronomy engine in `crates/turquet`. It covers the whole
list: date range and civil time, unknown birth time, chart points, aspects,
timing techniques, sidereal zodiacs, house systems, place lookup and fixed
stars. Phases are ordered by dependency. Each has done-conditions.

Housekeeping the executor does first, because `DOC_POLICY.md` section 6
requires it in the same session: add this plan to `design_docs/DOC_README.md`
under "Astrology and ephemeris". The plan's receipt file, when the first
receipt exists, is
`design_docs/archive_docs/receipts/2026-12-08_astrology_gaps_plan_receipts.md`.

## 1. Standing rules

**R1. Replay.** Every saved `cleromancy.natal-reading/v1` record, with any of
its `houses`, `supplement` and `aspects` receipts, keeps validating and keeps
serializing to the same bytes. No existing schema gains a field, changes a
method string, or changes output for any input it accepted before. New facts
go into new schemas. One frozen-fixture test per existing edition proves it
(phase P0) and runs at the end of every later phase.

**R2. Facts and meaning stay apart.** Turquet computes positions, points,
geometry, events and frames. Cleromancy owns which points, aspects, zodiac,
houses and techniques are used, and all meaning. A receipt holds three
separate values: numerical facts, interpretation, and graph relationships.

**R3. Every boundary names its terms.** Each calculation result carries its
time scale, frame, observer, model revision and source. In Turquet that is the
type plus a `Model`; in a Cleromancy receipt it is a `method`, a `supplier`
and per-value `model` strings.

**R4. Settings over defaults.** Every astrological choice is a field of a
saved settings value with named presets. The full settings value is copied
into each receipt it shaped. Validation recomputes from the copy.

**R5. Earned claims.** Each new calculation is compared against an
independent authority. The source, version, supported range and measured
tolerance go into `crates/turquet/AUDIT.md` and `PROVENANCE.md`. Swiss
Ephemeris appears only as reference numbers in test vectors, produced by the
existing maintainer oracle script pattern
(`crates/turquet/tests/vectors/generate_placidus_swiss.py`). Its code and data
files are never used or shipped.

**R6. Nothing is substituted silently.** A refused house system, a zone
database gap, an unknown time or a body outside its series range produces an
`Unavailable` value with a reason. A fallback happens only when the person
chose it, and the receipt says it happened.

**R7. Source size.** Owned Rust files stay at or under 600 lines
(`line-ceiling.toml`). `crates/turquet/src/events.rs` (4,304 lines, excepted)
does not grow: see P1 for the net-negative edit that adds its new child
modules. Files already near the ceiling get new sibling modules, never more
lines: `src/ui/state.rs` (594), `src/ui/view/chart/natal/region.rs` (571),
`src/ui/resident/operations.rs` (536), `tests/natal_authority_guest.rs` (595),
`tests/natal.rs` (499), `crates/turquet/src/foundation.rs` (565),
`crates/turquet/src/observer.rs` (535), `crates/turquet/src/apparent.rs` (501).

**R8. A consumer for every engine addition.** `DOC_README.md` says an engine
event is added when a real consumer exposes the gap. Each Turquet addition
below names the Cleromancy receipt that consumes it in the same phase.

## 2. Shape of the solution

### 2.1 Module map

Turquet (`crates/turquet/src`, edition 2015, new files only unless stated):

| Module | Holds | Phase |
| --- | --- | --- |
| `timescale.rs` | UT to TT and UT1 before and after 1972; delta-T model | P1 |
| `longitude.rs` | `LongitudeSource` trait and its adapters | P1 |
| `events/longitude_crossing.rs` | source reaches target longitude; closest approach | P1 |
| `equatorial.rs` | declination and right ascension of a true-ecliptic direction | P1 |
| `lunar_points.rs` | mean and osculating node; mean and osculating apogee | P4 |
| `minor_body.rs`, `minor_body/` | Chiron and other small bodies | P5 |
| `houses/great_circle.rs`, `houses/pole.rs` | eight more house systems | P6 |
| `ayanamsa.rs` | value of a caller-supplied ayanamsa definition at a TT epoch | P7 |
| `stars.rs`, `stars/catalogue.rs` | apparent places of catalogue stars | P9 |

Cleromancy (`src`, edition 2024, new files only unless stated):

| Module | Holds | Phase |
| --- | --- | --- |
| `civil_time.rs` | civil date and time to an instant, with its basis | P2 |
| `chart_settings.rs`, `chart_settings/presets.rs` | `ChartSettings` and presets | P2 |
| `chart.rs`, `chart/points.rs`, `chart/window.rs` | `ChartReceipt`: facts for one instant or one window | P2, P3, P4 |
| `natal_v2.rs` | the new natal reading record | P2 |
| `chart/houses.rs` | house choice, polar fallback, placements | P6 |
| `chart/zodiac.rs` | tropical and sidereal conversion, named ayanamsas | P7 |
| `aspects_v2.rs`, `aspects_v2/orbs.rs` | aspect rules, orb policy, phase, parallels | P8 |
| `chart/stars.rs` | star list choice and star contacts | P9 |
| `timing/transits.rs` | transit snapshot and transit search | P10 |
| `timing/progressions.rs` | secondary progressions and solar arc | P11 |
| `timing/returns.rs` | solar and lunar returns | P12 |
| `timing/synastry.rs`, `timing/composite.rs` | two-chart work | P13 |
| `host/chart_records.rs` | storage and enumeration of the new facets | P2 onward |
| `ui/view/chart/settings.rs`, `ui/view/chart/natal_v2/`, `ui/view/chart/timing/` | chart surface | each phase |

Place lookup is a separate crate with no Cleromancy dependency (P14, question
Q1).

### 2.2 Layers in a receipt

1. **Inputs.** Birth resource revision, civil time basis, fold choice,
   settings, optional Earth-orientation snapshot, and for timing work the
   target date and place. Inputs are what validation trusts.
2. **Numerical facts.** Recomputed from inputs and compared for equality.
3. **Interpretation.** Authored prompts from a content pack, with pack id and
   digest, in their own field. This plan adds no new authored text. Existing
   pack keys (ten bodies in signs, five major aspects,
   `src/content.rs:117-160`) apply to the facts they already cover; new facts
   carry no prompt until a pack revision adds one.
4. **Graph relationships.** Edges written by the host, never inside the
   record: reading to subject, timing record to its natal reading or
   readings, reading to the settings profile it was created from.

### 2.3 Units, rounding and ids

- New receipts store angles as integer microdegrees: longitude `u32` in
  `0..360_000_000`, latitude and declination `i32`, speed `i64` microdegrees
  per TT day. Rounding is `round()` on the `f64` degree value times `1e6`,
  then `% 360_000_000` for longitudes, the same rule as
  `src/natal_houses.rs:72`. All derived facts (signs, houses, aspects) are
  computed from the stored integers so validation never depends on a second
  floating-point path.
- Instants are RFC 3339 UTC strings plus integer Unix milliseconds. Event
  intervals are a start and end in Unix milliseconds.
- Point ids are lower-case ASCII strings: the ten existing body names
  (`ApparentBody::name`, `crates/turquet/src/apparent.rs:156`), then
  `mean_node`, `true_node`, `mean_south_node`, `true_south_node`,
  `mean_lilith`, `osculating_lilith`, `chiron`, `ceres`, `pallas`, `juno`,
  `vesta`, `part_of_fortune`, `ascendant`, `midheaven`, `descendant`,
  `imum_coeli`. Stars use `star:<catalogue>:<number>`. The id space leaves
  room for `vertex` and `east_point`; they are not in this plan.
- Supplier strings follow the existing form `Turquet <version>@<commit>`.
  The commit is the one whose Turquet tree was verified for that edition.

### 2.4 The new natal record

The v1 record cannot carry the new work. `calculate` returns `Err` for years
outside 1972 to 2098 (`src/natal.rs:197`) and `Unavailable` for unknown or
approximate time (`src/natal.rs:182`), and R1 forbids changing either. So the
new edition is a new facet. Question Q7 confirms or replaces this shape.

Illustrative, not compile-ready:

```rust
pub const NATAL_V2_FACET: &str = "cleromancy.natal-reading/v2";

#[serde(deny_unknown_fields)]
pub struct NatalReadingV2 {
    pub schema: String,
    pub id: String,                 // canonical digest of the record minus `id`
    pub created_at_ms: u64,
    pub nonce: String,              // 32 hex characters, as v1
    pub persona: String,
    pub subject_label: String,
    pub birth: personal_facts::BirthResource,
    pub question: String,
    // inputs
    pub time_basis: CivilTimeBasis,
    pub fold: FoldChoice,           // reused from src/natal.rs:17
    pub settings: ChartSettings,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orientation: Option<OrientationSnapshot>, // reused, src/natal_cap.rs:38
    // numerical facts
    pub chart: ChartReceipt,
    pub aspects: AspectReceiptV2,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stars: Option<StarReceipt>,
    // interpretation
    pub prompts: PromptReceipt,     // pack id, pack digest, prompts
}
```

`validate()` checks schema, identity, persona scope and nonce as v1 does
(`src/natal.rs:136-151`), then recomputes `chart`, `aspects`, `stars` and
`prompts` from the inputs and refuses any difference. The node address is
`cleromancy://natal-v2/<id>`. Reflections attach by id exactly as for v1
(`src/host/natal.rs:12-41`).

`ChartReceipt` is shared by natal, transit, progressed, return and Davison
charts. Illustrative:

```rust
#[serde(deny_unknown_fields)]
pub struct ChartReceipt {
    pub schema: String,   // "cleromancy.chart/v1"
    pub method: String,   // "cleromancy.chart/turquet-apparent-geocentric/v1"
    pub supplier: String, // "Turquet 0.18.0@<commit>"
    pub outcome: ChartOutcome,
}

#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ChartOutcome {
    Exact(ExactChart),
    Window(WindowChart),            // P3
    Unavailable { reason: String },
}

pub struct ExactChart {
    pub instant: ResolvedInstant,
    pub scales: TimeScaleReceipt,
    pub zodiac: ZodiacReceipt,      // P7; tropical until then
    pub points: Vec<PointPosition>, // sorted by id
    pub omitted: Vec<OmittedPoint>, // id and reason, for example Pluto out of range
    pub houses: HouseReceiptV2,     // P6; may be Unavailable
}

pub struct PointPosition {
    pub id: String,
    pub longitude_microdegrees: u32,          // in the chosen zodiac
    pub tropical_longitude_microdegrees: u32, // true equinox of date
    pub latitude_microdegrees: i32,
    pub declination_microdegrees: i32,        // true equator of date
    pub speed_microdegrees_per_day: Option<i64>,
    pub motion: Option<MotionClass>,          // reused, src/natal_cap.rs:50
    pub sign: ZodiacSign,                     // reused, src/astrology.rs:277
    pub house: Option<u8>,
    pub model: String,                        // Turquet model name and revision
    pub frame: String,                        // "geocentric apparent, true ecliptic and equinox of date"
}
```

### 2.5 Settings

Illustrative:

```rust
pub const CHART_SETTINGS_SCHEMA: &str = "cleromancy.chart-settings/v1";

#[serde(deny_unknown_fields)]
pub struct ChartSettings {
    pub schema: String,
    pub label: String,              // "Modern western", or the person's name for it
    pub zodiac: Zodiac,             // P7
    pub houses: HouseSettings,      // P6: system and polar fallback
    pub points: PointSettings,      // P4, P5
    pub aspects: AspectSettings,    // P8
    pub stars: StarSettings,        // P9
    pub approximate_time: ApproximateTimePolicy, // P3
}
```

Timing techniques carry their own small settings values
(`TransitSettings`, `ProgressionSettings`, `ReturnSettings`,
`CompositeSettings`), saved in their receipts the same way.

**Where settings persist** (question Q10, recommended answer): each saved
profile is a content-addressed record, facet `cleromancy.chart-settings/v1`,
node `cleromancy://chart-settings/<digest>`, in the divination mere through
the resident. Built-in presets are compiled constants and are never stored.
The profile offered for a new reading is the most recently saved profile, or
the built-in "Modern western" preset when none is saved. A receipt always
holds a full copy, so deleting or editing a profile cannot change a reading.

**Which surface edits them:** the chart surface. A "Chart settings" panel
(`src/ui/view/chart/settings.rs`) sits above "Personal natal readings"
(`src/ui/view/chart/natal/region.rs:8`). It lists presets and saved profiles,
edits one, and saves it as a new profile. The new-reading form shows the
active profile and lets the person change any field for that one reading
before sealing. State for the panel lives in a new
`src/ui/chart_settings_state.rs`; the existing natal form fields
(`src/ui/state.rs:107-126`) move to a new `src/ui/natal_state.rs` first, as a
mechanical split, so `state.rs` drops well under the ceiling.

**Presets.** Each is a full `ChartSettings` constant. Their contents are
astrological choices and Mark edits them freely. Proposed starting set:

| Preset | Zodiac | Houses | Points | Aspects |
| --- | --- | --- | --- | --- |
| First edition match | tropical | none | ten bodies | five majors, orbs 8/8/6/6/4, aspect-only orbs |
| Modern western | tropical | Placidus, polar fallback refuse | ten bodies, true node, mean Lilith, Chiron, Part of Fortune by sect, angles | majors plus semisextile, semisquare, sesquiquadrate, quincunx, quintile, biquintile; luminary widening |
| Traditional | tropical | Whole Sign | Sun to Saturn, mean node, Part of Fortune by sect, angles | majors only, moiety orbs |
| Sidereal Lahiri | sidereal, Lahiri | Whole Sign | Sun to Saturn, mean node | majors only |

## 3. Phases

Dependency order:

```text
P0 -> P1 -> P2 -> P3
              P2 -> P4 -> P5
              P2 -> P6
              P2 -> P7
              P4, P6, P7 -> P8 -> P9
              P1, P8 -> P10 -> P11 -> P12 -> P13
              P2 -> P14
              all -> P15
```

Every phase ends with the R1 fixture tests passing, the line ceiling check
passing, and `AUDIT.md`, `PROVENANCE.md` and this plan's Findings and Progress
updated for what landed.

### P0. Replay guard

Goal: R1 is enforced by tests before any source changes.

1. Capture frozen fixtures for edition shapes the current fixtures miss.
   Current coverage (`tests/fixtures/natal/`): one base v1 reading, three v1
   house receipts, six supplement readings (two with aspects, Placidus, Equal,
   one observed Earth orientation), all at 2000-01-01T12:00Z. Missing and to
   add as `tests/fixtures/natal/edition-shapes-v1.json`, generated from the
   tree as it stands before any change in this plan:
   - `Unavailable` outcome for unknown time and for approximate time, each
     with `houses`, `supplement` and `aspects` receipts in their
     `Unavailable` forms;
   - no-timezone `Unavailable`;
   - fold resolved `Earlier` and `Later` (a real autumn fold);
   - instants at both range edges (1972-01-01 and 2098-12-31 UTC);
   - Whole Sign through the supplement; polar Placidus `Unavailable`;
     missing-place houses `Unavailable`;
   - custom aspect rules with a zero orb and with a 180-degree orb.
2. Add `tests/natal_replay.rs`: one test per existing edition (base v1,
   houses v1, supplement v1, aspects v1) that loads every fixture, calls
   `validate()`, and asserts byte-equal reserialization. Register it in
   `core/Cargo.toml` beside the `natal` test.
3. Add a Turquet bit-equality snapshot: `crates/turquet/tests/apparent_bits.rs`
   stores `f64::to_bits` of longitude, latitude and distance for all ten
   bodies at 64 epochs across 1885 to 2099, and of every house cusp for the
   three existing systems at the existing Swiss case list. Later refactors of
   `apparent.rs` or `houses.rs` must leave it unchanged.
4. Zone-database drift (question Q8). `src/natal.rs:202` writes
   `chrono_tz::IANA_TZDB_VERSION` into the outcome and `validate()` compares
   the whole outcome. `Cargo.lock` is untracked, and the manifest requirement
   is `chrono-tz = "0.10.4"`, so a fresh resolve to a release with a newer
   tzdb would fail every saved v1 reading. Apply Mark's answer to Q8 here.
5. `AUDIT.md` has no rows for `houses` or `motion` (the audit is dated
   2026-08-26; houses landed 2026-10-17). Add them from the existing evidence
   so later rows have a place to go.

Done when: `natal_replay` passes with the new fixtures on the unchanged
tree; the bit snapshot is committed; the Q8 answer is applied and tested with
a simulated different tzdb label; `AUDIT.md` lists `houses` and `motion`.

Blocked by: Q8 for step 4 only.

### P1. Turquet groundwork

Goal: the shared engine pieces every later phase uses.

Blocked by: Q5 (version), Q9 (delta-T model).

**Version.** Apply Q5. Under the recommended answer Turquet becomes 0.18.0,
the three path pins (`Cargo.toml:96`, `core/Cargo.toml:53`,
`crates/cleromancy-sky/Cargo.toml:14`) follow, and the `turquet-017` alias is
renamed `turquet` in the six source files that use it. Existing supplier
strings in v1 code stay as written: they are frozen wire text.

**`timescale.rs`.** Today `JulianDate::<TerrestrialTime>::from_epoch`
(`crates/turquet/src/foundation.rs:97`) goes through hifitime, which applies
only IERS-announced leap seconds when converting UTC
(`hifitime-4.3.2/src/epoch/mod.rs:225-230`). Before 1972-01-01 that gives
TT = UTC + 32.184 s. The true TT minus UT was about 42.2 s in 1971, 29 s in
1950, 21 s in 1920, -3 s in 1900 and -6 s in 1885. The error reaches about
38 s, which moves the Moon by about 0.006 degrees.

Illustrative:

```rust
pub const UTC_LEAP_SECOND_SCALE: Model = Model::new("UTC with IERS leap seconds via hifitime", "1");
pub const UNIVERSAL_TIME_DELTA_T: Model = Model::new("civil universal time plus modelled delta-T", "1");

pub struct Scales {
    tt: JulianDate<TerrestrialTime>,
    ut1: JulianDate<UniversalTime1>,
    tt_minus_ut: TimeOffset,
    model: Model,          // one of the two above
    ut1_basis: Ut1Basis,   // TakenAsUtc | Observed(TimeOffset) | CivilUniversalTime
}

/// `unix_milliseconds` counts 86,400-second days from 1970-01-01, the same
/// label arithmetic chrono uses.
pub fn scales_at(unix_milliseconds: i64, observed_dut1: Option<TimeOffset>)
    -> Result<Scales, ScaleError>;
```

Rule: at or after 1972-01-01T00:00:00 the label is UTC; TT comes from the
leap-second table exactly as today, and UT1 is UTC plus the observed offset
or zero. Before it, the label is civil universal time (GMT); UT1 is taken as
that label, TT is UT1 plus delta-T from the Q9 model evaluated at a
continuous decimal year, and an observed offset is refused. The inherited
`time::delta_t` (`crates/turquet/src/time.rs:428`) takes a whole month and
steps at month boundaries; the new function evaluates the same published
polynomials at a fractional year and lives in `timescale.rs`, leaving the
`compat` function untouched.

Invariants: `scales_at` equals the current path bit for bit for every
instant at or after 1972 (test against `from_epoch` and `from_utc_epoch`);
the seam at 1972-01-01 jumps TT by less than one second; the function refuses
instants whose TT falls outside 1885-01-01 to 2099-12-31.

**`longitude.rs`.** `GeocentricPositionProvider::position` takes an
`ApparentBody` (`crates/turquet/src/provider.rs:41`), so nodes, minor bodies,
stars and fixed targets cannot enter the existing searches. Illustrative:

```rust
pub trait LongitudeSource {
    type Error;
    fn model(&self) -> Model;
    /// Apparent longitude on the true ecliptic and equinox of date.
    fn longitude(&self, epoch: JulianDate<TerrestrialTime>) -> Result<Longitude, Self::Error>;
}
pub struct BodyLongitude<'a, P: 'a> { provider: &'a P, body: ApparentBody }
pub struct FixedLongitude(Longitude);            // a tropical degree
pub struct StarFixedLongitude { /* tropical longitude at a reference epoch;
    advances by accumulated general precession, see P7 */ }
```

Later phases add sources for lunar points and minor bodies.

**`events/longitude_crossing.rs`.** The new primitive. Illustrative:

```rust
pub fn longitude_crossings<S, T>(source: &S, target: &T, offset: Angle, window: SearchWindow)
    -> Result<Vec<LongitudeCrossing>, CrossingError<S::Error, T::Error>>;
pub fn longitude_closest_approaches<S, T>(source: &S, target: &T, offset: Angle,
    search: ApproachSearch) -> Result<Vec<LongitudeApproach>, CrossingError<S::Error, T::Error>>;
```

`longitude_crossings` finds roots of
`g(t) = signed(lambda_S(t) - lambda_T(t) - offset)`. It samples at the
window step, unwraps continuously as the conjunction search does
(`events.rs:3338-3345`), brackets with `crossed_conjunction`
(`events.rs:3860`) and bisects to the window tolerance, reusing
`signed_angle` and `unwrap_near` (`events.rs:3889-3895`). Each
`LongitudeCrossing` holds an `EventInterval`, the direction of `g` through
zero (`Increasing` or `Decreasing`), the source longitude at the midpoint and
both models. `longitude_closest_approaches` finds sign changes of the central
difference of `g` (the relative station) and reports the signed remaining
angle there. Together they cover exact passes and passes that turn back
before becoming exact.

Limits, stated in rustdoc as the existing searches state theirs: the step
ceiling is `MAX_EVENT_STEP_DAYS`; a tangent root with no sign change is not a
crossing and is found only as a closest approach; an empty result means no
sampled bracket.

**events.rs does not grow.** In the same commit, move the inline test module
(`events.rs:4217-4304`, 88 lines) to `events/altitude_crossing_tests.rs` as
`#[cfg(test)] mod altitude_crossing_tests;`, then add the `mod` and `pub use`
lines for the new child. Net change is negative. `SearchWindow`,
`SearchWindowError`, `AltitudeCrossingSearch` and module visibility are
unchanged, as the ceiling exception requires.

**`equatorial.rs`.** `declination_and_right_ascension(direction, tt)` applies
`orientation::true_ecliptic_to_true_equator` and returns typed angles with
the orientation model. Consumer: declinations in P2, parallels in P8.

Verification:

| Calculation | Authority | Range | Gate |
| --- | --- | --- | --- |
| delta-T model | published observed table (Data item 4) | 1885 to 1972, yearly | measured worst, expected under 1 s after 1900 and under 3 s before |
| post-1972 path | existing `from_epoch` | 1972 to 2098 | bit equality |
| longitude crossing | committed Horizons fixture (Data item 6): hourly apparent Sun and Moon longitudes around one solar and one lunar return target | 2 cases | midpoint within 2 s of the fixture root for the Moon, 30 s for the Sun |
| crossing through both providers | `verify_events` binary gains the crossing family (maintainer tooling, kernel supplied by Mark) | landed cohort | recorded in the receipt file |
| declination | SOFA `eceq06` round trip through sofars | 16 directions | 1e-12 rad |

Done when: the tests above pass; `apparent_bits` is unchanged; `events.rs`
is shorter than 4,304 lines; `AUDIT.md` has rows for `timescale`,
`longitude`, the crossing search and `equatorial`.

### P2. Civil time, settings and the v2 natal record

Goal: a v2 natal reading for a known birth time, tropical, ten bodies, across
1885 to 2098, with a recorded civil time basis.

Blocked by: Q6, Q7, Q10. Consumes P1.

**`civil_time.rs`.** Illustrative:

```rust
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum CivilTimeBasis {
    /// Resolve `BirthFacts.timezone` through the zone database.
    ZoneDatabase { accept_pre_1970_history: bool },
    /// The person supplies the offset in force at the birth.
    ExplicitOffset { offset_seconds: i32, source: OffsetSource, note: String },
    /// Offset is birthplace longitude times 240 s per degree.
    LocalMeanTime,
}
pub enum OffsetSource { BirthRecord, HistoricalAtlas, StatedByPerson, Other }

pub struct ResolvedInstant {
    pub utc: String,
    pub unix_milliseconds: i64,
    pub offset_seconds: i32,
    pub calendar: String,           // "proleptic Gregorian, as recorded"
    pub provenance: OffsetProvenance,
}
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum OffsetProvenance {
    ZoneDatabase { zone: String, tzdb: String, era: ZoneEra, fold: FoldChoice },
    Explicit { source: OffsetSource, note: String },
    LocalMeanTime { longitude_microdegrees: i32 },
}
pub enum ZoneEra { From1970, Before1970, LocalMeanTimeRow }
```

Rules:

- `ZoneDatabase` uses chrono-tz exactly as v1 does (`src/natal.rs:188-196`):
  a gap is an error, a fold needs `Earlier` or `Later`.
- The zone database is "unsure" by a fixed rule: the local date is before
  1970-01-01, or the resolved row is the zone's local-mean-time row. Then the
  record is refused unless `accept_pre_1970_history` is true, and the form
  offers the two other bases beside it. tzdb merges zones that differ only
  before 1970, so the named zone may carry another city's history.
- `ExplicitOffset` accepts `-57_600..=57_600` seconds. `note` must be
  non-empty. The civil time is never checked against a zone.
- `LocalMeanTime` needs recorded birthplace longitude; the offset is
  `round(longitude_microdegrees * 240 / 1_000_000)` seconds.
- War time, double summer time and local ordinances are covered by
  `ExplicitOffset`. The form says so.
- `BirthFacts.date` is proleptic Gregorian
  (`dramatis/crates/dramatis/src/birth.rs:25-26`). Births recorded in the
  Julian calendar (Russia before 1918, Greece before 1923) must be converted
  by the person. The form says so and the receipt names the calendar.
- Supported range: the resolved instant's TT lies in 1885-01-01 to
  2098-12-31. The lower edge is the measured cohort and the Pluto series
  (`crates/turquet/src/apparent.rs:55`). Outside it the outcome is
  `Unavailable` with the reason.

Where the offset is stored is Q6. Under the recommended answer it lives in
the v2 reading as the `time_basis` input, and a small Cleromancy record
remembers the last basis used for a birth revision so the form can offer it.

Tzdb drift in v2: the receipt stores zone, tzdb label and offset. Validation
recomputes with the running tzdb. If the labels match, the offset must match.
If the labels differ and the offset still matches, the record validates and
keeps its stored label. If the offset differs under a different label,
validation fails with a reason that names both labels, and the reading shows
as "sealed under tzdb X; this build disagrees" rather than vanishing. This is
the v2 form of the Q8 answer.

**`chart.rs`.** `chart::exact(instant, place, settings, orientation)` builds
an `ExactChart`: `timescale::scales_at`, then `ApparentSky::at(tt)` for each
enabled body, declination from `equatorial`, speed from
`motion::analytical_longitude_motion` with its existing constants
(`crates/turquet/src/motion.rs:32-34`). A body whose series refuses the epoch
goes to `omitted` with the error text.

`TimeScaleReceipt` records `tt_minus_ut_milliseconds`, the scale model name,
`ut1_minus_utc_milliseconds` and a `ut1_basis` sentence. For 1972 onward the
sentence is the existing one (`src/natal_houses.rs:58`) or the observed
snapshot sentence (`src/natal_cap.rs:120-124`). Before 1972 it reads "UT1
taken as civil universal time; no leap-second UTC existed". An orientation
snapshot before 1972 is refused: `EopSeries` accepts only MJD from 1972
(`crates/turquet/src/eop.rs:69`).

**Storage.** `host/chart_records.rs` adds `insert_natal_v2` and
`natal_v2_readings` on the pattern of `src/host/natal.rs:42-67`, adds the new
facets to `DOMAIN_FACETS` (`src/host/domain.rs:19`, a fixed-size array), and
adds their enumeration to `validate_domain` (`src/host/domain.rs:103`). The
catalog (`src/consultation/mod.rs:44`) gains `natal_v2_readings` and
`chart_settings`. A new `ConsultationAction::CreateNatalV2` beside
`CreateNatal` (`src/ui/action.rs:37`) is handled in a new
`src/ui/resident/chart_operations.rs`, following
`src/ui/resident/operations.rs:236-296`.

**UI.** The natal form gains a "Civil time" group (basis, offset, source,
note, the pre-1970 acknowledgement) and shows the resolved instant, the
offset, where it came from and the time-scale sentence in the reading's
narration, as `region.rs:335` does for v1.

Edge cases to test: a fold with each choice; a gap; a pre-1970 date refused
then accepted; an explicit half-hour and a local-mean-time offset; a
longitude of exactly 180 and of -180; a birth at 1971-12-31T23:59:59 and at
1972-01-01T00:00:00 (the scale seam); 1885 and 2098 edges; a date before
1885; Pluto omitted at the series edge while nine bodies stand.

Done when:

- for every v1 fixture instant, the v2 chart's ten longitudes rounded to
  millidegrees equal the v1 chart's `longitude_millidegrees`;
- a 1930 reading with each of the three bases seals, reopens and validates,
  and a changed offset or note is refused;
- R1 fixtures still pass;
- the authority guest builds with the new facets and a new
  `tests/chart_authority_guest.rs` admits a v2 reading across two apps and
  refuses a tampered one;
- a headed capture at the ordinary window size shows the form and a sealed
  v2 reading.

### P3. Unknown and approximate birth time

Goal: gap 2. Planets in signs without houses or ascendant, with every
sign change inside the possible window flagged. No time is invented.

Consumes P1 (crossings), P2.

`chart/window.rs`, illustrative:

```rust
pub struct WindowChart {
    pub window: TimeWindow,
    pub scales_at_start: TimeScaleReceipt,
    pub zodiac: ZodiacReceipt,
    pub points: Vec<WindowedPoint>,
    pub omitted: Vec<OmittedPoint>,
    pub unavailable: Vec<String>,   // "houses", "ascendant", "midheaven", "part_of_fortune"
}
pub struct TimeWindow {
    pub start: ResolvedInstant,
    pub end: ResolvedInstant,       // exclusive
    pub basis: WindowBasis,
}
pub enum WindowBasis {
    CivilDay,                              // unknown time, zone or offset known
    CivilDayAnyZone,                       // unknown time, no zone or offset
    Approximate { uncertainty_seconds: u32 },
}
pub struct WindowedPoint {
    pub id: String,
    pub at_start: PointPosition,
    pub at_end: PointPosition,
    pub sign_changes: Vec<SignChange>,     // empty when the sign is certain
    pub station_inside: bool,
}
pub struct SignChange { pub from: ZodiacSign, pub to: ZodiacSign,
    pub earliest_unix_milliseconds: i64, pub latest_unix_milliseconds: i64 }
```

Rules:

- Unknown time with a basis: the window runs from the first instant of the
  civil date to the first instant of the next civil date. If local midnight
  falls in a gap, the start is the first valid instant after it. If midnight
  falls in a fold, the start is the earlier occurrence. The window may be 23,
  24 or 25 hours long. A civil date that does not exist at all in the zone
  (Samoa, 2011-12-30) gives `Unavailable`.
- Unknown time with no zone and no offset: the window spans the date at
  every offset from UTC+14 to UTC-12, 50 hours, marked `CivilDayAnyZone`.
- Approximate time: the window is the stated time minus and plus
  `uncertainty_seconds` (Dramatis allows up to 86,400), resolved through the
  same basis. Both ends must resolve; a gap or unresolved fold at an end is
  an error with the same wording as P2.
- Sign changes come from `longitude_crossings` against each sign boundary
  (30-degree multiples, shifted by the ayanamsa after P7), with a step of
  one hour and a tolerance of one second. A retrograde body crossing
  backward is reported with `from` and `to` in time order.
  `station_inside` comes from `ecliptic_longitude_stations` over the window.
- Aspects over a window (computed in P8): each aspect is evaluated at hourly
  samples; it is reported as holding for the whole window or for part of it,
  with the smallest and largest deviation seen.
- `ApproximateTimePolicy` is a setting: `WindowOnly` (the default in every
  preset), or `StatedTimeWithWindow`, which also returns an `ExactChart` at
  the stated time marked `approximate` with the uncertainty, plus the
  ascendant and midheaven at both window ends. The person chooses; the
  receipt records the choice.
- v1 keeps returning `Unavailable` for these inputs (R1, and
  `tests/natal.rs:44-62` keeps passing unchanged).

Done when: an unknown-time reading for a date on which the Moon changes sign
reports the change with a bounded interval and no houses; a date on which it
does not reports one certain sign; a DST-change date gives a 23-hour and a
25-hour window; the no-zone case gives a 50-hour window; an approximate time
of plus or minus two hours works under both policies; the Moon sign-change
interval agrees with the crossing search run directly; a headed capture shows
the flagged Moon.

### P4. Lunar nodes, Black Moon Lilith, Part of Fortune, angles as points

Goal: the non-body points of gap 3. Consumes P2.

**Turquet `lunar_points.rs`.** Illustrative:

```rust
pub enum NodeModel { Mean, Osculating }
pub enum ApogeeModel { Mean, Osculating }
pub enum ApogeeLongitude { AlongOrbit, ProjectedOnEcliptic }

pub fn ascending_node(model: NodeModel, tt: JulianDate<TerrestrialTime>)
    -> Result<Modelled<Direction<TrueEclipticEquinoxOfDate>>, LunarPointError>;
pub fn apogee(model: ApogeeModel, longitude: ApogeeLongitude, tt: JulianDate<TerrestrialTime>)
    -> Result<Modelled<Direction<TrueEclipticEquinoxOfDate>>, LunarPointError>;
```

- Mean node: the Meeus chapter 47 polynomial already at
  `crates/turquet/src/lunar.rs:311`, which is referred to the mean equinox of
  date, plus nutation in longitude from `orientation::nutation` so it sits on
  the true equinox like every other chart longitude. Latitude is zero.
- Mean apogee (mean Lilith): the mean perigee polynomial at `lunar.rs:358`
  plus 180 degrees, plus nutation. That value is measured along the ecliptic
  to the node and then along the orbit (`AlongOrbit`). `ProjectedOnEcliptic`
  projects the orbital direction onto the ecliptic using the mean
  inclination; the two differ by up to about 0.11 degrees. Both are offered
  because published tables differ on this point.
- Osculating node and apogee: from the Moon's geocentric state. Position is
  the provider's apparent Moon. Velocity is a central difference over plus
  and minus 0.01 day, with both samples first rotated into the frame of the
  central epoch through GCRS so frame motion does not enter the velocity.
  The node is `z cross h` with `h = r cross v`; the apogee is opposite the
  eccentricity vector, using Earth plus Moon gravitational parameter from the
  IAU 2015 nominal values.
- The inherited `true_ascend_node` (`lunar.rs:335`) is a five-term series
  and does not wrap its result into 0 to 2 pi. It is not used and stays in
  `compat` as it is.
- South nodes are the node plus 180 degrees, derived in Cleromancy.
- Range: 1885 to 2099, the Moon's measured range.

**Cleromancy `chart/points.rs`.**

- `PointSettings` has `node: Off | Mean | True | Both`,
  `lilith: Off | Mean | Osculating | Both`, `mean_lilith_longitude`,
  `south_nodes: bool`, `fortune: Off | BySect | DayFormulaAlways`,
  `angles_as_points: bool`.
- Part of Fortune needs an ascendant. By sect: day is
  `ascendant + moon - sun`, night is `ascendant + sun - moon`, all mod 360 in
  integer microdegrees. The chart is a day chart when
  `(ascendant - sun) mod 360` is in `[0, 180)`. The Sun's ecliptic latitude
  is under an arcsecond, so this longitude test is the horizon test. The
  receipt records `sect` and which formula ran. With no ascendant the point
  is in `omitted`.
- Angles: when houses are `Calculated` and `angles_as_points` is on,
  `ascendant`, `midheaven`, `descendant` and `imum_coeli` enter `points` with
  `speed: None`. They then take part in aspects (P8) and transits (P10).
- Speeds for nodes and Lilith use the same central difference as the bodies.

Verification:

| Calculation | Authority | Gate |
| --- | --- | --- |
| mean node | Meeus example 47.a; IERS 2003 `faom03` through sofars at 64 epochs | 0.001 degrees |
| mean apogee | Meeus example 47.a perigee value; Swiss reference numbers (Data item 5) | 0.002 degrees along orbit; projected form against Swiss mean apogee |
| osculating node and apogee | JPL Horizons Moon state vectors and osculating elements, geocentric (Data item 3), reduced by a test-side script to the true ecliptic of date | measured; node expected under 0.02 degrees, apogee under 0.2; if either exceeds 0.05 and 0.5 the phase returns to Mark |
| Part of Fortune, sect | hand-worked cases on both sides of sunrise and sunset, both hemispheres, one polar | exact integers |

Done when: the gates are met and recorded with measured worst values; a v2
reading with every point option on seals and replays; turning an option off
removes its points and changes the digest; headed capture.

### P5. Chiron and other minor bodies

Goal: the rest of gap 3. Blocked by Q2. Consumes P1, P2.

`asteroid.rs` computes only diameters (57 lines). Nothing in the tree
computes a minor-body position.

Common pipeline whichever way Q2 goes: a heliocentric J2000 ecliptic vector
for the body at a TT epoch, then the same stages the ten bodies get:
precession to the mean ecliptic of date, light-time, solar deflection, annual
aberration, nutation. `apparent.rs` already does this for Pluto from a J2000
series (`pluto_rect_of_date`). The stages are private to `apparent.rs`.
Expose them through one crate-private function that takes a heliocentric
source closure, only if the ten existing bodies keep their exact operation
order; the P0 bit snapshot is the proof. If bit equality cannot be kept,
duplicate the stage calls in `minor_body.rs` and leave `apparent.rs` alone.

Illustrative:

```rust
pub struct MinorBody { designation: &'static str, name: &'static str, /* source */ }
pub const CHIRON: MinorBody = /* 2060 */;
pub fn apparent_position(body: &MinorBody, tt: JulianDate<TerrestrialTime>)
    -> Result<Modelled<State<TrueEclipticEquinoxOfDate>>, MinorBodyError>;
pub struct MinorBodyLongitude<'a>(&'a MinorBody);   // implements LongitudeSource
```

The three ways to get the heliocentric vector are laid out in Q2. Whichever
is chosen, the supported range is 1885 to 2099 and an epoch outside it is a
typed error.

Which bodies ship is part of Q2. Chiron is required. Ceres, Pallas, Juno and
Vesta use the same code.

Verification: JPL Horizons apparent geocentric ecliptic longitude, latitude
and range (quantities 31 and 20) for each shipped body at the cohort's
149-day step across 1885 to 2099 (Data item 1). Gate: measured worst, with a
ceiling of 0.005 degrees for a fitted table and 0.02 degrees for integration.
The fit or integration is also checked directly against heliocentric vectors
at epochs not used to build it.

Done when: the cohort gate is met and recorded; `chiron` appears in a v2
reading with speed, declination and house; `PROVENANCE.md` and
`THIRD_PARTY_LICENSES.md` record the source, solution identifier, date
fetched and licence; headed capture.

### P6. House systems and polar fallback

Goal: gap 7. Consumes P2.

Turquet's `HouseSystem` (`crates/turquet/src/houses.rs:29`) gains Porphyry,
Koch, Regiomontanus, Campanus, Alcabitius, Morinus, Topocentric and Meridian.
The three existing systems keep their code path and their `Model` values;
`geometry` (`houses.rs:154`) dispatches the new systems to the new child
modules before its existing branches. `HouseError` gains `KochUnavailable`
and `UnorderedCusps`.

All systems take the same inputs as today: local apparent sidereal angle
`theta`, true obliquity `epsilon`, geodetic latitude `phi`. They are
derived from their geometric definitions, in vectors, in the local true
equatorial frame. Sources for the definitions: Holden, *The Elements of House
Division* (1977); Munkasey, *An Astrological House Formulary*. Swiss
Ephemeris is used for reference numbers only.

`houses/great_circle.rs`: a helper finds where the ecliptic meets a plane
with a given normal and picks the root on a stated side.

- **Regiomontanus.** House circles pass through the north and south points
  of the horizon and through equator points at right ascension
  `theta + 30 k` degrees. Normal: north point cross equator point.
- **Campanus.** Same axis; circles pass through prime-vertical points at
  `30 k` degrees from the zenith.
- **Meridian.** Circles are hour circles at right ascension `theta + 30 k`.
  Cusp longitude is `atan2(sin a, cos a cos epsilon)`. Cusp 1 is the
  equatorial ascendant, not the ascendant; the returned `ascendant()` is
  still the horizon ascendant, and the docs say so.
- **Morinus.** Equator points at `theta + 30 k` projected along circles
  through the ecliptic poles: `atan2(sin a cos epsilon, cos a)`.

`houses/pole.rs`: systems built on "the ascendant for sidereal angle x at
pole height f", which is the existing rising-root solution
(`houses.rs:176-188`) called with other arguments.

- **Topocentric.** Cusps 11, 12, 2, 3 use `x = theta - 90 + 30 k` degrees
  for `k = 1, 2, 4, 5` and `tan f = (k / 3) tan phi` for `k = 1, 2`,
  mirrored for `k = 4, 5`.
- **Koch.** With the midheaven's declination `d` and
  `SA = 90 + asin(tan phi tan d)` degrees, cusps 11, 12, 1, 2, 3 are the
  ascendants at `theta + j SA / 3` for `j = -2, -1, 0, 1, 2`.
- **Alcabitius.** Trisect the right-ascension arc from the midheaven to the
  ascendant and from the ascendant to the lower meridian; cusps are the
  ecliptic longitudes with those right ascensions.
- **Porphyry.** Trisect the ecliptic arcs between the angles.

Opposite cusps are the computed six plus 180 degrees.

Polar behaviour, per system:

| System | Undefined when | Result |
| --- | --- | --- |
| Whole Sign, Equal, Porphyry | the ascendant is undefined (pole, or the ecliptic lies in the horizon) | `UndefinedAscendant`, as now |
| Placidus | `abs(phi) + epsilon >= 90` degrees | `PlacidusUnavailable`, as now (`houses.rs:155-162`) |
| Koch | `abs(tan phi tan d) >= 1` | `KochUnavailable` |
| Regiomontanus, Campanus, Topocentric, Alcabitius, Meridian, Morinus | never by formula; inside the polar circles the cusps can fall out of zodiacal order | `UnorderedCusps` when the Placidus ordering check (`houses.rs:283-285`) fails |

Turquet never flips the ascendant or midheaven to force order. Swiss
Ephemeris does, so its polar rows are compared only where both agree a result
exists.

**Cleromancy `chart/houses.rs`.** Illustrative:

```rust
pub struct HouseSettings { pub system: Option<HouseSystemChoice>, pub polar_fallback: PolarFallback }
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PolarFallback { Refuse, Use { system: HouseSystemChoice } }

pub struct HouseReceiptV2 {
    pub requested: Option<HouseSystemChoice>,
    pub used: Option<HouseSystemChoice>,
    pub fallback_applied: bool,
    pub fallback_reason: Option<String>,    // the engine's error text
    pub model: String,
    pub earth_rotation: String,
    pub outcome: HouseOutcome,              // reused shape, src/natal_houses.rs:35
}
```

The fallback system is the person's setting. It runs only after the
requested system returns an error, and the receipt then has
`fallback_applied: true` and the reason. `Refuse` is the default in every
preset. A fallback that itself fails gives `Unavailable` naming both errors.

In a sidereal chart (P7) quadrant cusps are computed tropically and shifted
by the ayanamsa; Whole Sign and Equal are derived from the shifted ascendant
so the first cusp sits on a sidereal sign boundary.

House membership stays longitude-only (`houses.rs:80-90`), stated in the
receipt.

Verification: Swiss reference cusps for each new system over the existing
Placidus case list (both hemispheres, all sidereal quadrants, solstices and
equinoxes, the equator, longitude wraps, near-polar and polar rows), produced
by extending the oracle script (Data item 5). Gate: 0.002 degrees, the
existing tolerance. Plus internal checks per system: cusp 10 equals the
midheaven and cusp 1 the ascendant where the definition says so; cusps
strictly ordered; `house_of` consistent at each cusp, as the Placidus test
does (`crates/turquet/tests/houses.rs:18-71`).

Done when: all eight systems meet the gate; every polar row either matches
or returns the documented error; a v2 reading at 70 degrees north with
Placidus requested shows `Unavailable` under `Refuse` and Whole Sign with
`fallback_applied` under a chosen fallback; the P0 house bit snapshot is
unchanged; headed capture of the house choice and a fallback notice.

### P7. Sidereal zodiac and ayanamsas

Goal: gap 6. Blocked by Q4. Consumes P2; uses P9's catalogue only for
star-anchored definitions if Q4 includes them.

**Turquet `ayanamsa.rs`.** A definition is data the caller supplies; Turquet
evaluates it. Illustrative:

```rust
pub struct AyanamsaDefinition {
    pub reference_epoch: JulianDate<TerrestrialTime>,
    pub value_at_reference: Angle,   // mean ayanamsa at that epoch
}
pub const IAU2006_GENERAL_PRECESSION: Model = Model::new("IAU 2006 general precession in longitude", "1");
pub fn mean_ayanamsa(definition: &AyanamsaDefinition, tt: JulianDate<TerrestrialTime>) -> Modelled<Angle>;
```

`mean_ayanamsa` is the reference value plus the general precession in
longitude accumulated between the two epochs, from the IAU 2006 `p_A`
expression (Capitaine, Wallace and Chapront 2003) as computed by sofars
`p06e`. Range 1885 to 2099.

**Cleromancy `chart/zodiac.rs`.**

```rust
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Zodiac {
    Tropical,
    Sidereal { ayanamsa: AyanamsaChoice },
}
pub struct AyanamsaChoice {            // always stored in full
    pub id: String,                    // "lahiri", or "custom"
    pub label: String,
    pub reference_epoch_tt_jd: String, // decimal text, exact
    pub value_at_reference_microdegrees: u32,
    pub source: String,                // citation
}
pub struct ZodiacReceipt { pub zodiac: Zodiac, pub ayanamsa_microdegrees: Option<u32>,
    pub nutation_in_longitude_microdegrees: Option<i32>, pub model: String }
```

Sidereal longitude is the apparent tropical longitude, minus nutation in
longitude, minus the mean ayanamsa. That is the longitude from the mean
equinox of date reduced by a mean ayanamsa. The receipt stores both terms.
Not modelled, and stated in the method string: projection onto the ecliptic
of the reference epoch.

Named definitions are Cleromancy constants, each citing a primary source.
Commonly cited values, to be confirmed against the primary publication before
they are coded, never copied from Swiss Ephemeris: Lahiri 23 degrees 15
minutes 00.658 seconds at 1956-03-21 00:00 TT (Indian Astronomical
Ephemeris); Fagan-Bradley 24 degrees 02 minutes 31.36 seconds at 1950.0;
Raman and Krishnamurti from their own tables. A custom definition is always
available, so the person can enter any epoch and value.

Effects elsewhere: sign boundaries in P3 shift by the ayanamsa at each
sample; houses as in P6; aspects are unchanged because they are differences;
sidereal returns use `StarFixedLongitude` (P12).

Edge cases: a body within a microdegree of a sidereal sign boundary; the
0 and 360 wrap after subtraction; an ayanamsa choice whose reference epoch is
outside 1885 to 2099 (allowed; only the evaluation epoch is range-checked).

Verification: published values at each definition's own epoch (exact by
construction); the precession term against sofars `p06e` directly; Swiss
reference ayanamsa values at 16 epochs per shipped definition (Data item 5),
gate 0.001 degrees, with any larger difference traced to the precession model
and recorded.

Done when: each shipped ayanamsa meets the gate; a sidereal v2 reading
stores the definition, the value and the nutation term and replays; switching
zodiac changes signs and Whole Sign cusps but leaves every aspect unchanged;
headed capture.

### P8. Aspects

Goal: gap 4. Consumes P4, P6, P7.

v1 aspects are untouched: the flat one-degree nearest-kind rule
(`src/astrology.rs:415-442`) and the five-orb `AspectRules`
(`src/natal_aspects.rs:19-25`) keep their schemas and outputs.

`aspects_v2.rs`, illustrative:

```rust
pub struct AspectSettings {
    pub aspects: Vec<AspectRule>,        // sorted by angle
    pub combine: OrbCombine,
    pub bodies: Vec<BodyOrb>,            // sorted by point id; missing id means default
    pub default_body: BodyOrbValue,
    pub nearest_only: bool,
    pub parallels: ParallelSettings,
}
pub struct AspectRule { pub id: String, pub angle_microdegrees: u32,
    pub orb_microdegrees: u32, pub enabled: bool }
pub enum OrbCombine {
    /// allowed = aspect orb
    AspectOnly,
    /// allowed = aspect orb * max(widening of a, widening of b) / 1000
    AspectWidenedByBody,
    /// allowed = (orb of a + orb of b) / 2 * aspect scale / 1000
    Moiety,
}
pub struct BodyOrb { pub point: String, pub value: BodyOrbValue }
pub struct BodyOrbValue { pub orb_microdegrees: u32, pub widening_permille: u32 }
pub struct ParallelSettings { pub enabled: bool, pub orb_microdegrees: u32 }

pub struct AspectHit {
    pub first: String, pub second: String,     // lexical order
    pub aspect: String,
    pub exact_microdegrees: u32,
    pub separation_microdegrees: u32,          // 0..=180_000_000
    pub deviation_microdegrees: u32,
    pub allowed_microdegrees: u32,
    pub phase: AspectPhase,                    // Applying | Separating | Exact | Indeterminate
}
pub struct ParallelHit { pub first: String, pub second: String,
    pub kind: ParallelKind /* Parallel | Contraparallel */,
    pub deviation_microdegrees: u32 }
```

Rules:

- Built-in aspect ids and angles: conjunction 0, semisextile 30, decile 36,
  novile 40, semisquare 45, septile 360/7, sextile 60, quintile 72, binovile
  80, square 90, biseptile 720/7, tredecile 108, trine 120, sesquiquadrate
  135, biquintile 144, quincunx 150, triseptile 1080/7, opposition 180.
  Sevenths are rounded to the nearest microdegree. A person may add an
  aspect with any id and any angle in 0 to 180 degrees.
- All orb arithmetic is integer, with floor division, so it replays exactly.
  Orbs are at most 180 degrees. A hit is inclusive at the orb edge, as v1
  (`src/natal_aspects.rs:104`).
- With `nearest_only` off, a pair can hit several aspects and all are kept,
  ordered by pair then angle. With it on, the smallest deviation wins and
  ties go to the smaller angle, the v1 base rule.
- Phase: with signed longitude difference `D` and speeds `va`, `vb`, the
  separation changes at `sign(D) * (va - vb)`. The aspect is applying when
  the deviation is shrinking. A deviation of zero microdegrees is `Exact`.
  When the relative speed is under 1,000 microdegrees per day, or either
  point has no speed and the other is slower than that threshold, the phase
  is `Indeterminate`. Points without a speed (angles, Part of Fortune,
  stars) are treated as fixed, and the method string says so.
- Phase near the 0 and 180 ends: separation is folded to 0 to 180, so at a
  conjunction or opposition `sign(D)` flips as the pair passes exact. The
  rule uses the unfolded `D` on the side the pair is on, tested at both ends.
- Parallels: same sign of declination and `abs(d1 - d2)` within orb is a
  parallel; opposite signs and `abs(d1 + d2)` within orb is a
  contraparallel. Two bodies both within the orb of the equator can satisfy
  both; both are kept.
- Aspects never pair a point with its own derived partner: a node with its
  south node, the ascendant with the descendant, the midheaven with the imum
  coeli.
- For a `WindowChart` each hit carries `holds: Whole | Part` and the
  smallest and largest deviation over the hourly samples; phase is omitted.

`AspectReceiptV2` holds schema `cleromancy.aspects/v2`, method, the chart
digest, hits and parallels. Settings are already in the reading.

UI: the settings panel edits the aspect table (enable, angle for custom
rows, orb), the combine mode, per-body values and parallels. The reading
shows applying and separating beside each hit. The existing five orb inputs
(`src/ui/state.rs:126`) stay for v1 creation.

Verification: aspects are integer geometry on stored values, so the checks
are exhaustive unit tests: each built-in aspect at exact, at the inclusive
edge and one microdegree outside; the 0 and 360 wrap; each combine mode with
hand-computed allowed orbs; phase for direct and direct, direct and
retrograde, a stationary body, and a fixed point; parallels on both sides of
the equator. One cross-check against v1: with the "First edition match"
preset, v2 hits rounded to millidegrees equal `natal_aspects::derive` on the
same chart.

Done when: those tests pass; a reading with minor aspects, per-body orbs and
parallels seals and replays; a re-sealed record with an altered orb or phase
is refused by the authority guest; headed capture.

### P9. Fixed stars

Goal: gap 9. Blocked by Q3. Consumes P1, P8.

`star.rs` holds magnitude and proper-motion helpers only (215 lines, no
catalogue).

**Turquet `stars/catalogue.rs` and `stars.rs`.** The catalogue is a data
file read with `include_str!`, one row per star: catalogue number, proper
name, ICRS right ascension and declination with their epoch, proper motions,
parallax, magnitude. It is parsed once into a static slice. A data file is
not Rust source, so the line ceiling does not apply; its header records
source, version, date and licence.

`apparent_place(star, tt)` returns the star's direction on the true ecliptic
and equinox of date. It uses sofars `atci13` (space motion, parallax, light
deflection, aberration, precession and nutation), converts the CIRS right
ascension to the true equinox with the equation of the origins, then rotates
to the true ecliptic with the existing orientation module. `StarLongitude`
implements `LongitudeSource`.

**Cleromancy `chart/stars.rs`.** `StarSettings` has `enabled`, a list of star
ids (a named preset list of traditional stars plus any the person adds from
the catalogue), and an orb. `StarReceipt` holds each chosen star's position
(longitude in the chart's zodiac, latitude, declination) and `StarContact`
values: a chart point within the orb of a star in longitude, with the
deviation. Which stars matter is Cleromancy's choice; Turquet holds only the
catalogue.

Verification: the SOFA 2023-10-11 validation vector for `atci13` through the
wrapper; published apparent places for at least eight stars across the sky
at two epochs (Data item 8); Swiss reference longitudes for the same stars
as a second check. Gate: 0.001 degrees, measured and recorded.

Done when: the gate is met; a reading with stars on lists contacts and
replays; the catalogue's source, version, licence and attribution are in
`PROVENANCE.md` and `THIRD_PARTY_LICENSES.md`; the authority guest stays
under its 16 MiB cap with the catalogue included; headed capture.

### P10. Transits

Goal: first part of gap 5. Consumes P1, P8.

A transit record is its own facet, `cleromancy.transits/v1`, node
`cleromancy://transits/<id>`, with an edge to the natal reading. It names the
natal reading by id and digest and works with v1 or v2 natal readings. For a
v1 reading the natal points are the stored millidegree longitudes times
1,000.

Two forms, both in `timing/transits.rs`:

- **Snapshot.** Inputs: natal reference, an instant (resolved through
  `civil_time`, usually explicit UTC or a zone), optional place, settings.
  Facts: a `ChartReceipt` for the instant and cross-aspects from transiting
  points to natal points under the transit `AspectSettings`.
- **Search.** Inputs: natal reference, a window of at most a
  person-chosen length, `TransitSettings { transiting: Vec<String>,
  natal_points: Vec<String>, aspects: AspectSettings, step_seconds,
  tolerance_seconds }`. Facts: a list of `TransitEvent`.

```rust
pub struct TransitEvent {
    pub transiting: String, pub natal: String, pub aspect: String,
    pub kind: TransitEventKind,   // EntersOrb | Exact | LeavesOrb | ClosestApproach
    pub earliest_unix_milliseconds: i64, pub latest_unix_milliseconds: i64,
    pub motion: MotionClass,
    pub remaining_microdegrees: Option<u32>,   // for ClosestApproach
}
```

Algorithm: for each transiting source and natal point, the targets are the
natal longitude plus and minus each enabled aspect angle. `Exact` events are
`longitude_crossings` to a target. `EntersOrb` and `LeavesOrb` are crossings
of the target plus and minus the allowed orb, classified by direction.
`ClosestApproach` comes from `longitude_closest_approaches` when the body
turns inside the orb without reaching exact. A retrograde loop gives up to
three `Exact` events for one aspect; each is reported. An orb period already
open at the window start is reported with `EntersOrb` absent and a flag.
Natal targets are fixed tropical degrees; with a sidereal natal chart and the
setting `precession_corrected`, they are `StarFixedLongitude` instead.

Sampling: each transiting body's longitude is sampled once per step and
reused for every target, so cost grows with bodies times days. The Moon is a
valid transiting body and can be left out in settings.

Edge cases: a target at 0 degrees (wrap); a station exactly on a target
(tangent: reported as `ClosestApproach` with zero remaining, never as a
crossing); a window that crosses 1972 (two scale models, each event carries
its own); a window end beyond 2098 (refused); Pluto leaving its series range
inside the window (the search for Pluto stops with a recorded reason and the
other bodies continue).

Verification: the P1 crossing gates cover the root finding. Added here: the
2024 Mercury retrograde, three passes over one fixed degree, against the
committed hourly Horizons station fixture extended by a week on each side
(Data item 6); gate 60 s per pass. Planetary returns (Saturn to its natal
place) fall out of the same search and get one test.

Done when: the triple pass is found with each pass inside the gate; snapshot
and search records seal, replay and survive the authority guest; headed
capture of a transit list.

### P11. Secondary progressions and solar arc

Goal: second part of gap 5. Consumes P10.

Facet `cleromancy.progressions/v1`, in `timing/progressions.rs`.

```rust
pub struct ProgressionSettings {
    pub method: ProgressionMethod,     // SecondaryDayForYear | SolarArc
    pub year: YearLength,              // Tropical | Julian
    pub angles: ProgressedAngles,      // SolarArcInLongitude | NaibodInRightAscension | None
    pub solar_arc: SolarArcKind,       // TrueSun | NaibodMean  (SolarArc method only)
    pub aspects: AspectSettings,
}
```

- **Secondary.** Age is the elapsed time from birth to the target instant
  divided by the year length (365.24219 or 365.25 days). The progressed TT is
  birth TT plus that many days. Facts: a `ChartReceipt` at the progressed TT
  without houses, then progressed angles by the chosen method: the natal
  midheaven advanced by the progressed Sun's arc in longitude with the
  ascendant derived from it at the birth latitude, or the natal sidereal
  angle advanced at the Naibod rate in right ascension, or none.
- **Solar arc.** Every natal point and angle is advanced by one arc: the
  progressed Sun's longitude minus the natal Sun's, or the Naibod mean rate
  times age.
- Cross-aspects: progressed or directed points to natal points, and
  progressed to progressed, through the P8 engine. For directed charts every
  point moves at the same rate, so phase is taken from the arc's direction.
- **Stations.** A progressed body can station between birth and the
  progressed date. `ecliptic_longitude_stations` runs over birth TT to
  progressed TT (at most about 115 days), and each station is reported with
  its progressed TT and the real date it maps to. Motion class at the
  progressed date uses the standard speed.
- A natal reading with an unknown time cannot be progressed to a date
  better than its window; the outcome is `Unavailable` unless the reading is
  `Exact`. Approximate readings under `StatedTimeWithWindow` are allowed and
  marked.
- Range: the progressed TT is always within about 115 days of birth, so the
  natal range governs.

Verification: progressed positions are `ChartReceipt` values at another
instant, already covered. Tests: the age arithmetic at exact birthdays under
both year lengths; a birth shortly before a Mercury station shows the
station at the right age; angle methods against hand-worked cases; solar arc
of exactly zero at birth.

Done when: those pass; records seal, replay and pass the authority guest;
headed capture.

### P12. Solar and lunar returns

Goal: third part of gap 5. Consumes P10.

Facet `cleromancy.return/v1`, in `timing/returns.rs`.

```rust
pub struct ReturnSettings {
    pub body: ReturnBody,              // Sun | Moon
    pub target: ReturnTarget,          // TropicalDegree | StarFixed (precession corrected)
    pub search: ReturnSearch,          // NextAfter | Nearest | PreviousBefore, with a date
    pub place: ReturnPlace,            // Natal | Other { label, latitude, longitude }
    pub tolerance_seconds: u32,        // default 1
    pub chart: ChartSettings,
}
```

Algorithm: the target longitude is the natal body's longitude recomputed at
full precision from the natal instant, never the rounded stored value.
`longitude_crossings` runs from the search date over a window of 370 days
for the Sun or 29 days for the Moon, step 6 hours for the Sun and 1 hour for
the Moon. Only crossings with increasing direction count. The return instant
is the interval midpoint. Then a full `ChartReceipt` with houses is computed
at that instant for the chosen place.

The receipt states the timing uncertainty honestly: the search interval
width, and the time equivalent of the position model's disclosed accuracy at
the body's speed (about 86 s per millidegree for the Sun), with the note that
the ascendant of a solar return moves about a degree per four minutes.

Edge cases: a natal Sun at 359.9999 degrees (wrap); a birth on 29 February;
a return window crossing 1972 or ending past 2098; a polar return place
(houses follow P6 and its fallback); an unknown-time natal reading (the
Moon's longitude is a range, so a lunar return is `Unavailable`; a solar
return is given as an interval of about a day and no chart).

Verification: the P1 fixture cases are a solar and a lunar return. Added: a
sidereal solar return differs from the tropical one by the precession
accumulated since birth, checked against the Sun's speed.

Done when: both gates are met; a return record with its chart seals,
replays and passes the authority guest; headed capture.

### P13. Synastry and composite

Goal: the rest of gap 5. Consumes P8, P12.

Facets `cleromancy.synastry/v1` and `cleromancy.composite/v1`, in
`timing/synastry.rs` and `timing/composite.rs`. Each names two natal
readings by id and digest and has edges to both. The two readings may belong
to different subjects of the same persona; the persona scope check of
`src/natal.rs:147-151` applies to each.

- **Synastry.** Cross-aspects from every point of A to every point of B
  under one `AspectSettings`, with parallels, and house overlays both ways
  where the other chart has houses. A point from a `WindowChart` takes part
  with its range and its hits are marked `Part` or `Whole` as in P8.
- **Midpoint composite.** `CompositeSettings { method, angles }`. Each
  composite point is the midpoint of the pair on the shorter arc. When the
  pair is exactly 180 degrees apart in microdegrees, the midpoint is the
  first chart's longitude plus 90 degrees, and the receipt flags the point.
  Angles: midpoints of the two midheavens and ascendants, or the midpoint
  midheaven with the ascendant derived at a stated latitude (first chart,
  second chart or their mean). If the derived or midpoint ascendant falls
  nearer the composite descendant than expected, it is kept as computed and
  flagged; nothing is flipped. Then aspects within the composite.
- **Davison.** The midpoint in time of the two birth instants and the
  great-circle midpoint of the two places, computed by normalising the mean
  of the two unit vectors. Antipodal places give `Unavailable`. Places on
  either side of the date line work because the mean is taken in vectors,
  never in longitudes. Then an ordinary `ChartReceipt` at that instant and
  place.
- Both readings must be `Exact` for a composite or Davison chart.

Verification: integer midpoint and wrap tests (pairs straddling 0 degrees,
pairs at exactly 180); great-circle midpoints for three place pairs including
one across the date line; cross-aspect symmetry (A to B equals B to A with
names swapped).

Done when: those pass; all three record kinds seal, replay and pass the
authority guest; headed capture.

### P14. Place lookup

Goal: gap 8. Blocked by Q1. Consumes P2 for the form only.

No geographic gazetteer exists in the stack. The person types a zone,
latitude and longitude (`src/ui/state.rs:116-119`).

Under the recommended answer to Q1 this is a new crate, `crates/place-lookup`,
standalone workspace, licence MIT OR Apache-2.0 for code with the data under
its own licence, and no dependency on Cleromancy, Mere or Dramatis, so it can
move to a stack repository later without change.

Illustrative:

```rust
pub struct Place {
    pub source_id: u32,            // GeoNames id
    pub name: String,
    pub region: String,            // first-level division name
    pub country_code: [u8; 2],
    pub latitude_microdegrees: i32,
    pub longitude_microdegrees: i32,
    pub population: u32,
    pub zone: String,              // IANA id as given by the source
}
pub struct PlaceIndex { /* ... */ }
impl PlaceIndex {
    pub fn embedded() -> &'static PlaceIndex;
    pub fn search(&self, query: &str, limit: usize) -> Vec<&Place>;
    pub fn data_version(&self) -> &str;   // source and dump date
}
```

- Build: a maintainer tool in the crate reads the approved source files and
  writes one compact binary: Postcard behind a version header, per
  `mere/design_docs/2026-10-06_data_formats_brief.md`. The binary is
  committed and loaded with `include_bytes!`. The tool and its input paths
  are recorded so the file can be regenerated.
- Search: case-folded, diacritic-folded prefix and token match over name,
  ASCII name and alternate names, ranked by exact match, then prefix, then
  population. Ties keep source order. Results show name, region and country
  so same-named towns are distinguishable.
- Use: the birth form gains a search field. Choosing a result fills place
  label, latitude, longitude, the precision text ("city centre from
  GeoNames <id>, dump <date>") and the zone. The person can edit every
  field afterward. The filled values are saved through the existing
  `SaveBirthFacts` action as ordinary `BirthPlace` fields
  (`dramatis/crates/dramatis/src/birth.rs:212-217`). Nothing in validation or
  replay reads the index, and the authority guest does not link it.
- The zone the source gives is today's zone for that place. For a birth
  before 1970 the form shows the P2 warning and offers local mean time from
  the filled longitude or an explicit offset.
- Edge cases: places at longitudes near 180 and -180 (Fiji, Chukotka);
  places whose zone id the embedded tzdb does not know (shown, with the zone
  field left for the person); a place with several zones in its country;
  queries in non-Latin script (matched through alternate names where the
  source has them).
- The lookup is local. It makes no network call.

Done when: a search for five named cities on four continents returns each
first with correct coordinates to the source's precision and a zone the
embedded tzdb accepts; the index loads in under the time a keystroke allows
(measured and recorded); the data's licence, attribution and dump date are in
`THIRD_PARTY_LICENSES.md` and shown in the app's source narration; the
application binary's size growth is recorded; headed capture of a search and
a filled form.

### P15. Closing pass

1. Authority guest: rebuild with every new facet, re-sign the pack for the
   owner's review, and run `tests/chart_authority_guest.rs` across all new
   record kinds. Record the component size against the 16 MiB cap.
2. Mixed versions: `validate_divination_graph` refuses any unknown
   `cleromancy.` facet (`src/host/domain.rs:65-71`). A device with an older
   guest will refuse a graph that holds new records. Note this in the root
   README's upgrade notes and in the sync consent surface text.
3. `crates/turquet/AUDIT.md`: one row per new public symbol with status
   "measured" and its numbers, or "example" where only algebra was checked.
   `PROVENANCE.md`: one section per new source. `THIRD_PARTY_LICENSES.md`:
   every new data source. `README.md` files: the new capabilities.
4. `design_docs/DOC_README.md`: index entry and any working principle
   learned. Rulings from the Decisions section are carried into the record
   per `DOC_POLICY.md` section 11.
5. Run the full R1 fixture suite, the Turquet bit snapshot and the line
   ceiling check one last time.

Done when: all five are complete and every phase's done-conditions still
hold on the final tree.

### P16. Timing charts in the natal zodiac

Goal: D17. Consumes P7 and P10 to P13.

Today no timing record takes its zodiac from the natal reading. Progressions
fix `Zodiac::Tropical {}` (`src/timing/progressions.rs:93`). The moving points
of progressions and transit snapshots are kept in tropical longitude (`:318`,
`src/timing/transits.rs:246`). A return aims at the tropical degree unless the
person picks the precession-corrected one (`ReturnTarget`,
`src/timing/returns.rs:62`), and its chart takes the settings of the form
(`src/ui/return_state.rs:69`).

Each new timing record takes the natal reading's `Zodiac` with its whole
ayanamsa definition, shows its signs in it and stores the receipt that P7
stores for a natal chart. For a sidereal reading, a return aims at the natal
point's place among the stars, so a solar return falls about 20 minutes later
for each year of age.

Not ruled: synastry and composites take two natal readings, and D17 does not
say which zodiac they use when the two differ.

Done when: all five record kinds made from a sidereal natal reading show
sidereal signs and state the ayanamsa; a sidereal solar return differs from
the tropical one by the precession since birth; records from a tropical
reading are unchanged bit for bit; saved tropical records still replay; the
authority guest admits the new records and refuses a forged ayanamsa; headed
capture.

## 4. Data to acquire

Nothing below has been downloaded. Each item needs Mark's approval before it
is fetched. Sizes are estimates.

| # | What | Source | Size | Licence | Used by |
| --- | --- | --- | --- | --- | --- |
| 1 | Apparent geocentric ecliptic longitude, latitude and range for Chiron (and Ceres, Pallas, Juno, Vesta if they ship), 1885 to 2099 at 149-day steps | JPL Horizons API, `https://ssd.jpl.nasa.gov/api/horizons.api`, `COMMAND='2060;'` (then `'1;'`, `'2;'`, `'3;'`, `'4;'`), `EPHEM_TYPE='OBSERVER'`, `CENTER='500@399'`, `QUANTITIES='20,31'`, `ANG_FORMAT='DEG'`, `EXTRA_PREC='YES'`, `CSV_FORMAT='YES'`, `TIME_TYPE='TT'`, `STEP_SIZE='149d'` | about 60 KB per body | NASA/JPL, no copyright restriction; credit requested | P5 test vectors |
| 2a | Heliocentric state vectors for each shipped minor body, 1884 to 2100 at 8-day steps (Q2 option A) | same API, `EPHEM_TYPE='VECTORS'`, `CENTER='500@10'`, `REF_PLANE='ECLIPTIC'`, `REF_SYSTEM='ICRF'`, `VEC_TABLE='2'`, `OUT_UNITS='AU-D'`, `STEP_SIZE='8d'` | about 1.5 MB per body fetched; about 60 KB per body committed after fitting (more for main-belt bodies) | as item 1 | P5 shipped table |
| 2b | Osculating elements and covariance epoch for each minor body (Q2 options B and C) | JPL Small-Body Database API, `https://ssd-api.jpl.nasa.gov/sbdb.api?sstr=2060&full-prec=true` | about 5 KB per body | as item 1 | P5 integrator input |
| 3 | Moon geocentric state vectors and osculating elements at 200 epochs across 1885 to 2099 | Horizons, `COMMAND='301'`, `CENTER='500@399'`, `EPHEM_TYPE='VECTORS'` and `'ELEMENTS'`, `REF_PLANE='ECLIPTIC'`, `REF_SYSTEM='ICRF'` | about 80 KB | as item 1 | P4 test vectors |
| 4 | Observed delta-T, yearly, 1885 to 1972 | USNO Earth Orientation, `https://maia.usno.navy.mil/ser7/historic_deltat.data` (address to be confirmed when fetched) | about 20 KB; about 90 values committed | US Government work, public domain | P1 test vectors, or shipped table under Q9 option B |
| 5 | Swiss Ephemeris reference numbers: cusps for house systems O, K, R, C, B, M, T, X over the existing case list; mean and true node, mean and osculating apogee at 64 epochs; ayanamsa values for each shipped definition at 16 epochs; apparent longitudes of eight stars | generated by extending `crates/turquet/tests/vectors/generate_placidus_swiss.py` in the existing oracle environment (pyswisseph 2.10.3.2, built-in analytical mode, no ephemeris files) | about 200 KB of JSON | numbers only; the AGPL library is maintainer tooling and is not distributed | P4, P6, P7, P9 test vectors |
| 6 | Hourly apparent ecliptic longitude of the Sun around one solar return and of the Moon around one lunar return; Mercury hourly for 2024-04-01 to 2024-05-20 | Horizons, `COMMAND='10'`, `'301'`, `'199'`, `EPHEM_TYPE='OBSERVER'`, `CENTER='500@399'`, `QUANTITIES='31'`, `STEP_SIZE='1h'`, `TIME_TYPE='TT'` | about 150 KB | as item 1 | P1, P10, P12 fixtures |
| 7 | Star catalogue (Q3). Recommended: Hipparcos, the New Reduction (van Leeuwen 2007), stars brighter than magnitude 5, columns HIP, RArad, DErad, Plx, pmRA, pmDE, Hpmag; and the IAU Catalog of Star Names | VizieR `I/311/hip2`, `https://vizier.cds.unistra.fr/viz-bin/asu-tsv?-source=I/311/hip2&Hpmag=<5.0&-out=HIP,RArad,DErad,Plx,pmRA,pmDE,Hpmag&-out.max=unlimited`; `https://www.pas.rochester.edu/~emamajek/WGSN/IAU-CSN.txt` | about 150 KB and 60 KB | ESA Hipparcos data, redistributed by CDS with a citation requirement and no formal open licence text; IAU names list published for free use. Exact terms to be read and recorded before commit | P9 shipped catalogue |
| 8 | Published apparent places of eight stars at two epochs; Meeus examples 47.a and related; the SOFA 2023-10-11 `atci13` validation values; Espenak and Meeus delta-T polynomial text; the primary publication for each shipped ayanamsa | Astronomical Almanac or the ARI "Apparent Places of Fundamental Stars" service; Meeus, *Astronomical Algorithms*, 2nd ed.; `https://www.iausofa.org`; `https://eclipse.gsfc.nasa.gov/SEcat5/deltatpoly.html`; Indian Astronomical Ephemeris; Fagan and Bradley | a few KB, typed by hand | published reference values | P1, P4, P7, P9 tests and definitions |
| 9 | Populated places with coordinates and zone (Q1). Recommended: GeoNames `cities5000.zip`, `admin1CodesASCII.txt`, `countryInfo.txt` | `https://download.geonames.org/export/dump/` | about 5 MB zipped, 13 MB unpacked; about 3 MB committed after compaction | CC BY 4.0; attribution to GeoNames required in the app and in `THIRD_PARTY_LICENSES.md` | P14 shipped index |

Kernel-backed checks use Mark's existing DE440s file through the `verify`
feature. No new kernel is needed.

## 5. Edge-case index

| Case | Where handled |
| --- | --- |
| Polar latitudes | P6 table; P4 sect test; P12 return place |
| 0 and 360 wrap | P1 crossing unwrap; P7 subtraction; P8 separation and phase; P10 targets; P13 midpoints |
| Stations | P3 `station_inside`; P10 triple pass and tangent; P11 progressed stations; P8 `Indeterminate` |
| DST gaps and folds | P2 (as v1); P3 window ends and midnight rules |
| Missing civil date | P3 (Samoa 2011) |
| Pre-1970 zone history | P2 unsure rule and three bases |
| Pre-1972 time scale | P1 `timescale` |
| Pre-1900 dates, local mean time | P2 `LocalMeanTime`; lower bound 1885 |
| Julian-calendar birth records | P2 form text and `calendar` field |
| Date line | P2 longitude 180 tests; P13 Davison vector midpoint; P14 search |
| Series range ends | P2 `omitted`; P10 Pluto stop |
| Future leap seconds | disclosed in `TimeScaleReceipt`: TT minus UTC held at the last table value after the table ends |
| tzdb version change | P0 for v1; P2 rule for v2 |
| Cross-platform float differences | receipts store rounded integers; all derived facts use the integers (section 2.3) |
| Older validator sees new facets | P15 item 2 |

## 6. Findings

All dated 2026-12-08, verified against the tree at `e34ae54`.

**F1. The year limit is real and has two different causes.**
`src/natal.rs:197` refuses UTC years outside 1972 to 2098. The same limit is
in `src/situation/sky.rs:113`, and `src/ephemeris/analytic.rs:33` refuses
pre-1972 instants. Turquet's cohort is keyed on TT and covers 1885 to 2099
(`crates/turquet/src/apparent.rs:419`); `verify_cohort.rs:259` notes that its
pre-1972 UTC labels are hifitime's extrapolation and that TT is the
authority. So positions are measured across the wider range, but the step
from a civil instant to TT before 1972 is not.

**F2. Before 1972 the current conversion is wrong by up to about 38 s.**
`natal.rs:207` converts through hifitime. hifitime 4.3.2 applies only
IERS-announced leap seconds on the UTC path (`epoch/mod.rs:225-230`); its
table's pre-1972 rows are flagged as not announced
(`epoch/leap_seconds.rs:49-63`). The result is TT = UTC + 32.184 s for any
earlier date. Turquet's Espenak and Meeus delta-T exists in `compat`
(`crates/turquet/src/time.rs:428`), is marked unverified in `AUDIT.md`, and
steps by whole month.

**F3. Taking UT1 as UTC is more honest before 1972 than after, once named
correctly.** `src/natal_houses.rs:58` and `:68` take UT1 as UTC with zero
offset. After 1972 that is within 0.9 s, about 0.004 degrees of sidereal
angle. Before 1972 civil time was itself universal time, so the label is UT1
to well under a second; the sentence in the receipt needs to say that rather
than name UTC.

**F4. The review is right about unknown and approximate time.**
`natal.rs:182` returns `Unavailable` for both, and `tests/natal.rs:44-62`
asserts it. Dramatis allows an uncertainty of up to 86,400 s
(`dramatis/crates/dramatis/src/birth.rs:23`).

**F5. Points.** `APPARENT_BODIES` has ten bodies
(`crates/turquet/src/apparent.rs:128`). Mean node, a five-term true node and
mean perigee exist only in `compat` (`lunar.rs:311`, `:335`, `:358`), all
marked unverified. `asteroid.rs` is sizes only. There is no Part of Fortune
and no angle is a chart point.

**F6. The review understates one aspect detail.** The base edition's flat
orb is passed as 1,000 millidegrees at `natal.rs:84` and stored in the record
(`orb_millidegrees`), with nearest-kind selection at
`src/astrology.rs:427`. The add-on (`src/natal_aspects.rs`) keeps every
matching kind for a pair, not only the nearest. Neither has per-body orbs,
phase, minor aspects or parallels, as the review says.

**F7. Timing.** No transit, progression, return, synastry or composite code
exists. `ecliptic_longitude_conjunctions` (`events.rs:3324`) and
`ecliptic_longitude_stations` (`events.rs:3615`) are the nearest pieces. Both
take `ApparentBody`, so a fixed degree or a non-body point cannot be a search
target today.

**F8. Zodiac.** `ZodiacSign::from_longitude` (`astrology.rs:293`) divides the
tropical longitude by 30 degrees. There is no ayanamsa anywhere.

**F9. Houses, and a correction to the review.** Turquet has Whole Sign,
Equal and Placidus (`houses.rs:29-33`). The first house receipt
(`src/natal_houses.rs:15-18`) offers only Whole Sign and Equal; Placidus is
reachable only through the supplement (`src/natal_cap.rs:14-18`). Placidus
refuses at `abs(phi) + epsilon >= 90` degrees with no fallback
(`houses.rs:155-162`), and Cleromancy's text says so
(`natal_cap.rs:180`).

**F10. Places.** Confirmed: zone, latitude and longitude are typed fields
(`src/ui/state.rs:116-119`). `BirthFacts.timezone` is validated only as
non-empty (`birth.rs:365-367` in the Dramatis file); Cleromancy parses it as
an IANA id (`natal.rs:188`).

**F11. Stars.** Confirmed: `star.rs` has magnitudes and proper-motion
helpers, no catalogue and no apparent-place pipeline. sofars 0.6.1 already
provides `atci13`, `pmsafe`, `epv00` and `p06e`.

**F12. A replay hazard that exists today, outside the review.** The v1
outcome embeds `chrono_tz::IANA_TZDB_VERSION` (`natal.rs:202`) and
`validate()` compares the whole outcome (`natal.rs:152`). The fixtures hold
`"tzdb":"2025b"`. `Cargo.lock` is gitignored and the requirement is
`chrono-tz = "0.10.4"`. A fresh resolve to a chrono-tz release carrying a
newer tzdb changes that string and fails every saved reading, on the device
and in the authority guest. Question Q8.

**F13. `AUDIT.md` is behind.** It is dated 2026-08-26 and has no rows for
`houses` or `motion`, both public and both measured.

**F14. New facets need the validator.** `DOMAIN_FACETS` is a fixed array of
18 (`src/host/domain.rs:19`); any other `cleromancy.` facet is refused
(`:65-71`), and each `cleromancy://` node must carry exactly one domain
record (`:82-91`). So each new record kind is its own node, and the wasm
authority guest (`authority-guest/src/lib.rs`) must be rebuilt and re-signed.

**F15. The v1 prompts are recomputed from the live content pack**
(`natal.rs:233-243`). A change to `src/content/astrology-natal-v1.json`
would break v1 replay. This plan does not touch that file.

**F16. Two zone libraries are in the tree.** The app uses chrono-tz;
`crates/cleromancy-sky` uses jiff. This plan stays on chrono-tz for natal
work and does not touch the sky crate beyond the Turquet version pin.

**F17. The inherited delta-T has sign errors before 1920.**
`compat::time::delta_t` (`crates/turquet/src/time.rs:428`) flips the sign of
the highest-order terms of its 1800 to 1860, 1860 to 1900 and 1900 to 1920
segments against the published polynomials (NASA, page dated 2007-10-03).
Against them it is off by 84 s at 1885.0, 867 s at 1899.9, 62 s at 1919.9
and 10,854 s at 1859.9, and agrees from 1920 on. Nothing outside tests calls
it (`tests/transit.rs` uses 1988). P1 leaves it as compat and records the
defect in `AUDIT.md`; `timescale::espenak_meeus_delta_t` carries the published
form for 1860 to 1986 only. Found 2026-12-08 during P1.

**F18. The supported range belongs on the label, not on TT.** P1's invariant
as first written refused instants whose TT falls outside 1885-01-01 to
2099-12-31. Delta-T is negative before about 1902 (-5.6 s at 1885.0), so the
first seconds of 1885 have TT in 1884 and that rule would refuse them.
`scales_at` checks the civil label instead, so every civil instant of 1885
through 2099 is accepted. Pluto's series ends at Julian year 2099.0
(2099-01-01T06:00 TT, `crates/turquet/src/apparent.rs:55`), which is why P2
keeps 2098-12-31 as the chart edge. Refines P1; found 2026-12-08.

**F19. The Moon crossing gate of 2 s is the lunar theory's limit, not the
search's.** Measured 2026-12-08 against the committed Horizons fixtures
(P1 did not need Data item 6: the lunar-phase and Mercury fixtures already hold
hourly Sun, Moon and Mercury longitudes). On the fixture provider the search
returns the fixture's own root, 1.5 s from NASA's full-Moon minute. The
analytical provider's Moon roots fall 4.9 s and 4.2 s from Horizons, the size
of the existing full-Moon search's 5.3 s and well inside the apparent
cohort's worst 3 millidegrees (about 20 s of lunar motion); `verify_events`
already allows 15 s for roots. The test ceiling is 10 s. Meeting 2 s would
take a fuller lunar theory than the partial ELP-2000/82, an engine project
outside this plan. The Sun (4.6 s against a 30 s gate) and Mercury's turn
short of 15 degrees (0.7 s from Horizons' station) meet theirs, and the Sun
reaches the four 2024 equinox and solstice points within 31 s of the
published whole minutes.

**F20. Two v1 identities name Turquet 0.17.0 and stay.**
`crates/cleromancy-sky/src/sky_receipt.rs:47-49` names Turquet 0.17.0 and a
source revision, and `sky_engine_v1_turquet.rs` accepts saved Sky receipts
only with that pair or the historical 0.13.0 pair. `src/ephemeris/analytic.rs`
names 0.17.0 in the v3 chart engine string. Q5's rule for frozen supplier
text covers both: the pins moved to `>=0.18.0`, the strings stay, and
`apparent_bits` with `tests/natal_replay.rs` hold the bits they describe.

**F21. v1 parity is a rounding bound, not equality.** v1 stores
millidegrees and v2 microdegrees, each rounded from the same apparent
longitude. Two correct roundings of one value differ by at most 500
microdegrees, so `tests/natal_v2.rs` holds |v2 − 1000·v1| ≤ 500 (with the
360° wrap) for all 19 calculated v1 charts in the fixtures, each sealed as its
own persona. Equality after a second rounding would fail a value lying within
half a microdegree of a millidegree boundary. Found 2026-12-08 during P2.

**F22. A unit variant in an internally tagged enum ignores extra fields.**
serde accepts `{"kind":"local_mean_time","offset_seconds":0}` for a unit
variant even under `deny_unknown_fields`, so a record could carry a stray
offset beside the basis that ignores it. `CivilTimeBasis::LocalMeanTime {}`
is a struct variant, which strict decoding refuses with the field named.
Refines the illustrative enum in P2 above. Found 2026-12-08.

**F23. What a forged seal can and cannot do.** The id is the canonical digest
of the record without `id`. A changed fact (offset, note, a longitude, an
aspect deviation) fails `validate()` even when the forger recomputes the id,
because validation recomputes the facts from the inputs. A changed input that
moves no fact, such as the settings label or the question, validates under a
fresh id, but its node address moves with the id, so the stored node's
address check refuses it in place. `tests/chart_authority_guest.rs` shows the
first case refused through the wasm authority guest with the graph and
revision unchanged. Found 2026-12-08.

**F24. Edges as built in P2.** The chart range is checked on the UTC label:
1885-01-01T00:00:00 through 2098-12-31T23:59:59 seal, 1884-12-31T23:59:59 and
2099-01-01 are `Unavailable`, and the 1971/1972 seam is `Exact`. Inside that
range no body is omitted, Pluto included (F18); `ChartReceipt.omitted` stays
for a body a later settings choice adds. `TimeScaleReceipt` records TT − UT
and UT1 − UTC in microseconds. `HouseReceiptV2.model` and the record's
`aspects` are options: a chart with no house system or no birthplace has no
house model, and a chart whose outcome is not exact has no aspect receipt. An unknown or
approximate birth time was refused in v2 until P3 (F26).

**F25. The form keeps both editions.** The Chart surface shows the chart
settings panel, then the civil time group and "Create natal reading" (v2),
then a "First edition" block that keeps v1's house and aspect controls and
its button, so a v1 reading can still be made and compared. History lists
both editions in one list, newest first, and the reflection block is shared,
keeping v1's data keys. A refused seal reports as an error and leaves the
shared birth facts open. Found 2026-12-08.

**F26. Windows as built in P3.** A local midnight in a gap moves to the
first valid minute, scanning up to two days, so a date a zone skipped whole
(Pacific/Apia 2011-12-30) starts where the next date does and is
`Unavailable`, while 2011-12-29 ends at 2011-12-31 00:00 local and still
runs 24 hours. The no-zone window's ends carry a fourth provenance,
`AnyZone`, at UTC+14 and UTC-12; the same widening applies when the basis is
local mean time and no longitude is recorded. Sign changes are found by
hourly samples of each body, then `longitude_crossings` on each boundary the
samples pass, one second tolerance; the TT interval converts to Unix
milliseconds by one correction through `timescale`, rounded outward. Stations
use six-hour samples and a one-hour speed span, skipping Sun and Moon.
Observed Earth orientation needs a known time and is refused otherwise.
Prompts name a body only when one sign holds across the window, and mark it
retrograde only when its motion is the same at both ends with no station
inside. `approximate_time` is left out of the settings record at its default,
so the P2 settings digests are unchanged; `Zodiac::Tropical {}` and
`PolarFallback::Refuse {}` became empty struct variants, which serialize to
the same bytes and refuse a stray field. Unoptimised, a window reading took
about 10 s in a debug build, nearly all of it the IAU 2000A nutation series
in `sofars`; `[profile.dev.package]` now optimises `turquet`, `sofars` and
`hifitime`, bringing it to about 0.15 s with the same floating-point
results. Found 2026-12-09.

**F27. Sect is the Sun's altitude, not its longitude.** P4's rule, a day
chart when `(ascendant - sun) mod 360` is below 180, fails above the polar
circles: at Tromsø (69.65 N) at 00:30 on 2024-06-21 the Sun is up all night,
yet that rule reads night. Sect is now `sin φ sin δ + cos φ cos δ cos H ≥ 0`
for the Sun's centre, with the hour angle taken from the midheaven's right
ascension (the local sidereal time), so it needs the birthplace latitude as
well as calculated houses. Placidus agrees with it on both sides of sunrise
and sunset in New York and Sydney (`tests/natal_points.rs`). Found
2026-12-09.

**F28. Lunar points as built in P4.** The osculating velocity is sampled in
the mean frame of date rather than rotated through GCRS: the frame turns about
0.003 arcseconds over the 0.02-day span, far below the gates. South nodes
negate the node's latitude, which is zero. The osculating apogee's latitude
is that of the apogee direction. Each point option is left out of the
settings record when off, so P2 and P3 digests are unchanged, and presets
keep every option off; the person turns them on. Nodes and Lilith take part
in aspects under the default body orb from P4; angles have no speed, so
their aspect phase is indeterminate. In a window reading the nodes and
Lilith are tracked like bodies (stations from six-hour speed samples), and
the Part of Fortune and the extra angles join `unavailable`. Found
2026-12-09.

**F29. House divisions as built in P6.** Regiomontanus and Campanus use the
oblique-horizon form (east-point right ascension and pole height) rather
than a great-circle intersection helper: the two give the same circle, but
the great-circle form splits it at the horizon's north point and the oblique
form at the circle's own highest point, so near the poles they can pick
opposite roots. The oblique form is the one Swiss Ephemeris and Holden use,
and the test checks both agree from 60 S to 60 N. Because Turquet's
ascendant is always the rising root, its right ascension lies within half a
turn east of the meridian; Porphyry, Alcabitius, Meridian and Morinus are
therefore always in zodiacal order, and only Regiomontanus, Campanus,
Topocentric and Koch can refuse with `UnorderedCusps` (about a third of the
polar rows tested). The polar fallback now offers every system, not only
Whole Sign and Equal. Found 2026-12-09.

**F30. Most of P8 landed in P2; the window part is a new record field.** P2
built the full aspect table, the three combine modes, phase, parallels, the
panel rows and the exhaustive unit tests. P8 adds aspects over a window as
`window_aspects` (`aspects_v2/window.rs`, schema
`cleromancy.window-aspects/v1`) beside `aspects`, rather than widening
`aspects` into an enum, so exact readings serialize as before. Samples are
hourly from the window's start plus its end (25 for a 24-hour day); the
smallest deviation is therefore an upper bound, and the reading says so.
`nearest_only` applies at each sample. A window reading sealed under P3
alone would now be refused, because validation recomputes the new field;
no such record exists outside the tests. A major aspect that holds the
whole window joins the window's prompts, like a sign that holds throughout.
Found 2026-12-09.

**F31. Transits name their natal reading without a graph edge.** The host
keeps no edges for any record; a reflection names its reading by id. A
transit record does the same: `NatalReference` carries the natal facet, id,
persona and the points used, and the store checks it against the stored
reading on insert and on every read, so a record sealed over points its
reading does not hold is refused by replay. Natal points are the tropical
longitudes (`tropical_longitude_microdegrees` for v2, millidegrees times
1,000 for v1); the `precession_corrected` option waits on P7. An orb
already open at the window's start is its own event kind, `in_orb_at_start`,
rather than a flag, and every event names the time scale model it was
converted under, so a window across 1972 shows both. Validation recomputes
a record's facts once per process for each identity: a default one-month
search over ten bodies and ten natal points takes about 2.9 s to compute in
a debug build, and the resident validates the whole graph on every commit.
The id is the digest of the whole record, so a recomputed identity cannot
change under the same build. Found 2026-12-09.

**F32. The sandboxed checker could not afford a transit search.** The wasm
authority validates the complete candidate on every save with a fresh
instance and 2e10 fuel a call, so the per-process cache of F31 does not help
it. Measured by `tests/timing_guest_cost.rs`: a natal v2 reading 1.4e8, a
secondary progression at 25 years 2.5e9 and at 80 years 6.7e9, and a default
transit search over 30 days and ten bodies more than the whole budget. One
model evaluation costs the guest about 1.4e6 fuel for the Moon, 3.4e6 for
the Sun, 7.3e6 for Mercury and 3.9e6 for the other planets. Three changes
cut that search from 25,800 evaluations to about 4,100 and its fuel to
1.15e10: Turquet's crossing search gained a bracketed-secant refinement
(`CrossingRefinement::BracketedSecant`, under half the refining evaluations
of bisection, crossing longitudes reported at an evaluated epoch); the
Sun, planets and mean lunar points sample at their own step, a day by
default, while the Moon and the osculating lunar points keep six hours; and
the default interval width is 60 s, which the listed times, to the minute,
do not show. Each record must still fit one call, so a transit search
counts its evaluations, weighted per point, against a work limit of 20,000
units (about 1.4e10 fuel; a new record may use nine tenths), and a
progression reaches at most 150 years. A natal v2 reading over an unknown
birth time costs the guest 4.4e9 (its window search), so five of them in a
graph would refuse every save under whole-graph replay. Pending Q11, the
guest claims the before/after check, and `src/recompute.rs` holds the
controls natal v2 and timing records share: native validation recomputes
each identity once per process; the guest's whole-graph pass checks
identities and references without recomputing facts, and its before/after
pass recomputes only records the admitted graph did not hold
(`tests/timing_admission.rs`). First-edition natal readings and divination
readings are still replayed on every save. Found 2026-12-09.

**F33. A natal reference can name a birth window, and precession is
Turquet's.** P12's unknown-time solar return needs the natal reference of a
window reading, which P10 refused. `NatalReference` now holds either a birth
with its points or a `NatalWindow` alone, never both; transits and
progressions refuse the window form with a sentence, so their forms are not
offered under a window reading and the returns form is. The window's solar
return runs from the return to the Sun's degree at the window's start to the
return to its degree at the window's end, about a day and no chart; a
precession-corrected one is offered too, about ten hours later at 30 years.
The plan's `TropicalDegree | StarFixed` are named `Tropical |
PrecessionCorrected`, the second for what it computes. The correction is the
IAU 2006 general precession in longitude `p_A` (sofars `p06e`) in the new
`turquet::ayanamsa`, which P7 extends; on the ecliptic it agrees with
Meeus's rigorous reduction within 0.35 arcseconds a century. The return
keeps the midpoint of its final interval, so a check of the body's
longitude at the stated instant holds to half that interval at the body's
speed, not to the microdegree rounding alone. The uncertainty's model time
is the measured 3 millidegree worst residual of `turquet::apparent` over the
body's speed: about 260 s for the Sun and 20 s for the Moon. Found
2026-12-09.

**F34. Comparisons name both readings as transits do, and a window side is
sampled again.** Synastry and composites name their two natal readings by
facet, id and reference, without graph edges (F31); the host checks each
reference against the stored reading, and both must belong to the acting
persona. A chart without a birth time takes part in synastry over its
window: `NatalWindow` now carries the window's `PointSettings` and point ids,
so the checker resamples it hourly (`chart::window::samples_between`, shared
with P8), and each cross-aspect is tallied over every pair of samples
(`aspects_v2::window::cross_samples`, sharing P8's tally) and held `Whole`
or `Part`. A house overlay lists each house a point passes through, in
order, so a window Moon reads "house 3, then 4". `NatalAngles` gained the
twelve cusps for overlays. Both changes alter the natal reference that
P10–P12 records embed; no such record has left this branch. A midpoint
composite and a Davison chart refuse an approximate or unknown time with a
sentence, and a Davison chart without both birthplaces, or with antipodal
ones, is `Unavailable`. One checker call recomputes every new record of a
save, so the guest test, which seals every record kind, crossed the 2e10
default when it saved them all at once; it now saves the comparisons second,
as the form does, and a batch that brings many new records together is what
the owner's per-domain fuel (D7) is for. Found 2026-12-09.

**F35. The minor bodies join the chart's bodies, and their stations need no
new search.** `chart::bodies::ChartBody` names each of the fifteen chart
bodies (`BODY_POINTS`: the ten, then chiron, ceres, pallas, juno, vesta) as
an apparent body or a Turquet minor body, and gives its position and speed,
a longitude source and its stations. Positions in a reading, the window
chart's sign changes and stations, progressed stations and the timing
searches' moving points all go through it. Turquet's station search takes an
`ApparentBody` and a position provider, so a minor body's stations are its
turns against a fixed 0 degrees, found by P1's closest-approach search over
the same span; Chiron's two stations of 2024 turn its speed as they should.
`APPARENT_POINTS` keeps the ten where they must not change: the First
edition match preset, and a transit record's default moving points, which a
saved record with an empty list still means. The Modern western preset gains
Chiron; the four asteroids are off everywhere (D8) and the settings list
all fifteen. Timed natively, a minor body costs about what the Sun does per
evaluation; the checker's work count takes it as a planet's 6 units. With
Chiron in every Modern western reading the guest test's first save crossed
2e10, so it now saves in three steps, as the form does. Found 2026-12-09.

**F36. Hipparcos is licensed for non-commercial use only.** ESA distributes
the Hipparcos and Tycho catalogues under CC BY-NC 3.0 IGO with the credit
line "Credit: ESA", and the ESA Space Science Archive terms require a
written licence from ESA (data.licences@esa.int) before any commercial use.
Data item 7 had read the terms as a citation requirement only. Turquet is
MIT and Cleromancy MIT or Apache-2.0, so D5 goes back to Mark as a new
question on the catalogue. The approved subset was fetched (1,471 stars under
Hpmag 5, 100 KB, from VizieR's Harvard mirror because the CDS host answered
"page unavailable") and stays under `Code/testing/cleromancy/p9-stars/`,
uncommitted. The IAU Catalog of Star Names is published under CC BY.
Sources: <https://www.cosmos.esa.int/web/hipparcos/catalogues>,
<https://cosmos.esa.int/web/esdc/terms-and-conditions>. Found 2026-12-09.

**F37. The Yale Bright Star Catalogue as fetched.** VizieR V/50's
`catalog.gz` is 573,921 bytes (D11 guessed 400 KB) and came from the CfA
mirror, since the CDS host still answered 404. Its J2000 places are FK5,
given to 0.1 s of right ascension and 1 arcsecond of declination; its
proper motion in right ascension is already multiplied by cos(dec) (the
ReadMe's note on pmRA); parallaxes are trigonometric unless flagged D for
dynamical. Against the IAU star-name table's own J2000 positions the 307
named stars to magnitude 5 agree at a median of 0.46 arcseconds; four
differ by more than 2 (Alpha Centauri A and B by 6 and 10, Achird 3.3,
Dalim 3.8), all fast movers or close pairs. Found 2026-12-09.

**F38. What the ayanamsa sources say about the equinox.** The 1955 Calendar
Reform Committee report gives Lahiri's value as 23 degrees 15 minutes 0
seconds on 21 March 1956, with no hour, and never says mean, true or
nutation; its solar months begin when the Sun's tropical longitude as the
almanacs print it (apparent, from the true equinox) reaches 23 degrees 15
minutes plus multiples of 30, which reads as a true value. The nutation
that separates the readings is 16.78 arcseconds (4,661 microdegrees,
IAU 2000A) on that date. Fagan and Bradley's synetic vernal point is
restated throughout the sidereal literature as a mean longitude, Pisces 5
degrees 57 minutes 28.64 seconds at 1950.0; the original article was not
found. Raman's and Krishnamurti's rules are subtracted from ephemeris
longitudes as printed. Found 2026-12-09.

## 7. Progress

- 2026-12-08, P0 landed. `tests/natal_replay.rs` replays every stored v1
  reading (22: 9 with house receipts, 15 with supplements, 8 with aspect
  receipts), including 12 new shapes in
  `tests/fixtures/natal/edition-shapes-v1.json` generated from the tree before
  any source change. `crates/turquet/tests/apparent_bits.rs` holds the bits
  of the ten bodies and their motion at 64 epochs and of the three original
  house systems at 283 Swiss cases. v1 validation accepts a changed tzdb label
  when the resolution is otherwise unchanged (Q8's recommended answer, applied
  pending Mark's ruling). `AUDIT.md` gains motion and houses rows.
- 2026-12-08, P1 landed on Q5's and Q9's recommended answers, pending Mark's
  rulings. Turquet 0.18.0 adds `timescale` (TT and UT1 for civil labels
  1885 through 2099; bit for bit the old path from 1972 at 3,599 labels;
  -0.068 s seam), `longitude` (any longitude source), `equatorial`
  (declination and right ascension, 1.1e-15 rad from SOFA's route) and
  `events::longitude_crossings` / `longitude_closest_approaches`, with
  `verify_events` gaining the crossing family (its kernel run waits on Mark's
  DE440s file, which is not on this machine). `events.rs` is 4,224 lines.
  The app, core and the sky crate take `turquet` at `>=0.18.0`;
  `apparent_bits`, `tests/natal_replay.rs` and the Turquet suite pass. Open:
  the delta-T comparison with the observed table waits on Data item 4.
  `core/Cargo.toml` alone does not resolve today because eidetic renamed
  `portolan` to `periplus`, on `main` before this branch; P1's gates ran
  through the root package.

- 2026-12-09, P2 landed on D1 and D2 and Q7's recommended answer. New modules: `civil_time` (three bases,
  remembered basis), `chart_settings` (presets, saved profiles), `chart` and
  `chart/houses` (ten bodies, TT and UT1 receipts, house fallback),
  `aspects_v2` (per-body and per-aspect orbs, phase, parallels) and `natal_v2`
  (the sealed record). Storage adds three facets (`DOMAIN_FACETS` is 21) and
  the authority guest validates them: `tests/chart_authority_guest.rs` admits
  a 1930 explicit-offset reading, a settings profile, a remembered basis and a
  reflection across apps and refuses three forged facts. The Chart surface
  gains the settings panel, the civil time group with a live preview, the
  second-edition reading view, and the first edition beside it (F25);
  `src/ui/native/natal_v2_form_tests.rs` types a 1930 offset through the
  production text slots and seals it. `tests/natal_v2.rs` holds v1 parity
  (F21), the 1930 bases and the range edges (F24). `scenarios/natal-v2-create.scn`
  is written and parses; its headed run waits on a store that is not Mark's
  live resident, since the app attaches to the running Djinn by default.
- 2026-12-09, P3 landed. `civil_time/window.rs` resolves an unknown or
  approximate time to its window and `chart/window.rs` reads the bodies over
  it (`ChartOutcome::Window`, F26); `ApproximateTime` is a setting with a
  choice in the panel. `tests/natal_window.rs` covers four consecutive days
  with each Moon change checked against the ephemeris at both interval ends,
  23-, 24- and 25-hour New York days, the 50-hour no-zone day and its 1885
  edge, both approximate-time settings, Samoa's skipped date and a refused
  tamper; `tests/natal.rs` still refuses these inputs in v1.
  `tests/chart_authority_guest.rs` admits a window reading through the guest
  and refuses a forged one. In place of the headed capture (same block as
  P2), `natal_v2_form_tests.rs` previews an unknown day, renders the flagged
  Moon and carries the stated-time choice into the action and the reading.
  Aspects over a window wait for P8. `apparent_bits` holds under the new
  dev-profile optimisation. Before committing, the branch took main's
  portolan-to-periplus rename; the fresh lock then failed to build because
  graphshell's `mere-resident` and distillery `main` were mid-change, so the
  lock pairs graphshell `532dfb65` with distillery `9baf1a5` (before its
  redial-ceiling commit) and mere at `0939dc55`.
- 2026-12-09, P4 landed apart from the osculating gate. Turquet gains
  `lunar_points` (mean and osculating node and apogee, a `LongitudeSource`),
  with the mean gates met against the IERS arguments (`AUDIT.md`).
  `chart/points.rs` adds the nodes, south nodes, both Liliths, the Part of
  Fortune by sect (F27) and the angles as points, each a setting in the
  panel (F28). `tests/natal_points.rs` seals a reading with every option on,
  turns each off and sees the digest move, omits the Part and angles with a
  reason when there is no ascendant, and follows the nodes over a window;
  `natal_v2_form_tests.rs` carries the options from the panel into the
  action and the reading. Open: the osculating node and apogee against JPL
  Horizons (Data item 3) and the Swiss reference numbers (Data item 5), both
  waiting on Mark's approval to download.
- 2026-12-09, P6 landed apart from the Swiss gate. Turquet's `HouseSystem`
  gains the eight systems in `houses/divisions.rs`, sharing the existing
  rising-root solution, and `HouseError` gains `KochUnavailable` and
  `UnorderedCusps` (F29). Placidus, Whole Sign and Equal are bit-identical
  (`apparent_bits`). The settings panel lists all eleven systems and offers
  each as the polar fallback; a 70 N reading with Koch refuses under
  `Refuse` and draws Porphyry with `fallback_applied` when chosen
  (`chart/tests.rs`, `natal_v2_form_tests.rs`). Open: the Swiss reference
  cusps (Data item 5).
- 2026-12-09, P8 landed (F30). Aspects over a window hold throughout or in
  part with their range (`tests/natal_window.rs`, unit tests in
  `aspects_v2/tests.rs`). With the first-edition preset all 231 aspects of
  the 19 v1 charts agree with `natal_aspects::derive` within a millidegree,
  none at an orb edge (`tests/natal_v2.rs`). The authority guest refuses a
  forged phase and a forged window hold (`tests/chart_authority_guest.rs`).
  Open: the headed capture, for the same reason as P2.
- 2026-12-09, P10 landed (F31). `src/timing.rs` and `src/timing/` hold the
  natal reference, the cached moving-point sources, the crossing search and
  the `cleromancy.transits/v1` record with a snapshot and a search form.
  Mercury's three 2024 passes over 20 degrees Aries are found, direct,
  retrograde, direct; the Sun reaches 0 degrees Aries within a minute of the
  published 2024-03-20 03:06 UTC; a station half a degree short of its
  target is a closest approach with 0.5 degrees remaining; a Saturn return
  lands on the natal longitude; a window across 1972 names both time scales;
  the range and length limits refuse (`tests/transits.rs`). Records store
  only against their natal reading, and the authority guest refuses a
  forged hit, a forged event time and a mismatched natal reference. The
  form and the list run through the retained DOM
  (`ui/native/transit_dom_tests.rs`). Open: the Horizons gate on the three
  passes (Data item 6) and the headed capture.
- 2026-12-09, P11 landed (F32). `src/timing/progressions.rs` holds the
  `cleromancy.progressions/v1` record: secondary progressions by tropical or
  Julian year with progressed angles by solar arc in longitude or Naibod in
  right ascension, and solar arc directions by the true or Naibod arc, with
  aspects to the natal chart and among the progressed points and the
  stations between birth and the progressed date. `src/timing/record.rs`
  holds what every timing record shares (identity, the work limit, the
  recomputation controls), and the host stores any timing record through
  one generic pair. Turquet gained `houses::{sidereal_angle_of_midheaven,
  midheaven_at, ascendant_at}`. Exact birthdays give whole ages under both
  year lengths; a birth on 2024-03-15 sees Mercury's 2024-04-01 station at
  the right age; both angle methods agree with the textbook formulas at
  51.5 N; a solar arc at birth moves nothing (`tests/progressions.rs`). The
  authority guest refuses a forged arc and a forged station. The form and
  list sit under each exact or approximate natal reading
  (`ui/native/transit_dom_tests.rs`). Open: Q11, and the headed capture.
- 2026-12-09, P12 landed (F33). `src/timing/returns.rs` holds the
  `cleromancy.return/v1` record: a solar or lunar return next after, last
  before or nearest a date, to the tropical or precession-corrected natal
  degree, cast for the birthplace or another place, with the chart at the
  return and its uncertainty. The Sun and Moon land on their recomputed
  natal degrees; the three search directions agree on one return; a natal
  Sun five minutes short of 0 Aries and a 29 February birth return; a
  precession-corrected return lags by 0.42 degrees at the Sun's speed; a
  return on either side of 1972 names its time scale; past 2098 is
  unavailable; a return cast at 78 N has its chart; without a birth time a
  solar return spans about a day and a lunar one is unavailable, and a
  transit search refuses (`tests/returns.rs`). Turquet 0.18.0 gained
  `ayanamsa::{general_precession, precession_between}` with its audit row.
  The authority guest admits both kinds across apps and refuses a forged
  return time and a forged span (`tests/chart_authority_guest.rs`); the form
  and list run through the retained DOM (`ui/native/return_dom_tests.rs`).
  Open: the P1 fixture gate against Horizons (Data item 6) and the headed
  capture.
- 2026-12-09, P13 landed (F34). `src/timing/synastry.rs` holds
  `cleromancy.synastry/v1`: cross-aspects and parallels between two natal
  readings under the chart's aspect settings, angles as points by choice,
  and house overlays both ways. `src/timing/composite.rs` holds
  `cleromancy.composite/v1`: a midpoint composite (shorter arc, exact
  oppositions taken a quarter circle on and flagged, angles as midpoints or
  the ascendant derived at either birthplace's latitude or their mean, a
  far-side ascendant kept and flagged, then aspects within) or a Davison
  chart at the midpoint in time and on the great circle. Synastry reads the
  same both ways with names swapped; overlays agree with `house_of`; a
  window side holds its aspects for all or part of the window and its
  Moon's overlay lists one or two houses; composites refuse an unknown time; Davison sits halfway
  and refuses a missing or antipodal place (`tests/synastry.rs`, and unit
  tests for midpoints at 0 and 180 degrees and great circles across the
  date line). The authority guest admits all three across apps and refuses
  a forged synastry hit, composite point and Davison place
  (`tests/chart_authority_guest.rs`); the compare form, under each natal
  reading, and its list run through the retained DOM
  (`ui/native/compare_dom_tests.rs`). Open: the headed capture.
- 2026-12-09, P5 landed (F35). `crates/turquet/src/minor_body/` holds
  Chiron, Ceres, Pallas, Juno and Vesta as single-precision Chebyshev fits
  to JPL Horizons heliocentric vectors, 1885 to 2099, through the stages
  the ten bodies use (`apparent::apparent_from`; the ten bodies' bit
  snapshot is unchanged). Against 2,640 Horizons apparent positions at the
  cohort's 149-day step the worst is 0.00015 degrees (Vesta), under the
  0.005 gate, and every fourth fetched vector, held out of the fit, agrees
  within 2e-6 AU (`crates/turquet/tests/minor_body.rs`). A reading carries
  all five with speed, declination and house (`tests/natal_points.rs`), and
  Chiron's stations turn its speed (`chart::bodies` unit tests). The fetch
  and fit scripts are `crates/turquet/scripts/`; the raw downloads stay
  under `Code/testing/cleromancy/p5-horizons/`. Open: the headed capture.
- 2026-12-09, P9 part one landed: the catalogue-agnostic half. Turquet's
  `stars` reads a tab-separated catalogue (header `catalogue`, `epoch`,
  `frame`; stars carried to J2000.0 once by `pmsafe`) and gives apparent
  places by `atci13`, the equation of the origins and the true obliquity,
  with `StarLongitude` for searches. The SOFA `atci13` vector holds within
  1e-12 rad and an independent SOFA route (CIO matrix back to GCRS, then
  `pnm06a`, `eqec06` and `nut06a`) agrees within 1e-11 rad
  (`crates/turquet/tests/stars.rs`). Open: the catalogue (F36), the
  Cleromancy side, and the published-places gate, whose reference values
  are not yet approved for download.
- 2026-12-09, P9 part two landed: `src/chart/stars.rs` holds
  `cleromancy.stars/v1`. `StarSettings` is off by default with a 1 degree
  orb (at most 10); its traditional set is the fifteen Behenian stars and
  Fomalhaut by IAU name. A receipt carries each chosen star's apparent
  ecliptic place (sidereal when a chart's ayanamsa is given, with the
  tropical longitude kept), latitude and declination, and every contact
  with a chart point within the orb as a signed deviation wrapped to
  (-180, 180] degrees (`src/chart/stars_tests.rs`). Not yet in
  `ChartSettings` or the reading; that waits on the catalogue (D11).
- 2026-12-09, P14 landed. `crates/place-lookup` is a standalone workspace
  with no Cleromancy, Mere or Dramatis dependency. It embeds the 70,204
  GeoNames places of 5,000 people or more (dump of 2026-12-09, CC BY 4.0;
  `data/NOTICE.md`, `THIRD_PARTY_LICENSES.md`) as Postcard behind a
  version header, deflated, with 552,994 front-coded keys: each folded
  name, ASCII name, alternate name and word inside a name. 4,629,506 bytes
  committed (the plan guessed 3 MB). Ranking is exact before prefix, whole
  name before a word inside one, then population, then source order. In a
  release build the index loads in 76 ms and a keystroke's search takes
  0.2 ms. London, Tokyo, Nairobi, Sao Paulo, Chicago and Sydney come first
  with the source's coordinates; Suva, Anadyr and Apia across the date
  line; 東京, Москва and munchen through alternate names; "Portland, Maine"
  and "London, CA" narrow by region and country (`tests/search.rs`). The
  birth form's search fills label, coordinates and zone, each editable; the
  saved precision reads "City centre from GeoNames <id>, dump of <date>"
  while the filled coordinates stand, and the second-edition facts line
  credits GeoNames; every zone the index gives parses under the embedded
  tzdb, and an unknown one would be shown and left for the person
  (`src/ui/native/place_search_dom_tests.rs`). The authority guest does
  not link the crate (`cargo tree` finds no `place-lookup` there). The dev
  binary grew by 4,830,208 bytes (199,510,528 against 194,680,320 with the
  search stubbed out). Open: the headed capture.
- 2026-12-09, P9 part three landed (D11, F37). Turquet bundles `bsc5`
  (`data/stars/bsc5.tsv`, 75 KB: 1,630 stars to magnitude 5.00, 307 with
  IAU names; `scripts/build_bsc5.py`) as `stars::bundled()`; Regulus passes
  into Virgo between 2010 and 2014 and three stars move 50 years of
  precession within 0.02 degrees (`crates/turquet/tests/stars_bundled.rs`).
  `ChartSettings.stars` carries the star settings, left out of the record
  while off, and validates them against the catalogue; no preset turns
  them on. An exact second-edition reading with stars on carries a
  `StarReceipt` that validation recomputes; a window reading carries none.
  With the traditional stars on, a 2000-08-22 chart lists the Sun on
  Regulus and replays; a forged contact is refused naming the stars; an
  unknown, unordered or over-wide setting is refused
  (`tests/natal_stars.rs`). The authority guest admits a reading with
  stars and refuses a forged contact (`tests/chart_authority_guest.rs`);
  with the catalogue in it the guest is 7,456,524 bytes, under its 16 MiB
  cap. The settings panel turns stars on, loads the traditional set, adds a
  star by IAU name or HR number and sets the orb; the reading lists
  contacts and each star's place. Open: the published apparent-places gate
  (its reference values are not approved for download) and the headed
  capture.
- 2026-12-09, P7 landed on the recommended answers to two questions put
  to Mark the same day (F38): Lahiri's value is taken as true, and the
  linear rules are subtracted from apparent longitude without nutation.
  Turquet's `ayanamsa` evaluates `PrecessedAyanamsa` (a value at an epoch,
  reduced to the mean by that epoch's nutation when published from the true
  equinox, carried by `p_A`) and `LinearAyanamsa` (an author's rule over
  Julian years of TT). `src/chart/zodiac.rs` holds the four named
  definitions (Lahiri 23 15 00 true at 1956-03-21 0h TT; Fagan-Bradley 24
  02 31.36 mean at B1950.0; Raman (year - 397) x 50 1/3 arcseconds; KP
  (year - 291) x 50.2388 arcseconds, marked unchecked) and the custom
  entry; a named id must carry its cited definition. The receipt stores the
  choice, the ayanamsa and nutation of date and the reference nutation; each
  longitude is its tropical integer less that shift, so aspects, now read
  from tropical longitudes, are identical in either zodiac. At J2000.0
  Lahiri is 23.856871 degrees (shift 23.853001), Fagan-Bradley 24.740415,
  Raman 22.412315 and KP 23.849475. Quadrant and Equal cusps shift; Whole
  Sign cusps restart at the sidereal sign of the shifted ascendant. A
  window searches sign changes on the shifted longitude and records the
  zodiac at both ends; stars take the same shift; timing reads natal angles
  back in tropical longitude. Speeds stay rates against the true equinox
  (stated in the model). Tests: `chart::zodiac::tests`,
  `tests/sidereal_zodiac.rs` (every longitude shifted, aspects unchanged,
  Whole Sign on sidereal boundaries, a forged ayanamsa and an altered named
  definition refused, the Sun entering sidereal Leo inside 2000-08-16), the
  settings state and DOM tests, and the authority guest, whose second
  reading is now Lahiri and refuses a forged ayanamsa. Open: the Swiss
  ayanamsa vectors (Data item 5, not approved), the rulings on the two
  questions, and the headed capture. Timing records (transits,
  progressions, returns, synastry, composites) still present tropical signs
  for a sidereal natal reading.
- 2026-12-09, P15 closing pass. (1) The authority guest rebuilds with
  every new facet and `tests/chart_authority_guest.rs` admits and refuses
  across all record kinds; the component is 7,508,465 bytes against the
  16 MiB cap. Re-signing the pack is left to the owner, as no session
  signs with his key. (2) The root README gains the second edition's
  capabilities and an upgrade note: a resident with an older guest refuses
  a synced graph holding any new record. Consent is now set in the shared
  reservoir owner, so its consent-surface note belongs to that repository.
  (3) `AUDIT.md` rows cover every new public Turquet symbol;
  `PROVENANCE.md` has sections for the star catalogue, time scales and
  minor-body tables; `THIRD_PARTY_LICENSES.md` credits Horizons, GeoNames,
  the Yale catalogue and the IAU names; both READMEs list the new
  capabilities. (4) `DOC_README.md` updates this plan's entry and adds a
  working principle (store a frame change as its integer shift). The
  Decisions section now uses the decisions tool's form (an unnumbered
  `## Decisions` heading, `**D<n>, title.**` entries, phases in the body
  rather than in `plans`), so `responsa regen` lists all thirteen rulings
  as `astrology-gaps D<n>`. (5) The full Cleromancy suite with the R1
  replay fixtures, Turquet's 44 test binaries with the bit snapshot, and
  the line ceiling pass. Open across the plan: headed captures, which need
  a resident, vault and store apart from Mark's live ones; the data gates
  awaiting downloads (Horizons Moon and passes, Data items 3 and 6; Swiss
  vectors, Data item 5; published star places, Data item 8); and rulings
  on the two P7 questions.
- 2026-12-10, headed test. A public synthetic resident (Graphshell's
  `c1-receipt-host`), its own vault and store, and a test-signed guest
  (`examples/install_test_guest.rs`, which refuses any root without the
  synthetic marker) run `scenarios/astrology-gaps-headed.scn` with the
  release build: place search; Lahiri, Placidus and every point option;
  the traditional stars; a v2 reading; a transit snapshot and search; a
  progression; a solar return; an unknown-time window; synastry and a
  midpoint composite; then a first-edition reading and reflection for the
  natal completion receipt. Every assert passes on a fresh fixture; the 21
  captures stay under `Code/testing/cleromancy/`. The captures showed
  sidereal readings closing on the first natal pack's "geocentric tropical
  placements" and a missing full stop after the UT1 basis. The full stop is
  fixed; D14 gives the second edition its own pack, and the scenario
  asserts its intro. Not traced: the debug build overflows the main
  thread's stack on Windows, so the test runs the release build; whether
  main before this branch overflows too is unchecked.
- 2026-12-15, the two P7 questions are ruled as built (D15, D16). No code
  changed.
- 2026-12-23, the debug build's stack overflow of 2026-12-10 is closed.
  `50d5868` (2026-12-12) traced it to the consultation state, which debug
  frames copied by value under the GPU driver's `vkCreateDevice`, and boxed it;
  a test bounds the size. A debug build of `3e794fa` with the default 1 MiB
  stack opened its window, stayed up for a minute and passed
  `reading-table-reopen` on the laptop, so the program needs no larger stack.
- 2026-12-23, D17 rules that timing charts follow the natal zodiac, the point
  P7 left open. P16 holds the work. No code changed.

## Decisions

Each ruling takes the key `astrology-gaps D<n>` in answer order and a
`Links:` line, per `DOC_POLICY.md` section 11. The questions are grouped in
rounds of at most four. The recommended option is listed first. Round 1 was
built on its recommended answers (Progress, P0 and P1) and has no ruling in
words yet.

- **D1, keep the hand-entered offset in each reading and remember the last.** Q6, where the hand-entered UTC offset is stored, put
  as "(a) kept in each reading, plus a remembered last choice". "ah, ok,
  proceed" (2026-12-09). Outcome: new. Phases: P2.

  Links: area natal · summary the offset lives in each v2 reading's time basis, with a Cleromancy record remembering the last basis per birth revision

- **D2, keep chart settings profiles as divination records.** Q10, where chart settings profiles live, put as
  "(a) records in your divination data". The same answer. Outcome: new. Phases: P2.

  Links: area natal · summary settings profiles are divination-mere records, one node per profile

- **D3, fit Chiron to JPL Horizons and ship the fit.** Q2, how Chiron is computed, put as "A. Fit
  polynomials offline to JPL Horizons positions and ship them". "AAAA"
  (2026-12-09), which also approved the option's download. The sub-question
  of the four main-belt bodies went unanswered and is read as Chiron only.
  Outcome: new. Phases: P5.

  Links: area bodies · summary Chiron ships as Chebyshev coefficients fitted to Horizons vectors; no asteroids

- **D4, ship four cited ayanamsas and a custom one.** Q4, which ayanamsas ship, put as "A. Lahiri,
  Fagan-Bradley, Raman and Krishnamurti, each cited, plus a custom entry".
  The same answer. Outcome: new. Phases: P7.

  Links: area zodiac · summary four cited ayanamsas and a custom entry; no star-anchored ones, so P7 does not wait on P9

- **D5, Hipparcos to magnitude 5 with IAU names.** Q3, which star catalogue, put as "A. Hipparcos to
  magnitude 5 with IAU names". The same answer, approving the download; the
  catalogue's terms are read and recorded before it is committed. Outcome:
  new. Phases: P9.

  Links: area stars · summary the Hipparcos New Reduction to magnitude 5 with IAU names

- **D6, place lookup as a crate here, from GeoNames.** Q1, where place lookup lives, put as "A. A
  standalone crate in this repo from GeoNames cities over 5,000 people". The
  same answer, approving the download. Outcome: new. Phases: P14.

  Links: area places · summary `crates/place-lookup` here, from GeoNames cities5000 under CC BY 4.0, movable to a stack repository

- **D7, a configurable checker budget.** Q11, how the sandboxed checker replays timing
  records, answered "Configurable budget" (2026-12-09), the second option:
  the checker's budget becomes a per-domain setting in the resident
  (Graphshell). Read as added to the first option, already built on the
  branch (F32), since the second alone ends in refusal as records grow; the
  reading was put back to Mark the same day. Outcome: refines. Phases: P10, P11, P15.

  Links: area checker · summary new or changed records are recomputed under a per-record work cap, and the resident's per-call fuel budget is a per-domain setting

- **D8, Ceres, Pallas, Juno and Vesta as points off by default.** D3's sub-question, the four main-belt bodies,
  answered "I'll take the off by default points" (2026-12-09): Ceres,
  Pallas, Juno and Vesta ship beside Chiron as points off by default, fitted
  the same way and stored at single precision so the checker stays under its
  memory ceiling, approving their Horizons downloads (about 400 KB each).
  Outcome: refines. Phases: P5.

  Links: area bodies · amends astrology-gaps D3 · summary Chiron and four main-belt bodies from Horizons fits; the four off by default

- **D9, Raman and Krishnamurti by their authors' linear rules.** D4's sub-question, how Raman and Krishnamurti are
  defined, put as "A. Each keeps its author's linear rule; Lahiri and
  Fagan-Bradley are carried by IAU 2006 precession; KP marked unchecked
  against his own table", answered A (2026-12-09). Raman is
  (year - 397) x 50 1/3 arcseconds from his *Manual of Hindu Astrology*;
  Krishnamurti is zero in 291 at Newcomb's 50.2388 arcseconds a year, and
  his receipt says the KP Reader table was not checked. Outcome: refines. Phases: P7.

  Links: area zodiac · amends astrology-gaps D4 · summary Raman and KP by their authors' linear rules; Lahiri and Fagan-Bradley by IAU 2006

- **D10, Lahiri from the 1955 report.** D4's second sub-question, Lahiri's value, put as
  "A. The 1955 Calendar Reform Committee report's 23 degrees 15 minutes 00
  seconds on 21 March 1956 at 0h TT, cited to the report", answered A
  (2026-12-09), over the Indian Astronomical Ephemeris's 23 15 00.658 (a
  0.0002 degree difference). Outcome: refines. Phases: P7.

  Links: area zodiac · amends astrology-gaps D4 · summary Lahiri anchored at 23 15 00 on 1956-03-21 0h TT from the 1955 report

- **D11, the Yale Bright Star Catalogue replaces Hipparcos.** F36's question, which catalogue replaces
  Hipparcos, put as "A. The Yale Bright Star Catalogue, 5th revised edition
  (VizieR V/50), about 400 KB, approving that download", answered "a is
  fine" (2026-12-09). Outcome: contradicts D5's Hipparcos source; D5's
  magnitude cut and IAU names stand. Phases: P9.

  Links: area stars · amends astrology-gaps D5 · summary fixed stars from the Yale Bright Star Catalogue (V/50) with IAU names

- **D12, keep P5's body defaults.** P5's defaults, put as "Chiron on in Modern
  western and off in First edition match and Traditional, the four
  asteroids off everywhere; keep that, or Chiron off by default too?",
  answered "I'll accept the recommendations for the open questions"
  (2026-12-09): kept as built. Outcome: applies D8. Phases: P5.

  Links: area bodies · draws on astrology-gaps D8 · summary Chiron on in Modern western only; Ceres, Pallas, Juno, Vesta off everywhere

- **D13, merge the checker budget into Graphshell main.** D7's Graphshell change, put as "merge
  `checker-budget` (67fc8e08) into Graphshell main and push?", answered in
  the same message (2026-12-09). Mere's domain contract still states the
  fixed 2e10 budget; that line is Mere's to change. Outcome: applies D7. Phases: P11.

  Links: area checker · draws on astrology-gaps D7 · summary per-domain fuel budget merged into Graphshell main

- **D14, the second edition gets its own prompt pack.** The headed test's
  finding that a sidereal second-edition reading closes on the first natal
  pack's "geocentric tropical placements", put as "(Recommended) a
  second-edition prompt pack whose intro names no zodiac, sealed by
  second-edition readings while first-edition readings keep theirs; or the
  views print their own sentence; or merge as is", answered "The
  recommendation" (2026-12-11). `natal-reflective-v2` keeps the first
  pack's themes and templates; its rationale describes edition 2's prompts
  instead of edition 1's limits. F15 stands: the first pack is untouched.
  Outcome: new. Phases: P15.

  Links: area natal · summary second-edition readings seal natal-reflective-v2, whose intro names no zodiac; first-edition readings keep natal-reflective-v1

- **D15, Lahiri's value is the true ayanamsa.** P7's first question (F38), put as "should Lahiri's
  published value count as the true (not mean) ayanamsa", with yes built and
  recommended, answered "sure" (2026-12-15) to this and D16 together. The
  nutation of 21 March 1956 (16.78 arcseconds) comes off the 1955 report's
  value to give the mean. Outcome: refines. Phases: P7.

  Links: area zodiac · amends astrology-gaps D10 · summary Lahiri's 1955 value is read as measured from the true equinox

- **D16, Raman and Krishnamurti apply without nutation.** P7's second question (F38), put as "should
  the Raman and Krishnamurti rules skip nutation", with yes built and
  recommended, answered "sure" (2026-12-15). Each linear rule is subtracted
  from apparent longitude as its author applied it. Outcome: refines.
  Phases: P7.

  Links: area zodiac · amends astrology-gaps D4 · summary the linear ayanamsa rules are subtracted from apparent longitude with no nutation term

- **D17, timing charts follow the natal zodiac.** P7 left transits,
  progressions, returns, synastry and composites tropical beside a sidereal
  reading. Put as "follow the natal reading (recommended): one zodiac per
  reading, and a solar return also moves, by about 20 minutes for each year
  of age; stay tropical and say so; or choose per chart", answered "Follow
  the natal reading" (2026-12-23). Saved tropical records stay as they are.
  Outcome: new. Phases: P16.

  Links: area zodiac · draws on astrology-gaps D4 · summary transits, progressions, returns, synastry and composites use the natal reading's zodiac, and saved tropical records stay

### Round 1: blocks P0, P1, P2

**Q8. How do saved readings survive a zone-database update?** Blocks P0
step 4 and shapes P2. Evidence: F12. All fixture readings carry tzdb
"2025b"; the next chrono-tz release with a newer tzdb fails them all.

- (Recommended) Tolerant comparison. v1 `validate()` recomputes as now; if
  the only difference is the `tzdb` label and the offset and instant are
  unchanged, the record validates and keeps its stored bytes. If the offset
  changed, validation fails with a message naming both labels. No stored
  byte or schema changes. v2 uses the same rule.
- Exact pin `chrono-tz = "=0.10.4"`. Simple, but D137 and D139 rule out
  exact pins, and the embedded zone data then never updates.
- Leave it and accept that a tzdb update needs a migration decision when it
  happens.

**Q5. Does Turquet's version move from 0.17.0?** Blocks P1. Evidence: the
plan adds about nine public modules. Three manifests pin `=0.17.0`; six
source files use the alias `turquet_017`; v1 supplier strings name
"Turquet 0.17.0@<commit>" and are frozen text. One source tree already
serves three editions on the strength of a bit-for-bit claim
(`Cargo.toml:93-95`).

- (Recommended) Move to 0.18.0 once, at P1. Pins become `>=0.18.0`, the
  alias becomes `turquet`, new receipts say "Turquet 0.18.0@<commit>", and
  the P0 fixtures and bit snapshot prove the old editions still reproduce.
- Stay at 0.17.0 and let new receipts differ only by commit. Fewest edits;
  the version stops describing the API.
- Move the minor version at each phase that adds a public module. Most
  precise, most churn.

**Q9. Which delta-T model before 1972?** Blocks P1. Evidence: F2. A 1 s
delta-T error moves the Moon by 0.0002 degrees and nothing else visibly;
house angles do not depend on delta-T.

- (Recommended) The Espenak and Meeus polynomials evaluated at a continuous
  decimal year, shipped as code, verified against the observed yearly table
  (Data item 4) with the measured worst difference recorded.
- Ship the observed yearly table for 1885 to 1972 (about 90 values) and
  interpolate linearly. Closer to observation by up to a second; adds a
  small data table to the engine.

**Q7. What shape does the new natal edition take?** Blocks P2. Evidence:
section 2.4. v1 returns `Err` before 1972 and `Unavailable` for unknown
time, and R1 freezes both.

- (Recommended) A new record, `cleromancy.natal-reading/v2`, self-contained,
  with inputs, facts and interpretation as separate fields. v1 records stay
  readable and show beside v2 records in the list.
- A fourth optional receipt on the v1 record. Keeps one record kind, but a
  pre-1972 or unknown-time birth would need the v1 outcome to change for
  inputs it now refuses, which R1 forbids as written.
- Both: the new record, plus a one-way "re-seal as v2" action for existing
  v1 readings that creates a new v2 record and leaves the v1 record alone.

### Round 2: blocks P2, P5, P7

**Q6. Where is the explicit UTC offset stored?** Blocks P2. Evidence:
`BirthFacts` has no offset field and lives in Dramatis (MPL-2.0); its
`timezone` is a free non-empty string that Cleromancy parses as an IANA id.

- (Recommended) In Cleromancy: the `time_basis` input of each v2 reading,
  plus a small Cleromancy record, `cleromancy.civil-time-basis/v1`, keyed by
  birth resource revision, that remembers the last basis so the form can
  offer it. No cross-repository change. Other applications do not see it.
- In the reading only, with nothing remembered. The person re-enters the
  offset for each new reading.
- Propose a `dramatis.birth-facts/v2` with an optional offset and source, in
  the Dramatis repository. Every consumer of birth facts then shares it.
  This is a cross-repository change and widens scope.
- Write the offset into `BirthFacts.timezone` as text such as
  "UTC+05:53:28". Dramatis accepts it today; it overloads a field other
  consumers read as an IANA id.

**Q10. Where do settings profiles live?** Blocks P2. Evidence: section 2.5;
`DOC_README.md` says Cleromancy's data is its domain's mere with no
app-local copies; sync consent is the one device-local file
(`src/sync_settings.rs`).

- (Recommended) Records in the divination mere, one node per profile. They
  travel with the person's data and can be linked to readings.
- A device-local JSON file beside `sync-settings.json`. Simpler; profiles do
  not follow the person to another device.

**Q2. How are Chiron and other minor bodies computed, and which ship?**
Blocks P5. Evidence: no minor-body position code exists. Chiron's period is
about 50 years with perihelion near 8.5 AU; it is strongly perturbed by
Saturn and Uranus, so fixed elements drift by degrees over a century.

- (Recommended) A. Fit Chebyshev polynomials offline to JPL Horizons
  heliocentric vectors (Data item 2a) and ship the coefficients as a data
  file. Expected error under 0.001 degrees. About 60 KB for Chiron. Fast at
  run time and in the wasm validator. The shipped data comes from the same
  authority that verifies it, so the cohort check tests the fit and the
  apparent pipeline, not the orbit.
- B. Integrate at run time from published osculating elements (Data item
  2b) with Sun and planet perturbers from VSOP87. No bulk data: about ten
  numbers per body, and any numbered body can be added. Each query
  integrates from the element epoch, which costs seconds for dates a
  century away, and the wasm validator pays that on every validation.
  Expected error a few thousandths of a degree, to be measured.
- C. Run the option B integrator offline as maintainer tooling, fit its
  output, and ship that table. No external bulk data is shipped, the engine
  stays independent of the authority that checks it, and run time is as
  fast as A. It is the most work.

  Which bodies: Chiron only, or Chiron with Ceres, Pallas, Juno and Vesta.
  Under A or C the four main-belt bodies add roughly 400 KB each because
  their short periods need more segments.

**Q4. Which ayanamsas ship as named choices?** Blocks P7. Evidence: every
definition here is a reference epoch and a value, so each costs one
constant and one citation; a custom entry is always available.

- (Recommended) Lahiri, Fagan-Bradley, Raman and Krishnamurti, each cited
  to its primary publication, plus custom.
- Lahiri and Fagan-Bradley only, plus custom.
- The four above plus star-anchored definitions (true Chitra with Spica at
  180 degrees, and similar). These need the P9 catalogue and a second
  evaluation path, and would make P7 depend on P9.

### Round 3: blocks P9, P14

**Q3. Which star catalogue?** Blocks P9. Evidence: Data item 7. The
astrological need is a few hundred named stars with positions and proper
motions good to an arcsecond over two centuries.

- (Recommended) Hipparcos New Reduction subset to magnitude 5 with IAU star
  names. Best astrometry, about 1,600 stars, about 150 KB. Its terms are a
  citation requirement and no formal open licence, which must be read and
  recorded before commit.
- Yale Bright Star Catalogue, 5th edition. 9,110 stars, long in the public
  record, FK5 positions good to the need here, names less systematic.
- A Wikidata extract. CC0, the cleanest licence; uneven values that would
  need checking star by star.
- A hand-entered table of about 60 traditional stars, each value cited.
  Smallest and fully reviewed; the person cannot add stars beyond it.

**Q1. Where does place lookup live, and from what data?** Blocks P14.
Evidence: no geographic gazetteer exists in the stack; `dramatis/crates/gaz`
resolves handles. Turnstone's daily sky also needs an observer place, so a
second consumer is foreseeable.

- (Recommended) A new standalone crate in this repository,
  `crates/place-lookup`, with no Cleromancy dependency, built from GeoNames
  cities with population over 5,000 (CC BY 4.0, about 68,000 places, about
  3 MB shipped). It can move to a stack repository unchanged when a second
  consumer adopts it.
- The same crate created directly in a stack repository (Mere beside
  `personal-facts`, or Graphshell). Shared from the start; a cross-repository
  change now.
- The same crate here, built from Natural Earth populated places (public
  domain, about 7,300 places, under 1 MB). No attribution duty; many
  birthplaces will be missing.
- GeoNames cities over 1,000 (about 160,000 places, about 7 MB shipped) in
  either home. Best coverage, largest binary.

### Round 4: blocks merging P10 and P11

**Q11. How does the sandboxed checker replay timing records?** Blocks
merging P10 and P11. Evidence: the wasm authority validates the complete
candidate on every save under the resident's fixed budget of 2e10 fuel a
call (about 1 s). Measured by `tests/timing_guest_cost.rs` (2026-12-09): a
natal v2 reading 1.4e8, one over an unknown birth time 4.4e9, a secondary
progression at 25 years 2.5e9 and at 90 years 7.6e9; a default transit
search (30 days, ten bodies) trapped the guest alone before F32's changes
and now costs 9.8e9 to 1.15e10. Under whole-graph replay every stored
record is recomputed on every save, so five window readings, two searches
or about 140 natal readings refuse every later save. Option 1 is built
provisionally on the branch (F32) for natal v2 and timing records.

- (Recommended) The guest claims the before/after check. The whole-graph
  pass checks structure, identities and references; the before/after pass
  recomputes only records that are new or changed. Each timing record is
  held to a work bound when sealed, so one record always fits a call.
- Keep whole-graph replay; make the budget a per-domain setting in the
  resident (Graphshell) and make searches cheaper. Growth still ends in
  refusal, later.
- The checker verifies timing records' identities and references only; the
  app recomputes their facts natively.
