# Lesson package spec

The contract a lesson package must satisfy: what a lesson declares, what it may score, and what it
must say when it cannot.

> A lesson package is a **content contract**, not a service boundary. The numbered rules in §3 are
> the substance and they survive whatever the schema becomes; the field names below are one
> realisation of them.

## Scope

The shape of a lesson package, the rules a lesson must obey, a fully worked example (the /ɹ/
branch), the degraded variant that says "I cannot score this", and the validation rules a loader
has to enforce.

The delivery order — the lesson model, then the schema and loader, then prerequisites, review
scheduling, recommendation and packaging — is in [[lat.md/plans/platform-roadmap]].

Companions: [[lat.md/product/curriculum]] (the curriculum this format has to carry) ·
[[lat.md/product/learning-path]] (the evidence) ·
[[lat.md/product/spelling-strand]] (the strand that adds §10)

---

## 1. What the format has to satisfy

Straight from the graph, so a future implementer does not have to re-derive them:

| Requirement | Source |
| --- | --- |
| A lesson is **data**. It declares content and configuration; it does not execute code. | `lat.md/product/vision` §Community content packages |
| The application implements the **templates**; the pack supplies content and parameters. | `lat.md/architecture/platform-target.md` §Layer 4 |
| A package declares the **capability** it needs — `needs: ["alignment"]` — **never a provider id**, so a provider swap does not break it. | `lat.md/architecture/platform-target.md` §Layer 6; Gate 7 / P7.6 |
| Every package carries `version`, `dependencies`, `compatibility`, `licence`, `authors`, and a `contentHash`. | same |
| Validation reports **per item**, not per package: a package with three bad items is refused with all three named. | **P7.2** |
| A lesson package never imports application code, and never contains the learner's data. | `lat.md/architecture/platform-target.md` §Layer 2, §Dependency rules |
| Every score names a measurement and a reference distribution; a missing reference is `null` with a reason, never `0`. | `lat.md/specs/scoring-spec` §Hard rules |
| Intelligibility is kept **outside** the five sub-scores. | `lat.md/specs/scoring-spec`; **P1.7** |

---

## 2. The two levels

A **package** is what gets distributed and installed. A **lesson** is inside it.

```text
lesson package                       (manifest — installable, versioned, licensed)
├── manifest.json                    id, kind, version, languages, dependencies,
│                                    compatibility, needs, licence, authors, contentHash
├── lessons/
│   ├── en.lesson.rl.discriminate.json
│   ├── en.lesson.rl.produce.json
│   └── ...
└── assets/
    └── audio/                       anything that is not synthesised at runtime
```

The manifest's `needs` is the **capability** list for the whole package:

```json
"needs": ["alignment", "acoustic_measurements", "formants", "reference_norms"]
```

Not `"needs": ["mfa", "whisper"]` — that is the rule Gate 7 tests.

---

## 3. The rules (the part that matters)

Ten rules, R-1 to R-10. A lesson that breaks any of them produces a score the learner cannot act
on, so a loader that enforces them is what keeps the curriculum honest.

### R-1 — A lesson declares its stage, and the stage declares its dependencies

The six stages are the graph's. P4.6 requires every shipped lesson to declare its stage and the
stages to be in order.

| Stage | May depend on | May not depend on |
| --- | --- | --- |
| 1 sound awareness | the visualiser | any scorer |
| 2 discrimination | native audio for both members of a pair | the production scorer |
| 3 production | alignment + a native norm for the phone in that word position | a norm that does not exist |
| 4 syllables and words | stage 3 for the phones involved | the syllable view, **until it exists** |
| 5 connected speech | stages 3–4 | the prosody provider, **until P6.5** |
| 6 practical speaking | 1–5 | a rubric, **until P3.4 defines one** |

### R-2 — A lesson's word set must satisfy the corpus rule, per item

> A word may be drilled only if the reference corpus contains it, and the reference for that
> word's phone must be strong enough to be a distribution.

"Strong enough" needs a number. From the measured data in [[lat.md/product/learning-path]] §6, the
thresholds are:

| Rule | Threshold | Why |
| --- | --- | --- |
| `reference.available = false` when the phone's token count in that word is **< 6** | n ≥ 6 | `about`, `think`, `sink`, `load` are n = 2 with σ = 0 — not a distribution |
| `reference.available = false` when the **speaker count** is **< 5** | s ≥ 5 | the scorecard's hard rule asks for a speaker count; 2 speakers is not a norm |
| a duration reference needs a **non-degenerate σ** | σ > 0 | σ = 0 means one value |
| the reference block carries `source`, `speakers`, and the **norms version** | always | `lat.md/specs/scoring-spec` §Hard rules |

The thresholds themselves are a fork (see [[lat.md/product/learning-path]] §11); n ≥ 6 / s ≥ 5 is a
starting point derived from the data, not a law.

### R-3 — Every item that cannot be scored says so, in words

A lesson item is allowed to exist without a score. It must carry the reason, and the reason must
reach the UI:

```json
"reference": {
  "available": false,
  "reason": "no usable native reference: /θ/ in \"think\" occurs 2 times across 2 speakers in the TSP corpus",
  "source": "tsp"
}
```

This is `lat.md/agents/agent-rules.md` — *"no silent degradation"* — applied to lesson content.
Today `DRILL_ITEMS` (`vendor/chimera-vocal-synth/src/ui/items.ts:33-98`) cannot express it.

### R-4 — A target is either text or explicit IPA, never text-with-an-assumption

The engine's text path applies unstressed-vowel reduction, which collapses the /ɪ/ ~/iː/ contrast
(`ship` and `sheep` both become `ʃˈɪp`). So:

| Target kind | When | Example |
| --- | --- | --- |
| `text` | the word's own G2P is the target | `"write"` |
| `ipa` | the contrast is carried by something the G2P destroys — vowel length, or a phone the lexicon does not mark | `"ʃˈiːp"` |

Verified: `chimera render text out.wav sheep male` → `ʃˈip`;
`chimera render speech out.wav ʃˈiːp male` → `ʃ@0.110 i@0.215 p@0.470`.

### R-5 — The IPA shown to the learner comes from the **plan**, never from the G2P

The planner expands some symbols before rendering (`ɚ` → `ɝ`, `əɝ` → `ə` + `ɝ`), so the G2P string
and the plan's segments can differ. `chimera render text out.wav buttercup male` prints
`bˈʌɾɚkʌp` but the plan's segments read `bˈʌɾɝkʌp`.

A lesson that displays the G2P string shows the learner a phone the engine never produced.

The lesson therefore declares **which** IPA it wants (`text` or `ipa`), and the runtime always
takes the displayed IPA from the rendered target's plan segments.

### R-6 — A perception exercise is scored as a choice, never through the scorecard

The learner picks which of two words they heard. That is a perception accuracy, not a
pronunciation score, so it must not touch the five sub-scores — which describe the learner's own
production (`lat.md/specs/scoring-spec`).

### R-7 — A production exercise declares which dimensions it may score, and which it may not

Not every phone supports every dimension. The measurement list must be explicit, and any
dimension the data cannot support is **excluded and reported** (the scorecard's `excluded`
field), never silently zeroed.

Two dimensions are known to be unsupportable from the current corpus, from
[[lat.md/product/learning-path]] §6:

