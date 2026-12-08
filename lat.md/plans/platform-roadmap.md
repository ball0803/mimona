# Platform roadmap

The phased plan for the platform vision, with dependencies and acceptance criteria per phase.

> New work gets new ids. No existing task is renumbered, rewritten or removed.

## How the two plans fit

There are two plans in this project and they run on different axes.

| Plan | Ids | Axis | What it establishes |
| --- | --- | --- | --- |
| [[lat.md/plans/work-plan]] | `T<phase>.<n>` | **vertical** — one language, one word, one attempt, all the way down | the English vertical slice: synthesis, capture, alignment, scoring, drill |
| this plan | `P<phase>.<n>` | **horizontal** — the platform the slice will sit in | language independence, the dictionary, the exercise runtime, the curriculum, packs, providers, packages |

The vision's seven phases are **not** the existing plan's seven phases, and they do not map onto
them one for one. The vision's Phase 1 ("establish the pronunciation foundation") is mostly the
existing plan's Phases 1–4; the vision's Phase 6 ("expand pronunciation assessment") is the
existing plan's Phases 2–3 and 5. So:

- **Existing tasks stay as they are.** Where a vision phase needs something the existing plan
  already owns, this plan names that task instead of duplicating it.
- **P-tasks are only the genuinely new work**: the platform layer.
- **The composition rule:** a P-task may not start before the T-task it depends on has passed its
  gate; a T-task may not be blocked by a P-task.

### The existing tasks this plan leans on

Five tasks from the vertical slice carry work this plan needs.

| Task | What the platform needs from it | Plan |
| --- | --- | --- |
| **T1.5** — the SQLite store | the learner store underpins the dictionary, the history and the progress | [[lat.md/plans/work-plan]] Phase 1 — built ([[lat.md/architecture/store]]) |
| **T2.1**–**T2.5** — capture and alignment | the aligner provider needs the alignment pipeline | Phase 2 |
| **T3.1**–**T3.10** — scoring | the acoustic provider needs the measurements and the norms | Phase 3 |
| **T1.3** — the Android microphone | every recording claim on a phone | Phase 1 |
| **T4.1**–**T4.8** — the drill loop and the visuals | the production template is the drill, generalised | Phase 4 |

## The phases

The vision's phases, the platform outcome each must produce, and the gate that has to pass.

| Vision phase | Platform outcome | Gate |
| --- | --- | --- |
| 1 — foundation | the contracts carry a language, the core stops deciding it, the store exists | a non-English pack's target renders and the store survives a restart |
| 2 — personal dictionary | words, attempts, progress and recurring problems are durable | a word saved by hand survives a restart and shows its attempt history |
| 3 — exercise runtime | three templates run, and a lesson can be assembled from them | one lesson runs end to end on two different providers |
| 4 — curriculum | lessons, prerequisites, review and recommendation exist | a recurring problem produces a recommended lesson, and the recommendation says why |
| 5 — language packs and import | two packs install; a dictionary imports | an English and a Japanese target both render from their own packs, and an imported word reaches the dictionary |
| 6 — pluggable assessment | providers are interchangeable, and a language without a model still works | two providers score the same recording, and a third language falls back without losing the drill |
| 7 — community ecosystem | packages are exportable, validated and versioned | a package exported by one install loads in another, and survives a provider change |

## Phase 1 — the foundation

The contracts change, the core stops deciding the language, and the state becomes durable.

