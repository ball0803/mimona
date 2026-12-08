/**
 * The frame gate: whether a frame drawn now can show anything new.
 *
 * WHAT IS LOCKED HERE:
 *
 *   a) ACTIVITY IS WORTH A FRAME — an input or a store change wakes every loop that stopped, and
 *      a frame drawn inside that window is worth drawing.
 *   b) REST IS NOT — once the window has passed, a frame is not worth drawing, which is what lets
 *      every canvas stop asking for frames at all.
 *   c) A LOOP THAT STOPPED IS CALLED AGAIN — and only until it unsubscribes.
 */
import { describe, expect, test } from "bun:test";

import { activity, isActive, onWake } from "../vendor/chimera-vocal-synth/src/ui/frameGate.ts";

describe("the frame gate", () => {
  test("a frame drawn just after activity is worth drawing", () => {
    activity();
    expect(isActive(performance.now())).toBe(true);
  });

  test("a frame drawn long after activity is not", () => {
    activity();
    expect(isActive(performance.now() + 1000)).toBe(false);
  });

  test("a stopped loop is woken by activity, and not once it has unsubscribed", () => {
    let woke = 0;
    const off = onWake(() => {
      woke++;
    });
    activity();
    expect(woke).toBe(1);
    off();
    activity();
    expect(woke).toBe(1);
  });
});
