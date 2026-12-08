import { useEffect, useMemo, useState, type KeyboardEvent, type PointerEvent } from "react";
import { usePhosphor } from "../usePhosphor.ts";
import { useStore } from "../store.ts";
import { audibleSpan } from "../scrub.ts";
import { emphasise, emphasisCurve, emphasisScale, stressLabel } from "../emphasis.ts";
import * as transport from "../transport.ts";
import { TEXT, V } from "../colors.ts";
import { beam, beamPts, ipaGlyph, label, LABEL_MIN, seg } from "../render/vector.ts";
import { MISSING } from "./attemptIpa.ts";
import { learnerGraph } from "./learnerRibbon.ts";
import "./drill.css";

/**
 * The word ribbon: the word as one strip that is scrubbed, sounded and read at the same time.
 *
 * ONE COMPONENT, THREE THINGS. It replaces the slider and the phone timeline that used to be two
 * separate pieces: the hand scrubs on it, the sound plays under the hand, and the same strip shows
 * what the word is doing.
 *
 * ONE LINE, DASHED AT THE PHONES. The line is the engine's own output level over the word, so its
 * height is how strong the sound is at that moment, and the dashed lines are the phone boundaries:
 * the width between two of them is how long that phone lasts, and the part of the line between
 * them is that phone's emphasis. A stressed syllable is the tall part of the line, a weak schwa is
 * a low hump, and a stop's closure is a dip to the floor. The phone that carries the word's weight
 * is underlined, because a phone can be loud without carrying the stress.
 *
 * THE EMPHASIS IS MEASURED, NOT DRAWN. It comes from the same render the learner is about to hear,
 * so the shape on the screen is the shape in the sound.
 *
 * THE LEARNER'S OWN VOICE OVER IT. Once the learner has spoken the word, their own line is drawn
 * over the model's — in white, and scaled against their own loudest moment, so the two are a
 * comparison of shape and not of loudness. Under it, each column says which sound the learner
 * actually made, and how long they held it against the model's own length. The two columns are the
 * same columns: the engine lined the capture up with the plan, so the learner's sounds have a
 * place in the model's word.
 *
 * THE HAND IS THE CLOCK. Dragging plays the word from where the finger is, and letting go lets the
 * word play on. The arrow keys walk the phone boundaries, so the strip is usable without a mouse.
 */

const PAD_L = 12;
const PAD_R = 12;
const GRAPH_TOP = 10;
const GRAPH_H = 52;
const GRAPH_BASE = GRAPH_TOP + GRAPH_H;
const GLYPH_Y = GRAPH_BASE + 18;
const STRESS_Y = GLYPH_Y + 4;
const LEARN_GLYPH_Y = GLYPH_Y + 20;
const LEARN_TARGET_BAR_Y = LEARN_GLYPH_Y + 12;
const LEARN_BAR_Y = LEARN_TARGET_BAR_Y + 7;
const AXIS_Y = LEARN_BAR_Y + 12;
const CANVAS_H = AXIS_Y + 20;

