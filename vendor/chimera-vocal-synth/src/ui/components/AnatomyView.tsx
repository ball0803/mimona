import { useEffect, useRef } from "react";
import { AnatomyRenderer, type Crop, type FaceView, type HandleId, type Slot, type ViewFlags } from "../render/anatomy.ts";
import { Glow } from "../render/vector.ts";
import { useStore, type DrillView } from "../store.ts";
import { useModel } from "../useModel.ts";
import { cssScale } from "../useCanvas.ts";
import { V } from "../colors.ts";
import { prepareTrack, type PreparedTrack } from "../trajectory.ts";
import * as transport from "../transport.ts";
import { IDLE_FRAME_MS, activity, isActive, onWake } from "../frameGate.ts";
import type { VoiceModel } from "../analysis.ts";
import type { HumanArtic, HumanFrame } from "../../wasm/types.ts";
import type { TelemetryMessage } from "../../worklet/protocol.ts";

/** What the four readouts under the chin show; a mode can pass its own. */
export type SlotsFn = (m: VoiceModel, a: HumanArtic, f: HumanFrame, formants: number[], tele: TelemetryMessage | null) => Slot[];
/** The small lines under the formants; a mode can pass its own. */
export type InfoFn = (m: VoiceModel, f: HumanFrame, tele: TelemetryMessage | null) => string[];

/** drawn over the face each frame, before the glow (Sing and Speak write the words at the mouth) */
export type OverlayFn = (ctx: CanvasRenderingContext2D, r: FaceView, m: VoiceModel, f: HumanFrame, a: HumanArtic, size: { w: number; h: number; dt: number }) => void;

/**
 * The head and the vocal tract, drawn from the engine's geometry.
 *
 * WHAT CHANGED WITH THE DRILL: the voice is gone. There is no live telemetry any more and nothing
 * to drag — the articulation on screen is the plan's, the one the learner is asked to make — so the
 * drawing is the anatomy of a fixed articulation: the outlines, the airway's cross-sections, the
 * calipers and the four slots under the chin.
 */
/** the tract's length and mouth opening; the voice's pitch and lungs are gone with the voice */
export const tractInfo: InfoFn = (_m, f) => [`Tract ${f.length.toFixed(1)} cm`, `Mouth ${f.lipArea.toFixed(1)} cm²`];

/** the calibrated vowel nearest to (F1, F2), same metric as the vowel map */
export function nearestVowel(m: VoiceModel, F1: number, F2: number): string {
  let best = "";
  let bd = Infinity;
  for (const v of m.vowels) {
    const d = Math.hypot(Math.log(F1 / v.F1) * 2.2, Math.log(F2 / v.F2));
    if (d < bd) {
      bd = d;
      best = v.ipa;
    }
  }
  return best;
}

/** the tongue as its nearest vowel, then jaw, lips and soft palate */
export const articulatorSlots: SlotsFn = (m, a, f, formants) => [
  formants.length >= 2
    ? { label: "Tongue", value: nearestVowel(m, formants[0], formants[1]), color: V.green, ipa: true }
    : { label: "Tongue", value: "-", color: V.green },
  { label: "Jaw", value: a.jaw.toFixed(1), unit: "cm", color: V.red },
  { label: "Lips", value: a.lipAp.toFixed(1), unit: "cm", color: V.pink },
  f.velumPort > 0.02 ? { label: "Soft palate", value: f.velumPort.toFixed(2), unit: "cm²", color: V.white } : { label: "Soft palate", value: "Shut", color: V.white },
];

/**
 * The drawing's own options, per structure.
 *
 * The mouth view leaves the airway's cross-section lines out: they are the tube, and a screen that
 * asks a learner to move their mouth shows the mouth. The calipers stay — they mark where the
 * constriction is, which is the thing the learner is being asked for.
 *
 * The readings on top of the anatomy are the learner's: the store holds them, so the settings row
 * can turn them on and off and the drawing follows.
 */
function viewFlags(structure: ViewFlags["structure"], view: DrillView): ViewFlags {
  return {
    pressure: view.pressure,
    particles: view.airflow,
    grid: view.grid,
    calipers: view.measurements,
    structure,
  };
}

