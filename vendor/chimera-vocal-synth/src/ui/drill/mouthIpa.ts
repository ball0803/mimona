import { ipaGlyph } from "../render/vector.ts";
import { V } from "../colors.ts";
import { useStore } from "../store.ts";
import { phoneAt } from "../trajectory.ts";
import * as transport from "../transport.ts";
import type { OverlayFn } from "../components/AnatomyView.tsx";

/**
 * The sound at the mouth.
 *
 * The symbol of the phone sounding now, written just in front of the lips. While the word plays
 * the symbol changes with the sound, so the learner sees which mouth shape belongs to which
 * symbol; when nothing is playing it is the phone being drilled.
 *
 * The phone comes from the plan's own timings, and the mouth comes from the engine's own frames
 * for that moment, so the symbol and the shape are the same sound.
 */
export const mouthIpa: OverlayFn = (ctx, r, m, f, a) => {
  const st = useStore.getState();
  const playing = transport.isPlaying();
  const phone = playing ? phoneAt(st.spec, transport.trackTime()) : st.focusPhone;
  if (!phone) return;
  const lips = r.handles(m, f, a).find((h) => h.id === "lips");
  if (!lips) return;
  const x = r.X(lips.pos) + r.pxPerCm * 0.75;
  const y = r.Y(lips.pos) - r.pxPerCm * 0.2;
  ipaGlyph(ctx, x, y, phone.ipa, 30, V.amber);
};
