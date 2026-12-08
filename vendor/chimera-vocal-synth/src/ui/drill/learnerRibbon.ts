/**
 * The learner's own voice, as a picture of time.
 *
 * WHAT THIS IS: the attempt drawn the way the word is drawn — one line over time, one sound in
 * each of the plan's columns, and each sound's own length. The word ribbon shows the MODEL's
 * line; this is the LEARNER's line, drawn over it, so the two can be read against each other:
 * where the model put its stress, and where the learner put theirs.
 *
 * WHY THE WHOLE ATTEMPT IS DRAWN ACROSS THE WORD: the two are different lengths — the learner
 * spoke for their own length — so they cannot share a clock, and a line pinned to the sounds the
 * engine happened to measure starts wherever the first of them starts, which is not where the
 * model's line starts. So the learner's whole capture is drawn across the word's own span, one
 * factor for all of it: both lines start together and end together, however slowly or quickly the
 * word was said, and "my stress is on the wrong syllable" is visible at a glance.
 *
 * THE LENGTHS ARE NOT RESCALED — THEY ARE THE LEARNER'S OWN, AT THE MODEL'S SCALE: a bar showing
 * the learner's own clock would not line up with the model's columns at all, and the comparison
 * the ribbon exists for would be lost. So the bar under each sound is the learner's own length,
 * measured in the same seconds-per-pixel as the model's columns — a sound the learner dragged out
 * is visibly longer than the model's own, a sound they hurried through is visibly shorter, and a
 * word said slowly is a longer set of bars whatever the line above them does.
 *
 * THE LINE IS SCALED AGAINST THE LEARNER'S OWN LOUDEST MOMENT, like the model's line is scaled
 * against the model's. The two lines are therefore a comparison of SHAPE — where the stress went —
 * and not of absolute loudness, which the attempt panel's numbers carry.
 *
 * THE SOUNDS ARE THE ENGINE'S OWN READING: the IPA the engine aligned the learner against, not a
 * guess from the plan. A sound the learner did not make is the engine's own empty-set mark, and a
 * vowel they made as another vowel is the vowel they made.
 */
import type { AttemptFrame, AttemptMeasurement, PhoneMeasure, TargetSpec } from "../contract.ts";
import { audibleSpan } from "../scrub.ts";
import { MISSING, tokenizeIpa } from "./attemptIpa.ts";

/** One sound of the plan, as the learner made it. */
export interface LearnerPhone {
  /** the plan's index for this sound */
  index: number;
  /** the sound the learner made: the model's own, or the vowel it was nearer to */
  ipa: string;
  /** the model's own sound for this place */
  targetIpa: string;
  /** the kind of sound: "vowel", "stop", "fricative", … */
  kind: string;
  /** whether the learner made a different vowel than the model */
  off: boolean;
  /** whether the learner made no sound where the model had one */
  missing: boolean;
  /** the learner's own length, in seconds; null when the sound was not measured */
  durationS: number | null;
  /** the model's length for this sound, in seconds */
  targetDurationS: number | null;
  /** whether the learner's length is off by more than the engine's tolerance */
  durationOff: boolean;
  /** where the sound starts in the model's time */
  tt0: number;
  /** where the sound ends in the model's time */
  tt1: number;
}

/** A sound the learner made that the model does not have. */
export interface LearnerExtra {
  /** the kind of sound: "vowel" or "consonant" */
  kind: string;
  /** the nearest calibrated vowel, when the sound was a vowel */
  nearest: string | null;
  /** where the sound starts in the model's time */
  tt0: number;
  /** where the sound ends in the model's time */
  tt1: number;
}

/** One moment of the learner's own voice. */
export interface LearnerSample {
  /** the moment, in the model's time */
  t: number;
  /** the level, 0..1, over the learner's own loudest moment */
  level: number;
}

/** The learner's own voice, as a picture of time. */
export interface LearnerGraph {
  /** the plan's sounds, as the learner made them */
  phones: LearnerPhone[];
  /** the sounds the learner added */
  extras: LearnerExtra[];
  /** the learner's own level over time, in the model's columns */
  curve: LearnerSample[];
  /** the level the curve is drawn against: the learner's own loudest moment */
  scale: number;
}

/** How many moments the learner's line is drawn from. */
const STEPS = 240;

/**
 * The learner's own voice, as a picture of time, or null when there is nothing to draw.
 *
 * Null when there is no measurement, or when the engine measured no sound with a span of its own:
 * without one there is no correspondence to the plan's columns to be had, and a wrong picture is
 * worse than none.
 */
