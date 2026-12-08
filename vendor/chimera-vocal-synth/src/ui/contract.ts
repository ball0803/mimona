/**
 * The drill's contracts: with the Rust core (camelCase, serde) and with the scoring service
 * (snake_case, verbatim from the spec).
 *
 * WHY: the drill's frontend is the vendored tree, and the Rust core is the app's. The types the
 * frontend reads over IPC have to live with the frontend, so they are here rather than in the
 * app's `src/`. Every type mirrors `crates/drill-core/src/target.rs` (the target contract) and
 * `crates/drill-core/src/catalog.rs` (the catalogue) field for field — the JSON is camelCase,
 * which is what these declarations say.
 *
 * THE SCORECARD IS THE FOREIGN ONE: it comes from the Python scoring service, and its JSON is
 * snake_case exactly as `lat.md/specs/scoring-spec.md` writes it. It is mirrored here verbatim,
 * with no renaming layer in between, so the type can be checked against the spec by eye. That is
 * the whole point of a contract: the app must not be able to drift from the spec without the
 * type changing.
 *
 * The scorecard's rules are the spec's, and they are not negotiable: no score without a reference
 * distribution, no identity verdict from a native-speech model alone, the norms' version travels
 * with the score, and a failed measurement is a `null` **with a reason**, never a zero. A
 * version-2 scorecard also says how much the provider trusts its own answer and what it could
 * not judge, because a number that cannot account for itself is not a score the learner may act
 * on.
 */

import type { ArticKey, BodyMix, HumanArtic, HumanFrame } from "../wasm/types.ts";

/* ------------------------------------------------------------------ *
 * The Rust core over IPC — camelCase, because serde renames the fields.
 * ------------------------------------------------------------------ */

/** One planned target: the word, its timeline and each phoneme's parameters. */
export interface TargetSpec {
  version: number;
  word: string;
  /**
   * The body the target was planned for, as the two weights that place it between the three
   * calibrated bodies — not a preset name, because the body is not a preset any more.
   */
  body: BodyMix;
  /** the IPA symbol the drill item is about, or null when the item has no focus phone */
  focus: string | null;
  sampleRate: number;
  totalDurationS: number;
  phonemes: PhonemeTarget[];
}

/** One phoneme of the target, with the parameters the learner is scored against. */
export interface PhonemeTarget {
  ipa: string;
  /** the phoneme's start, in seconds from the start of the word */
  t0: number;
  /** the phoneme's end, in seconds */
  t1: number;
  /** the lexical stress: 0 unstressed, 1 primary, 2 secondary, or null when the phone carries none */
  stress: number | null;
  /** "vowel", "fricative", "stop", … — the engine's own classification */
  kind: string;
  targets: PhonemeTargets;
  /** the target duration, in seconds, when the engine has one for this phoneme */
  durationTargetS: number | null;
}

/** The physical parameters of one phoneme. */
export interface PhonemeTargets {
  /** the articulators this phoneme controls strongly; the learner is asked to move these */
  dominant: string[];
  /** the target constriction area, in cm² — only the fricatives have one */
  areaCm2: number | null;
  /** F1, F2 and F3, in Hz (vowels) */
  formantsHz: number[];
  /** the articulator coordinates, in cm, keyed by articulator name */
  artic: Record<string, number>;
}

/** A planned target with its audio. */
export interface RenderedTarget {
  spec: TargetSpec;
  samples: number[];
  sampleRate: number;
}

/**
 * The whole track of one word: the audio, and the mouth that made it.
 *
 * WHY A TRACK AND NOT TWO CALLS: the mouth has to move with the sound, and a picture of the vocal
 * tract is expensive to compute. So the core renders the word once and returns the audio and the
 * mouth's frames together; the frontend plays the audio and looks up the frame for the playhead.
 * Nothing crosses the bridge while the sound plays ([[lat.md/adr/0006]]).
 *
 * THE FRAMES ARE THE ENGINE'S OWN: each one is the geometry of the articulation that was sounding
 * at that moment, sampled from the same render that made the audio — not a pose chosen to look
 * right.
 */
export interface Trajectory {
  spec: TargetSpec;
  samples: number[];
  sampleRate: number;
  /** how many frames a second the track is sampled at */
  rate: number;
  frames: TrackFrame[];
}

