# Current state against the vision

What the platform actually is today, measured against [[lat.md/product/vision]], capability by capability.

> The assessment the vision asked for: what is complete, what is partial, what is a prototype, what is missing, and where the architecture fights the direction.

## How this was assessed

Every claim below was read in the source at the current commit, not recalled.

| What was read | Where |
| --- | --- |
| the Rust core, command by command | `crates/drill-core/src/` — `lib.rs`, `target.rs`, `trajectory.rs`, `catalog.rs`, `geometry.rs`, `dictionary.rs`, `exercise.rs`; `src-tauri/src/` is the thin Tauri wrapper over it |
| the frontend, component by component | `vendor/chimera-vocal-synth/src/ui/` — `drill/`, `store.ts`, `transport.ts`, `attempt.ts`, `mic.ts`, `contract.ts`, `items.ts` |
| the data contract in both languages | `vendor/chimera-vocal-synth/src/ui/contract.ts`, `schemas/target-spec.schema.json`, `crates/drill-core/src/target.rs` |
| the engine's language support | `vendor/chimera-vocal-synth/crates/chimera/src/phonetics/`, `vendor/chimera-vocal-synth/docs/language-front-ends.md` |
| the graph's own record | `lat.md/` — `plans/work-plan.md`, `product/`, `architecture/`, `specs/`, `qa/` |

Absence was established by search, not by assumption: the whole repository was searched for
`rusqlite`, `sqlx`, `diesel`, `CREATE TABLE`, `sqlite`, `ctc`, `wav2vec`, `align`, `mfa`, `whisper`,
`onnx`, `localStorage`, `sessionStorage`, `indexedDB`, `syllab`, `lesson`, `exercise`, `dictionary`,
`language`, `accent`, `tone`, `mora` and `pitch accent`, and each of those searches is reported as
a finding below.

`rusqlite`, `sqlite` and `CREATE TABLE` now hit, in the Rust core's learner store
([[lat.md/architecture/store]]), which **T1.5** built. The findings below are read against that
store and against the frontend, which still does not call it.

## The status vocabulary

Four states, used consistently in this document.

| Status | Meaning |
| --- | --- |
| **Complete** | implemented, and it does what the vision asks of it — not merely that it exists |
| **Partial** | works for the English single-word drill, but the language-independent or general form is missing |
| **Prototype** | runs and demonstrates the idea, but it is a stand-in for the mechanism the vision requires |
| **Missing** | not built; no code, no data, no contract |

A fifth state appears in this repository and needs naming, because the graph describes things that
are not built: **described, not built**. The architecture documents list a Python scoring service
([[lat.md/architecture/scoring-service]]) that has no code. It is a design, and this document treats
it as a design. The SQLite store is no longer in this state: **T1.5** built it, in the Rust core
([[lat.md/architecture/store]]).

## The foundation, capability by capability

The vision's Section 2 describes the existing foundation. Here is what the code does.

