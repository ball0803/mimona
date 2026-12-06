import { usePhosphor } from "../usePhosphor.ts";
import { useStore } from "../store.ts";
import { TEXT, V, heat } from "../colors.ts";
import { label, LABEL_MIN, seg } from "../render/vector.ts";
import "./drill.css";

/**
 * The level meter: the learner's own level over the room's noise floor.
 *
 * The floor is measured by the microphone itself over the first moments of the capture
 * (`src/ui/mic.ts`), so the marker is the level below which there is no speech: a level that sits
 * on it says nothing about the voice, and the panel says so in words.
 */
export function LevelMeter() {
  const ref = usePhosphor(({ ctx, w, h }) => {
    const st = useStore.getState();
    const level = Math.min(1, Math.max(0, st.level));
    const floor = Math.min(1, Math.max(0, st.noiseFloor));
    const padL = 6;
    const padR = 6;
    const barY = h - 16;
    const x = (v: number) => padL + v * (w - padL - padR);

    label(ctx, "Input level", padL, 11, { size: LABEL_MIN, color: TEXT.quiet, ls: 0.12 });
    label(ctx, `${Math.round(level * 100)}%`, w - padR, 11, { size: LABEL_MIN, color: TEXT.secondary, align: "right", ls: 0.06 });

    // the track
    seg(ctx, padL, barY, w - padR, barY, V.frame, 1);
    // the level: sound is amber
    const lx = x(level);
    if (lx > padL) seg(ctx, padL, barY, lx, barY, heat(level), 3, { hot: true });
    // the floor: structure is blue
    const fx = x(floor);
    seg(ctx, fx, barY - 7, fx, barY + 6, V.blue, 1.2);
    // the floor is only named once the microphone has measured one
    if (floor > 0.005) {
      label(ctx, "Floor", Math.min(w - 18, Math.max(18, fx)), h - 3, { size: LABEL_MIN, color: TEXT.quiet, align: "center", ls: 0.1 });
    }
  });
  return <canvas ref={ref} className="instrument-canvas" aria-label="The microphone level over the room's noise floor" role="img" />;
}
