# Receipts: fortune teller plan

## 2026-11-13

### misaki lexicons

- Inputs: `misaki-us_gold.json` (3,000,469 bytes) and
  `misaki-us_silver.json` (3,099,517 bytes) as embedded in the `loqui-g2p`
  0.4.0 crate source, which its NOTICE says are misaki 0.9.4 unmodified.
  Keys lowercased; an entry with part-of-speech variants uses its default.
- Loaded: gold 89,359, silver 93,361, in both 4,321.
- Gold: 36,916 words in CMUdict, 52,443 not (17,953 of those in
  LibriSpeech). Against CMUdict 77.9% exact, 4.0% phone error; against
  Wiktionary US on CMUdict words (26,784) 79.8%, 3.7%; on non-CMUdict words
  (13,882) 68.4%, 5.6%; against LibriSpeech on non-CMUdict words 53.7%,
  9.4%. Primary stress on the same vowel as some CMUdict variant: 35,314 of
  36,771 (96.0%).
- Silver: 14,303 in CMUdict, 79,058 not (11,372 in LibriSpeech). Against
  CMUdict 85.8%, 2.8%; Wiktionary on CMUdict words (5,282) 88.9%, 2.3%; on
  non-CMUdict words (4,280) 73.3%, 5.4%; against LibriSpeech 69.6%, 6.3%.
  Primary stress: 13,879 of 14,302 (97.0%).
- WordNet single words 68,869, not in CMUdict 36,701: in gold 21,134
  (57.6%); gold or silver 24,049 (65.5%). CMUdict + gold 53,302 (77.4%);
  + silver 56,217 (81.6%); + LibriSpeech 57,934 (84.1%).

### Guesser trial

- Harness: a scratch Cargo project at `Code/testing/soothsayer/g2p-trial/`
  (source, `words.txt` and `out.tsv` kept; build output removed) depending
  on `grapheme_to_phoneme` 0.1.0 and `loqui-g2p` 0.4.0 from crates.io.
  Neither has a build script. Release build; 45 s to run both over the list.
- Word list: LibriSpeech-only words also in Wiktionary US, letters only:
  11,036. Scored as in the yardstick below; loqui's phonemes mapped from its
  misaki symbols first. 11,029 words scored.
- All words: LibriSpeech 52.0% exact, 11.7% phone error;
  grapheme_to_phoneme 43.7%, 18.2%; loqui-g2p 65.2%, 7.8%.
- 7,840 of the words are keys in loqui's `misaki-us_gold.json` or
  `misaki-us_silver.json`. On the 3,194 that are not: LibriSpeech 44.7%,
  15.7%; grapheme_to_phoneme 39.7%, 20.6%; loqui-g2p 48.0%, 15.1%.
- LibriSpeech and grapheme_to_phoneme agree on 5,039 words: 75.1% exact,
  5.8% phone error there. On the 5,993 where they differ: LibriSpeech
  32.6%, 15.6%; grapheme_to_phoneme 17.3%, 26.4%.

### LibriSpeech against CMUdict

Words lowercased, alternates folded. cmudict 125,929 words; librispeech
200,000. In both 66,016: at least one identical pronunciation 64,005 (97.0%);
every librispeech pronunciation present in cmudict 63,498 (96.2%). Only in
librispeech 133,984 (3.7 MB as text); only in cmudict 59,913.

### Wiktionary yardstick

- Inputs: `eng_latn_us_broad.tsv` (2,875,614 bytes, 106,931 lines, SHA-256
  `f304b8f0565466e8abfe4c04a30d99421e1590d2aa17c4a08ebfa5942c587e75`) and
  `eng_latn_uk_broad.tsv` (2,915,740 bytes, 106,688 lines, SHA-256
  `f8ca476aa2e96cb22cafbf9099d689b5902a9d321579055081909b2eeafa1b8d`) from
  `CUNY-CL/wikipron` at `d282e848a2`. Kept at
  `Code/testing/soothsayer/wikipron-d282e848/`.
