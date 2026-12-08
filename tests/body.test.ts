/**
 * The continuous body: the store's shape, the reference a vowel is measured against, and the keys
 * that keep one body's render from being handed to another.
 *
 * WHAT IS LOCKED HERE:
 *
 *   a) THE REFERENCE IS THE BODY'S OWN — a mixed body's reference lies between the two bodies it
 *      is mixed from, because the formants blend over the body's weights. A woman's target is not
 *      a man's target played higher, and the reference the learner is measured against is the
 *      target of the voice they are aiming at.
 *   b) THE WORD'S OWN TARGET WINS — the plan carries the targets the core computed for the body
 *      the word was rendered with, so those are the reference, not the catalogue's blend.
 *   c) THE KEY IS THE MIX — two different mixes never share a cached render, a hold or a plan.
 *   d) A PREVIEW IS NOT A COMMIT — previewing shows a body and renders nothing; committing a body
 *      changes the voice and renders the word again, with the mix on the wire.
 */
import { describe, expect, mock, test } from "bun:test";

import { bodyKey, PRESETS, type BodyMix } from "../vendor/chimera-vocal-synth/src/ui/body.ts";
import { blendedVowels, vowelReference } from "../vendor/chimera-vocal-synth/src/ui/vowels.ts";
import type { Catalog, TargetSpec, Trajectory } from "../vendor/chimera-vocal-synth/src/ui/contract.ts";
import type { HumanArtic } from "../vendor/chimera-vocal-synth/src/wasm/types.ts";

/** The calls the frontend made to the Rust core, in order. */
const calls: { cmd: string; args: Record<string, unknown> }[] = [];

/** The track the core answers with: a word with no phones, which is all the store needs. */
function trackFor(body: BodyMix): Trajectory {
  const spec: TargetSpec = {
    version: 1,
    word: "about",
    body,
    focus: null,
    sampleRate: 48000,
    totalDurationS: 1,
    phonemes: [],
  };
  return { spec, samples: [], sampleRate: 48000, rate: 60, frames: [] };
}

mock.module("@tauri-apps/api/core", () => ({
  invoke: async (cmd: string, args: Record<string, unknown>) => {
    calls.push({ cmd, args });
    if (cmd === "word_trajectory") return trackFor(args.body as BodyMix);
    if (cmd === "plan_target") return trackFor(args.body as BodyMix).spec;
    return undefined;
  },
}));

/**
 * A catalogue with three bodies: the same vowels at three sizes, so a blend is a blend of the
 * sizes and not of the vowels.
 */
const CATALOG: Catalog = {
  neutral: {} as HumanArtic,
  articKeys: [],
  vowels: [
    { ipa: "i", example: "see" },
    { ipa: "u", example: "sue" },
  ],
  vowelTargets: {
    male: {
      i: { artic: {}, formants: [300, 2300] },
      u: { artic: {}, formants: [450, 1000] },
    },
    female: {
      i: { artic: {}, formants: [500, 2700] },
      u: { artic: {}, formants: [650, 1700] },
    },
    child: {
      i: { artic: {}, formants: [600, 3000] },
      u: { artic: {}, formants: [750, 2000] },
    },
  },
};

describe("the reference a vowel is measured against", () => {
  test("a mixed body's reference lies between the two bodies it is mixed from", () => {
    const male = vowelReference(null, "i", CATALOG, PRESETS.male)!;
    const female = vowelReference(null, "i", CATALOG, PRESETS.female)!;
    const mixed = vowelReference(null, "i", CATALOG, { female: 0.5, child: 0 })!;

    expect(male.F1).toBe(300);
    expect(female.F1).toBe(500);
    expect(mixed.F1).toBeGreaterThan(male.F1);
    expect(mixed.F1).toBeLessThan(female.F1);
    expect(mixed.F2).toBeGreaterThan(male.F2);
    expect(mixed.F2).toBeLessThan(female.F2);
  });

  test("the blend is the weighted mean of the bodies' formants", () => {
    const quarter = blendedVowels(CATALOG, { female: 0.25, child: 0 }).get("i")!;
    const threeQuarters = blendedVowels(CATALOG, { female: 0.75, child: 0 }).get("i")!;

    expect(quarter.F1).toBeCloseTo(0.75 * 300 + 0.25 * 500, 6);
    expect(threeQuarters.F1).toBeCloseTo(0.25 * 300 + 0.75 * 500, 6);
  });

  test("the word's own target wins over the catalogue's blend", () => {
    const spec: TargetSpec = {
      version: 1,
      word: "about",
      body: { female: 0.5, child: 0 },
      focus: null,
      sampleRate: 48000,
      totalDurationS: 1,
      phonemes: [
        {
          ipa: "i",
          t0: 0,
          t1: 1,
          stress: 1,
          kind: "vowel",
          targets: { dominant: [], areaCm2: null, formantsHz: [410, 2500], artic: {} },
          durationTargetS: null,
        },
      ],
    };

    const reference = vowelReference(spec, "i", CATALOG, { female: 0.5, child: 0 })!;
    expect(reference).toEqual({ F1: 410, F2: 2500 });
  });
});

describe("the body's key", () => {
  test("two different mixes have two different keys", () => {
    expect(bodyKey({ female: 0.5, child: 0 })).not.toBe(bodyKey({ female: 0, child: 0 }));
    expect(bodyKey({ female: 0.5, child: 0 })).not.toBe(bodyKey({ female: 0.5, child: 0.5 }));
    expect(bodyKey({ female: 0.5, child: 0 })).not.toBe(bodyKey({ female: 0, child: 0.5 }));
  });

  test("the same mix always has the same key", () => {
    expect(bodyKey({ female: 0.5, child: 0 })).toBe(bodyKey({ female: 0.5, child: 0 }));
    expect(bodyKey(PRESETS.child)).toBe(bodyKey({ female: 0, child: 1 }));
  });
});

describe("the store's body", () => {
  test("previewing shows a body and renders nothing; committing changes the voice and renders again", async () => {
    const { useStore } = await import("../vendor/chimera-vocal-synth/src/ui/store.ts");

    useStore.setState({ body: PRESETS.male, preview: null, phase: "ready" });
    calls.length = 0;

    useStore.getState().previewBody({ female: 0.5, child: 0 });
    expect(useStore.getState().preview).toEqual({ female: 0.5, child: 0 });
    expect(useStore.getState().body).toEqual(PRESETS.male);
    expect(calls.filter((c) => c.cmd === "word_trajectory")).toHaveLength(0);

    await useStore.getState().setBody({ female: 1, child: 0 });
    expect(useStore.getState().body).toEqual({ female: 1, child: 0 });
    expect(useStore.getState().preview).toBeNull();

    const renders = calls.filter((c) => c.cmd === "word_trajectory");
    expect(renders.length).toBeGreaterThan(0);
    for (const render of renders) expect(render.args.body).toEqual({ female: 1, child: 0 });
  });
});