export function AnatomyView(props: { slots?: SlotsFn; info?: InfoFn; showFormants?: boolean; overlay?: OverlayFn; structure?: ViewFlags["structure"]; crop?: Crop | null }) {
  const overlayRef = useRef<OverlayFn | undefined>(props.overlay);
  overlayRef.current = props.overlay;
  const formantsRef = useRef(props.showFormants ?? true);
  formantsRef.current = props.showFormants ?? true;
  const slotsRef = useRef<SlotsFn>(props.slots ?? articulatorSlots);
  slotsRef.current = props.slots ?? articulatorSlots;
  const infoRef = useRef<InfoFn>(props.info ?? tractInfo);
  infoRef.current = props.info ?? tractInfo;
  const structureRef = useRef<ViewFlags["structure"]>(props.structure ?? "full");
  structureRef.current = props.structure ?? "full";
  const cropRef = useRef<Crop | null>(props.crop ?? null);
  cropRef.current = props.crop ?? null;
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const wrapRef = useRef<HTMLDivElement>(null);
  const model = useModel();
  const rendererRef = useRef<AnatomyRenderer | null>(null);
  // this component re-rendered, so what it draws may have changed even if the store did not
  useEffect(() => {
    activity();
  });

  useEffect(() => {
    const canvas = canvasRef.current!;
    const ctx = canvas.getContext("2d")!;
    const wrap = wrapRef.current!;
    const r = new AnatomyRenderer();
    const glow = new Glow();
    rendererRef.current = r;
    r.setCrop(cropRef.current);
    let w = 0;
    let h = 0;
    let dpr = 1;
    let dirty = true;
    let shown = true;
    let nextIdleAt = 0;
    const fit = () => {
      const b = wrap.getBoundingClientRect();
      dpr = Math.min(2, window.devicePixelRatio || 1);
      w = b.width;
      h = b.height;
      canvas.width = Math.max(1, Math.round(w * dpr));
      canvas.height = Math.max(1, Math.round(h * dpr));
      r.resize(w, h);
      dirty = true;
    };
    const ro = new ResizeObserver(fit);
    ro.observe(wrap);
    let raf = 0;
    let last = performance.now();
    let fTick = 0;
    let formants: number[] = [];
    // the track, prepared for drawing: the frames and the telemetry, made ready once
    let track: PreparedTrack | null = null;
    let trackFrom: { traj: unknown; model: VoiceModel | null } = { traj: null, model: null };
    const loop = (now: number) => {
      raf = 0;
      // THE FACE STILL BLINKS AT REST, so a still screen keeps a slow frame rate rather than stopping
      if (!dirty && !isActive(now)) {
        if (now < nextIdleAt) {
          raf = requestAnimationFrame(loop);
          return;
        }
        nextIdleAt = now + IDLE_FRAME_MS;
      }
      const dt = Math.min(0.05, (now - last) / 1000);
      const elapsed = Math.min(0.5, (now - last) / 1000);
      last = now;
      if (Math.min(2, window.devicePixelRatio || 1) !== dpr) fit();
      const st = useStore.getState();
      const m = model.current;
      // the track is prepared when the word or the model changes, not every frame
      if (trackFrom.traj !== st.trajectory || trackFrom.model !== m) {
        track = st.trajectory && m ? prepareTrack(st.trajectory, m) : null;
        trackFrom = { traj: st.trajectory, model: m };
      }
      // the mouth is the track's: the frame the engine produced for the sound being made. While
      // the word plays that is the frame for this moment; when it is still, it is the frame of
      // the phone being drilled — the engine's own shape for that sound, with its pressure and
      // its airflow, not a pose looked up over the bridge
      const playing = transport.isPlaying();
      const focus = st.focusPhone;
      const at = playing ? transport.trackTime() : focus ? (focus.t0 + focus.t1) / 2 : 0;
      const live = track ? track.at(at) : null;
      const a = live ? live.artic : st.artic;
      if (m && a && w > 0 && h > 0) {
        const f = live ? live.frame : m.frame(a);
        const tele = live ? live.tele : null;
        if (!playing && (++fTick % 4 === 0 || formants.length === 0)) formants = m.transfer(a).formants;
        const info = infoRef.current(m, f, tele);
        r.face.update(tele, elapsed);
        ctx.setTransform(1, 0, 0, 1, 0, 0);
        ctx.globalCompositeOperation = "source-over";
        ctx.fillStyle = "#000";
        ctx.fillRect(0, 0, canvas.width, canvas.height);
        cssScale(ctx, w, h);
        r.draw(ctx, m, f, a, tele, viewFlags(structureRef.current, st.view), {
          hover: null,
          drag: null,
          dt,
          formants: formantsRef.current ? formants : [],
          slots: slotsRef.current(m, a, f, formants, tele),
          info: info.map((s) => s.toUpperCase()),
        });
        overlayRef.current?.(ctx, r, m, f, a, { w, h, dt });
        glow.apply(canvas, ctx, dpr);
      }
      dirty = false;
      if (shown) raf = requestAnimationFrame(loop);
    };
    const wake = () => {
      dirty = true;
      if (!raf) raf = requestAnimationFrame(loop);
    };
    // a head scrolled out of view is not drawn at all, and draws as soon as it is back
    const io = new IntersectionObserver((entries) => {
      shown = entries[entries.length - 1].isIntersecting;
      if (shown) wake();
    });
    io.observe(canvas);
    const off = onWake(wake);
    raf = requestAnimationFrame(loop);
    return () => {
      cancelAnimationFrame(raf);
      off();
      io.disconnect();
      ro.disconnect();
    };
  }, [model]);

  useEffect(() => {
    rendererRef.current?.setCrop(cropRef.current);
  }, [props.crop]);

  return (
    <div ref={wrapRef} className="anatomy">
      <canvas ref={canvasRef} aria-label="Vocal tract cross-section for the target articulation" role="img" />
    </div>
  );
}
