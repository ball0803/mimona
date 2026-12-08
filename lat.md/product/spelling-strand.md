# Spelling strand

The parallel axis that teaches the route from letters to sound, so a learner who meets a new word
can predict how to say it — and can tell when English refuses to be predictable.

> Described, not built. The predictor's reliability figures are re-derived by
> `scripts/curriculum/spelling_analysis.py`.

## Role

A curriculum strand that runs **in parallel** with stages 2 and 3: one spelling unit per focus
phone, plus a set of cross-phone pattern families.

Companions: [[lat.md/product/curriculum]] · [[lat.md/product/learning-path]] ·
[[lat.md/specs/lesson-package]]

---

## 1. Why this strand exists

Three reasons, in order of how much they matter.

**1. The app is already going to make a spelling prediction, so the learner had better be taught
it.** The engine's text path is CMUdict (126,052 word types) plus a rule-based fallback
(`letter_to_sound`, `english.rs:465-504`) for anything the dictionary does not have. The fallback is
**90 ordered rules** with left and right context — a small, teachable, *explicit* system:

```rust
// english.rs:411-428 — the whole rule set, in order
("", "tion", "", "ʃ ə n"), ("", "sion", "", "ʒ ə n"), ("", "ture", "", "tʃ ɚ"),
("", "ough", "#", "oʊ"), ("", "augh", "", "ɔ"), ("", "igh", "", "aɪ"), ("", "eigh", "", "eɪ"),
("", "tch", "", "tʃ"), ("", "dge", "", "dʒ"), ("", "sch", "", "s k"), ("", "ch", "", "tʃ"),
("", "sh", "", "ʃ"), ("", "th", "", "θ"), ("", "ph", "", "f"), ("", "wh", "", "w"), ("", "ck", "", "k"),
("", "ng", "#", "ŋ"), ("", "ng", "", "ŋ g"), ("", "qu", "", "k w"), ("#", "kn", "", "n"),
("#", "wr", "", "ɹ"), ("", "gh", "", ""), ("", "ee", "", "i"), ("", "ea", "", "i"),
("", "oo", "", "u"), ("", "ou", "", "aʊ"), ("", "ow", "#", "oʊ"), ("", "ow", "", "aʊ"),
("", "oi", "", "ɔɪ"), ("", "oy", "", "ɔɪ"), ("", "ai", "", "eɪ"), ("", "ay", "", "eɪ"),
("", "au", "", "ɔ"), ("", "aw", "", "ɔ"), ("", "ie", "#", "aɪ"), ("", "ie", "", "i"),
("", "ei", "", "eɪ"), ("", "ey", "#", "i"), ("", "oa", "", "oʊ"), ("", "ue", "#", "u"),
("", "er", "#", "ɚ"), ("", "er", "C", "ɝ"), ("", "ir", "", "ɝ"), ("", "ur", "", "ɝ"),
("", "or", "", "ɔ ɹ"), ("", "ar", "", "ɑ ɹ"), ("", "le", "#", "ə ɫ"), ("", "ed", "#", "d"),
("", "es", "#", "z"), ("C", "s", "#", "s"), ("V", "s", "#", "z"), ("", "y", "#", "i"),
("#", "y", "", "j"), ("C", "y", "", "aɪ"), ("", "e", "#", ""),
("", "a", "CV", "eɪ"), ("", "a", "", "æ"), ("", "e", "", "ɛ"), ("", "i", "CV", "aɪ"),
("", "i", "", "ɪ"), ("", "o", "CV", "oʊ"), ("", "o", "", "ɑ"), ("", "u", "CV", "u"),
("", "u", "", "ʌ"), ("", "y", "", "ɪ"),
("", "c", "e", "s"), ("", "c", "i", "s"), ("", "c", "y", "s"), ("", "c", "", "k"),
("", "g", "e", "dʒ"), ("", "g", "i", "dʒ"), ("", "g", "", "g"), ("", "x", "", "k s"),
("", "j", "", "dʒ"), ("", "q", "", "k"),
("", "b", "", "b"), ("", "d", "", "d"), ("", "f", "", "f"), ("", "h", "", "h"), ("", "k", "", "k"),
("", "l", "", "l"), ("", "m", "", "m"), ("", "n", "", "n"), ("", "p", "", "p"), ("", "r", "", "ɹ"),
("", "s", "", "s"), ("", "t", "", "t"), ("", "v", "", "v"), ("", "w", "", "w"), ("", "z", "", "z"),
```

