# ADR-0002 — Native-speaker norms are the ground truth for scoring

**Status:** Accepted

**Context.**
An ELSA-style product answers one question: *is this learner speaking like a native speaker?*
Every scoring decision follows from that question, so the reference distribution must be native
speakers and nothing else.

Three candidate references exist, and they disagree. Another TTS would only measure
model-to-model similarity — it would score a learner against a synthesiser's quirks, which is
exactly the thing the product is supposed to fix. Raw ASR transcript text is worse: upstream
measured Whisper at **37 % word error rate on the synth's own sentences** against 2.7 % on real
recordings, and for a learner whose accent differs from the model's training data, ASR text
conflates *accent* with *mispronunciation*.

Chimera's own repository already solves the reference problem: `tools/tsp/` ships the TSP Speech
Database (P. Kabal / McGill, Simplified BSD) with **1,374 real recordings already aligned by
Montreal Forced Aligner** at word and phone tier, and `chimera compare tsp` already computes, per
term, the speakers' centre and spread.

**Decision.**
We will score the learner against **real native-speaker distributions**, using the TSP alignments
as the v1 reference corpus and extending them later.

- Every sub-score names the measurement it comes from **and** the reference distribution it is
  compared against. A score without both is not shippable. See [[lat.md/specs/scoring-spec]].
- Vowel accuracy is measured acoustically (LPC formants against the model's vowel table), never
  from an ASR transcript. See [[lat.md/adr/0005-acoustic-vowel-scoring-over-ctc-identity]].
- The corpus choice itself is [[lat.md/adr/0004-tsp-as-reference-corpus]].

**Consequences.**
- (+) The product measures the thing it claims to measure: convergence toward native speech.
- (+) The reference data is already aligned, so v1 norms are days of work, not months.
- (+) Sub-scores become interpretable: "your /ə/ is 90 Hz above the native norm in F1" is a
  statement about native speech, not about a model.
- (−) TSP is 23 speakers, mostly Canadian English, over Harvard sentences. Narrow coverage means
  the v1 curriculum must be small enough for the norms to exist — see [[lat.md/product/curriculum]].
- (−) Native norms are *not* the right target for a learner's own accent; they are the target for
  the trajectory. Accent-aware norms require a learner corpus, which is a procurement problem,
  not an engineering one.
- (−) Every scoring change must re-derive against the corpus, so a scoring change without a
  norm refresh silently compares against stale distributions.