- Method: IPA mapped to stressless ARPAbet by a one-off table (218 US and 250
  UK lines had a symbol outside it and were skipped); ER written as AH R on
  both sides; edit distance per word, best pair of listed variants; phone
  error is total edits over total reference phones. The script was not kept.
- Loaded: Wiktionary US 79,220 words, UK 79,801.
- Against Wiktionary US: CMUdict words 34,963, exact 82.1%, phone error
  3.6%; LibriSpeech words also in CMUdict 30,721, 84.1%, 3.2%;
  LibriSpeech-only 11,130, 51.9%, 11.8%; the WordNet words among those
  5,220, 53.3%, 10.0%.
- Coverage of WordNet single words (68,869): not in CMUdict 36,701, of which
  Wiktionary US 9,972, US or UK 11,248; in neither CMUdict nor LibriSpeech
  23,126, of which US 4,752, US or UK 5,358. CMUdict + Wiktionary US 61.2%;
  + UK 63.0%; + LibriSpeech 74.2%.

## 2026-11-11

### Turquet wasm compile check

`cargo check --lib --target wasm32-unknown-unknown --locked` in
`crates/turquet`, debug info off: finished clean in 1m 19s with six lint
warnings. The build output it left was removed afterwards.

### WordNet size and CMUdict coverage

- Input: `english-wordnet-2025.xml.gz` from the `2025-edition` release of
  `globalwordnet/english-wordnet`, 11,363,503 bytes, SHA-256
  `9ca6d1dcb75f822fdd66617f7d9da48142ace38dd544d6ad5e2feca1674ad3fe`;
  89,237,271 bytes unpacked. Kept at `Code/testing/soothsayer/oewn-2025/`.
- Pronunciations: `knot-editor/crates/mora-cmudict/data/cmudict.dict`,
  125,929 distinct words after folding alternates.
- Method: a one-off line scanner over the XML, lemmas lowercased; a single
  word is covered if it is in the dictionary, a phrase if every alphabetic
  part is. The script was not kept.
- Output:
  - lemmas 127,311; single plain words 68,869, covered 32,168 (46.7%);
    phrases and other forms 58,442, covered 43,834 (75.0%); overall 76,002
    (59.7%).
  - synsets 107,519; synset relations 234,810; sense relations 120,254.
  - integer-coded graph JSON 5.8 MB raw, 1.6 MB gzip; pronunciations needed
    34,459 words, 1.0 MB raw, 0.3 MB gzip.
### Second pronunciation sources

- `english_us_arpa.dict` from the `dictionary-english_us_arpa-v3.0.0` release
  of `MontrealCorpusTools/mfa-models`, 7,186,498 bytes, 208,651 lines,
  SHA-256 `e8c6c7b036ae2b7c78d2768b8dc6b1f9359175b842956d00b48c53c9c332e6b0`;
  199,860 distinct words. Removed after D33 chose the other source.
- `librispeech-lexicon.txt` from `openslr.org/resources/11/`, 5,627,653
  bytes, 206,508 lines, SHA-256
  `d722bc29908cd338ae738edd70f61826a6fca29aaa704a9493f0006773f79d71`; 200,000
  distinct words. Kept at `Code/testing/soothsayer/librispeech-lexicon/`.
- Same method as the coverage run above. Single words covered, of 68,869:
  cmudict 32,168; mfa 41,307; librispeech 41,366; cmudict+mfa 45,715;
  cmudict+librispeech 45,743; all three 45,743. Phrases covered, of 58,442:
  43,834; 46,105; 46,210; 47,901; 47,916; 47,916.
- Controls: "cat" and "soothsayer" present in all three; "gargle",
  "expository", "conjunct" absent from cmudict and present in the other two.
- 23,126 single words in none of the three.

- Control for the first run: `grep` on the dictionary file confirmed "gargle", "expository" and
  "conjunct" are absent, while "conjunction" and "insert" are present.

## 2026-12-13

### Walk-in identity and reaction probes

Published Soothsayer `5b784301aa67808e365ae0e374b3e727ecdbe312`. Ran the JS
functions under Node 24.11.0 with their published JSON inputs. These are
function probes, not observations of players or a headed playtest.

