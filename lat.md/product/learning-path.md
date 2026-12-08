# Learning path

What the learner practises, in what order, and why: the measurements, the ordering rules, the L1
adaptation and the corpus growth plan that fix the curriculum's shape.

> Described, not built. Every corpus figure here is re-derived from the vendored TSP alignments by
> `scripts/curriculum/corpus_analysis.py`.

## Role

The **evidence companion** to [[lat.md/product/curriculum]], which is the curriculum itself. This
document holds the measurements, the ordering rules, the L1 adaptation and the corpus growth plan;
the curriculum cites it rather than repeating it.

It depends on [[lat.md/product/vision]], [[lat.md/product/curriculum]],
[[lat.md/architecture/platform-target]], [[lat.md/plans/platform-roadmap]] and
[[lat.md/specs/scoring-spec]].

The lesson format these findings have to fit is in [[lat.md/specs/lesson-package]].

---

## 1. What this path is, and what it is not

This is **the order of work for one learner of English pronunciation**, expressed as a sequence of
lessons.

It is one of the things a *language pack* supplies — the pack says which lessons exist
and in what order; the application knows only how to run the three exercise templates
(`lat.md/product/vision` §The exercise runtime).

Three things are deliberately *not* in this path, because the graph has already decided them:

| Not in this path | Where it is decided |
| --- | --- |
| A single "how good is your English" score | `lat.md/product/intent` — out of scope; a drill tool, not an assessment product |
| British English, per-accent norms | D1 / P5.10 — US English only in v1; accents are a later phase |
| Course mechanics — streaks, gamification, XP, leaderboards | `lat.md/product/vision` §What the platform is not |

---

## 2. The constraints that actually shape the path

Six constraints, all verified. A path that ignores them is a wish-list.

### C-1 — A lesson can only be built from three templates

`lat.md/architecture/platform-target.md` §Layer 4: `perception`, `production`, `application`.

There is no fourth template. So the path is a sequence of *template invocations*, and any teaching
step that cannot be expressed as one of the three is either a non-scored reference screen inside
`perception`, or it does not ship.

### C-2 — The reference corpus bounds the content, and it is much smaller than it looks

The v1 reference corpus is the TSP Speech Database: **23 speaker groups** (12 female `FA`–`FL`,
11 male `MA`–`ML`),

**1,374 recordings** of the IEEE Harvard sentences, **1,883 distinct word
types**, **45,510 alignment rows** — 10,956 word segments and **34,554 phone segments**
(`tools/tsp/alignment.tsv.gz`; verified by counting the file).

**What "23 speakers" means, because every speaker count in this document depends on it.** The
corpus's speaker column is a *group* code, and each group covers **six individual voices**:
`FA01` through `FA06` are six people, and `FA` is the group they belong to. So the corpus holds
**23 groups covering 138 individual voices**, and every "speakers" figure in this document is a
**group** count.

That choice errs in the conservative direction. A group count is always ≤ the individual count, so
a word said by 3 groups was said by at least 3 voices and usually more: `write` is 13 tokens from
**9 groups** but from 13 individual voices. The scorecard's hard rule asks for a speaker count
rather than a token count, and a group count is the more conservative answer to give it — but it
is not the strongest one available, which is why the convention is stated here and in
[[lat.md/product/curriculum]] §6 rather than left implicit.

The consequence is not "the curriculum is small". It is sharper than that:

> **A word can only be drilled if the corpus contains it, and the reference for that word's phone
> is only as strong as the number of speakers who said that word.**

Measured from the vendored alignments (`recording`, `tier`, `start`, `end`, `label`; phone tier is
ARPAbet with stress digits):

| Focus phone | Corpus label | Total tokens in corpus | Words carrying it |
| --- | --- | --- | --- |
| /ə/ schwa | `AH0` | 2,802 | 191 |
| /ʌ/ STRUT | `AH1` | 647 | 125 |
| /ɪ/ | `IH` | — | 318 |
| /θ/ | `TH` | — | 52 |
| /ð/ | `DH` | — | 29 |
| /ɹ/ | `R` | — | 465 |
| /æ/ | `AE` | — | 206 |

Two consequences that change the curriculum in `lat.md/product/curriculum.md`:

**(a) The corpus's schwa is `AH0`, not `AX`.** The MFA model is `english_us_arpa`, which labels
unstressed schwa `AH0`. `AX` does not occur in this corpus at all. Any tooling that maps the
corpus's `AH` onto IPA `/ə/` will conflate schwa with the STRUT vowel `/ʌ/` — they are `AH0` and
`AH1` respectively.

**(b) The schwa reference is concentrated in function words.** `the` alone carries 1,222 of the
2,802 schwa tokens (44 %). The best-supported schwa carriers are `the` (1,222 tokens / 23
speakers / median 40 ms), `a` (402 / 23 / 60 ms), `of` (212 / 23 / 50 ms), `to` (176 / 23 / 40 ms),
`was` (126 / 23 / 40 ms), then a long tail: `along` (12), `often` (6), `across` (6), `seven` (6),
`pencil` (6), `china` (6).

### C-3 — The reference is native speech, never the model

`lat.md/adr/0002-native-speaker-norms-as-ground-truth` and
`lat.md/adr/0005-acoustic-vowel-scoring-over-ctc-identity`. The engine's `vowel_table()` is a
*target*, not a reference.

A lesson may display the model's targets (the app already does) but may
not score against them. The app's own UI already labels this correctly —
`RecordPanel.tsx:83` says *"MEASURED AGAINST THE MODEL, NOT NATIVE SPEAKERS"*, and
`WordRibbon.tsx:236` says *"X% OF THE MODEL"* — and that labelling must survive into the lesson.

### C-4 — Every score names a measurement and a reference distribution, and a missing reference is
`null` with a reason, never `0`

`lat.md/specs/scoring-spec` §Hard rules. This is the rule that most directly constrains lesson
content, because the corpus sometimes cannot supply the reference:

> **No word pair in the 72 Harvard sentences differs only in schwa-vs-STRUT.**
> (`AH0` vs `AH1`, verified exhaustively over all 1,883 word types.) The v1 curriculum's flagship
> contrast `/ə/ ~ /ʌ/` has **no** corpus-backed minimal pair.

So the flagship contrast must be taught without a corpus-backed pair, or the corpus must grow
first. See §6.

### C-5 — The engine's text path reduces unstressed vowels, which collapses vowel-length contrasts

Verified against the pinned binary (`vendor/chimera-vocal-synth/target/release/chimera`):

```text
$ chimera render text out.wav ship  male   →  ʃˈɪp
$ chimera render text out.wav sheep male   →  ʃˈip        ← identical
$ chimera render text out.wav fit   male   →  fˈɪt
$ chimera render text out.wav feet  male   →  fˈit        ← identical
```

`render text` runs the English front end's weak-vowel reduction (`english.rs`, `reduce = true`).
The lesson must therefore **author explicit IPA** for any contrast carried by vowel length:

```text
$ chimera render speech out.wav ʃˈɪp  male  →  ʃ@0.110 ɪ@0.215 p@0.348   (vowel 133 ms)
$ chimera render speech out.wav ʃˈiːp male  →  ʃ@0.110 i@0.215 p@0.470   (vowel 255 ms)
```

The engine does model the length contrast — it is only the *text* path that destroys it.

### C-6 — Language independence

The path is data in the English pack. A Japanese pack ships its own path with the same stage
numbers.

Nothing in the path may name an English word, an English phone, or an English corpus
outside the pack's own declarations. `lat.md/adr/0005` already forbids naming a provider in a
package; the same rule applies to naming a corpus.

---

## 3. The six stages, and what each stage may assume

The stage names are the graph's (`lat.md/product/vision` §The learning progression). What follows
is what each stage is *allowed to depend on*, which is the part a future implementer needs.

| Stage | Name | The learner is doing | May assume | Scored? |
| --- | --- | --- | --- | --- |
| 1 | Sound awareness | learning what a phone is and how it is made | the IPA visualiser and the articulator view exist | **no** |
| 2 | Sound discrimination | telling two similar phones apart | native audio for both members of the pair exists | perception only (right/wrong) |
| 3 | Sound production | making the phone | alignment + a native norm for that phone in that word position | yes, per phone |
| 4 | Syllables and words | combining phones, learning syllable structure and stress | stage 3 for the phones involved | yes |
| 5 | Connected speech | stress, rhythm, intonation, reduction, linking | stages 3–4 for the phones involved | prosody + phone |
| 6 | Practical speaking | sentences, reading, shadowing, conversation | 1–5 | rubric + intelligibility (kept separate) |

