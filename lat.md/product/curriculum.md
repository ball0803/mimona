# Curriculum

The whole English pronunciation curriculum: eight content stages, thirty-one units, and the
lesson plan for each, from what a phoneme is to expressing an opinion in a discussion.

> Described, not built. Every corpus figure here is re-derived from the vendored TSP alignments
> by `scripts/curriculum/corpus_analysis.py`; the delivery order is in [[lat.md/plans/work-plan]].

## Scope

The **whole** English pronunciation curriculum, from "what a phoneme is" to "express an opinion in
a discussion". It is described here in full; none of it is implemented.

Three documents carry the detail this one leans on.

| Document | What it holds |
| --- | --- |
| [[lat.md/product/learning-path]] | The evidence: corpus analysis, the rules that fix the ordering, the L1 adaptation |
| [[lat.md/product/spelling-strand]] | The parallel spelling strand — predicting a word the learner has not met |
| [[lat.md/specs/lesson-package]] | The lesson package contract, the rules a lesson must obey, and a worked example |

The **v1 slice** — the six focus phones that ship first, and the word set that can actually be
scored — is §7.

### What "full" means here, and what it does not

The curriculum below covers the **entire English phoneme inventory** (39 ARPAbet phones → 20
vowels and 24 consonants), the whole suprasegmental system, and the whole fluency-to-communication
arc.

It does **not** mean every unit can be shipped on the current platform. Almost every unit
past stage 3 depends on a specific capability that does not exist yet, and the document says
which one.

Two facts shape the reading of everything below, and both are computed rather than asserted:

1. **The reference corpus can back 38 of the 39 phones and 102 of the 117 phone-position
   buckets.** The full curriculum is *not* limited by the corpus being too small. See §6.
2. **The v1 word set has been replaced.** Three of the eight original drill items had no corpus
   reference at all and five had n = 2; §7 gives the word set that replaced them and the
   measurement behind it. See [[lat.md/product/learning-path]] §6 F-1.

---

## 1. The two axes

The graph has six **skill stages** (`lat.md/product/vision` §The learning progression). The
requested outline has eight **content stages**. They are different axes and they compose.

| Content stage (this document) | Covers | Graph skill stage(s) | Templates used |
| --- | --- | --- | --- |
| 1 Speech fundamentals | IPA, voicing, place & manner, articulation | 1 sound awareness | `teach` |
| 2 English vowel system | short/long vowels, monophthongs & diphthongs, vowel length & quality, schwa | 2 discrimination → 3 production | `perception`, `production` |
| 3 English consonant system | stops, fricatives, affricates, nasals & approximants, aspiration, difficult contrasts | 2 discrimination → 3 production | `perception`, `production` |
| 4 Words and syllables | syllable structure, word stress, stress placement, unstressed syllables | 4 syllables and words | `production` |
| 5 Connected speech | linking, assimilation, elision, contractions & reductions | 5 connected speech | `production`, `application` |
| 6 Sentence-level pronunciation | sentence stress, rhythm, intonation, thought groups & pausing | 5 connected speech | `production`, `application` |
| 7 Fluency and spontaneous speech | shadowing, reading aloud, retelling, spontaneous responses | 6 practical speaking | `application` |
| 8 Real-world communication | conversations, presentations, discussions, interviews, opinions | 6 practical speaking | `application` |

**Two consequences of the composition.**

- **The graph's stage 2 (discrimination) lives inside content stages 2 and 3.** Every phone unit
  in those stages is two lessons: a discrimination lesson first, a production lesson second. The
  ordering is justified in [[lat.md/product/learning-path]] §7 R-1 and R-4.
- **The graph's stage 6 splits across content stages 7 and 8.** The graph compresses "fluency and
  spontaneous speech" and "practical speaking" into one stage; the requested outline separates
  them, which is better because the two need different machinery (see U7 and U8 below). If the
  graph's stage list is ever revised, this is the split that the evidence supports.

### Lesson types

Unchanged from [[lat.md/specs/lesson-package]] §4: `teach`, `discriminate`, `produce`, `combine`,
`connect`, `use`. Only the first three are needed in the stage-by-stage plan below; `combine`,
`connect` and `use` appear from stage 4 onwards.

### 1.1 How a lesson is graded, and what a sub-lesson is

The grading model and the fixed sub-lesson ladder: how a lesson declares what it measures,
and the eight rungs every phone gets.

#### Grading is four axes, not one number

A single "level 3" hides four different things that matter differently, so a lesson declares
four axes separately.

| Axis | Scale | What it measures | Where the value comes from |
| --- | --- | --- | --- |
| `contrastLoad` | 1–5 | how much of intelligibility rides on getting this contrast right | the functional-load literature (Munro & Derwing, 2006) |
| `articulatoryComplexity` | 1–5 | how hard the gesture is, **and whether the engine has a calibratable target for it** | the engine's own data: only the 22 fricatives carry a constriction area, so an approximant has to be coached by articulator position instead of by an area. The 1–5 scale itself is a house judgement — no published index of articulatory difficulty is cited for it yet, which is fork 10 |
| `confusability` | 1–5 | how easily the learner will confuse this sound with its neighbour | the perceptual evidence — §4.1 |
| `corpusSupport` | `strong` / `usable` / `weak` / `none` | whether the lesson can be scored at all | measured — §6 |

Plus one **learner-specific** flag, `l1Prior`: a per-background hint, never a fact. Munro (2018)
and Munro (2021) are explicit that difficulty *predicted* from L1 is not difficulty *measured*
(§10), so the prior may reorder the queue and nothing else. It may never grade an attempt.

**The effective level is derived, never declared.** The level a learner meets at is computed from
their measured mastery (`phone_mastery` in the store), their position on the sub-lesson ladder,
and — only as a tie-breaker — the L1 prior. The UI says which of those three is speaking, which
is the same discipline P4.5 already requires of the recommender: *"the recommendation says why"*.

#### A sub-lesson is one rung of a fixed eight-step ladder

Every phone gets the same eight rungs, so the **content pack supplies the words** and the
**runtime supplies the mechanism**.

| # | Sub-lesson id | What the learner does | Template | Scored on | Corpus bucket used |
| --- | --- | --- | --- | --- | --- |
| 1 | `sound.identify` | hears the held phone and picks it from three | `perception` | choice only | — |
| 2 | `sound.produce` | produces the held phone | `production` | phone scores | — |
| 3 | `pair.identify` | tells the minimal pair apart | `perception` | choice only | — |
| 4 | `word.initial` | produces the phone word-initially | `production` | phone scores | **initial** |
| 5 | `word.medial` | produces it word-medially | `production` | phone scores | **medial** |
| 6 | `word.final` | produces it word-finally | `production` | phone scores | **final** |
| 7 | `phrase` | produces it inside a reduced phrase | `production` | phone scores + reduction | — |
| 8 | `free` | produces it in free speech | `application` | rubric + intelligibility | — |

**The ladder is also the corpus-position ladder.** Steps 4–6 are exactly the initial / medial /
final buckets that the scoring spec conditions its duration norms on. So a sub-lesson can state
*"this needs the initial bucket"*, and the pack either has words for it or the sub-lesson is not
shippable. That is the mechanism behind R-2.

**Why eight rungs and not two.** The exercise runtime implements three templates. The ladder is
how a language pack says *which* of them to use, in *what order*, with *what content*, for one
phone. A Japanese pack ships the same eight rungs for its own phones with its own mora timing,
and the ladder does not change. That is what "modular" has to mean for the pack boundary to hold.

#### The spelling ladder runs in parallel

Each phone also gets a four-rung spelling ladder, so that a learner who meets a new word can
predict it.

It is specified in [[lat.md/product/spelling-strand]] §3.1, and it is the only exercise in the
curriculum that tests whether the learner has learned a **rule** rather than memorised a **word**.

---

## 2. Stage 1 — Speech fundamentals

**Graph stage:** 1 (sound awareness). **Scored:** no. **Prerequisites:** none.

The purpose of stage 1 is to make the rest of the app legible: what a phone is, what the IPA
symbols on screen mean, and what the app can and cannot measure. It is the only stage that is
purely `teach`.