The context codes: `#` = word boundary, `V` = vowel, `C` = consonant. A rule applies only when
**both** its left and its right context match (`match_ctx`, `english.rs:430-464`), and the rule
that fires is the **first one in table order** that matches. The table happens to be ordered
longest-grapheme-first, so in practice the longer grapheme wins — but the mechanism is the
ordering, not a longest-match rule, which is why each rule's context has to be read as part of
the rule rather than as a hint.

**2. The research says the two should be taught together.** The evidence on spelling–sound
regularity and on joint teaching is in §7 — the citations are pending the research task, but the
shape of the claim is settled enough to design against: regular words are learned better than
irregular ones, and the *orthography* is a genuine cue for pronunciation and stress.

**3. A pronunciation app that ignores spelling throws away half the learner's available
information.** A learner who has never seen the word "thought" still has the letters. The app
can turn that into a prediction, check it against the dictionary, and show exactly where English
refused to be regular.

---

## 2. What the app's own prediction is worth — measured

I ported the 90 rules out of `english.rs` and ran them against all 124,893 lowercase alphabetic
words in CMUdict, comparing the fallback's phone sequence with the dictionary's.

The port lives in
`analysis/spelling_analysis.py` beside this file and re-derives every number in this section —
`python3 analysis/spelling_analysis.py table` regenerates the curated table below and
`python3 analysis/spelling_analysis.py corpus` regenerates the corpus-wide figures. The numbers
below are that script's output, not my arithmetic.

### Headline numbers

| Measurement | Value |
| --- | --- |
| Exact phone-sequence match, all 124,893 CMUdict words | **15.3 %** |
| Correct **phone count** (right number of phones, wrong ones) | 62.5 % |
| Exact match on a curated sample of 152 word slots in 35 pattern families | **61.2 %** (93 of 152) |
| Exact match on the curated 116-word table in this section | **60.3 %** (70 of 116) |

The two numbers differ by four times, and the difference is informative: **the fallback is much
better on short, common words than on the dictionary as a whole.**

The full set is dominated by
long, morphologically complex words and proper nouns — exactly the words where a letter-to-sound
rule cannot cope.

**This is a good result for a fallback, and it is a bad result for a teaching system.** 15.3 % is
not something to teach as if it were right.

The denominator deserves a note. CMUdict has 124,926 keys made only of lowercase letters and
apostrophes, and 33 of them cannot be resolved at all: the engine strips apostrophes before the
lookup, so `don't` and `it's` never reach the rule table. They are **excluded rather than counted
as failures** — the fallback was never given a chance at them — which is why the denominator is
124,893 and not 124,926.

The curated sample is **152 word slots across 35 pattern families** — 146 distinct words, because
six words belong to two families each. It counts slots rather than vocabulary, because the
*families* are what is being sampled: a word that is interesting for two patterns is measured
twice. It is also a **different, wider list** from the 116-row table in this section, so the two
curated figures are independent of one another and neither is a re-run of the other.

### The named failure modes

Inspection of the mismatches gives five causes, and each is teachable:

| # | Failure mode | Example | What happens |
| --- | --- | --- | --- |
| 1 | **The "V + C + V → diphthong" rules fire far too eagerly** | `abolition` → `eɪboʊlaɪʃən` (should be `æbəlɪʃən`) | `a`+`CV`→`eɪ`, `o`+`CV`→`oʊ`, `i`+`CV`→`aɪ` fire on any vowel followed by consonant-then-vowel, which is most of English |
| 2 | **No unstressed-vowel reduction** | `abbreviation` → `æbbɹɛvɪeɪʃən` (should be `əbɹivieɪʃən`) | the fallback never reduces an unstressed vowel, so it produces `æ` where English has `ə`. The dictionary path *does* reduce (`reduce_vowel`, `english.rs:78`), the fallback does not. The `ə` that does appear in the fallback's output comes from the ARPAbet spelling `AH0` → `ə` (`english.rs:313`), not from a reduction step |
| 3 | **Word-final `-ed` / `-es` only apply after a boundary** | `walked` → `wælkd` (should be `wɔkt`) | the rules are `("","ed","#","d")` and `("","es","#","z")`, so they only fire word-finally — but English has `-ed` as /t/, /d/ and /ɪd/ |
| 4 | **Single letters are context-blind in one direction** | `get` → `dʒɛt` (should be `ɡɛt`) | `g`+`e`→`dʒ` fires on `get`; English has a hard `g` there |
| 5 | **The `-le` rule uses a dark /ɫ/ and an unpredictable vowel** | `table` → `tæbəɫ` (should be `teɪbəl`) | the rule outputs `ə ɫ`; English's final `-le` is a *light* /l/ and the vowel before it is unpredictable |

