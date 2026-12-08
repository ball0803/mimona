# Target architecture

The architecture the platform vision implies, expressed as interfaces with named boundaries.

> The engine stays pinned and the drill keeps working; everything language-specific moves behind a pack boundary.

## The shape

Six layers. Three of them are replaceable at runtime; one is replaceable only by editing a file.

```mermaid
flowchart TB
  subgraph app["Core app — language-independent"]
    ui["Drill and exercise screens"]
    rt["Exercise runtime<br/>three templates"]
    dict["Personal dictionary"]
    store[("Learner store<br/>attempts, progress, review")]
  end
  subgraph packs["Replaceable content"]
    lp["Language pack<br/>inventory, prosody, variants"]
    lessons["Lesson packages"]
    imp["Dictionary importers"]
  end
  subgraph assess["Replaceable assessment"]
    prov["Assessment providers"]
    norms["Native-speaker norms"]
  end
  engine["Pinned engine core<br/>synthesis and geometry"]
  lp --> rt
  lessons --> rt
  imp --> dict
  prov --> rt
  prov --> norms
  engine --> ui
  rt --> dict
  dict --> store
```

The application owns the middle of the diagram and nothing else. A language pack, a lesson package,
an importer and an assessment provider are each replaceable without touching the application; the
engine is not replaceable in this design and does not need to be.

## Layer 1 — the engine adapter

The engine stays exactly as it is. This is the layer that already works.

- The Rust core, the pinned Chimera crate, the geometry commands, the trajectory command and the
  held-phone command are unchanged.
- The frontend's engine adapter (`tauriEngine.ts`, `analysis.ts`, `artic.ts`) is unchanged.
- The track-and-audio contract — one render producing both the samples and the articulator frames
  — is unchanged, because it is the reason the mouth cannot disagree with the sound.

**The one change:** the core stops deciding that the language is English. `plan_word` currently
plans through `EnglishG2P` and sets `english_speech: true` unconditionally
(`crates/drill-core/src/target.rs:535-570`, `crates/drill-core/src/dictionary.rs:19-36`); the pack
decides instead. The three commands that already exist and that the live frontend never calls —
`plan_target`, `render_target`, `sample_rate` (`src-tauri/src/lib.rs:107-110`) — are the natural
place for that seam.

## Layer 2 — the language pack

The pack owns the **phonology**. The engine owns the **physics**. That sentence is upstream's own
division, and adopting it is what makes the vision cheap
(`vendor/chimera-vocal-synth/docs/language-front-ends.md`).

A pack is a versioned, installable unit that supplies:

| Field | What it carries |
| --- | --- |
| `id`, `name`, `version` | identity and compatibility |
| `script`, `locales` | which script and which varieties it covers |
| `inventory` | IPA symbol → manner, place, voicing, articulators, articulation pose, constriction area where the language has one |
| `phonetics.frontEnd` | **which phonology computes the word's sounds** — see below |
| `transcription` | how a written form becomes an IPA sequence, and how an ambiguous one is presented for correction |
| `syllabification`, `mora` | syllable and mora rules, where the language has them |
| `prosody` | stress rules, tone rules, pitch-accent rules, intonation |
| `variants` | accepted pronunciations: accents, pitch-accent patterns, regional forms |
| `assessment` | which assessment providers apply, and which norm set is the reference |
| `referenceAudio` | the pack's own recorded or synthesised examples |

### The phonology question, stated as two options

The pack must say who computes a word's phonemes. There are exactly two honest answers, and the
pack picks one per word:

| Option | What the pack supplies | When it applies |
| --- | --- | --- |
| **Engine front end** | the name of one of the engine's front ends — `english`, `mandarin`, `korean`, `russian`, `turkish`, `finnish` | where the engine already has the language |
| **Pack front end** | its own reading-to-IPA converter, its own lexicon, its own timing model | where the engine does not — Japanese today |

Under the engine option, the app must also **turn English planning off** for that pack. The
engine's own documentation is explicit that "when a front end says nothing, the planner keeps
English's defaults", so an English default that leaks into a Mandarin or Japanese pack is silent
and wrong.

Under the pack option, the pack supplies the phoneme sequence and the timing, and the engine is
asked to render a sequence it did not plan. That path has to be proven before it is trusted,
because the engine's planner will otherwise fill in English timing.

### What the pack must not do

Three prohibitions, each of which protects a boundary.

- It must not implement the exercise templates. The application implements them; the pack
  supplies content and parameters.
- It must not name an assessment provider by identity. It declares the **capability** it needs, so
  that changing the provider does not break the pack.
- It must not contain the learner's data. Progress belongs to the learner, not to the content.

## Layer 3 — the assessment provider

An assessment provider turns a recording into a scorecard, a confidence and a set of limitations.

| Field | Meaning |
| --- | --- |
| `id`, `kind` | identity; `kind` is one of `acoustic`, `aligner`, `recogniser`, `model`, `none` |
| `languages` | which packs it can serve |
| `capabilities` | which of alignment, phoneme identity, prosody, intelligibility it provides |
| `score(audio, target, pack)` | the scorecard, plus a confidence, plus the limitations that apply |

