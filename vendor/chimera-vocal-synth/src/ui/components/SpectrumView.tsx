import { usePhosphor } from "../usePhosphor.ts";
import { useStore } from "../store.ts";
import { useModel } from "../useModel.ts";
import { TEXT, V } from "../colors.ts";
import { beam, beamPts, label, LABEL_MIN, type Pt, seg } from "../render/vector.ts";
import "../drill/drill.css";

const FMIN = 60;
const FMAX = 8000;
const RANGE = 62; // dB shown

/**
 * The spectrum: the target's transfer function with the learner's own spectrum over it.
 *
 * The transfer function is the Rust core's own answer for the target articulation
 * (`airway_transfer`), so the amber curve is the sound the learner is aiming at and not a drawing
 * of it. The blue curve is the microphone's live spectrum: a measurement of the learner's own
 * voice, and never a score.
 */
export function SpectrumView(props: { ring?: boolean }) {
  const model = useModel();
  const ref = usePhosphor(({ ctx, w, h }) => {
    const m = model.current;
    if (!m) return;
    const st = useStore.getState();
    const left = 36;
    const right = w - 14;
    const top = 22;
    const bot = h - 22;
    const fx = (f: number) => left + ((Math.log(f) - Math.log(FMIN)) / (Math.log(FMAX) - Math.log(FMIN))) * (right - left);
    const dbY = (db: number) => top + (Math.min(0, Math.max(-RANGE, db)) / -RANGE) * (bot - top);

    // the grid
    for (const f of [100, 200, 500, 1000, 2000, 5000]) {
      seg(ctx, fx(f), top, fx(f), bot, V.frame, 1);
      label(ctx, f >= 1000 ? `${f / 1000}K` : String(f), fx(f), h - 6, { size: LABEL_MIN, color: TEXT.secondary, align: "center", ls: 0.1 });
    }
    for (const db of [-20, -40]) {
      seg(ctx, left, dbY(db), right, dbY(db), V.frame, 1, { dash: [2, 4] });
      label(ctx, String(db), left - 6, dbY(db) + 3, { size: LABEL_MIN, color: TEXT.secondary, align: "right", ls: 0.05 });
    }
    seg(ctx, left, bot, right, bot, V.blueDim, 1);
    if (props.ring) {
      const p = new Path2D();
      p.rect(fx(2400), top - 6, fx(3600) - fx(2400), bot - top + 6);
      beam(ctx, p, V.white, 1, { dash: [3, 4], alpha: 0.6 });
      label(ctx, "Ring", fx(3600) + 4, top + 4, { size: LABEL_MIN, color: V.white, ls: 0.16 });
    }

    // the learner's live spectrum: the body, in blue
    const spec = st.spectrum;
    if (spec && spec.length > 1 && st.spectrumRate > 0) {
      const binOf = (f: number) => Math.min(spec.length - 1, Math.max(0, Math.round((f / st.spectrumRate) * 2 * spec.length)));
      let mx = -Infinity;
      for (let x = left; x <= right; x += 2) {
        const f = Math.exp(Math.log(FMIN) + ((x - left) / (right - left)) * (Math.log(FMAX) - Math.log(FMIN)));
        const db = spec[binOf(f)];
        if (db !== undefined) mx = Math.max(mx, db);
      }
      const pts: Pt[] = [];
      for (let x = left; x <= right; x += 2) {
        const f = Math.exp(Math.log(FMIN) + ((x - left) / (right - left)) * (Math.log(FMAX) - Math.log(FMIN)));
        const db = spec[binOf(f)];
        if (db === undefined) continue;
        pts.push([x, dbY(db - mx)]);
      }
      beamPts(ctx, pts, V.blue, 1.2, { alpha: 0.9 });
    }

    // the target's transfer function: the sound, in amber
    const artic = st.artic;
    if (artic) {
      const tf = m.transfer(artic);
      let mx = -Infinity;
      for (const d of tf.db) mx = Math.max(mx, d);
      const env: Pt[] = [];
      for (let i = 0; i < tf.freqs.length; i++) {
        const f = tf.freqs[i] ?? 0;
        if (f >= FMIN && f <= FMAX) env.push([fx(f), dbY((tf.db[i] ?? 0) - mx)]);
      }
      beamPts(ctx, env, V.amber, 1.5, { hot: true });
      tf.formants.slice(0, 3).forEach((F, i) => {
        let near = 0;
        for (let k = 0; k < tf.freqs.length; k++) {
          if (Math.abs((tf.freqs[k] ?? 0) - F) < Math.abs((tf.freqs[near] ?? 0) - F)) near = k;
        }
        const x = fx(F);
        const y = Math.max(top + 12, dbY((tf.db[near] ?? 0) - mx) - 8);
        const tri = new Path2D();
        tri.moveTo(x - 5, y - 8);
        tri.lineTo(x + 5, y - 8);
        tri.lineTo(x, y);
        tri.closePath();
        beam(ctx, tri, V.amber, 1.2);
        label(ctx, `F${i + 1}`, x, y - 12, { size: LABEL_MIN, color: V.amber, align: "center", ls: 0.1 });
      });
    }

    // the key: which curve is which
    const kx = w - 8;
    seg(ctx, kx - 62, 12, kx - 48, 12, V.amber, 1.5, { hot: true });
    label(ctx, "Target", kx, 16, { size: LABEL_MIN, color: TEXT.secondary, align: "right", ls: 0.14 });
    seg(ctx, kx - 62, 28, kx - 48, 28, V.blue, 1.2);
    label(ctx, "Live", kx, 32, { size: LABEL_MIN, color: TEXT.secondary, align: "right", ls: 0.14 });
  });
  return (
    <canvas
      ref={ref}
      className="instrument-canvas"
      aria-label="The target's spectrum with the learner's live spectrum over it"
      role="img"
    />
  );
}