### The curated table — what the app predicts versus what English does

This is the artifact the spelling curriculum is built on. Every row is verified: the fallback
output is the engine's own, the dictionary output is CMUdict's, and both were produced by the
code in this repository.

Read the third column literally: it is **what the app's own letter-to-sound fallback would say**,
not what the app says for a word it knows. For a word in the dictionary the app uses the
dictionary; the fallback is what it reaches for on a word it has never seen. That is exactly the
prediction the learner is asked to make in step 4 of the ladder (`spell.transfer`), so this column
is the answer key for the strand's only generative exercise — and it is wrong 39.7 % of the time,
which is the point of showing it.

| Pattern | Word | The app's fallback predicts | English actually has | |
| --- | --- | --- | --- | --- |
| `-tion` | action | ækʃən | ækʃən | OK |
| `-tion` | nation | neɪʃən | neɪʃən | OK |
| `-tion` | station | steɪʃən | steɪʃən | OK |
| `-tion` | question | kwɛsʃən | **kwɛstʃən** | MISMATCH |
| `-sion` | vision | vaɪʒən | **vɪʒən** | MISMATCH |
| `-sion` | decision | dɛsaɪʒən | **dɪsɪʒən** | MISMATCH |
| `-ture` | picture | pɪktʃɚ | pɪktʃɚ | OK |
| `-ture` | future | futʃɚ | **fjutʃɚ** | MISMATCH |
| `-ough` | thought | θaʊt | **θɔt** | MISMATCH |
| `-ough` | though | θoʊ | **ðoʊ** | MISMATCH |
| `-ough` | through | θɹoʊ | **θɹu** | MISMATCH |
| `-ough` | bought | baʊt | **bɑt** | MISMATCH |
| `-ough` | tough | toʊ | **tʌf** | MISMATCH |
| `-ough` | rough | ɹoʊ | **ɹʌf** | MISMATCH |
| `-ough` | cough | koʊ | **kɑf** | MISMATCH |
| `-ough` | enough | ɛnoʊ | **ɪnʌf** | MISMATCH |
| `-ough` | dough | doʊ | doʊ | OK |
| `-augh` | daughter | dɔtɚ | dɔtɚ | OK |
| `-augh` | caught | kɔt | **kɑt** | MISMATCH |
| `-igh` | night | naɪt | naɪt | OK |
| `-igh` | light | laɪt | laɪt | OK |
| `-igh` | right | ɹaɪt | ɹaɪt | OK |
| `-igh` | high | haɪ | haɪ | OK |
| `-igh` | might | maɪt | maɪt | OK |
| `tch` | watch | wætʃ | **wɑtʃ** | MISMATCH |
| `tch` | match | mætʃ | mætʃ | OK |
| `dge` | bridge | bɹɪdʒ | bɹɪdʒ | OK |
| `sch` | school | skul | skul | OK |
| `sch` | scholar | skoʊlɑɹ | **skɑlɚ** | MISMATCH |
| `ch` | cheap | tʃip | tʃip | OK |
| `ch` | church | tʃɝtʃ | tʃɝtʃ | OK |
| `sh` | ship | ʃɪp | ʃɪp | OK |
| `sh` | shop | ʃɑp | ʃɑp | OK |
| `th` | think | θɪnk | **θɪŋk** | MISMATCH |
| `th` | three | θɹi | θɹi | OK |
| `ph` | phone | foʊn | foʊn | OK |
| `ph` | photograph | foʊtɑɡɹæf | **foʊtəɡɹæf** | MISMATCH |
| `wh` | white | waɪt | waɪt | OK |
| `ck` | back | bæk | bæk | OK |
| `ck` | pick | pɪk | pɪk | OK |
| `ng` | sing | sɪŋ | sɪŋ | OK |
| `ng` | long | lɑŋ | **lɔŋ** | MISMATCH |
| `qu` | quick | kwɪk | kwɪk | OK |
| `qu` | quiet | kwit | **kwaɪət** | MISMATCH |
| `kn` | know | noʊ | noʊ | OK |
| `kn` | knife | naɪf | naɪf | OK |
| `wr` | write | ɹaɪt | ɹaɪt | OK |
| `wr` | wrong | ɹɑŋ | **ɹɔŋ** | MISMATCH |
| `-gh` | laugh | lɔ | **læf** | MISMATCH |
| `ee` | see | si | si | OK |
| `ee` | need | nid | nid | OK |
| `ee` | green | ɡɹin | ɡɹin | OK |
| `ea` | eat | it | it | OK |
| `ea` | read | ɹid | ɹid | OK |
| `oo` | moon | mun | mun | OK |
| `oo` | food | fud | fud | OK |
| `oo` | look | luk | **lʊk** | MISMATCH |
| `ou` | out | aʊt | aʊt | OK |
| `ou` | house | haʊs | haʊs | OK |
| `ow` | now | noʊ | **naʊ** | MISMATCH |
| `ow` | town | taʊn | taʊn | OK |
| `ow` | down | daʊn | daʊn | OK |
| `oi/oy` | oil | ɔɪl | ɔɪl | OK |
| `oi/oy` | boy | bɔɪ | bɔɪ | OK |
| `ai/ay` | rain | ɹeɪn | ɹeɪn | OK |
| `ai/ay` | day | deɪ | deɪ | OK |
| `au/aw` | autumn | ɔtʌmn | **ɔtəm** | MISMATCH |
| `au/aw` | saw | sɔ | sɔ | OK |
| `ey` | they | θi | **ðeɪ** | MISMATCH |
| `ey` | key | ki | ki | OK |
| `ey` | money | moʊni | **mʌni** | MISMATCH |
| `oa` | boat | boʊt | boʊt | OK |
| `oa` | coat | koʊt | koʊt | OK |
| `ar` | car | kɑɹ | kɑɹ | OK |
| `ar` | star | stɑɹ | stɑɹ | OK |
| `ir/ur` | bird | bɝd | bɝd | OK |
| `ir/ur` | first | fɝst | fɝst | OK |
| `ir/ur` | turn | tɝn | tɝn | OK |
| `or` | for | fɔɹ | fɔɹ | OK |
| `or` | more | mɔɹ | mɔɹ | OK |
| `or` | work | wɔɹk | **wɝk** | MISMATCH |
| `or` | short | ʃɔɹt | ʃɔɹt | OK |
| `-le` | table | tæbəɫ | **teɪbəl** | MISMATCH |
| `-le` | little | lɪttəɫ | **lɪtəl** | MISMATCH |
| `-le` | simple | sɪmpəɫ | **sɪmpəl** | MISMATCH |
| `-ed` | walked | wælkd | **wɔkt** | MISMATCH |
| `-ed` | wanted | wæntd | **wɔntɪd** | MISMATCH |
| `-es` | boxes | boʊksz | **bɑksəz** | MISMATCH |
| `-es` | churches | tʃɝtʃz | **tʃɝtʃɪz** | MISMATCH |
| `y` | my | mi | **maɪ** | MISMATCH |
| `y` | yes | jz | **jɛs** | MISMATCH |
| `y` | happy | hæppi | **hæpi** | MISMATCH |
| `y` | city | saɪti | **sɪti** | MISMATCH |
| `c` | cat | kæt | kæt | OK |
| `c` | cent | sɛnt | sɛnt | OK |
| `c` | ice | aɪs | aɪs | OK |
| `c` | music | musɪk | **mjuzɪk** | MISMATCH |
| `g` | go | ɡɑ | **ɡoʊ** | MISMATCH |
| `g` | get | dʒɛt | **ɡɛt** | MISMATCH |
| `g` | gem | dʒɛm | dʒɛm | OK |
| `x` | box | bɑks | bɑks | OK |
| `x` | six | sɪks | sɪks | OK |
| `x` | next | nɛkst | nɛkst | OK |
| `x` | tax | tæks | tæks | OK |
| `silent-e` | make | meɪk | meɪk | OK |
| `silent-e` | time | taɪm | taɪm | OK |
| `silent-e` | note | noʊt | noʊt | OK |
| `silent-e` | name | neɪm | neɪm | OK |
| `silent-e` | like | laɪk | laɪk | OK |
| `er` | her | hɚ | **hɝ** | MISMATCH |
| `er` | here | hɛɹ | **hiɹ** | MISMATCH |
| `er` | after | æftɚ | æftɚ | OK |
| `ie` | field | fild | fild | OK |
| `ei` | receive | ɹɛseɪv | **ɹəsiv** | MISMATCH |
| `ue` | value | veɪlu | **vælju** | MISMATCH |
| `ue` | queue | kwɛu | **kju** | MISMATCH |