- **Duration for /ɹ/ vs /l/** — the distributions overlap almost entirely
  (`write` /ɹ/ 90 ms vs `light` /l/ 80 ms; `right` /ɹ/ 70 ms vs `light` /l/ 80 ms).
- **Duration for /ð/** — `then` has a median of **10 ms** (n = 5, σ = 16), which is the phone
  boundary resolution; the usable /ð/ reference is `the` (1,423 tokens, 23 speakers, median 40 ms).

**And a third case, which is a scoping rule rather than an exclusion.** A phone may be perfectly
measurable in general and still not be measurable *in the word the lesson uses*. Three measured
cases, from [[lat.md/product/curriculum]] §4.2:

- **Word-final before a pause.** Word-final /t/ is 160 ms before a pause and 60 ms before a
  consonant. A single phone-level reference is the median of a mixture, and a learner who says
  "night" with the native released /t/ is scored against the unreleased mode.
- **The rhotic vowel.** The /ɹ/ after a vowel is the offglide of an r-coloured vowel (165 ms at an
  utterance end), not the consonantal /ɹ/ (50 ms word-medial). A lesson must not put `shore` or
  `air` in the /ɹ/ word set at all.
- **The coda /l/.** The post-vocalic coda /l/ of "well" (150 ms, IQR ×3.25 in `pole`) is not the
  pre-vocalic /l/ of "light" (80 ms).

**Consequence:** the reference block's key must carry the **utterance context** — `final+pause`,
`final+consonant`, `final+vowel`, `medial`, `initial` — not the word position alone. A lesson
that names only a phone and a word is under-specified, and the loader must refuse it rather than
score it against a mixture.

### R-8 — The lesson carries its sources and its licence

Every teaching claim in a lesson has a source, and the licence travels with the content. See §6.

### R-9 — A lesson may name a corpus, but never a provider

`needs` names capabilities. The corpus is named in the lesson's `provenance`, because the
reference block has to name its `source` anyway — but a lesson never names a *scoring provider*,
and never names an engine command.

### R-10 — Feedback mode is per exercise

Motor-learning research is a standing caution against continuous external feedback. So each
production exercise declares one of:

| Mode | What the learner sees |
| --- | --- |
| `kr` | the score only |
| `kp` | the spectrogram, formant point, articulator view — no score |
| `kp+kr` | both |
| `none` | nothing until the end of the run (a "feedback-off" attempt) |

A run should contain at least one `none` exercise, or the learner is being trained to read the
chart rather than to produce the phone.

---

## 4. The shape

Fields are marked **\[real\]** when they map to something that exists today, and **\[new\]** when
they need a task.

```jsonc
{
  "id": "en.lesson.rl.discriminate",        // [new] P4.1
  "version": 1,                             // [new] P4.1
  "kind": "lesson",

  "language": "en",                         // [real] target contract v2 `language` (D8, P1.2)
  "pack": { "id": "...", "version": "..." },// [real] target contract v2 `pack` (P1.2)
  "contract": { "targetSpec": 2, "scorecard": 1 },   // [new] P4.2

  "stage": 2,                               // [new] P4.6 — one of the six
  "title": "Telling /ɹ/ from /l/",
  "objective": "…",                         // [new] P4.1 "lesson objectives"
  "focus": ["ɹ", "l"],                      // [real] `focus` in TargetSpec; [new] as a list

  "level": {                                // [new] P4.1 — four axes, never one number
    "contrastLoad": 5,                      // 1-5, functional load
    "articulatoryComplexity": 4,            // 1-5, and whether a calibratable target exists
    "confusability": 5,                     // 1-5, how easily it is confused with its neighbour
    "corpusSupport": "strong"               // strong | usable | weak | none
  },

  "confusableWith": [                       // [new] P4.1 — the pairs ARE the curriculum
    {
      "ipa": "l",
      "perceptionEvidence": "…",            // a citation
      "productionEvidence": "…",
      "transferEvidence": "…",
      "substitution": "/l/ for /ɹ/"         // what the coaching text warns about
    }
  ],

  "subLessons": [                           // [new] P4.1 — the fixed eight-rung ladder
    { "id": "sound.identify",  "template": "perception",  "scored": "choice" },
    { "id": "sound.produce",   "template": "production",  "scored": "phone" },
    { "id": "pair.identify",   "template": "perception",  "scored": "choice" },
    { "id": "word.initial",    "template": "production",  "scored": "phone", "corpusBucket": "initial" },
    { "id": "word.medial",     "template": "production",  "scored": "phone", "corpusBucket": "medial" },
    { "id": "word.final",      "template": "production",  "scored": "phone", "corpusBucket": "final" },
    { "id": "phrase",          "template": "production",  "scored": "phone" },
    { "id": "free",            "template": "application", "scored": "rubric" }
  ],

  "spelling": {                             // [new] P4.1 — the parallel four-rung ladder
    "patterns": [ { "grapheme": "…", "ipa": "…", "exceptions": [ "…" ] } ],
    "subLessons": [
      { "id": "spell.identify", "template": "perception" },
      { "id": "spell.read",     "template": "production" },
      { "id": "spell.write",    "template": "production" },
      { "id": "spell.transfer", "template": "application", "needsCorpus": false }
    ]
  },
  // The worked spelling lesson — one lesson, all four rungs, the three-way comparison, and the
  // engine work the strand needs — is §10.

  "prerequisites": ["en.lesson.orient"],    // [new] P4.1 / P4.3

  "teaches": [                              // [new] P4.1 — stage-1 content, unscored
    {
      "ipa": "ɹ",
      "name": "alveolar approximant",
      "articulation": "…",                  // [new]
      "articulators": ["ttX","ttY","ttCurl","lipProt","lipWidth","root"],  // [real] `targets.dominant`
      "contrast": { "ipa": "l", "difference": "…" },
      "substitutions": ["/l/ → /ɹ/"],       // [new] teaching note
      "source": { "id": "…", "licence": "…" }   // R-8
    }
  ],

  "exercises": [ /* §5 */ ],

  "review": {                               // [new] P4.4
    "schedule": "spaced",
    "intervalDays": [1, 3, 7, 16, 35],
    "rule": "reschedule when the phone's measure has not moved",
    "ruleText": "This will come back on {date} because your /ɹ/ has not changed since {date}."
  },

  "sources": [ /* R-8 */ ],
  "provenance": {                           // [new]
    "corpus": { "id": "tsp", "licence": "BSD-2-Clause", "normsVersion": "…" },
    "derivedFrom": ["lat.md/product/curriculum", "lat.md/adr/0002"]
  }
}
```

### The three template invocations

Parameter names follow `lat.md/architecture/platform-target.md` §Layer 4.

```jsonc
// perception — "the stimulus set, the question, the answer key, the tolerance"
{ "template": "perception", "kind": "minimal_pair", "scoring": { "kind": "choice_accuracy", "intoScorecard": false }, "items": [ … ] }

// production — "the target, the recording window, the scoring provider, the feedback"
{ "template": "production", "target": { … }, "window": { … }, "score": { … }, "feedback": { … } }

