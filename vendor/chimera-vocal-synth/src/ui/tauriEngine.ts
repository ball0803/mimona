/**
 * The frontend's engine facade: the part of the WASM engine facade (`src/wasm/engine.ts`) the kept
 * components draw from, served by the Rust core over Tauri instead of by the WASM module.
 *
 * WHY: the shipped app carries no WASM ([[lat.md/adr/0006-tauri-engine-adapter-over-wasm]]). The
 * Rust core computes the geometry for the audio it renders, so the picture and the sound cannot
 * disagree.
 *
 * ASYNC: every Rust command answers over IPC, so every call here returns a Promise. The drawing
 * code runs in a requestAnimationFrame loop and cannot await inside it, so `VoiceModel`
 * (`src/ui/analysis.ts`) keeps the last answer of each call, refreshes it in the background when
 * the articulation moved, and hands it to the draw loop synchronously. The rule for a component is
 * therefore "await `VoiceModel.ready` before the first draw" — `useModel` does it.
 *
 * THE CONSTANTS ARE NOT HERE: the neutral articulation, the articulator keys and the calibrated
 * vowels come from the Rust core's catalogue command (`src-tauri/src/catalog.rs`, read through
 * `src/ui/catalog.ts`), so the numbers the frontend draws are the engine's own and cannot drift
 * from them. This file is the geometry and the pure maths only.
 */
import { invoke } from "@tauri-apps/api/core";
import type { BodyMix, Gesture, HumanArtic, HumanBody, HumanFrame } from "../wasm/types.ts";

/** The identity of one airway model, as the Rust core reports it (`src-tauri/src/geometry.rs`). */
export interface AirwayModelInfo {
  /** the model's id, for the commands that use it */
  model: number;
  /** the body's dimensions, as the engine built them */
  body: HumanBody;
  /** the pharynx tube's node count */
  nPh: number;
  /** the oral tube's node count */
  nOr: number;
  /** the pharynx tube's branches in the network */
  pharynxBranches: { base: number; n: number };
  /** the oral tube's branches in the network */
  oralBranches: { base: number; n: number };
  /** the network node the glottis is at */
  glottisPort: number;
}

/** The tract's area function for one articulation: the cross-sections and the lengths. */
export interface AirwayAreas {
  /** the pharynx's cross-section area per node (cm²) */
  phAreas: number[];
  /** the oral tube's cross-section area per node (cm²) */
  orAreas: number[];
  /** the pharynx's length (cm) */
  phLen: number;
  /** the oral tube's length (cm) */
  orLen: number;
}

/** The vocal-tract transfer function for one articulation, and its formant peaks. */
export interface TransferFunction {
  /** the sampled frequencies (Hz), log-spaced from 60 Hz to 8 kHz */
  freqs: number[];
  /** the radiated response at each frequency (dB) */
  db: number[];
  /** the formant peaks (Hz), at most five of them */
  formants: number[];
}

/**
 * The main thread's mirror of the worklet's airway for one body and sample rate. The Rust core
 * keeps the model and hands the same one back for the same body and rate, as the WASM engine did.
 */
export async function airwayModel(body: BodyMix, sampleRate: number): Promise<AirwayModelInfo> {
  return invoke<AirwayModelInfo>("airway_model", { body, sampleRate });
}

/** The tract frame for an articulation: the outlines the frontend draws. */
export async function airwayFrame(model: AirwayModelInfo, artic: HumanArtic): Promise<HumanFrame> {
  return invoke<HumanFrame>("airway_frame", { modelId: model.model, artic });
}

/** The tract's area function (what the worklet's airway would be given) for an articulation. */
export async function airwayAreas(model: AirwayModelInfo, artic: HumanArtic): Promise<AirwayAreas> {
  return invoke<AirwayAreas>("airway_areas", { modelId: model.model, artic });
}

/** Transfer function (dB at 360 log-spaced frequencies 60 Hz–8 kHz) and formants. */
export async function airwayTransfer(model: AirwayModelInfo, artic: HumanArtic): Promise<TransferFunction> {
  return invoke<TransferFunction>("airway_transfer", { modelId: model.model, artic });
}

/** Free a model (its id is invalid afterwards). */
export async function dropAirwayModel(model: AirwayModelInfo): Promise<void> {
  await invoke<void>("drop_airway_model", { modelId: model.model });
}

/**
 * Template ↔ body coordinates of one body (mirrors `HumanVocalTract::p` / `un_p`, for drawing and
 * dragging). Pure geometry: no engine call.
 */
export class TractMap {
  readonly scale: number;
  private readonly ph: number;
  constructor(body: HumanBody) {
    this.scale = body.scale;
    this.ph = body.pharynx;
  }
  P(x: number, y: number): { x: number; y: number } {
    const k = this.scale;
    const xx = x > 0.5 ? 0.5 + (x - 0.5) * 0.86 : x;
    const yy = y < 7 ? 7 - (7 - y) * this.ph : y;
    return { x: xx * k, y: yy * k };
  }
  unP(x: number, y: number): { x: number; y: number } {
    const k = this.scale;
    let xx = x / k, yy = y / k;
    if (xx > 0.5) xx = 0.5 + (xx - 0.5) / 0.86;
    if (yy < 7) yy = 7 - (7 - yy) / this.ph;
    return { x: xx, y: yy };
  }
}

/**
 * Smooth activation 0..1..0 with cosine ramps (for drawing the score; the engine's own blend uses
 * its Rust twin). Pure maths: no engine call.
 */
export function activation(g: Gesture, t: number): number {
  if (t <= g.t0 - g.rampIn || t >= g.t1 + g.rampOut) return 0;
  if (t < g.t0) return 0.5 - 0.5 * Math.cos((Math.PI * (t - (g.t0 - g.rampIn))) / Math.max(1e-6, g.rampIn));
  if (t > g.t1) return 0.5 + 0.5 * Math.cos((Math.PI * (t - g.t1)) / Math.max(1e-6, g.rampOut));
  return 1;
}