**What the table says, in one line:** the *whole-word* rules that hold up are the genuinely
lexical ones — silent-e, `-igh`, `-tion`, `-tch`, `-dge`, `kn`, `wr`, `x`, `ph`, `sh`, `ch` — and
the *context-sensitive* single letters, the inflections and the vowel-letter families are where
the spelling of English stops being predictable.

Note the **`-ough` row is the worst family in the table: only `dough` comes out right**, 1 of 9.
`thought`, `though`, `through`, `bought`, `tough`, `rough`, `cough` and `enough` all come out
wrong, and corpus-wide English `-ough` is only **3.6 %** exact. That is not because the `ough`
rule is broken — it fires correctly on the word-final case — but because the other cases route
through `ou`→`aʊ` / `gh`→silent and land on the wrong vowel. `-ough` is the classic exception
family, and the measurement agrees with the mnemonic.

---

## 3. The spelling strand's lessons

The three parts of the strand: the four-step ladder each focus phone gets, the per-phone
spelling units, and the cross-phone pattern families that cut across phones.

### 3.1 The four-step spelling ladder, per focus phone

Runs in parallel with the pronunciation ladder
([[lat.md/product/curriculum]] §1.1).

| Step | Sub-lesson id | What the learner does | Template | Scored on |
| --- | --- | --- | --- | --- |
| 1 | `spell.identify` | sees a letter or grapheme, picks the sound it makes | `perception` | choice |
| 2 | `spell.read` | sees a written word, says it | `production` | the phone scores, plus the G2P source |
| 3 | `spell.write` | hears the sound, writes the letters | `production` | the spelling, against the dictionary's |
| 4 | `spell.transfer` | meets a **novel** word and predicts it | `application` | the prediction, against the app's own fallback |

