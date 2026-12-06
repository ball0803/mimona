import { usePhosphor } from "../usePhosphor.ts";
import { useStore } from "../store.ts";
import { audibleSpan } from "../scrub.ts";
import * as transport from "../transport.ts";
import { TEXT, V } from "../colors.ts";
import { beam, ipaGlyph, label, LABEL_MIN, seg } from "../render/vector.ts";
import "./drill.css";

/**
 * The phoneme timeline: the word's phones as a band of time, scaled by the plan's own `t0`/`t1`.
 *
 * The plan is the engine's ([[lat.md/specs/target-spec]]): every phone's start and end come from
 * the planner, so the band is the target's own timing and not an estimate. The phone being drilled
 * is amber; the others are dim blue — the same mapping the whole app uses (blue is the body and
 * the structure, amber is the sound).
 */
export function PhoneTimeline() {
  const ref = usePhosphor(({ ctx, w, h }) => {
    const st = useStore.getState();
    const spec = st.spec;
    if (!spec || spec.phonemes.length === 0) return;
    const phones = spec.phonemes;
    // THE BAND IS THE WORD'S OWN PHONES, ON THE SLIDER'S OWN SCALE: the scrubber spans the
    // phones, so the band spans them too, and the two agree on where the hand is.
    const span = audibleSpan(spec);
    const total = span.t1 - span.t0;
    if (!(total > 0)) return;

    const padL = 10;
    const padR = 10;
    const axisY = h - 20;
    const bandTop = axisY - 20;
    const bandH = 16;
    const x = (t: number) => padL + ((t - span.t0) / total) * (w - padL - padR);

    // the time scale: a tick every round number of milliseconds that fits
    const ms = total * 1000;
    const steps = [10, 20, 25, 50, 100, 200, 250, 500, 1000];
    const step = steps.find((s) => ms / s <= 9) ?? 1000;
    for (let t = span.t0; t <= span.t1 + 0.0005; t += step / 1000) {
      const px = x(t);
      seg(ctx, px, axisY, px, axisY + 4, V.blueDim, 1);
      // the unit sits at the end of the scale, so the last number gives way to it
      if (px < w - padR - 26) {
        label(ctx, String(Math.round(t * 1000)), px, axisY + 15, { size: LABEL_MIN, color: TEXT.secondary, align: "center", ls: 0.08 });
      }
    }
    label(ctx, "MS", w - padR, axisY + 15, { size: LABEL_MIN, color: TEXT.quiet, align: "right", ls: 0.1 });
    seg(ctx, padL, axisY, w - padR, axisY, V.blueDim, 1);

    // the phones
    // the phones the learner did not make are yellow: the learner has to see which ones, and the
    // timeline is where the word's own timing is
    const off = new Set((st.attempt?.phones ?? []).filter((m) => m.off).map((m) => m.index));
    for (let i = 0; i < phones.length; i++) {
      const p = phones[i]!;
      const isFocus = p.ipa === st.focus;
      const isOff = off.has(i);
      const colour = isOff ? V.yellow : isFocus ? V.amber : V.blueDim;
      const x0 = x(p.t0);
      const x1 = Math.max(x0 + 2, x(p.t1));
      const box = new Path2D();
      box.rect(x0, bandTop, x1 - x0, bandH);
      beam(ctx, box, colour, isFocus || isOff ? 1.5 : 1, { alpha: isFocus || isOff ? 1 : 0.8, hot: isFocus });
      if (isFocus) seg(ctx, (x0 + x1) / 2, bandTop + bandH, (x0 + x1) / 2, axisY, V.amber, 1.2, { alpha: 0.8 });
      ipaGlyph(ctx, (x0 + x1) / 2, bandTop - 6, p.ipa, 16, isOff ? V.yellow : isFocus ? V.amber : TEXT.quiet);
    }

    // the playhead: where the sound is now, in the plan's own time
    if (transport.isPlaying()) {
      const at = transport.playhead();
      if (at >= span.t0 && at <= span.t1) {
        const px = x(at);
        seg(ctx, px, bandTop - 10, px, axisY, V.amber, 1.2, { alpha: 0.9 });
      }
    }
  });
  return <canvas ref={ref} className="instrument-canvas" aria-label="The phoneme timeline of the target word" role="img" />;
}