- `web/reading-world.js`: call `generatedClient(i, defaults)` with
  `web/customer.json` for each integer in 0..65535 inclusive. Group by
  (name, sceneId): 50 combinations. Each of ten names held all five jobs.
  Seeds 0 and 1 give Baxter with the postcard under distinct IDs. Every
  result carries age 58 and taste "A steady rhythm" from Nell.
- `web/nell-reactions.js`, `web/walk-in-reactions.js`: for each of five
  scenes, three voices and five relations, pass both ordered finds to
  `pairReaction` as bare phrases, taking the Cartesian square of money,
  promise, doubt, resolve, change, work, time, choice, trust and bicycle.
  Include repeats. The last two classify as strange. Of 7,500 trials:

  | Recognized finds | Delighted | Curious | Puzzled |
  |---|---:|---:|---:|
  | 2 | 3840 | 960 | 0 |
  | 1 | 1920 | 480 | 0 |
  | 0 | 0 | 0 | 300 |

  With a recognized find, Pull against yields curious and the other four
  relations delighted. This isolates the mood rule. Real selections can
  supply definitions and broader concepts instead.
- Flatten the 78 cards of `web/tarot-deck.json` into upright and reversed
  records. Of 156 records, 62 carry trust. Count records sharing at least
  one tag with the situation: bread 82, postcard 94, record 106, key 82,
  clock 60. These are direct overlaps, not reachability through WordNet.

### Shared help and causal claims

Design probe only. Ran `node cover-obligations.cjs` in
`Code/testing/soothsayer/design-review-2026-12-13/`. Synthetic one-window
projects inspired by the five walk-ins and Nell: mind the stall, cover a
shift, meet the roofer, water the garden, collect a part, staff the counter.
These helper assignments are not facts in the published booth.

Number six tasks and six helpers cyclically. Task i can use helper i or
i+1. Each helper can take one task. For each proposed booking i with
helper i free, enumerate all 31 nonempty subsets of the other tasks due
and 32 subsets of the other helpers already busy. Search for a simultaneous
assignment of all due tasks before and after taking helper i.

- Of 5,952 cases, 2,784 were infeasible beforehand. Of the remaining
  3,168, 1,488 had no shared helper with the booking, 696 shared one but
  could still cover all promises, and 984 lost feasible cover.
- Of the 984, 696 blocked an individual task. In the other 288, each task
  still had an option on its own. Removing dispensable tasks left conflicts
  of size 2, 3, 4 and 5 in 204, 60, 18 and 6 cases respectively.
- Controls: tasks 4 and 5 due, booking helper 0. Everyone free: both
  covered. Helper 4 busy: each now needs helper 5. Helper 5 busy instead:
  task 5 loses its last option. Both busy: already infeasible. All passed.

This tests a causal filter for a scarce resource, not the frequency of
interesting stories, quality of dialogue or a running community.

### Cosmograph social readings

Compared published Soothsayer `5b78430` with Isocosm source at
`2e438b297cc8c616da67c23dcbea5d6749216e7f` using Git objects, not the
concurrent Isocosm index. The Mill Ford quick-start pack has six authored
founders, four dwellings and three sites. The booth is a Rust cdylib for
`wasm32-unknown-unknown` with three direct dependencies and a JS front end.
Cosmograph is a Rust library with society on by default. It includes world,
spatial and history dependencies; this comparison does not establish size
or target compatibility.

Ran a temporary copy of the existing local Cosmograph library test binary
(`3904867debc9e521`, SHA-256
`1095DD8315E7200A7B38EFA95AEDACAD0E35C3F3EFE02500F1EDECE18D1BABA3`)
with filters `social::` and `knowing::`, one test thread. Three social
ladder tests passed: read-only queries, quick-start replay with equal hash
and readings, and settlement tiers. 859 filtered out. No knowing tests
matched. This native binary is not pinned to the inspected commit. Not a
Soothsayer integration test. Removed the copy after the run.

## 2026-12-15

### Offline booth and direction