/**
 * One phone of a word, held open: the constant sound of that position.
 *
 * The engine holds the phone open — the same way it holds a sung note open — so the sound at a
 * position goes on sounding instead of the phone being articulated again.
 */
export interface SustainedPhone {
  /** the phone's IPA, as the planner expands it */
  ipa: string;
  /** the phone's kind, as the plan words it ("vowel", "fricative", "stop", …) */
  kind: string;
  /** the pitch the phone is held at (Hz) */
  f0: number;
  /** how long the phone is held (s) */
  durationS: number;
  /** where the hold starts playing (s): the phone's own onset, or a stop's release */
  entryS: number;
  /** where the steady part of the hold starts (s) */
  loopStartS: number;
  /** where the steady part of the hold ends (s); the same as the start when there is none */
  loopEndS: number;
  /** the held phone's audio, mono */
  samples: number[];
  /** the audio's sample rate (Hz) */
  sampleRate: number;
}

/** One moment of the track. */
export interface TrackFrame {
  /** the time (s) from the start of the track */
  t: number;
  /** the articulators, in the engine's canonical order */
  artic: number[];
  /** the vocal-tract geometry those articulators produced */
  frame: HumanFrame;
  /** the voice's telemetry at this moment */
  tele: TrackTelemetry;
}

/** The voice's telemetry at one moment, in the shape the renderer reads. */
export interface TrackTelemetry {
  artic: number[];
  phAreas: number[];
  orAreas: number[];
  phLen: number;
  orLen: number;
  pressureRms: number[];
  flow: number[];
  velumPort: number;
  glottalArea: number[];
  glottalFlow: number[];
  f0: number;
  voicing: number;
  pLung: number;
  outRms: number;
  noiseLevel: number;
  noiseNode: number;
  gate: number;
  clock: number;
  /** the gestures active now, by name */
  active: string[];
}

/** One calibrated vowel: the articulation it needs and the formants it gives. */
export interface VowelTarget {
  /** the articulators the vowel moves, over the neutral articulation */
  artic: Partial<HumanArtic>;
  /** F1, F2 and F3, in Hz */
  formants: number[];
}

/** The engine's catalogue: everything constant the frontend draws from. */
export interface Catalog {
  /** the neutral (schwa-like) articulation every articulation starts from */
  neutral: HumanArtic;
  /** the articulators, in the engine's canonical order */
  articKeys: ArticKey[];
  /** the reference vowels of the vowel space */
  vowels: { ipa: string; example: string }[];
  /** the calibrated vowels of each body, by body name and then by IPA symbol */
  vowelTargets: Record<string, Record<string, VowelTarget>>;
}

/* ------------------------------------------------------------------ *
 * The scoring service's scorecard — snake_case, verbatim from the spec.
 * ------------------------------------------------------------------ */

/** The five sub-scores: the ELSA-style set, because each maps onto a measurement we have. */
export type SubScoreKey = "correctness" | "accuracy" | "fluency" | "completeness" | "prosody";

/** One attempt's scorecard. */
export interface Scorecard {
  /** the scorecard's version: the service rejects an unknown one rather than guessing */
  version: number;
  /** the attempt's id */
  attempt_id: string;
  /** what the learner was asked to say */
  target: { word: string; focus: string | null; version: number };
  /**
   * How much the provider trusts its own answer, in 0..1. It is never the correctness of the
   * pronunciation and it is never folded into the totals. Absent on a version-1 scorecard.
   */
  confidence?: number | null;
  /**
   * What this attempt could not be judged on, in words — "no native-speaker reference for /ɹ/
   * yet". Never a list of empty-string placeholders. Absent on a version-1 scorecard.
   */
  limitations?: string[];
  /**
   * Whether the attempt was understood at all. It is kept separate from the five sub-scores
   * because it answers a different question, and it is never a pronunciation score.
   */
  intelligibility?: Intelligibility | null;
  /** one entry per phone */
  phones: PhoneScore[];
  /** the attempt's totals */
  totals: Totals;
}

/**
 * Whether the attempt was understood at all — a coarse flag, never a pronunciation score.
 *
 * Word error rate is a corpus-level metric, and it is used here only as the "was it understood?"
 * flag: a pronunciation is never graded on ASR text.
 */
