# Chimera capabilities

The specific upstream APIs this project depends on, each with its file and what it actually returns. This is the fact sheet code will cite.

> Verified by reading the source at commit `bd269c5d13e9dd04c099eec5fff769ccc5f52c43`.

## Repository

The upstream project, its licence, its activity, and the version we pin.

| Fact | Value |
| --- | --- |
| Upstream | <https://github.com/jamesondh/chimera-vocal-synth> |
| License | MIT |
| Activity | 29.8 MB, 3,854★, 503 forks, 77 open issues, created 2026-11-05, last push 2026-12-02 |
| Release tags | **none** — pin the SHA |
| Pin | `bd269c5d13e9dd04c099eec5fff769ccc5f52c43` (2026-12-02) |
| Site | <https://www.chimera.audio/> |
| Browser package | `chimera-kit` — npm 0.1.0, MIT, zero dependencies |
| Crates | `chimera`, `chimera-cli`, `chimera-plugin`, `chimera-wasm` |
| Frontend | React 19.3.1, TypeScript 7.0.2, Vite 8.3.6, three 0.186.1, zustand 5.0.16, Bun 1.4.4 |

## Segment timing

`crates/chimera-cli/src/render.rs` — the `mark_line` helper:

```rust
/// Mark list `ipa@t` as render-speech printed it.
fn mark_line(marks: &[(f64, String)]) -> String {
    marks.iter().map(|(t, l)| format!("{l}@{}", fixed(*t, 3))).collect::<Vec<_>>().join(" ")
}
```

`chimera render speech out.wav "ˈɑpɑ" male` prints the WAV summary, then one `ipa@<onset>` mark
per phoneme at millisecond precision.

`crates/chimera/src/phonetics/planner.rs` — the `Plan` carries per-segment `t0`, `t1`, `ipa`,
`stress` and `kind`, so segment **end** times are available too, not just onsets. Public API:
`plan_utterance`, `plan_phrases`, `plan_timed`, `PlanOptions`, `TimedSegment`, `Timing`.

`PlanOptions.english_speech = true` switches on contextual aspiration and weak-vowel timing.

**The plan's IPA is not the lexicon's IPA.** The planner *expands* some symbols before rendering:
`ɚ` becomes `ɝ`, and `əɝ` becomes `ə` then `ɝ` (`planner.rs`, `expand`). `ɝ` is the
r-coloured vowel the model actually renders. So `chimera render text buttercup female` prints
`bˈʌɾɚkʌp` — the pre-expansion G2P string — while the plan's segments read `bˈʌɾɝkʌp`.

**Consequence for the app:** the IPA shown to the learner must come from the **plan**, never from
the G2P. The target spec carries the plan's segments.

## Vowel targets

`crates/chimera/src/phonetics/planner.rs`:

```rust
pub struct VowelTarget { pub artic: ArticPatch, pub formants: Vec<f64> }
pub fn vowel_table() -> &'static VowelTable
pub fn vowel_artic(ipa: &str, body: BodyMix) -> Option<ArticPatch>
pub fn diphthong_parts(ipa: &str) -> Option<(&'static str, &'static str)>
```

`vowel_table()` gives, per body per vowel, the **F1/F2/F3 targets** and the **articulator patch**
that produces them.

## Consonant and vowel inventory

`crates/chimera/src/phonetics/inventory.rs` — ~72 consonants, 35 vowel letters, 5 English
diphthongs. Each `PhonemeDef` carries:

| Field | Meaning |
| --- | --- |
| `targets` | `ArticPatch` — articulator coordinates **in centimetres** |
| `dominant` | the `ArticKey`s that matter for this phoneme |
| `dur` | target duration |
| `area` | target constriction area **in cm²** — **only the 22 fricatives are calibrated to one**, so this is `None` for stops, nasals, liquids and approximants |
| `manner`, `voicing`, `place`, `nasal` | the phonetic classification |

The missing area is not a gap in the data: a constriction area only means something where there
is a constriction. Fricatives have one; a stop is scored by closure duration and by its
articulator coordinates instead. The app must coach accordingly, and the target spec says
`areaCm2: null` rather than omitting the field.

Verified coverage: `θ ð ɹ ɾ r ʃ ʒ ŋ l w j`, dental `t̪` versus alveolar `t`, and the full English
vowel set including `ə ɐ ɚ`.

## Articulator dynamics

How the articulators move: ranges in centimetres, natural frequencies, and the gestural score.

`crates/chimera/src/control/articulators.rs` — per articulator, its range in centimetres and its
natural frequency in hertz, as critically-damped second-order systems (Task-Dynamics style).
The 17 articulators: jaw, tongue body X/Y, tongue tip X/Y/curl, tongue root, lip
aperture/protrusion/width, labiodental, velum, larynx, epilarynx, ventricular folds, lateral,
dorsum. Vowel articulators are fast enough (10–13 Hz) to reach their targets inside a
Klatt-length vowel.

