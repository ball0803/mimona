# Feasibility

The verdict on building an ELSA-style English pronunciation coach on Chimera, and the reasoning behind it.

> Yes, it can be built — and Chimera is a better foundation than a neural TTS, because it hands over the physical reasons for the sound, not just the sound.

**Status:** research complete, no application code written.
**Question:** can an ELSA-style English pronunciation trainer be built on the Chimera physical-model
voice synthesiser, and what would it take?

## The verdict

Yes, it can be built, and Chimera is a better foundation than a neural TTS.

**Yes.** The technical bet is sound, and unusually favourable: Chimera hands over exact phoneme
timings, vowel formant targets, articulator coordinates and constriction areas — the four things
a pronunciation coach needs to be quantitative — and the upstream repository additionally ships a
real-speaker phone-aligned corpus, a proven formant-scoring method, a forced-alignment pipeline,
and MIT-licensed UI for spectrogram, vowel chart and 3D anatomy.

The genuinely hard engineering is not the synthesiser. It is:

1. **forced alignment accuracy on noisy learner audio**, benchmarked against MFA;
2. **not being fooled by accent** into a wrong score;
3. **having reference distributions from real speakers** rather than from another model.

Everything else is assembly.

## Why Chimera, and not a neural TTS

A neural TTS gives you *audio*. Chimera gives you **audio plus the physical reason the audio has
that shape**. For a pronunciation coach the second is the product.

| What a coach needs | Where it comes from |
| --- | --- |
| Exact segment timing | `render speech` prints an `ipa@<onset>` mark per phoneme at millisecond precision; the `Plan` also carries `t1` |
| Vowel acoustic targets | `vowel_table()` → F1/F2/F3 per vowel per body |
| Articulatory targets | each `PhonemeDef` carries articulator coordinates **in cm**, dominant articulators, and constriction area **cm²** |
| A real-speaker reference | `tools/tsp/alignment.tsv.gz` — 1,374 MFA-aligned real recordings, BSD, already in the repo |

That last row is what turns "say it better" into "move your tongue tip to 5.4 cm, 7.1 cm, open the
gap to ~1.2 cm²" — and what makes a score mean something.

## The naturalness caveat, stated plainly

Chimera's own docs measure Whisper at **2.7 %** word error rate on real recordings and about
**37 %** on the synth's own sentences. Chimera is formant-accurate, not natural.

So the two audios have different jobs: **Chimera is the ground truth** — timing, formants,
articulator coordinates, isolated target phonemes — and **real recordings are the model** to
imitate, where the corpus reaches. Words outside the corpus fall back to Chimera, with that stated
in the UI. See [[lat.md/product/intent]].

## What we reuse from upstream

| Reused | From | Why |
| --- | --- | --- |
| The vocal tract, planner and inventory | `crates/chimera` | the whole reason to use Chimera |
| LPC formants, FFT, YIN pitch | `crates/chimera/src/analysis/` | already written, already proven in `render vowels` |
| Spectrogram, spectrum, F1/F2 vowel chart, 3D anatomy | `src/ui/components/` | MIT; the education surface is a trim, not a rewrite |
| Per-vowel F1/F2 + articulator targets | `src/ui/analysis.ts` (`VowelPoint`) | the chart's data source, ready |
| A phone-aligned real-speaker corpus | `tools/tsp/` | the reference distributions, already aligned |
| A phone-by-phone real-speaker judge | `chimera compare tsp` | the method for deriving norms |
| A Whisper WER harness | `tools/asr/` | the coarse intelligibility flag — and the evidence for the naturalness caveat |

The per-API detail with file and line references is in
[[lat.md/research/chimera-capabilities]].

## The architecture in one paragraph

The shape of the system: a Tauri client, a Python scoring service, and the data between them.