// application — "the prompt, the expected content, the rubric, the provider"
{ "template": "application", "prompt": { … }, "expected": [ … ], "rubric": { … } }
```

Note that the production template's "scoring provider" slot is written as a **capability**
(`"score": { "capability": "acoustic" }`), not a provider id. That is the whole point of R-9.

### The perception item, as it is built

The perception template is implemented, so its item shape is settled rather than provisional
([[lat.md/architecture/exercise-runtime]]).

```jsonc
{
  "id": "rl.right.light",
  "prompt": "Which one did you hear?",
  "stimuli": [                                  // what can be heard
    { "kind": "text", "value": "right", "body": "male" },
    { "kind": "text", "value": "light", "body": "male" }
  ],
  "options": [                                  // what can be answered
    { "id": "right", "label": "right", "ipa": "ɹˈaɪt" },
    { "id": "light", "label": "light", "ipa": "lˈaɪt" }
  ],
  "stimulusOptions": [0, 1],                    // for each stimulus, the option that names it
  "contrast": "/ɹ/ ~ /l/",
  "explain": "The tip of the tongue is drawn back and bunched for /ɹ/; for /l/ it lies flat…"
}
```

**Three things about this shape, and why each one changed.**

1. **There is no `answer` index; there is `stimulusOptions`.** The answer to an item is
   `stimulusOptions[play]` — the option that names the stimulus that was actually played — and
   `play` is chosen at run time. A fixed answer index means the same member of the pair is played
   every time, and a learner who always hears the first word learns the position, not the sound.
2. **There is no `reference` block.** A perception exercise is scored on the choice, and the
   measurement is the choice the learner made and the reference is the answer key. A duration
   reference would be measuring the wrong thing — and for /ɹ/ ~ /l/ the duration distributions
   overlap almost entirely, which is the note this very example used to carry.
3. **A stimulus is `text` or `ipa`, not a word with an audio block.** A stimulus is rendered by the
   engine, and the engine has two paths: the dictionary for a word, and its own IPA front end for
   explicit IPA. The IPA path is not a convenience — the dictionary cannot mark vowel length, so
   the length contrasts have to be authored as IPA (R-4).

**The three kinds the template has**, and what varies in each:

| Kind | The learner hears | The learner picks |
| --- | --- | --- |
| `minimal_pair` | one member of a pair, one phone apart | which of the two words they heard |
| `pronunciation_choice` | one word | which reading of it is right |
| `prosody_choice` | one word, said with a particular stress or syllable count | which reading they heard |

`grapheme_choice`, the spelling strand's rung, is **not** one of them: it plays nothing, so the
item has no stimulus, and it stays with P4.2 ([[lat.md/plans/platform-roadmap]]).

---

## 5. Worked example — the /ɹ/ branch

The /ɹ/ branch is the flagship: the best corpus support of the six focus phones, the
highest-priority contrast for the widest range of first languages, and two phones that duration
cannot tell apart.

It is also where every rule bites at once — one of the two phones has no constriction area, so it
must be coached by articulator position. Two lessons: a discrimination lesson and a production
lesson, the second depending on the first.

### 5.1 `en.lesson.rl.discriminate` — stage 2

The discrimination lesson for the /ɹ/–/l/ contrast: two stimuli, one choice, scored as a choice
and never written to the scorecard.

```json
{
  "id": "en.lesson.rl.discriminate",
  "version": 1,
  "kind": "lesson",
  "language": "en",
  "pack": { "id": "phoneme-coach.pack.en", "version": "0.1.0" },
  "contract": { "targetSpec": 2, "scorecard": 1 },

  "stage": 2,
  "title": "Telling /ɹ/ from /l/",
  "objective": "Tell an English /ɹ/ from an English /l/ by ear, in words you already know.",
  "focus": ["ɹ", "l"],
  "prerequisites": ["en.lesson.orient"],

  "exercises": [
    {
      "id": "rl.disc.1",
      "template": "perception",
      "kind": "minimal_pair",
      "instruction": "One word is played. Say which one it was.",
      "scoring": { "kind": "choice_accuracy", "intoScorecard": false },
      "items": [
        {
          "id": "rl.right.light",
          "prompt": "Which one did you hear?",
          "stimuli": [
            { "kind": "text", "value": "right", "body": "male" },
            { "kind": "text", "value": "light", "body": "male" }
          ],
          "options": [
            { "id": "right", "label": "right", "ipa": "ɹˈaɪt" },
            { "id": "light", "label": "light", "ipa": "lˈaɪt" }
          ],
          "stimulusOptions": [0, 1],
          "contrast": "/ɹ/ ~ /l/",
          "explain": "The tip of the tongue is drawn back and bunched for /ɹ/; for /l/ it lies flat on the ridge and the air goes down the sides of it."
        },
        {
          "id": "rl.think.sink",
          "prompt": "Which one did you hear?",
          "stimuli": [
            { "kind": "text", "value": "think", "body": "male" },
            { "kind": "text", "value": "sink", "body": "male" }
          ],
          "options": [
            { "id": "think", "label": "think", "ipa": "θˈɪŋk" },
            { "id": "sink", "label": "sink", "ipa": "sˈɪŋk" }
          ],
          "stimulusOptions": [0, 1],
          "contrast": "/θ/ ~ /s/",
          "explain": "For /θ/ the tongue tip touches the teeth and the air hisses between them; for /s/ the tip sits further back on the ridge and the groove is narrower."
        }
      ],
      "notes": [
        "The pair is `right`~`light`, and NOT `are`~`all`: the /ɹ/ in `are` is the offglide of an r-coloured vowel and the /l/ in `all` is a coda /l/, so neither member carries the segment the lesson teaches (lat.md/product/curriculum §4.2).",
        "Duration does not discriminate /ɹ/ from /l/ in this corpus: the medians differ by 10 ms in one direction in one pair and by 10 ms in the other direction in the other, and the distributions overlap almost completely. So the exercise is scored on the learner's CHOICE, and no duration reference is carried at all.",
        "The IPA of each option is the IPA the engine renders for it, and the core checks it against the plan before the exercise is offered: a lesson that shows one IPA and plays another teaches the wrong thing.",
        "The stimuli are the engine's own renditions, so the learner hears one token per word. Native audio for both members of a pair is the stage-2 requirement (R-1), and it arrives with the reference audio packages (lat.md/product/vision)."
      ]
    }
  ],

  "review": {
    "schedule": "spaced",
    "intervalDays": [1, 3, 7, 16, 35],
    "rule": "reschedule_when_measure_stalls",
    "ruleText": "This will come back on {date} because your /ɹ/ has not moved since {date}."
  },

  "sources": [
    { "id": "tsp-alignments", "kind": "corpus",
      "citation": "TSP Speech Database v2 (Kabal & McGill, 2018); alignments by Montreal Forced Aligner 3.4.3 with english_us_arpa v3.0.0",
      "licence": "BSD-2-Clause", "scope": "reference durations and speaker counts" }
  ],
  "provenance": {
    "corpus": { "id": "tsp", "licence": "BSD-2-Clause", "normsVersion": "tsp-ipa-arpa-v1" },
    "derivedFrom": ["lat.md/product/curriculum", "lat.md/adr/0002-native-speaker-norms-as-ground-truth"]
  }
}
```

### 5.2 `en.lesson.rl.produce` — stage 3

The production lesson for the same contrast: the learner says the word, and the attempt is scored
on the dimensions the reference can carry, with the rest excluded and the reason stated.

```json
{
  "id": "en.lesson.rl.produce",
  "version": 1,
  "kind": "lesson",
  "language": "en",
  "pack": { "id": "phoneme-coach.pack.en", "version": "0.1.0" },
  "contract": { "targetSpec": 2, "scorecard": 1 },

  "stage": 3,
  "title": "Making /ɹ/",
  "objective": "Produce an /ɹ/ whose acoustic signature falls inside the native distribution for that word, and say what to move when it does not.",
  "focus": ["ɹ"],
  "prerequisites": ["en.lesson.rl.discriminate"],

  "teaches": [
    {
      "ipa": "ɹ",
      "name": "alveolar approximant",
      "articulation": "The tip of the tongue is drawn back and bunched, the lips are pushed forward and spread, and the tongue root is pulled back. It is an approximant: there is no complete closure, and there is no meaningful constriction area to name.",
      "articulators": ["ttX", "ttY", "ttCurl", "lipProt", "lipWidth", "root"],
      "targets": { "ttX": 5.35, "ttY": 9.35, "ttCurl": 0.85, "lipProt": 0.5, "lipWidth": 0.3, "root": -0.6 },
      "constrictionAreaCm2": null,
      "coachingRule": "Because /ɹ/ has no constriction area, the coaching text names articulators and centimetres and never an area. Compare /l/: tip flat on the ridge (ttX 6.25, ttY 9.68), lateral channel open (Lateral 1.0).",
      "contrast": { "ipa": "l", "difference": "tongue tip bunched and back vs flat and forward; lateral channel closed vs open" },
      "substitutions": ["/l/ for /ɹ/"],
      "source": { "id": "chimera-inventory", "licence": "MIT",
                  "citation": "vendor/chimera-vocal-synth/crates/chimera/src/phonetics/inventory.rs:226,231" }
    }
  ],

  "exercises": [
    {
      "id": "rl.prod.1",
      "template": "production",
      "instruction": "Say the word. The app shows you where you were against the native speakers.",
      "target": { "kind": "text", "word": "write", "body": "male", "focus": "ɹ" },
      "window": { "mode": "auto", "maxS": 2.0 },
      "score": {
        "capability": "acoustic",
        "dimensions": ["correctness", "accuracy", "completeness"],
        "excluded": ["fluency"],
        "excludedReason": "Duration does not discriminate /ɹ/ from /l/ in the reference corpus; the fluency sub-score would be measuring the wrong thing."
      },
      "feedback": { "mode": "kp+kr", "showFormants": false, "showArticulator": true, "showSpectrogram": true }
    },
    {
      "id": "rl.prod.2",
      "template": "production",
      "instruction": "Say it again.",
      "target": { "kind": "text", "word": "right", "body": "male", "focus": "ɹ" },
      "window": { "mode": "auto", "maxS": 2.0 },
      "score": {
        "capability": "acoustic",
        "dimensions": ["correctness", "accuracy", "completeness"],
        "excluded": ["fluency"],
        "excludedReason": "Same reason as rl.prod.1."
      },
      "feedback": { "mode": "none" }
    },
    {
      "id": "rl.prod.3",
      "template": "production",
      "instruction": "Say it again.",
      "target": { "kind": "text", "word": "road", "body": "male", "focus": "ɹ" },
      "window": { "mode": "auto", "maxS": 2.0 },
      "score": {
        "capability": "acoustic",
        "dimensions": ["correctness", "accuracy", "completeness"],
        "excluded": ["fluency"],
        "excludedReason": "Same reason as rl.prod.1."
      },
      "feedback": { "mode": "kr" }
    }
  ],

  "review": {
    "schedule": "spaced",
    "intervalDays": [1, 3, 7, 16, 35],
    "rule": "reschedule_when_measure_stalls",
    "ruleText": "This will come back on {date} because your /ɹ/ has not moved since {date}."
  },

  "sources": [
    { "id": "tsp-alignments", "kind": "corpus",
      "citation": "TSP Speech Database v2 (Kabal & McGill, 2018)",
      "licence": "BSD-2-Clause", "scope": "reference durations and speaker counts" }
  ],
  "provenance": {
    "corpus": { "id": "tsp", "licence": "BSD-2-Clause", "normsVersion": "tsp-ipa-arpa-v1" },
    "derivedFrom": ["lat.md/product/curriculum", "lat.md/adr/0002-native-speaker-norms-as-ground-truth"]
  }
}
```

### 5.3 What a future implementer should take from this

What the two worked lessons above demonstrate about the format itself.

| The example shows | Because |
| --- | --- |
| A perception exercise scored on **choice**, never on the scorecard | R-6 |
| A perception exercise carrying **no reference block at all** | the measurement is the choice and the reference is the answer key; a duration reference would be measuring the wrong thing |
| The answer key as `stimulusOptions`, with the played member chosen at run time | a fixed `answer` index teaches the position, not the sound |
| `excluded` on the production score with a `excludedReason` | `lat.md/specs/scoring-spec` §Attempt-level totals |
| Three different feedback modes across three exercises | R-10 |
| An `ipa` stimulus rather than a `text` one, where the G2P cannot say the contrast | R-4 — `light` and `write` survive the G2P, but `sheep` does not |
| The articulator targets as numbers in centimetres, and `constrictionAreaCm2: null` | R-8, F-4 |
| `needs`-style capability names, never provider ids | R-9, Gate 7 |

---

## 6. The degraded variant — how a lesson says "I cannot score this"

The /θ/ branch has the same shape, but its v1 word `think` fails the corpus rule. Here is how the
format expresses that without lying.

```json
{
  "id": "rl.prod.th.legacy",
  "template": "production",
  "target": { "kind": "text", "word": "think", "body": "male", "focus": "θ" },
  "score": {
    "capability": "acoustic",
    "dimensions": [],
    "excluded": ["correctness", "accuracy", "fluency", "completeness", "prosody"],
    "excludedReason": "no usable native reference: /θ/ in \"think\" occurs 2 times across 2 speakers in the TSP corpus, so there is no distribution to compare against"
  },
  "feedback": { "mode": "kp", "showSpectrogram": true, "showArticulator": true },
  "notes": [
    "This exercise still teaches: the spectrogram and the articulator view show what /θ/ looks like and what the tongue has to do.",
    "It does not produce a score. The UI says why.",
    "Replacing the word with \"thin\" (18 tokens, 12 speakers, median 120 ms) turns it into a scored exercise."
  ]
}
```

The UI string is the point: **"no native-speaker reference for this sound yet"**, not `0`, not a
green check, not a missing button.

---

## 7. What the schema must settle

These are the decisions the schema has to make, and the questions the format above does
not answer.

| # | Question | Leaning | Why it matters |
| --- | --- | --- | --- |
| 1 | Does a lesson contain `teaches`, or is teaching content a separate package? | separate — teaching content is language-specific and reusable across lessons | `teaches` is the same for every lesson about /ɹ/; duplicating it per lesson is drift waiting to happen |
| 2 | Is the reference block inside the lesson, or in a reference package? | **a reference package** | `lat.md/product/vision` §Community content packages already names "reference audio packages" as a package type. The lesson should reference norms by id + version, and the norms ship separately |
| 3 | How is the target IPA specified — text, IPA, or both? | both, with `kind` choosing | R-4 |
| 4 | Where do the exercise parameters live — in the lesson or in a shared exercise file? | in the lesson | `lat.md/product/vision` §Community content packages shows an `exercises/` directory in the layout, but the vision also says "a lesson is a list of template invocations with parameters" (`platform-target.md` §Layer 4). These two are in tension; the roadmap does not settle it |
| 5 | How is a stage expressed so that P4.6 can check the order? | an integer + a `stage` name | P4.6's acceptance criterion is "every shipped lesson declares its stage, and the stages are in order" |
| 6 | How does a lesson reference another lesson's *content* rather than its completion? | not at all | a prerequisite is a gate, not an include |
| 7 | What is the unit of review scheduling — the lesson, the exercise, or the phone? | **the phone** | the store's `phone_mastery` is already the recurring-problem detector's input, and P4.4 says "a phone whose mastery has not improved is scheduled again" |
| 8 | How does the review rule state itself to the learner? | `ruleText` with placeholders | P4.4's acceptance criterion is "the rule that scheduled it is stated" |

---

## 8. Validation rules the loader should enforce

The graph's house style is that a validator names the field that failed
(**P5.1**: *"an invalid manifest is refused with the field named"*) and that validation is
**per item** (**P7.2**).

Minimum set, from the rules above:

| # | Rule | Failure message shape |
| --- | --- | --- |
| V-1 | `stage` is one of the six, and `prerequisites` reference lessons with a lower stage | "prerequisite 'x' is not in an earlier stage" |
| V-2 | every exercise's `template` is one of `perception`, `production`, `application` | "unknown template 'x'" |
| V-3 | every `needs` entry is a capability, never a provider id | "needs names a provider, not a capability" |
| V-4 | every `reference` with `available: true` carries `source`, `speakers` and a non-degenerate `durationSdS` when a duration is used | "reference for 'write' has no speaker count" |
| V-5 | every `reference` with `available: false` carries a `reason` | "reference for 'think' is unavailable and says nothing about why" |
| V-6 | every `target` has a `kind`, and `kind: "ipa"` carries explicit IPA | "target has no kind" |
| V-7 | every production exercise's `score.excluded` has a reason when it is non-empty | "excluded 'fluency' has no reason" |
| V-8 | every perception exercise sets `intoScorecard: false` | "a perception exercise must not write to the scorecard" |
| V-9 | every lesson's `sources` and `provenance` are present and non-empty | "lesson has no sources" |
| V-10 | every exercise's `feedback.mode` is one of `kr`, `kp`, `kp+kr`, `none` | "unknown feedback mode 'x'" |
| V-11 | every lesson declares all four `level` axes, and `corpusSupport` is one of the four values | "lesson has no level.contrastLoad" |
| V-12 | every `subLessons` entry's id is one of the eight ladder rungs, in order, with no gaps and no duplicates | "sub-lesson 'word.medial' is out of order" |
| V-13 | a `subLessons` entry with a `corpusBucket` names one of `initial`, `medial`, `final`, and the pack has words in that bucket | "sub-lesson 'word.final' needs the final bucket, which the corpus does not support" |
| V-14 | every `confusableWith` entry names an IPA symbol that appears in the lesson's `focus` or in its exercises' targets | "confusableWith names /ʒ/, which this lesson never targets" |
| V-15 | every `spelling.subLessons` entry's id is one of the four spelling rungs, and `spell.transfer` sets `needsCorpus: false` | "spell.transfer must not depend on the reference corpus" |
| V-16 | the four spelling rungs are all present, in order, with no gaps and no duplicates, and each rung's `template` is the one fixed for it (perception, production, production, application) | "the spelling ladder is missing 'spell.write'" |
| V-17 | `spell.read`'s word is in CMUdict, and the exercise either carries a `reference` with `available: true` or carries one with `available: false` and a reason | "spell.read's word 'comb' has no usable native reference and says nothing about why" |
| V-18 | `spell.write`'s target carries the word and hides it, and the word is in CMUdict | "spell.write has no word, so there is no answer key" |
| V-19 | `spell.transfer` carries no `reference` block at all, and its rubric names the three columns and marks the dictionary column as the truth | "spell.transfer's rubric does not say which column is the truth" |
| V-20 | the engine's own fallback output never appears in a `reference` block, and never in `score.dimensions` | "exercise 'spell.transfer.1' grades against the app's own fallback" |
| V-21 | every perception item offers at least two options, and every stimulus has an option that names it | "the item 'rl.right.light' has two stimuli and one answer" |
| V-22 | every perception option's `ipa` is the IPA the engine renders for it | "the option 'sheep' claims ʃˈiːp, and the engine renders ʃˈip" |
| V-23 | a perception item carries no `reference` block | "the item 'rl.right.light' carries a duration reference, and a choice is not scored against a distribution" |

**V-13 is the rule that makes the ladder honest.** A sub-lesson that needs a corpus bucket the
pack cannot fill is not shippable, and the validator says which bucket is missing rather than
letting the lesson ship and then fail to produce a score.

**V-15 is the rule that keeps the spelling strand cheap.** The transfer exercise — a novel word,
the learner's prediction, the app's rule, the dictionary's answer — needs no reference data at
all. It is the only exercise in the curriculum that works before the corpus grows. The spelling
strand's other validators — V-16 to V-20 — are developed with the worked spelling lesson in
§10.5.

**V-8 deserves a second look**, because it is the rule that keeps the perception stage honest: a
lesson author who wants a number from a discrimination exercise has to change the template or
change the contract, not just add a field.

**V-21 to V-23 are already enforced, by the core rather than by a future loader.** The perception
template's rules are checked where the content is read (`crates/drill-core/src/exercise.rs`): a broken
pack is refused with the exercise named, and the IPA an option claims is checked against the
plan the engine renders for it. A lesson that shows the learner one IPA and plays another
teaches the wrong thing, and that is not a thing the app should be able to ship.

---

## 9. What the loader has to enforce

The checks a loader must run before it accepts a lesson package.

1. **Read `lat.md/specs/scoring-spec` before writing the schema.** The scorecard's shape is
   already right (`vendor/chimera-vocal-synth/src/ui/contract.ts:186-224` mirrors it) and
   `src-tauri/src/scorecard.rs` has a Rust mirror with a `validate` function that already enforces
   "no score without a reference" and "null carries a reason". The lesson format should produce
   things that pass that validator.
2. **Do not extend `DRILL_ITEMS`.** `vendor/chimera-vocal-synth/src/ui/items.ts:33-98` is
   hardcoded, and it is now the **only** copy of the item list — the Rust copy that used to have
   to agree with it was the fixture dump's, and that dump is gone. P4.7 replaces the hardcoded
   list with a package. Until then, the worked example above is the replacement.
3. **The reference numbers in this document are computed, not transcribed.** They come from
   `vendor/chimera-vocal-synth/tools/tsp/alignment.tsv.gz` (45,510 rows: 10,956 word segments and
   34,554 phone segments across 1,374 recordings and 23 speakers). A future agent should re-derive
   them from the file rather than trusting this document, because the norms will be re-derived
   when the scoring formula changes (`lat.md/adr/0004` requires a norm refresh on any scoring
   change).
4. **The corpus labels are ARPAbet, not IPA.** `AH0` is the schwa and `AH1` is the STRUT vowel;
   `AX` does not occur. The IPA in a lesson is the *lesson's* vocabulary, and the mapping from
   ARPAbet to IPA is the pack's business.
5. **Do not let the lesson format name a provider.** Gate 7 exists for exactly this and P7.6 is
   the task that tests it.
6. **The single most likely thing to go wrong** is that a lesson author writes a duration score
   for a contrast that duration cannot discriminate, and the app reports a confident number about
   the wrong thing. R-7 and V-4 are the two defences.

---

## 10. Worked example — the spelling strand

The /ɹ/ branch in §5 is the flagship of the **pronunciation** ladder. This section is the
flagship of the **spelling** strand: one lesson, worked end to end, so that an agent writing
P4.2's loader has a concrete JSON to copy rather than a set of principles.

The strand itself is described in [[lat.md/product/spelling-strand]]; this section only shows how it is
carried by the format in §4. Four things are true of it before the JSON:

- **It is a parallel axis, not a ninth stage** ([[lat.md/product/spelling-strand]] §5, §8 fork 5). It joins
  the pronunciation ladder at exactly two points: the word-position rungs `word.initial`,
  `word.medial` and `word.final` join `spell.read`, and `spell.transfer` stands alone. Because
  the joins are the *word* rungs, the lesson below is **stage 4** and depends on a stage-3
  lesson.
- **It has four rungs and three templates.** `spell.identify` is a perception, `spell.read` and
  `spell.write` are productions, `spell.transfer` is an application — the three templates that
  exist today, with no fourth.
- **Its corpus requirements differ per rung, and only one of them needs the reference corpus.**
  `spell.identify` needs nothing; `spell.read` needs the word in CMUdict **and** in the
  reference corpus if the answer is to be scored against native norms; `spell.write` needs the
  word in CMUdict only; `spell.transfer` needs no corpus at all.
- **Its one piece of new engineering is small and it is not in the lesson.** The lesson is data;
  the engine is what has to grow. See §10.3.
- **Its stage number is a fork, not a fact.** [[lat.md/product/spelling-strand]] §8 fork 5 puts the strand
  parallel to stages 2–3; the unit below sits at **stage 4**, because the rung it rides is the
  word-position rung and because a stage-4 lesson may depend on the stage-3 production lesson
  for the phone it teaches (R-1). The human has to settle whether a spelling unit inherits the
  stage of the phone it teaches or the stage of the rung it joins.

### 10.1 `en.lesson.spell.silent` — stage 4

The unit is `en.spell.silent` from [[lat.md/product/spelling-strand]] §3.3 — the letters that carry
no sound.

The example uses `kn`, `wr`, `mb` and the silent `e`, because those are the four the lesson can
actually score, spell or transfer today.

```jsonc
{
  "id": "en.lesson.spell.silent",             // [new] P4.1
  "version": 1,                               // [new] P4.1
  "kind": "lesson",

  "language": "en",                           // [real] target contract v2 `language` (D8, P1.2)
  "pack": { "id": "phoneme-coach.pack.en", "version": "0.1.0" },  // [real] target contract v2 `pack` (P1.2)
  "contract": { "targetSpec": 2, "scorecard": 1 },               // [new] P4.2

  "stage": 4,                                 // [new] P4.6 — stage 4, "syllables and words"
  "title": "The letters that are not there",
  "objective": "Say and spell English words whose spelling contains a silent letter, and say out loud when the spelling will not tell you the sound.",
  "focus": ["ɹ", "n", "m"],                   // [real] `focus` in TargetSpec; [new] as a list

  "level": {                                  // [new] P4.1 — four axes, never one number
    "contrastLoad": 3,                        // three silent-letter families, one contrast each
    "articulatoryComplexity": 2,              // the mouth does the ordinary thing; what is missing is the letter
    "confusability": 3,                       // the confusion is orthographic, not acoustic
    "corpusSupport": "usable"                 // only /ɹ/ in "write" is scored; the rest is unscored by design
  },

  "confusableWith": [                          // [new] P4.1 — the pairs ARE the curriculum
    {
      "ipa": "ɹ",
      "perceptionEvidence": "the /ɹ/-/l/ pair of §5.1 ('write' /ɹ/, 'light' /l/) is the branch's perception load; here the learner has to hear that 'write' has no /w/ and 'know' has no /k/",
      "productionEvidence": "the word-medial consonantal /ɹ/ of 'write' is the reference of §5.1: n = 13 tokens across 9 speakers, median 90 ms, sd 28.7 ms — and duration does not separate /ɹ/ from /l/ (R-7)",
      "transferEvidence": "the transfer rung is the only exercise in the curriculum that tests whether a rule was learned rather than a word memorised ([[lat.md/product/spelling-strand]] §5)",
      "substitution": "sounding the silent letters: /wɹaɪt/ for 'write', /knoʊ/ for 'know', /kɑmb/ for 'comb'"
    },
    {
      "ipa": "n",
      "perceptionEvidence": "'know' opens with a sound its spelling does not promise; the learner hears /noʊ/ and has to decide which letter was silent",
      "productionEvidence": "no native norm is claimed for /n/ in this word set, so nothing about /n/ is scored (R-3)",
      "transferEvidence": "the same transfer exercise carries the /n/ case: 'know' is predicted from 'kn' → /n/ and checked against the dictionary",
      "substitution": "/knoʊ/ for 'know'"
    }
  ],

  "subLessons": [                              // [new] P4.1 — the fixed eight-rung ladder
    { "id": "sound.identify",  "template": "perception",  "scored": "choice" },
    { "id": "sound.produce",   "template": "production",  "scored": "phone" },
    { "id": "pair.identify",   "template": "perception",  "scored": "choice" },
    { "id": "word.initial",    "template": "production",  "scored": "phone", "corpusBucket": "initial", "spellingJoin": "spell.read" },
    { "id": "word.medial",     "template": "production",  "scored": "phone", "corpusBucket": "medial",  "spellingJoin": "spell.read" },
    { "id": "word.final",      "template": "production",  "scored": "phone", "corpusBucket": "final",   "spellingJoin": "spell.read" },
    { "id": "phrase",          "template": "production",  "scored": "phone" },
    { "id": "free",            "template": "application", "scored": "rubric" }
  ],
  // "spellingJoin" is [new] P4.1: it marks the rungs where the spelling strand joins the
  // pronunciation ladder ([[lat.md/product/spelling-strand]] §5). The three word-position rungs are the
  // only joins; spell.transfer stands alone, outside the ladder.

  "spelling": {                                // [new] P4.1 — the parallel four-rung ladder
    "patterns": [
      { "grapheme": "kn", "ipa": "n", "exceptions": [
          "knew — the k is silent but the vowel is not: English /nuː/, the app's own rules give /nɛw/",
          "know — the k is silent, and 'ow' here is /oʊ/, not the /aʊ/ of 'now'. The app's rules get this one right and the learner does not."
      ] },
      { "grapheme": "wr", "ipa": "ɹ", "exceptions": [
          "write — the w is silent and so is the final e: /ɹaɪt/",
          "wry — the w is silent, and the final y is /aɪ/: English /ɹaɪ/, the app's own rules give /ɹi/"
      ] },
      { "grapheme": "mb", "ipa": "m", "exceptions": [
          "comb — the b is silent and the vowel is long: English /koʊm/, the app's own rules give /kɑmb/"
      ] },
      { "grapheme": "e", "ipa": "", "exceptions": [
          "write — the final e is silent and the vowel before it is the long one: /aɪ/, not /ɪ/",
          "the final e is not always silent — 'be', 'he', 'we'. Silent e is a pattern, not a law."
      ] }
    ],
    "subLessons": [
      { "id": "spell.identify", "template": "perception" },
      { "id": "spell.read",     "template": "production" },
      { "id": "spell.write",    "template": "production" },
      { "id": "spell.transfer", "template": "application", "needsCorpus": false }
    ]
  },

  "prerequisites": ["en.lesson.orient", "en.lesson.rl.produce"],   // [new] P4.1 / P4.3

  "teaches": [
    {
      "ipa": "ɹ",
      "name": "alveolar approximant",
      "articulation": "The tip of the tongue is drawn back and bunched, the lips are pushed forward and spread, and the tongue root is pulled back. It is an approximant: there is no complete closure, and there is no meaningful constriction area to name.",
      "articulators": ["ttX", "ttY", "ttCurl", "lipProt", "lipWidth", "root"],
      "contrast": { "ipa": "l", "difference": "tongue tip bunched and back vs flat and forward; lateral channel closed vs open" },
      "substitutions": ["/l/ for /ɹ/", "sounding the silent letters: /wɹaɪt/ for 'write', /knoʊ/ for 'know', /kɑmb/ for 'comb'"],
      "source": { "id": "chimera-inventory", "licence": "MIT",
                  "citation": "vendor/chimera-vocal-synth/crates/chimera/src/phonetics/inventory.rs:226,231" }
    }
  ],
  // The phone's teaching content here is the same content as en.lesson.rl.produce (§5.2).
  // That duplication is exactly what §7 Q-1 warns about: the block belongs in a shared
  // package, not in every lesson that mentions the phone. The spelling-specific teaching
  // lives in `spelling.patterns`, which §4 has no other home for.

  "exercises": [
    {
      "id": "spell.identify.1",
      "template": "perception",
      "kind": "grapheme_choice",              // [new] P4.2 — the perception template's `kind` for a grapheme→sound choice
      "instruction": "Which sound do these letters make?",
      "items": [
        {
          "grapheme": "kn",                    // [new] P4.2 — a grapheme item, not a minimal pair
          "options": [ { "ipa": "n" }, { "ipa": "k" }, { "ipa": "ŋ" }, { "ipa": "k n" } ],
          "answer": 0,
          "scoring": { "type": "choice_accuracy", "intoScorecard": false },
          "feedback": { "show": ["choice"], "hide": ["duration"] }
        },
        {
          "grapheme": "wr",
          "options": [ { "ipa": "ɹ" }, { "ipa": "w" }, { "ipa": "wɹ" }, { "ipa": "r" } ],
          "answer": 0,
          "scoring": { "type": "choice_accuracy", "intoScorecard": false },
          "feedback": { "show": ["choice"], "hide": ["duration"] }
        },
        {
          "grapheme": "mb",
          "options": [ { "ipa": "m" }, { "ipa": "m b" }, { "ipa": "b" }, { "ipa": "n" } ],
          "answer": 0,
          "scoring": { "type": "choice_accuracy", "intoScorecard": false },
          "feedback": { "show": ["choice"], "hide": ["duration"] }
        }
      ],
      "notes": [
        "No corpus, no reference, no scorecard: this rung is a four-way choice (R-6).",
        "The four options are the four readings a learner actually has to choose between, and two of them are the mistakes — sounding the silent letter, or splitting a digraph.",
        "The item is not §4's perception item ({id, prompt, stimuli, options, stimulusOptions}): a grapheme is not a minimal pair, and nothing is played, so the item needs a grapheme and an option list. Marked [new] P4.2.",
        "The feedback here is `show`/`hide`, as in §5.1's perception items: a four-way choice has no production feedback to show. V-10's `feedback.mode` list is carried by the two production rungs and the transfer exercise below."
      ]
    },
    {
      "id": "spell.read.1",
      "template": "production",
      "instruction": "Read the word on the screen aloud.",
      "target": { "kind": "text", "word": "write", "body": "male", "focus": "ɹ" },
      "window": { "mode": "auto", "maxS": 2.0 },
      "reference": {
        "available": true,
        "source": "tsp",
        "phone": "ɹ",
        "position": "medial",                   // [new] P4.1 — R-7: the reference key must carry the utterance context
        "n": 13,
        "speakers": 9,
        "durationMedianS": 0.090,
        "durationSdS": 0.0287,
        "durationRangeS": [0.050, 0.150]
      },
      "score": {
        "capability": "acoustic",
        "dimensions": ["correctness", "accuracy", "completeness"],
        "excluded": ["fluency"],
        "excludedReason": "Duration does not discriminate /ɹ/ from /l/ in the reference corpus; the fluency sub-score would be measuring the wrong thing."
      },
      "feedback": { "mode": "kp+kr", "showFormants": false, "showArticulator": true, "showSpectrogram": true },
      "notes": [
        "The letters on screen are the target's own `word`. The app must not play the audio before the learner commits: playing it first would turn this into the `spell.write` rung.",
        "The word survives the engine's G2P, so `kind: \"text\"` is right (R-4); the IPA the learner sees afterwards comes from the rendered plan's segments, never from the G2P string (R-5).",
        "The reference is the word-medial consonantal /ɹ/ of §5.1 — the only scored item in the lesson, and it is scored because the corpus has it. `position` is new because R-7 requires the utterance context and §5.1's blocks predate that requirement."
      ]
    },
    {
      "id": "spell.write.1",
      "template": "production",
      "instruction": "Listen, then type the word.",
      "target": {
        "kind": "ipa",
        "ipa": "noʊ",
        "body": "male",
        "word": "know",                        // [new] P4.2 — the answer key: the word the learner has to produce
        "hideWord": true                       // [new] P4.2 — the UI shows the sound and never the letters
      },
      "window": { "mode": "auto", "maxS": 2.0 },
      "score": {
        "capability": "orthographic",          // [new] P4.2 — no orthographic scoring capability exists in the scoring spec yet
        "dimensions": [],
        "excluded": ["correctness", "accuracy", "fluency", "completeness", "prosody"],
        "excludedReason": "The answer is a spelling compared with CMUdict's spelling, not a measurement of the learner's speech, so no sub-score applies and nothing enters the scorecard."
      },
      "feedback": { "mode": "none" },
      "notes": [
        "The target carries no `focus`: a spelling drill has no focus phoneme — the target spec's `focus` names the phone the drill is about.",
        "The answer key is the dictionary's spelling of the word ([[lat.md/product/spelling-strand]] §8 fork 3): the learner is learning English, and the app's dictionary is the one being taught.",
        "The word only has to be in CMUdict. This rung needs no reference corpus, so it works before the corpus grows."
      ]
    },
    {
      "id": "spell.transfer.1",
      "template": "application",
      "instruction": "You have not met this word before. How will you say it? Write the sounds.",
      "prompt": {
        "kind": "word_prediction",             // [new] P4.2 — the application template's `prompt` for the spelling strand
        "word": "comb",
        "answerFormat": "ipa",
        "instruction": "Write the phonemes you would pronounce, using the app's inventory."
      },
      "expected": [
        {
          "kind": "dictionary",                 // [new] P4.2 — the shape of an `expected` entry
          "word": "comb",
          "ipa": "koʊm",
          "source": "cmudict"
        }
      ],
      "rubric": {
        "type": "three_way",                   // [new] P4.2 — the spelling strand's rubric
        "columns": [
          { "id": "learner",    "label": "Your prediction",        "source": "the learner" },
          { "id": "appRule",    "label": "The app's rule (a guess)", "source": "letter_to_sound" },
          { "id": "dictionary", "label": "English (the dictionary)", "source": "cmudict", "truth": true }
        ],
        "intoScorecard": false
      },
      "feedback": { "mode": "none" },
      "notes": [
        "`expected` holds the truth only. The app's own rule column is computed at run time from the engine's fallback, which is why the lesson does not carry it: it is a guess, not content.",
        "`needsCorpus: false` is declared on the rung in `spelling.subLessons`. This exercise needs no reference corpus, no reference block and no norms version — the only exercise in the curriculum that works before the corpus grows.",
        "Nothing here is scored into the scorecard. The app's own output is never a reference (see §10.3)."
      ]
    }
  ],

  "review": {
    "schedule": "spaced",
    "intervalDays": [1, 3, 7, 16, 35],
    "rule": "reschedule_when_measure_stalls",
    "ruleText": "This will come back on {date} because your /ɹ/ has not moved since {date}."
  },

  "sources": [
    { "id": "tsp-alignments", "kind": "corpus",
      "citation": "TSP Speech Database v2 (Kabal & McGill, 2018); alignments by Montreal Forced Aligner 3.4.3 with english_us_arpa v3.0.0",
      "licence": "BSD-2-Clause", "scope": "reference durations and speaker counts" },
    { "id": "cmudict", "kind": "dictionary",
      "citation": "CMU Pronouncing Dictionary (CMUdict), as vendored at vendor/chimera-vocal-synth/public/data/cmudict.txt.gz",
      "licence": "CMUdict licence (BSD-style; see vendor/chimera-vocal-synth/public/data/CMUDICT-LICENSE.txt)",
      "scope": "the dictionary's pronunciation and spelling — the truth the app compares against" },
    { "id": "chimera-lts-rules", "kind": "code",
      "citation": "vendor/chimera-vocal-synth/crates/chimera/src/phonetics/english.rs:411-428 (the 90 ordered rules) and :465-504 (letter_to_sound)",
      "licence": "MIT",
      "scope": "the app's own letter-to-sound fallback — a guess, never a reference" }
  ],
  "provenance": {
    "corpus": { "id": "tsp", "licence": "BSD-2-Clause", "normsVersion": "tsp-ipa-arpa-v1" },
    "derivedFrom": ["lat.md/product/curriculum", "lat.md/adr/0002-native-speaker-norms-as-ground-truth", "lat.md/specs/target-spec"]
  }
}
```

### 10.2 The three-way comparison — how the app answers

This is the screen [[lat.md/product/spelling-strand]] §4 introduces, and it is the reason the strand exists.
Three columns, and the app is careful about which one it believes:

```text
Word:                COMB
Your prediction:     /koʊm/     (you applied "mb" → /m/, so the b is silent)
The app's rule:      /kɑmb/     (the engine's rules: "c" → /k/, "o" → /ɑ/, "m", "b" — there is no "mb" rule)
The dictionary:      /koʊm/    (CMUdict: K OW1 M)
```

The same screen in its other state:

```text
Word:                KNOW
Your prediction:     /naʊ/     (you applied "ow" → /aʊ/, as in "now")
The app's rule:      /noʊ/     (the engine's rules: "kn" → /n/, then "ow" → /oʊ/ at a word boundary)
The dictionary:      /noʊ/    (CMUdict: N OW1)
```

Both columns that are not the learner's are labelled. The app's rule is always *the app's rule*,
never "the pronunciation"; the dictionary is always *the dictionary*. The three states the screen
can be in, and what the app says in each:

| State | Example | What the app says |
| --- | --- | --- |
| the learner and the dictionary agree | COMB — /koʊm/ | "Your prediction matches English." And then, because the app's rule disagrees with both: "The app's own rule is wrong here: it has no rule for `mb`." |
| the learner is wrong, the app's rule agrees with the dictionary | KNOW — /naʊ/ against /noʊ/ | "Your prediction was wrong and the app's rule is right. English says /noʊ/." |
| the learner agrees with the app's rule, the dictionary disagrees | WORK — the learner applies "or" → /ɔɹ/ and writes /wɔɹk/, and the app's rules agree (/wɔɹk/), but CMUdict has W ER1 K, /wɝk/ | "You and the app agree, and English does not: English says /wɝk/." The app does not pretend its own rule is the standard. |

**How the app gets each column**, in order:

1. **The learner's prediction.** The learner types phonemes from the app's own inventory, so the
   answer is always in the engine's inventory and never a string the app has to parse.
2. **The app's own guess.** The app asks the engine for the fallback's output for the word. The
   fallback is **90 ordered rules** (`english.rs:411-428`): the rule that fires is the first one in
   table order that matches — the table is ordered longest-grapheme-first, so the longer grapheme
   wins in practice — a rule applies only when **both** its left and its right context match
   (`match_ctx`, `english.rs:430-464`), and the contexts are written with `#` (word boundary), `V`
   (vowel) and `C` (consonant). It is a *guess*, and the app has to be able to say which rule
   fired and which characters it consumed — **which it cannot do today** (§10.3).