| The vision says the platform has | Status | What the code does |
| --- | --- | --- |
| IPA-based mouth and articulation visualisation | Complete | `AnatomyView` draws the live track frame during playback, so the mouth cannot disagree with the sound (`AnatomyView.tsx:140-147`); at rest it draws the neutral articulation patched with the focus phone's coordinates (`store.ts:370`); the IPA glyph follows the playhead (`mouthIpa.ts:18-27`) |
| Reference pronunciation playback | Complete | the target is rendered in Rust and comes over Tauri IPC (`store.ts:232`, `src-tauri/src/trajectory.rs:17-28`), played in the browser with Web Audio; no WASM anywhere in the bundle |
| Audio scrubbing | Complete | the scrubber holds a phone open under the hand and crossfades between carriers, with the voice alive throughout (`scrub.ts`, `transport.ts`, `store.ts:513-550`) |
| Pausing | Missing | there is no pause action anywhere in the kept frontend; `transport.ts` exposes play, blend, release, scrub-end, stop and volume, and nothing that holds a position |
| Slowing down | Partial | implemented as a **re-render** at half rate, not a resample (`store.ts:164`, `store.ts:481-498`); `transport.ts` contains no `playbackRate`, so nothing in the browser is ever slowed |
| Recording the learner | Complete | `getUserMedia` plus a `ScriptProcessorNode` capture, kept in the browser (`mic.ts:43-118`) |
| Comparing the learner with the reference | Partial | only the focus vowel is compared, acoustically, against the **model's** calibrated vowel table (`attempt.ts:111`, `attempt.ts:121`, `attempt.ts:139-170`) — not against native speakers, because no native norms exist |
| Recognising the consonants and vowels the learner produced | Prototype | `attempt.ts` measures **vowels only** (`attempt.ts:111`); consonants are enumerated but never measured (`attempt.ts:97-106`); there is no phoneme recognition, no CTC, and no alignment against the target's phone timeline — the capture's voiced stretches are paired to the plan's vowels by ordinal position after ranking them by length (`attempt.ts:126-128`, `attempt.ts:137-138`) |
| Replaying a section | Partial | replaying the learner's own last attempt exists (`store.ts:579-587`); replaying a **section of the target** does not |
| Looping a section | Missing | the only loop in the code is the internal grain loop inside a held phone's buffer (`transport.ts:86-92`); there is no loop control for a learner |
| Suggestions for articulatory adjustments | Prototype | the drill displays the **target's** dominant articulators and their coordinates (`TargetScreen.tsx:115-149`); no code turns a learner measurement into a suggestion; the nearest thing is `closestOther` (`attempt.ts:167`), which names a competing **vowel**, not an articulator to move |
| Visualising syllables | Missing | no syllable view exists; the only syllable code in the tree is the engine's `syllables.rs`, which the app never calls |
| Identifying which sounds need stress | Missing | `stress` is in the contract (`contract.ts:46`) and in the Rust type (`crates/drill-core/src/target.rs:142`), and the drill UI never reads it — the search for `stress` across `src/ui/drill/` returns nothing |

**The honest reading.** The vision describes the foundation as already present. Four of its
thirteen claims are exactly true, five are narrower than described, and four are absent. The
foundation is real and working — the visualiser, the playback, the scrubber, the recorder and the
vowel comparison are all shipped — but the syllable visualisation, the stress display, the pause,
the loop and the articulatory suggestion are described in the vision and do not exist in the code.

## The three pillars

The dictionary is built. The other two have no implementation.

| Pillar | Status | Evidence |
| --- | --- | --- |
| **Personal pronunciation dictionary** | **Partial** | the corpus is built: the store holds the dictionary's tables at schema version 3 ([[lat.md/architecture/store]] → *The word corpus*), the drill writes every attempt to it (`vendor/chimera-vocal-synth/src/ui/store.ts`, through `src/dictionary/attemptWriter.ts`), and the words screen reads it (`src/dictionary/`). What is missing is the **score**: the scoring service does not exist and the native-speaker norms do not exist either, so the record shows the *measurement* — what the learner produced against the target's phone sequence — and the five sub-scores, the reference distributions and the provider's confidence are fields the contract carries and nothing fills yet. The scorecard's own contract now carries `confidence`, `limitations` and `intelligibility` ([[lat.md/specs/scoring-spec]]), so the producer is built against the right shape when it is written |
| **Exercise runtime** | Partial | the perception template exists — a minimal pair is played, the choice is scored against the exercise's own answer key, and the run is stored as a session (`crates/drill-core/src/exercise.rs`, `src/exercise/PerceptionExercise.tsx`). The production and application templates do not: the drill is still the drill, with one hardcoded target and no rubric |
| **Curriculum system** | Missing | the curriculum exists as prose in [[lat.md/product/curriculum]] and as the hardcoded array `DRILL_ITEMS`, which is derived into `FOCUS_PHONES` (`items.ts:106-115`). There are no prerequisites, no levels and no recommendation logic. The corpus's own **review schedule** and its **recurring-sound detector** are the first pieces of scheduling in the app, and they schedule words and sounds rather than lessons ([[lat.md/architecture/store]] → *The word corpus*) |

