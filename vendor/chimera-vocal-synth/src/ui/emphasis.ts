import type { TargetSpec, TrackFrame } from "./contract.ts";

/**
 * The word's emphasis: how loud each phone is, and which phone carries the lexical stress.
 *
 * WHY THE ENGINE'S OWN TELEMETRY, NOT A RULE. The plan tells us *where* each phone is and whether
 * it carries stress, but it does not say how strong it sounds. The trajectory already does: the
 * engine reports, for every frame of the render it made, the output level (`outRms`). That is the
 * number the learner will hear, so the emphasis shown is measured off the same render the learner
 * is about to play, and it cannot disagree with the sound the way a guessed curve could.
 *
 * WHY THE PLAN'S STRESS IS KEPT SEPARATE. Lexical stress is the plan's answer — 0 unstressed, 1
 * primary, 2 secondary — and the engine puts it on the syllable's vowel, so a consonant that
 * carries no stress of its own reports `null`. The level says how strong a phone sounds; the
 * stress says which syllable the word leans on. They are different facts and the display shows
 * both.
 */

/** One phone, with the emphasis measured under it. */
export interface EmphasisPhone {
  /** the phone's index in the plan */
  index: number;
  /** the phone's IPA */
  ipa: string;
  /** the phone's kind, as the engine classifies it */
  kind: string;
  /** when the phone starts, in seconds */
  t0: number;
  /** when the phone ends, in seconds */
  t1: number;
  /** how long the phone lasts, in seconds */
  durationS: number;
  /** the plan's lexical stress: 0 unstressed, 1 primary, 2 secondary, null when it carries none */
  stress: number | null;
  /** the loudest the engine's output got under this phone, 0..1 */
  peakLevel: number;
  /** the mean output level under this phone, 0..1 */
  meanLevel: number;
}

/** One sample of the emphasis curve, over the word's own span. */
export interface EmphasisSample {
  /** the time, in seconds from the start of the track */
  t: number;
  /** the output level at that moment, 0..1 */
  level: number;
}

/** How the plan's stress reads on screen. */
export function stressLabel(stress: number | null): string {
  if (stress === null) return "NO STRESS";
  if (stress >= 2) return "SECONDARY STRESS";
  if (stress === 1) return "STRESSED";
  return "UNSTRESSED";
}

/** The frames that fall inside a span. A span shorter than the frame step still gets the frame nearest its middle. */
function framesIn(frames: TrackFrame[], t0: number, t1: number): TrackFrame[] {
  const inside = frames.filter((f) => f.t >= t0 && f.t < t1);
  if (inside.length) return inside;
  let best: TrackFrame | null = null;
  let bestGap = Infinity;
  const mid = (t0 + t1) / 2;
  for (const f of frames) {
    const gap = Math.abs(f.t - mid);
    if (gap < bestGap) {
      bestGap = gap;
      best = f;
    }
  }
  return best ? [best] : [];
}

/**
 * Every phone in the plan, with the emphasis measured under it.
 *
 * With no trajectory there is nothing measured and the phones keep the plan's own facts; the
 * display then shows duration and stress alone, which is still true.
 */
export function emphasise(spec: TargetSpec, frames: TrackFrame[] | null): EmphasisPhone[] {
  return spec.phonemes.map((p, index) => {
    const under = frames ? framesIn(frames, p.t0, p.t1) : [];
    const levels = under.map((f) => f.tele.outRms);
    const peak = levels.length ? Math.max(...levels) : 0;
    const mean = levels.length ? levels.reduce((a, b) => a + b, 0) / levels.length : 0;
    return {
      index,
      ipa: p.ipa,
      kind: p.kind,
      t0: p.t0,
      t1: p.t1,
      durationS: p.t1 - p.t0,
      stress: p.stress,
      peakLevel: peak,
      meanLevel: mean,
    };
  });
}

/**
 * The emphasis curve over a span: the level the engine produced, at even steps.
 *
 * THE CURVE IS INTERPOLATED, THE NUMBERS ARE NOT. The frames come at 30 a second, so a short
 * phone gets one or two of them; the curve is drawn between the frames so it reads as a contour
 * rather than a staircase, and every number the display quotes comes from the frames themselves.
 */
export function emphasisCurve(
  frames: TrackFrame[] | null,
  t0: number,
  t1: number,
  samples = 240,
): EmphasisSample[] {
  const out: EmphasisSample[] = [];
  if (!frames || frames.length === 0 || !(t1 > t0)) {
    for (let i = 0; i <= samples; i++) out.push({ t: t0 + ((t1 - t0) * i) / samples, level: 0 });
    return out;
  }
  const times = frames.map((f) => f.t);
  for (let i = 0; i <= samples; i++) {
    const t = t0 + ((t1 - t0) * i) / samples;
    // the frame before and the frame after: the level is read between them
    let lo = 0;
    while (lo < times.length - 1 && (times[lo + 1] ?? 0) <= t) lo++;
    const a = frames[lo]!;
    const b = frames[Math.min(lo + 1, frames.length - 1)]!;
    const span = b.t - a.t;
    const u = span > 0 ? Math.max(0, Math.min(1, (t - a.t) / span)) : 0;
    const level = a.tele.outRms + (b.tele.outRms - a.tele.outRms) * u;
    out.push({ t, level });
  }
  return out;
}

/**
 * The scale the emphasis is drawn on: the loudest moment in the span, with a floor so a word
 * whose phones are all quiet is not stretched into looking loud.
 */
export function emphasisScale(phones: EmphasisPhone[]): number {
  const peak = phones.reduce((a, p) => Math.max(a, p.peakLevel), 0);
  return Math.max(peak, 0.02);
}
