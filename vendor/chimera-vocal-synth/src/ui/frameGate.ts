import { useStore } from "./store.ts";
import { isPlaying } from "./transport.ts";

/**
 * One place that knows whether a frame drawn now can show anything new.
 *
 * WHY: every canvas on the drill ran its own `requestAnimationFrame` loop and repainted on every
 * frame whatever the app was doing. Measured on the drill at rest: about 400 ms of main-thread
 * time every second — 41% of one core — repainting pictures that had not changed. A loop now asks
 * here whether a frame is worth drawing, and stops asking for frames at all once nothing can
 * have changed.
 */

/** How long after the last activity a frame is still worth drawing, in ms. */
const IDLE_MS = 250;

/** How often a view that animates while nothing happens still draws, in ms. */
export const IDLE_FRAME_MS = 100;

let last = performance.now();
let installed = false;
const wakes = new Set<() => void>();

function mark(): void {
  last = performance.now();
  for (const wake of wakes) wake();
}

function install(): void {
  if (installed || typeof window === "undefined") return;
  installed = true;
  const opts = { passive: true } as const;
  for (const name of ["pointermove", "pointerdown", "keydown", "wheel", "touchstart", "resize", "focus"]) {
    window.addEventListener(name, mark, opts);
  }
  document.addEventListener("visibilitychange", mark);
  // Every asynchronous answer lands in the store — an engine reply, a live microphone sample — and
  // changes the screen without the learner touching anything.
  useStore.subscribe(mark);
}

/** Something a canvas may be drawing has changed. */
export function activity(): void {
  install();
  mark();
}

/** Called on every loop that has stopped, so it can draw again. */
export function onWake(wake: () => void): () => void {
  install();
  wakes.add(wake);
  return () => {
    wakes.delete(wake);
  };
}

/** Whether a frame drawn at `now` can show anything new. */
export function isActive(now: number): boolean {
  return now - last < IDLE_MS || isPlaying();
}