The M4 checkout and upstream main matched `booth-preview-v0.3.0`,
`5b784301aa67808e365ae0e374b3e727ecdbe312`. The two earlier tags point
to `9ac1fac` and `a877d68`. The Windows checkout had an untracked README
and no history. Preserved it and brought main into the same checkout.
M4 `dist/soothsayer.html` and the existing Windows copy under
`Code/testing/soothsayer/design-review-2026-12-13/` share SHA-256
`8483b73646c0d901ee4e7fb3da7b031363daafa6f2aa6083f434fc656aaa0ec9`.

Playwright, headless Chrome, local file in a fresh browser context.
Checked 78 distinct card IDs with different nonempty texts for upright
and reversed. Shuffled and revealed Nell's pair and a seven-card walk-in
(`?client=00000001`). The spread locked on reveal. Used each card's
first available cloud word. Tried all five links on the pair; the chain
disabled delivery until all six links were set. Delivered, opened the
breakdown and reloaded each. The main reply and all breakdown entries
matched, including the six chain replies. No page errors. The initial
driver missed the required shuffle and then the collapsed breakdown;
corrected both interactions for the passing run. Tested the existing
offline artifact, not a rebuild or a live Reddit post.

Two pair previews, “silence leads to fear” and “recovery leads to looking”,
both advised asking about rent. In Node, called `nellPairReaction` with
synthetic finds (phrase, definition) = (promise, a promise) and
(silence, quiet), then reversed them. For each of `leads`, `shelter` and
`transform`, everything after the quoted pair was identical. Control:
replacing silence with (change, a change) gave two recognized concerns;
reversing `leads` then changed the appended concern line but kept the
rent suggestion. These are function inputs, not claims about which
WordNet paths a particular hand offers.

## 2026-12-16

### Clock reading, timing and false matches

Used the same v0.3.0 offline file as above. Loaded the embedded WebAssembly
in Node. For each UTF-8 line, cleared the scan input, pushed each byte
and called `scan_input_fit`. “The time is yours to set.” scored 66, as
did capitalizing YOURS, adding a comma after yours or inserting a spaced
dash there. “The clock is yours to set.” also scored 66.
“The hour is yours to set.” scored 71. “You set the time.”
scored 75; “Set the time.” scored 0. “The time is blorptazz to set.”
returned −1 (unavailable). These are text scans, not heard performances.

Decompressed the embedded WordNet graph. Of the 15 nodes listing “time”,
10 are nouns. Compared the definitions with the 2025 XML. In Node,
used `generatedClient(6, {})` (Baxter, clock), the verb “set” meaning
“decide upon or fix definitely” and each noun sense of “time”. Supplied
both finds with their actual `meaningContext` including broader words.
Called `pairReaction` with the same `leads` relation throughout.
Nine gave identical mood, cue and line, including clock reading
(`oewn-15154879-n`), suitable moment (`oewn-15270326-n`) and prison term
(`oewn-15249488-n`). Only the fourth-coordinate sense differed.
This isolates sense handling in the reaction function. The pair is not
a parse of the scanned sentence. Neither probe tests the proposed judge.

### Twelve words

Windows, Python 3.11.14, Node 24.11.0. From `repos/soothsayer`:

```text
python scripts/word_study.py ../../testing/soothsayer/oewn-2025/english-wordnet-2025.xml.gz ../../testing/soothsayer/wordnet-100x12
node --test scripts/study/graph.test.mjs
```

Local outputs in that directory: `twelve-words.html`, `draws.json`,
`report.json` and `study.gz`. Repeat report SHA-256
`a514073c3b4cc859b8484f06c0cf6c57ab50fbe4ebc5786a1b90bdf5e1a6d832`.
OEWN 2025 gzip SHA-256
`9ca6d1dcb75f822fdd66617f7d9da48142ace38dd544d6ad5e2feca1674ad3fe`.
The first three arrays recoded as compact JSON matched all 15,343,280
uncompressed bytes of the v0.3.0 booth graph. The additional arrays
hold XML synset IDs and ILI references. 104,335 of 107,519 synsets
have an ILI of the form i + digits. This measures identifiers only.

