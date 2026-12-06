# ADR-0004 — TSP is the reference corpus; larger corpora extend it

**Status:** Accepted

**Context.**
The reference corpus determines what "correct" means for every duration and timing score. Three
options were considered: the TSP Speech Database already vendored in Chimera's repository, a
larger native corpus such as CMU Arctic or LibriSpeech, or a corpus of non-native speakers.

TSP is unusual in being *already aligned*: `tools/tsp/alignment.tsv.gz` ships word and phone
tiers with start and end times for 1,374 real recordings, produced by Montreal Forced Aligner
3.4.3 with the `english_us_arpa` v3.0.0 acoustic model and settings chosen so every alignment is
reproducible and speaker-independent (`mfa.yaml`: no dither, no speaker adaptation). The corpus
itself is Simplified BSD, 12 female and 11 male adults, 48 kHz, anechoic.

A larger corpus buys breadth — more speakers, more phonetic contexts — but the alignments have to
be produced first, and MFA install friction on Python 3.13 is real.

A learner corpus would be the most correct answer for accent robustness, but it is a licensing
and procurement problem rather than an engineering one.

**Decision.**
We will use **TSP as the v1 reference corpus**, and treat larger corpora as an extension phase.

- Norms are derived offline from `tools/tsp/alignment.tsv.gz`; the audio download is optional.
- Reference data and its licences (TSP BSD, `english_us_arpa` CC BY 4.0) are recorded in
  [[lat.md/research/feasibility]].
- Extending to a larger native corpus, and to per-accent norm sets, is
  [[lat.md/plans/work-plan]] Phase 5 — parallelisable, and not on the critical path.
- MFA stays in an isolated `uv`-managed Python 3.12 environment and is never in the request path.

**Consequences.**
- (+) Norms are available almost immediately, because the expensive part (alignment) is done.
- (+) The reference pipeline is upstream's own, so its reproducibility and licence handling are
  already settled.
- (+) A ready-made benchmark falls out for free: the same alignments double as ground truth for
  the alignment accuracy gate in [[lat.md/qa/verification]].
- (−) 23 speakers over 72 Harvard sentences is narrow. Curriculum v1 must stay small enough that
  every phone it drills has a norm — this directly bounds [[lat.md/product/curriculum]].
- (−) Mostly Canadian English. For US-vs-other accent differences, Phase 5 needs a wider corpus.
- (−) Norms age if the corpus is not re-derived when the scoring formula changes; the plan makes
  norm refresh part of any scoring change.
