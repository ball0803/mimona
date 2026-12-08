/**
 * The sub-score table: the five sub-scores the scoring spec names, what each one measures, and
 * the distribution it is measured against.
 *
 * WHY THE SCORES THEMSELVES ARE NOT HERE: the engine never computes one and the scoring service
 * is not built, so what the screen shows is what *would* be measured and against what — and this
 * table is what it shows it from ([[lat.md/specs/scoring-spec]]).
 */

/* ------------------------------------------------------------------ the sub-score tables */

/** The five sub-scores: what each one measures, and the distribution it is measured against. */
export type SubScoreKey = "correctness" | "accuracy" | "fluency" | "completeness" | "prosody";

export interface SubScore {
  readonly key: SubScoreKey;
  /** the score's name, as the learner sees it */
  readonly label: string;
  /** what is measured, in words the learner can check */
  readonly measurement: string;
  /** the distribution the measurement is compared against */
  readonly reference: string;
}

/**
 * THE FIVE SUB-SCORES, in the scoring spec's order.
 *
 * Each one names its measurement and the distribution it is compared against, because those two
 * are what make a score a score. The score itself is not here: the engine never computes one and
 * the scoring service is not built, so the screen shows what would be measured and against what,
 * and says the score is not available ([[lat.md/specs/scoring-spec]]).
 */
export const SUB_SCORES: readonly SubScore[] = [
  {
    key: "correctness",
    label: "Correctness",
    measurement: "the target phone's acoustic signature at its aligned slot, with the CTC posterior as a cross-check",
    reference: "the native distribution of that phone's signature",
  },
  {
    key: "accuracy",
    label: "Accuracy",
    measurement: "the F1/F2/F3 of the learner's aligned vowel frames, against the model's vowel table and the native norm band",
    reference: "the model's F1/F2/F3 per body, plus the native F1/F2 band per phone",
  },
  {
    key: "fluency",
    label: "Fluency",
    measurement: "the aligned phone duration, and the attempt's rate and consistency",
    reference: "the native per-phone duration distribution for that phone in that word position",
  },
  {
    key: "completeness",
    label: "Completeness",
    measurement: "segment presence, voicing consistency, closure duration",
    reference: "the native distribution of closure and voicing per phone",
  },
  {
    key: "prosody",
    label: "Prosody",
    measurement: "the F0 contour, the stress peak's position and depth, and the intonation class",
    reference: "the target's own contour, checked against the native distribution for that intonation class",
  },
];