3. **The truth.** The app asks the dictionary (`EnglishG2P::word()`, CMUdict) for the word's
   pronunciation. This is the only column the app treats as the answer.
4. **The comparison.** The app shows all three, marks the learner's column as the learner's, the
   fallback's column as a guess and the dictionary's column as the truth, and names the rule
   that fired where it can. It says "the app's rule is wrong here" when the rule and the
   dictionary disagree; it does not say "English is wrong", because English is the dictionary.

**Why the app must show the fallback at all, and why it must show it as a guess.** Measured
against CMUdict's 124,893 lowercase alphabetic words, the fallback's exact phone sequence is
right **15.3 %** of the time (19,141 words); it gets the **phone count** right **62.5 %** of the
time (78,040 words); on a curated sample of 152 word slots in 35 pattern families it is exact
**61.2 %** of the time; and on the 116-word curated table in [[lat.md/product/spelling-strand]] it is exact
**60.3 %**. That is a good fallback and a bad teacher, and the screen is where the difference is
shown honestly rather than papered over. The strand teaches the **named failure modes** instead
of pretending the rules are the language: over-eager `V+C+V` → diphthong rules, no unstressed-vowel
reduction, `-ed`/`-es` handled only word-finally, context-blind `c` and `g`, and `-le` using a
dark /ɫ/ and an unpredictable vowel.

