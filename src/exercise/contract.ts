/**
 * The exercise contract: the Rust core's shapes, mirrored in the app's TypeScript.
 *
 * WHY A MIRROR AND NOT AN IMPORT: the core owns the contract (`crates/drill-core/src/exercise.rs`),
 * and the core is Rust — the app cannot import it. So the shapes are declared here, field for
 * field, and the two are written against the same document. This file is the **only** place the
 * app's TypeScript knows what an exercise is: the screen reads these types and nothing else, so a
 * change in the core's contract is a change here, in one file, and it cannot drift quietly.
 *
 * THE JSON IS camelCase: serde renames the core's fields, and the arguments of the Tauri
 * commands are camelCase on the JavaScript side (Tauri v2 takes the argument names as they are
 * written here).
 *
 * THE TEMPLATE IS DATA: a template's behaviour comes from its parameters, so a new exercise is
 * created by changing content — never by editing a template's source. The content is the core's
 * (`crates/drill-core/content/perception.en.json`) and arrives over IPC; the screen never carries
 * an exercise of its own.
 */

/* ------------------------------------------------------------------ *
 * The exercise runtime — the core's commands, and what they carry.
 * ------------------------------------------------------------------ */

/** The three templates the platform implements. */
export type Template = "perception" | "production" | "application";

/** What a perception exercise tests. */
export type PerceptionKind = "minimal_pair" | "pronunciation_choice" | "prosody_choice";

/** How a stimulus is written: as text, or as explicit IPA. */
export type StimulusKind = "text" | "ipa";

/** One thing to listen to: how it is written, what it says, and the body it is rendered with. */
export interface Stimulus {
  kind: StimulusKind;
  value: string;
  body: string;
}

/** One of the answers the learner may pick. */
export interface Choice {
  id: string;
  /** the label the learner reads */
  label: string;
  /** the IPA of what the option names */
  ipa: string;
}

/** How the run is scored. */
export interface Scoring {
  kind: string;
  /**
   * Whether the run writes to the scorecard.
   *
   * A perception exercise must declare `false`: the five sub-scores describe the learner's own
   * production, and a discrimination exercise measures whether the learner *heard* a difference.
   * The core refuses an exercise that declares otherwise.
   */
  intoScorecard: boolean;
}

/** One question: the prompt, what can be heard, and what may be answered. */
export interface PerceptionItem {
  id: string;
  /** the question the learner is asked */
  prompt: string;
  /** what can be heard; a minimal pair holds two members of the pair */
  stimuli: Stimulus[];
  /** the answers on offer */
  options: Choice[];
  /**
   * For each stimulus, the option that names it.
   *
   * This is the answer key: the answer to an item is `stimulusOptions[play]` — the option that
   * names the stimulus that was actually played. The option list and the stimulus list are kept
   * apart so the screen can shuffle the options on screen without moving the key.
   */
  stimulusOptions: number[];
  /** the contrast the item tests, in words */
  contrast?: string;
  /** why the two sound the way they do */
  explain?: string;
}

/** One perception exercise: what it is, how it is scored, and its items. */
export interface PerceptionExercise {
  id: string;
  kind: PerceptionKind;
  /** what the learner is told to do */
  instruction: string;
  scoring: Scoring;
  items: PerceptionItem[];
}

/** What the learner chose on one item, and what was played. */
export interface PerceptionAnswer {
  itemId: string;
  /** the index of the stimulus that was played */
  play: number;
  /** the option the learner chose, in the item's own option order */
  choice: number;
}

/** One item's result, as the core scored it. */
export interface ItemResult {
  itemId: string;
  choice: number;
  correct: boolean;
}

/** A whole run, as the core scored and stored it. */
export interface PerceptionRun {
  exerciseId: string;
  template: Template;
  kind: PerceptionKind;
  items: ItemResult[];
  /** how many were right */
  correct: number;
  /** how many were answered */
  total: number;
  /** the fraction that were right */
  accuracy: number;
  /** when the run was recorded */
  at: string;
}

/** A stored session: what was asked, what came of it, and when. */
export interface ExerciseSession {
  id: string;
  template: Template;
  kind: string;
  exerciseId: string;
  /** the parameters the run was made with, verbatim */
  parameters: unknown;
  /** the result the core scored */
  result: unknown;
  at: string;
}

/* ------------------------------------------------------------------ *
 * The plan and the track — what the core renders a stimulus into.
 * ------------------------------------------------------------------ */

/**
 * One phone of a plan.
 *
 * The plan's phones are what the learner is shown after an answer: the IPA on screen is the
 * plan's own, never a spelling-to-sound guess, because the planner expands symbols before it
 * renders them and a guess would show a phone the engine never produced.
 */
export interface PlanPhoneme {
  /** the phone's IPA, as the planner expanded it */
  ipa: string;
  /** the phone's start, in seconds from the start of the word */
  t0: number;
  /** the phone's end, in seconds */
  t1: number;
  /** the lexical stress: 0 unstressed, 1 primary, 2 secondary, or null when the phone carries none */
  stress: number | null;
  /** "vowel", "fricative", "stop", … — the engine's own classification */
  kind: string;
  /** the physical parameters of the phone */
  targets: PlanTargets;
  /** the target duration, in seconds, when the engine has one */
  durationTargetS: number | null;
}

/** The physical parameters of one phone. */
export interface PlanTargets {
  /** the articulators this phone controls strongly */
  dominant: string[];
  /** the target constriction area, in cm² — only the fricatives have one */
  areaCm2: number | null;
  /** F1, F2 and F3, in Hz (the vowels) */
  formantsHz: number[];
  /** the articulator coordinates, in cm, keyed by articulator name */
  artic: Record<string, number>;
}

/** A planned utterance: the word, its timeline, and every phone's parameters. */
export interface Plan {
  version: number;
  word: string;
  body: string;
  /** the IPA symbol the item is about, or null when the item has no focus phone */
  focus: string | null;
  sampleRate: number;
  totalDurationS: number;
  phonemes: PlanPhoneme[];
}

/**
 * The engine's track: the audio and the mouth that made it.
 *
 * The same shape the drill's `word_trajectory` returns. The screen plays the audio through the
 * vendored transport; it never draws the frames.
 */
export interface StimulusTrajectory {
  spec: Plan;
  /** the audio, mono */
  samples: number[];
  /** the audio's sample rate (Hz) */
  sampleRate: number;
  /** how many frames a second the track is sampled at */
  rate: number;
  frames: unknown[];
}
