# Platform vision

The long-term direction: a modular, language-independent platform for learning to pronounce.

> Product direction, not a plan. What the platform is for, what it is made of, and the rules every implementation decision must honour.

## The platform in one paragraph

A learner hears a target, records themselves, sees what they did differently, and is told what to
do about it — and the platform remembers, so the next lesson is built from what went wrong last
time.

The platform teaches pronunciation by making the difference visible: the articulator that moved,
the formant that landed short, the phone that was dropped. Everything else — the dictionary, the
lessons, the exercises — exists so that the learner meets the next sound they actually struggle
with, rather than the next sound the app happened to ship.

The distinctive claim is **language independence**. The same application serves any language, and
adding a language means adding a language pack, not rewriting the application. English is the
first language, not the only one.

## What is being built

Three pillars sit on top of the existing foundation, and each one is currently missing.

| Pillar | What it is | What it changes |
| --- | --- | --- |
| **Personal pronunciation dictionary** | a persistent list of the words this learner struggles with, each with its attempt history and progress | turns a one-off drill into a record that grows |
| **Exercise runtime** | three reusable templates — perception, production, application — that lessons are assembled from | turns hardcoded drills into a system |
| **Curriculum system** | a progression with prerequisites, review scheduling and recommendations | turns discovery into a path |

The existing foundation — the IPA visualiser, reference playback, scrubbing, recording, comparison,
looping and articulatory targets — is kept. It is the substrate the three pillars are built on,
not something they replace.

The current state of each pillar, capability by capability, is assessed in
[[lat.md/research/platform-gap]].

## The personal pronunciation dictionary

A persistent collection of the words a learner has difficulty with, each keeping its history.

A word enters the dictionary when the platform assesses the learner and finds a problem, when a
lesson surfaces it, when the learner searches for it, or when the learner adds it by hand. Each
entry keeps the word and its language, the pronunciation variants and accents, the IPA and the
syllable breakdown, the reference audio, the phoneme-level assessment, the recording history with
timestamps, the context the word was met in, the identified difficulties, the suggested
corrections, and the progress over time.

**Previous attempts are never overwritten.** The learner can compare historical attempts and see
whether the pronunciation is improving; that comparison is the whole point of keeping them.

Beyond the individual word, the dictionary is also a **pattern detector**. A learner who struggles
with several words containing the same consonant is recognised as having a recurring problem with
that consonant, and is offered a focused lesson for it. This is the join between word-level
practice, phoneme-level learning, lesson recommendation and long-term progress.

The dictionary has to be useful without the assessment engine: searchable, and manually
populated, because a learner knows a word is hard before any model says so.

## The exercise runtime

Three exercise categories, reusable across every language.

| Type | Name | What it trains | Examples |
| --- | --- | --- | --- |
| Perception | Hear It | telling sounds apart | minimal-pair discrimination, picking the right pronunciation, hearing stress, tone or pitch differences |
| Production | Say It | making the sound | repeating a phoneme, pronouncing a word or syllable, shadowing reference audio, drilling a hard section, receiving articulation feedback |
| Application | Use It | using the skill | reading sentences aloud, answering spoken prompts, describing pictures, running a conversation |

These are **templates the application implements**, not lessons the application ships. A language
pack supplies content and parameters; the runtime supplies the mechanism. A new language's lessons
are therefore assembled from existing templates rather than written from scratch.

## The learning progression

Six stages, each building on the one before.

1. **Sound awareness** — what a phoneme is, what the IPA symbols mean, how a sound is made.
2. **Sound discrimination** — telling similar sounds apart, through listening and minimal pairs.
3. **Sound production** — making individual consonants, vowels and language-specific features,
   using the visualiser and the recorder.
4. **Syllables and words** — combining sounds, learning syllable structure and pronunciation
   patterns.
5. **Connected speech** — stress, rhythm, intonation, tone, pitch accent and sound changes in
   natural speech.
6. **Practical speaking** — sentences, reading, shadowing, conversation, spontaneous speech.

The progression is a property of the curriculum, not of the code: the core knows how to run an
exercise and how to record progress, and a pack's curriculum says which stage each lesson is in.

## Language packs

A pack is the language-specific half of the platform. The core is the same whatever the language.

A pack may contain the language's identity and script, its phoneme inventory, its IPA
transcription conventions, its phoneme-to-articulation mappings, its phonotactics and syllable
rules, its stress, tone, rhythm and intonation rules, the accepted pronunciation variants, the
language-specific assessment models to use, and the reference audio and examples.

English and Japanese are the two that must be demonstrated, and they are not the same shape.
English is defined by accent variants (General American, British), a large vowel and consonant
inventory, lexical and sentence stress, and connected-speech reduction. Japanese is mora-based, has
pitch accent, long vowels and geminate consonants, and needs its own phonological and phonetic
distinctions. **Japanese is not English phonemes mapped to IPA**, and a pack that treats it that
way will be wrong in ways a learner will hear.

The pack boundary, and what it costs to add a language, are specified in
[[lat.md/architecture/platform-target]].

## Hybrid assessment

Three layers, so that a language with no good model is still usable.

| Layer | What it is | When it applies |
| --- | --- | --- |
| **Shared infrastructure** | capture, processing, segmentation, alignment, scoring plumbing, attempt history, comparison | every language, always |
| **Language-specific intelligence** | phoneme recognition, the language's own pronunciation rules, phonetic analysis, prosody assessment | where a model or rule set exists |
| **External providers** | speech recognition, forced alignment, phoneme recognition, assessment services | optional, replaceable |