A **Tauri v2 client** (Rust core + Chimera's React UI, trimmed to the Speak and Play tab) owns
synthesis, playback, microphone capture and every visual. A **Python scoring service** owns forced
alignment, acoustic measurement, and comparison against native-speaker norms. The client never
computes a score; the service never synthesises. The full component map and the attempt flow are
in [[lat.md/architecture/overview]]; the client is in [[lat.md/architecture/tauri-client]]; the
service is in [[lat.md/architecture/scoring-service]].

## What we settled, and why it changed the design

The decisions that changed the design, and what each one changed.

| Decision | Consequence for the design |
| --- | --- |
| [[lat.md/adr/0001-tauri-over-kotlin]] | The UI is trimmed from Chimera's, not rewritten; the core is native Rust on both platforms |
| [[lat.md/adr/0002-native-speaker-norms-as-ground-truth]] | Every score names a measurement *and* a native reference distribution |
| [[lat.md/adr/0003-post-hoc-feedback]] | v1 is a submit-then-breakdown loop; realtime is a later phase |
| [[lat.md/adr/0004-tsp-as-reference-corpus]] | The corpus already aligned, so v1 norms are days of work |
| [[lat.md/adr/0005-acoustic-vowel-scoring-over-ctc-identity]] | Vowels scored by LPC formants; CTC used for alignment only |

## Risks

The things that could go wrong, how bad each is, and what we do about them.

| Risk | Severity | Mitigation |
| --- | --- | --- |
| **CTC phone models are accent-biased.** They are trained on native speech and will mis-score an accented vowel. | high | Never score identity from CTC alone. Score vowels acoustically. Report "identity uncertain" rather than a false binary. See [[lat.md/adr/0005-acoustic-vowel-scoring-over-ctc-identity]] |
| **Alignment accuracy on learner audio.** CTC forced alignment drifts on noisy input. | high | Benchmark against MFA on the TSP alignments before building any UI. Gate at ≥90 % phone-boundary agreement |
| **Android microphone capture.** The WebView path needs Tauri ≥ 2.12's permission handler and a declared `RECORD_AUDIO`. | high | Verify first, before any scoring work. See [[lat.md/architecture/tauri-client]] |
| **Chimera audio is robotic.** ~37 % WER on its own sentences. | medium | Use it for targets and ground truth; use real recordings as the model audio |
| **eSpeak IPA is not inventory-safe.** Locally it emitted `ᵻ`, ZWJ sequences and secondary stress. | medium | Chimera's own CMUdict G2P is the primary path; eSpeak is fallback-only behind a documented normaliser. See [[lat.md/research/environment]] |
| **MFA install friction on Python 3.13.** | medium | Isolate MFA in a `uv` Python 3.12 env, offline only |
| **The reference corpus is narrow.** 23 speakers, 72 Harvard sentences. | medium | Size the curriculum to what the norms support. See [[lat.md/product/curriculum]] |
| **Audio conditions.** Room noise, distance, phone versus laptop. | medium | Calibrate level and noise floor; reject low-SNR attempts rather than scoring them |
| **Licensing.** | low | All permissive: MIT, BSD, CC BY 4.0 — attribution only |
| **Upstream churn.** No release tags; the repository changes daily. | low | Pin the SHA `bd269c5` |

## What Chimera is not good at

The limits of the synthesiser, stated plainly so nobody builds on them.

- It is **not** a natural-sounding TTS. Do not promise "hear a native speaker" from it.
- It is **not** multi-accent. CMUdict is US English; the corpus is Canadian.
- It does **not** do forced alignment, ASR, or learner scoring. Those are ours.
- It does **not** support `--artic` or `--tele` on `render speech` — those are `render notes` only.
  The general word path goes through the Rust API and reads the `Plan` directly.

## Licence position

Every external asset, its licence, and the obligation it carries.

| Asset | Licence | Obligation |
| --- | --- | --- |
| Chimera (code, UI) | MIT | keep the notice |
| TSP Speech Database | Simplified BSD | keep the notice |
| `english_us_arpa` acoustic model and dictionary | CC BY 4.0 | attribution |
| Montreal Forced Aligner | MIT | keep the notice |
| CMUdict | free | none |
| wav2vec2 phone CTC models | permissive, per model card | attribute; verify the card before shipping |

## Where the rest of this lives

The document to read for each question this page does not answer.

| Question | Document |
| --- | --- |
| What exactly does Chimera expose? | [[lat.md/research/chimera-capabilities]] |
| What can this machine run, and what is broken? | [[lat.md/research/environment]] |
| How is the system built? | [[lat.md/architecture/overview]] |
| What is the contract? | [[lat.md/specs/specs]] |
| What has to be done, in what order? | [[lat.md/plans/work-plan]] |
| How is any of it proven? | [[lat.md/qa/verification]] |