export function WordRibbon() {
  const spec = useStore((s) => s.spec);
  const focus = useStore((s) => s.focus);
  const focusPhone = useStore((s) => s.focusPhone);
  const attempt = useStore((s) => s.attempt);
  const scrubTo = useStore((s) => s.scrubTo);
  const scrubRelease = useStore((s) => s.scrubRelease);

  /** Where the hand is, in milliseconds; null when it is not on the ribbon. */
  const [dragging, setDragging] = useState<number | null>(null);
  /** Where the sound is, in milliseconds. */
  const [heard, setHeard] = useState(0);
  /** Whether the sound is playing now. */
  const [playing, setPlaying] = useState(false);

  const mine = useMemo(() => learnerGraph(attempt?.measurement ?? null, spec), [attempt?.measurement, spec]);

  useEffect(
    () =>
      transport.onTick(() => {
        const isPlaying = transport.isPlaying();
        setPlaying((s) => (s === isPlaying ? s : isPlaying));
        const at = Math.round(transport.trackTime() * 1000);
        setHeard((s) => (s === at ? s : at));
      }),
    [],
  );

  const ref = usePhosphor(({ ctx, w }) => {
    const st = useStore.getState();
    const plan = st.spec;
    if (!plan) return;
    const wordSpan = audibleSpan(plan);
    const total = wordSpan.t1 - wordSpan.t0;
    if (!(total > 0)) return;

    const x = (t: number) => PAD_L + ((t - wordSpan.t0) / total) * (w - PAD_L - PAD_R);
    /** the strip's own scale: how many pixels a second of the word is worth */
    const pxPerSec = (w - PAD_L - PAD_R) / total;

    const frames = st.trajectory?.frames ?? null;
    const measured = emphasise(plan, frames);
    const scale = emphasisScale(measured);
    const curve = emphasisCurve(frames, wordSpan.t0, wordSpan.t1);

    // THE PHONE BOUNDARIES: dashed, so the curve can be read a phone at a time. The width between
    // two of them is how long that phone lasts.
    const off = new Set((st.attempt?.phones ?? []).filter((m) => m.off).map((m) => m.index));
    for (const p of measured) {
      const px = x(p.t0);
      seg(ctx, px, GRAPH_TOP, px, GRAPH_BASE, V.blueDim, 1, { dash: [3, 4], alpha: 0.75 });
    }
    seg(ctx, x(wordSpan.t1), GRAPH_TOP, x(wordSpan.t1), GRAPH_BASE, V.blueDim, 1, { dash: [3, 4], alpha: 0.75 });

    // THE EMPHASIS: one line, the engine's own output level over the word.
    const levelPts: Array<[number, number]> = curve.map((s) => [x(s.t), GRAPH_BASE - (s.level / scale) * GRAPH_H]);
    if (levelPts.length > 1) beamPts(ctx, levelPts, V.amber, 1.6, { alpha: 0.95, hot: true });

    // THE LEARNER'S OWN LINE: their voice over the model's, in the model's own columns. Each line
    // is scaled against its own loudest moment, so the picture is where the stress went rather
    // than how loud each of them was.
    if (mine) {
      const myPts: Array<[number, number]> = mine.curve.map((s) => [x(s.t), GRAPH_BASE - (s.level / mine.scale) * GRAPH_H]);
      if (myPts.length > 1) beamPts(ctx, myPts, V.white, 1.3, { alpha: 0.95 });

      // THE LEARNER'S OWN SOUNDS: what was really said in each column. A sound that was not made
      // is the engine's own empty-set mark, and a vowel made as another vowel is that vowel.
      for (const p of mine.phones) {
        const mid = (x(p.tt0) + x(p.tt1)) / 2;
        const colour = p.missing || p.off ? V.yellow : V.white;
        ipaGlyph(ctx, mid, LEARN_GLYPH_Y, p.missing ? MISSING : p.ipa, 15, colour);
      }

      // THE LENGTHS: the model's own plan for that sound, and the length the learner actually
      // held, on the same seconds-per-pixel, so a longer bar is a sound they dragged out.
      for (const p of mine.phones) {
        const from = x(p.tt0);
        if (p.targetDurationS !== null) {
          const to = from + p.targetDurationS * pxPerSec;
          seg(ctx, from, LEARN_TARGET_BAR_Y, to, LEARN_TARGET_BAR_Y, V.blueDim, 1.5, { alpha: 0.9 });
        }
        if (p.durationS !== null) {
          const to = Math.min(w - PAD_R, from + p.durationS * pxPerSec);
          seg(ctx, from, LEARN_BAR_Y, to, LEARN_BAR_Y, p.durationOff ? V.yellow : V.white, 2, { alpha: 0.95 });
        }
      }

      // A SOUND THE LEARNER ADDED: a tick where it fell, in the colour of a sound that was not
      // asked for.
      for (const e of mine.extras) {
        const px = x(e.tt0);
        seg(ctx, px, LEARN_GLYPH_Y - 9, px, LEARN_GLYPH_Y + 5, V.yellow, 1.4, { alpha: 0.95 });
      }
    }

    // THE PHONES: named under the curve they belong to, and the one that carries the word's weight
    // is underlined, because a phone can be loud without carrying the stress.
    for (const p of measured) {
      const isFocus = p.ipa === st.focus;
      const isOff = off.has(p.index);
      const x0 = x(p.t0);
      const x1 = Math.max(x0 + 1.5, x(p.t1));
      ipaGlyph(ctx, (x0 + x1) / 2, GLYPH_Y, p.ipa, 15, isOff ? V.yellow : isFocus ? V.amber : TEXT.quiet);
      if (p.stress === 1) {
        seg(ctx, x0 + 2, STRESS_Y, x1 - 2, STRESS_Y, V.amber, 1.6, { alpha: 0.95 });
      }
    }

    // THE SCALE: the word's own milliseconds.
    const ms = total * 1000;
    const steps = [10, 20, 25, 50, 100, 200, 250, 500, 1000];
    const step = steps.find((s) => ms / s <= 9) ?? 1000;
    for (let t = wordSpan.t0; t <= wordSpan.t1 + 0.0005; t += step / 1000) {
      const px = x(t);
      seg(ctx, px, AXIS_Y, px, AXIS_Y + 4, V.blueDim, 1);
      if (px < w - PAD_R - 26) {
        label(ctx, String(Math.round(t * 1000)), px, AXIS_Y + 15, { size: LABEL_MIN, color: TEXT.secondary, align: "center", ls: 0.08 });
      }
    }
    label(ctx, "MS", w - PAD_R, AXIS_Y + 15, { size: LABEL_MIN, color: TEXT.quiet, align: "right", ls: 0.1 });
    seg(ctx, PAD_L, AXIS_Y, w - PAD_R, AXIS_Y, V.blueDim, 1);

    // THE HAND: where the sound is now, in the plan's own time.
    const px = x(shown / 1000);
    seg(ctx, px, GRAPH_TOP - 6, px, AXIS_Y, V.amber, 1.2, { alpha: 0.9 });
    const flag = new Path2D();
    flag.moveTo(px - 4, GRAPH_TOP - 6);
    flag.lineTo(px + 4, GRAPH_TOP - 6);
    flag.lineTo(px, GRAPH_TOP);
    flag.closePath();
    beam(ctx, flag, V.amber, 1.2, { alpha: 0.95, hot: true });
  });

  const phones = spec?.phonemes ?? [];
  const span = spec ? audibleSpan(spec) : null;
  const minMs = span ? Math.round(span.t0 * 1000) : 0;
  const maxMs = span ? Math.max(minMs + 1, Math.round(span.t1 * 1000)) : 1;
  const focusMs = focusPhone ? Math.round(focusPhone.t0 * 1000) : minMs;
  const shown = Math.max(minMs, Math.min(maxMs, dragging ?? (playing ? heard : focusMs)));

  // the phone under the hand: the one whose own span it falls in, and the last one when the hand
  // is past the word. The index is the plan's own, so a phone that appears twice is not confused.
  const at = shown / 1000;
  let hereIndex = phones.findIndex((p) => at >= p.t0 && at < p.t1);
  if (hereIndex < 0) {
    for (let i = phones.length - 1; i >= 0; i--) {
      if (phones[i]!.t0 <= at) {
        hereIndex = i;
        break;
      }
    }
  }
  if (hereIndex < 0) hereIndex = 0;
  const here = phones[hereIndex] ?? null;

  const measure = here ? attempt?.phones.find((m) => m.index === hereIndex) ?? null : null;

  const scrubToAt = (ms: number): void => {
    setDragging(ms);
    scrubTo(ms / 1000);
  };

  const release = (ms: number): void => {
    setDragging(null);
    scrubRelease(ms / 1000);
  };

  const timeFromEvent = (e: PointerEvent<HTMLCanvasElement>): number => {
    const box = e.currentTarget.getBoundingClientRect();
    const u = (e.clientX - box.left - PAD_L) / Math.max(1, box.width - PAD_L - PAD_R);
    return Math.max(minMs, Math.min(maxMs, minMs + u * (maxMs - minMs)));
  };

  const onKey = (e: KeyboardEvent<HTMLCanvasElement>): void => {
    const boundaries = phones.flatMap((p) => [Math.round(p.t0 * 1000), Math.round(p.t1 * 1000)]);
    const fine = e.shiftKey ? 10 : 0;
    let next: number | null = null;
    if (e.key === "ArrowRight" || e.key === "ArrowUp") {
      next = fine ? shown + fine : boundaries.find((b) => b > shown) ?? maxMs;
    } else if (e.key === "ArrowLeft" || e.key === "ArrowDown") {
      next = fine ? shown - fine : [...boundaries].reverse().find((b) => b < shown) ?? minMs;
    } else if (e.key === "Home") {
      next = minMs;
    } else if (e.key === "End") {
      next = maxMs;
    }
    if (next === null) return;
    e.preventDefault();
    scrubToAt(next);
  };

  const valueText = here
    ? `${here.ipa}, ${here.kind}, ${Math.round((here.t1 - here.t0) * 1000)} milliseconds, ${stressLabel(here.stress).toLowerCase()}`
    : "no word yet";

  return (
    <div className="drill-ribbon">
      <canvas
        ref={ref}
        className="drill-ribbon-canvas"
        style={{ height: CANVAS_H }}
        role="slider"
        tabIndex={0}
        aria-label={
          mine
            ? "The target word with your own voice over it: drag to scrub, and the arrow keys to move between its sounds"
            : "The target word: drag to scrub, and the arrow keys to move between its sounds"
        }
        aria-valuemin={minMs}
        aria-valuemax={maxMs}
        aria-valuenow={shown}
        aria-valuetext={valueText}
        onPointerDown={(e) => {
          e.currentTarget.setPointerCapture(e.pointerId);
          transport.wake();
          scrubToAt(timeFromEvent(e));
        }}
        onPointerMove={(e) => {
          if (dragging === null) return;
          scrubToAt(timeFromEvent(e));
        }}
        onPointerUp={(e) => {
          e.currentTarget.releasePointerCapture(e.pointerId);
          release(timeFromEvent(e));
        }}
        onPointerCancel={(e) => release(timeFromEvent(e))}
        onKeyDown={onKey}
      />
      <div className="drill-ribbon-read">
        {here && (
          <span className="drill-ribbon-phone">
            <span className="drill-ribbon-ipa">{here.ipa}</span>
            <span className="drill-ribbon-kind">{here.kind.toUpperCase()}</span>
            <span className="drill-ribbon-ms">{Math.round((here.t1 - here.t0) * 1000)} MS</span>
            <span className={`drill-ribbon-stress${here.stress ? " is-on" : ""}`}>{stressLabel(here.stress)}</span>
          </span>
        )}
        {measure?.matchPercent !== null && measure?.matchPercent !== undefined && (
          <span className={`drill-ribbon-match${measure.off ? " is-off" : ""}`}>
            {focus} {measure.matchPercent}% OF THE MODEL
            {measure.off && measure.closestOther ? ` · NEARER ${measure.closestOther}` : ""}
          </span>
        )}
        {mine && (
          <span className="drill-ribbon-legend">
            <span className="drill-ribbon-swatch is-model" />
            MODEL
            <span className="drill-ribbon-swatch is-yours" />
            YOURS
          </span>
        )}
        <span className="drill-ribbon-hint">DRAG TO SCRUB · ARROWS MOVE BETWEEN SOUNDS</span>
      </div>
    </div>
  );
}
