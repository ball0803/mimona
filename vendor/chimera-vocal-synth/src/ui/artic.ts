/**
 * Articulation geometry: the pure maths of an articulator position.
 *
 * The engine's `rest_tip` is pure geometry in the Rust core
 * (`crates/chimera/src/anatomy/human.rs`), and the frontend needs it to place the tongue tip when
 * the articulation is the neutral one — a tip that hangs in the air does not read as a resting
 * mouth. The maths is ported here, the same numbers, so the picture and the model agree.
 *
 * WHY NOT CALL IT: the WASM facade served it from the engine, but the shipped app carries no WASM
 * ([[lat.md/adr/0006-tauri-engine-adapter-over-wasm]]). The Rust core serves the catalogue and the
 * geometry over IPC; a two-line pure function does not need a round trip.
 */
import type { ArticKey, HumanArtic } from "../wasm/types.ts";

/** The neutral tongue-body position, in template centimetres (`anatomy::human::NEUTRAL`). */
const NEUTRAL_TB_X = 2.9;
const NEUTRAL_TB_Y = 6.85;

/**
 * The resting tongue-tip position (template coordinates) for a given jaw and tongue body: behind
 * the lower incisors, carried by the jaw and dragged by the tongue body.
 *
 * A port of `chimera::anatomy::human::rest_tip`: the tip hangs from a pivot below the jaw and is
 * rotated by the jaw's opening, then dragged by the tongue body.
 */
export function restTip(jaw: number, tbX: number, tbY: number): { x: number; y: number } {
  const cx = -2.5;
  const cy = 10.5;
  const px = 6.45;
  const py = 7.35;
  const ang = -jaw / 9.84;
  const dx = px - cx;
  const dy = py - cy;
  const x = cx + dx * Math.cos(ang) - dy * Math.sin(ang);
  const y = cy + dx * Math.sin(ang) + dy * Math.cos(ang);
  return {
    x: x + 0.3 * (tbX - NEUTRAL_TB_X),
    y: y + 0.35 * (tbY - NEUTRAL_TB_Y),
  };
}

/** The neutral articulation with the tongue tip at rest: what an idle mouth looks like. */
export function neutralWithRestingTip(neutral: HumanArtic): HumanArtic {
  const tip = restTip(neutral.jaw, neutral.tbX, neutral.tbY);
  return { ...neutral, ttX: tip.x, ttY: tip.y };
}

/**
 * An articulation with a patch applied: the base articulation, with the patch's coordinates over it.
 * The patch is the engine's own `ArticPatch` — a partial articulation — so only the articulators
 * the patch moves change.
 */
export function patchArtic(base: HumanArtic, patch: Partial<HumanArtic>): HumanArtic {
  return { ...base, ...patch };
}

/** The articulators a patch moves, in the engine's canonical order. */
export function movedArticulators(patch: Partial<HumanArtic>, keys: readonly ArticKey[]): ArticKey[] {
  return keys.filter((k) => patch[k] !== undefined);
}