Step 4 is the one that matters and the one the app is uniquely able to do: **it can show the
learner's prediction, the engine's fallback prediction, and the dictionary's answer, side by
side.**

### 3.2 The per-phone spelling units

One unit per focus phone, each a pattern set plus its exceptions.

| Phone | Spelling patterns that make it | The exceptions to teach |
| --- | --- | --- |
| /ə/ | the vowel of `a`, `o`, `u` in a reduced syllable: `-tion` `-sion` `-ate` `-ity` `-ous` `-er` `-el` `-le` | English writes reduced vowels with a full vowel letter — the spelling never tells you |
| /ɪ/ | `i` (happy), `y` (city), `e` (bread), `ui` (build), `a` (chance), `-ier` `-y` | the `y` family: `y` = /ɪ/ (happy) or /aɪ/ (city) or /j/ (yes) or /i/ (happy) is the *same letter*, four sounds |
| /iː/ | `ee`, `ea`, `e` (be), `ie`, `ei`, `ey` | `read` is /riːd/ and `read` (past) is /rɛd/ — one spelling, two pronunciations |
| /æ/ | `a` (cat), `ai` (said), `a` before a consonant | `-a` before `-tion` is /eɪ/ (`nation`), before `-r` is /ɑ/ (`car`) |
| /ɛ/ | `e`, `ea`, `air`/`are` | `ea` = /iː/ (`eat`) or /ɛ/ (`bread`) — one pair, two sounds |
| /ʌ/ | `u` (cup), `o` (son), `ou` (young), `oo` (blood) | `oo` = /uː/ (`moon`) or /ʊ/ (`book`) or /ʌ/ (`blood`) — three sounds, one pair |
| /ɑː/ | `ar` (car), `al` (ball), `au` (aunt), `aw` | `ar` = /ɑɹ/ (`car`) or /ɚ/ (`far`) — the vowel depends on the `r` |
| /ɹ/ | `r`, `wr` (write), `kn` (know) — no, that is `n` | `r` after a vowel is often silent: `car`, `her`, `for` |
| /l/ | `l`, `ll` | `-le` at the end of a syllable is /əl/ (`table`), which the engine's rule gets wrong twice over |
| /θ/ | `th` (thin), `ph` is /f/ not /θ/ | `th` = /θ/ (`thin`) or /ð/ (`this`) — voicing is not visible in the spelling |
| /ð/ | `th` (this, they) | same letters, voiced; and `-e` endings make it voiced (`the` vs `they`) |
| /tʃ/ | `ch` (chair), `tch` (match), `-ture` | `ch` = /tʃ/ (`chair`) or /k/ (`school`) or /ʃ/ (`machine`) |
| /dʒ/ | `j` (jam), `dge` (bridge), `-ge` | `g` = /dʒ/ (`gem`) or /g/ (`get`) |
| /ŋ/ | `ng` (sing) | `ng` at the end is /ŋ/ (`sing`) but inside a word it is /ŋɡ/ (`finger`) |
| /ʃ/ | `sh` (ship), `ti`/`ci` in `-tion` | `-tion` is /ʃən/ but `-sion` is /ʒən/ — one letter of difference, two sounds |
| /ʒ/ | `s` in `-sion`, `z` in `-sure` | `/ʒ/` has no reliable spelling of its own; the corpus has 2 tokens of it in 1 word |

