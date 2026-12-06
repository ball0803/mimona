/**
 * The scrub plan: what sounds at a place in the word, and when.
 *
 * WHY A PLAN AND NOT A LOOKUP: the hand can be anywhere in the word, and what is heard there is
 * not one phone — it is two, crossed over. And a stop is not one thing either: its own steady
 * sound is a closure, which is silence, so a stop contributes a moment rather than a sound. The
 * plan is the answer to "what is heard at time t", worked out once from the word's plan and its
 * holds, so the hand's position is a lookup rather than a decision.
 *
 * NOTHING HERE TOUCHES THE AUDIO: the plan is arithmetic over the plan's own timings and the
 * holds' own samples, so it can be checked against the fixtures without a sound.
 */
import type { SustainedPhone, TargetSpec } from "./contract.ts";

/**
 * Below this level the steady part of a hold is a closure: −60 dBFS, which is silence to the ear.
 *
 * The measured holds are a long way either side of it — the quietest carrier is 0.0038 and the
 * loudest closure is 0.0003 — so the test does not sit on a knife edge.
 */
export const CLOSURE_RMS = 0.001;

/** How long the crossfade between two carriers lasts (s). */
export const CROSS = 0.07;

/** A phone that goes on sounding: the voice the scrub is built from. */
export interface Carrier {
  /** the phone's index in the plan */
  index: number;
  phone: SustainedPhone;
  /** how loud the phone's steady part is, so a quiet carrier can be heard over a loud one */
  steadyRms: number;
}

/** A stretch of time over which one carrier crosses into the next. */
export interface Region {
  /** the index in `carriers` of the carrier being left */
  lo: number;
  /** the index in `carriers` of the carrier being entered */
  hi: number;
  /** when the crossfade starts (s) */
  t0: number;
  /** when the crossfade ends (s) */
  t1: number;
}

/** A phone with no steady sound: a closure and a release, heard as a moment. */
export interface Closure {
  /** the phone's index in the plan */
  index: number;
  /** when the closure starts (s) */
  t0: number;
  /** when the closure ends (s) */
  t1: number;
  phone: SustainedPhone;
}

/** Everything the scrub needs to know about one word. */
export interface ScrubPlan {
  carriers: Carrier[];
  regions: Region[];
  closures: Closure[];
  /** the word's own span: the phones' first onset to their last offset (s) */
  span: { t0: number; t1: number };
}

/**
 * How loud a phone's steady part is.
 *
 * THE STEADY PART IS THE LOOP REGION: the hold's own `loopStartS` to `loopEndS`, which is what
 * goes on sounding. A stop's loop region is its closure, and a closure is silence.
 */
export function steadyRms(phone: SustainedPhone): number {
  const sr = phone.sampleRate;
  const start = Math.max(0, Math.min(phone.samples.length, Math.round(phone.loopStartS * sr)));
  const end = Math.max(start, Math.min(phone.samples.length, Math.round(phone.loopEndS * sr)));
  let sum = 0;
  for (let i = start; i < end; i++) {
    const s = phone.samples[i] ?? 0;
    sum += s * s;
  }
  return end > start ? Math.sqrt(sum / (end - start)) : 0;
}

/**
 * The word's own span: its first phone's onset to its last phone's offset.
 *
 * THE SPAN IS THE PLAN'S, NOT THE TRACK'S: the track runs past the last phone to let the last
 * sound ring out, and that tail is not a place the hand can be.
 */
export function audibleSpan(spec: TargetSpec): { t0: number; t1: number } {
  const phones = spec.phonemes;
  if (!phones.length) return { t0: 0, t1: spec.totalDurationS };
  return { t0: phones[0]!.t0, t1: phones[phones.length - 1]!.t1 };
}

/**
 * The plan for a word: its carriers, the windows they cross over in, and its closures.
 *
 * A phone is a CLOSURE if the planner called it a stop, or if its steady part is silent whichever
 * way it was called. The measured test is the second half of that because it is the one that
 * matters: if the engine ever renders a phone as a closure under another name, the voice still
 * does not die.
 */
export function buildScrubPlan(
  spec: TargetSpec,
  holds: Map<number, SustainedPhone>,
): ScrubPlan {
  const carriers: Carrier[] = [];
  const closures: Closure[] = [];
  for (let index = 0; index < spec.phonemes.length; index++) {
    const planned = spec.phonemes[index]!;
    const hold = holds.get(index);
    if (!hold) continue;
    const rms = steadyRms(hold);
    if (hold.kind === "stop" || rms < CLOSURE_RMS) {
      closures.push({ index, t0: planned.t0, t1: planned.t1, phone: hold });
    } else {
      carriers.push({ index, phone: hold, steadyRms: rms });
    }
  }

  const regions: Region[] = [];
  for (let k = 0; k + 1 < carriers.length; k++) {
    const lo = carriers[k]!;
    const hi = carriers[k + 1]!;
    const loEnd = spec.phonemes[lo.index]!.t1;
    const hiStart = spec.phonemes[hi.index]!.t0;
    // A stop between the two carriers owns the time between them: the voice crosses the stop
    // rather than dying at it. Two carriers that touch get a window of their own, so the
    // crossing is a crossing and not a step.
    const gap = hiStart > loEnd;
    const t0 = gap ? loEnd : loEnd - CROSS / 2;
    const t1 = gap ? hiStart : hiStart + CROSS / 2;
    regions.push({ lo: k, hi: k + 1, t0, t1 });
  }

  return { carriers, regions, closures, span: audibleSpan(spec) };
}

/**
 * Where in the carrier list the hand is, and how far across it is.
 *
 * THE CARRIER COORDINATE: the hand's time is mapped onto a continuous position along the
 * carriers, so crossing a stop moves the voice from the sound before it into the sound after it
 * instead of stopping on the silence in between.
 */
export function scrubPosition(
  plan: ScrubPlan,
  t: number,
): { lo: Carrier | null; hi: Carrier | null; mix: number } {
  const { carriers, regions } = plan;
  if (!carriers.length) return { lo: null, hi: null, mix: 0 };
  if (carriers.length === 1) return { lo: carriers[0]!, hi: null, mix: 0 };

  let u: number;
  const last = regions[regions.length - 1];
  if (!last || t <= regions[0]!.t0) {
    u = 0;
  } else if (t >= last.t1) {
    u = carriers.length - 1;
  } else {
    u = 0;
    for (const region of regions) {
      if (t < region.t0) break;
      if (t <= region.t1) {
        const width = region.t1 - region.t0;
        u = region.lo + (width > 0 ? (t - region.t0) / width : 0);
        break;
      }
      u = region.hi;
    }
  }

  const lo = Math.max(0, Math.min(carriers.length - 1, Math.floor(u)));
  const frac = Math.max(0, Math.min(1, u - lo));
  const loCarrier = carriers[lo]!;
  const hiCarrier = lo + 1 < carriers.length ? carriers[lo + 1]! : null;
  return { lo: loCarrier, hi: hiCarrier, mix: frac };
}

/**
 * The closure the hand has just arrived at, if any.
 *
 * THE HAND ARRIVES, IT DOES NOT STAY: the release is heard when the hand enters the closure's
 * own span and not while it is held there, so holding still does not repeat the click.
 */
export function closureEntered(plan: ScrubPlan, from: number, to: number): number {
  for (const closure of plan.closures) {
    const entered = to >= closure.t0 && to < closure.t1;
    const wasIn = from >= closure.t0 && from < closure.t1;
    if (entered && !wasIn) return closure.index;
  }
  return -1;
}
