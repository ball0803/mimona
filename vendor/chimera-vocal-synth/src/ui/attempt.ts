/**
 * The attempt: what the learner said, as the engine measured it.
 *
 * THE ENGINE MEASURES NOW: the capture is sent over the bridge as samples, and the Rust core
 * trims the silence off them, lines them up with the plan's phones and answers with what it
 * measured ([[lat.md/specs/scoring-spec]]). Nothing is measured in the browser any more, so
 * there is no second implementation here that could drift from the engine's.
 *
 * WHAT THE ATTEMPT HOLDS: the learner's own trimmed voice (so they can hear it back without the
 * dead air), the trimmed samples themselves (so the drill can draw the learner's own waveform),
 * and the engine's measurement (so a panel can draw what was measured).
 *
 * WHAT IT IS NOT: a score. The engine measures; the scoring service scores, against the
 * native-speaker norms, and it is not built yet. Every number here is a measurement and names
 * what it was measured against.
 */
import { decodeBase64 } from "./attemptAudio.ts";
import { wavBlob } from "./mic.ts";
import type { BodyMix } from "../wasm/types.ts";
import type { AttemptMeasurement, PhoneMeasure } from "./contract.ts";

/** What one attempt measured. */
export interface Attempt {
  /** the learner's own voice, trimmed, so they can hear it back */
  clip: Blob | null;
  /** the trimmed capture's samples, so the drill can draw the learner's own waveform */
  samples: Float32Array | null;
  /** the rate the capture was at */
  sampleRate: number;
  /** what the engine measured of the attempt; null when it could not be measured */
  measurement: AttemptMeasurement | null;
  /** the phones of the plan, as the learner made them */
  phones: PhoneMeasure[];
  /** how many of the plan's phones were measured */
  measuredCount: number;
  /** how many of the plan's phones were made */
  madeCount: number;
  /** why the capture could not be measured, when it could not */
  reason: string | null;
}

/**
 * The attempt, from the engine's answer.
 *
 * THE CLIP IS BUILT FROM THE TRIMMED SAMPLES: the engine's answer carries the capture with its
 * silence taken off, so the learner hears their own voice with no dead air in front of it and no
 * long pause at the end of it.
 *
 * @param measurement what the engine measured of the attempt
 * @param word the word the learner was asked to say
 * @param body the body the target was rendered with
 * @param sampleRate the rate the capture was at
 */
export function attemptFromMeasurement(
  measurement: AttemptMeasurement,
  word: string,
  body: BodyMix,
  sampleRate: number,
): Attempt {
  const samples = decodeBase64(measurement.samples);
  const rate = measurement.sampleRate > 0 ? measurement.sampleRate : sampleRate;
  const phones = measurement.phones;

  // A CLIP ONLY WHEN THERE IS SOMETHING TO PLAY: a capture with no samples makes a WAV with no
  // audio in it, and no browser can decode that — so the attempt holds no clip, the learner is not
  // offered a playback that would fail, and the engine's reason is shown instead.
  const playable = samples.length > 0 && rate > 0;

  let measuredCount = 0;
  let madeCount = 0;
  for (const phone of phones) {
    if (!phone.measured) continue;
    measuredCount += 1;
    if (!phone.off) madeCount += 1;
  }

  return {
    clip: playable ? wavBlob([samples], rate) : null,
    samples,
    sampleRate: rate,
    measurement,
    phones,
    measuredCount,
    madeCount,
    reason: measurement.reason,
  };
}
