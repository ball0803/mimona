# Decisions

The forks that were settled, and the ones still open. Settled forks are recorded as ADRs; this page is the map.

> A settled fork becomes an ADR in [[lat.md/adr/adr]]. An open fork stays here until someone decides it.

## Settled

The forks that are decided, and the ADR that records each one.

| Fork | Decision | ADR |
| --- | --- | --- |
| Tauri or Kotlin | **Tauri** — React + Rust, Linux and Android from one codebase | [[lat.md/adr/0001-tauri-over-kotlin]] |
| What is the ground truth for a score | **Native-speaker norms**, never another model, never ASR text | [[lat.md/adr/0002-native-speaker-norms-as-ground-truth]] |
| Realtime or post-hoc feedback | **Post-hoc** for v1 | [[lat.md/adr/0003-post-hoc-feedback]] |
| Which reference corpus | **TSP**, extended later | [[lat.md/adr/0004-tsp-as-reference-corpus]] |
| How vowel identity is decided | **Acoustically**; CTC aligns only | [[lat.md/adr/0005-acoustic-vowel-scoring-over-ctc-identity]] |

## Still open

Each of these changes the estimate, so each carries a recommendation.

D1–D7 are the forks of the English vertical slice. **D8–D14 are the platform forks**: they come
from [[lat.md/product/vision]] and they decide what a language pack can express at all. The
assessment of what exists today against the vision is in [[lat.md/research/platform-gap]], and the
architecture they imply is in [[lat.md/architecture/platform-target]].

### D1 — Which English variety?

US only is recommended: CMUdict is US, and the reference corpus is Canadian. British English
would need a separate lexicon and a separate front end, and it is a v2 conversation at the
earliest.

### D2 — Which reference distribution, in the long run?

Which corpus the long-run norms come from: TSP now, something larger later.

TSP is the fast path — already aligned, in-repo, BSD. The alternatives are a larger native corpus
(better coverage, days of alignment work) or a learner-accent corpus (the most correct answer for
accent robustness, and a procurement and legal problem rather than an engineering one). See
[[lat.md/adr/0004-tsp-as-reference-corpus]].

### D3 — Where does scoring run?

Whether scoring is a separate service or runs on the device.

A separate service is recommended: Python is the only sensible home for the HF models, MFA and
the numpy stack, and the norms change without an app release. The cost is that audio leaves the
device and offline use needs a second implementation. The alternative — scoring fully on-device
in Rust — means porting the CTC model to ONNX Runtime and shipping the norms inside the app.

### D4 — Web only, or a native mobile app too?

Web only is recommended for v1. The mic capture layer is portable and the Tauri path covers both
platforms. A native app is only reconsidered if the Android WebView cannot capture audio at all
([[lat.md/architecture/tauri-client]]).

### D5 — Which sub-scores?

Which of the five ELSA-style sub-scores v1 reports.

The full ELSA-style set — correctness, accuracy, fluency, completeness, prosody — is recommended.
Each maps onto a measurement that already exists, so the cost is small and the reporting is
familiar. A two-score simplification would be cheaper and much less useful.

### D6 — Is a natural native-speaker voice required?

Yes, and it constrains the design. Chimera alone sounds robotic, so the model audio must come from
real recordings wherever the corpus reaches, and the UI must state it when a word falls outside
the corpus. See [[lat.md/product/intent]].

### D7 — How wide is the v1 curriculum?

How many focus phones the v1 curriculum covers.

Minimal pairs for about six focus phones — /ə/, /ɪ/, /θ/, /ð/, /ɹ/, /æ/ — is recommended. Six
sounds are enough to prove the pipeline end to end before any content investment beyond the pilot
set, and the curriculum must stay inside what the norms can support
([[lat.md/product/curriculum]]).

### D8 — How does a target say which language it is?

Where the language identity lives in the contract: an explicit field, or a separate contract per
language.

