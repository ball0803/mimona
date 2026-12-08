/**
 * The learner's voice: the microphone, the level, and the spectrum.
 *
 * WHAT THIS IS NOT: a score. The learner's live measurement is what the vowel chart shows as a
 * moving marker, so the learner can see where their mouth is. The score comes later, from the
 * scoring service, against the native-speaker norms ([[lat.md/specs/scoring-spec]]). Nothing here
 * is ever presented as a score, and the formant estimate below is an FFT peak pick — a coarse
 * live reading, labelled as one.
 *
 * WHY THE BROWSER: the app is a Tauri app, so the microphone is `getUserMedia`. The vendor's
 * plugin build has no Web Audio at all and used the audio thread's samples instead; that path goes
 * with the plugin ([[lat.md/adr/0006-tauri-engine-adapter-over-wasm]]).
 */
import type { MicHandle, MicSample } from "./contract.ts";

/** How long the room's level is measured for, in milliseconds. */
const NOISE_WINDOW_MS = 400;

/** How many recent levels the noise floor is read from. */
const FLOOR_WINDOW = 90;

/** How many samples the capture takes at a time. */
const CAPTURE_CHUNK = 4096;

/** The lowest frequency the formants are looked for in, in Hz. */
const F1_MIN_HZ = 150;

/** The highest frequency the formants are looked for in, in Hz. */
const F1_MAX_HZ = 1100;

/** The highest frequency F2 is looked for in, in Hz. */
const F2_MAX_HZ = 3200;

/**
 * Open the microphone and measure it.
 *
 * The echo canceller, the noise suppressor and the automatic gain are all off: they are for
 * speech-to-text, and they would move the level and reshape the spectrum the learner is being
 * shown. The room's own level is measured over the first moments of the capture and kept as the
 * noise floor, so the UI can say "the room is too loud" instead of showing a level that means
 * nothing.
 */
export async function openMic(onSample: (sample: MicSample) => void): Promise<MicHandle> {
  const stream = await navigator.mediaDevices.getUserMedia({
    audio: { echoCancellation: false, noiseSuppression: false, autoGainControl: false },
  });
  const ctx = new AudioContext();
  // The context may start suspended, and a suspended context passes no audio: the level would
  // read zero and the spectrum empty. The record button is the gesture that lets it run.
  if (ctx.state === "suspended") await ctx.resume();
  const source = ctx.createMediaStreamSource(stream);
  const analyser = ctx.createAnalyser();
  analyser.fftSize = 2048;
  analyser.smoothingTimeConstant = 0.6;
  source.connect(analyser);

  // The capture: the learner's own voice, so they can hear it back. It never leaves the browser
  // — the recording is the learner's, and the app sends nothing anywhere.
  //
  // The samples come through a ScriptProcessorNode, which is deprecated but is the only capture
  // path that works with every stream a browser can hand over (a real microphone, a WebView's own
  // capture, or a synthesised one) and the only one every WebView implements. MediaRecorder is
  // not: it refuses a Web Audio stream outright, and its support in the WebViews a Tauri app
  // runs in is patchy.
  const processor = ctx.createScriptProcessor(CAPTURE_CHUNK, 1, 1);
  const silent = ctx.createGain();
  silent.gain.value = 0;
  const chunks: Float32Array[] = [];
  processor.onaudioprocess = (e) => {
    chunks.push(new Float32Array(e.inputBuffer.getChannelData(0)));
  };
  source.connect(processor);
  processor.connect(silent).connect(ctx.destination);

  const bins = new Float32Array(analyser.frequencyBinCount);
  const wave = new Float32Array(analyser.fftSize);
  const levels: number[] = [];
  let floor = 0;
  let openedAt = performance.now();
  let raf = 0;

  const tick = () => {
    analyser.getFloatTimeDomainData(wave);
    analyser.getFloatFrequencyData(bins);

    let sum = 0;
    for (let i = 0; i < wave.length; i++) sum += wave[i] * wave[i];
    const rms = Math.sqrt(sum / wave.length);
    // the level is scaled so a comfortable speaking voice sits around the middle of the meter
    const level = Math.min(1, rms * 4);

    levels.push(level);
    if (levels.length > FLOOR_WINDOW) levels.shift();
    if (performance.now() - openedAt < NOISE_WINDOW_MS) {
      // the room is being measured: the quietest of the levels so far is its floor
      floor = floor === 0 ? level : Math.min(floor, level);
    } else if (levels.length === FLOOR_WINDOW) {
      floor = percentile(levels, 0.1);
    }

    onSample({ level, noiseFloor: floor, spectrum: bins.slice(), sampleRate: ctx.sampleRate });
    raf = requestAnimationFrame(tick);
  };
  raf = requestAnimationFrame(tick);

  return {
    stop() {
      cancelAnimationFrame(raf);
      processor.onaudioprocess = null;
      for (const track of stream.getTracks()) track.stop();
      void ctx.close();
    },
    async clip() {
      if (!chunks.length) return null;
      return wavBlob(chunks, ctx.sampleRate);
    },
    async samples() {
      if (!chunks.length) return null;
      return concat(chunks);
    },
  };
}

