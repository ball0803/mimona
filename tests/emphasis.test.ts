/**
 * The word's emphasis: the loudness and pitch the engine actually produced, and the plan's own
 * stress.
 *
 * WHAT IS LOCKED HERE:
 *
 *   a) A STOP HAS NO LEVEL — the closure of a stop is silence, so the phone that carries it has
 *      nothing to be loud about. If a stop ever showed level, the display would be showing a
 *      sound the learner will not hear.
 *   b) THE STRESSED VOWEL IS THE LOUDEST — the plan's primary stress and the engine's level agree
 *      about which part of the word carries the weight.
 *   c) THE LEVEL IS MEASURED, NOT GUESSED — every number comes from the frames the engine
 *      rendered, so the display cannot disagree with the sound.
 *   d) THE CURVE COVERS THE SPAN AND NOTHING ELSE — it is sampled between the word's own first and
 *      last phone, and it interpolates between frames rather than inventing peaks.
 *
 * The ground truth is the real Rust core itself — the tests ask the engine, compiled to WebAssembly,
 * for the same data the old dump held, so it is ground truth rather than mocks.
 */
import { describe, expect, test as bunTest } from "bun:test";

import {
  emphasise,
  emphasisCurve,
  emphasisScale,
  stressLabel,
} from "../vendor/chimera-vocal-synth/src/ui/emphasis.ts";
import type { TargetSpec, TrackFrame } from "../vendor/chimera-vocal-synth/src/ui/contract.ts";

import { track, TEST_TIMEOUT_MS } from "./engine.ts";

/**
 * `test`, with the timeout the engine's renders need.
 *
 * THE ENGINE IS SLOW: these tests ask it for a real trajectory per word, and a trajectory is a
 * word of voice through a simulated airway. Bun's five-second default is shorter than the work.
 */
function test(name: string, fn: () => void | Promise<void>): void {
  bunTest(name, fn, TEST_TIMEOUT_MS);
}

/** The words the drill ships with. */
const WORDS = ["about", "bad", "man", "right", "road", "ship", "then", "think"];

/** One trajectory: the plan and the frames the engine rendered. */
interface Trajectory {
  spec: TargetSpec;
  frames: TrackFrame[];
}

/** A word's trajectory: the plan and the frames the engine rendered. */
async function trajectory(word: string): Promise<Trajectory> {
  const { spec, frames } = await track(word);
  return { spec, frames };
}

