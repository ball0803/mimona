# Scoring service

The Python service that turns a recorded attempt into a scorecard: forced alignment, acoustic measurement, and comparison against native-speaker norms.

> It owns alignment, measurement and reference norms. It does not synthesise, and it does not render.

## Why a separate service

Three forces push scoring out of the client. The phone CTC models and the HF stack are Python.
Montreal Forced Aligner, Whisper and the corpus tooling are Python. And the reference norms are
data, not code — they change without an app release.

The split also keeps the rule from [[lat.md/architecture/overview]] honest: the client renders
measurements, the service decides what they mean.

## Stack

The runtime, libraries and tools the scoring service runs on.

| Concern | Choice | Note |
| --- | --- | --- |
| Runtime | Python 3.12 in a `uv` venv | 3.13 has the worst MFA wheel coverage; upstream uses 3.12 for the same reason |
| API | FastAPI + uvicorn | installed in `.venv` (CPython 3.12.12) |
| Alignment | wav2vec2 phone CTC + forced alignment | `facebook/wav2vec2-lv-60-espeak-cv-ft` or the XLSR-53 variant; 392-token vocabulary |
| Runtime deps | torch 2.9.1+cpu, torchaudio 2.9.1+cpu, transformers 4.57.6 | in `.venv`; CPU-only, because the CTC model runs on CPU |
| Formants | LPC, order 12, on a band at the rate nearest 12 kHz | mirrors `estimate_formants` in `crates/chimera/src/analysis/lpc.rs`; the band is not optional — order 12 spreads six pole pairs over whatever band it is given, so a wider band returns no formant at all and a narrower one returns a spurious root between F1 and F2 |
| Reference norms | derived from TSP alignments | see [[lat.md/adr/0004-tsp-as-reference-corpus]] |
| Storage | SQLite (attempts, scores) | written by the client; the service reads and writes the same file |
| Offline tooling | separate envs | MFA in `~/.cache/chimera-mfa`, Whisper in `~/.cache/chimera-asr` — never in the request path |

## Alignment

The target phone sequence is **known** before alignment starts: it comes from Chimera's planner,
with exact `t0`/`t1` per phone. So this is forced alignment of a known sequence, not free
vocabulary ASR — a far more accurate and far cheaper problem.

The service needs an explicit mapping from the model's 392-token eSpeak-style vocabulary to
Chimera's IPA inventory. That mapping is **generated** from the model tokenizer crossed with the
inventory, and unit-tested against all 72 consonants and 35 vowels. A hand-typed table will drift.

Accuracy is benchmarked against MFA ground truth on the TSP alignments — see
[[lat.md/qa/verification]] for the ≥90 % phone-boundary agreement gate.

## Measurement

Every signal the service measures, the method used, and the reference it is compared against.

| Signal | Method | Reference |
| --- | --- | --- |
| Vowel timbre | LPC F1/F2/F3 per aligned vowel frame | `vowel_table()` targets + native norm band |
| Phone duration | aligned segment length | native per-phone distribution, by word position |
| Phone identity | CTC posterior, relative to competitors | the competing phones' posteriors at that slot |
| Frication / constriction | spectral cues (noise band, F2–F3 pattern) | the target phone's manner and place |
| Voicing and closure | F0 presence, closure duration | native per-phone distribution |
| Stress and intonation | YIN pitch contour, stress peak position | the target's contour |
| Overall intelligibility | Whisper WER, coarse flag only | never a pronunciation score |

## Scoring rules

The rules that make a score mean something, and the ones that are not negotiable.

Every sub-score states three things: the measurement, the reference distribution, and the
transformation from distance to score. The five sub-scores are correctness, accuracy, fluency,
completeness and prosody — the ELSA-style set, because each maps onto a measurement we already
have. The exact formulas are in [[lat.md/specs/scoring-spec]].

Two rules are not negotiable:

- **No score without a reference distribution.** A distance to a model's own output is not a
  score ([[lat.md/adr/0002-native-speaker-norms-as-ground-truth]]).
- **No identity verdict from a native-speech model alone.** Vowel identity is acoustic
  ([[lat.md/adr/0005-acoustic-vowel-scoring-over-ctc-identity]]).

## Reference data

The service loads, at startup:

- the **per-phone norms** derived from the TSP alignments (centre and spread per phone, per word
  position), versioned alongside the corpus they came from;
- the **CTC token map** from the model vocabulary to the IPA inventory;
- the **curriculum** — which words and which focus phonemes exist.

Everything else is computed per attempt.

## Latency

The target for a v1 turn-around is under 2 seconds, because the learner waits
([[lat.md/adr/0003-post-hoc-feedback]]). Alignment dominates. Mitigations: the CTC model runs on
CPU, the audio is short (one word), and rendered targets are cached on the client.

## Deployment

The smallest deployable that works, and why it is deliberately small.

A single container, no database server — SQLite is a file, and the reference norms are baked into
the image. The client is configured with the service URL. This is deliberately the smallest
deployable that works, because v1 has no accounts and no multi-tenancy
([[lat.md/product/intent]]).