### 3.3 The cross-phone pattern families

These cut across phones and belong in their own units, because the *family* is the lesson, not the
sound.

| Unit | Pattern family | What it teaches |
| --- | --- | --- |
| `en.spell.suffix` | `-tion` `-sion` `-ture` `-cious` `-tious` `-geous` `-ity` `-ate` | the most productive part of English spelling, and it is **morphological**: it predicts the stress too (`-tion` is stressed on the previous syllable) |
| `en.spell.silent` | silent `e`; `kn` `wr` `mb` `gh` `ps` `pn` | the letters that carry no sound, and why the `e` is not there to be heard |
| `en.spell.vowel` | the vowel-letter families: `ee/ea` `oo` `ai/ay` `oa` `ou/ow` `oi/oy` `au/aw` `ie/ei` `ue` `ar/or/er/ir/ur` | that a vowel letter is a *set* of sounds decided by context, and the contexts are learnable |
| `en.spell.cg` | `c` and `g` before `e`/`i`/`y` | the "magic e" rule — and the exceptions (`get`, `giant`, `gear`) |
| `en.spell.y` | `y` as a vowel and as a consonant | four sounds, one letter, decided by position |
| `en.spell.inflect` | `-s` `-es` `-ed` `-ing` `-er` `-est` | English inflection is **phonological**: `-s` is /s/ ~/z/ ~/ɪz/, `-ed` is /t/ ~/d/ ~/ɪd/, and the spelling changes to preserve it (`hop`→`hopped`/`hopping`) |
| `en.spell.morph` | `-ly` `-ful` `-ness` `-tion` `-ment` `-able` | suffixes that create new syllables and move the stress |

The inflection unit is the most valuable one for a pronunciation app, because it is where
spelling and pronunciation are *the same system*: the learner who knows that `-ed` after /t/ is
/t/ is predicting a sound from a letter, and the learner who knows that `-s` after a voiced
sound is /z/ is doing connected speech at the same time.

---

## 4. The lesson that this strand makes possible, and no other app has

**"Your prediction vs the app's prediction vs the dictionary."**