The drill keeps one in-memory `attempt` slot in the frontend store (`store.ts:123`), overwritten on
every recording (`store.ts:576`). The durable
attempt history now exists in the Rust core, but nothing in the app writes to it yet, so the
vision's requirement that previous attempts are never overwritten is still missing in the drill.

## Language independence: where the English coupling lives

Six places carry the English assumption. Each is a small edit; together they are the boundary.

| # | Where | What is hard-wired | Evidence |
| --- | --- | --- | --- |
| 1 | the grapheme-to-phoneme step | the core reads CMUdict through `chimera::phonetics::english::EnglishG2P`, with no way to ask for another front end | `crates/drill-core/src/dictionary.rs:19-36`, `crates/drill-core/src/target.rs:545-548` |
| 2 | the planner's options | English contextual aspiration and weak-vowel timing are requested unconditionally | `crates/drill-core/src/target.rs:524`, `crates/drill-core/src/target.rs:567` |
| 3 | the phone classifier | `kind` is the engine's ten-value manner list, and the app compares it as bare strings | `inventory.rs:30-43`; `crates/drill-core/src/target.rs:471`; `attempt.ts:111` |
| 4 | the contract | `TargetSpec` carries `word`, `body` and `focus` — there is **no** language, locale, pack or accent field anywhere in the contract | `crates/drill-core/src/target.rs:43-52`; `contract.ts:29-38` |
| 5 | the content | the word list, the IPA focus list and the minimal pairs are English, hardcoded in the frontend | `items.ts:33-98` |
| 6 | the reference data | the only named reference corpus is the English TSP Speech Database | `facts.ts:56` |

The core's contract is otherwise close to language-neutral: IPA symbols, per-phone timings,
per-phone articulator coordinates and formant targets are all meaningful in any language. The
problem is not that the representation is English. The problem is that the representation has
nowhere to say which language it is.

## What the engine already gives us

This is the most useful finding for the vision, and it is not in the app.

The engine already separates **phonology from physics**. Upstream's own documentation says it
plainly: "A front end is phonology; the back end is physics. A front end decides what a word's
sounds are: which phonemes, whether and how long a stop aspirates, how a tone bends the pitch.
The back end realises whatever the syllables say and knows no language's rules"
(`vendor/chimera-vocal-synth/docs/language-front-ends.md`). That is exactly the boundary the
vision calls a language pack.

The engine ships front ends for **seven** languages, and the app uses one.

| Language | Front end | Needs | Spoken or sung | Used by the app |
| --- | --- | --- | --- | --- |
| English | `english.rs` | CMUdict | spoken | **yes** |
| Mandarin | `mandarin.rs` | `mandarin.txt.gz` (MIT pinyin data) | spoken — tones are read and sandhi applied | no |
| Korean | `korean.rs` | nothing; Hangul block rules | spoken | no |
| Russian | `russian.rs` | nothing; spelling rules | spoken | no |
| Turkish | `turkish.rs` | nothing; spelling rules | spoken | no |
| Finnish | `finnish.rs` | nothing; phonemic spelling rules | spoken | no |
| Japanese | `japanese.rs` | nothing, but **no kanji dictionary** | **sung** — one mora is one note, no pitch accent | no |

Two consequences follow, and they pull in opposite directions.

**The good news.** The vision's "adding a language means adding resources, not rewriting the
application" is closer to true than it looks. The phonology layer is already a separate, swappable
front end per language, and five of the seven are rule-based with no lexicon at all. The app's job
is to stop hard-wiring `EnglishG2P` and let the pack choose.