> **Blocker for the whole stage.** The app currently has no syllable view, no stress display, and
> no articulatory suggestion
> (`lat.md/research/platform-gap` §The foundation: *"Visualising syllables — Missing"*,
> *"Identifying which sounds need stress — Missing"*, *"Suggestions for articulatory adjustments —
> Prototype"*). Stage 1 can be built from the IPA visualiser and the articulator view that **do**
> exist; the rest of the curriculum should not be built before **T4.6** (rule-generated coaching
> text) exists.

### U1.1 — IPA and phonemes

The IPA, what a phone is, and where the sounds are made — the three reference lessons of
stage 1.

| ID | Lesson | Type | Content | Blocked on |
| --- | --- | --- | --- | --- |
| `en.u1.1.ipa` | The IPA chart, and what a phone is | `teach` | the 20-vowel / 24-consonant inventory as this app uses it; phone vs allophone; the app's own symbol set | — |
| `en.u1.1.read` | Reading the app's IPA | `teach` | the IPA the learner sees comes from the rendered **plan**, not the lexicon's G2P. `chimera render text out.wav buttercup male` prints `bˈʌɾɚkʌp`, but the plan's segments read `bˈʌɾɝkʌp` — the learner is shown the phone the engine actually produced (`lat.md/research/chimera-capabilities`) | — |
| `en.u1.1.mouth` | Where the sounds are made | `teach` | the 17 articulators and the centimetre coordinate system; the neutral articulation; the resting tongue tip | — |

### U1.2 — Voiced vs voiceless sounds

What voicing is, and a first exercise in telling a voiced sound from a voiceless one.

| ID | Lesson | Type | Content | Blocked on |
| --- | --- | --- | --- | --- |
| `en.u1.2.voiced` | What voicing is | `teach` | the larynx and the `larynx` articulator; the `voicing` field in the engine's `PhonemeDef` | — |
| `en.u1.2.perceive` | Telling voiced from voiceless | `perception` (scored as choice) | the 6 stop pairs /p/~/b/, /t/~/d/, /k/~/g/ and the 4 fricative pairs /f/~/v/, /s/~/z/, /θ/~/ð/, /ʃ/~/ʒ/ — as one "does this sound buzz" exercise, before the per-phone lessons in stage 3 | — |

### U1.3 — Place and manner of articulation

Where in the mouth each sound is made, how the air is made, and a first exercise in telling
place apart.

| ID | Lesson | Type | Content | Blocked on |
| --- | --- | --- | --- | --- |
| `en.u1.3.place` | Where in the mouth | `teach` | the English places: bilabial, labiodental, dental, alveolar, postalveolar, palatal, velar, glottal — mapped onto the engine's `place` strings | — |
| `en.u1.3.manner` | How the air is made | `teach` | the engine's own ten-value `Manner` vocabulary (`inventory.rs:30-43`): vowel, stop, nasal, fricative, affricate, approximant, lateral, tap, trill, glottal | — |
| `en.u1.3.families` | Telling place apart | `perception` (choice) | one word from each place family, chosen so the place is the only difference | — |

### U1.4 — Mouth and tongue positioning

The seventeen articulators, the neutral face every target starts from, and what a held
phone sounds like.

| ID | Lesson | Type | Content | Blocked on |
| --- | --- | --- | --- | --- |
| `en.u1.4.artic` | The articulators | `teach` | the 17 keys and their order (`jaw, tbX, tbY, ttX, ttY, ttCurl, root, lipAp, lipProt, lipWidth, labiodental, velum, larynx, epilarynx, ventricular, lateral, dorsum`), all in centimetres | — |
| `en.u1.4.neutral` | The neutral face | `teach` | the neutral articulation every target starts from; why a target is "neutral patched with the focus phone's coordinates" | — |
| `en.u1.4.hold` | Hearing a phone on its own | `teach` | the held phone: a stop has no steady sound, so it is a closure and a release; a carrier is a phone with a steady sound; the voice never dies under the hand (`lat.md/specs/target-spec` §The held phone) | — |

---

## 3. Stage 2 — The English vowel system

**Graph stages:** 2 → 3. **Scored:** yes, from U2.2 onward.

### The 20 vowels, as this app holds them

The engine's vowel table has 29 vowels per body, of which 14 are English; the 5 English
diphthongs are expanded into two targets each.

**Formants below are the engine's own calibrated
targets for the male body** (`vowelTargets.generated.json`) — they are *targets*, not native-speaker
norms (`lat.md/adr/0002`).

| ARPAbet | IPA (engine) | F1 | F2 | F3 | Class | Note |
| --- | --- | --- | --- | --- | --- | --- |
| IY | i | 337 | 2225 | 2901 | tense, close front | the engine writes `i`, not `iː` |
| IH | ɪ | 424 | 2031 | 2603 | lax, near-close front | |
| EY | eɪ → e+i | 465 / 337 | 1995 / 2225 | 2591 / 2901 | diphthong | expanded |
| EH | ɛ | 570 | 1768 | 2551 | lax, mid front | |
| AE | æ | 623 | 1714 | 2597 | lax, open front | |
| AA | ɑ | 731 | 1337 | 2541 | tense, open back | |
| AH (stressed) | ʌ | 622 | 1212 | 2394 | STRUT, mid back | |
| AO | ɔ | 625 | 1010 | 2443 | lax, open-mid back | |
| OW | oʊ → o+u | 496 / 378 | 915 / 997 | 2308 / 2238 | diphthong | expanded |
| UH | ʊ | 467 | 1126 | 2284 | lax, close-mid back | |
| UW | u | 378 | 997 | 2238 | tense, close back | the engine writes `u`, not `uː` |
| AY | aɪ → a+ɪ | 725 / 424 | 1452 / 2031 | 2554 / 2603 | diphthong | expanded |
| AW | aʊ → a+ʊ | 725 / 467 | 1452 / 1126 | 2554 / 2284 | diphthong | expanded |
| OY | ɔɪ → ɔ+ɪ | 625 / 424 | 1010 / 2031 | 2443 / 2603 | diphthong | expanded |
| ER | ɝ | 463 | 1362 | 1820 | r-coloured | F3 is low — the /ɹ/ signature |
| AH0 / AX | ə | 503 | 1456 | 2344 | schwa | reduced |

The **ɝ F3 of 1820 Hz** is the acoustic fact behind the whole /ɹ/–/l/ difficulty: the r-coloured
vowel pulls F3 down toward the other formants, which is what makes it sound like a /ɹ/ and not a
vowel.

### U2.1 — The vowel system as a whole

The vowel quadrilateral, the corner vowels, and why English vowels are hard: length and
quality move together.

| ID | Lesson | Type | Content | Blocked on |
| --- | --- | --- | --- | --- |
| `en.u2.1.quad` | The vowel quadrilateral | `teach` | 12 monophthongs and 8 diphthongs; the app's `VowelMap` component has no props and draws the catalogue's own reference set (`vendor/chimera-vocal-synth/src/ui/components/VowelMap.tsx`), so a lesson that needs a different target set needs a component change | `VowelMap` takes no props |
| `en.u2.1.corners` | The corner vowels | `perception` (choice) | /iː/ /ɑː/ /ɔː/ /uː/ as the frame the other vowels sit in; the four "long" vowels' targets from the table above | — |
| `en.u2.1.system` | Why English vowels are hard | `teach` | the length *and* the quality both move; F1 and F2 must land together, and the app measures both | — |

### U2.2 — Short and long vowels (vowel length)

Telling the short vowels from the long ones, and the explicit-IPA rule that every length
contrast in this unit must follow.

> **Engineering note that governs this unit.** The engine's text path reduces unstressed vowels,
> so `ship` and `sheep` both render as `ʃˈɪp` — the contrast is destroyed before it can be
> taught. Every length contrast in this unit must author **explicit IPA**
> ([[lat.md/product/learning-path]] §2 C-5, [[lat.md/specs/lesson-package]] §3 R-4).

| ID | Lesson | Type | Content | Corpus pairs available |
| --- | --- | --- | --- | --- |
| `en.u2.2.ih_iy` | Telling /ɪ/ from /iː/ | `perception` (choice) | `fit`~`feet` (IH 6 tokens/6 spk/75 ms; IY 6/6/115 ms), `in`~`on`, `is`~`as`, `it`~`at`, `it`~`out`, `him`~`home`, `if`~`off` | 7 pairs, both sides usable |
| `en.u2.2.ih` | Making /ɪ/ | `production` | `ship` (12/10/80 ms σ22.5), `this` (27/23/60 ms), `thin`, `little` | — |
| `en.u2.2.uh_uw` | Telling /ʊ/ from /uː/ | `perception` (choice) | the corpus has **no word-initial /ʊ/** and almost no word-final /ʊ/ — the pair must be word-medial, and the length cue is the main one | **weak** — see §6 |
| `en.u2.2.uh` | Making /ʊ/ | `production` | `full`, `could`, `would` — all medial | — |
| `en.u2.2.ah_aa` | Telling /ʌ/ from /ɑː/ | `perception` (choice) | `but`~`bat`? — `but` is STRUT with 34 tokens/15 speakers; /ɑː/ final is weak in the corpus (21 tokens/14 speakers) | partial |
| `en.u2.2.length` | Why length is not enough | `teach` | length and quality co-vary; the app's `accuracy` sub-score uses F1/F2/F3 against the native band, which is the robust measure | — |

### U2.3 — Monophthongs and diphthongs (vowel quality)

The lax and the tense vowels, the pairs that separate them, and how the app draws a
diphthong as two targets.

| ID | Lesson | Type | Content | Corpus pairs available |
| --- | --- | --- | --- | --- |
| `en.u2.3.lax` | The lax vowels | `production` | /ɪ/ ɛ/ /æ/ /ʌ/ /ʊ/ /ə/ — six targets, each scored against the native band | — |
| `en.u2.3.tense` | The tense vowels | `production` | /iː/ /eɪ/ /ɑː/ /ɔː/ /oʊ/ /uː/ | — |
| `en.u2.3.ae_eh` | Telling /æ/ from /ɛ/ | `perception` (choice) | `man`~`men` (AE 14/10/170 ms σ42.1; EH 12/11/110 ms σ30.2), `cat`~`coat`, `cat`~`cut`, `last`~`lost`, `back`~`book`, `lack`~`like`, `at`~`it`, `as`~`is`, `and`~`end` | 9 pairs |
| `en.u2.3.ae` | Making /æ/ | `production` | `man`, `bad` (8/6/140 ms σ24.7), `grass`, `brass`, `hand` | — |
| `en.u2.3.diph` | The diphthong offglide | `perception` (choice) | /eɪ/ vs /e/, /oʊ/ vs /o/, /aɪ/ vs /a/ — the second element is the giveaway | — |
| `en.u2.3.expand` | How the app draws a diphthong | `teach` | the planner expands `aɪ`→`a`+`ɪ`, `aʊ`→`a`+`ʊ`, `ɔɪ`→`ɔ`+`ɪ`, `eɪ`→`e`+`i`, `oʊ`→`o`+`u` (`planner.rs:77-83`); the timeline shows two targets, and the coach must explain why | — |

### U2.4 — Schwa and reduced vowels

What the schwa is, how it is told from the STRUT vowel, and where the schwa actually lives
in the corpus.

> **The honest part, and the way out of it.** The corpus's schwa is `AH0` (the MFA
> `english_us_arpa` model labels it that way; `AX` does not occur at all), the STRUT vowel is
> `AH1`, and **no word pair in the 72 Harvard sentences differs only in schwa-vs-STRUT**. The
> flagship contrast of the v1 curriculum therefore has no corpus-backed *word pair*.
>
> It does have a corpus-backed *word*. `the` carries both members of the contrast: 1,222 schwa
> tokens from 23 speakers at a 40 ms median, and 105 STRUT tokens from 20 speakers at a 50 ms
> median. `of` does too — 212/23/50 ms against 37/14/100 ms. The contrast is therefore taught
> **within a word**, stressed and unstressed, and both halves of it are backed. See
> [[lat.md/product/learning-path]] §6 F-5.

| ID | Lesson | Type | Content | Corpus pairs available |
| --- | --- | --- | --- | --- |
| `en.u2.4.what` | What the schwa is | `teach` | the engine reduces seven vowels to `ə` when they are unstressed (`english.rs:78-80`: `ʌ ʌ\|æ\|ɑ\|ɛ\|ɔ\|u\|ʊ → ə`), and it applies this to a 60-word `FUNCTION_WORDS` list (`english.rs:73`). The learner is hearing the reduced form whether or not they realise it | — |
| `en.u2.4.perceive` | Telling schwa from STRUT | `perception` (choice) | the **same word**, stressed and unstressed: `the` and `of`, rendered by the model as `AH0` and `AH1`. Both members of the contrast have a native reference, so this exercise is backed on both sides — what the corpus lacks is a *word pair*, not the contrast itself | **within-word** — see §6 |
| `en.u2.4.produce` | Making the schwa | `production` | `the` (1,222 tokens / 23 speakers / median 40 ms), `a` (402/23/60 ms), `of` (212/23/50 ms), `to` (176/23/40 ms), `was` (126/23/40 ms), `along` (12/12/65 ms) | — |
| `en.u2.4.strut` | Making the STRUT vowel | `production` | the same words stressed: `the` (105 tokens / 20 speakers / 50 ms), `of` (37/14/100 ms). The learner hears the schwa and the STRUT of the *same* word, and each attempt is scored against the distribution for that member | — |
| `en.u2.4.data` | Where the schwa actually lives | `teach` | 44 % of the corpus's schwa tokens are in the single word `the`; the schwa is a function-word phenomenon, not a content-word one. This is why "drill the schwa in a word like `banana`" does not match native speech | — |

---

## 4. Stage 3 — The English consonant system

**Graph stages:** 2 → 3. **Scored:** yes.

### The 24 consonants, as this app holds them

`PhonemeDef` fields are from `crates/chimera/src/phonetics/inventory.rs`. `area` is the calibrated
constriction area in cm² — **present only for the 22 fricatives**;

`None` everywhere else, which
is not a gap but a fact: a stop is scored by closure duration and articulator position, an
approximant by position alone (`lat.md/research/chimera-capabilities`).

| ARPAbet | IPA | Manner | Voicing | Place | Dominant articulators | `area` cm² | Default dur |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P | p | stop | voiceless | bilabial | — | — | — |
| B | b | stop | voiced | bilabial | — | — | — |
| T | t | stop | voiceless | alveolar | — | — | — |
| D | d | stop | voiced | alveolar | — | — | — |
| K | k | stop | voiceless | velar | — | — | — |
| G | ɡ | stop | voiced | velar | — | — | — |
| F | f | fricative | voiceless | labiodental | | **0.11** | — |
| V | v | fricative | voiced | labiodental | | **0.11** | — |
| TH | θ | fricative | voiceless | dental | ttX, ttY | **0.15** | 0.11 s |
| DH | ð | fricative | voiced | dental | ttX, ttY | **0.17** | 0.07 s |
| S | s | fricative | voiceless | alveolar | | calibrated | — |
| Z | z | fricative | voiced | alveolar | | calibrated | — |
| SH | ʃ | fricative | voiceless | postalveolar | | calibrated | — |
| ZH | ʒ | fricative | voiced | postalveolar | | calibrated | — |
| CH | tʃ | affricate | voiceless | postalveolar | | — | — |
| JH | dʒ | affricate | voiced | postalveolar | | — | — |
| M | m | nasal | voiced | bilabial | | — | — |
| N | n | nasal | voiced | alveolar | | — | — |
| NG | ŋ | nasal | voiced | velar | | — | — |
| L | l | lateral | voiced | alveolar | ttX, ttY, lateral | — | 0.065 s |
| R | ɹ | approximant | voiced | postalveolar | ttX, ttY, ttCurl, lipProt, lipWidth, root | — | 0.065 s |
| W | w | approximant | voiced | labial-velar | | — | — |
| Y | j | approximant | voiced | palatal | | — | — |

The `R` row's default duration is the phone-wide figure, and for /ɹ/ that figure pools two
different segments: the consonantal /ɹ/ (n = 1,026, median 50 ms) with the r-coloured offglide
(n = 787, median 80 ms), giving a pooled 1,813 tokens at 60 ms. **Do not use the pooled row as the
/ɹ/ lesson's reference** — §4.2 Mechanism 2 says which subset to use, and why.

### U3.1 — Stops

How a stop is made, how the stop pairs are told apart, and what it takes to make an
aspirated stop.

| ID | Lesson | Type | Content | Notes |
| --- | --- | --- | --- | --- |
| `en.u3.1.artic` | How a stop is made | `teach` | closure, release, aspiration; why a stop has no steady sound and the app's scrubber *crossfades* through it rather than looping it (`lat.md/specs/target-spec` §The held phone) | — |
| `en.u3.1.pair` | Telling the stop pairs | `perception` (choice) | /p/~/b/, /t/~/d/, /k/~/ɡ/ — one voice/one voiceless at each place | corpus: P 905, B 672, T 2520, D 1646, K 1265, G 338 — all usable |
| `en.u3.1.asp` | Making an aspirated stop | `production` | VOT as the measurable; the engine's `PlanOptions.english_speech = true` already turns on contextual aspiration (`planner.rs`), so the target audio is right and the learner is measured against it | needs the alignment provider (**P6.2**) and a VOT measurement, which does not exist yet |

### U3.2 — Fricatives

The eight fricatives, the pairs they form, and the production lessons — including the corpus
limits on /θ/, /ð/ and /ʒ/.

| ID | Lesson | Type | Content | Notes |
| --- | --- | --- | --- | --- |
| `en.u3.2.artic` | The eight fricatives | `teach` | these are the only phones with a calibrated constriction area, so they are the only ones the coaching text can describe as "make the gap X cm²" | — |
| `en.u3.2.pair` | Telling the fricative pairs | `perception` (choice) | /f/~/v/, /s/~/z/, /θ/~/ð/, /ʃ/~/ʒ/ | corpus: F 788, V 517, S 1843, Z 1062, TH 275, DH 1661, SH 265, ZH **2** |
| `en.u3.2.th` | Making /θ/ | `production` | `thin` (18 tokens / 12 speakers / 120 ms), `both` (14/13/110 ms), `three` (12/12/125 ms) | the v1 word `think` is **n = 2** and unusable |
| `en.u3.2.dh` | Making /ð/ | `production` | `the` (1,423/23/40 ms σ15.5), `that` (28/17/50 ms), `they` (31/13/50 ms), `there` (21/15/50 ms), `their` (12/10/50 ms) | **do not use `then`** — median 10 ms is the alignment resolution, not a measurement |
| `en.u3.2.zh` | Making /ʒ/ | `production` | `vision`, `measure`, `garage` | the corpus has **2 tokens in 1 word** for /ʒ/ — needs the corpus growth |

### U3.3 — Affricates

How an affricate is made, how it is told from its fricative, and the two production targets.

| ID | Lesson | Type | Content | Notes |
| --- | --- | --- | --- | --- |
| `en.u3.3.artic` | A stop plus a release | `teach` | `PhonemeDef.release` holds the fricative release; the affricate is not one sound but a sequence with one target | — |
| `en.u3.3.pair` | Affricate vs its fricative | `perception` (choice) | /tʃ/~/ʃ/ (`church`~`sure`?), /dʒ/~/ʒ/ | corpus: CH 224, JH 172, SH 265, ZH 2 |
| `en.u3.3.produce` | Making /tʃ/ and /dʒ/ | `production` | `church`, `watch`, `judge`, `jump`, `badge` | the closure is scored, the release is a fricative |

### U3.4 — Nasals

The velum and the nose, the nasal pairs, and why final /n/ against /ŋ/ is the highest-value
contrast in the set.

| ID | Lesson | Type | Content | Notes |
| --- | --- | --- | --- | --- |
| `en.u3.4.artic` | The velum and the nose | `teach` | `velum` is an articulator in the engine; `PhonemeDef.nasal` marks the nasals | — |
| `en.u3.4.pair` | Telling the nasals | `perception` (choice) | /m/~/n/, /n/~/ŋ/ | corpus: M 761, N 2032, NG 276 |
| `en.u3.4.final` | Final /n/ vs /ŋ/ | `production` | `sin`~`sing`, `thin`~`thing`, `ban`~`bang` | **the** single highest-value L2 contrast for many first languages, and the reason /n/ and /ŋ/ need separate production lessons |
| `en.u3.4.velar` | /ŋ/ at the end | `production` | `sing`, `thing`, `long` | /ŋ/ never occurs word-initially in English — a phonotactic fact, not a corpus gap |

### U3.5 — Approximants and laterals

The four approximants and the lateral /l/, the /ɹ/-against-/l/ pair, and what makes each one
measurable.

| ID | Lesson | Type | Content | Notes |
| --- | --- | --- | --- | --- |
| `en.u3.5.artic` | The four approximants | `teach` | /ɹ/ /w/ /j/ plus the vocalic /ɝ/; and /l/, which is a **lateral**, not an approximant (`M::Lateral`, `inventory.rs:231`) | — |
| `en.u3.5.rl` | Telling /ɹ/ from /l/ | `perception` (choice) | `write`~`light` (R 13/9/90 ms σ28.7; L 12/10/80 ms σ18.5), `right`~`light` (R 10/10/70 ms; L 12/10/80 ms) — **both pairs are context-matched** (§4.2) | **duration cannot discriminate these** — the exercise is scored on the choice, and the duration reference is carried for display only |
| `en.u3.5.l` | Making /l/ first | `production` | `light` (pre-vocalic /l/, 12/10/80 ms σ18.5), `black` (10/8/65 ms), `leave` (6/6/75 ms) — **no coda /l/**: `all`, `well`, `fall` carry the coda /l/, are scored against a coda reference, and belong to the /ɹ/-substitution coaching, not to this drill (§4.2) | /l/ is easier than /ɹ/ for most L1 backgrounds; teaching it first is the standard move |
| `en.u3.5.r` | Making /ɹ/ | `production` | `write`, `right` (10/10/70 ms σ17.2), `road` (13/11/100 ms σ30.8), `bring` (8/6/35 ms) — **no rhotic finals**: `are`, `shore`, `air`, `here` are r-coloured vowels, not the consonantal /ɹ/, and a learner who makes a clean consonantal /ɹ/ in them has produced the wrong segment (§4.2) | /ɹ/ has **no constriction area**, so the coaching text names articulators and centimetres and never an area: tip back and bunched (`ttCurl` 0.85), lips protruded (`lipProt` 0.5) and spread (`lipWidth` 0.3), root retracted (`root` −0.6), tip at `ttX` 5.35 / `ttY` 9.35 — against /l/'s flat tip on the ridge (`ttX` 6.25, `ttY` 9.68) with the lateral channel open (`lateral` 1.0) |
| `en.u3.5.wj` | /w/~/v/ and the /r/-linking | `perception` (choice) | `wine`~`vine`, `west`~`vest`; and the /r/ that appears in "I said it" where there is no /r/ in the words | the /r/-linking belongs to stage 5 as well; introduce it here, teach it there |

### U3.6 — Aspiration and voicing

Voice onset time, and the three environments in which an aspirated stop is made.

| ID | Lesson | Type | Content | Notes |
| --- | --- | --- | --- | --- |
| `en.u3.6.vot` | Voice onset time | `teach` | the interval between the release and the onset of voicing; it is the primary cue for the stop contrasts, and it is *not* in the five sub-scores today | **no VOT measurement exists** — the scoring spec has no VOT dimension. This is a gap in the spec, not just the code |
| `en.u3.6.produce` | Aspirating /p/ /t/ /k/ | `production` | three environments: word-initial, after /s/, after a voiced sound | needs the alignment provider (**P6.2**) |

### U3.7 — The difficult contrasts, assembled

This unit is where the curriculum's priority order is decided per learner. It is a **re-orderable
set**, not a fixed sequence.

| ID | Lesson | Type | Content |
| --- | --- | --- | --- |
| `en.u3.7.set` | The priority contrast set | `perception` (choice) | /θ/~/s/, /ð/~/z/, /ɹ/~/l/, /v/~/w/, /æ/~/ɛ/, /ɪ/~/iː/, /n/~/ŋ/, and final-stops |
| `en.u3.7.final` | Final consonants | `production` | final devoicing and final deletion are the most common L2 segmental error patterns, and the corpus supports every final stop strongly (T final 1,230/23, D final 1,077/23, K final 370/23, P final 245/23, B final 16/14, G final 55/23) |

---

## 4.1 Confusability — the pairs are the curriculum

A lesson is not "about a sound". It is **about a sound and the sound it gets mistaken for**.

The
confusable set is therefore a first-class field, with the evidence attached, because it drives
three separate decisions: which pairs go in the perception exercise, which substitutions the
coaching text warns about, and the order lessons are taught in.

| Phone | Most-confused with | Perception evidence | Production evidence | Transfer evidence |
| --- | --- | --- | --- | --- |
| /ɹ/ | /l/ | Aoyama et al. (2008); Ingvalson et al. (2011) | Borden et al. (1983) — production and perception **diverge** for some learners | Steadman (1980); Avery & Ehrlich (1992) |
| /l/ | /ɹ/ | as above | as above | as above |
| /θ/ | /s/, /t/ | — | — | Steadman (1980) |
| /ð/ | /z/, /d/ | — | — | Steadman (1980); Han (2013) |
| /v/ | /w/ | — | — | Steadman (1980) |
| /æ/ | /ɛ/ | — | — | Steadman (1980); Avery & Ehrlich (1992) |
| /ɪ/ | /iː/ | — | — | Munro & Derwing (2005) |
| /n/ | /ŋ/ | — | — | Steadman (1980) |
| /ɪ/ | /i/ (reduced) | — | — | the engine's own reduction rule (`english.rs:78`) produces this confusion |

**Three things follow, and they are not optional.**

1. **The perception exercise for a phone is built from its confusable set.** The /ɹ/ lesson's
   perception exercise uses /l/ as the distractor — not a random distractor. That is the whole
   point of discrimination training: the learner learns the boundary that is actually failing for
   them.
2. **The coaching text names the likely substitution.** "Your /θ/ came out as /s/ — the tip of
   your tongue is behind your teeth and the air is going over the side of it" is a different
   instruction from "your /θ/ was too short".
3. **The pairs come from the corpus, not from a textbook.** Every pair in §3 and §4 above was
   found by searching the TSP alignments for word pairs differing in exactly one phone with a
   usable reference on **both** sides. The pedagogical pairs in the current curriculum
   (`lat.md/product/curriculum.md`) and the corpus-supported pairs are not the same set — see
   §7.

> **The pair list has a defect, and §4.2 has the measurement.** The `are`~`all` pair below is
> **context-confounded**: `are` carries an r-coloured final /ɹ/ and `all` carries a post-vocalic
> coda /l/, so neither member contains the segment the lesson teaches. The corpus contains a
> context-matched replacement (`right`~`light`). Read §4.2 before building this lesson.

**And the asymmetry to respect.** Borden, Gerber & Milsark (1983) found that for Korean learners,
production errors and perceptual errors do not always coincide: *"in some cases, production
'errors' seem to parallel perceptual behavior and in other cases, they seem to be only a problem
in production."* A learner who **hears** /ɹ/ and /l/ apart but cannot **produce** /ɹ/ needs a
production lesson, not more perception practice. That is precisely why the ladder separates
`pair.identify` (step 3) from `sound.produce` (step 2): the platform can see which of the two is
failing and send the learner to the right one.

---

## 4.2 The words a learner is most likely to get wrong

A textbook's "common errors" list is a claim about learners. This corpus lets the question be
**measured** — but only in one direction, and the direction matters.

**What this corpus can and cannot tell us.** The TSP corpus is **native speakers only**. It
contains no learner errors, so it cannot tell us which words learners actually get wrong. It can
tell us something adjacent and defensible: **where the native target is least canonical and least
stable**. A word in which the native speakers themselves disagree, or in which the phone sits far
from that phone's own norm, is a word where a learner's attempt has the widest margin for
disagreement with a native model — because the native model is not a single thing there.

The learner-error data that a textbook carries comes from a different source: the per-L1
substitution tables (Steadman, 1980; Avery & Ehrlich, 1992). Those are **per-L1, not per-word**.
This section supplies the missing half — a **per-word risk lexicon** — and it must be used
together with the L1 tables, not instead of them.

### The measure

For each (phone, word) cell, against that phone's corpus-wide reference:

```
dev    = ( median duration of the phone in this word − median duration of the phone ) / IQR(phone)
spread = IQR of the phone in this word / IQR(phone)
```

`dev` is a robust z-score in the phone's own IQR units. `spread` is how much the native speakers
disagree with one another about that word. A cell enters the lexicon only with **n ≥ 3 tokens and
≥ 3 speakers**, the same floor the coverage matrix uses.

The phone references these are computed against (all 23 speakers):

| Phone | median | IQR | tokens | | Phone | median | IQR | tokens |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| /ɹ/ | 60 ms | 50 | 1,813 | | /t/ | 80 ms | 50 | 2,520 |
| /l/ | 70 ms | 50 | 1,581 | | /s/ | 110 ms | 60 | 1,843 |
| /æ/ | 120 ms | 70 | 841 | | /ð/ | 40 ms | 10 | 1,661 |
| /ɛ/ | 80 ms | 50 | 812 | | /d/ | 60 ms | 40 | 1,646 |
| /ɪ/ | 60 ms | 30 | 1,564 | | /z/ | 80 ms | 50 | 1,062 |
| /iː/ | 90 ms | 60 | 1,020 | | /θ/ | 100 ms | 65 | 275 |

### Mechanism 1 — At the end of an utterance the phone is not the phone

Every word-final phone splits by **what follows it across the word boundary**, and the split is
larger than the phone's own spread. For /t/ the split is 2.7×.

| /t/ | n / speakers | median |
| --- | --- | --- |
| before a pause (end of utterance) | 191 / 23 | **160 ms** |
| before /iː/ | 67 / 23 | 80 ms |
| before /eɪ/ | 50 / 21 | 115 ms |
| before /s/ | 197 / 23 | **60 ms** |
| before /ð/ | 124 / 23 | **60 ms** |

The same split holds across the board: /s/ 200 ms at an utterance end against 90 ms before /t/;
/z/ 180 against 70; /ɹ/ 165 against 50–90; /l/ 150 against 50–100; /θ/ 205 against 45–90.

**This is the most consequential finding in this section.** The phone-level reference is a
**mixture of two populations**, and a learner is currently scored against the mixture. A learner
who says "night" correctly — with the released, glottalised /t/ that American English uses at a
pause — is measured against a distribution whose median comes mostly from /t/ before a consonant,
where the /t/ is unreleased. The learner is marked down for sounding native.

**Consequence for the scoring spec:** the reference must be split by **utterance context**
(`final+pause`, `final+consonant`, `final+vowel`, `medial`, `initial`), not only by word
position. §6's coverage matrix, which counts phone × position, is not fine-grained enough.

### Mechanism 2 — The rhotic is two segments, and the corpus labels them three ways

The /ɹ/ after a vowel in American English is the **offglide of an r-coloured vowel**, not the
consonantal /ɹ/ of "right". The corpus separates them — but it does not do so consistently, and
the engine disagrees with it.

| as the corpus labels it | n | median | IQR |
| --- | --- | --- | --- |
| /R/ preceded by a consonant — "right", "bring", "road" | 1,026 | **50 ms** | 30 |
| /R/ preceded by a vowel — the r-coloured offglide | 787 | 80 ms | 50 |
| `ER` — the rhotic vowel as its own phoneme | 768 | 90 ms | 70 |
| **all /R/-labelled tokens** — the row in the phone table above | 1,813 | 60 ms | 50 |

**The same tokens, partitioned by word position instead of by preceding segment.** The table above
splits /ɹ/ by what comes *before* it; the split that decides a drill word is where it sits *in*
the word. Both are partitions of the same 1,813 tokens.

| position in the word | n | median |
| --- | --- | --- |
| word-initial | 304 | 90 ms |
| word-medial — the consonantal /ɹ/ of "right", "bring" | 1,150 | 50 ms |
| word-final after a vowel | 359 | 80 ms |
| — of which at an utterance end | 66 | **165 ms** |

The utterance-end row is a **subset** of the word-final row, not a fourth class: 66 of the 359
word-final tokens sit at the end of the utterance, and they are the long ones (165 ms against the
word-final class's 80 ms). A drill word for the /ɹ/ lesson has to be consonantal *and* word-medial,
which excludes all 359 word-final tokens — the 66 included.

The r-coloured finals run 2.5–3× the consonantal median: `shore` 180 ms (6t/6s), `floor` 165
(12t/12s), `fire` 165 (4t/4s), `air` 160 (12t/10s), `year` 155 (4t/4s), `here` 150 (8t/8s),
`chair` 145 (8t/8s), `cord` 130 (5t/3s).

**Three consequences, and the first one corrects a number in this document.**

1. **The /ɹ/ row in the phone reference table is the wrong reference for the /ɹ/ lesson.** It pools
   the consonantal /ɹ/ (n = 1,026, median 50 ms) with the r-coloured offglide (n = 787, median
   80 ms), which **inflates the median by +20%** against the consonantal subset. The /ɹ/ lesson's
   reference is the consonantal subset: **n = 1,026, median 50 ms, IQR 30 ms**.

2. **The corpus transcribes eleven words *both* ways** — 219 tokens in all. `are` is `AA R` in 31
   tokens and `ER` in 20; `for` is `F R ER` in 39, `F ER` in 24 and `F AO R` in 4; `fire` is
   `F AY ER` in 6 and `F AY R` in 4; and so on for `water`, `your`, `or`, `before`, `where`,
   `sour`, `lawyer`, `endure`. The aligner cannot decide whether these words end in a consonantal
   /ɹ/ or in a rhotic vowel, **for the same word**. `are` has 21 speakers, but only **17** produced
   an explicit /ɹ/ — the other four are in the `ER` half.

3. **The engine's own path disagrees with the corpus.** `english.rs:19` maps ARPAbet `ER` → `ɝ`,
   and `ɝ` is a calibrated vowel with formants (`vowel_data.rs:59`, `durations.rs:46`). But the
   *spelling* rules for these very words emit vowel + consonantal /ɹ/ — `english.rs:419` gives
   `("","or","","ɔ ɹ")` and `("","ar","","ɑ ɹ")` — and `apply_allophones` (`english.rs:325`) has
   no r-colouring step; its only allophones are /t d/ flapping and coda /l/ → /ɫ/. So the app
   renders "shore" as `ʃ ɔ ɹ` and "are" as `ɑ ɹ`, and never as `ɝ`, even though `ɝ` is in the
   inventory.

**Consequences:** `shore` is **not a drill word for the /ɹ/ lesson** — a learner who produces a
clean consonantal /ɹ/ in "shore" has produced the wrong segment. These words belong to a **vowel**
lesson. The /ɹ/ lesson's word set must contain **no r-coloured finals**, and must additionally
exclude the eleven words the corpus labels both ways, because for those the corpus cannot say
which segmentation the learner should produce.

**And the engine already implements the distinction the corpus's phone table does not.** The coda
/l/ → /ɫ/ allophone (`english.rs:345`) is exactly Mechanism 3 below: the engine treats coda /l/ as
a different segment from pre-vocalic /l/, while the corpus's phone-level reference pools them.
So the fix is not "make the engine smarter" — it is **split the corpus reference so it matches
what the engine already does**.

### Mechanism 3 — The coda /l/ is not the /l/ of "light"

The pre-vocalic /l/ of "light" (80 ms) and the post-vocalic coda /l/ of "well" (150 ms) are
different segments.

The coda /l/ is exactly where learners substitute /ɹ/ — "well" → "wer",
"feel" → "fear" — and the corpus says it is also where **native speakers are least consistent**:

**The position partition, stated precisely** — because two of these numbers are routinely quoted
under the wrong label:

| /l/ position | n | median |
| --- | --- | --- |
| word-initial, before a vowel — the /l/ of "light" | 342 | 90 ms |
| word-final, after a vowel — the /l/ of "well" | 443 | 80 ms |
| — of which at an utterance end | 81 | **150 ms** |
| any pre-vocalic /l/, in any word position | 827 | 70 ms |
| any coda /l/ after a vowel, in any word position | 828 | 80 ms |

Two cautions. The utterance-end row is a **subset** of the word-final row — 81 of the 443, and
they are the long ones — not a separate class. And "pre-vocalic /l/" and "coda /l/ after a vowel"
name the *whole* classes (827 and 828), so quoting 342 or 443 as "the pre-vocalic /l/" understates
the class by half: 342 and 443 are the **word-initial** and **word-final** halves. They are the
right numbers for a drill word, because a drill word sits in one position or the other.

The medians do not separate the two cleanly — 90 ms against 80 ms, with the coda /l/ class
carrying an IQR of 162.5 ms in `pole` alone. The separation is a **segment** argument, not a
duration argument, and the app must never tell a learner that their coda /l/ was wrong on duration
alone.

| word | /l/ median | n / speakers | IQR (spread × the /l/ IQR) |
| --- | --- | --- | --- |
| `fall` | 195 ms | 6 / 6 | 107.5 (×2.15) |
| `well` | 150 ms | 10 / 6 | 55 (×1.10) |
| `skill` | 145 ms | 4 / 4 | 42.5 (×0.85) |
| `pole` | 135 ms | 4 / 4 | **162.5 (×3.25)** |
| `nail` | 130 ms | 4 / 4 | 27.5 (×0.55) |
| `hole` | 125 ms | 10 / 10 | 87.5 (×1.75) |
| `smile` | 120 ms | 4 / 4 | 47.5 (×0.95) |
| `bell` | 115 ms | 6 / 6 | 60 (×1.20) |
| `wall` | 100 ms | 19 / 15 | **110 (×2.20)** |

`pole` and `wall` have an IQR more than twice the phone's own — the native speakers do not agree
with each other about these words. **That is the definition of a word where a learner will be told
they are wrong for saying something normal.**

**Consequence:** the /ɹ/-vs-/l/ production lesson must score the coda /l/ against a **coda /l/**
reference, never against the phone-wide one. And a lesson must never claim a coda /l/ was
"wrong" on duration alone.

### Mechanism 4 — The function word is reduced, and the reduction is the target

| word | phone | in this word | the phone's own median |
| --- | --- | --- | --- |
| `and` | /æ/ | 60 ms (118t / 22s) | 120 ms |
| `as` | /æ/ | 55 ms (12t / 8s) | 120 ms |
| `had` | /æ/ | 60 ms (11t / 5s) | 120 ms |
| `than` | /æ/ | 50 ms (3t / 3s) | 120 ms |
| `its` | /s/ | 40 ms (13t / 9s) | 110 ms |
| `gets` | /s/ | 40 ms (3t / 3s) | 110 ms |
| `then` | /ð/ | 10 ms (5t / 5s) | 40 ms — unmeasurable, see F-2 |

A learner who says "and" with the full /æ/ is right, and a learner who says it with the reduced
/æ/ is right too. The reference has to be the reduced one, or the exercise marks the reduced
(and therefore natural) attempt as wrong.

### Mechanism 5 — A long consonant lengthens the vowel after it

/ɪ/ has the tightest distribution in the whole inventory: median 60 ms, **IQR 30 ms**.

After /ŋ/ or
/ʃ/ it roughly doubles: `ink` 130 ms (8t/8s, dev +2.33), `inches` 115 (8t/4s), `dish` 110 (4t/4s),
`skill` 105 (4t/4s), `fish` 95 (8t/6s), `wind` 95 (12t/12s), `things` 95 (4t/4s), `ring` 90 (7t/7s).

**Consequence:** the /ɪ/ lesson's word set has to say which consonant precedes the /ɪ/, because that
is what sets the target. `fish` and `wind` are not the same target as `it`.

### The lexicon, and what a lesson does with each entry

The per-word risk lexicon: the words the native speakers themselves find unstable, and what a
lesson must do with each of them.

| Focus | Words | Kind of hard | What the lesson must do |
| --- | --- | --- | --- |
| /ɹ/ | `shore` `floor` `fire` `air` `year` `here` `chair` `cord` | rhotic vowel, not the consonant | **exclude from the /ɹ/ lesson**; move to the vowel lesson |
| /l/ | `fall` `well` `skill` `pole` `nail` `hole` `smile` `bell` `wall` | coda /l/, unstable, and the /ɹ/-substitution zone | score against a **coda** reference; never judge on duration alone; name the expected substitution |
| /t/ | `debt` `feet` `mat` `night` `fight` `tall` `colt` `crate` `shirt` | utterance-final and released | use a **final+pause** reference, or move the word into a phrase where a consonant follows |
| /s/ | `base` `grass` `mouse` `house` `grace` `case` `slipped` | utterance-final, long | use a **final+pause** reference |
| /s/ | `its` `gets` | devoiced before a voiced consonant; short | score against a **pre-voiced** reference, or exclude |
| /æ/ | `bag` `sad` `fans` `crash` `sand` | long, pre-consonantal | use a **pre-consonant** reference |
| /æ/ | `and` `as` `had` `than` | reduced function word | the reduction **is** the target; never score the full form as correct-only |
| /ɪ/ | `ink` `inches` `dish` `skill` `fish` `wind` `ring` `things` | lengthened after a long consonant | declare the preceding consonant; use a context reference |
| /θ/ | `month` `health` `third` `cloth` `three` | utterance-final, long | use a **final+pause** reference |
| /θ/ | `with` | short, before a voiced consonant (60 ms, 84t/21s) | use a **pre-voiced** reference |
| /ð/ | `then` | 10 ms — alignment resolution | **not measurable**; see F-2 |
| /ɹ/ vs /l/ | `are` `all` | **context-confounded pair** | **replace the pair** — see below |
| /ɹ/ | `are` `for` `fire` `water` `your` `or` `before` `where` `sour` `lawyer` `endure` | the corpus transcribes these **both** ways — consonantal /ɹ/ in some recordings, `ER` in others (219 tokens) | **exclude from the /ɹ/ lesson** — the corpus cannot say which segmentation the learner should produce |

### The pair-list defect, and the replacement

Mechanism 2 and Mechanism 3 together invalidate one of the three pairs the /ɹ/-vs-/l/ lesson
currently uses.

| Pair | Member 1 | Member 2 | Verdict |
| --- | --- | --- | --- |
| `write` ~ `light` | /ɹ/ 90 ms (13t/9s), **consonantal** | /l/ 80 ms (12t/10s), **pre-vocalic** | **context-matched** — keep |
| `are` ~ `all` | /ɹ/ 50 ms (31t/17s), **r-coloured final** | /l/ 60 ms (13t/13s), **coda after a vowel** | **confounded** — both members carry the rhotic/dark-l effect, neither carries the segment being taught |
| `rare` ~ `red` | /ɹ/ **r-coloured** | /d/ | **confounded** — varies the /ð/~/d/ contrast *and* consonantal-vs-rhotic /ɹ/ at once |

The corpus contains a context-matched replacement, with usable references on both sides:

| Pair | Differing phone | Context | median | n / speakers |
| --- | --- | --- | --- | --- |
| `right` | /ɹ/ | consonantal, after /t/ | 70 ms | 10 / 10 |
| `light` | /l/ | pre-vocalic | 80 ms | 12 / 10 |

**The fix: replace `are`~`all` with `right`~`light`, and move `are`~`all` into the vowel lesson**,
where the rhotic vowel belongs. `write`~`light` stays as the second pair. This is a change to
[[lat.md/product/learning-path]] §5 as well as to §3.7 and §4.1 here.

### What this section is for

What §4.2 is for: a word-set filter for the production lessons, a requirement on the scoring
spec, and the per-word half of the error picture.

1. **A word-set filter for the production lessons.** Every focus phone's word set must pass this
   filter: no r-coloured finals in the /ɹ/ lesson, no coda /l/ scored against a phone-wide
   reference, no function word scored against an unreduced reference.
2. **A requirement on the scoring spec** — split the reference by utterance context
   (Mechanism 1), not only by word position.
3. **The per-word half of the error picture**, to be joined with the per-L1 substitution tables
   from Steadman (1980) and Avery & Ehrlich (1992), which this corpus cannot replace.

---

## 5. Stages 4–8

Stages 4 to 8: words and syllables, connected speech, sentence-level pronunciation, fluency,
and real-world communication.

### Stage 4 — Words and syllables

**Graph stage:** 4. **Scored:** yes.

| ID | Lesson | Type | Content | Blocked on |
| --- | --- | --- | --- | --- |
| `en.u4.1.structure` | English syllable structure | `teach` | onset-maximalism, the allowed onset clusters, the coda restrictions; the engine's `syllables.rs` computes this and the app never calls it | — |
| `en.u4.1.view` | Seeing the syllable | `production` | the app's syllable view | **no syllable view exists** (`lat.md/research/platform-gap`) |
| `en.u4.2.stress` | Where the stress goes | `teach` | CMUdict's stress marks; the plan carries `stress` on each segment and the drill UI never reads it | — |
| `en.u4.2.produce` | Placing the stress | `production` | 2- and 3-syllable words; the stress peak is the measurable, and the F0 contour is what shows it | **no stress display, no prosody provider** (**P6.5**) |
| `en.u4.3.rules` | Stress-placement rules | `teach` | the `-ity` / `-ic` / `-ical` families; the two-syllable rules | — |
| `en.u4.4.unstressed` | The reduced syllable | `production` | the engine already reduces unstressed vowels, so **the target audio is already reduced** — the learner is imitating the reduced form whether or not they know it | the reduction is the *target*, not a defect of it |

### Stage 5 — Connected speech

**Graph stage:** 5. **Scored:** yes.

> **Caution for the whole stage.** Linking, assimilation and elision are, in part, **transcription
> conventions** rather than discrete acoustic events. The honest position for an app that scores
> against native reference distributions: teach what is acoustically measurable, and do not present
> a convention as if it were a measurable category. The research basis for each item is in
> [[lat.md/product/learning-path]] §10 and in the sources below.

| ID | Lesson | Type | Content | Measurement | Blocked on |
| --- | --- | --- | --- | --- | --- |
| `en.u5.1.link` | Linking across words | `teach` | consonant–vowel liaison; the /ɹ/ that appears before a vowel where the spelling has none | F2 amplitude and nasalisation at the boundary; the /ɹ/-linking is audible as a low F3 | — |
| `en.u5.1.perceive` | Hearing the link | `perception` (choice) | real-speech stimuli, not synthesised ones — the corpus is real speech | — |
| `en.u5.2.assim` | Assimilation | `teach` | place assimilation (/t/ + /j/ → /tʃ/), voicing assimilation, nasalisation before nasals | spectral change at the boundary | — |
| `en.u5.3.elide` | Elision | `teach` | /h/-elision, /t/-deletion, schwa deletion — and the honest caveat that these are largely transcription conventions | *no reliable measurement*; teach, do not score | — |
| `en.u5.4.contract` | Contractions and reductions | `teach` | *I'm*, *you're*, *gonna*; the "relaxed" forms | — | — |
| `en.u5.4.produce` | Reduced forms in a phrase | `production` | a two-word phrase where the second word's vowel reduces | F2/F3 target undershoot against the native distribution | needs **P6.5** |

### Stage 6 — Sentence-level pronunciation

**Graph stage:** 5 (the graph has no separate sentence stage). **Scored:** yes, prosody only.

| ID | Lesson | Type | Content | Measurement | Blocked on |
| --- | --- | --- | --- | --- | --- |
| `en.u6.1.stress` | Sentence stress | `teach` | nuclear stress, focus, the stress peak | F0 contour via YIN; stress-peak position and depth | **P6.5** |
| `en.u6.1.produce` | Putting the stress in the right place | `production` | a two-focus sentence | contour correlation + peak-position error (the `prosody` sub-score, `lat.md/specs/scoring-spec`) | **P6.5** |
| `en.u6.2.rhythm` | Rhythm | `teach` | stress-timed rhythm; the metric-vs-phonemic-foot debate; the variability literature's critique of the two-type typology | inter-stress interval variability vs the native distribution | **P6.5** |
| `en.u6.2.produce` | Keeping the rhythm | `production` | a four-beat sentence | interval variability against the native band | **P6.5** |
| `en.u6.3.intonation` | Intonation | `teach` | the pitch accent; the engine has an `Intonation` enum and `PlanOptions.accent`, and neither reaches the contract | F0 contour shape against the target's own contour | **P6.5**; the contract needs a prosodic slot (**C6**) |
| `en.u6.4.thought` | Thought groups and pausing | `teach` | prosodic phrasing; where the pauses belong | pause position and duration against the native distribution | **P6.5** |

### Stage 7 — Fluency and spontaneous speech

**Graph stage:** 6. **Scored:** yes, but through the rubric and the intelligibility figure — **not**
through the five sub-scores.

> The `intelligibility` field is separate from the five sub-scores by contract (**P1.7**), and
> P6.6 requires a test asserting it is never summed into the totals. Stage 7 is where that rule
> gets exercised hardest.

| ID | Lesson | Type | Content | Measurement | Blocked on |
| --- | --- | --- | --- | --- | --- |
| `en.u7.1.shadow` | Shadowing | `application` | repeat a native recording over the top of it, in real time | rate, consistency, and the phone-level scores where alignment succeeds | **P3.4** |
| `en.u7.1.shadow_slow` | Shadowing slowly | `application` | the same at 0.75 of the planned rate — **the engine re-renders at the lower rate rather than resampling**, so the voice keeps its pitch (`lat.md/specs/target-spec` §The speaking rate). This is the app's single most valuable speaking feature and it already works | — |
| `en.u7.2.read` | Reading aloud | `application` | a paragraph | speech rate, pause distribution, phonemes per second, plus the phone scores | **P3.4** |
| `en.u7.3.retell` | Retelling | `application` | retell a short text from memory | the same fluency measures, plus intelligibility | **P3.4** |
| `en.u7.4.spontaneous` | Spontaneous responses | `application` | answer an open prompt | rubric + intelligibility, kept out of the totals | **P3.4**; a rubric format does not exist |

### Stage 8 — Real-world communication

**Graph stage:** 6. **Scored:** yes, through the rubric only.

This stage is where the app stops being a pronunciation drill and starts being a pronunciation
*tool for a purpose*. The rules that follow from the graph:

- **No single "how good is your English" number.** `lat.md/product/intent` puts a general
  assessment product out of scope. Each exercise here reports the dimensions it measured and
  names what it did not.
- **Intelligibility is the headline, and it is not a sub-score.** It is the answer to "did it
  work?" — and it is reported separately.
- **The rubric is the teacher's instrument, not the model's.** It is authored content, in the
  lesson package, and it is where a human's judgement enters the product.

| ID | Lesson | Type | Content | Rubric dimensions | Blocked on |
| --- | --- | --- | --- | --- | --- |
| `en.u8.1.scripted` | A scripted conversation | `application` | two turns, prepared | intelligibility, phone scores on the words the lesson introduced | **P3.4** |
| `en.u8.1.unscripted` | An unscripted turn | `application` | one turn, not prepared | the same, plus fluency | **P3.4** |
| `en.u8.2.talk` | A one-minute talk | `application` | prepared content, delivered | intelligibility, stress placement, rhythm | **P6.5**, **P3.4** |
| `en.u8.3.discuss` | A discussion | `application` | disagreeing, clarifying, taking a turn | turn management, repair, intelligibility | **P3.4** |
| `en.u8.4.interview` | An interview | `application` | a question under time pressure | intelligibility, rate, fluency | **P3.4** |
| `en.u8.5.opinion` | Expressing an opinion | `application` | stance marking, hedging, intonation that carries the stance | prosody, intelligibility | **P6.5** |

---

## 5.1 The spelling strand — predicting a word you have not met

The curriculum above teaches sounds. A **parallel strand** teaches the route from the letters to
the sound, so that a learner who meets a new word can predict how to say it.

It is a strand and not a ninth stage: spelling is a second axis on the same phones, and the app's
stage list should not grow for it. The full specification, with the measured evidence, is in
[[lat.md/product/spelling-strand]].

### The short version

The spelling strand in six rows: why it exists, what it is, the headline measurement, the
lesson it makes possible, what it needs and what it costs.

| | |
| --- | --- |
| **Why** | The app already makes a spelling prediction for any word the dictionary does not have — the engine's `letter_to_sound` fallback, 90 rules with context (`english.rs:411-428`, `:465-504`). A learner who learns those rules can predict the app. And a learner who has never seen "thought" still has the letters. |
| **What it is** | 4 spelling sub-lessons per phone (identify → read → write → **transfer**), plus 7 cross-phone pattern-family units (`-tion`/`-sion`/`-ture`, silent letters, the vowel families, `c`/`g`, `y`, inflection, morphology). |
| **The headline measurement** | The engine's 90-rule fallback matches CMUdict's exact phone sequence for **15.3 %** of 124,893 words (62.5 % on phone count), **61.2 %** on a curated sample of 152 word slots in 35 pattern families, and **60.3 %** on the 116-word curated table in [[lat.md/product/spelling-strand]]. It is a good fallback and a bad teaching system. |
| **The lesson it makes possible** | *Your prediction · the app's rule · the dictionary's answer* — three-way, side by side. The app shows its own rule as a **guess**, because the app's rule is a guess. |
| **What it needs** | One new command exposing the rule that fired and the character span it covered (small), and one change to the word path: use the engine's own rules for out-of-vocabulary words instead of eSpeak, because eSpeak's output is not inventory-safe (`lat.md/research/environment`) while the engine's rules are — and are teachable. |
| **What it costs** | Almost nothing in the corpus. The `spell.transfer` step needs **no reference data at all** — it compares the learner's prediction with the app's. It is the cheapest content in the app and the only exercise that tests a rule rather than a word. |

---

## 6. What the corpus can and cannot back

The full curriculum's content is bounded by the reference data, so this is the coverage matrix.

Everything below is computed from `vendor/chimera-vocal-synth/tools/tsp/alignment.tsv.gz`
(45,510 rows: 10,956 word segments and 34,554 phone segments, 1,374 recordings, 23 speakers,
1,883 word types).

**One convention, because it changes how every "speakers" figure in this document reads.** The
corpus's speaker column is a **group** code — `FA`–`FL` and `MA`–`ML`, 23 of them — and each group
covers **six individual voices**, 138 in all. Every speaker count in this document is therefore a
**group** count. Group counts are always ≤ individual counts, so the `speakers ≥ 5` gate in the
coverage matrix is conservative: a word said by three groups was said by at least three voices,
usually more. The per-word counts in [[lat.md/product/learning-path]] §5 are group counts on the same
convention.

### Per phone

The phone-level coverage: which of the 39 phones have a usable reference, and the one that
does not.

| | Count |
| --- | --- |
| ARPAbet phones with a usable reference (n ≥ 6, speakers ≥ 5) | **38 of 39** |
| The exception | **ZH /ʒ/** — 2 tokens, 2 speakers, 1 word |

### Per phone × word position

The scoring spec's duration norm is "the native per-phone duration distribution for that phone in
that word position", so the real unit of coverage is the bucket, not the phone.

| | Count |
| --- | --- |
| Buckets (39 phones × initial/medial/final) with a usable reference | **102 of 117** |
| Buckets that fail because **English phonotactics** forbid the phone there | 13 |
| Buckets that fail because the **corpus is too small** | 4 |

The 15 failures, with the reason:

| Phone | Position | Tokens | Speakers | Reason |
| --- | --- | --- | --- | --- |
| AE | final | 0 | 0 | /æ/ never ends an English word |
| EH | final | 0 | 0 | /ɛ/ never ends an English word |
| HH | medial | 0 | 0 | /h/ is always word-initial |
| HH | final | 0 | 0 | /h/ is always word-initial |
| NG | initial | 0 | 0 | /ŋ/ is never word-initial |
| UH | initial | 0 | 0 | /ʊ/ is never word-initial |
| UH | final | 0 | 0 | /ʊ/ never ends an English word |
| UW | initial | 0 | 0 | /uː/ never starts an English word |
| W | final | 0 | 0 | /w/ never ends an English word |
| Y | final | 0 | 0 | /j/ never ends an English word |
| ZH | initial | 0 | 0 | /ʒ/ is never word-initial |
| ZH | final | 0 | 0 | /ʒ/ never ends an English word |
| AO | final | 2 | 2 | **corpus too small** |
| OY | initial | 2 | 2 | **corpus too small** |
| ZH | medial | 2 | 2 | **corpus too small** |

**This is the key structural finding of the whole curriculum, and it is a good one.** Thirteen of
the fifteen gaps are not corpus weakness — they are English phonotactics, and no corpus will ever
fill them. The curriculum must therefore *not* plan for them: a lesson that teaches /æ/ in
word-final position is teaching something English does not have.

Only four buckets need a bigger corpus: /ɔ/ word-final, /ɔɪ/ word-initial, /ʒ/ anywhere, and
/ʒ/ word-medial.

### Where the corpus does bite: **words, not phones**

The phone-level coverage is excellent. The **word-level** coverage is not, and that is what
constrains the lessons:

- 1,883 word types exist. For the focus phone in a specific word, the reference is the number of
  speakers who said *that word*.
- The v1 drill set fails this badly: `about` n = 2, `think` n = 2, `sink` n = 2, `load` n = 2;
  `buttercup`, `den`, `bed` are absent entirely.
- The **best** word references are the function words (`the` 1,222 schwa tokens / 23 speakers;
  `the` /ð/ 1,423 tokens / 23 speakers) and the common content words (`write` /ɹ/ 13/9;
  `light` /l/ 12/10; `man` /æ/ 14/10; `men` /ɛ/ 12/11; `ship` /ɪ/ 12/10).

### The corpus growth schedule

The corpora that would grow the reference data, what each one unlocks, and the licence each
one carries.

| Phase | Corpus | What it unlocks | Licence |
| --- | --- | --- | --- |
| v1 | TSP (current) | 38/39 phones, 102/117 buckets, the six focus phones, ~90 lessons of stages 1–4 | BSD |
| P3 / T5 | VCTK | speaker counts per word above 23; accented-English norms | ODC-BY 1.0 |
| P3 / T5 | CMU Arctic | broader word and position coverage | free |
| P4 | Common Voice | accent metadata per speaker; a legally clean L1 prior | **CC0** |
| P4 | EdAcc (2025) | international accents with linguistic-background profiles | CC BY-SA |
| P4 | L2-ARCTIC | 24 L2 speakers across 11 L1s, **the same Harvard sentences** — directly comparable to TSP | LDC; **a commercial licence must be negotiated** |
| later | IPAPACK++ | 17k hours, IPA phone transcriptions at scale | mixed per source |
| ✗ | RAVDESS, CORAAL, Speech Accent Archive | — | **CC BY-NC-SA — not commercially usable** |

**A legal constraint that shapes a future feature, not a lesson.**

Inferring a speaker's first
language from their voice is a special-category inference under GDPR Art. 9, and Annex III(1) of
the AI Act treats biometric categorisation as high-risk. **The learner's L1 should be
self-declared, never inferred from their audio.**

---

## 7. The v1 slice — six focus phones and the words that can be scored

v1 is the part of this curriculum the reference corpus can carry end to end: six focus phones,
each with a word set that has a native reference, each with a contrast the corpus can score.

The
measurements in §6 changed four things about how v1 was originally scoped. They are applied here
rather than listed as disagreements.

### 7.1 The six focus phones

| Focus | Target IPA | Why it is in v1 | Corpus-backed contrast |
| --- | --- | --- | --- |
| schwa | /ə/ | the most frequent English vowel and the most common L2 target; present in nearly every multi-syllable word | within-word: `the` schwa (1,222/23/40 ms) ~ `the` STRUT (105/20/50 ms) |
| near-close front unrounded | /ɪ/ | routinely confused with /iː/ | **none** — see §7.4 |
| voiceless dental fricative | /θ/ | commonly substituted with /s/ or /f/ | `three` ~ `tree` (TH 12/12/125 ms ~ T 6/6/125 ms) |
| voiced dental fricative | /ð/ | commonly substituted with /z/ or /d/ | `the` ~ `to` (DH 1,423/23/40 ms ~ T 236/23/70 ms) |
| alveolar approximant | /ɹ/ | commonly substituted with /l/ | `light` ~ `right` (L 12/10/80 ms ~ R 10/10/70 ms) |
| open-mid front unrounded | /æ/ | vowel-length confusion | `man` ~ `men` (AE 14/10/170 ms ~ EH 12/11/110 ms) |

Six sounds is enough to prove the pipeline end to end — synthesis, capture, alignment, scoring,
visuals — before any content investment beyond the pilot set.

### 7.2 What the measurements changed

| # | The original scope said | The measurement said | What v1 does now |
| --- | --- | --- | --- |
| 1 | the drill words are `about`, `buttercup`, `ship`, `sheep`, `think`, `sink`, `then`, `den`, `right`, `light`, `road`, `load`, `bad`, `bed`, `man`, `men` | three of them are absent from the corpus and four more have n = 2 | the word set is rebuilt per phone from the measured cells — §7.3 |
| 2 | the /ə/ ~ /ʌ/ contrast is the flagship, as a word pair | no word *pair* differs only in schwa-vs-STRUT | the contrast is taught **within a word** (`the`, `of`), where both halves have a native reference — §7.4 |
| 3 | `/ð/` is a v1 focus phone with `then` as its word | `/ð/` in `then` has a median duration of 10 ms — the alignment's resolution, not a measurement | the usable `/ð/` reference is `the` (1,423 tokens / 23 speakers / 40 ms) and `that` (28/17/50 ms) |
| 4 | the curriculum is "small enough that every phoneme has a native-speaker norm behind it" | true at the **phone** level (38 of 39) and false at the **word** level, which is what the lessons use | every word in a lesson is checked against the corpus cell it needs, and a word with no cell is not in the lesson |

None of these is a disagreement about method. They are disagreements about which words and which
contrasts the method can carry, and the measurements settle them.

### 7.3 The v1 word set

Every word below has a corpus cell of at least **3 tokens from at least 3 speakers**. The figures
are the measured cell: n / speakers / median duration. The schwa row counts `AH0` only, because
`AH1` is the STRUT vowel and not the schwa.

| Focus | Words |
| --- | --- |
| /ə/ | `the` (1,222/23/40 ms), `a` (402/23/60 ms), `of` (212/23/50 ms), `to` (176/23/40 ms), `was` (126/23/40 ms), `and` (105/23/50 ms), `into` (26/16/40 ms), `than` (20/12/50 ms), `along` (12/12/65 ms) |
| /ɪ/ | `in` (169/23/60 ms), `is` (155/23/70 ms), `with` (103/21/40 ms), `it` (71/23/60 ms), `his` (47/21/50 ms), `this` (27/15/60 ms), `thin` (18/12/80 ms), `him` (16/14/60 ms), `clear` (14/12/75 ms), `its` (13/9/50 ms), `ship` (12/10/80 ms), `wind` (12/12/95 ms) |
| /θ/ | `with` (84/21/60 ms), `thin` (18/12/120 ms), `both` (14/13/110 ms), `three` (12/12/125 ms), `third` (12/8/130 ms), `through` (10/8/115 ms), `thick` (8/6/140 ms) |
| /ð/ | `the` (1,423/23/40 ms), `they` (31/13/50 ms), `that` (28/17/50 ms), `there` (21/15/50 ms) |
| /ɹ/ | `write` (13/9/90 ms), `road` (13/11/100 ms), `right` (10/10/70 ms) |
| /l/ (for the /ɹ/ contrast) | `light` (12/10/80 ms), `lack` (8/7/90 ms) |
| /æ/ | `man` (14/10/170 ms), `cat` (10/8/135 ms), `bad` (8/6/140 ms) |
| /ɛ/ (for the /æ/ contrast) | `men` (12/11/110 ms), `red` (19/13/90 ms), `ten` (10/10/90 ms) |

Words that are **not** in v1, and why:

| Word | Why it is out |
| --- | --- |
| `buttercup`, `den`, `bed` | absent from the corpus — no cell at all |
| `about`, `think`, `sink`, `load` | n = 2 from 2 speakers, below the floor; `think`'s cell is 2 tokens at a 145 ms median |
| `then` | present and frequent enough to appear, but its `/ð/` median is 10 ms — the alignment's resolution, not a measurement, so it cannot serve as a duration reference |
| `will` | 40 tokens from 17 speakers, but its schwa median is also 10 ms, for the same reason |
| `sheep` | its vowel is `IY`, not `IH`, so it is /iː/ material rather than /ɪ/ material — and its own `IY` cell is 4 tokens from 2 speakers, below the floor |

### 7.4 The contrasts the corpus backs, and the one it does not

Of the six focus phones, five have a corpus-backed contrast and one does not.

| Contrast | Pair | Support |
| --- | --- | --- |
| /ɹ/ ~ /l/ | `light` ~ `right` | L 12 tokens / 10 speakers / 80 ms ~ R 10/10/70 ms — **context-matched**: both are the pre-vocalic liquid, neither is an r-coloured offglide |
| /æ/ ~ /ɛ/ | `man` ~ `men` | AE 14/10/170 ms ~ EH 12/11/110 ms |
| /ð/ ~ /t/ | `the` ~ `to` | DH 1,423/23/40 ms ~ T 236/23/70 ms |
| /θ/ ~ /t/ | `three` ~ `tree` | TH 12/12/125 ms ~ T 6/6/125 ms |
| /ə/ ~ /ʌ/ | `the` schwa ~ `the` STRUT | AH0 1,222/23/40 ms ~ AH1 105/20/50 ms — **within-word** |

**The one that has no pair is /ɪ/ ~ /iː/.** The corpus contains no one-slot `IH`~`IY` pair with a
usable reference on both sides, and the classic `ship` ~ `sheep` does not qualify: `ship`'s `IH`
cell is 12 tokens from 10 speakers, but `sheep`'s `IY` cell is only 4 tokens from 2 speakers. So
the /ɪ/ unit is a **production** unit — the learner is scored on /ɪ/ in a supported word — and the
/ɪ/ ~ /iː/ discrimination is taught from the model's own renderings, with the lesson stating that
the exercise is not native-reference-backed. That is the same rule the schwa contrast needed
before F-5's within-word route was found.

### 7.5 Drill item structure

Each drill item is:

| Field | Value | Source |
| --- | --- | --- |
| word | an English word containing the focus phoneme | the measured cells in §7.3 |
| focus | the target IPA symbol | curated |
| target IPA | the full phoneme sequence with stress | Chimera's CMUdict G2P |
| target timings | per-phoneme `t0`/`t1` | Chimera's `Plan` |
| vowel targets | F1/F2/F3 and articulator patch for each vowel | `vowel_table()` |
| consonant targets | articulator coords, dominant articulators, constriction area | `PhonemeDef` |
| reference | the TSP sentences containing this word, with their native durations | the corpus cell |

The last row is the honest part: **a word that does not appear in the corpus gets duration scores
only for phones whose position is covered, and the UI says so**. That case does not arise in v1,
because v1's word set is exactly the set of words that has a cell.

### 7.6 Minimal-pair drills

For a pair the app can present:

1. the model audio of both words,
2. the two target spectrograms overlaid on the differing phone,
3. the articulator targets side by side — the same articulator, in two positions,
4. the learner asked to say one, then the other, with the score comparing their two attempts
   against each other as well as against the norm.

That last point matters: comparing the learner's own two attempts removes the accent variable
that [[lat.md/adr/0005-acoustic-vowel-scoring-over-ctc-identity]] warns about. It is a
self-consistent measurement that works even without accent-specific norms.

### 7.7 Content authoring rules

Four rules every v1 lesson must satisfy: a corpus cell for every word, a corpus-backed
contrast for every focus phone, US spelling, and short words.

- Every word is listed with the corpus cell it uses, and a word with no cell is not in v1.
- Every focus phone has a corpus-backed contrast, except /ɪ/ — and that exception is stated in
  the lesson itself.
- Word choice is **US English**, because CMUdict is US and the corpus is Canadian — the two are
  close enough for v1, and the difference is stated in the UI rather than hidden.
- Words are short (one to three syllables) so a turn-around stays under 2 seconds and the
  phoneme timeline stays readable.

### 7.8 Growth path

How the curriculum grows as the corpus grows: from the six focus phones of v1 to per-accent
norm sets.

| Phase | Curriculum change | Enabled by |
| --- | --- | --- |
| v1 | six focus phones, corpus-supported words | TSP norms ([[lat.md/plans/work-plan]] Phase 3) |
| Phase 5 | more phones and more words | larger aligned corpus ([[lat.md/adr/0004-tsp-as-reference-corpus]]) |
| later | per-accent norm sets, learner's own voice as the reference | a learner corpus |

### 7.9 What the curriculum must not do

Three things the curriculum must not do: exceed the norms, mix focus phones, or introduce
British spellings.

- Expand beyond what the norms support. A word with no reference makes a score that means
  nothing.
- Include words whose focus phone is not the one being drilled. The focus is fixed per item.
- Introduce British spellings in v1.

---

## 8. Gates between stages

What has to be true before a learner moves on, and what has to be true before the stage can ship.

| Gate | Learner-facing | Implementation-facing |
| --- | --- | --- |
| 1 → 2 | the learner can name the phone they are about to work on | the IPA display comes from the plan |
| 2 → 3 | the learner tells the pair apart more often than not | the discrimination exercise is scored as a choice and **not** written to the scorecard |
| 3 → 4 | the learner's phone lands inside the native band for the words practised | the production score names its reference and excludes what it cannot measure |
| 4 → 5 | the learner can place stress in a two-syllable word | **the syllable view and the stress display must exist** |
| 5 → 6 | the learner's reduced forms are recognisable as native-like | the prosody provider must exist (**P6.5**) |
| 6 → 7 | the learner sustains a sentence at a native-like rate | the application template must exist (**P3.4**) and a rubric format must be defined |
| 7 → 8 | the learner's intelligibility is confirmed by a listener | the intelligibility figure must be shown **separately** from the five sub-scores (**P1.7**, **P6.6**) |

**The learner-facing gates are the ones the roadmap calls "criteria that cannot be automated"**
(`lat.md/plans/platform-roadmap` §The acceptance criteria that cannot be automated): *"the
perception exercise teaches discrimination"*, *"the curriculum's progression is at the right
difficulty"*. No command can check those. A human has to.

---

## 9. Progression rules

From [[lat.md/product/learning-path]] §7, restated for the full curriculum.

| # | Rule |
| --- | --- |
| R-1 | Discriminate before produce, for every contrast |
| R-2 | One contrast per lesson — the corpus cannot support broad lessons and the scorecard's `excluded` list would fill up |
| R-3 | The **speaker count**, not the token count, is the design constraint |
| R-4 | Use multiple speakers in a perception exercise wherever the reference allows — High Variability Phonetic Training, bounded by the corpus |
| R-5 | Intelligibility is measured and reported separately; it never enters the totals |
| R-6 | Spaced review, and the rule that scheduled the item is stated to the learner |
| R-7 | Give both knowledge-of-results and knowledge-of-performance, and include feedback-off attempts |
| R-8 | Never let the learner optimise for the recogniser — the CTC posterior is a relative cross-check only |

---

## 10. L1 adaptation

The lesson pack is **L1-agnostic**. The first language changes **priority**, not content.

1. **Which branch opens first.** The recommender (**P4.5**) combines the learner's self-declared
   L1 with the measured recurring-problem detector (**P2.9**).
2. **Which contrasts get extra perception practice.** /ɹ/~/l/ is high-priority for Japanese,
   Korean, Mandarin, Cantonese and Vietnamese speakers; /θ/, /ð/ and final stops for Chinese,
   Arabic and Hindi speakers; /æ/ and vowel length for several Romance and Slavic backgrounds.
3. **Which substitutions to warn about.** /l/ for /ɹ/, /s/ or /t/ for /θ/, /z/ or /d/ for /ð/, /e/
   for /æ/, and final-consonant deletion.

**And the rule that overrides the L1 prior:** a predicted difficulty is not a measured one.
Munro (2018) asks exactly how well L1 background predicts L2 pronunciation difficulty and finds the
answer is *not very well*; Munro (2021) says the same about the field's continued enthusiasm for
it. So the platform's own measurement wins as soon as it has data, and the UI says which is
speaking: *"recommended because your /ɹ/ is below the native band in three saved words"* versus
*"recommended because /ɹ/–/l/ is a known difficulty for your first language"*.

**The Thai strand is how this section is implemented once.** [[lat.md/product/thai-l1-strand]] is
the reference L1 overlay: eight modules that change priority, cue and warning on named units
above and add no words. Its prior table for the six v1 focus phones is the worked example of what
an L1 profile looks like when it is built from measurements rather than from teaching materials —
and the fact that it carries **no** Thai-specific priority for clusters, for final /l/ → \[n\], or for
a /ɹ/ → /l/ substitution is the point. Those three are the claims teaching materials make most
often, and the literature does not support them for Thai. See
[[lat.md/research/thai-l1-evidence]] for the checks.

**And the folklore that must not ship.** "Chinese speakers cannot hear /l/ from /ɹ/" is contested:
Aoyama et al. (2008) found Japanese speakers discriminate and produce /ɹ/–/l/ with measurable
accuracy effects, and Ingvalson et al. (2011) found that English-like /ɹ/–/l/ performance in
native Japanese speakers is predicted by their exposure to English rather than fixed. The
near-chance results that fuel the meme come from identification and discrimination on the flap
/ɾ/, which is a different and larger acoustic contrast. Teach the contrast; do not ship the meme.
The same rule applies to the Thai version of the claim: the /ɹ/ unit runs, and the substitution is
named only once the platform has measured it.

---

## 11. Sources

The research base, the corpus figures, and the legal constraints.

### Pronunciation teaching and L1 transfer

The pronunciation-teaching and L1-transfer literature behind the functional-load ranking, the
priority rules and the substitution tables.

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
- Ingvalson, E. M., McClelland, J. L., & Holt, L. L. (2011). Predicting native English-like
  performance by native Japanese speakers. *Journal of Phonetics*, 39(4), 571–584.
  doi:10.1016/j.wocn.2011.03.003
- Ingvalson, E. M., Holt, L. L., & McClelland, J. L. (2012). Can native Japanese listeners learn to
  differentiate /r–l/ on the basis of F3 onset frequency? *Bilingualism: Language and Cognition*,
  15(2), 255–274. doi:10.1017/s1366728911000447
- Saito, K., & Munro, M. J. (2014). The early phase of /ɹ/ production development in adult Japanese
  learners of English. *Language and Speech*, 57(4), 451–469. doi:10.1177/0023830913513206
- Steadman, H. (1980). *Phonological substitutions of Arabic, Cantonese, Japanese, Persian, Spanish,
  Thai, and Vietnamese ESL speakers*. CSU ScholarWorks.
- Avery, P., & Ehrlich, K. (1992). *Teaching American Pronunciation*. Prentice Hall Regents Hall.
- McAndrews, M. M., & Thomson, R. I. (2017). Establishing an empirical basis for priorities in
  pronunciation teaching. *Journal of Second Language Pronunciation*, 3(2), 267–287.
  doi:10.1075/jslp.3.2.05mca
- Han, F. (2013). Pronunciation problems of Chinese learners of English. *ORTESOL Journal*, 30,
  26–30. — the journal is not indexed in Crossref, so the entry is carried as a bibliographic
  reference for the substitution pattern it is cited for and no figure is taken from it.
- Moran, D., McCloy, D., & Forkel, R. (eds.) (2019). *PHOIBLE 2.0*. Zenodo.
  doi:10.5281/zenodo.2626687 — the
  open, citable L1 phoneme inventory database (CC BY 4.0); the machine-readable source a future
  L1-prior feature would use.

### Spelling–sound regularity and grapheme–phoneme correspondence

- Brown, A. (1988). Functional load and the teaching of pronunciation. *TESOL Quarterly*, 22(4),
  593–606. doi:10.2307/3587258 — the functional-load ranking that orders which contrasts are
  worth teaching; used for prioritisation only.
- Brown, A. (1995). Minimal pairs: Minimal importance? *ELT Journal*, 49(2), 169–175. doi:10.1093/elt/49.2.169
- Bürki, A., Welby, P., Clément, M., & Spinelli, E. (2019). Orthography and second language word
  learning: Moving beyond "friend or foe?" *The Journal of the Acoustical Society of America*,
  145(4), EL265–EL271. doi:10.1121/1.5094923 — the orthographic target is sometimes misplaced.
- Cortese, M. J., & Simpson, G. B. (2000). Regularity effects in word naming: What are they?
  *Memory & Cognition*, 28(8), 1269–1276. doi:10.3758/BF03211827 — consistency, not binary
  regularity, predicts naming time.
- Jared, D. (2002). Spelling-sound consistency and regularity effects in word naming. *Journal of
  Memory and Language*, 46(4), 723–750. doi:10.1006/jmla.2001.2827.
- Gilner, J. (2023). *愛知大学 言語と文化*, 47, 19–42. — a new functional-load ranking computed from
  corpus data, which contests Brown's ordering in its details. The journal is not indexed in
  Crossref, so the entry is carried as a bibliographic reference and the ranking is not quoted.
- Bebout, K. B. (1985). An error analysis of misspellings made by learners of English as a first
  and as a second language. *Journal of Psycholinguistic Research*, 14(6), 569–593.
  doi:10.1007/BF01067386
- Temple, M. K. (1985). Reading with partial phonology: Developmental phonological dyslexia.
  *Journal of Psycholinguistic Research*, 14(6), 523–541. doi:10.1007/BF01067383
- Nagy, U. T., Anderson, R. G., & Schabler, M. (1985). The role of morphology in spelling: From
  Latin to modern English. In R. G. Anderson (Ed.), *The Psychology of Written Language*
  (pp. 319–353). Hillsdale, NJ: Erlbaum. — **not quotable**: the chapter could not be verified
  against a registry, so it is named as a precedent and no figure is taken from it.
- Ryder, L. L., & Graves, M. F. (1980). Secondary students' internalization of letter-sound
  correspondences. *The Journal of Educational Research*, 73(3), 172–178.
  doi:10.1080/00220671.1980.10885229
- Ryder, L. L., & Pearson, P. D. (1980). Influence of type-token frequencies and final consonants on
  adults' internalization of vowel digraphs. *Journal of Educational Psychology*, 72(5), 618–624.
  doi:10.1037/0022-0663.72.5.618
- Massaro, W. T., & Taylor, A. M. (1980). Reading ability and utilization of orthographic structure
  in reading. *Journal of Educational Psychology*, 72(6), 730–742. doi:10.1037/0022-0663.72.6.730
- Share, D. L. (1995). Phonological recoding and self-teaching: Sine qua non of reading
  acquisition. *Cognition*, 55(2), 151–218. doi:10.1016/0010-0277(94)00645-2 — irregularity
  concentrates in the vowels.
- Taft, M., & Hambly, G. (1985). The influence of orthography on phonological representations in
  the lexicon. *Journal of Memory and Language*, 24(3), 320–335. doi:10.1016/0749-596X(85)90031-2.
- Taylor, J. S. H., Plunkett, K., & Nation, K. (2011). The influence of consistency, frequency,
  and semantics on learning to read: An artificial orthography paradigm. *Journal of Experimental
  Psychology: Learning, Memory, and Cognition*, 37(1), 60–76. doi:10.1037/a0020126.
- Welby, P., Spinelli, E., & Bürki, A. (2022). Spelling provides a precise (but sometimes misplaced)
  phonological target. Orthography and acoustic variability in second language word learning.
  *Journal of Phonetics*, 94, 101172. doi:10.1016/j.wocn.2022.101172.

The full evidence and its caveats are in `lat.md/research/spelling-pattern-evidence`.

### Suprasegmentals, fluency and communication

- Derwing, T. M., & Munro, M. J. (2009). Putting accent in its place: Rethinking obstacles to
  communication. *Language Teaching*, 42(4), 476–490. doi:10.1017/S026144480800551X — the case for
  treating accent as an obstacle to communication rather than as the thing to be eliminated.
- Yan, X., Lei, Y., & Pan, Y. (2025). Diving deep into the relationship between speech fluency and
  second language proficiency: A meta-analysis. *Language Learning*, 75(4), 1051–1090.
  doi:10.1111/lang.12701 — fluency carries more of the proficiency signal than segmental accuracy
  alone does, so stage 7 must be scored on fluency, not on phone accuracy.
- Davidson, L. (2006). Schwa elision in fast speech: Segmental deletion or gestural overlap?
  *Phonetica*, 63(2–3), 79–112. doi:10.1159/000095304 — reduction is **overlap**, not deletion,
  so a learner who "drops" a syllable is not necessarily making an error, and the app must not
  score a fast token as a missing phone.
- van Ernestus, M., & Warner, N. (2011). An introduction to reduced pronunciation variants.
  *Journal of Phonetics*, 39(3), 253–260. doi:10.1016/S0095-4470(11)00055-6.
- Warner, N. (2019). Reduced speech: All is variability. *WIREs Cognitive Science*, 10(4),
  e1496. doi:10.1002/wcs.1496 — connected-speech variation is *variability*, so one
  reference distribution has to be wide enough to contain a fast token.
- Warner, N. (2021). Processes in connected speech. In *The Cambridge Handbook of Phonetics*
  (pp. 133–156). Cambridge University Press. doi:10.1017/9781108644198.006 — the handbook the
  connected-speech stage must match.
- Hahn, L. D. (2004). Primary stress and intelligibility: Research to motivate the teaching of
  suprasegmentals. *TESOL Quarterly*, 38(2), 201–223. doi:10.2307/3588378 — suprasegmental
  teaching has to be motivated by intelligibility research, which is what stage 6 can actually
  measure.
- Levis, J. M., & Wichmann, A. (2015). English intonation – form and meaning (ch. 8). In *The
  Handbook of English Pronunciation* (pp. 139–155). doi:10.1002/9781118346952.ch8.
- Low, E.-L. (2015). The rhythmic patterning of English(es) (ch. 7). In *The Handbook of
  English Pronunciation* (pp. 125–138). doi:10.1002/9781118346952.ch7 — rhythm is a hypothesis source, not a specification.
- Grabe, E., & Low, E. (2002). Durational variability in speech and the rhythm class hypothesis.
  *Laboratory Phonology 7*, 515–546. doi:10.1515/9783110197105.2.515.
- Ramus, F., Nespor, M., & Mehler, A. (1999). Correlates of linguistic rhythm in the speech signal.
  *Cognition*, 73(3), 265–292. doi:10.1016/S0010-0277(99)00058-X.
- de Jong, N. H. (2018). Fluency in second language testing: Insights from different disciplines.
  *Language Assessment Quarterly*, 15(3), 237–254. doi:10.1080/15434303.2018.1477780 — fluency
  is measured differently across disciplines, which is what stage 7's score has to name.
- Skehan, P. (2003). Task-based instruction. *Language Teaching*, 36(1), 1–14.
  doi:10.1017/S026144480200188X — the task-based tradition the app's fluency measure sits in.
- Mori, Y. (2017). Shadowing with oral reading: Effects of combined training on the improvement
  of Japanese EFL learners' prosody. *Language Education Science*, 48. — shadowing *with reading*
  is the version of the task that improves prosody, which is the one stage 5 can defensibly use.
- Suzuki, S., & Kormos, J. (2020). Linguistic dimensions of comprehensibility and perceived
  fluency: An investigation of complexity, accuracy, and fluency in second language argumentative
  speech. *Studies in Second Language Acquisition*, 42(1), 143–167.
  doi:10.1017/s0272263119000421.

The full evidence, and what it forbids, are in `lat.md/research/suprasegmental-fluency-evidence`.

### Perception training: HVPT, discrimination, and category learning

The perception-training literature: HVPT and its meta-analyses, the category-learning
tradition, and the /r/-/l/ transfer studies.

- Uchihara, T., Karas, M., & Thomson, R. I. (2025). High variability phonetic training (HVPT): A
  meta-analysis of L2 perceptual training studies. *Studies in Second Language Acquisition*, 47(3),
  794–827. doi:10.1017/S0272263125100879 — the pooled evidence for the
  discrimination-before-production rule in [[lat.md/product/learning-path]] §7 R-1 and the high-variability
  rule in §7 R-4.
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
  doi:10.1177/00238309231223736 — the evidence for showing the learner an articulator position
  rather than only a spectrogram.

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
  than removing it, the rule in [[lat.md/product/learning-path]] §7 R-7.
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
  doi:10.1007/s10648-020-09572-8 — the pooled evidence for the spaced review schedule in
  [[lat.md/product/learning-path]] §7 R-6.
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
  against it; see [[lat.md/product/learning-path]] §7 R-8.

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
  priority that the whole scoring stance rests on.
- Levis, J. (2022). Revisiting the intelligibility and nativeness principles. In *The evolution of
  pronunciation teaching and research* (pp. 33–50). John Benjamins. doi:10.1075/bct.121.03lev
- Chau, T., & Huensch, A. (2025). The relationships among L2 fluency, intelligibility,
  comprehensibility, and accentedness. *Studies in Second Language Acquisition*, 47(1), 282–307.
  doi:10.1017/S0272263125000014 — fluency and intelligibility are separable dimensions, so a score
  that sums them is wrong.

### Speech corpora

The speech corpora this project draws on, with their licences, alignments and what each one
adds.

- TSP Speech Database v2 (Kabal & McGill, 2018). Simplified BSD. Alignments by Montreal Forced
  Aligner 3.4.3 with `english_us_arpa` v3.0.0, `tools/tsp/mfa.yaml` with no dither and no speaker
  adaptation.
- L2-ARCTIC — non-native English, the same Harvard sentences, 24 speakers, 11 L1s. LDC licence;
  a commercial licence must be negotiated.
- VCTK — ODC-BY 1.0, 110 speakers, MFA `TextGrids` included.
- CMU Arctic — free.
- Common Voice — CC0; Common Voice Reimagined (CORAAL) — CC BY-NC-SA 4.0, **not commercial**.
- EdAcc — Edinburgh International Accents of English Corpus (2025), CC BY-SA.
- IPAPACK++ — IPA phone-level transcriptions at 17k-hour scale; the phones are G2P-derived, not
  time-aligned.

### Legal

The two legal instruments that constrain the app: the GDPR and the EU AI Act.

- Regulation (EU) 2016/679 (GDPR), Art. 4(1) and Art. 9(1).
- Regulation (EU) 2024/1689 (AI Act), Annex III(1) (biometric categorisation) and Art. 5(1)(b)
  (inferring sensitive attributes).

### The engine, the app, and the graph

The documents, the code and the data this section's figures are drawn from.

- `lat.md/product/vision`, `lat.md/product/curriculum.md`, `lat.md/product/decisions.md`,
  `lat.md/architecture/platform-target.md`, `lat.md/architecture/drill-surface.md`,
  `lat.md/plans/platform-roadmap.md`, `lat.md/plans/work-plan.md`, `lat.md/specs/target-spec.md`,
  `lat.md/specs/scoring-spec.md`, `lat.md/research/chimera-capabilities.md`,
  `lat.md/research/platform-gap.md`, `lat.md/adr/0002`, `lat.md/adr/0004`, `lat.md/adr/0005`.
- `vendor/chimera-vocal-synth/crates/chimera/src/phonetics/inventory.rs` (the `PhonemeDef` table),
  `planner.rs` (the vowel table, `expand`, `PlanOptions`), `english.rs` (the ARPAbet→IPA map, the
  reduction rule, `FUNCTION_WORDS`), `vowelTargets.generated.json` (the calibrated vowel targets),
  `consonantTargets.generated.json` (the calibrated fricative areas).
- `vendor/chimera-vocal-synth/src/ui/contract.ts` (the TypeScript contract),
  `src/ui/items.ts` (the hardcoded `DRILL_ITEMS` a lesson package replaces),
  `src/ui/components/VowelMap.tsx` (which takes no props).
- `vendor/chimera-vocal-synth/tools/tsp/alignment.tsv.gz` and `sentences.tsv` — the corpus every
  reference figure in this document is computed from.

---

## 12. Open forks

Eleven forks this document raises, and the recommendation the measurements support for each.

| # | Fork | Recommendation |
| --- | --- | --- |
| 1 | Replace the weak v1 words with the best-supported ones? | **Yes** — the measured alternatives are listed per unit above and in [[lat.md/product/learning-path]] §5 |
| 2 | Keep /ə/ in v1's scored contrasts with no corpus-backed *word pair*? | **Yes, and teach it within a word.** `the` and `of` each carry both members of the contrast with a native reference on each side (`the`: AH0 1,222 tokens / 23 speakers / 40 ms against AH1 105 / 20 / 50 ms), so the whole contrast is backed. See §7.4 and [[lat.md/product/learning-path]] §6 F-5 |
| 3 | Add a **VOT** dimension to the scoring spec? | **Yes** — aspiration is in the requested stage 3 outline and there is no measurement for it. This is a change to `lat.md/specs/scoring-spec`, i.e. a new version, not an additive field |
| 4 | Add a **stress / syllable** slot to the target contract? | **Yes** — the contract already carries `stress` but the drill never reads it, and stage 4 needs it. This is conflict **C6** in `lat.md/research/platform-gap` |
| 5 | Ship a `VowelMap` that accepts a custom target set? | **Yes** — the component takes no props today, and stage 2's vowel-system lessons need it |
| 6 | Is the learner's L1 a shipped feature or a tie-breaker? | **Tie-breaker, self-declared**, overridden by measured data. Both the evidence and the legal analysis point the same way |
| 7 | Split the phone reference by **utterance context** rather than word position? | **Yes** — §4.2 Mechanism 1. Word-final /t/ is 160 ms before a pause and 60 ms before a consonant; the phone-level reference is a mixture of the two and the learner is scored against the mixture. This changes `lat.md/specs/scoring-spec`: a new version, not an additive field |
| 8 | Replace the context-confounded /ɹ/-/l/ pairs, and filter the focus phones' word sets? | **Yes** — §4.2 Mechanism 2 and 3. `right`~`light` replaces `are`~`all`; `are`~`all` moves to the vowel lesson. The /ɹ/ word set excludes rhotic finals (`shore`, `air`, `here`); the /l/ word set excludes coda /l/ (`well`, `fall`, `pole`) |
| 9 | Where does this document live? | **Decided.** This is the graph's curriculum of record at `lat.md/product/curriculum.md`, with the evidence in `lat.md/product/learning-path.md`, the strand in `lat.md/product/spelling-strand.md` and the format in `lat.md/specs/lesson-package.md` |
| 10 | On what is the `articulatoryComplexity` 1–5 scale based? | **Cite a published index before v1 ships.** The scale is currently a house judgement and §1.1 now says so. The engine's constriction-area coverage (22 fricatives) is the only part of it that is measured, and that is a *coverage* fact, not a difficulty measure |
| 11 | Which segmentation does the engine emit for r-coloured finals — `ɝ`, or a vowel plus consonantal /ɹ/? | **Decide before the /ɹ/ and vowel lessons are built.** The corpus transcribes 219 tokens both ways, and the engine's spelling rules emit `ɔ ɹ` / `ɑ ɹ` (`english.rs:419`) while `apply_allophones` (`english.rs:325`) has no r-colouring — so the app renders "shore" as `ʃ ɔ ɹ` even though `ɝ` is a calibrated vowel in the inventory (`vowel_data.rs:59`). Three ways out: (a) give `apply_allophones` an r-colouring step; (b) split the corpus reference by the two labels the corpus itself uses; (c) keep the engine as it is and teach the vowel lesson against the vowel + /ɹ/ sequence the engine actually produces |
