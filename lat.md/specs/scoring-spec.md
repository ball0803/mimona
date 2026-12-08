# Scoring spec

The contract for turning a recorded attempt into a scorecard: five sub-scores, each naming its measurement, its reference distribution, and the transformation from distance to score.

> A score without a stated measurement and a stated reference distribution is not a score. It is a number.

## Version

`version: 2`. The service rejects an unknown version rather than guessing
([[lat.md/specs/specs]]).

Version 2 adds three fields — `confidence`, `limitations` and `intelligibility` — and changes
nothing else. The five sub-scores, their measurements, their references and the totals are the
same as they were in version 1. A version-1 scorecard still reads, because the two new required
fields default; it is simply a scorecard that says nothing about how much the provider trusts
its own answer.

## The scorecard

The JSON shape of a scorecard: one entry per phone, each with its measurements and its reference.

```json
{
  "version": 2,
  "attempt_id": "att_01H...",
  "target": { "word": "buttercup", "focus": "ə", "version": 1 },
  "confidence": 0.72,
  "limitations": ["no native-speaker reference for /ɹ/ yet"],
  "intelligibility": { "understood": true, "source": "wer" },
  "phones": [
    {
      "ipa": "ə",
      "kind": "vowel",
      "target": { "t0": 0.11, "t1": 0.24 },
      "learner": { "t0": 0.13, "t1": 0.27 },
      "measurements": {
        "formants_hz": { "F1": 612.0, "F2": 1385.0, "F3": 2480.0 },
        "duration_s": 0.14,
        "duration_delta_s": 0.03,
        "f0_hz": 118.0,
        "identity_posterior": 0.74,
        "identity_runner_up": { "ipa": "ʌ", "posterior": 0.19 }
      },
      "reference": {
        "source": "tsp",
        "duration_median_s": 0.11,
        "duration_sd_s": 0.03,
        "f1_median_hz": 505.0,
        "f1_sd_hz": 45.0
      },
      "scores": { "correctness": 0.86, "accuracy": 0.62, "fluency": 0.78, "completeness": 1.0, "prosody": 0.71 }
    }
  ],
  "totals": { "correctness": 0.88, "accuracy": 0.64, "fluency": 0.81, "completeness": 0.97, "prosody": 0.7, "overall": 0.8 }
}
```

Every `reference` block names its `source`. If a reference does not exist for a phone, the phone
is **not scored** on the dimensions that need it, and the reason is returned — the app says
"no native-speaker reference for this sound yet" instead of inventing a number
([[lat.md/product/curriculum]]).

### The three fields this spec requires but does not name

The rules below require three things the JSON shape above does not give a name to. The app names
them, and the TypeScript contract mirrors those names, so the shape can be checked against this
spec by eye:

| Required by | Rule | The app's name | Where |
| --- | --- | --- | --- |
| "No silent degradation" | a failed measurement produces `null` **with a reason**, not a zero | `reasons` | beside the phone's `scores`, keyed by sub-score |
| "an overall score is never computed from a subset without saying so" | the dimensions left out of the mean are reported | `excluded` | in `totals` |
| "every scored dimension carries a `reference` block with a `source` and a speaker count" | the reference's speaker count, and the norms' version | `speakers`, `version` | in the phone's `reference` |

The last one is the only case where the example JSON and the hard rules disagree: the example's
`reference` block carries a `source` but no speaker count and no norms version, while the hard
rules ask for both. The rules win — the app shows the speaker count and the norms version when
the service sends them, and says they are unknown when it does not.

The scorecard's JSON is the scoring service's own, and it is **snake_case** — unlike the Rust
core's camelCase. The app mirrors it verbatim rather than renaming it on the way in, so the
contract in `vendor/chimera-vocal-synth/src/ui/contract.ts` and this document can be compared
line by line.

## What the scorecard says about itself

Three fields at the scorecard level, because they are about the answer as a whole and not about
one sound: how much the provider trusts itself, what it could not judge, and whether the attempt
was understood at all ([[lat.md/architecture/platform-target]] → *The scorecard contract*).

| Field | What it is | What it is not |
| --- | --- | --- |
| `confidence` | how much the provider trusts its own answer, in `0.0..=1.0` | the correctness of the pronunciation |
| `limitations` | what this attempt could not be judged on, in words | a list of empty placeholders |
| `intelligibility` | whether the attempt was understood at all | a pronunciation score |

**The confidence is the provider's trust, not the learner's score.** It is never folded into
`totals.overall` and it never stands in for a reference distribution: a score that says "72 %"
and a score that says "I am 72 % sure" are different sentences, and only the first one is a
measurement against a reference.

**The limitations are the account of what could not be judged.** Every entry is a statement in
words — "no native-speaker reference for /ɹ/ yet" — never a number and never an empty string.
The shape tolerates an empty list, and a version-1 scorecard carries one, but a **version-2
scorecard must report them**: `validate` refuses a scorecard that names no limitation, because a
score with no account of what it could not judge is a bare number.

**The intelligibility is a flag, not a score.** It answers one question — *was it understood?* —
and it is an object, `{"understood": bool, "source": "wer"}`, not a number between 0 and 1: a
number there could be read as a pronunciation percentage, and the whole point of keeping it
separate is that it cannot be. Word error rate is a corpus-level metric; here it is a coarse flag
and never a score ([[lat.md/agents/agent-rules]] → *Never grade pronunciation on ASR text*).