export interface Intelligibility {
  /** whether the attempt was understood */
  understood: boolean;
  /** where the flag came from — "wer" for the word error rate */
  source: string;
}

/** One phone's measurements, its reference, and the five scores made from them. */
export interface PhoneScore {
  /** the phone's IPA */
  ipa: string;
  /** "vowel", "fricative", … — the engine's own classification */
  kind: string;
  /** where the phone sits in the target */
  target: { t0: number; t1: number };
  /** where the phone sits in the learner's attempt */
  learner: { t0: number; t1: number };
  /** what was measured */
  measurements: PhoneMeasurements;
  /** the distribution the measurements are compared against */
  reference: PhoneReference;
  /** the five scores; null where the measurement failed */
  scores: Record<SubScoreKey, number | null>;
  /**
   * Why a score is null. The spec requires a reason with every null ("no silent degradation: a
   * failed measurement produces `null` with a reason, not a zero") but does not name the field
   * that carries it; this is the app's name for it, and it is optional so the spec's own example
   * shape still fits.
   */
  reasons?: Partial<Record<SubScoreKey, string>>;
}

/** What was measured on one phone. */
export interface PhoneMeasurements {
  /** the measured formants, in Hz, when the phone is a vowel */
  formants_hz: { F1: number; F2: number; F3: number } | null;
  /** the measured duration, in seconds */
  duration_s: number | null;
  /** how much longer or shorter the learner was than the target */
  duration_delta_s: number | null;
  /** the measured pitch, in Hz */
  f0_hz: number | null;
  /**
   * The CTC posterior for this phone's identity. It is a **relative** comparison against the
   * competing phones and is reported separately — never as the correctness score on its own.
   */
  identity_posterior: number | null;
  /** the closest competing phone and its posterior */
  identity_runner_up: { ipa: string; posterior: number } | null;
}

/** The native-speaker distribution one phone's measurements are compared against. */
export interface PhoneReference {
  /** where the reference comes from — "tsp" for the reference corpus */
  source: string;
  /** the native median duration, in seconds */
  duration_median_s: number | null;
  /** the native duration spread, in seconds */
  duration_sd_s: number | null;
  /** the native median F1, in Hz */
  f1_median_hz: number | null;
  /** the native F1 spread, in Hz */
  f1_sd_hz: number | null;
  /**
   * The spec's hard rule asks every reference for a speaker count, and the scorecard for the
   * norms' version; the spec's example JSON shows neither, so both are optional here.
   */
  speakers?: number | null;
  version?: string | null;
}

/** The attempt's totals: the five sub-scores and the one number they become. */
export interface Totals {
  correctness: number | null;
  accuracy: number | null;
  fluency: number | null;
  completeness: number | null;
  prosody: number | null;
  /** the mean of the five, weighted by how many phones each dimension applies to */
  overall: number | null;
  /**
   * The dimensions left out of the mean. The spec requires the exclusion to be reported: "an
   * overall score is never computed from a subset without saying so". The spec does not name the
   * field, so this is the app's name for it.
   */
  excluded?: SubScoreKey[];
}

/* ------------------------------------------------------------------ *
 * The microphone: what the learner speaks into.
 * ------------------------------------------------------------------ */

/** One measurement of the learner's voice. */
export interface MicSample {
  /** the input level, 0..1 */
  level: number;
  /** the level the room is at, 0..1 — the level below which there is no speech */
  noiseFloor: number;
  /** the latest magnitude spectrum in dB, one value per bin */
  spectrum: Float32Array;
  /** the rate the spectrum is at */
  sampleRate: number;
}

/** A running microphone capture. */
export interface MicHandle {
  /** stop the capture and release the device */
  stop(): void;
  /**
   * The capture so far, as a clip the learner can hear back.
   *
   * Resolves to null when nothing was captured. The clip is the learner's own voice, so it is
   * kept in the browser and never sent anywhere.
   */
  clip(): Promise<Blob | null>;
  /**
   * The capture so far, as the samples themselves: the learner's own voice, in order, untrimmed.
   *
   * Resolves to null when nothing was captured. These are the samples the engine measures: the
   * engine trims the silence off them and answers with the trimmed ones, and the clip the learner
   * hears back is built from those. The samples are the learner's own voice, so they are kept in
   * the browser and never sent anywhere else.
   */
  samples(): Promise<Float32Array | null>;
}