An explicit `language` and `pack` field on the target contract is recommended. The alternative —
one contract per language — multiplies the contracts, the schema, the frontend types and the
scoring contract by the number of languages, and makes "which language is this attempt in"
answerable only by looking at which service answered it. The explicit field costs a version bump
(see D9) and makes the identity checkable at every boundary.

### D9 — What is the contract's version rule, now that it carries a language?

Whether the target contract stays on "additive fields do not bump the version", or moves to a rule
that accounts for a language identity.

Bumping to version 2 and restating the rule is recommended. The present rule assumes a consumer
that ignores an unknown field still reads the contract correctly, and that stops being true the
moment a field carries a language: a version-1 consumer would apply English timing and English
syllable assumptions to a Japanese target, silently and wrongly. The rule that protected the old
contract has to be replaced with one that says a contract which changes what a consumer must
assume is a breaking change.

### D10 — Where does a language's phonology live: the engine, or the pack?

Whether the language-specific knowledge is contributed by the pinned engine, or by the pack.

The pack is recommended, with the engine's own front ends offered as a convenience the pack may
delegate to. The engine already separates phonology from physics and ships seven front ends
([[lat.md/research/platform-gap]]), so the boundary exists; the app simply hard-wires one of them
(`EnglishG2P`). Putting the knowledge in the pack keeps the vendored engine untouched, keeps
language data licensable per pack, and lets a language the engine cannot do — Japanese today — be
supported without an upstream patch.

### D11 — Is the assessment provider interface in-process, or over the network?

Whether a provider is a Rust trait inside the client, or an HTTP service the client calls.

A trait in the core, with an HTTP adapter over it, is recommended. The interface then has two
implementations for free: the acoustic measurements in Rust, and the model-backed service over
HTTP. An HTTP-only interface would make the offline path a second implementation of everything;
a trait-only interface would put the HF models and MFA in the wrong runtime. The
the fork D3 above already recommends a separate scoring service for the same reason, and this keeps
that answer.

### D12 — Where does the learner's data live?

Where the attempt history, the dictionary and the progress are stored.

SQLite inside the Tauri core is recommended, and it is what **T1.5** built
([[lat.md/plans/work-plan]], [[lat.md/architecture/store]]). The alternative — files in the app's
data directory — is easier to inspect and harder to query, and the recurring-problem detector needs
queries across attempts, phones and words. Storage that stays local also keeps the
data-portability principle honest, because the store's schema is the platform's own and not a
provider's.

### D13 — Is the internal representation IPA, or a feature system?

Whether the platform's internal pronunciation representation is a set of IPA symbols, or a richer
feature-based system that IPA is a view of.

IPA symbols are recommended as the internal representation, with each pack carrying its own
mapping from IPA to articulation, manner, place, voicing and prosody. A feature system would be
better at expressing a language's contrasts directly, and it would be a much larger piece of work
that nothing in the current app needs yet: the app's contract, the engine and the articulator
model already speak IPA. The exception to watch is pitch accent, which IPA does not express — and
which is carried as a separate prosodic field rather than by changing the representation.

### D14 — Which second language demonstrates the pack architecture?

Japanese, as the vision names it, or a language the engine already supports.

**Japanese is recommended**, despite being the most expensive. It is the language that carries the
features the vision is trying to demonstrate — mora-based timing, pitch accent, long vowels,
geminate consonants — and a pack architecture proven on Finnish or Turkish would prove much less.
The cost is real and is stated in [[lat.md/plans/platform-roadmap]]: the engine's Japanese front
end is a singing front end that claims no kanji and models no pitch accent, so the pack carries
its own converter, its own lexicon and its own mora timing, with a licensing decision attached.
Mandarin is the cheaper demonstration, and is the fallback if the Japanese lexicon cannot be
licensed or sourced.

## How a decision gets made here

1. State the fork in one sentence, with the options and the estimate each implies.
2. Recommend one, with the reason.
3. Ask, and wait.
4. Record the answer as an ADR — one file, one decision, Nygard format
   ([[lat.md/adr/0001-tauri-over-kotlin]] is the template).

No work starts on a fork before it is decided, and no decision is recorded in two places.