**The hard news.** **Japanese is the least-supported language in the engine, not the best.** Its
front end is a singing front end: it reads kana as written, refuses kanji outright ("**kanji are
not claimed**", "there is no kanji dictionary"), treats one mora as one note, and states outright
that it models "no pitch accent and no vowel devoicing". The vision's Japanese requirements —
mora-based timing, pitch accent, long vowels, geminate consonants — are the things this front end
explicitly does not do. A Japanese pack must therefore supply its own reading-to-IPA conversion,
its own kanji lexicon, its own pitch-accent model and its own mora timing, and the engine's
Japanese module can contribute the mora *rhythm* and little else.

**Mandarin is the cheapest second language** — it has a lexicon, a front end, tone sandhi and
medials already implemented — but the vision names Japanese, and Japanese is the one that carries
the features the vision is trying to demonstrate. This is a fork, recorded as
[[lat.md/product/decisions]].

One more engine constraint matters for any pack: "When a front end says nothing, the planner keeps
English's defaults, which is why English output doesn't change"
(`vendor/chimera-vocal-synth/docs/language-front-ends.md`). A pack that produces IPA the English
front end did not plan will **silently get English timing**.

## The assessment stack

The vision wants three layers. Here is what each holds today.

| Layer | Status | Evidence |
| --- | --- | --- |
| **Shared infrastructure** — capture, processing, segmentation, alignment, scoring plumbing, attempt history, comparison | Partial | capture and processing exist in the browser (`mic.ts`); segmentation is a level threshold (`attempt.ts:182-198`); **alignment does not exist** — no CTC, no MFA, no `wav2vec` anywhere in the repository, and no ASR crate in `Cargo.lock`; **attempt history exists and is written** — the store keeps every attempt append-only, and the drill writes each one and links it to the word it was about |
| **Language-specific intelligence** — phoneme recognition, the language's rules, phonetic analysis, prosody | Missing | the only measurement is a nearest-neighbour over the catalogue's vowel table (`attempt.ts:154-170`) |
| **External providers** — ASR, forced alignment, phoneme recognition, assessment | Missing | the scoring service is specified in [[lat.md/specs/scoring-spec]] and mirrored in the frontend contract, but **there is no service code**: the search for `*.py` outside `.venv` returns nothing, and `vite.config.ts` watch-ignores a `scoring-service/` directory that does not exist |
| **Provider pluggability** | Missing | nothing defines a provider interface; the frontend talks to one imagined HTTP service with a hardcoded URL shape |
| **Accuracy / intelligibility / confidence kept apart** | Partial | the scorecard contract now carries all three, and keeps them apart: `confidence` is how much the provider trusts its own answer, `limitations` says what the attempt could not be judged on, and `intelligibility` is a flag that answers only "was it understood?" ([[lat.md/specs/scoring-spec]] → *What the scorecard says about itself*). Version 2 refuses a scorecard that names no confidence or no limitations, and a version-1 scorecard still reads. What is missing is the producer: there is no scoring service, so nothing fills the three fields yet |

The last row was the one the vision was most specific about, and it was a contract gap rather than
a modelling gap: the scorecard shape did not carry the two fields the vision requires. That gap
is closed — the fields are in the spec, in the Rust type and in the frontend mirror — and what
remains is the producer, which is the same long pole as the norms.

## The packages and the import surface

The import surface has an implementation; the packaging surface does not.

| Vision capability | Status | Evidence |
| --- | --- | --- |
| Language pack format | Missing | no manifest, no pack loader, no version or dependency field anywhere |
| Lesson packages | Missing | no lesson JSON, no lesson schema, no loader |
| Exercise packages | Missing | no exercise template exists for the application to execute a package against |
| Reference audio packages | Missing | the eight drill words are the drill's own items (`DRILL_ITEMS`), rendered on demand by the engine rather than stored as a package; there is no package format |
| Assessment packages | Missing | no provider interface to package |
| Dictionary import | Partial | the adapter interface (`DictionaryImporter`), the two importers (Yomitan JSON and CSV), the normalisation into the platform's own entry and the undo are all there (`crates/drill-core/src/import/`, `src-tauri/src/importer.rs`). An imported entry becomes a word row that records the import that added it, and deleting that import removes exactly the entries it added. A reading the platform cannot map to one phone waits in the corpus as a choice, and the dictionary screen offers the alternatives — the reading the learner picks is the one that is stored (`src-tauri/src/dictionary_choices.rs`). The external phonemizer is not built — a reading it cannot convert is unresolved with the reason naming the two ways out — and no screen calls the import command yet, so a learner cannot yet import from the app |
| Package versioning, dependencies, compatibility, authorship, licence | Missing | the vision's own requirement that a provider change must not break an existing package is unimplementable today, because a package has no format to depend on |

## Architectural conflicts

The places where the existing architecture and the vision disagree. Each names the conflict, the
evidence, and what it costs.

**C1 — The contract has no language dimension.** `TargetSpec` is `version, word, body, focus,
sample_rate, total_duration_s, phonemes` (`crates/drill-core/src/target.rs:43-52`, `contract.ts:29-38`). A pack cannot
be expressed in it. This is the root conflict: every other language requirement is downstream of
it. *Cost:* the target contract must change, and the change is not additive — see C9.

**C2 — The phone classifier is a string with a closed vocabulary.** `kind` is the engine's
`Manner::as_str()`, ten values (`inventory.rs:30-43`), compared as bare strings in Rust
(`crates/drill-core/src/target.rs:471`) and in the frontend (`attempt.ts:111`). A language whose
inventory does not map onto that vocabulary — Mandarin's apical vowels, a Japanese geminate as one
mora — has nowhere to go. *Cost:* `kind` becomes a documented vocabulary, or the manner and place
become explicit fields.

**C3 — The planner silently defaults to English.** "When a front end says nothing, the planner
keeps English's defaults" (upstream docs). A pack whose front end declines a word gets English
timing rather than an error. *Cost:* the pack interface needs an explicit "this front end owns this
word" answer, and the app needs to turn English planning off for non-English packs.

**C4 — The UI lives in a vendored tree that is a trim of upstream.** The kept frontend is
`vendor/chimera-vocal-synth/src/ui/`, trimmed to the drill surface
([[lat.md/architecture/drill-surface]]). Every new surface the vision needs — the dictionary, the
exercise runtime, the curriculum, the package browser — is new surface, and putting it in
`vendor/` grows the delta against upstream and makes upstream merges harder. *Cost:* the vision's
surfaces belong in the app's own tree, `src/`, with the vendor tree shrinking to the engine
adapter it already is.

**C5 — The scorecard contract exists with no producer.** `contract.ts` mirrors the scoring spec's
snake_case JSON exactly, including the "a failed measurement produces `null` with a reason, not a
zero" rule (`contract.ts:213-218`). The store has a `setScorecard` action and **nothing calls
it** (`store.ts:160`, `store.ts:618`); the scorecard panel renders a permanent "not scored yet".
The shape is right and the plumbing is absent. *Cost:* none beyond doing it — but it means the
provider interface should be defined at this boundary, because the boundary already exists.

**C6 — There is no place for tone, pitch accent or syllable structure.** The contract has
`stress: number | null` — a 0/1 stress flag (`crates/drill-core/src/target.rs:142`, `contract.ts:46`) — and nothing else
prosodic. The engine has `PlanOptions.accent` for pitch excursion and an `Intonation` enum, and
neither reaches the contract. The engine has `syllables.rs`; the app never calls it. The vision
requires stress, rhythm, intonation, tone and pitch accent, and syllable structure. *Cost:* the
contract needs a prosodic slot and a syllable grouping.

**C7 — The reference ground truth is the model, not a speaker.** The one real measurement today
compares the learner's F1/F2 to the engine's own calibrated vowel table
(`attempt.ts:121`, `analysis.ts` via `catalog.vowelTargets`), which is formant-accurate but
robotic — upstream measured about 37 % word error rate on the synth's own sentences against
2.7 % on real recordings ([[lat.md/product/intent]]). The vision requires the platform to
distinguish acoustic accuracy from intelligibility from model confidence. The contract now
distinguishes them — `confidence`, `limitations` and `intelligibility` are separate fields at the
scorecard level ([[lat.md/specs/scoring-spec]]) — but nothing fills them yet, because there is
still one reference and no producer. *Cost:* this is the long pole, and it is the same long pole
the existing work plan already carries — see [[lat.md/plans/work-plan]] Phase 2 and 3.

**C8 — RESOLVED: the app now reaches the durable store.**
`attempt` is still one field in the frontend store (`store.ts:123`) overwritten on each recording
(`store.ts:576`), but the recording is also written to the Rust store, through the app's own helper
(`src/dictionary/attemptWriter.ts`), and the word it was about is linked to it. The store was built
by **T1.5** ([[lat.md/architecture/store]]); the corpus's tables were added at schema version 3,
and the words screen reads them. *Cost:* paid.

**C8a — The drill's measurement is not a score, and nothing may make it one.**
The drill measures the learner against the **model's** own target, and it has no native-speaker
reference to measure against, so the attempt it writes carries **no scorecard**. The store refuses
a score that names no reference distribution, and it is right to. The words screen therefore shows
the *measurement* — what the learner produced against the target's phone sequence — and says so
in words rather than showing a number without one. This is not a missing feature to be hurried:
it is the rule from [[lat.md/adr/0002-native-speaker-norms-as-ground-truth]] holding, and it is
why the norms are the long pole ([[lat.md/plans/work-plan]] Phase 3). *Cost:* the score arrives
when the norms do.

**C9 — The contract's version rule will not survive the vision.** The rule is "bumped only for a
breaking change; additive fields do not bump it" (`lat.md/specs/target-spec.md:9`), and
`SPEC_VERSION` is a bare `const` with no policy comment beside it (`crates/drill-core/src/target.rs:38`). But the fields
the vision requires — a language or pack identity, a prosodic slot, a syllable grouping — are
additive, and an additive change to this contract is *not* safe for a consumer that ignores them:
a version-1 consumer reading a Japanese pack's contract would apply English timing and English
syllable assumptions to it. *Cost:* the vision forces a version bump, and the bump rule has to be
re-stated rather than inherited. Recorded as [[lat.md/product/decisions]].

**C10 — `focus` is a stub the vision needs.** The Rust core always emits `focus: None`
(`crates/drill-core/src/target.rs:619`), though the schema says focus "must be present in phonemes". The frontend
resolves the focus from its own hardcoded list (`store.ts:458-467`). A pack that supplies its own
curriculum needs to supply the focus. *Cost:* trivial, and it must not be done as a silent change
to the contract's meaning.

**C11 — Three commands exist and the live frontend never invokes them.** `plan_target`,
`render_target` and `sample_rate` exist and are registered (`src-tauri/src/lib.rs:107-110`), but
the live frontend never invokes them; the browser preview's WebAssembly engine is what answers
them there (`crates/drill-wasm`). They are the natural seam for the pack-aware planning the vision
needs. *Cost:* none — an asset, not a conflict.

## Technical constraints

The facts that bound what any plan can promise.

| Constraint | Fact | Effect |
| --- | --- | --- |
| **The engine is vendored and pinned** | Chimera at `bd269c5d13e9dd04c099deec5fff769ccc5f52c43`; `crates/chimera/` is never modified | language-specific phonetics cannot go in the engine. They go in a pack, in the app |
| **The Android microphone is still undeclared** | `RECORD_AUDIO` is absent from the manifest; **T1.3** is not started ([[lat.md/plans/work-plan]]) | every "record on a phone" claim is unproven, and the vision's Step 6 depends on recording |
| **Nothing the learner does is persisted** | **resolved** — the drill writes every attempt to the store, and the word it was about is linked to it, so the corpus fills itself from the learner's own voice | — |
| **No scoring service exists** | no Python source outside `.venv`; the service is a specification | the vision's Step 6 "useful feedback" and the whole of Phase 6 are blocked on the existing Phases 2–3 |
| **The reference corpus is English and narrow** | TSP: 23 speakers, 72 sentences, BSD; the norms do not exist yet | the curriculum can only be as wide as the norms, and no second language has norms at all |
| **Lexicon licences travel with the data** | CMUdict is bundled as a Tauri resource; `mandarin.txt.gz` is MIT-licensed pinyin data; both licences live in the vendor tree | a pack's lexicon must carry its licence into the package manifest — which the vision already requires |
| **Headless Chrome has no audio device** | the live `AudioContext` clock stays frozen at 0 in this environment | browser verification has to use offline rendering and source-scheduling evidence, as the scrubber work did |
| **The engine's language routing is by script** | the router sends a word to the front end whose script it is in, and Latin-script languages need an explicit choice (EN/TR/FI) | a pack's front end must be *chosen*, not inferred, or "café" will be read as English "caf" |
| **The engine's Japanese front end has no kanji dictionary and no pitch accent** | upstream docs, quoted above | the Japanese pack carries its own reading conversion, lexicon and pitch-accent model |

## What must be preserved

The vision says not to discard working functionality. This is the inventory of what is working and
must survive whatever the platform work does.

| Preserved capability | Where it lives | Note |
| --- | --- | --- |
| the live mouth that follows the sound | `AnatomyView.tsx:140-147`, `crates/drill-core/src/trajectory.rs:142-144` | the track and the audio come from one render; this is why they cannot disagree |
| the native-render path with no WASM | `tauriEngine.ts`, `src-tauri/src/lib.rs:107-110` | [[lat.md/adr/0006-tauri-engine-adapter-over-wasm]] |
| the scrubber's carrier model | `scrub.ts`, `blendSlots.ts`, `transport.ts`, `store.ts` | a stop carries no voice; the voice crosses it |
| the speed re-render | `store.ts:376-388`, `store.ts:481-498` | slow is a re-render, and the word keeps its pitch |
| the capture path and its privacy property | `mic.ts:43-118` | the recording never leaves the browser today; that must be stated, not quietly changed |
| the geometry commands | `src-tauri/src/geometry.rs`, `crates/drill-core/src/geometry.rs` | five commands, 13 tests, and the basis of every visual |
| the word's own pitch under the hand | `crates/drill-core/src/target.rs:287-296` | the held phone takes the word's F0 |
| the existing contract's shape | `contract.ts`, `schemas/target-spec.schema.json` | the scorecard shape is already right; the vision needs fields added, not a new contract |
| the pinned build | `Cargo.lock`, the vendored SHA | |

Two things must change rather than be preserved, and both are recorded rather than assumed:
`focus` stops being `None` in the core (**C10**), and the contract's version rule is restated
(**C9**).

## Verdict by vision phase

One line per phase, with the reason.

| Vision phase | Verdict | Why |
| --- | --- | --- |
| **1 — Establish the pronunciation foundation** | **Partly met** | synthesis, playback, scrubbing, capture, the live mouth and a vowel comparison are shipped; alignment, scoring, native norms, attempt history, pause, loop, syllable view and stress display are not |
| **2 — Personal pronunciation dictionary** | **Partly met** | the corpus, the drill's write path, the words screen, the six collections, the recurring-sound detector and the review schedule are built. The score is not: there is no scoring service and no native-speaker norms, so the record shows the measurement and no scorecard is written |
| **3 — Exercise runtime** | **Not started** | no exercise template of any kind |
| **4 — Curriculum system** | **Not started** | a hardcoded word array is not a curriculum system |
| **5 — Language packs and dictionary import** | **Partly met** | the dictionary importer is built — the adapter interface, a Yomitan JSON importer and a CSV importer, the normalisation into the platform's own entry, and the undo. The packs are not: there is no manifest, no loader and no second-language pack, though the engine already has the front-end/back-end split and seven front ends, so the architecture is nearer than the app is |
| **6 — Expand pronunciation assessment** | **Not started** | the contract has no provider interface, and the confidence, limitations and intelligibility it now carries are filled by nothing |
| **7 — Community content ecosystem** | **Not started** | no package format of any kind exists |

## What this assessment did not cover

Stated so the boundaries of the claim are known.

- **No attempt was made to build or run anything.** No code was written, no test was run, no
  model was trained, no corpus was fetched.
- **The vision's Steps 1–6 are described here as they are in the code, not as they would be after
  Phase 1 of the existing work plan completes.** The existing plan already builds alignment,
  scoring and norms in Phases 2 and 3; this document assesses what exists, and those phases are
  not yet done.
- **The phonetics of Japanese and Mandarin were not assessed** beyond what the engine's own
  documentation says about its front ends. Whether the engine's Japanese phoneme inventory is
  adequate for spoken Japanese is an open question this assessment did not answer.
- **No usability question was asked.** Whether a learner would find the drill engaging is not a
  question the codebase can answer.
- **The eight words are the drill's own v1 items — a curriculum slice, not the whole curriculum.**
  They are not evidence that the curriculum is covered.