Seed 20261216, Python Random.sample on the 128,009 unique written
forms in source order. Twelve without replacement per draw, independent
draws with repeats allowed. Of 1,200 positions, 502 contained whitespace,
228 had multiple senses; 1,190 different forms appeared. Unweighted by
frequency. Full graph: 234,810 synset arcs plus 120,254 lexical arcs,
26 relation types. Treat synonyms in one synset as zero distance and
retain specific lexical endpoints. No jump between homographs. For each
of 13,200 ordered pairs, breadth-first search from all source senses to
all target senses, counting tied shortest arc sequences. Collapse to
6,600 pairs using the shorter reachable direction for the map.

| Same draws | Reachable pairs | Median steps if reached | Ordered distances equal to reachable baseline |
| --- | ---: | ---: | ---: |
| All | 6,366 | 8 | 12,296 |
| Remove exemplifies and inverse | 6,333 | 8 | 7,124 |
| Block intermediate vertices with ≥22 outgoing arcs (1,141, top 1% with ties) | 3,754 | 12 | 185 |
| Remove hypernyms and hyponyms | 1,182 | 8 | 680 |
| Only the first synset in XML order at each endpoint | 6,269 | 8 | 10,130 |

All links: shortest pair distances 2–15, 90th percentile 10. At two
steps 90 draws had zero lines. At seven steps 2,904 pairs connected.
At seven and eight steps all 100 sorted neighbor-count vectors were
distinct. At fifteen, 76 complete graphs and four distinct vectors.
Different vectors prove different shapes; identical vectors are not an
isomorphism test. These depths describe this sample, not tuning targets.

For 115 target positions in 74 draws, intersecting the sets of possible
end senses of all reachable incoming shortest routes gave an empty set.
Draw 94: crenelation → fort → sconce needs the small-fort sense; willow
→ textile machine → machine → device → support → bracket → sconce uses
a lighting sense. These are alternative readings. No shared life event
was inferred. In draw 30 the two-step route between communalise and
synthesize depends on orthography, including the synonym synthesise.

Three Node tests passed (ties, cycles, lexical endpoints, filters, reverse
direction, sense separation and unknown input). Headless Chrome: checked
all 100 maps at 1280, 375 and 320 CSS pixels, endpoints, reverse, route
paging, raw neighbor traversal and back, conflict inspection, custom input,
duplicates, unknown forms and a zero-step synonym. Initial wide and narrow
captures showed lines crossing right labels; corrected the grid boundary
and rechecked both visually. No simulator, biography, other language or
live Reddit session is exercised here.

### A hundred lives

Soothsayer `ada597a`, Python 3.11.14, Windows. Ran `scripts/lives/build.py`
on the same OEWN 2025 archive and unchanged `wordnet-100x12/draws.json`
(seed 20261216, SHA256
`283263315b77655c32ca2c0ff373decec36b85de21018d36cbd96cdd12b739c8`).
Local outputs under `Code/testing/soothsayer/hundred-lives/`:
`hundred-lives.html`, `.md`, `.json`. JSON SHA256
`e12901bdada0489bcda951da3cf221fb98ce3a5b3457a53a9215446c2e8db05c`.
See Soothsayer README for repeat commands.

Compared 6,600 pairs. 1,182 had a meeting within the bounded search.
The writer takes an unordered hand and its evidence. It receives
neither a requested plot nor a draw number. It uses reusable English
rules and deterministic choices, without a model call. It returned
100 distinct names and accounts, 13 primary work types, 15 kinds of
turn and 58 distinct closing questions. 23 accounts used another
disjoint trail. Five used a second sense. Concrete entries per life:
2 (one account), 3 (69), 4 (30). Including indirect cues:
3 (42 accounts), 4 (56), 5 (2).
All twelve spellings seed the choices.

`scripts/lives/check.py` with PYTHONHASHSEED 425 reversed the hands
and their entries. After restoring folio order all three files matched
byte for byte. Checked retained arcs, source senses, references, unused
entries and the empty-graph refusal. Withheld just the selected pair
at fixed seed and costs: 99 changed accounts, 75 changed primary work
types, 68 changed turns, 72 changed final questions. Draw 86 lost its
only pair and produced no alternative. In 94 the two senses of sconce
became a surveyor's misunderstanding. Removing the crenelation/sconce
pair produced a photographer turned teacher. The willow detail in
the original is a separate recollection, not evidence that a textile
machine stood at that site.

