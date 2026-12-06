import { useEffect, useState, type ChangeEvent, type PointerEvent, type KeyboardEvent } from "react";
import { useStore } from "../store.ts";
import { phoneAt } from "../trajectory.ts";
import { audibleSpan } from "../scrub.ts";
import * as transport from "../transport.ts";
import "./drill.css";

/**
 * The phone slider: the word as a stretch of time, and the hand able to stop anywhere in it.
 *
 * THE SLIDER SCRUBS: it is the word's own clock in milliseconds, and the sound plays while the
 * hand is on it — the learner hears the part of the word they are pointing at. When the hand lets
 * go, the word plays on from there to its end.
 *
 * THE FLAG RIDES THE THUMB: the phone sounding at the hand's place is written above the thumb, so
 * the consonant or the vowel, and the place in the word it belongs to, are one thing.
 *
 * THE WORD'S OWN TIMINGS: every boundary here is the plan's, so the millisecond the slider
 * points at is the engine's own, not an estimate.
 *
 * SCRUBBING DOES NOT CHANGE THE FOCUS: the focus is the sound being drilled — the curriculum's
 * choice, made from the picker's chips — and a hand moving along the word is navigating inside
 * it, not redefining it. The mouth still follows the sound: the playhead is pinned to the hand
 * while it scrubs, so the articulators and the letter at the lips are the ones sounding there.
 */
export function PhoneSlider() {
  const spec = useStore((s) => s.spec);
  const focus = useStore((s) => s.focus);
  const focusPhone = useStore((s) => s.focusPhone);
  const scrubTo = useStore((s) => s.scrubTo);
  const scrubRelease = useStore((s) => s.scrubRelease);

  /** Where the hand is, in milliseconds; null when it is not on the slider. */
  const [dragging, setDragging] = useState<number | null>(null);
  /** Where the sound is, in milliseconds. */
  const [heard, setHeard] = useState(0);
  /** Whether the sound is playing now. */
  const [playing, setPlaying] = useState(false);

  useEffect(
    () =>
      transport.onTick(() => {
        const isPlaying = transport.isPlaying();
        setPlaying((s) => (s === isPlaying ? s : isPlaying));
        const at = Math.round(transport.playhead() * 1000);
        setHeard((s) => (s === at ? s : at));
      }),
    [],
  );

  const phones = spec?.phonemes ?? [];
  const focusIndex = Math.max(
    0,
    phones.findIndex((p) => p.ipa === focus),
  );
  const measure = useStore((s) => s.attempt?.phones.find((m) => m.index === focusIndex) ?? null);

  if (!phones.length) return null;

  // THE SLIDER SPANS THE WORD'S OWN PHONES: the track runs on past the last phone to let the
  // last sound ring out, and that tail is not a place the hand can be — so the slider stops
  // where the phones stop.
  const span = audibleSpan(spec!);
  const minMs = Math.round(span.t0 * 1000);
  const maxMs = Math.max(minMs + 1, Math.round(span.t1 * 1000));
  const focusMs = focusPhone ? Math.round(focusPhone.t0 * 1000) : minMs;
  const shown = Math.max(minMs, Math.min(maxMs, dragging ?? (playing ? heard : focusMs)));

  // the phone under the hand: the plan's own answer, and the last phone when the hand is past it
  const here = phoneAt(spec, shown / 1000) ?? phones[phones.length - 1] ?? null;

  // where the thumb is, as a fraction of the word
  const r = (shown - minMs) / (maxMs - minMs);

  const scrubTo_ = (ms: number): void => {
    setDragging(ms);
    scrubTo(ms / 1000);
  };

  const release = (ms: number): void => {
    setDragging(null);
    scrubRelease(ms / 1000);
  };

  return (
    <div className="drill-slider">
      <div className="drill-slider-head">
        <span className="drill-slider-title">Drag to scrub</span>
        <span className="drill-slider-ms">{Math.round(shown)} MS</span>
      </div>
      <div className="drill-slider-rail" style={{ "--r": r } as React.CSSProperties}>
        {here && (
          <span className="drill-slider-flag">
            <span className="drill-slider-flag-ipa">{here.ipa}</span>
            <span className="drill-slider-flag-kind">{here.kind.toUpperCase()}</span>
          </span>
        )}
        <input
          type="range"
          min={minMs}
          max={maxMs}
          step={1}
          value={shown}
          style={{ "--pos": `${r * 100}%` } as React.CSSProperties}
          onPointerDown={() => transport.wake()}
          onChange={(e: ChangeEvent<HTMLInputElement>) => scrubTo_(Number(e.target.value))}
          onPointerUp={(e: PointerEvent<HTMLInputElement>) => release(Number(e.currentTarget.value))}
          onPointerCancel={(e: PointerEvent<HTMLInputElement>) => release(Number(e.currentTarget.value))}
          onKeyUp={(e: KeyboardEvent<HTMLInputElement>) => release(Number(e.currentTarget.value))}
          aria-label="Scrub through the target word"
        />
      </div>
      <div className="drill-slider-read">
        {measure?.matchPercent !== null && measure?.matchPercent !== undefined && (
          <span className={`drill-slider-match${measure.off ? " is-off" : ""}`}>
            {focus} {measure.matchPercent}% OF THE MODEL
            {measure.off && measure.closestOther ? ` · NEARER ${measure.closestOther}` : ""}
          </span>
        )}
        {!measure && (
          <span className="drill-slider-match">
            {phones.length} SOUNDS · {maxMs - minMs} MS
          </span>
        )}
      </div>
    </div>
  );
}
