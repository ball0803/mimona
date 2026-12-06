# Curriculum

Which sounds the v1 curriculum drills, which words it uses, and how the drill items are built.

> Small enough that every phoneme has a native-speaker norm behind it. That constraint is the whole design of this section.

## The constraint that sizes it

Every duration and timing score needs a native-speaker distribution for that phone, in that word
position, from the reference corpus. The corpus is the TSP Speech Database: 23 speakers reading
72 Harvard sentences ([[lat.md/adr/0004-tsp-as-reference-corpus]]).

That is a **narrow** corpus. A curriculum of arbitrary English words would put phones in word
positions the corpus never covers, and those scores would have no reference. So the curriculum is
sized by what the norms can support, not by what a word list would like.

## v1 scope: six focus phones

| Focus | Target IPA | Why it is in v1 | Minimal-pair contrast |
| --- | --- | --- | --- |
| schwa | /ə/ | the most frequent English vowel and the most common L2 target; present in nearly every multi-syllable word | /ə/ ~ /ʌ/ (about, buttercup) |
| near-close front unrounded | /ɪ/ | routinely confused with /iː/ | ship ~ sheep, live ~ leave |
| voiceless dental fricative | /θ/ | commonly substituted with /s/ or /f/ | think ~ sink ~ pink |
| voiced dental fricative | /ð/ | commonly substituted with /z/ or /d/ | then ~ den |
| alveolar approximant | /ɹ/ | commonly substituted with /l/ | right ~ light, road ~ load |
| open-mid front unrounded | /æ/ | vowel-length confusion | bad ~ bed, man ~ men |

Six sounds is enough to prove the pipeline end to end — synthesis, capture, alignment, scoring,
visuals — before any content investment beyond the pilot set.

## Item structure

Each drill item is:

| Field | Value | Source |
| --- | --- | --- |
| word | an English word containing the focus phoneme | curated list |
| focus | the target IPA symbol | curated |
| target IPA | the full phoneme sequence with stress | Chimera's CMUdict G2P |
| target timings | per-phoneme `t0`/`t1` | Chimera's `Plan` |
| vowel targets | F1/F2/F3 and articulator patch for each vowel | `vowel_table()` |
| consonant targets | articulator coords, dominant articulators, constriction area | `PhonemeDef` |
| reference | the TSP sentences containing this word, with their native durations | derived offline |

The last row is the honest part: **a word that does not appear in the corpus gets duration scores
only for phones whose position is covered, and the UI says so**. Alternatively, the item is
replaced by a corpus word that does contain the focus phone.

## Minimal-pair drills

The contrast pairs above are the pedagogically sharpest part of the curriculum, because the two
words differ in exactly one phone and nothing else. For a pair, the app can present:

1. the model audio of both words,
2. the two target spectrograms overlaid on the differing phone,
3. the articulator targets side by side — the same articulator, in two positions,
4. the learner asked to say one, then the other, with the score comparing their two attempts
   against each other as well as against the norm.

That last point matters: comparing the learner's own two attempts removes the accent variable
that [[lat.md/adr/0005-acoustic-vowel-scoring-over-ctc-identity]] warns about. It is a
self-consistent measurement that works even without accent-specific norms.

## Content authoring rules

The rules that keep every drill item inside what the reference corpus supports.

- Every word listed with the corpus sentences it appears in. A word with no corpus coverage is
  not in v1.
- Every focus phone has at least one minimal pair that differs only in that phone.
- Word choice is **US English**, because CMUdict is US and the corpus is Canadian — the two are
  close enough for v1, and the difference is stated in the UI rather than hidden.
- Words are short (one to three syllables) so a turn-around stays under 2 seconds and the
  phoneme timeline stays readable.

## Growth path

How the curriculum grows as more reference data becomes available.

| Phase | Curriculum change | Enabled by |
| --- | --- | --- |
| v1 | six focus phones, corpus-supported words | TSP norms ([[lat.md/plans/work-plan]] Phase 3) |
| Phase 5 | more phones and more words | larger aligned corpus ([[lat.md/adr/0004-tsp-as-reference-corpus]]) |
| later | per-accent norm sets, learner's own voice as the reference | a learner corpus |

## What the curriculum must not do

The boundaries the curriculum stays inside, stated as rules.

- Expand beyond what the norms support. A word with no reference makes a score that means
  nothing.
- Include words whose focus phone is not the one being drilled. The focus is fixed per item.
- Introduce British spellings in v1.