| ID | Task | Depends on | Done when |
| --- | --- | --- | --- |
| P1.1 | Decide the fork the contract changes hang on — the representation, the pack's phonology ownership, and the version rule | — | three ADRs exist, one per fork, and each states the consequence |
| P1.2 | Target contract version 2: `language`, `pack`, `phonemes[].syllable`, `phonemes[].mora`, `phonemes[].prosody` | P1.1 | the Rust type, the JSON Schema and the TypeScript interface all carry the fields, and the schema validates a Japanese fixture |
| P1.3 | The core stops deciding the language: the phonology comes from the pack, and English planning is off unless the pack asks for it | P1.2 | a pack fixture with a non-English sequence renders with the pack's own timing, and a test asserts no English default leaks into it |
| P1.4 | The pack's phonology is chosen per word: an engine front end, or the pack's own converter | P1.3 | a pack can name the engine's `mandarin` front end for one word and its own converter for another, and both render |
| P1.5 | `focus` is supplied by the pack and stops being `None` in the core | P1.2 | the core emits the pack's focus, and the drill resolves the same focus from it |
| P1.6 | The assessment provider interface exists as a contract, with the acoustic provider and the `none` provider | — | a recording with no model produces a scorecard whose null scores each carry a reason, plus a confidence and a stated limitation, and the drill renders it |
| P1.7 | The scorecard contract gains `confidence`, `limitations`, and an `intelligibility` kept separate from the five sub-scores | P1.6 | the spec, the schema and the frontend type agree, and a test asserts intelligibility is never summed into the totals |
| P1.8 | The learner store ships — this is **T1.5**, not a new task | — | the store exists ([[lat.md/architecture/store]]); the drill's own calls to it are **T4.1** and **T4.8** |
| P1.9 | The drill renders a target from a pack instead of from the hardcoded word list | P1.3, P1.5 | the drill's target, focus and word list all come from the pack, and the hardcoded list is deleted |
| P1.10 | Every new surface is added under `src/`, and the vendored tree is not extended | — | the vendor tree's diff against upstream contains no new file, and the app's own tree holds the new code |

**Gate 1** — a non-English pack's target renders from that pack, the store survives a restart, and
a no-model language still produces a usable attempt.

## Phase 2 — the personal pronunciation dictionary

| ID | Task | Depends on | Done when |
| --- | --- | --- | --- |
| P2.1 | The dictionary schema: `words`, `attempts`, `phone_assessments`, `word_progress`, `phone_mastery`, `imports` | P1.8 | the schema exists in the store and each table's append-only rule is enforced by a test |
| P2.2 | The words screen: what the learner has saved, grouped by language | P2.1 | the list shows every saved word with its last attempt's measure |
| P2.3 | Saving automatically: a word whose assessment reports a problem is offered for saving | P1.7, P2.1 | one action saves it, and the offer names the phone that failed |
| P2.4 | Saving by hand, and editing what was saved | P2.1 | a word added by hand appears in the dictionary with no attempt against it |
| P2.5 | Search: by text, by language, and by phone | P2.2 | a search for a phone returns every saved word containing it |
| P2.6 | The attempt history: every attempt, in order, never overwritten | P2.1 | recording the same word five times leaves five attempts, and the fifth does not replace the first |
| P2.7 | Comparing two historical attempts of the same word | P2.6 | two attempts can be put side by side, and the difference in the failing phone's measurement is shown |
| P2.8 | Progress over time: a per-word measure that trends | P2.6 | the word's measure at attempt *n* and attempt *n+1* are both visible |
| P2.9 | The recurring-problem detector: the phones that repeat across saved words | P2.5, P2.8 | a learner with three saved words containing /ɹ/ is shown /ɹ/ as a recurring problem, with the three words named |
| P2.10 | Importing into the dictionary | Phase 5's importer | an imported entry becomes a word row that records its source, and deleting the import removes exactly the entries it added |

**Gate 2** — a word saved by hand survives a restart, shows its full attempt history, and the
learner's recurring phone is identified by name.

**P2.1 is built.** The dictionary's tables are in the store at schema version 3, with the
append-only trigger on `word_attempts` and the six practice-queue collections as queries over the
corpus ([[lat.md/architecture/store]] → *The word corpus*). The English phone inventory is built
from the engine's own tables rather than written out by hand.

**P2.2, P2.4, P2.5, P2.6, P2.8 and P2.9 are built.** The words screen is in the app's own tree
(`src/dictionary/`), and the drill writes its attempt to the store, so the corpus fills itself
from the learner's own voice. The screen shows every saved word, its attempt history, its trend,
its failing phones, the six collections and the recurring sounds. The recurring-problem detector
is a query over `phone_mastery`, not a new subsystem: the screen names the sounds that repeat
across the saved words, and choosing one names the words that hold it
([[lat.md/architecture/store]] → *The word corpus*).