/** The chunks of the capture, joined into one array of samples: the voice, in order. */
function concat(chunks: Float32Array[]): Float32Array {
  let total = 0;
  for (const c of chunks) total += c.length;
  const out = new Float32Array(total);
  let at = 0;
  for (const c of chunks) {
    out.set(c, at);
    at += c.length;
  }
  return out;
}

/**
 * The captured samples as a WAV.
 *
 * A WAV is a header and then the samples as 16-bit PCM: every browser can decode one, and the
 * Web Audio API can play it back without any codec the platform might not have.
 */
export function wavBlob(chunks: Float32Array[], sampleRate: number): Blob {
  let total = 0;
  for (const c of chunks) total += c.length;
  const buffer = new ArrayBuffer(44 + total * 2);
  const view = new DataView(buffer);
  const text = (at: number, s: string) => {
    for (let i = 0; i < s.length; i++) view.setUint8(at + i, s.charCodeAt(i));
  };
  text(0, "RIFF");
  view.setUint32(4, 36 + total * 2, true);
  text(8, "WAVE");
  text(12, "fmt ");
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true); // PCM
  view.setUint16(22, 1, true); // mono
  view.setUint32(24, sampleRate, true);
  view.setUint32(28, sampleRate * 2, true);
  view.setUint16(32, 2, true);
  view.setUint16(34, 16, true);
  text(36, "data");
  view.setUint32(40, total * 2, true);
  let at = 44;
  for (const c of chunks) {
    for (const s of c) {
      const v = Math.max(-1, Math.min(1, s));
      view.setInt16(at, v < 0 ? v * 0x8000 : v * 0x7fff, true);
      at += 2;
    }
  }
  return new Blob([buffer], { type: "audio/wav" });
}

/** The value below which this fraction of the values lies. */
function percentile(values: number[], fraction: number): number {
  const sorted = [...values].sort((a, b) => a - b);
  const at = Math.min(sorted.length - 1, Math.max(0, Math.floor(sorted.length * fraction)));
  return sorted[at] ?? 0;
}

/**
 * The first two formants of a spectrum, by peak pick.
 *
 * A COARSE live reading, not the score's measurement: the scoring service measures formants by
 * LPC (order 12) over the aligned vowel frames, against the native norm band. This is an FFT
 * peak pick with parabolic interpolation, so the moving marker on the vowel chart is honest about
 * what it is — a live reading of where the learner's mouth is.
 *
 * Null when the spectrum has no two peaks to speak of: the learner is not voicing.
 */
export function estimateFormants(spectrumDb: Float32Array, sampleRate: number): { F1: number; F2: number } | null {
  if (spectrumDb.length < 8 || sampleRate <= 0) return null;
  const bins = spectrumDb.length * 2;
  const binHz = sampleRate / bins;

  const magnitude = new Float64Array(spectrumDb.length);
  for (let i = 0; i < spectrumDb.length; i++) {
    const db = spectrumDb[i] ?? -Infinity;
    magnitude[i] = db > -200 ? Math.pow(10, db / 20) : 0;
  }

  const peak = (fromHz: number, toHz: number, aboveHz?: number): number | null => {
    const from = Math.max(1, Math.floor(fromHz / binHz));
    const to = Math.min(magnitude.length - 2, Math.ceil(toHz / binHz));
    let best = -1;
    let bestAt = -1;
    for (let i = from; i <= to; i++) {
      const m = magnitude[i] ?? 0;
      const prev = magnitude[i - 1] ?? 0;
      const next = magnitude[i + 1] ?? 0;
      if (m < prev || m < next) continue; // only local maxima
      if (m <= best) continue;
      if (aboveHz !== undefined && i * binHz <= aboveHz + 200) continue;
      best = m;
      bestAt = i;
    }
    if (bestAt < 0 || best <= 0) return null;
    // the peak's own frequency, interpolated between the bins around it
    const l = Math.log((magnitude[bestAt - 1] ?? 1e-12) || 1e-12);
    const c = Math.log(best || 1e-12);
    const r = Math.log((magnitude[bestAt + 1] ?? 1e-12) || 1e-12);
    const shift = (l - r) / (2 * (l - 2 * c + r) || 1e-12);
    return (bestAt + Math.max(-0.5, Math.min(0.5, shift))) * binHz;
  };

  const f1 = peak(F1_MIN_HZ, F1_MAX_HZ);
  if (f1 === null) return null;
  const f2 = peak(Math.max(F1_MIN_HZ, f1 + 200), F2_MAX_HZ, f1);
  if (f2 === null) return null;
  return { F1: f1, F2: f2 };
}
