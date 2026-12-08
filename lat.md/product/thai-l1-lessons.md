# Thai L1 lessons

Fifteen drafted lessons for L1 Thai speakers, written to sit on top of named units of the main
curriculum. Each one is a set of items a learner can actually do, not a description of one.

> Described, not built. Every claim is sourced in [[lat.md/research/thai-l1-evidence]]. These lessons
> add **no scored words** the corpus cannot carry. The modules they implement are specified in
> [[lat.md/product/thai-l1-strand]].

## How to read a lesson

Each lesson is a numbered item list. Every item states its type, its exact content, what the learner
answers or produces, what is scored and against which reference, and the coaching text shown when
the measured failure appears.

| Field | Meaning |
| --- | --- |
| **Type** | `choice` (learner picks), `produce` (learner speaks), `compare` (learner's two attempts against each other) |
| **Reference** | the corpus cell the score uses, written `tokens/speakers/median ms` |
| **Score** | what is measured — or `none`, when the corpus has no cell for it |
| **Coaching** | the sentence shown when the measured failure appears |

### Three classes of word, and only one may be scored

| Class | What it is | Scored? |
| --- | --- | --- |
| **Corpus-backed** | in the curriculum's v1 set, with its measured cell | yes — against the native reference |
| **Curriculum pair** | a minimal pair the attached unit already uses for a `choice` task | choice only — no duration reference |
| **Illustrative** | named in the literature or the brief, no corpus cell | **no** — coaching text only, never a scored item |

`sheep` is the reason this table exists: it is the natural /iː/ partner for `ship`, and the
curriculum excludes it because its `IY` cell is 4 tokens from 2 speakers, below the floor
([[lat.md/product/curriculum]] §7.3).

### What is scored when there is no reference

`compare` items score the learner's **second attempt against their own first**. That needs no native
reference and removes the accent variable that
[[lat.md/adr/0005-acoustic-vowel-scoring-over-ctc-identity]] warns about. It is the honest fallback,
and several lessons below have nothing else.

---

## T1 — The coda: the consonant must not disappear

**Attaches to** `en.u3.7.final`, `en.u3.4.final`. **Evidence:** endings are 38.6 % of 1,150
pronunciation errors (Leong); Southern Thai learners omit final stops at 70.4 % /d/ and 25.9 % /t/
(Pathanasin et al., 2025).

**What this lesson is not.** It is not a release drill. Leong's team excluded unreleased finals from
the error count because that is normal in native English; the 444 ending errors are **omissions and
substitutions**, most often glottal stops. So the target is: the consonant is still there.

**Item 1 — `choice`.** Play `to` /tuː/ then `the` /ðə/. Prompt: *"Which word ends with a /t/ you can
hear?"* Answer: `to`. **Score:** choice only.

**Item 2 — `choice`.** Play `and` /ænd/ then `an` /æn/. Prompt: *"Which word ends with a /d/?"*
Answer: `and`. **Score:** choice only. **Coaching on a wrong answer:** *"The /d/ is still being made
— listen for the tongue leaving the roof."*

**Item 3 — `produce`.** Say `to`. **Reference:** T final 1,230/23. **Score:** the final /t/ is
present, not a glottal stop. **Coaching when it is missing:** *"The word ended in a catch in your
throat. That is a glottal stop — the /t/ is gone. Put the tongue on the ridge and let it leave."*

**Item 4 — `produce`.** Say `and`. **Reference:** D final 1,077/23. **Score:** the final /d/ is
present. This is the highest-rate omission in the Pathanasin sample, so it is drilled before /t/.

**Item 5 — `produce`.** Say `to` in *"to the"*. **Reference:** T final 1,230/23, context-matched.
**Score:** the /t/ survives contact with the next word. **Coaching:** *"Before a consonant the /t/
is shorter, but it is not deleted."*

**Item 6 — `produce`.** Say `of` /ʌv/. **Score:** **none** — the /v/ final-bucket cell is not in the
corpus figures. **Coaching:** *"Thai has no /v/ at the end of a syllable. This one has no slot to
land in, so it is the hardest final in this lesson."*

**Item 7 — `compare`.** Say `and` twice: once as you naturally do, once keeping the /d/ audible.
**Score:** your second attempt against your first. **Coaching:** *"Compare your own two. That gap is
the thing to close."*

---

## T2 — The ten absent phones, in the measured order

**Attaches to** `en.u3.2.pair`, `en.u3.2.th`, `en.u3.2.dh`, `en.u3.5.wj`, `en.u3.5.r`.
**Evidence:** ten phones have no Thai counterpart, and **/ð/ is hardest, /ʃ/ easiest** (Phintuyothin,
2011). Absence does not predict difficulty.

**Item 1 — `choice`.** /ð/ ~ /t/: play `the` then `to`. Prompt: *"Which one starts with the sound in
'this'?"* Answer: `the`. **Reference:** `the` 1,423/23/40 ms, `to` 176/23/40 ms. **Score:** choice.

**Item 2 — `choice`.** /θ/ ~ /t/: play `three` then `tree`. **Reference:** TH 12/12/125 ms, T 6/6/125
ms. **Score:** choice.

**Item 3 — `choice`.** /v/ ~ /w/: play `vine` then `wine`; then `vest` then `west`. **Score:** choice
— curriculum pairs, no duration reference.

**Item 4 — `compare`.** /z/ ~ /s/: say `zoo`, then `soo`. **Score:** none — no corpus pair. Compare
your own two.

**Item 5 — `compare`.** /ʃ/ ~ /tʃ/: say `ship`, then `chip`. **Score:** `ship` is corpus-backed
(12/10/80 ms); `chip` is not, so the pair is compared against itself.

**Item 6 — `choice`.** The whole set, shuffled: ten phones, one at a time, learner names the sound.
**Score:** choice. **Coaching:** *"You were right on /ʃ/. It is the easiest of the ten — it comes
last in this lesson, not first."*

---

## T3 — Dental fricatives, in the vowel contexts where they collapse

**Attaches to** `en.u3.2.th`, `en.u3.2.dh`. **Evidence:** /θ/→/f/ or /t/ and /ð/→/d/, worst in **high and back vowel contexts** (Kitakanan & Chak, 2026).

The study found Thai learners "frequently assimilated /ð/ to the English categories /ð/ and /d/,
whereas /θ/ was often perceived as /f/ or /t/". The /d–ð/ and /t–θ/ contrasts are hardest in high
and back vowel contexts, and accent affected /ð/ identification across **all** vowel contexts.

**Item 1 — `choice`, high vowels first.** Play `three` /θɹiː/ and `thick` /θɪk/, each against its
stop partner. **Reference:** `three` 12/12/125 ms, `thick` 8/6/140 ms. **Score:** choice.

**Item 2 — `choice`, back vowels.** Play `through` /θɹuː/ and `both` /boʊθ/. **Reference:** `through`
10/8/115 ms, `both` 14/13/110 ms. **Score:** choice.

**Item 3 — `choice`, low vowels — deliberately last.** Play `thin` and `third`. **Reference:** `thin`
18/12/120 ms, `third` 12/8/130 ms. **Score:** choice. **Coaching:** *"The low-vowel ones are easier
for you. The high and back ones are where the study found the collapse, so they come first here."*

**Item 4 — `choice`, accent-varied.** Play `the` in four accents: American, British, Indian, Thai.
Prompt: *"Same word, four speakers. Which is hardest to place?"* **Reference:** `the` 1,423/23/40 ms.
**Score:** choice. **Coaching:** *"The study found the accent changes how well /ð/ can be
identified. A single accent would make this exercise unfairly easy or unfairly hard."*

**Item 5 — `produce`.** Say `they`. **Reference:** `they` 31/13/50 ms. **Score:** /ð/ present and
voiced, not /d/.

**Item 6 — `produce`.** Say `that`. **Reference:** `that` 28/17/50 ms. **Score:** /ð/ present.

**Do not use `then`** — its /ð/ median is 10 ms, which is the alignment's resolution, not a
measurement.

---

## T4 — Voiced obstruents: you are voicing too early

**Attaches to** `en.u3.1.pair`, `en.u3.6.vot`. **Evidence:** Thai speakers produce /b/ and /d/
"commonly with voicing lead, mirroring Thai phonetic norms", and /ɡ/ is "frequently substituted
with unaspirated /k/" (Varapongsittikul, 2024).

**The instruction this lesson replaces.** Not *"turn your vocal cords on"* — the measurement says the
learner is already voicing, slightly **early**. The cue is to pull the lead back by lengthening the
vowel before it.

**Item 1 — `compare`.** Say `and` naturally, then again with a longer /æ/ before the /d/. **Score:**
your second attempt against your first. **Coaching:** *"Feel where the voice starts. It should
start at the /d/, not inside the vowel."*

**Item 2 — `compare`.** Say `bad` twice, the second time with the vowel lengthened. **Score:** none —
no corpus pair for /b/~/p/. Compare your own two.

**Item 3 — `produce`.** Say `and`. **Reference:** D final 1,077/23. **Score:** /d/ present.

**Item 4 — `choice`.** /ɡ/ ~ /k/: play `go` and `ko`. **Score:** choice — no corpus cell.

**This lesson claims no VOT score.** Voice onset time is the primary cue for these contrasts and it is
**not one of the five sub-scores** ([[lat.md/specs/scoring-spec]]). T4 runs as perception and
instruction, with the lead described in the coaching text, until the spec has a VOT dimension.

---

## T5 — Approximants: measure the substitution, do not assume it

**Attaches to** `en.u3.5.r`, `en.u3.5.l`, `en.u3.5.rl`, `en.u3.5.wj`. **Evidence:** /r/–/l/ is **18.3 %** of errors (Leong); final /l/→**\[w]** at 59.3 % (Pathanasin et al., 2025).

Leong's is the second-largest category, with /r/ most often replaced by /l/ and Northern Thai as the
mechanism. Suntornsawet (2022) still excludes /r/ from the substitution list, so the direction of
the substitution is contested even though the size of the category is not.

**Item 1 — `choice`.** Play `write` then `light`. **Reference:** R 13/9/90 ms, L 12/10/80 ms.
**Score:** choice only. **Duration cannot discriminate this pair** — the reference is carried for
display, not for scoring.

**Item 2 — `choice`.** Play `right` then `light`. **Reference:** R 10/10/70 ms, L 12/10/80 ms. Both
pairs are context-matched: pre-vocalic liquid on both sides. **Score:** choice.

**Item 3 — `produce`.** Say `light`. **Reference:** `light` 12/10/80 ms. **Score:** phone score.

**Item 4 — `produce`.** Say `black`. **Reference:** `black` 10/8/65 ms. **Score:** phone score.

**Item 5 — `produce`.** Say `right`. **Reference:** `right` 10/10/70 ms. **Score:** phone score.
**Coaching:** *"/ɹ/ has no constriction area, so the app cannot show you a gap. It shows the
tongue: tip back and bunched, lips protruded, root retracted. Your /l/ keeps the tip flat on the
ridge."*

**Item 6 — `produce`.** Say `road`. **Reference:** `road` 13/11/100 ms. **Score:** phone score.

**Item 7 — `produce`.** Say `write`. **Reference:** `write` 13/9/90 ms. **Score:** phone score.

**Item 8 — `produce`, coda /l/.** Say `well`. **Score:** **none** — the coda /l/ cell is not in the
corpus figures. **Coaching, and this is the measured one:** *"Your final /l/ came out as \[w]. That
is the substitution this population actually produces — 59.3 % of the time in the one measured
sample. The \[n] you may have been told about is not what the measurement found."*

**The lesson never names /l/ as the /ɹ/ substitution before the platform has measured it.** Item 5's
coaching text names what the learner's own attempt shows.

---

## T6 — Word stress: the rule first

**Attaches to** `en.u4.2.stress`, `en.u4.3.rules`. **Evidence:** stress was the second-largest error category at **82.35 %** (Paisart, 2025); explicit rule teaching worked (Piyapattaranop, 2020).

Paisart's figure is 122 undergraduates. Perception and production of stress correlate in this
population (Jaiprasong, 2019), so the perception items below are not warm-ups for the production
items — they measure the same thing.

**The premise that is wrong.** "Thai stresses the final syllable" misdescribes Thai, which is a tone
language with no lexical stress. What is measured is that Thai learners' *English* stress placement
is a difficulty.

**Item 1 — `teach`.** The suffix rules, as rules: stress falls right before **-tion**, **-ic**,
**-ity**. Learner reads the rule, not a word.

**Item 2 — `choice`.** *"Where does the stress fall in `education`?"* Answer: `edu-CA-tion`. **Score:**
choice.

**Item 3 — `choice`.** *"Where does it fall in `fantastic`?"* Answer: `fan-TAS-tic`. **Score:** choice.

**Item 4 — `produce`.** Say `into` with the stress on the first syllable. **Reference:** `into`
26/16/40 ms. **Score:** phone score on the reduced second syllable.

**Item 5 — `produce`.** Say `along` with the stress on the second syllable. **Reference:** `along`
12/12/65 ms. **Score:** phone score.

**Item 6 — `compare`.** Say `computer` twice: once with the stress on the last syllable, once on the
second. **Score:** none — `computer` has no corpus cell. Compare your own two.

**This lesson is corpus-thin, and that is a real limit.** The v1 set contains only two multisyllable
words with usable cells, `into` and `along`. Everything else runs on the model's own renderings with
the caveat stated in the lesson.

**Must not claim** that Thai learners have no notion of stress — Thai infants are sensitive to both
lexical tone and word stress in their first year (Kalashnikova, Onsuwan & Burnham, 2022). The
perceptual apparatus is present; the English **rule** is what is missing.

---

## T7 — Rhythm: the schwa comes before the beat

**Attaches to** `en.u2.4.produce`, `en.u6.2.rhythm`. **Evidence:** Thai has no reduced-vowel category; prosodic errors cost more intelligibility than phonetic ones (Munro & Derwing, 1999).

A Thai syllable carries a full vowel, so there is no weak position for a function word to occupy.
Munro & Derwing's wording: prosodic errors "appear to be a more potent force in the loss of
intelligibility than phonetic errors".

**The order is the lesson.** A learner who gives every syllable full weight cannot be taught to
place beats until the reduction is in place. So `en.u2.4.produce` runs before `en.u6.2.rhythm`.

**Item 1 — `produce`.** Say `the` reduced. **Reference:** `the` schwa 1,222/23/40 ms. **Score:**
phone score. **Coaching:** *"This word is almost nothing. If you can hear a vowel in it, it is too
long."*

**Item 2 — `produce`.** Say `a`. **Reference:** `a` 402/23/60 ms. **Score:** phone score.

**Item 3 — `produce`.** Say `of`. **Reference:** `of` 212/23/50 ms. **Score:** phone score.

**Item 4 — `produce`.** Say `was`. **Reference:** `was` 126/23/40 ms. **Score:** phone score.

**Item 5 — `choice`.** The one contrast the corpus backs, taught **within a word**: `the` schwa
(AH0 1,222/23/40 ms) against `the` STRUT (AH1 105/20/50 ms). **Score:** choice. **Coaching:** *"No
English word pair differs only in schwa-versus-STRUT, so the contrast is taught inside one word."*

**Item 6 — `produce`.** Say *"I want to go to the store"* with the function words reduced. **Score:**
none — no cell for the phrase. Compare your own two attempts.

---

## T8 — Intonation: start from what you already have

**Attaches to** `en.u6.3.intonation`, `en.u6.4.thought`. **Evidence:** Thai speakers were
**significantly better** than English speakers at perceiving Mandarin tones T1 and T4, and equal on T2
and T3 (Li, 2015).

**Item 1 — `produce`.** Say *"the store is closed"* as one contour, falling at the end. **Score:**
none — judged against the curriculum's prosody material, not a phone reference.

**Item 2 — `produce`.** The same phrase, with a rising contour. **Score:** none.

**Item 3 — `produce`.** Say *"I didn't say she took it"* with the pitch peak on **she**. **Score:**
none. **Coaching:** *"You already control pitch precisely — Thai does it inside a syllable. English
does it across a phrase. Same skill, bigger domain."*

**Item 4 — `compare`.** Produce the Item 1 contour twice, the second time moving the peak later.
**Score:** your second against your first.

**Must not claim** that Thai speakers cannot hear intonation, or that tones get in the way. The
measured evidence is the opposite.

---

## T9 — Consonant clusters

**Attaches to** `en.u3.1.pair`, `en.u3.4.final`. **Evidence:** coda clusters are harder than onsets — 70 %/71 % correct against 84 %/86 % (Rungruang, 2017).

That is an **identification** task, not production. Thai-internal simplification is documented
(Beeebe, 1975), but **no Thai production rate exists, and epenthesis is not established for Thai at
all.**

**Item 1 — `choice`.** Coda clusters, from Rungruang's own stimuli: *"How many consonants do you
hear at the end?"* **Score:** choice. **Coaching:** *"You identified onsets better than codas. That
is the measured pattern, so codas get more time here."*

**Item 2 — `compare`.** Say `fast` twice: once reduced to `fas`, once with both consonants. **Score:**
none — no cluster cell. Compare your own two.

**Item 3 — `compare`.** The onset drill. Hiss a long /s/ and slide into the next consonant without
closing the throat or dropping the jaw: `ssss-port`. **Score:** none.

**Item 4 — `compare`.** The coda drill, by backward chaining: `s` → `ts` → `kts` → `facts`. Build
from the last consonant forward, because that is the one Thai has no slot for. **Score:** none.

**Item 5 — `compare`.** Say `free`, then `fee`, then `free` again. **Score:** none. **Coaching:**
*"The second consonant is the one that goes missing. Which one did you drop?"*

**Must not claim** a Thai rate for cluster omission, or any Thai-specific claim about epenthesis.
`sport` → `sa-port` is a hypothesis the platform measures; it is not a fact this lesson teaches.

---

## T10 — /v/ against /w/: the lip, not the rounding

**Attaches to** `en.u3.5.wj`. **Evidence:** replacing /w/ for /v/ is **one of only three Thai
features that caused intelligibility failure** (Sripracha, 2005).

**Item 1 — `choice`.** Play `vine` then `wine`. **Score:** choice — curriculum pair.

**Item 2 — `choice`.** Play `vest` then `west`. **Score:** choice.

**Item 3 — `compare`.** Say `very` twice: once as you naturally do, once with the top teeth
visibly on the bottom lip. **Score:** none — no /v/ cell. **Coaching:** *"Teeth on the lip, and the
voice running. Not rounded lips — that is Thai ว, and it is a different sound."*

**Item 4 — `produce`.** Say `of`. **Reference:** none for the /v/ final bucket. **Coaching:**
*"Word-finally, /v/ has no Thai slot at all. This is the same problem as T1 Item 6, and it is why
final /v/ is handed to T1."*

---

## T11 — /z/ against /s/: the voicing is the whole difference

**Attaches to** `en.u3.2.pair`. **Evidence:** /z/ is one of the ten absent phones; the voicing half is
measured as a **lead**, not a missing voice (Varapongsittikul, 2024).

**Item 1 — `compare`.** Say `zoo`, then `soo`, then `zoo` again. **Score:** none — no sibilant pair
cell. **Coaching:** *"Same place, same airflow. The only difference is the voice, and yours starts
too early — so /z/ collapses into /s/."*

**Item 2 — `compare`.** Say `buzz`, then `buss`. **Score:** none.

**Item 3 — `produce`.** Say `was`. **Reference:** `was` 126/23/40 ms. **Score:** phone score.

**Item 4 — `compare`.** The plural marker: say *"two books"*, then *"two book"*, then the first
again. **Score:** none. **Coaching:** *"The final /z/ is the grammar. Losing it loses the plural,
not just a sound."*

---

## T12 — /ʃ/ against /tʃ/: the stop that should not be there

**Attaches to** `en.u3.3.pair`. **Evidence:** /ʃ/ is on the list of ten absent phones and was
**the least problematic of the ten** (Phintuyothin, 2011) — so this lesson runs late.

**Item 1 — `produce`.** Say `ship`. **Reference:** `ship` 12/10/80 ms. **Score:** phone score.

**Item 2 — `compare`.** Hold /ʃ/ for one full second, then say `ship` again. **Score:** none.
**Coaching:** *"If the sound cannot be held, there is a closure in it, and it is /tʃ/."*

**Item 3 — `compare`.** Say `wash`, then `watch`. **Score:** none — no cell for either.

**Item 4 — `compare`.** Say `share`, then `chair`. **Score:** none.

**The /ʒ/ half is not shippable.** The corpus has **2 tokens in 1 word** for /ʒ/, so `en.u3.2.zh`
cannot be scored. The lesson says so and waits for the corpus.

---

## T13 — Loanwords: the pronunciation that is already automatic

**Attaches to** `en.u4.2.stress`, `en.u4.3.rules`. **Evidence:** English loanwords in Thai follow Thai
phonology **and Thai tone** (Sonthi, 1978); recognition and production vary by educational level
(Mek-yong, 1965).

**This is the only lesson here that is not a contrast drill.** It is a reset, and the frame matters:
the learner's Thai pronunciation is not wrong, it is a correct Thai word in the wrong language.

**Item 1 — `choice`.** *"Which Thai form do you use for this word?"* — `lotus`, `supermarket`,
`central`. **Score:** choice. No correction is offered here.

**Item 2 — `compare`.** Say `central` the Thai way, then the English way: tone dropped, final
consonant released, stress moved. **Score:** none — no cell. Compare your own two.

**Item 3 — `compare`.** The same for `supermarket`. **Score:** none.

**Item 4 — `compare`.** The same for `lotus`. **Score:** none.

**Coaching, and it is the whole point:** *"That was the Thai word, and it is a real word. Now the
English one — same thing, different language."*

---

## T14 — Tense against lax vowels: tension, not length

**Attaches to** `en.u2.2.length`, `en.u2.3.tense`, `en.u2.3.lax`. **Evidence:** Thai distinguishes
vowels mainly by **length**, and duration carries stress at over 99 % accuracy (Potisuk, Gandour &
Harper, 1996). English distinguishes them by tension.

**Item 1 — `produce`.** Say `ship`. **Reference:** `ship` 12/10/80 ms. **Score:** phone score. This
is the only scored word in the lesson.

**Item 2 — `compare`.** Say `sheep`, then `ship`, then `sheep` again. **Score:** none — `sheep` has
no usable cell. **Coaching:** *"Feel the tongue, not the clock. /iː/ is stretched and tense; /ɪ/ is
relaxed. Your Thai habit is to make the short one longer, which is the wrong lever."*

**Item 3 — `compare`.** Say `pool`, then `pull`. **Score:** none — neither has a cell.

**No Thai-specific error rate is claimed for this contrast**, and the lesson says so. The mechanism
is measured; the proportion of Thai learners who make this specific error was not found.

---

## T15 — Linking, and the -ed endings that carry grammar

**Attaches to** `en.u5.1.link`, `en.u5.4.contract`. **Evidence:** Thai final stops are never released and Thai has no reduced vowel for an ending to sit in (Abramson & Tingsabadh, 1999).

**No Thai-specific rate was found for either the glottal stop or the /ɪd/ overgeneralisation**, and
this lesson claims none.

**Item 1 — `produce`.** Say *"turn it off"* as `tur-ni-toff`. **Score:** none — no cell for the
phrase. **Coaching:** *"The final consonant moves to the next word. It is not louder — it is
attached."*

**Item 2 — `produce`.** Say `to` before a vowel: *"to a"*. **Reference:** T final 1,230/23,
context-matched. **Score:** the /t/ survives and links.

**Item 3 — `choice`.** *"`walked` — is the ending /t/, /d/ or /ɪd/?"* Answer: /t/. **Score:** choice.

**Item 4 — `choice`.** *"`needed`?"* Answer: /ɪd/. **Score:** choice.

**Item 5 — `compare`.** Say `wanted` with /ɪd/, then with /t/. **Score:** none. **Coaching:** *"/ɪd/
only after /t/ and /d/. After a voiceless sound it is /t/, after a voiced one it is /d/. The rule
chooses the ending, not the vowel."*

**Item 6 — `compare`.** Say *"I walked to the store"*, linking `walked to`. **Score:** none.

---

## The order a Thai learner meets these

A queue, not a syllabus. Any item may be promoted the moment the platform measures the learner
failing it, and the UI says which of the two is speaking.

| # | Lesson | Why here | Source |
| --- | --- | --- | --- |
| 1 | **T6** word stress | second-largest error category at 82.35 %, and explicit rule teaching worked | Paisart (2025); Piyapattaranop (2020) |
| 2 | **T1** the coda | largest error category at 38.6 % | Leong |
| 3 | **T3** dental fricatives | the most problematic of the ten, and the accent effect is measured | Phintuyothin (2011); Kitakanan & Chak (2026) |
| 4 | **T7** rhythm | prosody costs more intelligibility than phonetics, and the schwa must precede the beat | Munro & Derwing (1999) |
| 5 | **T2** the remaining absent phones | measured as less problematic than /ð/ | Phintuyothin (2011) |
| 6 | **T10** /v/ ~ /w/ | one of only three features measured to break intelligibility | Sripracha (2005) |
| 7 | **T4** voiced obstruents | a frequent substitution with a measurable lead | Varapongsittikul (2024) |
| 8 | **T11** /z/ ~ /s/ | reuses T4's mechanism | Varapongsittikul (2024) |
| 9 | **T9** consonant clusters | coda clusters are the measurably harder half | Rungruang (2017) |
| 10 | **T14** tense vs lax | the duration habit is measured; the error rate is not | Potisuk et al. (1996) |
| 11 | **T5** approximants | contested for /ɹ/, so it runs once the platform has data | Suntornsawet (2022) vs Leong |
| 12 | **T15** linking and -ed | depends on T1's coda and T7's reduction | Abramson & Tingsabadh (1999) |
| 13 | **T12** /ʃ/ ~ /tʃ/ | measured as the **easiest** of the ten | Phintuyothin (2011) |
| 14 | **T13** loanwords | a reset, not a contrast, and it needs T6's rules | Sonthi (1978); Mek-yong (1965) |
| 15 | **T8** intonation | the entry point is a strength | Li (2015) |

## What these lessons must not do

Three constraints hold across all fifteen lessons, and each one has already been violated by the
teaching literature these lessons draw on.

- **Name a substitution the platform has not measured.** T5 names \[w] for the final /l/ because the
  measurement found it; it does not name \[n], because no measurement has.
- **Score a word that has no corpus cell.** Every item above states its reference or says `none`.
- **Grade an attempt from a prior.** A prior reorders the queue. It never scores, and it never
  appears in coaching text as a fact about the learner (Munro, 2018).

## Related

The four documents these lessons depend on, in the order they were read while drafting.

- [[lat.md/product/thai-l1-strand]] — the eight modules these lessons implement
- [[lat.md/research/thai-l1-evidence]] — every claim above, with its source and status
- [[lat.md/product/curriculum]] — the units these lessons attach to
- [[lat.md/product/learning-path]] — the ordering rules the Thai prior reorders within