**P2.5 also resolves a word the corpus does not hold.** Text search offers any typed word that
is absent from the filtered result. Opening it first resolves an exact `en-US` corpus match
without the active filters; otherwise the engine supplies the reading, sounds, stress, planned
durations and reference audio, while absent history and recommendations are stated as absent.
The learner can practise it or save it by hand, and the save repeats the exact-match guard so the
store gains no duplicate. The target contract has no syllable index yet, so the lookup states
that boundary data is unavailable instead of deriving it
([[lat.md/architecture/store]] → *The word corpus*).

**P2.7 is not built.** Two attempts cannot yet be put side by side, because there is no
scorecard to compare: the scoring service does not exist, so the record shows the *measurement*
and not a score ([[lat.md/research/platform-gap]] → *The assessment stack*).

**P2.3 is not built** as an offer to the learner: the drill saves a word the moment it is
practised, so a word reaches the corpus without the learner being asked about it. The offer is a
different behaviour, and it is deferred.

**P2.10 is built.** The importer is in the core and in the Tauri crate: the adapter interface, a
Yomitan JSON importer and a CSV importer, the normalisation into the platform's own entry, and the
undo ([[lat.md/architecture/store]] → *The word corpus*). An imported entry becomes a word row that
records the import that added it, and deleting that import removes exactly the entries it added.
The app has no import screen yet, so the importer is reachable from the command, not from the
dictionary screen.

## Phase 3 — the exercise runtime

| ID | Task | Depends on | Done when |
| --- | --- | --- | --- |
| P3.1 | The exercise session model: the template, the parameters, the result, the timestamp | P1.8 | a session persists and its parameters are readable after a restart |
| P3.2 | The perception template: discrimination between two stimuli | P3.1 | a minimal pair is played and the learner's choice is scored and stored |
| P3.3 | The production template: the existing drill, generalised | P3.1, P1.9 | the target comes from the exercise's parameters, and the comparison comes from the provider |
| P3.4 | The application template: a spoken response against a rubric | P3.1 | a response is recorded, scored by the provider against the rubric, and its result stored |
| P3.5 | Provider-agnostic: the same production exercise runs on the acoustic provider and on the `none` provider | P3.3, P1.6 | both runs complete, and the `none` run says why it could not score |
| P3.6 | The templates are data-driven: a template's behaviour comes from its parameters | P3.2, P3.3, P3.4 | a new exercise is created by changing data, and no template source file is edited |

**P3.1 and P3.2 are built.** The session model is in the core's own table, and the perception
template is on screen: hear a stimulus, say which one you heard, and the run is scored as a choice
and stored.

**P3.6 is half-built, and the half that is built is the part that matters here.** The perception
template's behaviour comes from its parameters, so a new exercise is created by changing the
content file and no template source file is touched. The production and application templates are
not parameterised yet, so the gate is not passed.

**Gate 3** — one lesson runs end to end on two different providers, and the second of the three
templates exists. The second template exists; the first half of the gate waits on P3.3 to P3.5.

## Phase 4 — the curriculum system

| ID | Task | Depends on | Done when |
| --- | --- | --- | --- |
| P4.1 | The lesson model: objectives, level, prerequisites, exercises, expected outcomes | — | a lesson is expressible as data and validated against a schema |
| P4.2 | The lesson JSON schema and the loader | P4.1 | a lesson file loads, and a malformed one is refused with the field named |
| P4.3 | Prerequisites are enforced | P4.2, P3.1 | a lesson whose prerequisite is unmet is not offered, and the unmet prerequisite is named |
| P4.4 | Review scheduling: what is due again, and when | P2.8, P4.2 | a phone whose mastery has not improved is scheduled again, and the rule that scheduled it is stated |
| P4.5 | Recommendation from a recurring problem | P2.9, P4.2 | a recurring /ɹ/ problem recommends the lesson that drills /ɹ/, and the recommendation says which words produced it |
| P4.6 | The six-stage progression is expressed as levels in the curriculum data | P4.1 | every shipped lesson declares its stage, and the stages are in order |
| P4.7 | The existing word set becomes a curriculum package | P4.2, P1.10 | the shipped content is a package, and the drill reads it |

**Gate 4** — a recurring problem produces a recommended lesson with its reason, and the shipped
content is itself a package.

## Phase 5 — language packs and dictionary import

The phase the vision calls Phase 5. It is the largest, and it is where the engine's limits bite.

