/**
 * The learner's own voice, as a picture of time.
 *
 * WHAT IS LOCKED HERE:
 *
 *   a) THE WHOLE ATTEMPT IS DRAWN ACROSS THE WORD — the learner's capture is a different length
 *      from the model's word, so the two cannot share a clock; the learner's whole capture is
 *      drawn across the word's own span, so both lines start together and end together.
 *   b) THE LINE IS SCALED AGAINST THE LEARNER'S OWN LOUDEST MOMENT — so the two lines are a
 *      comparison of shape, and not of loudness.
 *   c) THE SOUNDS ARE THE ENGINE'S OWN READING — a sound that was not made is the engine's
 *      empty-set mark (for a vowel that was never matched and for a consonant that was silent),
 *      and a vowel made as another vowel is the vowel they made.
 *   d) THE LENGTHS ARE THE LEARNER'S OWN, NOT RESCALED — the length they actually held, against
 *      the length the model planned, so a sound they dragged out is a longer bar.
 *   e) NO ATTEMPT, NO PICTURE — a wrong picture is worse than none.
 */
import { describe, expect, test } from "bun:test";

import { MISSING } from "../vendor/chimera-vocal-synth/src/ui/drill/attemptIpa.ts";
import { learnerGraph } from "../vendor/chimera-vocal-synth/src/ui/drill/learnerRibbon.ts";
import type { AttemptMeasurement, PhoneMeasure, TargetSpec } from "../vendor/chimera-vocal-synth/src/ui/contract.ts";

/** A plan for a three-phone word: the target's own phone boundaries. */
const SPEC: TargetSpec = {
  version: 1,
  word: "about",
  body: { female: 0, child: 0 },
  focus: null,
  sampleRate: 48000,
  totalDurationS: 1.2,
  phonemes: [
    {
      ipa: "a",
      t0: 0,
      t1: 0.4,
      stress: 1,
      kind: "vowel",
      targets: { dominant: [], areaCm2: null, formantsHz: [700, 1200], artic: {} },
      durationTargetS: 0.4,
    },
    {
      ipa: "b",
      t0: 0.4,
      t1: 0.6,
      stress: null,
      kind: "stop",
      targets: { dominant: [], areaCm2: null, formantsHz: [], artic: {} },
      durationTargetS: 0.2,
    },
    {
      ipa: "ə",
      t0: 0.6,
      t1: 1.2,
      stress: null,
      kind: "vowel",
      targets: { dominant: [], areaCm2: null, formantsHz: [500, 1500], artic: {} },
      durationTargetS: 0.6,
    },
  ],
};

/** One measured phone of the plan. */
function phone(index: number, opts: { t0: number; t1: number; off?: string; measured?: boolean }): PhoneMeasure {
  const measured = opts.measured ?? true;
  return {
    index,
    ipa: SPEC.phonemes[index]!.ipa,
    kind: SPEC.phonemes[index]!.kind,
    measured: measured ? { f1: 700, f2: 1200 } : null,
    target: { f1: 700, f2: 1200 },
    matchPercent: measured ? 90 : null,
    off: opts.off !== undefined,
    closestOther: opts.off ?? null,
    durationS: opts.t1 - opts.t0,
    t0: opts.t0,
    t1: opts.t1,
    targetDurationS: SPEC.phonemes[index]!.durationTargetS,
    durationRatio: 1,
    f0: 120,
    durationOff: false,
    stressOff: false,
  };
}

/** The engine's answer: the middle sound was silent, and the last vowel was made as another. */
const MEASUREMENT: AttemptMeasurement = {
  sampleRate: 48000,
  durationS: 1,
  samples: "",
  trimmedLeadS: 0.2,
  trimmedTailS: 0.1,
  trimmedInnerS: 0,
  frames: [
    { t: 0, level: 0.2, f0: 0, f1: 0, f2: 0 },
    { t: 0.225, level: 1, f0: 120, f1: 700, f2: 1200 },
    { t: 0.45, level: 0.3, f0: 0, f1: 0, f2: 0 },
    { t: 0.55, level: 0.1, f0: 0, f1: 0, f2: 0 },
    { t: 0.775, level: 0.8, f0: 120, f1: 500, f2: 1500 },
    { t: 1, level: 0, f0: 0, f1: 0, f2: 0 },
  ],
  peaks: [],
  phones: [
    phone(0, { t0: 0, t1: 0.45 }),
    phone(1, { t0: 0.45, t1: 0.55, measured: false }),
    phone(2, { t0: 0.55, t1: 1, off: "ɪ" }),
  ],
  targetIpa: "ˈabə",
  heardIpa: "ˈa∅ɪ",
  extras: [{ t0: 0.47, t1: 0.5, kind: "vowel", nearest: "æ" }],
  missing: [],
  stressOff: false,
  reason: null,
};

