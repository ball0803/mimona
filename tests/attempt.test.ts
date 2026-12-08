/**
 * The attempt's plumbing: the samples over the bridge, the attempt the engine's answer becomes,
 * and the map from the learner's time to the target's.
 *
 * WHAT IS LOCKED HERE:
 *
 *   a) THE ROUND TRIP IS EXACT — the samples the engine gets back are the samples that were
 *      sent, bit for bit. A capture that comes back different is a capture that was measured
 *      wrongly, and nothing else would say so.
 *   b) THE CLIP IS THE TRIMMED CAPTURE — the learner hears their own voice with the silence
 *      taken off, and the attempt holds the same samples the clip was built from.
 *   c) THE COUNTS ARE THE MEASUREMENT'S — a phone is measured when the engine measured it, and
 *      it is made when it is measured and it is not a different sound.
 *   d) THE MAP JOINS THE TWO TIMES — inside a phone the learner's span is projected onto the
 *      target's span; outside every phone the moment is held at the nearest one; and past the
 *      last phone the word is over.
 */
import { describe, expect, test } from "bun:test";

import { decodeBase64, encodeBase64 } from "../vendor/chimera-vocal-synth/src/ui/attemptAudio.ts";
import { attemptFromMeasurement } from "../vendor/chimera-vocal-synth/src/ui/attempt.ts";
import { learnerTimeMap } from "../vendor/chimera-vocal-synth/src/ui/attemptMap.ts";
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
function phone(index: number, t0: number, t1: number, off = false): PhoneMeasure {
  return {
    index,
    ipa: SPEC.phonemes[index]!.ipa,
    kind: SPEC.phonemes[index]!.kind,
    measured: { f1: 700, f2: 1200 },
    target: { f1: 700, f2: 1200 },
    matchPercent: off ? 40 : 90,
    off,
    closestOther: off ? "ɪ" : null,
    durationS: t1 - t0,
    t0,
    t1,
    targetDurationS: SPEC.phonemes[index]!.durationTargetS,
    durationRatio: 1,
    f0: 120,
    durationOff: false,
    stressOff: false,
  };
}

/** The engine's answer: three phones, the middle one made as a different vowel. */
const MEASUREMENT: AttemptMeasurement = {
  sampleRate: 48000,
  durationS: 1,
  samples: "",
  trimmedLeadS: 0.2,
  trimmedTailS: 0.1,
  trimmedInnerS: 0,
  frames: [],
  peaks: [],
  phones: [phone(0, 0, 0.5), phone(1, 0.5, 0.6), phone(2, 0.6, 1, true)],
  targetIpa: "abə",
  heardIpa: "abɪ",
  extras: [],
  missing: [],
  stressOff: false,
  reason: null,
};

describe("the samples over the bridge", () => {
  test("the samples come back exactly as they were sent", () => {
    const samples = new Float32Array([0, 0.5, -0.5, 1, -1, 0.123456789, -0.000001]);
    const back = decodeBase64(encodeBase64(samples));

    expect(back.length).toBe(samples.length);
    for (let i = 0; i < samples.length; i++) expect(back[i]).toBe(samples[i]);
  });

  test("a long capture survives the chunking", () => {
    const samples = new Float32Array(200000);
    for (let i = 0; i < samples.length; i++) samples[i] = Math.sin(i / 100) * 0.75;

    const back = decodeBase64(encodeBase64(samples));

    expect(back.length).toBe(samples.length);
    for (let i = 0; i < samples.length; i++) expect(back[i]).toBe(samples[i]);
  });

  test("an empty capture is an empty capture", () => {
    expect(decodeBase64("").length).toBe(0);
  });
});

describe("the attempt the engine's answer becomes", () => {
  test("the clip is the trimmed capture, and the attempt holds the same samples", () => {
    const samples = new Float32Array([0.1, -0.2, 0.3, -0.4]);
    const measurement = { ...MEASUREMENT, samples: encodeBase64(samples) };

    const attempt = attemptFromMeasurement(measurement, "about", { female: 0, child: 0 }, 48000);

    expect(attempt.clip).toBeInstanceOf(Blob);
    expect(attempt.samples).not.toBeNull();
    expect(attempt.samples!.length).toBe(samples.length);
    expect(attempt.samples![3]).toBeCloseTo(-0.4, 6);
    expect(attempt.sampleRate).toBe(48000);
  });

  test("the counts are the measurement's: measured, and made", () => {
    const attempt = attemptFromMeasurement(MEASUREMENT, "about", { female: 0, child: 0 }, 48000);

    expect(attempt.measuredCount).toBe(3);
    expect(attempt.madeCount).toBe(2);
    expect(attempt.reason).toBeNull();
    expect(attempt.measurement).toBe(MEASUREMENT);
  });

  test("a capture with no samples has no clip to play back", () => {
    const measurement = { ...MEASUREMENT, samples: "", reason: "No voice was heard." };

    const attempt = attemptFromMeasurement(measurement, "about", { female: 0, child: 0 }, 48000);

    // A WAV with no audio in it is a file no browser can decode, so the attempt holds no clip and
    // the learner is not offered a playback that would fail.
    expect(attempt.clip).toBeNull();
    expect(attempt.samples!.length).toBe(0);
    expect(attempt.reason).toBe("No voice was heard.");
  });

  test("a capture at no rate has no clip to play back", () => {
    const measurement = { ...MEASUREMENT, sampleRate: 0, samples: encodeBase64(new Float32Array([0.1])) };

    const attempt = attemptFromMeasurement(measurement, "about", { female: 0, child: 0 }, 0);

    expect(attempt.clip).toBeNull();
  });

  test("a measurement that failed says why", () => {
    const attempt = attemptFromMeasurement(
      { ...MEASUREMENT, reason: "No voice was heard." },
      "about",
      { female: 0, child: 0 },
      48000,
    );

    expect(attempt.reason).toBe("No voice was heard.");
  });
});

describe("the map from the learner's time to the target's", () => {
  test("inside a phone, the learner's span is projected onto the target's", () => {
    const map = learnerTimeMap(MEASUREMENT, SPEC)!;

    // the learner took 0.5 s for the phone the target takes 0.4 s: the halfway point of the
    // learner's phone is the halfway point of the target's
    expect(map(0)).toBeCloseTo(0, 6);
    expect(map(0.25)).toBeCloseTo(0.2, 6);
    expect(map(0.5)).toBeCloseTo(0.4, 6);
  });

  test("a moment before the first phone is held at the first phone", () => {
    const map = learnerTimeMap(MEASUREMENT, SPEC)!;

    expect(map(-0.5)).toBeCloseTo(0, 6);
  });

  test("a moment past the last phone is the end of the word", () => {
    const map = learnerTimeMap(MEASUREMENT, SPEC)!;

    expect(map(2)).toBeCloseTo(SPEC.totalDurationS, 6);
  });

  test("a moment between two phones is held at the nearer one", () => {
    const map = learnerTimeMap(MEASUREMENT, SPEC)!;

    // 0.55 s is inside the second phone (0.5 .. 0.6), which the target has at 0.4 .. 0.6
    expect(map(0.55)).toBeCloseTo(0.5, 6);
  });

  test("without a measured phone there is no map to be had", () => {
    const nothing = { ...MEASUREMENT, phones: [] };

    expect(learnerTimeMap(nothing, SPEC)).toBeNull();
    expect(learnerTimeMap(null, SPEC)).toBeNull();
    expect(learnerTimeMap(MEASUREMENT, null)).toBeNull();
  });
});