/* ------------------------------------------------------------------ *
 * The learner's own voice, measured against the plan.
 *
 * THE MIRROR OF crates/drill-core/src/measure.rs: the engine measures the capture and the drill
 * draws what it measured. The types are the same on both sides so they cannot drift.
 * ------------------------------------------------------------------ */

/** The first two formants of a sound, in Hz. */
export interface Formants {
  f1: number;
  f2: number;
}

/** One moment of the learner's own voice, measured. */
export interface AttemptFrame {
  /** the time (s) from the start of the capture */
  t: number;
  /** the level, 0..1, over the capture's loudest moment */
  level: number;
  /** the pitch in Hz; 0 when the frame is not voiced */
  f0: number;
  /** the first formant in Hz; 0 when the frame is not voiced */
  f1: number;
  /** the second formant in Hz; 0 when the frame is not voiced */
  f2: number;
}

/** One phone of the target, as the learner made it. */
export interface PhoneMeasure {
  /** the phone's index in the plan */
  index: number;
  /** the phone's IPA, the target's own */
  ipa: string;
  /** the phone's kind, the engine's own classification */
  kind: string;
  /** the learner's own formants for this phone; null when the phone was not measured */
  measured: Formants | null;
  /** the target's formants for this phone; null when the target has none */
  target: Formants | null;
  /** how close the measurement was to the target, 0..100; null when not measured */
  matchPercent: number | null;
  /** whether the learner made a different vowel than the target */
  off: boolean;
  /** the vowel the measurement was nearer to, when it was off */
  closestOther: string | null;
  /** the learner's own duration for this phone, in seconds; null when not measured */
  durationS: number | null;
  /** the learner's own start for this phone, in seconds from the start of the capture */
  t0: number | null;
  /** the learner's own end for this phone, in seconds from the start of the capture */
  t1: number | null;
  /** the target's duration for this phone, in seconds; null when the target has none */
  targetDurationS: number | null;
  /** the learner's duration over the target's; 1 is the same */
  durationRatio: number | null;
  /** the learner's pitch over this phone, in Hz; null when the phone was not voiced */
  f0: number | null;
  /** whether the phone's duration is off by more than the tolerance */
  durationOff: boolean;
  /** whether the phone's stress is off */
  stressOff: boolean;
}

/** A sound the learner made that the target does not have. */
export interface ExtraSound {
  /** the sound's start, in seconds from the start of the capture */
  t0: number;
  /** the sound's end, in seconds from the start of the capture */
  t1: number;
  /** "vowel" or "consonant" */
  kind: string;
  /** the nearest calibrated vowel, when the sound was a vowel */
  nearest: string | null;
}

/** Everything the engine measured of one attempt. */
export interface AttemptMeasurement {
  /** the rate the capture was at */
  sampleRate: number;
  /** the capture's duration, in seconds, after the silence was trimmed */
  durationS: number;
  /** the trimmed capture's samples, base64 of little-endian f32 — the clip is made from these */
  samples: string;
  /** the silence taken off the front, in seconds */
  trimmedLeadS: number;
  /** the silence taken off the end, in seconds */
  trimmedTailS: number;
  /** the long pauses inside the capture that were shortened, in seconds */
  trimmedInnerS: number;
  /** the moments the capture was measured into, every 25 ms */
  frames: AttemptFrame[];
  /** the capture's envelope, one value per bucket, for drawing */
  peaks: number[];
  /** the phones of the plan, measured against the learner */
  phones: PhoneMeasure[];
  /** the target's own IPA, with its stress */
  targetIpa: string;
  /** what the learner said, aligned to the target: the target's IPA with the changes in it */
  heardIpa: string;
  /** the sounds the learner made that the target does not have */
  extras: ExtraSound[];
  /** the phones of the target the learner did not make */
  missing: number[];
  /** whether the stress is off */
  stressOff: boolean;
  /** why nothing could be measured, when nothing could */
  reason: string | null;
}
