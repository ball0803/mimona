# Scoring spec

The contract for turning a recorded attempt into a scorecard: five sub-scores, each naming its measurement, its reference distribution, and the transformation from distance to score.

> A score without a stated measurement and a stated reference distribution is not a score. It is a number.

## Version

`version: 1`. The service rejects an unknown version rather than guessing
([[lat.md/specs/specs]]).

## The scorecard

The JSON shape of a scorecard: one entry per phone, each with its measurements and its reference.

```json
{
  "version": 1,
  "attempt_id": "att_01H...",
  "target": { "word": "buttercup", "focus": "ə", "version": 1 },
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
| Measurement | LPC F1/F2/F3 of the learner's aligned vowel frames, against the model's `vowel_table()` targets and the native norm band |
| Reference | `vowel_table()` F1/F2/F3 per body, plus the native F1/F2 band per phone |
| Transform | per-formula `x = (F_measured − F_target) / σ_native`, score `= exp(−0.5 Σ x²)` |

Formant distance is normalised by the **native** spread, not by an arbitrary tolerance, so the
score means "as close as a native speaker is".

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

## Hard rules

The four rules a scorecard may never break.

- **No score without a reference.** Every scored dimension carries a `reference` block with a
  `source` and a speaker count.
- **No identity verdict from a native-speech model alone.** When the acoustic reading and the CTC
  reading disagree, the acoustic reading is reported and the identity is flagged as uncertain.
- **Norm version.** The scorecard carries the `reference.version` of the norms used, so a stored
  score can always be traced to the norms it was computed against.
- **No silent degradation.** A failed measurement produces `null` with a reason, not a zero.

## What this spec deliberately leaves open

The parts of the scoring formula that calibration decides, not this document.

- The exact σ used per phone and per word position is derived from the corpus, not fixed here.
- The weight between the formant terms in accuracy is set by calibration against the reference
  speakers, and recorded in the norms version.
- Accent-specific normalisation, when a learner corpus exists, becomes a new version of this
  spec rather than a silent change.