| ID | Task | Depends on | Done when |
| --- | --- | --- | --- |
| P5.1 | The pack manifest, the loader, and the installer | P1.2 | a pack installs, validates, and is removable, and an invalid manifest is refused with the field named |
| P5.2 | The pack's runtime object: inventory, transcription, prosody, variants, phonology choice | P1.4 | the drill reads its target, its focus and its articulators from a pack object |
| P5.3 | The English pack: the current inventory, word set and minimal pairs, packaged | P5.1, P5.2 | the drill behaves exactly as it does today, with the content coming from the pack |
| P5.4 | The Japanese pack's reading-to-IPA converter | P5.1 | a Japanese word in kana and one in kanji both convert to a phoneme sequence, and the sequence is shown for correction when ambiguous |
| P5.5 | The Japanese pack's lexicon, with pitch accent | P5.4 | a word's pitch-accent pattern is carried in the contract and the target renders with it |
| P5.6 | The Japanese pack's mora timing | P5.5 | a geminate consonant occupies two morae in the target's timeline, and the timeline shows the morae |
| P5.7 | The importer adapter interface, and one JSON importer | P5.1 | a JSON dictionary imports, and every imported entry is normalised into the internal representation |
| P5.8 | A second importer, for a CSV or IPA dictionary | P5.7 | a second format imports through the same adapter, and neither importer changes the internal model |
| P5.9 | Ambiguous conversions are surfaced, not guessed | P5.7 | a word with two readings produces a choice for the learner, and the stored value is the one they chose |
| P5.10 | Accent variants: General American and British English | P5.2, P5.4's sibling task | the variant is selectable, the target changes with it, and the choice persists |
| P5.11 | The pack's assessment section: which providers apply and which norms are the reference | P1.6 | a pack with no norms declares it, and the drill says the score has no native reference |

**Gate 5** — an English and a Japanese target both render from their own packs, and an imported
word reaches the dictionary with its provenance recorded.

**The Japanese cost, stated plainly.** The engine's Japanese front end is a singing front end: it
reads kana as written, claims no kanji, and models no pitch accent
(`vendor/chimera-vocal-synth/docs/language-front-ends.md`). The Japanese pack therefore carries
its own converter (P5.4), its own lexicon (P5.5) and its own mora timing (P5.6). That is three
pieces of linguistic data work with a licensing decision attached, before any application code.
Whether Japanese or another language demonstrates the pack architecture is
[[lat.md/product/decisions]].

**P5.7 and P5.8 are built.** The importer adapter interface and the two importers are in the core
(`crates/drill-core/src/import/`), and the host reads the file and writes what comes back into the
corpus (`src-tauri/src/importer.rs`). A JSON dictionary imports and a CSV dictionary imports
through the same adapter, and neither changes the internal model: a reading the platform cannot map
is **reported** with its reason rather than guessed
([[lat.md/product/vision]] → *Dictionary import*).

**P5.9 is built.** An ambiguous reading is surfaced, not guessed, and the learner answers it: the
import report names the word and the alternatives it may be read as, the choice waits in the corpus
with the import that raised it, and the dictionary screen offers the alternatives. The reading the
learner picks is written as the word's pronunciation — in one act with the answer, so the word
cannot exist without the choice that produced it — and an import that is undone takes its waiting
choices with it. The ambiguity is the pack's own: a symbol the inventory holds under two phone
keys ([[lat.md/architecture/platform-target]] → *The importer adapter*). The English pack that
ships names each of its symbols once, so a learner meets this when the pack and the dictionary
disagree about a symbol, not on every import. The packs themselves (P5.1–P5.6) are not built, so
Gate 5 is
not met: the imported word reaches the dictionary with its provenance recorded, but there is no
Japanese target rendering from its own pack.

## Phase 6 — pluggable assessment