Several providers may be attached at once and each is replaceable on its own. For a language with
no reliable model, the application still offers reference playback, recording and manual
comparison, and it **says so** rather than presenting an unreliable number as truth.

Three things are kept apart, because they are three different questions and one percentage
cannot answer all of them:

- **Acoustic accuracy** — how close the measured acoustics are to the target.
- **Intelligibility** — whether a listener would understand it.
- **Model confidence** — how much the assessment engine trusts its own answer.

## Dictionary import

The platform does not require a learner to build a vocabulary collection from scratch. Dictionary
integration is modelled on Yomitan's: import a dictionary, get entries, and use them.

The sources include Yomitan dictionaries, IPA-based dictionaries, JSON and CSV files, and custom
formats. Imported entries are normalised into the platform's internal pronunciation representation.

The constraints are real and are part of the design, not edge cases:

- **Not every dictionary carries IPA.** Some carry written readings instead.
- **Some languages need a language-specific conversion** from the written form.
- **Ambiguous conversions are corrected by the learner**, not guessed silently.
- **An imported dictionary does not dictate the internal data model.** The importer is an adapter
  that normalises into the platform's representation; the representation is the platform's.

## Community content packages

Content is distributable, independently versioned, and authored by people who are not the
application's authors.

The package types are language packs, dictionary packages, lesson packages, reference audio
packages, and pronunciation assessment packages.

A lesson package is **declarative and portable**. JSON describes the lesson's content and
configuration; it does not execute code. A package declares its language, its lesson objectives,
its learning level, its prerequisites, its exercise types, its target phonemes and words, its
reference audio and its expected outcomes. The application implements the exercise templates and
executes the package definitions.

The layout the vision proposes:

```text
language-package/
├── manifest.json
├── language.json
├── lessons/
│   ├── 01-vowels.json
│   ├── 02-consonants.json
│   └── 03-syllable-structure.json
├── exercises/
│   ├── perception.json
│   ├── production.json
│   └── application.json
└── assets/
    ├── audio/
    └── images/
```

Every package carries its version, its dependencies, its compatibility information, its authorship
and its licence. **A change to the application's speech-recognition provider must not break an
existing lesson package** — which means the package format may not name a provider directly, only
the capability it needs.

## The ten principles

The rules that govern implementation decisions throughout the platform.

1. **Language independence** — core functionality is not tied to one language.
2. **Modularity** — dictionaries, lessons, language packs and assessment providers are
   independently replaceable.
3. **Extensibility** — adding a language means adding resources and implementations, not
   rewriting the application.
4. **Data portability** — learner history and imported content are not locked to one provider.
5. **Historical preservation** — previous attempts and assessments stay accessible.
6. **Evidence-based feedback** — feedback reflects measurable phonetic differences and states its
   uncertainty.
7. **Graceful degradation** — limited model availability never makes a language unusable.
8. **Community contribution** — content is easy to create, validate, import and distribute.
9. **Reusable exercises** — new lessons are assembled from existing templates.
10. **Separation of concerns** — linguistic knowledge, assessment engines, content and learner
    progress stay architecturally separate.

Principle 6 is the one already settled here as an ADR, and it did not change:
[[lat.md/adr/0002-native-speaker-norms-as-ground-truth]] and
[[lat.md/adr/0003-post-hoc-feedback]] already say that a score names a measurement and a
reference distribution.

## Success criteria

What the platform must let someone do, in order.

1. Install the application.
2. Import a dictionary for the language they are learning.
3. Install a language pack and a structured pronunciation curriculum.
4. Learn how individual sounds are produced, using the IPA visualiser.
5. Practise listening and distinguishing sounds.
6. Record their pronunciation and receive useful feedback.
7. Automatically collect the words they struggle with into their personal dictionary.
8. Discover their recurring problems across those words.
9. Receive targeted lessons that address those problems.
10. Track their improvement over time.
11. Import additional community-created lessons and resources.

Steps 1–6 are the existing drill. Steps 7–11 are the platform, and none of them exists yet.

## What the platform is not

The boundaries, stated so they can be defended.

- **Not a general language-learning app.** Courses, gamification, streaks and a general
  vocabulary trainer are out of scope.
- **Not a speaking assessment product.** A single "how good is your English" number is out of
  scope, for the reason in [[lat.md/product/intent]].
- **Not a speech-to-text product.** Transcription is a flag or a provider, never the product.
- **Not a single-language app with a language setting.** A language that cannot be added without
  touching the core is not supported by this vision.
- **Not a store of opaque scores.** Every number names a measurement and a reference, and says how
  much the model trusts itself.

## Where this is realised in the graph

Each question the vision raises has one home in the graph.

| Question | Answered by |
| --- | --- |
| What exists today against this vision | [[lat.md/research/platform-gap]] |
| What the architecture becomes | [[lat.md/architecture/platform-target]] |
| The order of the work and its acceptance criteria | [[lat.md/plans/platform-roadmap]] |
| The open forks this raises | [[lat.md/product/decisions]] |
| The contracts the code must satisfy | [[lat.md/specs/target-spec]], [[lat.md/specs/scoring-spec]] |
