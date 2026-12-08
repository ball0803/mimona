/**
 * The learner's time and the target's time: the map between them.
 *
 * WHY: while the learner hears their own voice back, the transport's clock is running on the
 * LEARNER's capture — the learner spoke for their own length, and the target's plan says
 * something else. The mouth, though, draws the TARGET's track. So the two have to be joined: the
 * engine measured each phone in the learner's own time, and the plan says where that phone sits in
 * the target's time, and the map goes from one to the other.
 *
 * THE MAP IS PIECEWISE LINEAR: inside a phone, the learner's span is projected onto the target's
 * span, so the mouth articulates that phone across the time the learner took to say it. Outside
 * every phone, the moment is held at the nearest phone's target span — the mouth does not run on
 * into a sound the learner never made.
 */
import type { AttemptMeasurement, TargetSpec } from "./contract.ts";

/** One phone's two spans: the learner's own, and the target's. */
interface Span {
  /** the learner's own start (s) */
  lt0: number;
  /** the learner's own end (s) */
  lt1: number;
  /** the target's start (s) */
  tt0: number;
  /** the target's end (s) */
  tt1: number;
}

/**
 * The map from the learner's time to the target's, or null when there is nothing to map.
 *
 * Null when the engine measured no phone with a span of its own: without one there is no
 * correspondence to be had, and the caller is better off with no map at all than with a wrong one.
 */
export function learnerTimeMap(
  measurement: AttemptMeasurement | null,
  spec: TargetSpec | null,
): ((t: number) => number) | null {
  if (!measurement || !spec) return null;

  const spans: Span[] = [];
  for (const phone of measurement.phones) {
    if (phone.t0 === null || phone.t1 === null) continue;
    const target = spec.phonemes[phone.index];
    if (!target) continue;
    spans.push({ lt0: phone.t0, lt1: phone.t1, tt0: target.t0, tt1: target.t1 });
  }
  if (!spans.length) return null;
  spans.sort((a, b) => a.lt0 - b.lt0);

  const first = spans[0]!;
  const last = spans[spans.length - 1]!;
  const total = spec.totalDurationS;

  return (t: number): number => {
    if (t > last.lt1) return total > 0 ? total : last.tt1;
    if (t <= first.lt0) return first.tt0;

    let span = spans.find((s) => t >= s.lt0 && t <= s.lt1);
    if (!span) {
      // between two phones: the nearer one, so the mouth holds the sound the learner is leaving
      // rather than jumping to the one they have not reached
      let gap = Infinity;
      for (const s of spans) {
        const d = t < s.lt0 ? s.lt0 - t : t - s.lt1;
        if (d < gap) {
          gap = d;
          span = s;
        }
      }
    }
    return project(span ?? first, t);
  };
}

/** The learner's moment, projected onto the phone's target span and held inside it. */
function project(span: Span, t: number): number {
  const learned = span.lt1 - span.lt0;
  if (learned <= 0) return span.tt0;
  const at = span.tt0 + ((t - span.lt0) / learned) * (span.tt1 - span.tt0);
  return Math.max(span.tt0, Math.min(span.tt1, at));
}