### 10.3 What the lesson requires from the engine and from the target contract

| Need | Where it comes from | Status |
| --- | --- | --- |
| the dictionary's pronunciation for a word | CMUdict, via `EnglishG2P::word()` | exists |
| the fallback's guess for a word | `letter_to_sound()`, `english.rs:465-504` | exists, but **not exposed over IPC** |
| which rule fired and which character span it consumed | a new trace over `letter_to_sound` that returns the rule and its span | **does not exist — new work** |
| the spelling of the answer | the word string itself | exists |
| a source flag for the app's own fallback | the target spec already flags the eSpeak fallback as `g2p_source: "espeak"` | the engine's **own** fallback is not flagged |
| the out-of-vocabulary word path | `lat.md/specs/target-spec` §The word path: the client falls back to eSpeak | the strand recommends the engine's own 90 rules instead |
| a comparison that is never graded | `lat.md/specs/scoring-spec` §Hard rules; `lat.md/adr/0002` | exists as a rule; the loader must implement it |

Four consequences, in order of how much they matter:

1. **Exposing the rule trace is the one piece of new engineering the strand needs, and it is
   small.** The engine has the rule table and the function; it does not report which rule fired
   or which characters it consumed. Without that, the app can show the fallback's output but
   cannot show *why*, and the screen loses its teaching value. It is a new command over
   `letter_to_sound` that returns, per span, the grapheme, the span and the phones — the same
   shape the port in [[lat.md/product/spelling-strand]] §2 was built against.
