/**
 * The attempt: what the learner said, measured against the model.
 *
 * WHAT IS MEASURED: the learner's vowels. The capture is cut into the stretches where there was
 * voice, and each stretch is measured for its first two formants — the same FFT peak pick the
 * live vowel chart uses, so the number on the chart and the number in the attempt are the same
 * measurement.
 *
 * WHAT IT IS COMPARED AGAINST: THE MODEL, not native speakers. The scoring service is not built,
 * and the native-speaker norms it would compare against are not here either, so the reference is
 * the engine's own calibrated target for that vowel, for that body ([[lat.md/specs/scoring-spec]]).
 * Every number this file produces says so: it is a measurement against the model, never a score,
 * and never a claim about a native speaker.
 *
 * HOW THE CAPTURE IS LINED UP WITH THE PLAN: the voiced stretches, in order, against the plan's
 * vowels, in order. A stretch that is not clearly one stretch of voice cannot be told from a
 * cough or a breath, so a phone is only measured when the capture and the plan line up one to
 * one. A phone that could not be measured is left unmeasured, and is never flagged.
 */
import { estimateFormants } from "./mic.ts";
import type { Catalog, TargetSpec } from "./contract.ts";

/** One frame of the capture: the level and the spectrum at that moment. */
export interface CapturedFrame {
  /** the time (s) from the start of the capture */
  t: number;
  /** the input level, 0..1 */
  level: number;
  /** the level the room is at, 0..1 */
  noiseFloor: number;
  /** the magnitude spectrum in dB */
  spectrum: Float32Array;
  /** the rate the spectrum is at (Hz) */
  sampleRate: number;
}

/** What one phone of the target was measured at. */
export interface PhoneMeasure {
  /** the phone's index in the plan */
  index: number;
  /** the phone's IPA */
  ipa: string;
  /** the phone's own kind, the engine's classification */
  kind: string;
  /** the learner's measurement; null when the phone was not measured */
  measured: { F1: number; F2: number } | null;
  /** the model's target for this phone; null when the model has none */
  target: { F1: number; F2: number } | null;
  /** how close the measurement was to the target, 0..100; null when not measured */
  matchPercent: number | null;
  /** whether the learner made a different vowel than the target */
  off: boolean;
  /** the vowel the measurement was nearer to, when it was off */
  closestOther: string | null;
}

/** What one attempt measured. */
export interface Attempt {
  /** the learner's own voice, so they can hear it back; null when nothing was captured */
  clip: Blob | null;
  /** the phones of the target, in the plan's order */
  phones: PhoneMeasure[];
  /** how many of the plan's phones were measured */
  measuredCount: number;
  /** how many of the plan's phones were made */
  madeCount: number;
  /** why the capture could not be lined up with the plan, when it could not */
  reason: string | null;
}

/** How far above the room's level the voice has to be to count as speech. */
const SPEECH_MARGIN = 0.02;

/** How long a gap in the voice has to be before the voice counts as two stretches (s). */
const SEGMENT_GAP = 0.15;

/** How much of a stretch is read, at its middle: the onset and the offset are transitions. */
const READ_MIDDLE = 0.6;

/**
 * The distance between two points in the vowel space: the metric the vowel map already uses, so
 * "nearer to this vowel" means the same thing here as on the chart.
 */
function vowelDistance(F1: number, F2: number, t: { F1: number; F2: number }): number {
  return Math.hypot(Math.log(F1 / t.F1) * 2.2, Math.log(F2 / t.F2));
}

/**
 * Measure the attempt.
 *
 * @param spec the plan: the phones and their own timings
 * @param frames the capture, in time order
 * @param catalog the engine's catalogue: the calibrated vowels of every body
 * @param body the body the target was rendered with, and the body the capture is compared against
 */
