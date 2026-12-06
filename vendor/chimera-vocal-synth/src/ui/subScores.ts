/**
 * The five sub-scores: what each one measures, and the distribution it is measured against.
 *
 * WHY THE TEXTS ARE HERE AND NOT IN THE PANEL: every sub-score states three things — the
 * measurement, the reference distribution, and the transformation from distance to score
 * ([[lat.md/specs/scoring-spec]]). The measurement and the reference are what make a score a
 * score: *"A score without a stated measurement and a stated reference distribution is not a
 * score. It is a number."* So they are quoted from the spec, once, and the panel shows them.
 *
 * The score itself is not here. The engine never computes one, and the scoring service is not
 * built yet: until it is, the panel shows what would be measured and against what, and says the
 * score is not available yet. Nothing here invents a number.
 */
import type { SubScoreKey } from "./contract.ts";

/** One sub-score, as the spec describes it. */
export interface SubScoreDescription {
  key: SubScoreKey;
  /** the score's name, as the learner sees it */
  label: string;
  /** what is measured, in words the learner can check */
  measurement: string;
  /** the distribution the measurement is compared against, and where it comes from */
  reference: string;
}

/** The five sub-scores, in the spec's order. */
export const SUB_SCORES: SubScoreDescription[] = [
  {
    key: "correctness",
    label: "Correctness",
    measurement: "the target phone's acoustic signature at its aligned slot, plus the CTC posterior as a cross-check",
    reference: "the native distribution of that phone's signature",
  },
  {
    key: "accuracy",
    label: "Accuracy",
    measurement: "LPC F1/F2/F3 of the learner's aligned vowel frames, against the model's vowel_table() targets and the native norm band",
    reference: "vowel_table() F1/F2/F3 per body, plus the native F1/F2 band per phone",
  },
  {
    key: "fluency",
    label: "Fluency",
    measurement: "aligned phone duration; attempt-level rate and consistency",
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
    measurement: "F0 contour via YIN, stress-peak position and depth, intonation class",
    reference: "the target's own contour, checked against the native distribution for that intonation class",
  },
];

/** The sub-score with this key. */
export function subScore(key: SubScoreKey): SubScoreDescription | undefined {
  return SUB_SCORES.find((s) => s.key === key);
}

/**
 * What the UI says when a score is not available.
 *
 * The spec's own example of a score the app must not invent: *"the app says 'no native-speaker
 * reference for this sound yet' instead of inventing a number"*.
 */
export const NOT_SCORED_YET =
  "not scored yet — the scoring service is not built, so there is no native-speaker measurement to compare against";