The confidence and the limitations are **required** from version 2 on. The intelligibility is
**optional**: a scorecard that says nothing about intelligibility is not wrong, it says less.

## The five sub-scores

Each is defined by three things. `d` is the measured distance; `σ` is the reference spread; `x`
is the transformed distance in units of the reference spread.

### Correctness

Whether the target phone was actually produced, measured acoustically rather than by transcript.

| | |
| --- | --- |
| Measurement | the target phone's acoustic signature at its aligned slot, plus the CTC posterior as a cross-check |
| Reference | the native distribution of that phone's signature |
| Transform | `x = (d − μ) / σ`, score `= exp(−0.5 x²)` |

For vowels the acoustic signature is the formant vector; for consonants it is the manner-and-place
cue set. The CTC posterior is used as a **relative** comparison against the competing phones, and
is reported separately as `identity_posterior` — never as the correctness score on its own
([[lat.md/adr/0005-acoustic-vowel-scoring-over-ctc-identity]]).

### Accuracy

| | |
| --- | --- |
| Measurement | LPC F1/F2/F3 of the learner's aligned vowel frames, read in a band at the rate nearest 12 kHz, against the model's `vowel_table()` targets and the native norm band |
| Reference | `vowel_table()` F1/F2/F3 per body, plus the native F1/F2 band per phone |
| Transform | per-formula `x = (F_measured − F_target) / σ_native`, score `= exp(−0.5 Σ x²)` |

Formant distance is normalised by the **native** spread, not by an arbitrary tolerance, so the
score means "as close as a native speaker is".

Formants are read in a band, not at the capture's own rate: an LPC of order 12 resolves F1 from F2
only when the band is about 12 kHz wide, so the capture is band-limited and decimated to the rate
nearest 12 kHz before the analysis (`formant_band` in `crates/drill-core/src/measure.rs`). Measured
on a synthetic vowel with F1 623 Hz and F2 1714 Hz: a 48 kHz band and a 24 kHz band return no root
at all, a 12 kHz band returns 603 and 1836, and an 8 kHz band returns a spurious 827 between the
two, which the reading then takes for F2.

### Fluency

Duration against the native per-phone distribution, by word position.

| | |
| --- | --- |
| Measurement | aligned phone duration; attempt-level rate and consistency |
| Reference | the native per-phone duration distribution for that phone in that word position |
| Transform | `x = (d − median) / sd`, score `= exp(−0.5 x²)`, floored at 0 |

### Completeness

Which phones were actually produced, and whether they were voiced and closed correctly.

| | |
| --- | --- |
| Measurement | segment presence, voicing consistency, closure duration |
| Reference | the native distribution of closure and voicing per phone |
| Transform | a ratio of matched obligations to expected obligations |

### Prosody

F0 contour, stress placement and intonation, against the target's own contour.

| | |
| --- | --- |
| Measurement | F0 contour via YIN, stress-peak position and depth, intonation class |
| Reference | the target's own contour, checked against the native distribution for that intonation class |
| Transform | contour correlation and peak-position error, combined |

## Attempt-level totals

How the five sub-scores become one overall number, and what is excluded.

`overall` is the mean of the five sub-scores, weighted by the number of phones each dimension
actually applies to. A dimension that applies to no phone in the attempt is excluded from the
mean and the exclusion is reported — an overall score is never computed from a subset without
saying so.

## What the engine measures first

The scoring service is not built, but the attempt it will score is already measured.

The Rust core trims the silence off the capture, lines it up with the plan's phones and answers
with what it found in each of them: the formants of every vowel it could measure, the length of
every phone, the sounds the learner added, the phones they did not make, and the stress they did
or did not put where the plan puts it ([[lat.md/adr/0009-the-engine-measures-the-learners-attempt]]).

Those are **measurements, not scores**, and the app shows them as such: the attempt panel gives
the target's IPA against the IPA the engine heard, the learner's own waveform, and every phone
with what is off about it — never said, nearer another vowel, too short, too long, the stress not
heard ([[lat.md/architecture/drill-surface]]). Nothing in that panel is compared against a native
speaker, because the native-speaker distributions this spec names are not loaded yet.

The scoring service's job is the step after this one: to take the same measurements and compare
them against the reference distributions below.

## Hard rules

The five rules a scorecard may never break.

- **No score without a reference.** Every scored dimension carries a `reference` block with a
  `source` and a speaker count.
- **No identity verdict from a native-speech model alone.** When the acoustic reading and the CTC
  reading disagree, the acoustic reading is reported and the identity is flagged as uncertain.
- **Norm version.** The scorecard carries the `reference.version` of the norms used, so a stored
  score can always be traced to the norms it was computed against.
- **No silent degradation.** A failed measurement produces `null` with a reason, not a zero.
- **No scorecard without an account of itself.** A version-2 scorecard says how much the provider
  trusts its own answer and what it could not judge; a scorecard that names neither is refused.

## What this spec deliberately leaves open

The parts of the scoring formula that calibration decides, not this document.

- The exact σ used per phone and per word position is derived from the corpus, not fixed here.
- The weight between the formant terms in accuracy is set by calibration against the reference
  speakers, and recorded in the norms version.
- Accent-specific normalisation, when a learner corpus exists, becomes a new version of this
  spec rather than a silent change.