export function learnerGraph(
  measurement: AttemptMeasurement | null,
  spec: TargetSpec | null,
): LearnerGraph | null {
  if (!measurement || !spec) return null;
  // THERE HAS TO BE A SOUND THE ENGINE MEASURED WITH A SPAN OF ITS OWN: without one there is no
  // correspondence to the plan's columns to be had, and a wrong picture is worse than none.
  const anchored = measurement.phones.some(
    (p) => p.t0 !== null && p.t1 !== null && spec.phonemes[p.index] !== undefined,
  );
  if (!anchored) return null;

  // THE SOUNDS ARE THE ENGINE'S READING: the IPA it aligned the learner against, read against the
  // plan. A sound that was not made is the engine's empty-set mark — for a vowel that was never
  // matched and for a consonant that was silent — and a vowel made as another vowel is that vowel.
  const missing = new Set<number>();
  const heard = new Map<number, string>();
  const tokens = tokenizeIpa(measurement.heardIpa, measurement.phones, "heard");
  if (tokens) {
    for (const token of tokens) {
      if (token.phoneIndex < 0) continue;
      heard.set(token.phoneIndex, token.ipa);
      if (token.missing) missing.add(token.phoneIndex);
    }
  } else {
    // A string that does not fit the plan is not read against it; the engine's own list of the
    // sounds that were not made is then the only account of them there is.
    for (const index of measurement.missing) missing.add(index);
  }

  const measured = new Map<number, PhoneMeasure>();
  for (const phone of measurement.phones) measured.set(phone.index, phone);

  const phones: LearnerPhone[] = [];
  for (let index = 0; index < spec.phonemes.length; index++) {
    const target = spec.phonemes[index]!;
    const phone = measured.get(index);
    if (!phone) continue;
    const off = phone.off;
    const own = off && phone.closestOther ? phone.closestOther : phone.ipa;
    phones.push({
      index,
      ipa: missing.has(index) ? MISSING : heard.get(index) ?? own,
      targetIpa: target.ipa,
      kind: phone.kind,
      off,
      missing: missing.has(index),
      durationS: phone.durationS,
      targetDurationS: phone.targetDurationS,
      durationOff: phone.durationOff,
      tt0: target.t0,
      tt1: target.t1,
    });
  }

  const frames = measurement.frames;
  const word = audibleSpan(spec);
  const span = Math.max(measurement.durationS, frames.length ? frames[frames.length - 1]!.t : 0);
  // THE WHOLE ATTEMPT, ON THE WORD'S OWN SPAN: one factor across the capture, so the learner's
  // line starts where the model's line starts and ends where it ends, however slowly or quickly
  // the word was said. The lengths are not rescaled — the bars under the line carry those.
  const toWord = (t: number): number =>
    span > 0 ? word.t0 + (Math.min(Math.max(t, 0), span) / span) * (word.t1 - word.t0) : word.t0;

  const extras: LearnerExtra[] = measurement.extras.map((extra) => ({
    kind: extra.kind,
    nearest: extra.nearest,
    tt0: toWord(extra.t0),
    tt1: toWord(extra.t1),
  }));

  // THE LEARNER'S OWN LINE: the capture's level over the capture's own time, drawn across the
  // word. The level is the learner's own — nothing here is drawn from the model.
  const curve: LearnerSample[] = [];
  if (span > 0) {
    for (let i = 0; i <= STEPS; i++) {
      const t = (span * i) / STEPS;
      curve.push({ t: toWord(t), level: levelAt(frames, t) });
    }
  }

  const peak = frames.reduce((a, f) => Math.max(a, f.level), 0);
  return { phones, extras, curve, scale: Math.max(peak, 0.02) };
}

/** The learner's level at a moment, read between the frames that bracket it. */
function levelAt(frames: AttemptFrame[], t: number): number {
  if (!frames.length) return 0;
  const first = frames[0]!;
  if (t <= first.t) return first.level;
  const last = frames[frames.length - 1]!;
  if (t >= last.t) return last.level;
  let at = 0;
  while (at < frames.length - 1 && frames[at + 1]!.t <= t) at++;
  const a = frames[at]!;
  const b = frames[Math.min(at + 1, frames.length - 1)]!;
  const width = b.t - a.t;
  const u = width > 0 ? (t - a.t) / width : 0;
  return a.level + (b.level - a.level) * u;
}
