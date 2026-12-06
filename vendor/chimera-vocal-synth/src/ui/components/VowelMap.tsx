import { usePhosphor } from "../usePhosphor.ts";
import { useStore } from "../store.ts";
import { useModel } from "../useModel.ts";
import { blendLog, type BodyMix } from "../body.ts";
import { TEXT, V } from "../colors.ts";
import { beamPts, handle, ipaGlyph, label, LABEL_MIN, type Pt } from "../render/vector.ts";
import "../drill/drill.css";

/**
 * The vowel space: the reference vowels of the catalogue, the target vowel in amber, and the
 * learner's own live reading as a moving marker in blue.
 *
 * THE MAPPING: blue is the body and the structure, amber is the sound — so the target the learner
 * is aiming at is amber, and the learner's mouth as it is right now is blue.
 *
 * THE MARKER IS NOT A SCORE: it is the formant pair the microphone's spectrum gives at this
 * instant, an FFT peak pick ([[lat.md/specs/scoring-spec]] measures the formants by LPC against
 * the native band). It is labelled as the live reading it is, and there is nothing to drag: the
 * drill's articulation is the plan's, not the learner's.
 */
export function VowelMap() {
  const model = useModel();
  const ref = usePhosphor(({ ctx, w, h }) => {
    const m = model.current;
    if (!m) return;
    const st = useStore.getState();
    const range = () => {
      const b: BodyMix = st.bodyMix;
      const at = (male: number, female: number, child: number) => blendLog(b, { male, female, child });
      return { f1: [at(230, 280, 300), at(950, 1150, 1250)], f2: [at(700, 800, 900), at(2700, 3200, 3500)] };
    };
    const toXY = (F1: number, F2: number) => {
      const r = range();
      const pad = 10;
      const x = pad + ((Math.log(r.f2[1]) - Math.log(F2)) / (Math.log(r.f2[1]) - Math.log(r.f2[0]))) * (w - 2 * pad);
      const y = pad + ((Math.log(F1) - Math.log(r.f1[0])) / (Math.log(r.f1[1]) - Math.log(r.f1[0]))) * (h - 2 * pad);
      return { x, y };
    };

    // the vowel trapezoid guide, like a border on a map
    const corners = [toXY(300, 2500), toXY(320, 850), toXY(720, 1050), toXY(780, 1650)];
    beamPts(ctx, corners.map((p) => [p.x, p.y] as Pt), V.blueDim, 1, { close: true, alpha: 0.9 });

    // the reference vowels of the catalogue, as this body produces them
    for (const v of m.vowels) {
      const p = toXY(v.F1, v.F2);
      ipaGlyph(ctx, p.x, p.y + 5, v.ipa, 15, TEXT.secondary);
    }

    // the target vowel, in amber
    const phone = st.focusPhone;
    const formants = phone?.targets.formantsHz ?? [];
    if (phone && formants.length >= 2) {
      const p = toXY(formants[0] ?? 0, formants[1] ?? 0);
      handle(ctx, p.x, p.y, V.amber, 8);
      ipaGlyph(ctx, p.x + 18, p.y - 10, phone.ipa, 18, V.amber);
    }

    // the learner's live reading, in blue
    const learner = st.learner;
    if (learner) {
      const p = toXY(learner.F1, learner.F2);
      handle(ctx, p.x, p.y, V.blue, 8);
      label(ctx, "Live", p.x + 16, p.y - 6, { size: LABEL_MIN, color: V.blue, ls: 0.16 });
      label(ctx, `${Math.round(learner.F1)}/${Math.round(learner.F2)} hz`, p.x + 16, p.y + 8, {
        size: LABEL_MIN,
        color: TEXT.label,
        ls: 0.06,
      });
    }

    label(ctx, "F2", w - 6, h - 5, { size: LABEL_MIN, color: TEXT.secondary, align: "right", ls: 0.1 });
    label(ctx, "F1", 4, h - 5, { size: LABEL_MIN, color: TEXT.secondary, ls: 0.1 });
  });
  return (
    <canvas
      ref={ref}
      className="vowel-map"
      aria-label="The vowel space: the reference vowels, the target vowel in amber, and the learner's live reading in blue"
      role="img"
    />
  );
}