| ID | Task | Depends on | Done when |
| --- | --- | --- | --- |
| P6.1 | The provider registry: several providers attached at once, each replaceable alone | P1.6 | two providers are registered for the same language and either can be selected |
| P6.2 | The aligner provider: forced alignment against the target's phone sequence | T2.3, P6.1 | the alignment's phone boundaries are the target's, and a mismatch is visible in the diff |
| P6.3 | The recogniser provider: phoneme identity as a relative cross-check | T2.2, P6.1 | the identity posterior is reported beside the competing phone, and never as the correctness score alone ([[lat.md/adr/0005-acoustic-vowel-scoring-over-ctc-identity]]) |
| P6.4 | The acoustic provider: duration, level, and formants on the aligned frames | T3.1, P6.1 | every measurement names the frame it came from and the norm it is compared against |
| P6.5 | The prosody provider: F0 contour, stress peak, intonation, and tone or pitch accent | T3.7, P5.5 | the stress peak is located, and a pitch-accent pattern is measured where the language has one |
| P6.6 | Intelligibility stays outside the sub-scores | P6.1, P1.7 | the intelligibility figure is displayed separately and never enters the totals |
| P6.7 | Confidence and limitations are computed and shown | P1.7, P6.1 | a low-confidence attempt says so in the scorecard, and names what it could not judge |
| P6.8 | A language with no model degrades cleanly | P1.6, P6.1 | a third language gets playback, recording and manual comparison, and the drill states that there is no automated score |
| P6.9 | Native-speaker norms for a second language | T5.1, T5.3 | a norm set exists for the second language's phones, with a speaker count, and the scorecard names it as the reference |

**Gate 6** — two providers score the same recording and their results are distinguishable, and a
language with no model keeps the whole drill.

## Phase 7 — the community content ecosystem

| ID | Task | Depends on | Done when |
| --- | --- | --- | --- |
| P7.1 | Export: the app writes a package it can also read | P5.1 | an exported package reloads and behaves identically |
| P7.2 | Validation reports per item, not per package | P5.1 | a package with three bad items is refused with all three named, not only the first |
| P7.3 | Version resolution between packages | P5.1 | two packages requiring incompatible versions are refused, with the conflicting requirement named |
| P7.4 | Sharing is the operating system's | P7.1 | the package is a file, and the OS's share sheet moves it |
| P7.5 | A registry of published packages, outside the application | P7.1 | the registry is a separate, browsable list that the app can read |
| P7.6 | A provider change does not break an installed package | P7.1, P6.1 | an installed lesson package still runs after the default provider is swapped, because it declared a capability and not a provider |

**Gate 7** — a package exported by one install loads in another and survives a provider change.

## The critical path

```
T1.5 (store) ──► P2.1 (schema) ──► P2.9 (recurring problems) ──► P4.5 (recommendation)
                                              │
P1.1 ─► P1.2 (contract v2) ─► P1.3 (language decided by the pack) ─► P5.2 (pack object) ─► P5.4 (Japanese converter)
                                              │                                            │
                                       P1.6 (provider iface) ─► P6.1 (registry) ──────────────┘
                                              │
                                       P3.3 (production template) ─► P4.7 (content as a package)
```

Two things gate the most: **T1.5**, because three pillars need durable state — it is built, and
what it gates now is the drill's calls to it — and **P1.1**, because
the contract's shape decides what a pack can express at all.

## What is not in this roadmap

Stated so the omissions are decisions rather than oversights.

- **Realtime coaching.** The existing plan's Phase 6, unchanged and still conditional.
- **Accounts, sync and leaderboards.** Still out of scope, per [[lat.md/product/intent]].
- **A general language-learning curriculum.** Pronunciation only.
- **Neural text-to-speech.** The engine is the ground truth for the target side.
- **A rewrite of the drill surface.** The vendor tree stays as it is; see
  [[lat.md/architecture/platform-target]] for the deferred migration and its cost.
- **Moving the drill components out of the vendored tree.** Deferred to the first re-vendor.

## The acceptance criteria that cannot be automated

Honesty about the limits of the criteria above.

Some of the criteria in this roadmap are observable facts and can be checked by a command. Some
cannot, and pretending otherwise would make the gates meaningless. These need a person:

| Criterion | Why a command cannot judge it |
| --- | --- |
| a recurring problem is *useful* to the learner | whether the recommendation teaches the right thing |
| the confidence figure is *honest* | whether a low confidence is warranted in a given case |
| a Japanese target is *acceptable Japanese* | whether the phoneme sequence and the pitch accent are right, which needs a speaker |
| the perception exercise *teaches discrimination* | whether the learner gets better at it |
| the curriculum's progression is *at the right difficulty* | whether the learner is not bored and not lost |

Every other criterion in this roadmap is written as a fact a command can check.
