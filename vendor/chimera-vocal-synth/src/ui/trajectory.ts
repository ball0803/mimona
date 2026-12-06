/**
 * The word's track, prepared for drawing.
 *
 * WHAT THE CORE SENDS: the frames are the geometry of the articulations that were sounding, and
 * the telemetry that came with them. Both are plain JSON: the geometry as the draw code already
 * reads it, the telemetry as the numbers the renderer's pressure and airflow overlays want.
 *
 * WHAT IS PREPARED HERE, ONCE: the telemetry's arrays become typed arrays (the renderer reads
 * them a hundred times a frame), and the articulator coordinates become the articulation object
 * the draw code takes. Doing it when the track arrives rather than every frame is the difference
 * between a smooth mouth and a stuttering one.
 */
import type { HumanArtic, HumanFrame } from "../wasm/types.ts";
import type { TelemetryMessage } from "../worklet/protocol.ts";
import type { PhonemeTarget, TargetSpec, TrackTelemetry, Trajectory } from "./contract.ts";
import type { VoiceModel } from "./analysis.ts";

/**
 * The phone sounding at a moment, from the plan's own timings.
 *
 * The plan's `t0` and `t1` are the planner's, so this is the engine's own answer to "which phone
 * is this" — not a guess from the durations.
 */
export function phoneAt(spec: TargetSpec | null, t: number): PhonemeTarget | null {
  if (!spec) return null;
  return spec.phonemes.find((p) => t >= p.t0 && t < p.t1) ?? null;
}

/** One moment of the track, ready to draw. */
export interface PreparedFrame {
  /** the time (s) from the start of the track */
  t: number;
  /** the articulators, as the draw code takes them */
  artic: HumanArtic;
  /** the vocal-tract geometry */
  frame: HumanFrame;
  /** the telemetry, in the shape the renderer reads */
  tele: TelemetryMessage;
}

/** A track, ready to draw: the frames, and the lookup for a moment in it. */
export interface PreparedTrack {
  /** how many frames a second the track is sampled at */
  rate: number;
  /** how long the track is (s) */
  duration: number;
  /** the frames, in time order */
  frames: PreparedFrame[];
  /**
   * The frame for a moment: the nearest one.
   *
   * The frames are geometry, and each articulation's outline has its own number of points, so two
   * frames cannot be blended into one. The nearest frame is the honest answer.
   */
  at(t: number): PreparedFrame | null;
}

/**
 * The track, prepared for the model that will draw it.
 *
 * The model is what turns the articulator coordinates into an articulation and knows the tract's
 * node counts, so the telemetry can be the shape the renderer reads.
 */
export function prepareTrack(trajectory: Trajectory, model: VoiceModel): PreparedTrack {
  const frames = trajectory.frames.map((f) => ({
    t: f.t,
    artic: model.articFromArray(f.artic),
    frame: f.frame,
    tele: toTelemetry(f.tele, model),
  }));
  const last = frames[frames.length - 1];
  return {
    rate: trajectory.rate,
    duration: last ? last.t : 0,
    frames,
    at(t: number): PreparedFrame | null {
      if (!frames.length) return null;
      let lo = 0;
      let hi = frames.length - 1;
      while (lo < hi) {
        const mid = (lo + hi) >> 1;
        if (frames[mid]!.t < t) lo = mid + 1;
        else hi = mid;
      }
      const after = frames[lo]!;
      const before = frames[Math.max(0, lo - 1)]!;
      return Math.abs(before.t - t) <= Math.abs(after.t - t) ? before : after;
    },
  };
}

/** The telemetry as the renderer reads it: typed arrays, and the model's own node counts. */
function toTelemetry(t: TrackTelemetry, model: VoiceModel): TelemetryMessage {
  return {
    type: "telemetry",
    t: {
      artic: Float32Array.from(t.artic),
      phAreas: Float32Array.from(t.phAreas),
      orAreas: Float32Array.from(t.orAreas),
      phLen: t.phLen,
      orLen: t.orLen,
      pressureRms: Float32Array.from(t.pressureRms),
      flow: Float32Array.from(t.flow),
      velumPort: t.velumPort,
      glottalArea: Float32Array.from(t.glottalArea),
      glottalFlow: Float32Array.from(t.glottalFlow),
      f0: t.f0,
      voicing: t.voicing,
      pLung: t.pLung,
      outRms: t.outRms,
      noiseLevel: t.noiseLevel,
      noiseNode: t.noiseNode,
      gate: t.gate,
      clock: t.clock,
      active: t.active,
    },
    load: 0,
    body: model.body,
    nPh: model.nPh,
    nOr: model.nOr,
    beatStep: -1,
  };
}
