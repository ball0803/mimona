import { useRef } from "react";
import { usePhosphor } from "../usePhosphor.ts";
import { useStore } from "../store.ts";
import { TEXT, V, mix } from "../colors.ts";
import { beam, label, LABEL_MIN, seg } from "../render/vector.ts";
import "../drill/drill.css";

const FMIN = 60;
const FMAX = 12000;
const DB_LO = -100;
const DB_HI = -30;
/** slices kept, and how often one is taken (s): about two seconds of sound */
const SLICES = 28;
const EVERY = 0.07;
/** frequency points per slice (log-spaced) */
const POINTS = 96;

/**
 * The waterfall spectrogram of the learner's own voice: the last couple of seconds as stacked
 * spectral slices, newest in front, older ones behind in fading blue.
 *
 * Blue, not amber: amber is the sound being drilled, and this is the body making it — the same
 * mapping the vowel map and the spectrum use. The slices are the learner's live spectrum, taken
 * from the microphone itself; the buffer is this screen's own, so a silent room empties it.
 */
export function Spectrogram() {
  const st = useRef<{ slices: { t: number; v: Float32Array }[]; last: number; recording: boolean }>({ slices: [], last: -Infinity, recording: false });
  const ref = usePhosphor(({ ctx, w, h, now }) => {
    const s = st.current;
    const state = useStore.getState();
    const recording = state.phase === "recording";
    const spec = state.spectrum;
    const rate = state.spectrumRate;

    // the microphone is closed: the history is not the learner's voice any more
    if (s.recording && !recording) {
      s.slices = [];
      s.last = -Infinity;
    }
    s.recording = recording;

    // slices are timestamped, so a slow or hidden tab doesn't stretch "the last two seconds"
    const t = now / 1000;
    const span = SLICES * EVERY;
    if (t - s.last > span) {
      s.slices = [];
      s.last = t - EVERY;
    }
    if (recording && spec && spec.length > 1 && rate > 0 && t - s.last >= EVERY) {
      s.last = t;
      const slice = new Float32Array(POINTS);
      const binHz = rate / (2 * spec.length);
      for (let i = 0; i < POINTS; i++) {
        const f0 = FMIN * Math.pow(FMAX / FMIN, i / POINTS);
        const f1 = FMIN * Math.pow(FMAX / FMIN, (i + 1) / POINTS);
        let db = -Infinity;
        for (let k = Math.max(1, Math.floor(f0 / binHz)); k <= Math.min(spec.length - 1, Math.ceil(f1 / binHz)); k++) {
          const v = spec[k];
          if (v !== undefined) db = Math.max(db, v);
        }
        slice[i] = Math.max(0, Math.min(1, (db - DB_LO) / (DB_HI - DB_LO)));
      }
      s.slices.push({ t, v: slice });
    }
    while (s.slices.length && t - s.slices[0].t > span) s.slices.shift();

    const left = 26;
    const right = w - 70;
    const base = h - 22;
    const depthX = Math.min(90, (right - left) * 0.18);
    const depthY = Math.min(h * 0.42, 70);
    const frontW = right - left - depthX;
    const amp = Math.max(20, h - 22 - depthY - 12);
    const n = s.slices.length;
    // back to front: fill black under each slice, then stroke it, so nearer slices hide farther ones
    for (let k = 0; k < n; k++) {
      const u = Math.min(1, (t - s.slices[k].t) / span); // 0 = now
      const age = k === n - 1 ? 0 : u * SLICES;
      const ox = left + u * depthX;
      const oy = base - u * depthY;
      const sl = s.slices[k].v;
      const p = new Path2D();
      p.moveTo(ox, oy);
      for (let i = 0; i < POINTS; i++) p.lineTo(ox + (i / (POINTS - 1)) * frontW, oy - Math.pow(sl[i], 1.4) * amp);
      const fill = new Path2D(p);
      fill.lineTo(ox + frontW, oy);
      fill.closePath();
      ctx.save();
      ctx.globalCompositeOperation = "source-over";
      ctx.fillStyle = "#000";
      ctx.fill(fill);
      ctx.restore();
      const fade = 1 - age / SLICES;
      beam(ctx, p, age === 0 ? V.blue : mix(V.blueDim, V.blue, fade), age === 0 ? 1.4 : 1, {
        alpha: age === 0 ? 1 : 0.25 + 0.6 * fade,
        hot: age === 0,
      });
    }
    // axes: frequency along the front, time going back
    seg(ctx, left, base, left + frontW, base, V.blueDim, 1);
    seg(ctx, left + frontW, base, right, base - depthY, V.blueDim, 1, { dash: [2, 4] });
    for (const [f, t2] of [
      [100, "100"],
      [1000, "1K"],
      [10000, "10K"],
    ] as const) {
      const x = left + (Math.log(f / FMIN) / Math.log(FMAX / FMIN)) * frontW;
      seg(ctx, x, base, x, base + 4, V.blueDim, 1);
      label(ctx, t2, x, base + 15, { size: LABEL_MIN, color: TEXT.secondary, align: "center", ls: 0.1 });
    }
    label(ctx, "Now", left + frontW + 6, base + 3, { size: LABEL_MIN, color: TEXT.secondary, ls: 0.14 });
    label(ctx, `${(SLICES * EVERY).toFixed(0)} s ago`, right + 4, base - depthY + 3, { size: LABEL_MIN, color: TEXT.secondary, ls: 0.14 });
    if (!n) label(ctx, "No input", left, 24, { size: LABEL_MIN, color: TEXT.quiet, ls: 0.16 });
  }, {
    // the waterfall scrolls with the clock, so it keeps drawing while it holds slices
    awake: () => st.current.slices.length > 0 || useStore.getState().phase === "recording",
  });
  return <canvas ref={ref} className="instrument-canvas" aria-label="A waterfall spectrogram of the learner's live voice" role="img" />;
}