There are three kinds of provider, and they compose rather than replace each other:

- **The acoustic provider** works everywhere, needs no model, and measures what it can measure:
  level, duration, formants on the aligned vowel frames. It is the only one that can be trusted
  without a language-specific model.
- **The alignment and recognition providers** need a model — CTC, an acoustic model, MFA — and are
  therefore language-scoped. They are optional, and they are replaceable independently.
- **The language model provider** is the pack's own assessment model, where the language has one.

**The degraded path is a provider, not an error.** A pack whose language has no model still gets
reference playback, recording and manual comparison, and the `none` provider returns a scorecard
with null scores, a stated reason and an explicit limitation. This is the vision's graceful
degradation, and it is what makes "no reliable model" a supported state rather than a broken one.

The provider interface is defined at a boundary that already exists: the scorecard contract is
already mirrored in the frontend (`contract.ts:186-224`) and already has the "null with a reason,
never a zero" rule. What is missing is the producer, not the shape.

## Layer 4 — the exercise runtime

The three templates are implemented once, in the application, and reused by every lesson.

| Template | What it does | What a lesson parameterises |
| --- | --- | --- |
| `perception` | plays two or more stimuli and asks the learner to discriminate, identify or choose | the stimulus set, the question, the answer key, the tolerance |
| `production` | asks the learner to produce something and scores the attempt | the target, the recording window, the scoring provider, the feedback |
| `application` | puts the learner in a speaking situation and scores it | the prompt, the expected content, the rubric, the provider |

A lesson is therefore a list of template invocations with parameters, plus its objectives,
prerequisites and expected outcomes. A new language's lessons are assembled from these templates,
not written as new mechanisms — which is the vision's ninth principle, made concrete.

The production template is the one that already half-exists: the drill is a production exercise
with one hardcoded target, one hardcoded comparison and no rubric.

## Layer 5 — the learner store

The durable state, and the thing the vision's dictionary is made of.

| Table | Holds | Rule |
| --- | --- | --- |
| `words` | the dictionary entries: text, language, IPA, syllables, variant, where it was met, why it was saved | never deleted by an assessment; a word the learner saved by hand stays |
| `attempts` | one row per recording: the word, the timestamp, the audio, the scorecard, the provider that made it | **append-only** — an attempt is never overwritten |
| `phone_assessments` | per attempt, per phone: the measurements, the reference, the scores, the reasons | append-only, and tied to the attempt that produced it |
| `word_progress` | per word: first seen, last seen, attempt count, the measure that is trending | derived, and recomputable from the attempts |
| `phone_mastery` | per language and phone: attempts, mean, last | derived — this is what turns a list of words into a recurring-problem detector |
| `exercise_progress` | per lesson and template: completed, score, when | the basis for review scheduling |
| `imports` | which importer ran, over what source, when, how many entries | provenance, so an import can be undone |

**The recurring-problem detector is a query over `phone_mastery`**, not a new subsystem: a phone
that is in several saved words is a recurring problem, and the lesson recommendation follows from
it. This is why the store is the first thing to build.

The store's first slice is built: **T1.5** in [[lat.md/plans/work-plan]] gave the app a durable
SQLite store of attempts, scorecards, recordings and per-phone progress
([[lat.md/architecture/store]]). The dictionary's own tables are built too: `words`,
`word_variants`, `phonemes`, `word_phones`, `word_attempts`, `word_progress`, `phone_mastery`,
`word_schedule`, `imports` and `import_entries`, with the practice queue's six collections as
queries over them. The drill calls the store too: after a recording is measured, the attempt is
written and linked to the word it was about
([[lat.md/architecture/store]] → *The drill is what fills the corpus*).

## Layer 6 — content packages

Content is distributable, independently versioned and validated on install.

A manifest declares:

| Field | Why it is there |
| --- | --- |
| `id`, `kind`, `version` | identity, what kind of package it is, and which version of it |
| `languages` | which packs it applies to |
| `dependencies` | other packages it needs, with version ranges |
| `compatibility` | the contract version it speaks and the template ids it uses |
| `needs` | the **capabilities** it requires — never a provider id |
| `licence`, `authors` | the licence travels with the content, as it does for the bundled dictionaries |
| `contentHash` | so an update is detected rather than re-applied blindly |

**The compatibility rule is the vision's, and it is the reason `needs` exists:** changing the
application's speech-recognition provider must not break an existing lesson package. A lesson that
says `needs: ["alignment"]` survives a provider swap; a lesson that named a provider would not.

## The importer adapter

An importer turns a foreign dictionary into the platform's internal representation.

| Field | Meaning |
| --- | --- |
| `id`, `formats` | identity and the file shapes it accepts |
| the language it is made for | which pack's representation it normalises into — an importer is made for one language, because a Yomitan dictionary names no language per entry |
| `detect(entry)` | the convention an entry is written in: IPA, a written reading, a language-specific conversion |
| `parse(entry)` | the foreign entry, normalised |
| `resolve(entry)` | the canonical entry, or the alternatives when the mapping is not one-to-one |