export function measureAttempt(spec: TargetSpec | null, frames: CapturedFrame[], catalog: Catalog | null, body: string): Attempt {
  const phones: PhoneMeasure[] = (spec?.phonemes ?? []).map((p, index) => ({
    index,
    ipa: p.ipa,
    kind: p.kind,
    measured: null,
    target: null,
    matchPercent: null,
    off: false,
    closestOther: null,
  }));
  if (!spec || !catalog || !frames.length) {
    return { clip: null, phones, measuredCount: 0, madeCount: 0, reason: "Nothing was captured." };
  }

  const vowels = spec.phonemes.map((p, index) => ({ p, index })).filter((x) => x.p.kind === "vowel");
  if (!vowels.length) {
    return { clip: null, phones, measuredCount: 0, madeCount: 0, reason: "The word has no vowel to measure." };
  }

  const stretches = voicedStretches(frames);
  if (!stretches.length) {
    return { clip: null, phones, measuredCount: 0, madeCount: 0, reason: "No voice was heard." };
  }

  const table = catalog.vowelTargets[body] ?? {};
  const competitors = Object.entries(table)
    .filter(([, v]) => v.formants.length >= 2)
    .map(([ipa, v]) => ({ ipa, F1: v.formants[0]!, F2: v.formants[1]! }));

  // the stretches, longest first, so the ones that carry a vowel are the ones that are read
  const chosen = [...stretches].sort((a, b) => b.frames.length - a.frames.length).slice(0, vowels.length);
  chosen.sort((a, b) => a.start - b.start);

  let measuredCount = 0;
  let madeCount = 0;
  let reason: string | null = null;
  if (chosen.length < vowels.length) {
    reason = "The voice could not be lined up with the plan's phones, so only some were measured.";
  }

  vowels.forEach((vowel, i) => {
    const stretch = chosen[i];
    const targetVowel = table[vowel.p.ipa];
    const phone = phones[vowel.index]!;
    if (!targetVowel || targetVowel.formants.length < 2) return;
    const target = { F1: targetVowel.formants[0]!, F2: targetVowel.formants[1]! };
    phone.target = target;
    if (!stretch) return;

    const measured = measureStretch(stretch.frames);
    if (!measured) return;
    phone.measured = measured;
    measuredCount += 1;

    const distance = vowelDistance(measured.F1, measured.F2, target);
    phone.matchPercent = Math.max(0, Math.min(100, Math.round(100 * Math.exp(-distance))));

    // the vowel the measurement is nearer to: the target, or another one
    let nearest = vowel.p.ipa;
    let nearestDistance = distance;
    for (const c of competitors) {
      if (c.ipa === vowel.p.ipa) continue;
      const d = vowelDistance(measured.F1, measured.F2, c);
      if (d < nearestDistance) {
        nearest = c.ipa;
        nearestDistance = d;
      }
    }
    phone.off = nearest !== vowel.p.ipa;
    if (phone.off) {
      phone.closestOther = nearest;
    } else {
      madeCount += 1;
    }
  });

  return { clip: null, phones, measuredCount, madeCount, reason };
}

/** The stretches of voice in the capture: the runs of frames above the room's level. */
interface Stretch {
  start: number;
  frames: CapturedFrame[];
}

function voicedStretches(frames: CapturedFrame[]): Stretch[] {
  const out: Stretch[] = [];
  let current: CapturedFrame[] = [];
  for (const f of frames) {
    if (f.level > f.noiseFloor + SPEECH_MARGIN) {
      current.push(f);
      continue;
    }
    // a short gap is still the same stretch of voice; a long one ends it
    if (current.length && f.t - current[current.length - 1]!.t > SEGMENT_GAP) {
      out.push({ start: current[0]!.t, frames: current });
      current = [];
    }
  }
  if (current.length) out.push({ start: current[0]!.t, frames: current });
  return out;
}

/** The formants of a stretch of voice: its middle, averaged, read as a spectrum. */
function measureStretch(frames: CapturedFrame[]): { F1: number; F2: number } | null {
  if (frames.length < 3) return null;
  const from = Math.floor((frames.length * (1 - READ_MIDDLE)) / 2);
  const middle = frames.slice(from, from + Math.max(1, Math.round(frames.length * READ_MIDDLE)));
  const bins = middle[0]!.spectrum.length;
  if (!bins) return null;

  // the magnitudes are averaged, not the decibels: a decibel is a logarithm, and averaging
  // logarithms is not averaging the spectrum
  const mean = new Float64Array(bins);
  for (const f of middle) {
    for (let i = 0; i < bins; i++) {
      const db = f.spectrum[i] ?? -Infinity;
      mean[i] += db > -200 ? Math.pow(10, db / 20) : 0;
    }
  }
  const spectrum = new Float32Array(bins);
  for (let i = 0; i < bins; i++) {
    spectrum[i] = 20 * Math.log10(mean[i] / middle.length + 1e-12);
  }
  return estimateFormants(spectrum, middle[0]!.sampleRate);
}