```text
Word:  THOUGHT
Your prediction:  /θɔt/        (you applied "-ough" → /ɔ/, as in "dough")
The app's rule:   /θaʊt/       (the engine's rules: "ou" → /aʊ/, then silent "gh")
The dictionary:   /θɔt/        (CMUdict)
```

That three-way comparison is the whole pedagogy of this strand in one screen:

- When the learner's prediction matches, they have generalised the pattern.
- When the app's rule and the dictionary disagree, the learner is looking at a **rule failure**,
  and the app can say so honestly: *"the app's rule is wrong here; English says /θɔt/ because
  `-ough` is not regular."*
- When the learner's prediction and the dictionary differ but the app's rule agrees, the learner
  was wrong in a way the app can name.

The example is chosen so that the learner is **right** and the app's rule is **wrong**, which is
the state that has to be handled most carefully. A learner who has correctly learned that English
`-ough` is /ɔ/ has been taught something true, and the app's rule is the thing in question. If the
app presented its own prediction as the answer, the lesson would tell a correct instinct that it
was wrong — which is the one outcome this strand must never produce.

**The app should never present its own fallback as the truth.** The dictionary is the truth; the
fallback is a guess, and this strand is built on showing the guess as a guess. That is consistent
with the project's existing rule: the app states its uncertainty
(`lat.md/specs/scoring-spec` §Hard rules — "no silent degradation"), and it never grades on a
model's output as if it were a reference (`lat.md/adr/0005`).

### What it needs from the engine and the pack

| Need | Where it comes from | Status |
| --- | --- | --- |
| the dictionary's pronunciation for a word | CMUdict, via `EnglishG2P::word()` | exists |
| the fallback's prediction for a word | `letter_to_sound()`, `english.rs:465-504` | exists but is **not exposed over IPC** |
| the *spelling* of the target | the word string itself | exists |
| the G2P source flag | the target spec already has `g2p_source: "espeak"` for the eSpeak fallback | exists, but the engine's **own** fallback is not flagged |
| a spelling-to-sound alignment for teaching | a new command over `letter_to_sound` that returns the rule fired and its span | **does not exist** — new work |

That last row is the one piece of new engineering this strand needs, and it is small: expose the
rule table, the rule that fired, and the character span, so the app can highlight the letters
that produced the sound.

**And a change to the target contract.** The target spec already says the out-of-vocabulary path
falls back to eSpeak (`lat.md/specs/target-spec` §The word path), but the research found eSpeak's
output is **not inventory-safe** (`lat.md/research/environment`). The app has two fallbacks
available — eSpeak and the engine's own 90 rules — and it should use the engine's, because the
engine's rules are (a) inventory-safe by construction, and (b) **teachable**, which is the whole
point of this strand. That is a change to the word path, not to the contract shape.

---

## 5. Where this strand meets the pronunciation ladder

The two strands are parallel, and they join at two points.

| Pronunciation sub-lesson | Spelling sub-lesson | What the join teaches |
| --- | --- | --- |
| `word.initial` / `word.medial` / `word.final` | `spell.read` | the sound in the word, and the letters that produced it |
| — | `spell.transfer` | the sound in a word the learner has never seen, predicted from the letters alone |

The join is what makes the strand worth building: **the transfer exercise is the only exercise in
the whole curriculum that tests whether the learner has learned a rule rather than memorised a
word.** Everything else in the app is retrieval; this is generation.

---

## 6. The sub-lesson ladder for the spelling strand, in full

| Step | id | Exercises | Corpus requirement | Reference |
| --- | --- | --- | --- | --- |
| 1 | `spell.identify` | grapheme → sound, 4-way choice | none needed — it is a choice | — |
| 2 | `spell.read` | read a written word aloud | the word must be in CMUdict **and** in the reference corpus, if the answer is to be scored | the phone norms |
| 3 | `spell.write` | hear the sound, spell it | the word must be in CMUdict | CMUdict's own spelling |
| 4 | `spell.transfer` | a novel word: predict, then check | **none** — this is the point | the app's fallback vs the dictionary |

Step 4 needs **no corpus reference at all**, which makes it the one spelling exercise that works
before the reference corpus grows. That is worth noting: it is the cheapest content in the app.

---

## 7. Sources