2. **The app must never present its own fallback as the truth.** The dictionary is the truth; the
   fallback is a guess. That is the scoring spec's "no silent degradation" applied to a
   prediction, and `lat.md/adr/0002`'s rule that the reference is native speech and never another
   model's output. Concretely: the fallback's output may appear in a `reference` block, in
   `score.dimensions`, or in any comparison the app calls a reference — never (V-20).
3. **The out-of-vocabulary word path is a fork for the human.** The target spec says the OOV path
   falls back to eSpeak, and the research found eSpeak's output is not inventory-safe
   (`lat.md/research/environment`). The strand recommends the engine's own 90 rules instead,
   because they are inventory-safe by construction and — the point — **teachable**. That is a
   change to the word path, not to the contract shape, and it belongs to [[lat.md/product/spelling-strand]]
   §8 fork 1.
4. **The app's own fallback needs a source flag.** The target spec already marks the eSpeak path
   as `g2p_source: "espeak"` so a bad transcription is visible rather than silent. The engine's
   own fallback needs the same treatment, or a learner will see a phoneme string with no
   indication that it was guessed.

### 10.4 Which rules the spelling lesson exercises

Which of the ten rules the spelling lesson exercises, and how.

| Rule | How the spelling lesson exercises it |
| --- | --- |
| R-1 | The lesson is stage 4 and its prerequisites (`en.lesson.orient`, `en.lesson.rl.produce`) are in earlier stages, so V-1 holds. The spelling strand is **not** a ninth stage: it rides the word-position rungs, which is what `spellingJoin` records. |
| R-2 | The corpus rule is applied **per rung**: `spell.identify` needs nothing; `spell.read` needs the word in CMUdict **and** in the reference corpus, and carries the /ɹ/ reference of §5.1; `spell.write` needs the word in CMUdict only; `spell.transfer` needs nothing. |
| R-3 | `spell.write` and `spell.transfer` cannot be scored against native speech, and both say so: `score.excluded` with a reason on the write, and no reference block at all on the transfer. |
| R-4 | `spell.read` uses `kind: "text"` (`write` survives the G2P); `spell.write` uses `kind: "ipa"`, because the sound the learner hears must not be recoverable from the letters. |
| R-5 | The IPA the learner sees after `spell.read` comes from the rendered plan's segments, never from the G2P string. |
| R-6 | `spell.identify` is scored as a choice: `scoring.intoScorecard: false`, and no duration is shown. |
| R-7 | `spell.read` declares `excluded: ["fluency"]` with the reason that duration does not separate /ɹ/ from /l/; `spell.write` excludes all five sub-scores with its own reason. Both `excluded` lists are non-empty and both carry reasons (V-7). |
| R-8 | `sources` carries the corpus, the dictionary and the engine's rule table, each with a licence. |
| R-9 | `score.capability` names a capability (`acoustic`, `orthographic`), never a provider id. |
| R-10 | Feedback modes differ per exercise — `kp+kr` on the read, `none` on the write, `none` on the transfer — so the run contains a feedback-off attempt. |