**Stage 1 cannot be scored** because there is nothing to score — and because the app has no
syllable view, no stress display, and no articulatory suggestion yet
(`lat.md/research/platform-gap` §The foundation: *"Visualising syllables — Missing"*,
*"Identifying which sounds need stress — Missing"*, *"Suggestions for articulatory adjustments —
Prototype"*). A stage-1 lesson that depends on the syllable view is blocked on **T4.6** and the
syllable view.

**Stage 2 is a right/wrong exercise, not a score.** The learner picks which of two words they
heard. That is a *perception* accuracy, and it must not be reported through the scorecard's five
sub-scores, which describe the learner's own production.

**Stages 5 and 6 are blocked on provider work**: stage 5 needs the prosody provider (**P6.5**) and
stage 6 needs the application template (**P3.4**) and a rubric format that does not exist yet.

---

## 4. Lesson types

The stages are a ladder; the lesson types are the rungs. A lesson type says *which templates it
uses* and *what it may claim*.

| Type | Templates | Claims | Introduced at |
| --- | --- | --- | --- |
| `teach` | none — reference content only | nothing | stage 1 |
| `discriminate` | `perception` | "you told the two apart" | stage 2 |
| `produce` | `production` | "your phone matched the native distribution in this word" | stage 3 |
| `combine` | `production` | as `produce`, plus the word's own prosody | stage 4 |
| `connect` | `production`, `application` | as `produce`, plus stress/rhythm/intonation | stage 5 |
| `use` | `application` | rubric + intelligibility, kept out of the sub-scores | stage 6 |

---

## 5. The path itself

The English pack's lesson list. Each lesson names the type, the stage, its prerequisites, the
phones it touches, and — crucially — **the corpus words it can legally use**, with the reference
strength that was measured.

Reference strength is stated as `n` tokens / `s` speakers / median ms / σ ms, computed from
`tools/tsp/alignment.tsv.gz`. A word with `n < 6` or `s < 5` is marked **weak** and may not carry
a duration score.

### Stage 1 — orientation

The one orientation lesson: how English sounds are made, what the app measures and what it
refuses to measure.

| ID | Lesson | Type | Notes |
| --- | --- | --- | --- |
| `en.s1.orient` | How English sounds are made | `teach` | place, manner, voicing; the 17 articulators and what the app shows; what the app measures and what it refuses to measure. No scoring. |

### Stage 2 → 3 — the six focus phones

Each phone gets **one `discriminate` lesson followed by one `produce` lesson**, in that order. The
order is not arbitrary; see §7.

| ID | Lesson | Type | Phone | Corpus-backed pairs | Prereq |
| --- | --- | --- | --- | --- | --- |
| `en.s2.rl` | Telling /ɹ/ from /l/ | `discriminate` | /ɹ/ | `write`~`light` (R 13/9/90 ms σ28.7; L 12/10/80 ms σ18.5), `right`~`light` (R 10/10/70 ms; L 12/10/80 ms) — **both context-matched**; `are`~`all` and `rare`~`red` are **context-confounded** and are replaced (§6 F-7) | `en.s1.orient` |
| `en.s3.r` | Making /ɹ/ | `produce` | /ɹ/ | same words; scored per phone against the R and L norms | `en.s2.rl` |
| `en.s2.aee` | Telling /æ/ from /ɛ/ | `discriminate` | /æ/ | `man`~`men` (AE 14/10/170 ms σ42.1; EH 12/11/110 ms σ30.2), `cat`~`coat`, `cat`~`cut`, `last`~`lost`, `back`~`book`, `at`~`it`, `as`~`is` | `en.s1.orient` |
| `en.s3.ae` | Making /æ/ | `produce` | /æ/ | as above | `en.s2.aee` |
| `en.s2.ihiy` | Telling /ɪ/ from /iː/ | `discriminate` | /ɪ/ | `fit`~`feet` (IH 6/6/75 ms; IY 6/6/115 ms), `in`~`on`, `is`~`as`, `it`~`at`, `it`~`out`, `him`~`home`, `if`~`off`. **Explicit IPA required** (C-5). | `en.s1.orient` |
| `en.s3.ih` | Making /ɪ/ | `produce` | /ɪ/ | `ship` (12/10/80 ms σ22.5), `this` (27/23/60 ms), `thin`, `little` | `en.s2.ihiy` |
| `en.s2.th` | Telling /θ/ from /t/ and /s/ | `discriminate` | /θ/ | `three`~`tree` (TH 12/12/125 ms; T 6/6/125 ms), `both`~`bowl` (TH 14/13/110 ms), `thin`~`win`, `path`~`pack` | `en.s1.orient` |
| `en.s3.th` | Making /θ/ | `produce` | /θ/ | `thin` (18/12/120 ms), `both` (14/13/110 ms), `three` (12/12/125 ms) | `en.s2.th` |
| `en.s2.dh` | Telling /ð/ from /d/ and /z/ | `discriminate` | /ð/ | `there`~`rare`, `their`~`rare`, `they`~`day`, `they`~`way`, `that`~`cat`, `than`~`sun` | `en.s1.orient` |
| `en.s3.dh` | Making /ð/ | `produce` | /ð/ | `the` (1,423/23/40 ms σ15.5), `that` (28/17/50 ms), `they` (31/13/50 ms), `there` (21/15/50 ms), `their` (12/10/50 ms) | `en.s2.dh` |
| `en.s2.schwa` | Telling schwa from STRUT | `discriminate` | /ə/ | **no corpus-backed pair exists** (C-4). Options below. | `en.s1.orient` |
| `en.s3.schwa` | Making /ə/ | `produce` | /ə/ | `the` (1,222/23/40 ms), `a` (402/23/60 ms), `of` (212/23/50 ms), `to` (176/23/40 ms), `was` (126/23/40 ms), `along` (12/12/65 ms) | `en.s2.schwa` |

### Stage 4 — words and syllables

The two stage-4 lessons: syllables and word stress, and two focus phones in one word.

| ID | Lesson | Type | Notes | Blocked on |
| --- | --- | --- | --- | --- |
| `en.s4.syllable` | Syllables and word stress | `combine` | the app's syllable view and stress display do not exist | `lat.md/research/platform-gap` |
| `en.s4.word` | Two focus phones in one word | `combine` | e.g. `write` + `light` inside a sentence | — |

### Stage 5 — connected speech

The four connected-speech lessons: sentence stress, weak forms and elision, rhythm, and
intonation.

| ID | Lesson | Type | Notes | Blocked on |
| --- | --- | --- | --- | --- |
| `en.s5.stress` | Sentence stress and the stress peak | `connect` | needs F0 contour + stress-peak measurement | **P6.5** |
| `en.s5.reduction` | Weak forms and elision | `connect` | the engine already reduces unstressed vowels (C-5), so the target audio is already "reduced" | **P6.5** |
| `en.s5.rhythm` | Rhythm and thought groups | `connect` | | **P6.5** |
| `en.s5.intonation` | Intonation | `connect` | | **P6.5** |

### Stage 6 — practical speaking

The three practical-speaking lessons: reading aloud, shadowing, and retelling or spontaneous
response.

| ID | Lesson | Type | Notes | Blocked on |
| --- | --- | --- | --- | --- |
| `en.s6.read` | Reading aloud | `use` | | **P3.4** |
| `en.s6.shadow` | Shadowing | `use` | | **P3.4** |
| `en.s6.retell` | Retelling and spontaneous response | `use` | needs a rubric format | **P3.4**, rubric design |

### The path as a graph

```text
en.s1.orient
   ├── en.s2.rl    → en.s3.r
   ├── en.s2.aee   → en.s3.ae
   ├── en.s2.ihiy  → en.s3.ih
   ├── en.s2.th    → en.s3.th
   ├── en.s2.dh    → en.s3.dh
   └── en.s2.schwa → en.s3.schwa
en.s3.* ──► en.s4.syllable ──► en.s4.word ──► en.s5.* ──► en.s6.*
```

The six branches are **independent**.

A learner who cannot hear /ɹ/ from /l/ does not have to
wait for the schwa lesson, and the platform should be able to run one branch at a time. Which
branch it opens first is decided by the recommender (**P4.5**), not by this file.

---

## 6. The seven findings that change the curriculum in `lat.md/product/curriculum.md`

These are computed, not asserted. Each one is a decision the human has to make.

### F-1 — Three of the eight v1 drill items have no corpus reference at all

| v1 item | word | corpus | n | speakers | median | σ |
| --- | --- | --- | --- | --- | --- | --- |
| /ə/ | `about` | present | **2** | **2** | 60.0 ms | **0.0** |
| /ə/ | `buttercup` | **ABSENT** | — | — | — | — |
| /ɪ/ | `ship` | present | 12 | 10 | 80.0 ms | 22.5 |
| /ɪ/ | `sheep` (partner, /iː/) | present | 4 | 2 | 100.0 ms | 4.3 |
| /θ/ | `think` | present | **2** | **2** | 145.0 ms | 25.0 |
| /θ/ | `sink` (partner, /s/) | present | **2** | **2** | 135.0 ms | 5.0 |
| /ð/ | `then` | present | 5 | 5 | **10.0 ms** | 16.0 |
| /ð/ | `den` (partner, /d/) | **ABSENT** | — | — | — | — |
| /ɹ/ | `right` | present | 10 | 10 | 70.0 ms | 17.2 |
| /ɹ/ | `light` (partner, /l/) | present | 12 | 10 | 80.0 ms | 18.5 |
| /ɹ/ | `road` | present | 13 | 11 | 100.0 ms | 30.8 |
| /ɹ/ | `load` (partner, /l/) | present | **2** | **2** | 100.0 ms | 10.0 |
| /æ/ | `bad` | present | 8 | 6 | 140.0 ms | 24.7 |
| /æ/ | `bed` (partner, /ɛ/) | **ABSENT** | — | — | — | — |
| /æ/ | `man` | present | 14 | 10 | 170.0 ms | 42.1 |
| /æ/ | `men` (partner, /ɛ/) | present | 12 | 11 | 110.0 ms | 30.2 |

`about` at n = 2 with σ = 0 is **not a distribution**. `think`, `sink`, `load` likewise. Three
partners (`buttercup`, `den`, `bed`) do not occur in the corpus at all, so the *contrast* side of
three of the six minimal pairs cannot be referenced.

**Consequence for the lesson format:** a lesson must be able to say, per item, *"this word has
no usable native reference"*, and the scorecard must show `null` with a reason rather than a
number (`lat.md/specs/scoring-spec` §Hard rules). Today `DRILL_ITEMS` in
`vendor/chimera-vocal-synth/src/ui/items.ts:33-98` cannot express that.

### F-2 — /ð/ is not reliably measurable from this corpus

`then` has a median /ð/ duration of **10.0 ms** (n = 5, σ = 16.0, range 10–50 ms).

The MFA phone
boundary resolution is of the same order as the phone itself. A 10 ms phone with a 16 ms spread is
a boundary-assignment artefact, not a measurement of the learner's /ð/.

The corpus's real /ð/ reference is `the`: **1,423 tokens across all 23 speakers, median 40.0 ms,
σ 15.5 ms** — two orders of magnitude better supported.

**Consequence:** a /ð/ lesson must not promise a duration score. It should score /ð/ by its
spectral signature (voicing + frication) or by the recogniser's *relative* posterior
(`lat.md/adr/0005`), and say which. This is the same class of decision the scoring spec already
makes for vowels.

### F-3 — /ɹ/ and /l/ are not separable by duration

| | n | speakers | median | σ | range |
| --- | --- | --- | --- | --- | --- |
| `write` /ɹ/ | 13 | 9 | 90.0 ms | 28.7 | 50–150 |
| `light` /l/ | 12 | 10 | 80.0 ms | 18.5 | 40–100 |
| `are` /ɹ/ | 31 | 17 | 50.0 ms | 16.9 | 30–110 |
| `all` /l/ | 13 | 13 | 60.0 ms | **71.2** | 40–270 |

The medians are 10 ms apart in one pair and 10 ms the other way in the other. The distributions
overlap almost completely. **Duration cannot discriminate /ɹ/ from /l/ in this corpus.**

**Consequence:** the /ɹ/ lesson's discrimination exercise must be built on *spectral/place* cues,
and the production exercise must not use duration as the discriminator for this contrast. This is
the same discipline `lat.md/agents/agent-rules.md` already demands — *"never grade pronunciation on
ASR text"*, "every score names a measurement and a reference" — applied to a new axis.

### F-4 — /ɹ/ has no constriction area, so it must be coached by articulator position

From `crates/chimera/src/phonetics/inventory.rs`:

```rust
c("ɹ", "alveolar approximant", M::Approximant, Voiced, "postalveolar",
  t(&[(TtX, 5.35), (TtY, 9.35), (TtCurl, 0.85), (LipProt, 0.5), (LipWidth, 0.3),
     (Root, -0.6), (TbX, 2.3), (TbY, 7.1)]),
  &[TtX, TtY, TtCurl, LipProt, LipWidth, Root], 0.065),
c("l", "alveolar lateral approximant", M::Lateral, Voiced, "alveolar",
  tg(ALV_STOP, &[(Lateral, 1.0)]), &[TtX, TtY, Lateral], 0.065),
```

`PhonemeDef.area` is `None` for `ɹ` — only the 22 fricatives are calibrated to one
(`lat.md/research/chimera-capabilities`). So the coaching text for /ɹ/ cannot say "narrow the
constriction to X cm²"; it has to name articulators and centimetres: tip back and bunched
(`TtCurl` 0.85), lips protruded (`LipProt` 0.5) and spread (`LipWidth` 0.3), root retracted
(`Root` −0.6), tip at `TtX` 5.35 / `TtY` 9.35 — against /l/'s flat tip on the ridge
(`TtX` 6.25 / `TtY` 9.68) with the lateral channel open (`Lateral` 1.0).

This is exactly what **T4.6** (rule-generated coaching text) must do, and the /ɹ/ lesson is the
test case for it.

### F-5 — The schwa contrast has no corpus-backed *word pair*, but it has a corpus-backed *word*

The flagship /ə/ ~ /ʌ/ contrast has no **word pair** in the 72 Harvard sentences that differs only
in schwa-vs-STRUT.

That finding holds: a one-slot comparison that treats `AH0` and `AH1` as the
same phone cannot find one, because the two are the same base phone with different stress.

The corpus nevertheless contains **both members of the contrast inside single words**, and both
sides are well supported:

| Word | schwa (`AH0`) | STRUT (`AH1`) |
| --- | --- | --- |
| `the` | 1,222 tokens / 23 speakers / 40 ms | **105 tokens / 20 speakers / 50 ms** |
| `of` | 212 / 23 / 50 ms | **37 / 14 / 100 ms** |

The 105 STRUT `the` tokens are spread over 20 speaker groups (MB 18, MA 10, ML 10, MH 9, MD 8,
MK 8, MF 6, MG 6 …), so this is the corpus's behaviour and not one speaker's habit. Across the
whole corpus there are 2,802 `AH0` tokens and 647 `AH1` tokens.

So the options, for the human to choose:

1. **Teach the contrast within a word.** The same word, stressed and unstressed — `the`, `of`.
   Both halves of the contrast have a native reference, so the *production* exercise is backed on
   both sides, and the *perception* exercise can use the model's `AH0` and `AH1` renderings, whose
   durations land on the two corpus distributions. This is the only option in which the whole
   contrast is native-backed.
2. **Teach the contrast without a corpus pair.** Use the model audio for the perception exercise
   (the app synthesises it), and be explicit that the discrimination exercise is not
   native-reference-backed. The production exercise can still be scored, because the *focus* phone
   `/ə/` has a strong reference in `the` (1,222 tokens, 23 speakers).
3. **Drop `/ə/` from v1** and start with /ɹ/, /æ/, /ɪ/, /θ/, /ð/ — all of which have corpus-backed
   pairs.
4. **Wait for a larger corpus** (see §8) and pick the pair from the data.

Option 1 is the cheapest and the only one that keeps the flagship contrast fully backed, so the
ordering in §5 leans toward it. Option 3 is the fallback if a within-word contrast is judged too
subtle to teach as a first unit.

### F-6 — The phone-level reference is a mixture of two populations, and the learner is scored against the mixture

Every word-final phone splits by **what follows it across the word boundary**. For /t/ the split is
2.7×, larger than the phone's own IQR (50 ms).

| /t/ | n / speakers | median |
| --- | --- | --- |
| before a pause (end of utterance) | 191 / 23 | **160 ms** |
| before /iː/ | 67 / 23 | 80 ms |
| before /eɪ/ | 50 / 21 | 115 ms |
| before /s/ | 197 / 23 | **60 ms** |
| before /ð/ | 124 / 23 | **60 ms** |

The same split holds for every word-final phone in the focus set: /s/ 200 ms at an utterance end
against 90 ms before /t/; /z/ 180 against 70; /ɹ/ 165 against 50–90; /l/ 150 against 50–100; /θ/ 205
against 45–90.

The corpus's phone reference is the median over **all** of these tokens, so it is the median of a
mixture. A learner who says "night" with the released, glottalised /t/ that American English uses
at a pause is measured against a distribution whose median comes mostly from /t/ before a
consonant, where the /t/ is unreleased. **The learner is marked down for sounding native.**

**Consequence:** the reference must be split by **utterance context** — `final+pause`,
`final+consonant`, `final+vowel`, `medial`, `initial` — not only by word position. §5's
phone × position buckets (102 of 117 usable) are not fine-grained enough to express this, and the
coverage matrix in [[lat.md/product/curriculum]] §6 counts phone × position rather than phone × context.

This is a change to `lat.md/specs/scoring-spec`, in the same class as the VOT dimension and the
stress slot: a new version of the spec, not an additive field. It is fork 8 in
[[lat.md/product/curriculum]] §12.

### F-7 — Two of the three /ɹ/-vs-/l/ pairs are context-confounded

In American English the /ɹ/ after a vowel is the **offglide of an r-coloured vowel**, not the
consonantal /ɹ/ of "right".

And the post-vocalic coda /l/ of "well" is not the pre-vocalic /l/ of
"light". The corpus partitions both cleanly by position — and that partition, not the duration, is
what the finding rests on.

| /ɹ/ | n / speakers | median | | /l/ | n / speakers | median |
| --- | --- | --- | --- | --- | --- | --- |
| word-medial ("right", "bring") | 1,150 / 23 | 50 ms | | word-initial, before a vowel ("light") | 342 / 23 | 90 ms |
| word-final after a vowel ("are") | 359 / 23 | 80 ms | | word-final, after a vowel ("well") | 443 / 23 | 80 ms |
| — of which at an utterance end ("shore") | 66 / 23 | **165 ms** | | — of which at an utterance end | 81 / 23 | **150 ms** |

Three things about that table, because two of its labels were wrong:

- **The utterance-end row is a subset, not a fourth class.** 66 of the /ɹ/ row's 359 word-final
  tokens sit at the end of the utterance, and 81 of the /l/ row's 443 do. They are the long ones —
  165 ms and 150 ms against their classes' 80 ms. Listing them as a peer row double-counts them.
- **The /l/ labels named halves, not whole classes.** "Pre-vocalic /l/" and "coda /l/ after a
  vowel" are the *whole* classes — 827 tokens at 70 ms and 828 at 80 ms. 342 and 443 are their
  word-initial and word-final halves, and they are the right numbers for a drill word, because a
  drill word sits in one position or the other. The old labels read as the whole classes and
  understated them by half.
- **The medians do not separate the two /l/ classes.** 90 ms against 80 ms, with the coda /l/
  class carrying an IQR of 162.5 ms in `pole` alone. The separation is a **segment** argument — a
  coda /l/ is a different phone from a pre-vocalic /l/ — and the app must never tell a learner
  that their coda /l/ was wrong on duration alone.

The r-coloured finals run 2.5–3× the phone median: `shore` 180 ms (6t/6s), `floor` 165 (12t/12s),
`fire` 165 (4t/4s), `air` 160 (12t/10s), `year` 155 (4t/4s), `here` 150 (8t/8s), `chair` 145
(8t/8s), `cord` 130 (5t/3s). The coda /l/ is where the native speakers disagree most: `pole` has
an IQR of 162.5 ms against the phone's own 50 ms (×3.25), `wall` 110 ms (×2.20), `fall` 107.5 ms
(×2.15).

The same tokens are partitioned differently in [[lat.md/product/curriculum]] §4.2 Mechanism 2 — by
**preceding segment** rather than by word position (1,026 consonantal at 50 ms, 787 r-coloured at
80 ms, plus 768 `ER` tokens). Both are partitions of the same 1,813 /ɹ/ tokens; the position
partition is the one that decides a drill word, and the preceding-segment partition is the one that
decides which reference to score against.

Applying that to the pair list in §5:

| Pair | Member 1 | Member 2 | Verdict |
| --- | --- | --- | --- |
| `write` ~ `light` | /ɹ/ 90 ms (13t/9s), consonantal | /l/ 80 ms (12t/10s), pre-vocalic | **context-matched** — keep |
| `are` ~ `all` | /ɹ/ 50 ms (31t/17s), r-coloured final | /l/ 60 ms (13t/13s), coda after a vowel | **confounded** — neither member carries the segment being taught |
| `rare` ~ `red` | /ɹ/ r-coloured | /d/ | **confounded** — varies the /ð/~/d/ contrast *and* consonantal-vs-rhotic /ɹ/ at once |

**Consequence:** replace `are`~`all` with **`right`~`light`** (R 10/10/70 ms, L 12/10/80 ms — both
sides usable, context-matched), and move `are`~`all` into the **vowel** lesson, where the rhotic
vowel belongs. The /ɹ/ production word set must contain **no rhotic finals**; the /l/ production
word set must contain **no coda /l/**, and where coda /l/ does appear it must be scored against a
coda reference and never judged on duration alone — it is the zone where the documented /ɹ/
substitution happens ("well" → "wer", "feel" → "fear").

The full per-word risk lexicon, with the measure and its limits, is in [[lat.md/product/curriculum]] §4.2.

---

## 7. Why this order

The ordering rules, each with the evidence behind it.

### R-1 — Discriminate before produce, for every contrast

A learner who cannot hear the difference cannot be producing it deliberately; a production
attempt before discrimination is a guess, and its score is uninterpretable.

This is the
discipline of **Speech Sound Learning** and **High Variability Phonetic Training**: the learner
first learns to *identify* the categories, then to *produce* them.

But note the caution that matters here: **discrimination training's gains are closest to
discrimination.** The evidence for transfer from discrimination to production is weaker than the
evidence for discrimination itself. So the path is not "discriminate, then stop" — it is
"discriminate, then produce immediately", and the production lesson must be the one that carries
the scoring.

### R-2 — One contrast per lesson

The corpus cannot support broad lessons: the strongest reference for /ə/ lives in `the`, and the
strongest for /ɪ/ in `this` and `ship`.

A lesson that mixes /ɹ/, /æ/ and /θ/ cannot be scored
per phone against a per-phone norm without the scorecard's `excluded` list filling up.
`lat.md/specs/scoring-spec` §Attempt-level totals already anticipates this ("an overall score is
never computed from a subset without saying so").

### R-3 — Use the speaker count as the design constraint, not the token count

The corpus has 23 speakers. `the` has 1,223 tokens but only 23 speakers — and the scorecard's
hard rule asks every reference for a **speaker count**, not a token count.

A reference built from
23 speakers across 1,223 tokens is far better than one built from 2 speakers across 2 tokens,
and the difference is invisible if a tool counts tokens.

### R-4 — High Variability where the corpus allows it

HVPT trains learners to recognise a category across **multiple speakers and contexts** rather
than memorising one voice.

This is directly available here: the corpus has 23 speakers and the
per-word speaker counts above are 9–23 for the well-supported words. A perception exercise should
therefore draw its two stimuli from **different speakers** where the reference permits, and should
not use one synthetic voice as the only model.

**The catch:** the reference audio for a *word* is only as varied as that word's speaker count.
`write` is spoken by 9 speakers, `light` by 10, `bad` by 6. A HVPT-style exercise wants more. This
is another reason the corpus growth in §8 matters, and another reason the /ɹ/ and /æ/ branches are
the right place to start — they have the highest speaker counts.

### R-5 — Intelligibility is measured, never summed

`lat.md/product/intent` makes "native speaking" the goal; the research literature's priority is
intelligibility.

Both can hold, and the graph already holds them apart: `lat.md/specs/scoring-spec`
keeps `intelligibility` outside the five sub-scores, and **P1.7** makes that a contract
requirement with a test that asserts it is never summed into the totals.

The practical consequence for the path: **do not let the stage-6 rubric become a second overall
score.** Stage 6 is where a learner finds out whether the work transferred; it is not where the
number comes from.

### R-6 — Spacing, not repetition

The lesson's review rule (see [[lat.md/specs/lesson-package]]) should be a spaced schedule, not
"repeat until correct".

The store already has `exercise_progress` ("per lesson and template:
completed, score, when — the basis for review scheduling", `lat.md/architecture/platform-target`
§Layer 5), and **P4.4** requires that the rule which scheduled the item is *stated*.

### R-7 — Give both kinds of feedback, and fade the external one

The app gives knowledge-of-results (a score) and knowledge-of-performance (spectrogram, formant
point, articulator position).

Motor-learning research is a standing caution against continuous
external feedback: guidance helps while it is present and can hurt when it is withdrawn, and
knowledge of results and knowledge of performance are not interchangeable.

So the lesson format should mark which exercises are **feedback-on** (a scored attempt with the
visuals) and which are **feedback-off** (an attempt with the score withheld until the end of the
run). A `produce` lesson that shows the formant chart after every single attempt trains the
learner to *read the chart*, not to *produce the vowel*.

### R-8 — Never let the learner optimise for the recogniser

The app's `correctness` sub-score is defined acoustically, with the CTC posterior as a *relative*
cross-check only (`lat.md/adr/0005`).

A lesson must not show the recogniser's identity verdict
as the answer — that trains the learner to satisfy a model rather than a listener. The perception
exercises should be scored on the **learner's choice**, and the production exercises on the
**acoustics**.

---

## 8. What the corpus has to grow, and what that unlocks

The curriculum is sized by the norms, so the corpus growth schedule *is* the curriculum growth
schedule. Candidates, with licences verified:

| Corpus | Licence | What it adds | Blocks |
| --- | --- | --- | --- |
| **TSP** (current) | Simplified BSD | 23 speakers, 1,374 recordings, aligned | — |
| **L2-ARCTIC** | LDC (free for non-commercial research; **a commercial licence must be negotiated**) | 24 non-native speakers across 11 L1s (Mandarin, Cantonese, Hindi, Korean, Vietnamese, Spanish, Russian, Portuguese, Arabic, Bengali, Tamil) reading the **same Harvard sentences** — which makes it directly comparable to TSP | the L1-diagnostic feature; a native-vs-L2 comparison |
| **VCTK** | ODC-BY 1.0 | 110 speakers, MFA `TextGrids` included | speaker count per word; accented-English norms |
| **CMU Arctic** | free (BSD-like) | larger, aligned-able | coverage |
| **Common Voice** | **CC0** | accent metadata per speaker | the L1 prior, legally cleanest option |
| **EdAcc** (Edinburgh Intl. Accents of English, 2025) | CC BY-SA | international accents + linguistic-background profiles | accent-aware paths |
| **IPAPACK++** | mixed per source (CV CC0, MLS/LibriSpeech CC BY 4.0) | 17,132 h, 88 languages, **IPA phone-level transcriptions** | scale; but the phones are G2P-derived, not time-aligned |
| ~~RAVDESS~~ | CC BY-NC-SA 4.0 | — | **not usable commercially** |
| ~~CORAAL~~ | CC BY-NC-SA 4.0 | — | **not usable commercially** |
| ~~Speech Accent Archive~~ | CC BY-NC-SA 4.0 | — | **not usable commercially** |

**L2-ARCTIC is the single highest-value addition.** It is the only corpus that is (a) the same
Harvard sentences as TSP, so its alignments are directly comparable, (b) 24 L2 speakers across 11
first languages, and (c) usable as the reference for *same-L1* comparison rather than native-only
comparison. `lat.md/adr/0004` calls a learner corpus "the most correct answer for accent
robustness, but a licensing and procurement problem rather than an engineering one" — that
remains true and the problem is not solved by this document.

**A note on licensing that will bite later:** Common Voice is CC0, and Common Voice Reimagined
(CORAAL) is **CC BY-NC-SA 4.0** — *not* commercially usable. Any learner-corpus feature that
infers a speaker's L1 from their voice is also a **GDPR Art. 9 / EU AI Act Annex III(1)**
question, because L1 and ethnicity are special-category inferences. Design consequence: **the
learner's L1 should be self-declared, never inferred from their audio.**

**What each corpus unlocks in the path:**

| When | Unlocks |
| --- | --- |
| L2-ARCTIC + licensing | per-L1 reference distributions; the L1-diagnostic; L2-ARCTIC's own minimal pairs |
| VCTK | speaker counts per word above 23; accent variants |
| Common Voice (CC0) | a legally clean accent/L1 prior |
| Any larger aligned corpus | the `/ə/ ~ /ʌ/` pair (F-5); more phones; more word positions |

---

## 9. L1 adaptation: measure, do not assume

The kick-start asked for this as an open question. Here is the answer the evidence supports.

### The lesson pack stays L1-agnostic

A language pack teaches *English*. It does not contain one version of the /ɹ/ lesson for Japanese
speakers and another for Korean speakers — that multiplies content by the number of L1s and
re-introduces exactly the coupling the vision removes.

What an L1 changes is **priority**, not content:

1. **Which branch opens first.** The recommender (**P4.5**) uses the learner's L1 prior plus the
   measured recurring-problem detector (**P2.9**) — *"a phone that is in several saved words is a
   recurring problem"*.
2. **Which contrasts get extra perception practice.** /ɹ/~/l/ is high-priority for Japanese,
   Korean, Mandarin, Cantonese, Vietnamese and Thai speakers; /θ/, /ð/ and final stops for
   Chinese, Thai, Arabic and Hindi speakers; /æ/ and vowel length for several Romance and
   Slavic backgrounds.
3. **Which substitutions to warn about** in the teaching text: /l/ for /ɹ/, /s/ or /t/ for /θ/,
   /z/ or /d/ for /ð/, /e/ for /æ/, and final-consonant deletion.

### The measured evidence that this is not "L1 = difficulty"

The most important finding in the L1 literature for this product:

- **Munro (2018)** asks exactly the question "how well can we predict second language learners'
  pronunciation difficulties?" and the answer is: **not very well.** Predictions from L1 background do not
  survive contact with what learners actually do.
- **Munro, Derwing & Thomson (2015)** set segmental priorities from a longitudinal study, which is
  a measured result rather than a transfer prediction.
- **Munro (2021)** states it plainly: interest in predicting difficulty from L1 persists, and
  *"Whether that enthusiasm is warranted, however, is open to question."*

**Design consequence, and it is a strong one:** the platform's diagnostic should **override the
L1 prior as soon as it has data**, and the UI should say which is speaking. The recommender's
output is *"recommended because your /ɹ/ is below the native band in three saved words"* or
*"recommended because /ɹ/~/l/ is a known difficulty for your first language"* — never a blend
presented as fact. The roadmap already requires this of the recommender: *"a recurring problem
produces a recommended lesson, and the recommendation says why"* (Gate 4).

### The one L1 profile that has been measured rather than asserted

Most L1 profiles in this field are assembled from teaching materials. One has been built from
measurement, for L1 Thai, and it is [[lat.md/product/thai-l1-strand]] — the reference
implementation of this section.

What the measured profile establishes:

| Finding | The number |
| --- | --- |
| Final position is the most vulnerable site for intelligibility in Thai-accented English, "primarily due to Thai phonotactic constraints" | Peerachachayanee (2025) |
| Intelligibility tracks **functional load** in Thai-accented English | 39.09 % for high-load contrasts against 56.67 % for low-load |
| **/ð/ is the hardest** of the ten English phones Thai does not have; /ʃ/ is the easiest | Phintuyothin (2011), 30 students, 15 hours over five weeks |
| Thai speakers assimilate **/ð/ to /d/** and perceive **/θ/ as /f/ or /t/** | *World Journal of English Language* (2026) |
| Thai speakers produce /b/ and /d/ with a **voicing lead** and substitute /k/ for /ɡ/ | Varapongsittikul (2024), 49 students at A2 |
| Thai learners' English **word stress** is deficient in both perception and production, and explicit instruction improves it | Jaiprasong (2019), 30 beginners + 30 intermediate; Piyapattaranop (2020), 30 students, three weeks |
| Thai speakers are **better than English speakers** at perceiving foreign lexical pitch | Li (2015), 24 Thai against 21 English listeners |
| A Thai listener understands Thai-accented English **better** than a native English listener does | Peerachachayanee & Jitwiriyanont (2026) |

And what it does **not** establish, which is the part that changes the profile: no Thai-specific
rate was found for cluster reduction, for epenthesis, for final /l/ → \[n\], or for a /ɹ/ → /l/
substitution. Those four are the claims Thai-specific teaching materials make most confidently, and
the strand therefore carries no Thai priority for any of them. The full checks are in
[[lat.md/research/thai-l1-evidence]].

### The folklore that must not be shipped

Three claims about first languages that circulate in teaching materials, and what the
evidence says about each.

| Claim | Status |
| --- | --- |
| "Chinese speakers cannot hear /l/ from /ɹ/" | **Contested.** Aoyama et al. (2008) found Japanese speakers do discriminate and produce /ɹ/-/l/ with measurable accuracy effects, and Ingvalson et al. (2011) found that English-like /ɹ/-/l/ performance in native Japanese speakers is predicted by their exposure to English rather than fixed. The near-chance results that fuel the meme come from **identification and discrimination tasks on the flap /ɾ/**, which is a different and larger acoustic contrast. Ship the teaching, do not ship the meme. |
| "Korean speakers confuse /l/ and /ɹ/" | **Supported but asymmetric.** Borden, Gerber & Milsark (1983) found production and perception can diverge — *"in some cases, production 'errors' seem to parallel perceptual behavior and in other cases, they seem to be only a problem in production."* That asymmetry is exactly what a discrimination-first path is designed for. |
| "Difficult sounds for <L1>" lists in teaching materials | **Do not use as a prior.** See Munro (2018), Munro (2021). |

---

## 10. Sources

The teaching-science and L1 claims above are cited from peer-reviewed literature. The corpus
figures are computed from `vendor/chimera-vocal-synth/tools/tsp/alignment.tsv.gz` and
`sentences.tsv` (MIT-licensed upstream, TSP audio Simplified BSD).

### Pronunciation teaching and L1 transfer

The pronunciation-teaching and L1-transfer literature: the functional-load principle, the
L1-specific problem charts, and the per-L1 substitution tables.

- Munro, M. J., & Derwing, T. M. (2005). Second language accent and pronunciation teaching: an
  empirical approach. *TESOL Quarterly*, 39(3), 379–397. — the page range appears as 379–397 in some
  indexes and 379–390 in others; the difference does not affect any claim made here.
- Munro, M. J., & Derwing, T. M. (2006). The functional load principle in ESL pronunciation
  instruction: an exploratory study. *System*, 34(4), 520–531. doi:10.1016/j.system.2006.09.004
- Munro, M. J. (2018). How well can we predict second language learners' pronunciation difficulties?
  *CATESOL Journal*, 30(1), 267–281. doi:10.5070/b5.35975
- Munro, M. J., Derwing, T. M., & Thomson, R. I. (2015). Setting segmental priorities for English
  learners: evidence from a longitudinal study. *International Review of Applied Linguistics in
  Language Teaching*, 53(1), 39–60. doi:10.1515/iral-2015-0002
- Munro, M. J., & Derwing, T. M. (2015). A prospectus for pronunciation research in the 21st
  century. *Journal of Second Language Pronunciation*, 1(1), 11–42. doi:10.1075/jslp.1.1.01mun
- Munro, M. J. (2021). On the difficulty of defining "difficult" in second-language vowel
  acquisition. *Frontiers in Communication*, 6, 639398. doi:10.3389/fcomm.2021.639398
- Derwing, T. M., & Munro, M. J. (2015). *Pronunciation Fundamentals* (2nd ed.). John Benjamins.
  doi:10.1075/lllt.42
- Aoyama, T., Guion, T. E., Flege, J. E., Yamada, K., & Akahane-Yamada, S. (2001). Perception and
  production of English consonants by Japanese adults and children. *JASA* \[Abstract\],
  110(5_Supplement), 2685. doi:10.1121/1.4777216 — a meeting abstract; the full study is the 2008
  paper below.
- Aoyama, T., Guion, T. E., Flege, J. E., & Yamada, K. (2008). The first years in an L2-speaking
  environment: A comparison of Japanese children and adults learning American English.
  *International Review of Applied Linguistics in Language Teaching*, 46(1), 61–90.
  doi:10.1515/iral.2008.003
- Borden, G., Gerber, A., & Milsark, G. (1983). Production and perception of the /r/-/l/ contrast in
  Korean adults learning English. *Language Learning*, 33(4), 499–526.
  doi:10.1111/j.1467-1770.1983.tb00946.x
- Komaki, H., & Choi, S. (1999). A cross-language study of the perception of /r/ and /l/ by Japanese
  and Korean learners of English. *ICPhS proceedings*.
- Ingvalson, E. M., McClelland, J. L., & Holt, L. L. (2011). Predicting native English-like
  performance by native Japanese speakers. *Journal of Phonetics*, 39(4), 571–584.
  doi:10.1016/j.wocn.2011.03.003
- Ingvalson, E. M., Holt, L. L., & McClelland, J. L. (2012). Can native Japanese listeners learn to
  differentiate /r–l/ on the basis of F3 onset frequency? *Bilingualism: Language and Cognition*,
  15(2), 255–274. doi:10.1017/s1366728911000447
- Saito, K., & Munro, M. J. (2014). The early phase of /ɹ/ production development in adult
  Japanese learners of English. *Language and Speech*, 57(4), 451–469. doi:10.1177/0023830913513206
- Munro, M. J., Derwing, T. M., & Saito, K. (2024). Aspiring to aspirate: L2 acquisition of English
  word-initial /p/ over 10 years. *Language and Speech*, 68(2), 247–261.
  doi:10.1177/00238309241264296
- Steadman, H. (1980). *Phonological substitutions of Arabic, Cantonese, Japanese, Persian,
  Spanish, Thai, and Vietnamese ESL speakers*. CSU ScholarWorks. — the systematic per-L1
  substitution tables.
- Avery, P., & Ehrlich, K. (1992). *Teaching American Pronunciation*. Prentice Hall Regents Hall.
  — the L1-specific problem charts.
- McAndrews, M. M., & Thomson, R. I. (2017). Establishing an empirical basis for priorities in
  pronunciation teaching. *Journal of Second Language Pronunciation*, 3(2), 267–287.
  doi:10.1075/jslp.3.2.05mca
- Han, F. (2013). Pronunciation problems of Chinese learners of English. *ORTESOL Journal*, 30,
  26–30. — the journal is not indexed in Crossref, so the entry is carried as a bibliographic
  reference for the substitution pattern it is cited for and no figure is taken from it.
- Moran, D., McCloy, D., & Forkel, R. (eds.) (2019). *PHOIBLE 2.0*. Zenodo.
  doi:10.5281/zenodo.2626687 — the
  open, citable L1 phoneme inventory database (CC BY 4.0). This is the machine-readable source a
  future L1-prior feature would use.

### Perception training: HVPT, discrimination, and category learning

The perception-training literature: HVPT and its meta-analyses, the category-learning
tradition, and the /r/-/l/ transfer studies.

- Uchihara, T., Karas, M., & Thomson, R. I. (2025). High variability phonetic training (HVPT): A
  meta-analysis of L2 perceptual training studies. *Studies in Second Language Acquisition*, 47(3),
  794–827. doi:10.1017/S0272263125100879 — the pooled evidence behind R-1 and R-4.
- Uchihara, T., Karas, M., & Thomson, R. I. (2024). Does perceptual high variability phonetic
  training improve L2 speech production? A meta-analysis of perception-production connection.
  *Applied Psycholinguistics*, 45(4), 591–623. doi:10.1017/S0142716424000195
- Nagle, C., Mompean, J. A., & Fouz-González, J. (2025). Does timing matter? *Studies in Second
  Language Acquisition*, 47(4), 1044–1070. doi:10.1017/S0272263125101083
- Thomson, R. I. (2018). High variability \[pronunciation\] training (HVPT). *Journal of Second
  Language Pronunciation*, 4(2), 208–231. doi:10.1075/jslp.17038.tho
- Sakai, M., & Moorman, C. (2018). Can perception training improve the production of second language
  phonemes? A meta-analytic review of 25 years of perception training research. *Applied
  Psycholinguistics*, 39(1), 187–224. doi:10.1017/S0142716417000418
- Yamada, R. A., & Tohkura, Y. (1992). The effects of experimental variables on the perception of
  American English /r/ and /l/ by Japanese listeners. *Perception & Psychophysics*, 52(4), 376–392.
  doi:10.3758/bf03206698
- Bradlow, A. R., Pisoni, D. B., Akahane-Yamada, R., & Tohkura, Y. (1997). Training Japanese
  listeners to identify English /r/ and /l/: IV. Some effects of perceptual learning on speech
  production. *The Journal of the Acoustical Society of America*, 101(4), 2299–2310.
  doi:10.1121/1.418276
- Bradlow, A. R., Akahane-Yamada, R., Pisoni, D. B., & Tohkura, Y. (1999). Training Japanese
  listeners to identify English /r/ and /l/: Long-term retention of learning in perception and
  production. *Perception & Psychophysics*, 61(5), 977–985. doi:10.3758/bf03206911
- Shinohara, Y., & Iverson, P. (2018). High variability identification and discrimination training
  for Japanese speakers learning English /r/–/l/. *Journal of Phonetics*, 66, 242–251.
  doi:10.1016/j.wocn.2017.11.002
- McCandliss, B. D., Fiez, J. A., Protopapas, A., Conway, M. A., & McClelland, J. L. (2002). Success
  and failure in teaching the \[r\]-\[l\] contrast to Japanese adults: Tests of a Hebbian model of
  plasticity and stabilization in spoken language perception. *Cognitive, Affective, & Behavioral
  Neuroscience*, 2(2), 89–108. doi:10.3758/cabn.2.2.89

### Biofeedback and visual articulation feedback

The evidence on visual articulation feedback, and on showing an articulator position rather
than only a spectrogram.

- Bliss, H., Abel, J., & Gick, B. (2018). Computer-assisted visual articulation feedback in L2
  pronunciation instruction. *Journal of Second Language Pronunciation*, 4(1), 129–153.
  doi:10.1075/jslp.00006.bli
- Olson, D. J. (2014). Benefits of visual feedback on segmental production in the L2 classroom.
  *Language Learning & Technology*, 18(3), 173–192. doi:10.64152/10125/44389
- Katz, W. F., & Mehta, S. (2015). Visual feedback of tongue movement for novel speech sound
  learning. *Frontiers in Human Neuroscience*, 9, 612. doi:10.3389/fnhum.2015.00612
- Kartushina, N., Hervais-Adelman, A., Frauenfelder, U. H., & Golestani, N. (2015). The effect of
  phonetic production training with visual feedback on the perception and production of foreign
  speech sounds. *The Journal of the Acoustical Society of America*, 138(2), 817–832.
  doi:10.1121/1.4926561
- Kartushina, N., & Martin, C. D. (2025). Talker-variability in visual feedback articulatory
  training: Transfer to words, long-term maintenance, and generalization. *The Journal of the
  Acoustical Society of America*, 157(3), 2117–2126. doi:10.1121/10.0036217
- Kocjančič, T., Bořil, T., & Hofmann, S. (2025). Acoustic and articulatory visual feedback in
  classroom L2 vowel remediation. *Language and Speech*, 68(4), 865–886.
  doi:10.1177/00238309231223736 — the evidence for showing an articulator position, not only a
  spectrogram, in a `produce` lesson.

### Motor learning: knowledge of results and faded feedback

The motor-learning literature behind the feedback rule: knowledge of results, guidance, and
fading the external feedback.

- Salmoni, A. W., Schmidt, R. A., & Walter, C. B. (1984). Knowledge of results and motor learning: A
  review and critical reappraisal. *Psychological Bulletin*, 95(3), 355–386.
  doi:10.1037/0033-2909.95.3.355
- Schmidt, R. A., Young, D. E., Swinnen, S., & Shapiro, D. C. (1989). Summary knowledge of results
  for skill acquisition: Support for the guidance hypothesis. *Journal of Experimental Psychology:
  Learning, Memory, and Cognition*, 15(2), 352–359. doi:10.1037/0278-7393.15.2.352
- Winstein, C. J., & Schmidt, R. A. (1990). Reduced frequency of knowledge of results enhances motor
  skill learning. *Journal of Experimental Psychology: Learning, Memory, and Cognition*, 16(4),
  677–691. doi:10.1037/0278-7393.16.4.677 — the evidence for fading the external feedback rather
  than removing it, which is what R-7 asks for.
- Winstein, C. J., Pohl, P. S., & Lewthwaite, R. (1994). Effects of physical guidance and knowledge
  of results on motor learning: Support for the guidance hypothesis. *Research Quarterly for
  Exercise and Sport*, 65(4), 316–323. doi:10.1080/02701367.1994.10607635

### Spacing and interleaving

The practice-scheduling literature behind the spaced review schedule and the interleaved
pronunciation drills.

- Cepeda, N. J., Pashler, H., Vul, E., Wixted, J. T., & Rohrer, D. (2006). Distributed practice in
  verbal recall tasks: A review and quantitative synthesis. *Psychological Bulletin*, 132(3),
  354–380. doi:10.1037/0033-2909.132.3.354
- Latimier, A., Peyre, H., & Ramus, F. (2021). A meta-analytic review of the benefit of spacing out
  retrieval practice episodes on retention. *Educational Psychology Review*, 33(3), 959–987.
  doi:10.1007/s10648-020-09572-8 — the pooled evidence for the spaced schedule in R-6.
- Jones, K., & Croot, K. (2016). The effect of blocked, random and mixed practice schedules on
  speech motor learning of tongue twisters in unimpaired speakers. *Motor Control*, 20(4), 350–379.
  doi:10.1123/mc.2013-0102
- Kaipa, R., Robb, M. P., & Jones, R. D. (2017). The effectiveness of constant, variable, random,
  and blocked practice in speech-motor learning. *Journal of Motor Learning and Development*, 5(1),
  103–125. doi:10.1123/jmld.2015-0044
- Scheiner, L. R., Sadagopan, N., & Sherwood, D. E. (2014). Effects of blocked versus random
  practice on speech motor skill acquisition and retention. *Journal of Motor Learning and
  Development*, 2(2), 29–36. doi:10.1123/jmld.2013-0028
- Carpenter, S. K., & Mueller, F. E. (2013). The effects of interleaving versus blocking on foreign
  language pronunciation learning. *Memory & Cognition*, 41(5), 671–682.
  doi:10.3758/s13421-012-0291-4 — the direct evidence that interleaved pronunciation practice
  beats blocked practice.

### Shadowing

The shadowing literature: what it helps, for whom, and which version of the task stage 5 can
defensibly use.

- Whitworth, B., & Rose, H. (2025). A systematic review of research on the use of shadowing for
  second language pronunciation teaching. *Research Synthesis in Applied Linguistics*, 1(2),
  239–269. doi:10.1080/29984475.2025.2546827
- Hamada, Y. (2016). Shadowing: Who benefits and how? Uncovering a booming EFL teaching technique
  for listening comprehension. *Language Teaching Research*, 20(1), 35–52.
  doi:10.1177/1362168815597504 — who benefits from shadowing is not uniform, so it must be an
  optional drill rather than a default stage.
- Martinsen, R., Montgomery, C., & Willardson, V. (2017). The effectiveness of video-based shadowing
  and tracking pronunciation exercises for foreign language learners. *Foreign Language Annals*,
  50(4), 661–680. doi:10.1111/flan.12306

### Computer-assisted pronunciation training and ASR feedback

The computer-assisted pronunciation training literature, and what the evidence says about
corrective feedback and the recogniser.

- Amrate, M., & Tsai, P. (2025). Computer-assisted pronunciation training: A systematic review.
  *ReCALL*, 37(1), 22–42. doi:10.1017/s0958344024000181
- Mahdi, H. S., & Al Khateeb, A. A. (2019). The effectiveness of computer-assisted pronunciation
  training: A meta-analysis. *Review of Education*, 7(3), 733–753. doi:10.1002/rev3.3165
- Almusharraf, A., Mahdi, H. S., Al-Nofaie, H., & Aljasser, A. (2024). The effect of settings,
  educational level and tools on computer-assisted pronunciation training: A meta-analysis. *Journal
  of Computer Assisted Learning*, 40(4), 1605–1615. doi:10.1111/jcal.12974
- Lee, J., Jang, J., & Plonsky, L. (2015). The effectiveness of second language pronunciation
  instruction: A meta-analysis. *Applied Linguistics*, 36(3), 345–366. doi:10.1093/applin/amu040
- Saito, K., & Plonsky, L. (2019). Effects of second language pronunciation teaching revisited: A
  proposed measurement framework and meta-analysis. *Language Learning*, 69(3), 652–708.
  doi:10.1111/lang.12345
- Lee, A. H., & Lyster, R. (2017). Can corrective feedback on second language speech perception
  errors affect production accuracy? *Applied Psycholinguistics*, 38(2), 371–393.
  doi:10.1017/S0142716416000254
- Neri, A., Cucchiarini, C., Strik, H., & Boves, L. (2002). The pedagogy-technology interface in
  computer assisted pronunciation training. *Computer Assisted Language Learning*, 15(5), 441–467.
  doi:10.1076/call.15.5.441.13473
- Silpachai, A., Neiriz, R., Novotny, M., Gutierrez-Osuna, R., Levis, J. M., & Chukharev, E. (2024).
  Corrective feedback accuracy and pronunciation improvement: Feedback that is "good enough".
  *Language Learning & Technology*, 28(1), 1–16. doi:10.64152/10125/73582 — the recogniser's
  feedback does not have to be perfect to be useful, but the learner must never be optimised
  against it; see R-8.

### Intelligibility and fluency

The intelligibility-and-fluency literature: why intelligibility is the priority and why
fluency is a dimension of its own.

- Munro, M. J., & Derwing, T. M. (1995). Foreign accent, comprehensibility, and intelligibility in
  the speech of second language learners. *Language Learning*, 45(1), 73–97.
  doi:10.1111/j.1467-1770.1995.tb00963.x
- Levis, J. M. (2005). Changing contexts and shifting paradigms in pronunciation teaching. *TESOL
  Quarterly*, 39(3), 369. doi:10.2307/3588485
- Levis, J. M. (2018). *Intelligibility, oral communication, and the teaching of pronunciation*.
  Cambridge University Press. doi:10.1017/9781108241564 — the intelligibility-over-nativeness
  priority that R-5 depends on.
- Levis, J. (2022). Revisiting the intelligibility and nativeness principles. In *The evolution of
  pronunciation teaching and research* (pp. 33–50). John Benjamins. doi:10.1075/bct.121.03lev
- Chau, T., & Huensch, A. (2025). The relationships among L2 fluency, intelligibility,
  comprehensibility, and accentedness. *Studies in Second Language Acquisition*, 47(1), 282–307.
  doi:10.1017/S0272263125000014 — fluency and intelligibility are separable dimensions, so a score
  that sums them is wrong.
- Derwing, T. M., & Munro, M. J. (2009). Putting accent in its place: Rethinking obstacles to
  communication. *Language Teaching*, 42(4), 476–490. doi:10.1017/S026144480800551X — the case for
  treating accent as an obstacle to communication rather than as the thing to be eliminated.
- Yan, X., Lei, Y., & Pan, Y. (2025). Diving deep into the relationship between speech fluency and
  second language proficiency: A meta-analysis. *Language Learning*, 75(4), 1051–1090.
  doi:10.1111/lang.12701

### Speech corpora

The speech corpora this project draws on, with their licences, alignments and what each one
adds.

- TSP Speech Database v2 (Kabal & McGill, 2018). Simplified BSD. Alignments by Montreal Forced
  Aligner 3.4.3 with the `english_us_arpa` v3.0.0 acoustic model, `tools/tsp/mfa.yaml` with no
  dither and no speaker adaptation.
- L2-ARCTIC — non-native English, the same Harvard sentences, 24 speakers, 11 L1s. LDC licence:
  a commercial licence must be negotiated.
- VCTK — ODC-BY 1.0, 110 speakers, MFA `TextGrids`.
- CMU Arctic — free.
- Common Voice — CC0; Common Voice Reimagined (CORAAL) — CC BY-NC-SA 4.0, **not commercial**.
- EdAcc — Edinburgh International Accents of English Corpus (2025), CC BY-SA.
- IPAPACK++ — IPA phone-level transcriptions at 17k-hour scale; the phones are G2P-derived rather
  than time-aligned.

### Legal

The two legal instruments that constrain the app: the GDPR and the EU AI Act.

- Regulation (EU) 2024/1689 (AI Act), Annex III(1) (biometric categorisation) and Art. 5(1)(b)
  (inferring sensitive attributes).
- Regulation (EU) 2016/679 (GDPR), Art. 4(1) and Art. 9(1).

---

## 11. Open forks

Decisions for the human. Each is small, but each changes what gets built.

| # | Fork | Recommendation |
| --- | --- | --- |
| 1 | Keep /ə/ in v1 given that no corpus-backed /ə/~/ʌ/ *word pair* exists? | **Keep it, and teach it within a word.** `the` and `of` each carry both members of the contrast with a native reference on each side (`the`: AH0 1,222 tokens / 23 speakers / 40 ms against AH1 105 / 20 / 50 ms), so both halves of the contrast are backed. F-5 works the options through. |
| 2 | Replace the weak v1 words (`about`, `think`, `sink`, `load`) with better-supported ones? | **Yes**, on the measured numbers in §6 and [[lat.md/product/curriculum]] §7.3: `the`/`a`/`of`/`to` for the schwa, `thin`/`both`/`three` for /θ/, `that`/`they`/`there` for /ð/, `write`/`right`/`light` for /ɹ/, `man`/`men`/`cat`/`bad` for /æ/, `ship`/`this`/`thin` for /ɪ/. |
| 3 | Is the L1 prior a shipped feature or only a tie-breaker? | **Tie-breaker only**, self-declared L1, overridden by measured data once the learner has attempts. The legal analysis in §8 and the evidence in §9 both point the same way. |
| 4 | Does a `produce` lesson show the formant chart after every attempt? | **No** — some attempts are feedback-off (R-7). Make it a per-exercise flag. |
| 5 | Where does this document live? | **Decided.** This is the graph's evidence companion at `lat.md/product/learning-path.md`, with the curriculum at `lat.md/product/curriculum.md`, the strand at `lat.md/product/spelling-strand.md` and the format at `lat.md/specs/lesson-package.md`. |
| 6 | Split the phone reference by **utterance context** rather than word position? | **Yes** — F-6. The phone-level reference is a mixture of two populations (word-final /t/ is 160 ms before a pause and 60 ms before a consonant), and the learner is currently scored against the mixture. This changes `lat.md/specs/scoring-spec`: a new version, not an additive field. |
| 7 | Replace the context-confounded /ɹ/-/l/ pairs? | **Yes** — F-7. `right`~`light` replaces `are`~`all`; `are`~`all` moves to the vowel lesson, where the rhotic vowel belongs. The /ɹ/ word set excludes rhotic finals and the /l/ word set excludes coda /l/. |
| 8 | Which segmentation does the app teach for r-coloured finals — the engine's `ɔ ɹ` / `ɑ ɹ`, or `ɝ`? | **Decide before the /ɹ/ and vowel lessons are built** — this is curriculum fork 11. The corpus transcribes 219 tokens both ways, and the engine's spelling rules emit a vowel plus a consonantal /ɹ/ while `apply_allophones` has no r-colouring step, so "shore" is rendered `ʃ ɔ ɹ` even though `ɝ` is a calibrated vowel in the inventory. Three ways out: (a) give `apply_allophones` an r-colouring step; (b) split the corpus reference by the two labels the corpus itself uses; (c) keep the engine as it is and teach the vowel lesson against what the engine actually produces. |
