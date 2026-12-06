/**
 * The pronunciation drill's scrubber, and the four properties that must never break.
 *
 * WHAT IS LOCKED HERE:
 *
 *   a) THE VOICE NEVER DIES — the user's own words: "THE VOICE IS BREATH ENTIRER TIME". Wherever
 *      the hand is in the word, the carrier mix must be audible; a stop owns no carrier, so the
 *      time it occupies becomes the crossfade between the carriers on either side of it.
 *   b) A STOP'S RELEASE IS AN EVENT, NOT A LOOP — the release is heard when the hand ARRIVES at
 *      the closure, not while it is held there.
 *   c) A PHONE THAT CONTINUES KEEPS ITS SOUND — a sound that continues goes on sounding, and only
 *      the sound the hand has left is faded out.
 *   d) THE GRAIN TRIM LANDS ON A WHOLE SAMPLE — a fractional sample index reads nothing at all, so
 *      the release tail and the crossfaded head would both come back as digital silence.
 *
 * THE SCRUBBER IS PURE, SO IT CAN BE CHECKED WITHOUT A SOUND: no Web Audio, no browser, no React.
 * The fixtures are dumped from the real Rust core, so they are ground truth rather than mocks.
 */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

import { BlendSlots, type BlendSlot } from "../vendor/chimera-vocal-synth/src/ui/blendSlots.ts";
import {
  CLOSURE_RMS,
  audibleSpan,
  buildScrubPlan,
  closureEntered,
  scrubPosition,
  steadyRms,
  type ScrubPlan,
} from "../vendor/chimera-vocal-synth/src/ui/scrub.ts";
import type { SustainedPhone, TargetSpec } from "../vendor/chimera-vocal-synth/src/ui/contract.ts";

/** The project's root: the fixtures live under it. */
const ROOT = dirname(dirname(fileURLToPath(import.meta.url)));

/** The words the drill ships with. */
const WORDS = ["about", "bad", "man", "right", "road", "ship", "then", "think"];

/** One hold's descriptor, as the core dumps it. */
interface HoldDescriptor {
  ipa: string;
  kind: string;
  f0: number;
  durationS: number;
  entryS: number;
  loopStartS: number;
  loopEndS: number;
  sampleRate: number;
  file: string;
}

function readJson<T>(path: string): T {
  return JSON.parse(readFileSync(path, "utf8")) as T;
}

/** Raw float32 little-endian mono PCM, as the app's own mock reads it. */
function readPcm(file: string): number[] {
  const buf = readFileSync(join(ROOT, "fixtures/audio", file));
  return Array.from(new Float32Array(buf.buffer, buf.byteOffset, buf.byteLength / 4));
}

/** The loudest sample in a stretch of audio. */
function peak(samples: number[]): number {
  let loudest = 0;
  for (const v of samples) loudest = Math.max(loudest, Math.abs(v));
  return loudest;
}

/** A level in dBFS, for a failure message that says how bad it got. */
function dbfs(rms: number): string {
  return rms > 0 ? `${(20 * Math.log10(rms)).toFixed(1)} dBFS` : "-inf dBFS";
}

function assertNeverSilent(word: string, rms: number, at: number): void {
  if (rms > CLOSURE_RMS) return;
  throw new Error(
    `THE VOICE DIED in "${word}": the quietest moment of the word is ${rms.toFixed(6)} ` +
      `(${dbfs(rms)}) at t=${at.toFixed(3)}s, which is not above the silence threshold ` +
      `${CLOSURE_RMS}. The voice must be breath entire time.`,
  );
}

/**
 * `test`, which says its own name as it runs.
 *
 * Bun's console reporter prints only the summary when every test passes, so the names are
 * announced here: `npm test` shows which property was checked, and then the pass count. The name
 * is announced only once the test has passed, so a ✓ is never printed over a failure.
 */
function testNamed(name: string, fn: () => void): void {
  test(name, () => {
    fn();
    console.log(`  ✓ ${name}`);
  });
}
/** One word: its plan, its holds, and the scrub plan built from them. */
function loadWord(word: string): {
  spec: TargetSpec;
  holds: Map<number, SustainedPhone>;
  plan: ScrubPlan;
} {
  const { spec } = readJson<{ spec: TargetSpec }>(
    join(ROOT, "fixtures/trajectory", `${word}.json`),
  );
  const descriptors = readJson<HoldDescriptor[]>(
    join(ROOT, "fixtures/trajectory", `${word}.sustain.json`),
  );
  const holds = new Map<number, SustainedPhone>();
  descriptors.forEach((descriptor, index) => {
    holds.set(index, { ...descriptor, samples: readPcm(descriptor.file) });
  });
  return { spec, holds, plan: buildScrubPlan(spec, holds) };
}