The normalisation rule is the one that matters: **an imported dictionary does not dictate the
internal data model.** The importer maps into the platform's representation and no further. When a
dictionary has no IPA but has a written reading, the importer converts it and, where the conversion
is ambiguous, surfaces the alternatives for the learner to confirm rather than choosing silently.

**The reading is written with the phones the inventory owns.** A diphthong is one phone in the pack's
inventory (`eɪ`, `aɪ`, `oʊ`) and one symbol in the engine's own reading of the word — `lˈaɪt` for
"light" — so that is what an imported word carries. The planner expands a diphthong into the two
halves it is spoken in, and those halves are not inventory phones; the corpus's own writer drops a
phone it cannot name, so an expanded reading would store the word with holes in it. The drill's own
attempts read the same way, so an imported word and a practised one hold the same phones.

**The CSV's only required column is `word`.** `ipa` or `phonetic`, `reading`, `accent`, `language`
and `syllables` are all optional, because a real dictionary carries some columns and not others: an
English CSV has no `reading` column and a Japanese one has no `ipa` column. A header without `word`
is an error that names the column, and a row with the wrong number of fields is an error that names
the row.

## The contract changes

Two contracts change. Both are additions to a shape that is already right.

### The target contract, version 2

The fields that change, and why each one is needed.

| Field | Change |
| --- | --- |
| `version` | `2` — a bump, and the bump rule is restated rather than inherited (conflict **C9**) |
| `language` | **new, required** — the language identity of the target, with its locale and variant |
| `pack` | **new, required** — the pack that produced it and the pack's version |
| `phonemes[].syllable` | **new, optional** — the syllable index, where the language has syllables |
| `phonemes[].mora` | **new, optional** — the mora index, where the language has moras |
| `phonemes[].prosody` | **new, optional** — prominence, tone, pitch accent |
| `phonemes[].kind` | unchanged in name, but its vocabulary becomes **documented** rather than implicit (conflict **C2**) |
| `focus` | stops being `None` in the core; the pack supplies it (conflict **C10**) |

The version bump is not optional and not merely tidy. The version-1 rule says additive fields do
not bump the version — but a version-1 consumer reading a version-2 contract would apply English
timing and English syllable assumptions to a Japanese pack's target, silently. The rule that
protected the old contract is the rule that has to change with it.

### The scorecard contract

| Field | Change |
| --- | --- |
| `confidence` | **new, required at the scorecard level** — how much the provider trusts its own answer |
| `limitations` | **new, required at the scorecard level** — what this attempt could not be judged on, in words |
| `intelligibility` | **new, optional** — kept **separate** from the five sub-scores, because it answers a different question |
| `reasons` | already present, and already correct: a null score carries a reason and never a zero |

The vision's requirement that accuracy, intelligibility and confidence be told apart is a contract
change, not a modelling change. The words "confidence" and "limitations" appear nowhere in the
contract today.

## Where the new surfaces live

A decision with a cost, stated rather than assumed.

| Tree | What lives there | Why |
| --- | --- | --- |
| `vendor/chimera-vocal-synth/src/ui/` | the engine adapter and the target-rendering visuals: `AnatomyView`, `VowelMap`, `SpectrumView`, `Spectrogram`, `Screen`, `Chip`, `Controls`, and the drill surface as it stands | it is a vendored trim of upstream; everything in it is engine-bound or already working |
| `src/` | **every new surface**: the exercise runtime, the dictionary, the curriculum browser, the package browser, the provider adapters, the importer adapters, the store | it is the application's own tree, and it is where upstream merges will never reach |

The drill-specific components — `PhoneSlider`, `PhoneTimeline`, `RecordPanel`, `TargetScreen`,
`ScorecardPanel`, `MeasurementPanel`, `ItemPicker` — are product surfaces that happen to sit in
the vendored tree. **Moving them is recommended but deferred**: it is a large, mechanical diff
with no user-visible gain, against a tree that works. The cost of deferring is that the vendor
delta keeps growing and every re-vendor has to decide again. Revisit it at the first re-vendor,
not before.

## What does not change

The working capability that the platform work must not break.

It is listed in [[lat.md/research/platform-gap]] under "What must be preserved": the live mouth,
the native render path with no WASM, the scrubber's carrier model, the speed re-render, the
capture path and its privacy property, the geometry commands, the word's own pitch under the
hand, the scorecard contract's shape, and the pinned build.

## The dependency rules

What may depend on what. These are the rules that keep the layering honest.

- The **engine core** depends on nothing above it.
- A **pack** depends on the target contract and on nothing else. It never imports application
  code.
- The **application** depends on the contracts and on the *interfaces* in this document. It never
  depends on a specific pack, provider, importer or lesson package.
- The **assessment provider** depends on the contract and on the pack's phoneme inventory — never
  on the UI.
- A **lesson package** depends on template ids and a contract version. Never on a provider.
- The **learner store** depends on nothing, and holds no content.

Every one of these is a restatement of principle 10, and every one of them is checkable: a
violation shows up as an import that crosses a layer.
