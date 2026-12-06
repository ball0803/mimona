# ADR-0005 — Vowels scored acoustically; CTC used for alignment, not identity

**Status:** Accepted

**Context.**
The phone-level CTC models available for forced alignment —
`facebook/wav2vec2-lv-60-espeak-cv-ft` and `facebook/wav2vec2-xlsr-53-espeak-cv-ft`, both
`Wav2Vec2ForCTC` with a 392-token eSpeak-style vocabulary — are trained on **native** speech.

That creates an asymmetry that would silently corrupt the product. A learner who speaks English
with a non-native accent produces vowel formants that are audibly different but phonetically
legitimate. The CTC model, asked "which phone is this?", will answer the native phone it was
trained on. Using that answer as the score means the product penalises the learner for having an
accent, on the exact dimension — vowel quality — where acoustic measurement is genuinely
accent-independent.

The same models are still exactly right for **alignment**: we know the target phone sequence in
advance, so the model only has to find *when* each phone occurred, not *which* one it was.

**Decision.**
We will split the two jobs.

- **Alignment** uses the phone CTC model via forced alignment against the known target phone
  sequence. Its job is timing and segmentation only.
- **Vowel identity and vowel quality** are measured acoustically: LPC formants of the learner's
  aligned vowel frames against the model's own `vowel_table()` targets for F1/F2/F3, and against
  native-speaker distributions for the position in the vowel space.
- **Consonant identity** uses CTC posteriors, but as a *relative* comparison against the
  competing phones at that slot, and never as a bare argmax.
- When CTC identity and acoustics disagree, the UI reports the acoustic reading and says the
  identity is uncertain, rather than asserting a wrong phone.
- The mapping from the model's 392-token vocabulary to Chimera's IPA inventory is generated, not
  hand-typed, and unit-tested against all 72 consonants and 35 vowels.

**Consequences.**
- (+) The product measures pronunciation, not accent. This is the difference between an ELSA-like
  product and an accent detector.
- (+) Vowel errors — the most common L2 problem — are caught with the measurement that is most
  reliable for them.
- (−) Vowel scoring needs real signal processing (LPC, order 12) rather than a model output, so
  it is more code than "read the logits". The LPC path already exists in
  `crates/chimera/src/analysis/lpc.rs`.
- (−) Acoustic vowel scoring needs per-phone calibration against the reference corpus, not just a
  threshold. That is what [[lat.md/specs/scoring-spec]] pins down.
- (−) Consonant identity remains weaker than vowel identity, because consonant cues are acoustic
  too but harder to reduce to a single number. Stated plainly in the UI rather than hidden.
- Constraint inherited by every later scoring change: no sub-score may rest on a native-speech
  model's raw output for a learner whose accent differs from its training data.
