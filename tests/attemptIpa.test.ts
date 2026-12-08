/**
 * The attempt's IPA, read against the plan.
 *
 * WHAT IS LOCKED HERE:
 *
 *   a) THE PLAN IS THE ANCHOR — the engine's IPA strings carry no separators, so the only way to
 *      know where one phone's symbol ends is to walk the plan's phones and take the one symbol
 *      each of them could have been written as.
 *   b) THE OFF VOWEL IS THE VOWEL THE LEARNER MADE — not the plan's, and not a guess.
 *   c) A SOUND NOT MADE IS THE MISSING MARK — the engine's own empty-set symbol, for a vowel that
 *      was not matched and for a consonant that was silent.
 *   d) AN EXTRA SOUND TAKES NO PHONE'S PLACE — it is written in parentheses, and the phones after
 *      it keep their own places.
 *   e) A STRING THAT DOES NOT FIT THE PLAN READS AS NOTHING — the panel then shows the plain text
 *      rather than highlighting symbols against the wrong phone.
 */
import { describe, expect, test } from "bun:test";

import { MISSING, tokenizeIpa } from "../vendor/chimera-vocal-synth/src/ui/drill/attemptIpa.ts";
import type { PhoneMeasure } from "../vendor/chimera-vocal-synth/src/ui/contract.ts";

/** One phone of the plan: the IPA, the kind, and whether the learner made a different vowel. */
function phone(ipa: string, kind: string, opts: { off?: string; measured?: boolean } = {}): PhoneMeasure {
  const measured = opts.measured ?? true;
  return {
    index: 0,
    ipa,
    kind,
    measured: measured ? { f1: 700, f2: 1200 } : null,
    target: { f1: 700, f2: 1200 },
    matchPercent: measured ? 90 : null,
    off: opts.off !== undefined,
    closestOther: opts.off ?? null,
    durationS: 0.2,
    t0: 0,
    t1: 0.2,
    targetDurationS: 0.2,
    durationRatio: 1,
    f0: 120,
    durationOff: false,
    stressOff: false,
  };
}

describe("the target's own IPA", () => {
  test("one symbol per phone, in the plan's order", () => {
    const phones = [phone("b", "stop"), phone("i", "vowel"), phone("t", "stop")];

    const tokens = tokenizeIpa("bit", phones, "target");

    expect(tokens).not.toBeNull();
    expect(tokens!.map((t) => t.ipa)).toEqual(["b", "i", "t"]);
    expect(tokens!.every((t) => !t.stress)).toBe(true);
  });

  test("the stress mark belongs to the phone it stands in front of", () => {
    const phones = [phone("b", "stop"), phone("i", "vowel"), phone("t", "stop")];

    const tokens = tokenizeIpa("ˈbit", phones, "target");

    expect(tokens).not.toBeNull();
    expect(tokens!.map((t) => t.stress)).toEqual([true, false, false]);
    expect(tokens![0]!.ipa).toBe("b");
  });

  test("a string that does not fit the plan reads as nothing", () => {
    const phones = [phone("b", "stop"), phone("i", "vowel")];

    expect(tokenizeIpa("bit", phones, "target")).toBeNull();
    expect(tokenizeIpa("b", phones, "target")).toBeNull();
  });
});

describe("the IPA the engine heard", () => {
  test("a vowel made as another vowel is read as that vowel", () => {
    const phones = [phone("i", "vowel", { off: "ɪ" })];

    const tokens = tokenizeIpa("ɪ", phones, "heard");

    expect(tokens).not.toBeNull();
    expect(tokens![0]!.ipa).toBe("ɪ");
    expect(tokens![0]!.missing).toBe(false);
  });

  test("a vowel that was not made is read as the missing mark", () => {
    const phones = [phone("i", "vowel", { measured: false })];

    const tokens = tokenizeIpa(MISSING, phones, "heard");

    expect(tokens).not.toBeNull();
    expect(tokens![0]!.ipa).toBe(MISSING);
    expect(tokens![0]!.missing).toBe(true);
  });

  test("a consonant that was silent is read as the missing mark", () => {
    const phones = [phone("t", "stop")];

    const tokens = tokenizeIpa(MISSING, phones, "heard");

    expect(tokens).not.toBeNull();
    expect(tokens![0]!.missing).toBe(true);
  });

  test("an extra sound takes no phone's place", () => {
    const phones = [phone("i", "vowel"), phone("t", "stop")];

    const tokens = tokenizeIpa("(æ)i" + "t", phones, "heard");

    expect(tokens).not.toBeNull();
    expect(tokens!.length).toBe(3);
    expect(tokens![0]!.extra).toBe(true);
    expect(tokens![0]!.phoneIndex).toBe(-1);
    expect(tokens![1]!.ipa).toBe("i");
    expect(tokens![1]!.phoneIndex).toBe(0);
    expect(tokens![2]!.ipa).toBe("t");
    expect(tokens![2]!.phoneIndex).toBe(1);
  });

  test("the phones after an extra keep their own places", () => {
    const phones = [phone("i", "vowel"), phone("t", "stop")];

    const tokens = tokenizeIpa("i(æ)t", phones, "heard");

    expect(tokens).not.toBeNull();
    expect(tokens![0]!.phoneIndex).toBe(0);
    expect(tokens![1]!.extra).toBe(true);
    expect(tokens![2]!.phoneIndex).toBe(1);
  });

  test("a string with more phones than the plan reads as nothing", () => {
    const phones = [phone("i", "vowel")];

    expect(tokenizeIpa("it", phones, "heard")).toBeNull();
  });
});