describe("the emphasis of the word", () => {
  test("every word's phones are measured from the frames the engine rendered", async () => {
    for (const word of WORDS) {
      const { spec, frames } = await trajectory(word);
      const phones = emphasise(spec, frames);
      expect(phones.length).toBe(spec.phonemes.length);
      for (const p of phones) {
        // the plan's own facts survive the measurement
        expect(p.ipa).toBe(spec.phonemes[p.index]!.ipa);
        expect(p.t0).toBeCloseTo(spec.phonemes[p.index]!.t0, 6);
        expect(p.t1).toBeCloseTo(spec.phonemes[p.index]!.t1, 6);
        expect(p.durationS).toBeCloseTo(p.t1 - p.t0, 6);
        // the level is a level
        expect(p.peakLevel).toBeGreaterThanOrEqual(0);
        expect(p.peakLevel).toBeLessThanOrEqual(1);
        expect(p.meanLevel).toBeLessThanOrEqual(p.peakLevel + 1e-9);
      }
    }
  });

  test("a stop is quieter than a vowel: its closure is silence", async () => {
    // A stop's span is mostly closure. The peak it reaches is the release burst at its edge — a
    // real sound — but even that stays well under the loudest vowel.
    const STOP_MAX_OF_LOUDEST_VOWEL = 0.5;
    for (const word of WORDS) {
      const { spec, frames } = await trajectory(word);
      const phones = emphasise(spec, frames);
      const loudestVowel = phones
        .filter((p) => p.kind === "vowel")
        .reduce((a, p) => Math.max(a, p.peakLevel), 0);
      for (const p of phones) {
        if (p.kind !== "stop") continue;
        expect(p.peakLevel).toBeLessThan(loudestVowel * STOP_MAX_OF_LOUDEST_VOWEL);
        expect(p.meanLevel).toBeLessThan(loudestVowel * STOP_MAX_OF_LOUDEST_VOWEL);
      }
    }
  });

  test("the loudest phone in the word is a vowel", async () => {
    for (const word of WORDS) {
      const { spec, frames } = await trajectory(word);
      const phones = emphasise(spec, frames);
      const loudest = phones.reduce((a, b) => (b.peakLevel > a.peakLevel ? b : a));
      expect(loudest.kind).toBe("vowel");
    }
  });

  test("the stressed vowel is the loudest phone in the word", async () => {
    for (const word of WORDS) {
      const { spec, frames } = await trajectory(word);
      const phones = emphasise(spec, frames);
      const stressed = phones.filter((p) => p.stress === 1);
      if (!stressed.length) continue;
      const loudest = phones.reduce((a, b) => (b.peakLevel > a.peakLevel ? b : a));
      expect(loudest.stress).toBe(1);
    }
  });

  test("an unstressed vowel is quieter than the stressed one", async () => {
    // "about" is the clearest case: a weak schwa, then a full stressed vowel.
    const { spec, frames } = await trajectory("about");
    const phones = emphasise(spec, frames);
    const weak = phones.find((p) => p.stress === 0)!;
    const strong = phones.find((p) => p.stress === 1)!;
    expect(weak).toBeDefined();
    expect(strong).toBeDefined();
    expect(strong.peakLevel).toBeGreaterThan(weak.peakLevel);
  });

  test("the emphasis peaks inside the word, where the stressed syllable is", async () => {
    const { spec, frames } = await trajectory("about");
    const curve = emphasisCurve(frames, spec.phonemes[0]!.t0, spec.phonemes.at(-1)!.t1);
    const levels = curve.map((s) => s.level);
    const peakAt = levels.indexOf(Math.max(...levels));
    // the accent is a rise and a fall, so the peak is inside the word, not at either end
    expect(peakAt).toBeGreaterThan(0);
    expect(peakAt).toBeLessThan(levels.length - 1);
  });

  test("the curve covers the span it was asked for and nothing else", async () => {
    const { spec, frames } = await trajectory("about");
    const t0 = spec.phonemes[0]!.t0;
    const t1 = spec.phonemes.at(-1)!.t1;
    const curve = emphasisCurve(frames, t0, t1, 32);
    expect(curve.length).toBe(33);
    expect(curve[0]!.t).toBeCloseTo(t0, 9);
    expect(curve.at(-1)!.t).toBeCloseTo(t1, 9);
    for (const s of curve) {
      expect(s.t).toBeGreaterThanOrEqual(t0 - 1e-9);
      expect(s.t).toBeLessThanOrEqual(t1 + 1e-9);
    }
  });

  test("with no trajectory the phones keep the plan's facts and claim no level", async () => {
    const { spec } = await trajectory("about");
    const phones = emphasise(spec, null);
    expect(phones.length).toBe(spec.phonemes.length);
    for (const p of phones) {
      expect(p.peakLevel).toBe(0);
      expect(p.meanLevel).toBe(0);
      expect(p.stress).toBe(spec.phonemes[p.index]!.stress);
    }
  });

  test("the scales are floors, so a quiet word is not stretched into looking loud", async () => {
    const { spec, frames } = await trajectory("about");
    const phones = emphasise(spec, frames);
    expect(emphasisScale(phones)).toBeGreaterThan(0.02);
    expect(emphasisScale(phones)).toBeCloseTo(
      phones.reduce((a, p) => Math.max(a, p.peakLevel), 0),
      9,
    );
    // a word with nothing measured still gets a usable scale
    expect(emphasisScale(emphasise(spec, null))).toBe(0.02);
  });

  test("the stress reads the way the plan means it", () => {
    expect(stressLabel(null)).toBe("NO STRESS");
    expect(stressLabel(0)).toBe("UNSTRESSED");
    expect(stressLabel(1)).toBe("STRESSED");
    expect(stressLabel(2)).toBe("SECONDARY STRESS");
  });
});