The pattern behaviour in §2 is **measured from this repository's own code**, not cited:

`vendor/chimera-vocal-synth/crates/chimera/src/phonetics/english.rs:411-504` — the rule table
(`RULES`, `:411-428`), `match_ctx` (`:430-464`), `letter_to_sound` (`:465-504`) — together with
`reduce_vowel` and `FUNCTION_WORDS` (`:73-82`), against
`vendor/chimera-vocal-synth/public/data/cmudict.txt.gz`.

The pedagogical claims — spelling–sound regularity and its effect on learning, grapheme–phoneme
correspondence teaching, the orthographic structure of English, spelling as a prosodic cue, and
whether spelling and pronunciation should be taught together — are cited in
[[lat.md/product/curriculum]] §11 and in the research bibliography.

The methodological precedent for the *approach* is well established and worth naming here:
the grapheme–phoneme correspondence tradition (Bebout, 1985; Temple, 1985; Ryder & Graves, 1980)
and the spelling-regularity literature (Nagy, Anderson & Schabler, 1985) both treat the
grapheme→phoneme mapping as **context-sensitive and rule-like**, not as a lookup. The app's
90 rules are a crude instance of exactly that idea, and the strand works because the learner is
taught the rule *and* its failure rate.

Three findings from that literature change how this strand has to be built. They are set out with
their references in `lat.md/research/spelling-pattern-evidence`:

- **Consistency, not regularity, is what predicts word learning.** Jared (2002) and Cortese &
  Simpson (2000) show that what predicts naming time is how *consistent* a word's spelling is —
  how many other words share its spelling — not whether it is regular in the binary sense. The
  strand therefore teaches the **predictable majority and names the exceptions**, rather than
  teaching rules as laws. This is the same conclusion the measurement in §2 reaches from the other
  direction: a family that is 1-of-9 exact (`-ough`) is a family to *describe*, not to drill.
- **Irregularity hurts most where it is invisible, and vowels carry most of it.** Share (1995)
  reviews the evidence that irregularity concentrates in the vowels and that exception words need
  their own treatment rather than a footnote to a rule. It is why this document gives `-ough` a
  family and a measured failure rate instead of a sentence.
- **Orthography gives a target that is precise but sometimes misplaced.** Welby, Spinelli & Bürki
  (2022) found L2 learners do use orthography to predict a novel word's acoustics — and that the
  orthographic target is sometimes *misplaced*. The same effect in Bürki, Welby, Clément &
  Spinelli (2019). This is exactly why the strand's answer key is the **dictionary's**
  pronunciation and never the app's own fallback: the learner's orthographic guess is a real
  signal about the word and a poor signal about the sound.

And on prioritisation: **functional load** ranks segmental contrasts by communicative importance
(Brown, 1988; Brown, 1995). The ranking is contested in its details — Gilner (2023) gives a
new ranking from corpus data and notes that Brown's does not explain the origin of the ordering —
so it is used here only to order what the app teaches, never as a claim about the underlying
theory.

---

## 8. Open forks

Five forks this strand raises, and the recommendation the measurements and the evidence
support for each of them.

| # | Fork | Recommendation |
| --- | --- | --- |
| 1 | Should the app use the engine's 90 rules or eSpeak for an out-of-dictionary word? | **The engine's rules** — inventory-safe by construction, and teachable. eSpeak's output is not inventory-safe (`lat.md/research/environment`) and cannot be taught |
| 2 | Should the app show its own fallback prediction to the learner? | **Yes** — as a labelled guess, next to the dictionary's answer. It is the only way the strand can be honest about the 15.3 % |
| 3 | Should the app teach the *dictionary's* spelling or the learner's own? | The **dictionary's** — the learner is learning English, and the spelling curriculum must match the dictionary the app uses |
| 4 | Is spelling in scope for a pronunciation app at all? | **Yes**, given `lat.md/product/vision`'s package types already include "dictionary packages" and the platform's stated purpose is a *personal pronunciation dictionary* — which the learner will populate with new words |
| 5 | Where does this strand sit in the stage numbering? | **Parallel to stages 2–3**, not a new stage: spelling is a second axis on the same phones, and the app's own stage list should not grow for it |