`crates/chimera/src/control/score.rs` — an Articulatory-Phonology-style gestural score. Gestures
drive subsets of control keys toward targets over an activation interval with smooth ramps and
blending strength; vowel gestures are long and overlapping, so the tongue body keeps moving
vowel-to-vowel through consonants. Source channels: abduction, closure, breath, F0, vibrato.

## Analysis — already implemented, in Rust

`crates/chimera/src/analysis/`:

| File | API |
| --- | --- |
| `lpc.rs` | `autocorr`, `levinson`, `poly_roots`, `estimate_formants(frame, sample_rate, FormantOpts) -> Vec<Formant>`, `lpc_envelope_db` |
| `fft.rs` | `Fft`, `hann`, `hamming`, `power_spectrum_db`, `next_pow2` |
| `pitch.rs` | `yin_pitch(frame, sample_rate, YinOpts) -> Pitch` |

`FormantOpts` defaults to LPC order 12.

And the repository **already scores vowels this way**: `chimera render vowels` renders each vowel
and compares its LPC-measured formants against the model targets. The method is proven in-tree.

## Real-speaker reference corpus

`tools/tsp/` and `docs/speech-comparison.md`:

| Fact | Value |
| --- | --- |
| Corpus | TSP Speech Database v2 (2018-11), P. Kabal / McGill — 12 female + 11 male adults, mostly Canadian English, 48 kHz, anechoic, mic ~15 cm |
| Licence | Simplified BSD |
| Alignments | `tools/tsp/alignment.tsv.gz` — recording, tier (word \| phone), start (s), end (s), label (ARPAbet with stress) |
| Recordings | 1,374 usable |
| Aligner | Montreal Forced Aligner 3.4.3, `english_us_arpa` v3.0.0 (GMM-HMM, 2,485 training speakers) |
| Settings | `tools/tsp/mfa.yaml` — no dither, no speaker adaptation, so every alignment is reproducible |
| The judge | `chimera compare tsp` — per term, the speakers' centre and spread, the synth's value, and the cost |

## ASR harness

`tools/asr/setup.sh` installs faster-whisper 1.2.1 (`small.en`) into `~/.cache/chimera-asr/.venv`
via `uv`. `tools/asr/speech_wer.py` computes WER with a train/held-out sentence split.

**The finding that shapes the product** — from `docs/speech-comparison.md`: Whisper gets **2.7 %**
of words wrong over the 1,378 adult *real* recordings, and about **37 % wrong on the synth's own
sentences**. So Chimera's speech is formant-accurate but not natural, and ASR text must never be
a pronunciation score ([[lat.md/adr/0002-native-speaker-norms-as-ground-truth]]).

## Reusable browser UI

The components we reuse from Chimera's own React frontend, all MIT.

`src/ui/components/`: `Spectrogram.tsx`, `SpectrumView.tsx`, `VowelMap.tsx`, `AnatomyView3D.tsx`,
`BodyPad.tsx`, `Controls.tsx`, `VoiceControls.tsx`, `LangPick.tsx`, `ActionBar.tsx`,
`ScoreView.tsx`, `Screen.tsx`, `TubeView.tsx`, `Stroboscope.tsx`, `PianoRoll.tsx`, `SingPanel.tsx`,
`BeatboxPanel.tsx`, `BestiaryPanel.tsx`, `Encoder.tsx`, `Keys.tsx`, `ResizableGrip.tsx`.

`src/ui/analysis.ts` exposes `VoiceModel` with `VowelPoint { ipa, example, F1, F2, artic }` — a
ready-made per-vowel target table for the chart, including articulator coordinates.

`tools/spectrogram.ts in.wav out.png [title] [maxFreq] [windowMs]` for offline PNG spectrograms.

`src/ui/App.tsx` holds the five-mode switch: Play, Speak, Sing, Beatbox, Bestiary.

## The English front end

How English text becomes IPA in Chimera, and why it is the primary path.

`crates/chimera/src/phonetics/english.rs` plus `public/data/cmudict.txt.gz` give the CMUdict-based
G2P, with a rule-based fallback, producing ARPAbet → IPA → stress, syllables, durations and
intonation. This is the **primary** text-to-IPA path; the local eSpeak output is not
inventory-safe (see [[lat.md/research/environment]]).

## What upstream does not do

The things Chimera does not provide, so we know what we must build.

- No forced alignment, no ASR, no scoring of a learner. Those are ours to build.
- No release tags; the repository changes daily.
- `--artic` and `--tele` are **`render notes` only**. The general word path goes through the Rust
  API (`plan_utterance` + `HumanVoice`), not the CLI, so telemetry and target data come from the
  `Plan` rather than from a note-shaped input.