One rule the spelling strand **sharpens** rather than satisfies: R-7's scoping rule says a
lesson must not put a word in a phone's word set when the phone is not measurable in that word.
The transfer rung's word (`comb`) has no /ɹ/ at all, and the write rung's word (`know`) contains
a rhotic vowel, which R-7 explicitly keeps out of a consonantal /ɹ/ word set. Both words are
legitimate **because neither of them is in a phone word set** — the write and transfer rungs are
not scored on a phone at all. A loader that read every word in a lesson as a word to be scored
would be wrong twice: about the scoring, and about the /ɹ/.

### 10.5 The validators the spelling strand needs

The rows are in §8's table (V-16 to V-20, the next free ids). They extend the list; none of
V-1 to V-15 changes.

| # | Why the spelling strand needs it |
| --- | --- |
| V-16 | The spelling ladder has to be checkable the way the pronunciation ladder is: all four rungs, in order, no gaps, no duplicates, and each rung's template fixed (perception, production, production, application). Without it a lesson can ship with two spelling rungs and nobody notices. |
| V-17 | `spell.read` is the only spelling rung that may be scored against native norms, so it is the only one where the corpus rule bites. The word must be in CMUdict, and either the reference must be `available: true` with a speaker count or the exercise must say why it is not. |
| V-18 | `spell.write`'s answer key is the dictionary's spelling, so the target must carry the word and must hide it, and the word must be in CMUdict. Without the word there is nothing to compare the learner's typing against, and without `hideWord` the exercise gives the answer away. |
| V-19 | `spell.transfer` carries no `reference` block at all, and its rubric must name the three columns and mark the dictionary column as the truth. A rubric that shows three columns without labelling them is how the app ends up presenting its own guess as the answer. |
| V-20 | The app's own fallback output must never appear as a reference, and must never enter a score. This is the validator that stops the spelling strand from becoming the one place in the app where a model's output is treated as a reference. |