Early runs overused promises and treated antibiotics as model shop
goods. Revised general selection and object rules and reran the full
collection. The corpus informed these revisions; it is not held out.
Work and collaboration still recur. Draw 3 uses the basketball sense
of paint as a survey landmark without explaining it. Checks establish
evidence dependence, not narrative coherence or player preference.

Headless Chrome at 1280, 375 and 320 CSS pixels: all 100 primary
accounts and comparisons checked for fit, folios, selection, tags,
trails and questions. Exercised search, empty results, next, keyboard,
index, mobile picker and a direct link. Inspected wide and narrow
screenshots. No network requests or page errors. These are standalone
reader results, not gameplay or consultation scoring evidence.

### Whole-hand comparison

Soothsayer `2cade7e`. Used the exact draw archive and first book above
(same SHA256s) with the pinned OEWN 2025 archive. See “Compare lives
from the whole hand” in the Soothsayer README. Local reader, JSON and
Markdown: `Code/testing/soothsayer/lives-compared/lives-compared.*`.
JSON SHA256 `99f2b6a088fc2826a4b813b76cd4318a114991bec2b7d291243b49179d000924`.

The writer gets source entries and lexical evidence. Only after generation
are the original number, name and first account joined for comparison.
The same bounded search found 3,942 shared references; 370 of 1,200
positions reached none. It retains one route per word per reference.
The solver prunes competing sets of statements by word footprint, clause
count and semantic domain, not an exhaustive optimum. English affordances,
costs, dependency rules, state changes and sentence forms are authored.
The generator takes no model output, story prompt or draw-specific rule.

First book: 329 concrete entries (including intermediate subjects,
excluding optional indirect cues), 246 on its selected pair paths.
Second: 530 direct roles and 84 clues to intermediate concepts, 614
total, 265 on retained paths. 77 draws increased on direct roles alone.
Including clues, 92 increased, six tied and two decreased. The new range
was 2–10. Counting only entries on retained paths: 40 increased, 27
tied, 33 decreased. A path counts actual shared senses, not a claim
that each edge is narratively useful. 74 visitors used shared references,
12 used one shared by at least three selected entries, 30 used a verb
frame or role annotation. 41 had a main change affecting several practices.
Of 313 selected propositions, 243 started with the ordinary English
grammar; those could also receive support from paths.

At fixed seed, removing all shared references while retaining lexical
classes, frames and roles changed 69 sets of facts and 51 questions.
Removing each word separately changed 614 fact sets, 227 kinds of main
change and 378 question strings. Options and random-stream consumption
can still change. These are sensitivity tests, not measures of meaning.
100 distinct accounts; mean length before the question fell from 108
words to 52. Distinct question strings rose from 58 to 97, including
noun substitutions. Ten kinds of change, 29 about contact.

Draw 94 used nine entries, four on shared paths. The correspondence
between commandant, crenelation and sconce supports the verb garrison.
Removing mahogany-red changes a detail but not the question; removing
Friuli changes both the kind of change and the question. Draw 64 used
two entries, with an unexplained habit of hovering. In 66 ordinary
breathing became a past habit. Earlier runs treated saving money as a
paid service and a building as portable. Revised general role filters
and reran. These draws informed development, not held-out evaluation.

Python 3.11.14: `compare.py` then `check.py` with reversed draws and
entries, PYTHONHASHSEED 193. Fixed the checker to read verb entry frames
from the sense rather than only from the shared action map. Confirmed
source senses, frames, roles, paths, byte-identical replay of all three
files, and rejection of a removed role. Ruff passed. Headless Chrome
at 1280, 375 and 320 CSS pixels: all pairs, questions, word counts,
trails, expanded tables and layout; exercised search, filters, empty
results, overview, keyboard, direct link and jump. Inspected screenshots;
no external requests or page errors. No booth or simulator integration.