/** The holds of one word, in the order the core dumped them. */
function holdDescriptors(word: string): HoldDescriptor[] {
  return readJson<HoldDescriptor[]>(
    join(ROOT, "fixtures/trajectory", `${word}.sustain.json`),
  );
}

describe("the scrubber", () => {
  describe("THE VOICE NEVER DIES: the carrier mix is never silent anywhere in the word", () => {
    for (const word of WORDS) {
      testNamed(`${word}: the quietest moment of the whole word is still audible`, () => {
        const { spec, plan } = loadWord(word);
        const span = audibleSpan(spec);

        let quietest = Infinity;
        let quietestAt = span.t0;
        for (let t = span.t0; t <= span.t1 + 1e-9; t += 0.001) {
          const { lo, hi, mix } = scrubPosition(plan, t);
          const loGain = Math.sin((1 - mix) * (Math.PI / 2)) * (lo ? steadyRms(lo.phone) : 0);
          const hiGain = Math.sin(mix * (Math.PI / 2)) * (hi ? steadyRms(hi.phone) : 0);
          const rms = Math.sqrt(loGain * loGain + hiGain * hiGain);
          if (rms < quietest) {
            quietest = rms;
            quietestAt = t;
          }
        }

        assertNeverSilent(word, quietest, quietestAt);
        expect(quietest).toBeGreaterThan(CLOSURE_RMS);
      });
    }

    testNamed("a stop owns no carrier: its own steady part is a closure, which is silence", () => {
      for (const word of WORDS) {
        const { holds, plan } = loadWord(word);
        for (const closure of plan.closures) {
          const hold = holds.get(closure.index)!;
          expect(steadyRms(hold)).toBeLessThan(CLOSURE_RMS);
        }
        // every stop in the word is a closure, so the voice crosses it rather than dying at it
        const stops = [...holds.entries()].filter(([, hold]) => hold.kind === "stop");
        for (const [index] of stops) {
          expect(plan.closures.some((closure) => closure.index === index)).toBe(true);
          expect(plan.carriers.some((carrier) => carrier.index === index)).toBe(false);
        }
      }
    });
  });

  describe("A STOP'S RELEASE IS AN EVENT, NOT A LOOP: entering a closure reports it once", () => {
    const { plan } = loadWord("about");
    // "about" starts /ə b a ʊ t/: the /b/ is the first closure.
    const closure = plan.closures.find((c) => c.index === 1)!;

    testNamed("the closure is the word's /b/, in the word's own span", () => {
      expect(closure).toBeDefined();
      expect(closure.phone.ipa).toBe("b");
      expect(closure.t0).toBeCloseTo(0.167, 3);
      expect(closure.t1).toBeCloseTo(0.248, 3);
    });

    testNamed("arriving at the closure reports it", () => {
      const before = closure.t0 - 0.01;
      const justInside = closure.t0 + 0.005;
      expect(closureEntered(plan, before, justInside)).toBe(closure.index);
    });

    testNamed("staying inside the closure reports nothing more", () => {
      const justInside = closure.t0 + 0.005;
      const stillInside = closure.t1 - 0.005;
      expect(closureEntered(plan, justInside, stillInside)).toBe(-1);
    });

    testNamed("leaving and coming back reports it again", () => {
      const justInside = closure.t0 + 0.005;
      const wellAfter = closure.t1 + 0.01;
      expect(closureEntered(plan, wellAfter, justInside)).toBe(closure.index);
    });

    testNamed("a hand that never reaches the closure reports nothing", () => {
      const before = closure.t0 - 0.01;
      const wellAfter = closure.t1 + 0.01;
      expect(closureEntered(plan, before, wellAfter)).toBe(-1);
    });
  });

  describe("A PHONE THAT CONTINUES KEEPS ITS SOUND: a slot is keyed by the phone", () => {
    testNamed("the same phone gives the same slot back, and the sound is made once", () => {
      const slots = new BlendSlots();
      const phone = { ipa: "a", kind: "vowel" } as unknown as SustainedPhone;
      let made = 0;
      const make = (): BlendSlot => {
        made += 1;
        return {
          phone,
          source: {} as AudioBufferSourceNode,
          gain: {} as GainNode,
        };
      };

      const first = slots.acquire(phone, make);
      const second = slots.acquire(phone, make);

      expect(second).toBe(first);
      expect(made).toBe(1);
      expect(slots.size).toBe(1);
      expect(slots.all()).toEqual([first]);
    });

    testNamed("a phone the hand has left is pruned away and is not handed back", () => {
      const slots = new BlendSlots();
      const phone = { ipa: "a", kind: "vowel" } as unknown as SustainedPhone;
      let made = 0;
      const make = (): BlendSlot => {
        made += 1;
        return {
          phone,
          source: {} as AudioBufferSourceNode,
          gain: {} as GainNode,
        };
      };

      const first = slots.acquire(phone, make);
      const faded: BlendSlot[] = [];

      // the hand has left the phone: nothing is wanted any more.
      slots.prune(new Set<SustainedPhone>(), (slot) => faded.push(slot));

      expect(slots.size).toBe(0);
      expect(faded.length).toBe(1);
      expect(faded[0]).toBe(first);
      expect(slots.all()).toEqual([]);

      // and it is gone for good: the phone is not in the map any more, so asking for it again
      // makes a NEW sound rather than handing back the one the hand has left.
      const again = slots.acquire(phone, make);
      expect(again).not.toBe(first);
      expect(made).toBe(2);
    });
  });

  describe("THE GRAIN TRIM LANDS ON A WHOLE SAMPLE: the release tail is not read as silence", () => {
    /**
     * The client's own trim, from `src/ui/transport.ts` — it needs a Web Audio context to run, so
     * it is replicated here rather than imported.
     */
    function trim(descriptor: HoldDescriptor): {
      start: number;
      end: number;
      /** the end the client would use if it did not round: a fractional sample index. */
      unrounded: number | null;
    } {
      const sr = descriptor.sampleRate;
      const start = Math.round(descriptor.loopStartS * sr);
      let end = Math.round(descriptor.loopEndS * sr);
      let unrounded: number | null = null;
      if (descriptor.f0 > 0) {
        const period = sr / descriptor.f0;
        const whole = Math.floor((end - start) / period);
        if (whole >= 2) {
          unrounded = start + whole * period;
          end = start + Math.round(whole * period);
        }
      }
      return { start, end, unrounded };
    }

    const word = "about";
    const descriptors = holdDescriptors(word);
    const holds = new Map<number, SustainedPhone>();
    descriptors.forEach((descriptor, index) => {
      holds.set(index, { ...descriptor, samples: readPcm(descriptor.file) });
    });

    testNamed(`${word}: every hold's loop region ends on an exact sample index`, () => {
      for (const [index, descriptor] of descriptors.entries()) {
        const { start, end } = trim(descriptor);
        const hold = holds.get(index)!;
        expect(Number.isInteger(end)).toBe(true);
        expect(end).toBeGreaterThan(start);
        expect(end).toBeLessThanOrEqual(hold.samples.length);
      }
    });

    testNamed(`${word}: a stop's release tail after the trim is still audible`, () => {
      const stops = descriptors
        .map((descriptor, index) => ({ descriptor, index }))
        .filter(({ descriptor }) => descriptor.kind === "stop");
      expect(stops.length).toBeGreaterThan(0);

      for (const { descriptor, index } of stops) {
        const { end } = trim(descriptor);
        const hold = holds.get(index)!;

        const tail = hold.samples.slice(end);
        const releaseAt = tail.findIndex((v) => Math.abs(v) > 0.001);
        const loudest = peak(tail);

        if (releaseAt < 0 || !(loudest > 0.001)) {
          throw new Error(
            `THE RELEASE WENT SILENT in "${word}" /${descriptor.ipa}/: the tail copied after the ` +
              `trim (samples ${end}..${hold.samples.length}) has no audible release in it ` +
              `(loudest ${loudest.toFixed(6)}, ${dbfs(loudest)}).`,
          );
        }
        expect(loudest).toBeGreaterThan(0.001);
        expect(releaseAt).toBeGreaterThanOrEqual(0);

        // The release does not begin at the trim's end: the closure is still held for a moment
        // after the grain, and the burst follows it. Measured: 1999 samples (41.6 ms) for /t/
        // and 2491 samples (51.9 ms) for /b/.
        expect(releaseAt).toBeLessThan(3000);
      }
    });

    testNamed(`${word}: an un-rounded trim reads nothing at all, and the release is silenced`, () => {
      for (const [index, descriptor] of descriptors.entries()) {
        const { end, unrounded } = trim(descriptor);
        const hold = holds.get(index)!;

        // the bug this locks: a fractional index reads nothing at all
        expect(unrounded).not.toBeNull();
        expect(Number.isInteger(unrounded!)).toBe(false);
        expect(hold.samples[unrounded!]).toBeUndefined();

        // so the client copies a tail of nothing, and the release comes back as silence
        const copiedWithFraction = [];
        for (let i = unrounded!; i < hold.samples.length; i++) {
          copiedWithFraction.push(hold.samples[i] ?? 0);
        }
        expect(peak(copiedWithFraction)).toBe(0);

        // where the whole-sample trim copies the release, it comes back audible
        const copiedWithWhole = [];
        for (let i = end; i < hold.samples.length; i++) {
          copiedWithWhole.push(hold.samples[i] ?? 0);
        }
        expect(copiedWithWhole.length).toBe(hold.samples.length - end);
        expect(peak(copiedWithWhole)).toBeGreaterThan(0);
      }
    });
  });
});