**Two ladders, two validators.** V-12 governs the eight-rung **pronunciation** ladder. The
spelling strand has its own four-rung ladder, declared in `spelling.subLessons`: V-15 checks that
its ids are among the four and that `spell.transfer` needs no corpus, and V-16 adds what V-15
leaves out — that all four rungs are present, in order, and that each rung's template is the one
fixed for it. A lesson may therefore declare the spelling strand alongside the eight-rung ladder
(as this one does, so that the join points are checkable) without the two ladders being confused
with each other.

**And a fork this example cannot settle.** Whether a spelling unit is a lesson of its own or an
addition to the pronunciation lesson for the same phone is a question for §7: it decides whether
`teaches` is duplicated across lessons (as it is here, and as §7 Q-1 says it should not be) and
whether a spelling unit can ship before the pronunciation unit for its phone exists. This
example takes the first option because the strand is parallel to the ladder
([[lat.md/product/spelling-strand]] §5), not part of it.

### 10.6 The assets the app may ship — and the ones it may not

The assets the **app** ships around the lessons — the IPA chart, the typeface, the feature tables
— carry their own licences, and R-8 says the licence travels with the content.

This table was read at the source, not recalled; the evidence and the per-file detail are in
`lat.md/research/teaching-sources`.

| Asset | Licence | Verdict |
| --- | --- | --- |
| IPA chart (2020) and sub-parts | **CC BY-SA 4.0** (the legacy chart page says CC BY-SA 3.0 Unported) | **ship** — attribute, and share-alike on adaptations. The attribution block the IPA asks for is `Copyright © YYYY International Phonetic Association`, with the access date |
| IPA Sans (the i-chart's typeface) | CC BY-SA 4.0, a derivative of DejaVu Sans Book | **ship** — same attribution and share-alike terms |
| Doulos SIL / Charis SIL | SIL Open Font License 1.1 | **ship** — keep the licence and the reserved-name rules |
| `unitipa` / `tipa` fonts | GPL-3.0+ and FDL (`unitipa` is marked obsolete) | **do not ship** — GPL and LPPL are the wrong licence shape for a bundled font; use Doulos SIL or IPA Sans |
| PanPhon | MIT | **ship** — keep the MIT notice. 24 feature columns and 147 phones, and the feature registry for the inventory |
| pHOIBLE | the repository says CC-BY-4.0; the site says CC BY-SA 3.0 Unported | **ship after resolving the conflict** — treat the stricter BY-SA as the floor until the project answers, because BY-SA imposes share-alike on adaptations and BY does not |
| ipa-dict, `en_US` | MIT (from `cmudict-ipa`) | **ship** — keep the MIT notice |
| ipa-dict, `en_UK` | GPL 3.0 (from `ipacards`) | **do not ship as-is** — copyleft reaches the redistributed data file; take the `en_GB` wording from another source or ask |
| ipa-dict, the other language sets | each dataset keeps its own licence (CC BY-SA 3.0, CC BY-NC 4.0, CC BY-NC-SA 4.0, CC BY 4.0, CC BY-SA 2.5) | **case by case** — read that dataset's own licence before use; the NC sets cannot ship in a commercial app |
| Sounds of Speech (University of Iowa) | no Creative Commons licence; published by the University of Iowa Research Foundation | **do not bundle** — permission required. The IPA dictionaries it credits are `ipa-dict` (MIT), but that covers the dictionaries, not the app's own material |
| Praat's manual text and images | the site pages are CC BY-SA 4.0; the manual's text and images are not CC-licensed | **do not ship** — draw our own. Chimera already generates its own spectrograms in `tools/spectrogram.ts` |

Two consequences for the format:

- **The manifest's `licence` field has to name the licences of what is actually inside the
  package,** not a single blanket licence for the package. A package that ships an IPA chart
  carries CC BY-SA obligations that a package of pure JSON lessons does not.
- **A `CC BY-NC` asset disqualifies the whole app.** The IPA chart, the fonts and PanPhon are all
  commercially usable; the `en_UK` and the non-commercial ipa-dict sets are not, so they cannot
  appear in a shipped package even in a language the product does not teach yet.