describe("the learner's line across the word", () => {
  test("the whole attempt is drawn across the word's span, so both lines start and end together", () => {
    const graph = learnerGraph(MEASUREMENT, SPEC)!;

    // the word is 1.2 s of the model's time and the capture is 1 s of the learner's, so one factor
    // carries every moment across: the loudest moment, 0.225 s in, lands at 0.27 s of the word
    const peak = graph.curve.reduce((a, b) => (b.level > a.level ? b : a));
    expect(peak.level).toBeCloseTo(1, 6);
    expect(peak.t).toBeCloseTo(0.27, 2);
    expect(graph.curve[0]!.t).toBeCloseTo(SPEC.phonemes[0]!.t0, 6);
    expect(graph.curve[graph.curve.length - 1]!.t).toBeCloseTo(
      SPEC.phonemes[SPEC.phonemes.length - 1]!.t1,
      6,
    );
  });

  test("the line never runs past the end of the word", () => {
    const graph = learnerGraph(MEASUREMENT, SPEC)!;

    for (const s of graph.curve) {
      expect(s.t).toBeGreaterThanOrEqual(0);
      expect(s.t).toBeLessThanOrEqual(SPEC.phonemes[SPEC.phonemes.length - 1]!.t1);
    }
  });

  test("the line is scaled against the learner's own loudest moment", () => {
    const graph = learnerGraph(MEASUREMENT, SPEC)!;

    expect(graph.scale).toBeCloseTo(1, 6);
    expect(Math.max(...graph.curve.map((s) => s.level))).toBeCloseTo(1, 6);
  });

  test("a capture with no sound in it is still a picture", () => {
    const quiet = { ...MEASUREMENT, frames: MEASUREMENT.frames.map((f) => ({ ...f, level: 0 })) };

    const graph = learnerGraph(quiet, SPEC)!;

    // the scale has a floor, so a silent capture is not stretched into looking loud
    expect(graph.scale).toBeCloseTo(0.02, 6);
    expect(Math.max(...graph.curve.map((s) => s.level))).toBeCloseTo(0, 6);
  });
});

describe("the sounds the learner actually made", () => {
  test("a consonant that was silent is the missing mark", () => {
    const graph = learnerGraph(MEASUREMENT, SPEC)!;

    expect(graph.phones[1]!.missing).toBe(true);
    expect(graph.phones[1]!.ipa).toBe(MISSING);
  });

  test("a vowel made as another vowel is the vowel they made", () => {
    const graph = learnerGraph(MEASUREMENT, SPEC)!;

    expect(graph.phones[2]!.off).toBe(true);
    expect(graph.phones[2]!.ipa).toBe("ɪ");
  });

  test("a sound made as planned keeps the model's own symbol", () => {
    const graph = learnerGraph(MEASUREMENT, SPEC)!;

    expect(graph.phones[0]!.off).toBe(false);
    expect(graph.phones[0]!.ipa).toBe("a");
    expect(graph.phones[0]!.missing).toBe(false);
  });

  test("the engine's own list is the account of them when the IPA does not fit the plan", () => {
    const unreadable = { ...MEASUREMENT, heardIpa: "zzz", missing: [1] };

    const graph = learnerGraph(unreadable, SPEC)!;

    expect(graph.phones[1]!.missing).toBe(true);
    expect(graph.phones[1]!.ipa).toBe(MISSING);
  });
});

describe("the lengths the learner held", () => {
  test("each sound carries the length they held and the length the model planned", () => {
    const graph = learnerGraph(MEASUREMENT, SPEC)!;

    expect(graph.phones[0]!.durationS).toBeCloseTo(0.45, 6);
    expect(graph.phones[0]!.targetDurationS).toBeCloseTo(0.4, 6);
  });

  test("a sound the learner dragged out is longer than the model's own", () => {
    const graph = learnerGraph(MEASUREMENT, SPEC)!;

    expect(graph.phones[0]!.durationS!).toBeGreaterThan(graph.phones[0]!.targetDurationS!);
  });
});

describe("a sound the learner added", () => {
  test("it is placed where it falls across the word", () => {
    const graph = learnerGraph(MEASUREMENT, SPEC)!;

    expect(graph.extras.length).toBe(1);
    // 0.47 s of a 1 s capture, across a 1.2 s word, is 0.564 s of the word
    expect(graph.extras[0]!.tt0).toBeCloseTo(0.564, 6);
    expect(graph.extras[0]!.nearest).toBe("æ");
  });
});

describe("no attempt, no picture", () => {
  test("there is nothing to draw without a measurement", () => {
    expect(learnerGraph(null, SPEC)).toBeNull();
    expect(learnerGraph(MEASUREMENT, null)).toBeNull();
  });

  test("there is nothing to draw when no sound of the plan was measured", () => {
    const nothing = { ...MEASUREMENT, phones: [] };

    expect(learnerGraph(nothing, SPEC)).toBeNull();
  });
});
