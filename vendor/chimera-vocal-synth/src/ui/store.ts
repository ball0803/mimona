/**
 * The drill's store: what the learner is looking at, what they said, and where the drill is.
 *
 * WHY A STORE AT ALL: the drill is one screen with several panels over it — the target's
 * timeline, the tract, the spectrum, the level meter, the scorecard — and they all read the same
 * thing: the item being drilled, the target the engine planned for it, and the learner's latest
 * measurement. One store keeps them from disagreeing.
 *
 * WHAT IS NOT HERE: a score. The engine never computes one ([[lat.md/architecture/overview]]), and
 * the scoring service is not built yet. `scorecard` holds a scorecard when one arrives; until then
 * the UI shows the measurements and the reference and says the score is not available yet. Nothing
 * here invents a number.
 *
 * THE SPEED IS A RENDER, NOT A PLAYBACK RATE: a slow word is a word the engine planned slowly,
 * with the same pitch and the same vowel shapes held longer. So the store's `speed` is the rate
 * the track was rendered at, and changing it renders the word again rather than resampling the
 * audio — resampling is what makes a slow voice sound like a small one.
 */
import { create } from "zustand";
import { invoke } from "@tauri-apps/api/core";
import { PRESETS, bodyKey } from "./body.ts";
import { loadCatalog } from "./catalog.ts";
import { neutralWithRestingTip, patchArtic } from "./artic.ts";
import { estimateFormants, openMic } from "./mic.ts";
import { attemptFromMeasurement, type Attempt } from "./attempt.ts";
import { encodeBase64 } from "./attemptAudio.ts";
import { learnerTimeMap } from "./attemptMap.ts";
import { DRILL_ITEMS } from "./items.ts";
import type { BodyMix, HumanArtic } from "../wasm/types.ts";
import type {
  AttemptMeasurement,
  Catalog,
  MicHandle,
  MicSample,
  PhonemeTarget,
  Scorecard,
  SustainedPhone,
  TargetSpec,
  Trajectory,
} from "./contract.ts";
import * as transport from "./transport.ts";
import {
  buildScrubPlan,
  closureEntered,
  scrubPosition,
  type ScrubPlan,
} from "./scrub.ts";
// THE APP'S TREE KNOWS HOW AN ATTEMPT IS WRITTEN: the drill is vendored, so it must not know how
// the learner store works. It asks the app's helper instead, and the helper writes the attempt, the
// word it was about, and the link between them.
import { writeDrillAttempt } from "../../../../src/dictionary/attemptWriter.ts";

/** Where the drill is. */
export type DrillPhase =
  /** nothing has been loaded yet */
  | "idle"
  /** the catalogue or the target is on its way */
  | "loading"
  /** the target is planned and can be shown */
  | "ready"
  /** the microphone is open */
  | "recording"
  /** the target's audio is playing */
  | "played"
  /** something failed; `error` says what */
  | "error";

/**
 * What the mouth view draws on top of the anatomy.
 *
 * The anatomy is always there — it is the whole point of the screen. These are the readings on
 * top of it: the sound pressure in the tube, the air moving through it, the calipers that mark
 * where the constriction is, and the airway's own cross-sections.
 */
export interface DrillView {
  /** the sound pressure along the tube */
  pressure: boolean;
  /** the air moving through the tube */
  airflow: boolean;
  /** the calipers: where the constriction is */
  measurements: boolean;
  /** the airway's cross-sections */
  grid: boolean;
}

export interface DrillState {
  /** the engine's catalogue, from the Rust core over IPC */
  catalog: Catalog | null;
  /** the voice the target is rendered with: a body, continuous between the three calibrated ones */
  body: BodyMix;
  /** the body being previewed while the hand is on the triangle, or null when none is */
  preview: BodyMix | null;
  /** the word being drilled */
  word: string;
  /** the phone the item is about */
  focus: string | null;
  /** the planned target */
  spec: TargetSpec | null;
  /** the whole track: the target's audio and the mouth that made it */
  trajectory: Trajectory | null;
  /** how loud the target plays, 0..1 */
  volume: number;
  /** how fast the target is rendered; 1 is as fast as the engine plans it */
  speed: number;
  /** whether the half-speed rendition of this word is ready to play */
  slowReady: boolean;
  /** whether a rendition is being rendered now */
  rendering: boolean;
  /** what the mouth view draws on top of the anatomy */
  view: DrillView;
  /** the focused phone of the target */
  focusPhone: PhonemeTarget | null;
  /** the articulation to draw: the neutral, with the focused phone's coordinates over it */
  artic: HumanArtic | null;
  /** where the drill is */
  phase: DrillPhase;
  /** why it stopped, when it stopped badly */
  error: string | null;
  /** the microphone's input level, 0..1 */
  level: number;
  /** the level the room is at, 0..1 */
  noiseFloor: number;
  /** the latest magnitude spectrum, in dB */
  spectrum: Float32Array | null;
  /** the rate that spectrum is at */
  spectrumRate: number;
  /** the learner's live vowel reading — a measurement, not a score */
  learner: { F1: number; F2: number } | null;
  /** the last attempt: the learner's trimmed voice, and what the engine measured of it */
  attempt: Attempt | null;
  /** the scorecard of the last attempt, when the scoring service has produced one */
  scorecard: Scorecard | null;

  /** load the catalogue and plan the first item */
  init: () => Promise<void>;
  /** commit the voice: the body changes and the word is rendered again */
  setBody: (body: BodyMix) => Promise<void>;
  /** show a body at once, without rendering anything */
  previewBody: (body: BodyMix) => void;
  /** choose the word to drill */
  setWord: (word: string) => Promise<void>;
  /** choose the word and the phone to drill, together */
  setItem: (word: string, focus: string) => Promise<void>;
  /** choose the phone to drill */
  setFocus: (focus: string | null) => Promise<void>;
  /** play the target's audio */
  playTarget: () => Promise<void>;
  /** play the target's audio slowly, at the word's own pitch */
  playSlow: () => Promise<void>;
  /** set how loud the target plays, 0..1 */
  setVolume: (volume: number) => void;
  /** set how fast the target is rendered; 1 is as fast as the engine plans it */
  setSpeed: (speed: number) => void;
  /** sound the word at one place, while the learner holds the slider */
  scrubTo: (t: number) => void;
  /** let go of the slider: the word plays on from there to its end */
  scrubRelease: (t: number) => void;
  /** turn a reading on or off on the mouth view */
  setView: (patch: Partial<DrillView>) => void;
  /** open the microphone and start measuring */
  startRecording: () => Promise<void>;
  /** stop measuring and release the microphone */
  stopRecording: () => Promise<void>;
  /** play the learner's own capture back */
  replayAttempt: () => Promise<void>;
  /** the latest microphone sample */
  setMicSample: (sample: MicSample) => void;
  /** set the scorecard of the last attempt */
  setScorecard: (scorecard: Scorecard | null) => void;
}

/** The speaking rate the slow rendition is rendered at: the word, half speed, the same pitch. */
const SLOW_RATE = 0.5;

/** How long a phone is held open (s): long enough to reach its steady sound and to loop it. */
const HOLD_SECONDS = 1.2;

/** How long the speed control waits before it renders the word again (ms). */
const SPEED_DEBOUNCE = 220;

/**
 * How long a stop's release is held back after it has been heard (ms).
 *
 * A hand that shakes on the slider would otherwise set off a string of clicks from one stop, and
 * a click heard twice in a moment reads as a stutter rather than as a consonant. A deliberate
 * return to the stop takes longer than this and sounds again.
 */
const RELEASE_REFRACTORY_MS = 300;

/** Where the hand was, the last time it moved: what it arrived at is the difference. */
let lastScrubT = -1;

/** When each stop's release was last heard (ms), by the word, body and the stop's index. */
const firedAt = new Map<string, number>();

/** How many rendered tracks are kept before the oldest is let go. */
const TRACK_CACHE_LIMIT = 40;

/** The open microphone, kept out of the state: it is a device, not a value. */
let mic: MicHandle | null = null;

/** Whether the learner has spoken yet: the recording stops when the voice stops, not before. */
let heardVoice = false;

/** When the voice last fell silent (ms). */
let quietSince = 0;

/** How long the voice must be quiet before the recording stops (ms). */
const SILENCE_MS = 900;

/** How far above the room's level the voice has to be to count as speech. */
const SPEECH_MARGIN = 0.02;

/**
 * The rate a capture is assumed to be at when the microphone never said (Hz).
 *
 * The microphone reports its own rate with every reading, so this is only reached when the
 * capture ended before the first reading arrived — and then the samples are empty anyway.
 */
const FALLBACK_CAPTURE_RATE = 48000;

/** The rendered tracks, by word, body and rate: the engine's answer, asked for once. */
const tracks = new Map<string, Trajectory>();

/** The key a rendered track is kept under. */
function trackKey(word: string, body: BodyMix, rate: number): string {
  return `${word}|${bodyKey(body)}|${rate.toFixed(3)}`;
}

/**
 * The track for a word at a rate: rendered by the engine once, then kept.
 *
 * The slow rendition is rendered by the same command as the normal one — the rate is the only
 * difference — so the two are the same voice at the same pitch, one of them slower.
 */
async function loadTrack(word: string, body: BodyMix, rate: number): Promise<Trajectory> {
  const key = trackKey(word, body, rate);
  const cached = tracks.get(key);
  if (cached) return cached;
  const trajectory = await invoke<Trajectory>("word_trajectory", { word, body, rate });
  tracks.set(key, trajectory);
  while (tracks.size > TRACK_CACHE_LIMIT) {
    const oldest = tracks.keys().next();
    if (oldest.done) break;
    tracks.delete(oldest.value);
  }
  return trajectory;
}

/**
 * The plan for a word at a body: the phone timeline, and what each phone targets.
 *
 * IT IS FREE NEXT TO A RENDER: planning is arithmetic, rendering is a simulated airway, and the
 * drill can have the plan in hand before the voice exists. That is what lets the drill show a
 * new body the moment the hand lets go.
 */
async function loadPlan(word: string, body: BodyMix): Promise<TargetSpec> {
  return await invoke<TargetSpec>("plan_target", { word, body });
}

/** The held phones, by word, body and phone: the engine's answer, asked for once. */
/** The held phones, by word, body and phone: the engine's answer, asked for once. */
const holds = new Map<string, SustainedPhone>();

/** The holds the engine refused: a phone with no sound is still an answer. */
const holdFailures = new Set<string>();

/** The key a held phone is kept under. */
function holdKey(word: string, body: BodyMix, index: number): string {
  return `${word}|${bodyKey(body)}|${index}`;
}

/**
 * The phone at an index, held open: rendered by the engine once, then kept.
 *
 * THE HOLD IS THE ENGINE'S BREATHE MECHANIC: the phone is planned with its own length stretched
 * and the phrase left open, so the sound at a position goes on sounding. A hold that cannot be
 * rendered is not an error — the scrubber simply has nothing to sound, and the drill still works.
 */
async function loadHold(word: string, body: BodyMix, index: number): Promise<SustainedPhone | null> {
  const key = holdKey(word, body, index);
  const cached = holds.get(key);
  if (cached) return cached;
  try {
    const phone = await invoke<SustainedPhone>("word_sustain", {
      word,
      body,
      phoneIndex: index,
      seconds: HOLD_SECONDS,
    });
    holds.set(key, phone);
    while (holds.size > TRACK_CACHE_LIMIT) {
      const oldest = holds.keys().next();
      if (oldest.done) break;
      holds.delete(oldest.value);
    }
    return phone;
  } catch {
    // the hold is optional: the drill still works without it
    holdFailures.add(key);
    return null;
  }
}

/**
 * The scrub plans, by word, body and rate: what sounds where, worked out once.
 *
 * THE RATE IS PART OF THE KEY: the plan's windows are the plan's own timings, and a word played
 * slowly is planned slowly, so its windows are longer. A plan built for one rate is the wrong
 * plan for the other.
 */
const plans = new Map<string, ScrubPlan>();

/** The key a scrub plan is kept under. */
function planKey(word: string, body: BodyMix, rate: number): string {
  return `${word}|${bodyKey(body)}|${rate.toFixed(3)}`;
}

/**
 * The plan for a word: its carriers, the windows they cross over in, and its closures.
 *
 * THE PLAN IS BUILT ONLY WHEN EVERY HOLD HAS BEEN ASKED FOR: a hold that is missing would
 * silently take a carrier away with it, and the voice would thin out at that place instead of
 * crossing it. A hold the engine refused is not missing — it is a phone with no sound, and the
 * plan spans across it — so the plan waits for the answer, not for the sound.
 */
function planFor(
  spec: TargetSpec | null,
  word: string,
  body: BodyMix,
  rate: number,
): ScrubPlan | null {
  // THE SCRUB PLAYS THE TARGET, so the learner's map is cleared: the transport's time is the
  // target's time again, and a map left over from the learner's own playback would move the mouth
  // to the wrong place.
  transport.setTimeMap(null);
  if (!spec || !spec.phonemes.length) return null;
  const key = planKey(word, body, rate);
  const cached = plans.get(key);
  if (cached) return cached;

  const byIndex = new Map<number, SustainedPhone>();
  for (let index = 0; index < spec.phonemes.length; index++) {
    const key = holdKey(word, body, index);
    if (!holds.has(key) && !holdFailures.has(key)) return null;
    const hold = holds.get(key);
    if (hold) byIndex.set(index, hold);
  }
  const plan = buildScrubPlan(spec, byIndex);
  plans.set(key, plan);
  return plan;
}

/**
 * The articulation the drill draws when no phone is focused: the neutral, with the tongue tip at
 * rest.
 */
function restingNeutral(catalog: Catalog): HumanArtic {
  return neutralWithRestingTip(catalog.neutral);
}

/** The phone in the plan with this IPA, when the plan has one. */
function findPhone(spec: TargetSpec | null, ipa: string | null): PhonemeTarget | null {
  if (!spec || !ipa) return null;
  return spec.phonemes.find((p) => p.ipa === ipa) ?? null;
}

export const useStore = create<DrillState>((set, get) => {
  /** The pending speed render, so a dragged slider renders the word once, not on every pixel. */
  let speedTimer = 0;

  /**
   * Take a rendered track as the one on screen.
   *
   * The track carries its own plan, so the phones, the timeline and the mouth all follow the
   * rendition that is on screen — a word played slowly has its own, longer, phone timings.
   */
  /**
   * Take the plan's facts: the phones, the focus phone, and the mouth's resting shape.
   *
   * THE PLAN IS ENOUGH TO SHOW THE BODY: the phone timeline, the focus phone's articulation and
   * the formant targets are all in it, so the drill can show a new body before the voice for it
   * has been rendered.
   */
  const adoptPlan = (spec: TargetSpec): void => {
    // A PLAN THAT NEVER CAME IS NOT A PLAN: the drill keeps the plan it has rather than
    // adopting nothing, and the render that follows brings its own.
    if (!spec) return;
    // THE PLAN CHANGED, so the learner's map goes with it: the map joins the learner's capture to
    // the target's plan, and a map kept over from another plan would put the mouth in the wrong
    // place the moment the learner hears their own voice back.
    transport.setTimeMap(null);
    // The focus phone is resolved in the plan, not assumed: the engine's G2P and its own
    // expansions decide which phones the word has. A word without the focus phone keeps the
    // focus — the drill says the word does not contain that sound rather than drilling a
    // different one.
    const wanted = get().focus;
    const phone = findPhone(spec, wanted);
    const base = restingNeutralOr(get());
    set({
      spec,
      focusPhone: phone,
      artic: phone ? patchArtic(base, phone.targets.artic) : base,
    });
  };

  const adopt = (trajectory: Trajectory, rate: number): void => {
    adoptPlan(trajectory.spec);
    transport.stop();
    set({
      trajectory,
      speed: rate,
      phase: "ready",
    });
  };

  /** Render the word at a new speed, once the hand has stopped moving the slider. */
  const applySpeed = async (rate: number): Promise<void> => {
    const { word, body } = get();
    try {
      set({ rendering: true });
      const track = await loadTrack(word, body, rate);
      if (get().word !== word) return;
      if (get().trajectory !== track) adopt(track, rate);
    } catch (e) {
      set({ phase: "error", error: e instanceof Error ? e.message : String(e) });
    } finally {
      set({ rendering: false });
    }
  };

  return {
    catalog: null,
    body: PRESETS.male,
    preview: null,
    word: DRILL_ITEMS[0]?.word ?? "about",
    focus: DRILL_ITEMS[0]?.focus ?? null,
    spec: null,
    trajectory: null,
    volume: 1,
    speed: 1,
    slowReady: false,
    rendering: false,
    view: { pressure: true, airflow: true, measurements: true, grid: true },
    focusPhone: null,
    artic: null,
    phase: "idle",
    error: null,
    level: 0,
    noiseFloor: 0,
    spectrum: null,
    spectrumRate: 0,
    learner: null,
    attempt: null,
    scorecard: null,

    init: async () => {
      set({ phase: "loading", error: null });
      transport.setTimeMap(null);
      try {
        transport.setOnEnd(() => {
          if (useStore.getState().phase === "played") useStore.setState({ phase: "ready" });
        });
        const catalog = await loadCatalog();
        set({ catalog });
        await get().setWord(get().word);
      } catch (e) {
        set({ phase: "error", error: e instanceof Error ? e.message : String(e) });
      }
    },

    setBody: async (body) => {
      // THE VOICE IS A BODY, NOT A PITCH: a woman's target is not a man's target played higher,
      // so committing a body renders the word again — the target the learner is aiming at is the
      // one this body makes.
      set({ body, preview: null });
      // THE BODY CHANGED, so the learner's map goes with it: it joined the learner's capture to
      // the old body's target.
      transport.setTimeMap(null);
      await get().setWord(get().word);
    },

    previewBody: (body) => {
      // A PREVIEW IS NOT A COMMIT: the body shows at once and nothing is rendered.
      set({ preview: body });
    },

    setWord: async (word) => {
      const body = get().body;
      // THE DRILL STAYS ON SCREEN: a body change is a re-render, not a new target, so the drill
      // keeps showing what it has while the new voice is rendered. Only the first load has
      // nothing to show.
      set({ error: null, word, slowReady: false, phase: get().trajectory ? "ready" : "loading" });
      // A NEW WORD, so the learner's map goes with it: it joined the learner's capture to the
      // old word's plan.
      transport.setTimeMap(null);
      try {
        // THE PLAN COMES FIRST, AND IT IS FREE: the phone timeline, the focus phone's
        // articulation and the formant targets are all in the plan, and planning a word costs
        // nothing next to rendering it. So the drill shows the new body at once, and the voice
        // for it arrives when the render does.
        const plan = await loadPlan(word, body);
        if (get().word !== word) return;
        adoptPlan(plan);

        // The track is the whole target: the audio and the mouth that made it, from one render. The
        // mouth's frames cannot be fetched while the sound plays — the bridge would be flooded and
        // the picture would lag the sound — so they come with the audio, once.
        const trajectory = await loadTrack(word, body, 1);
        if (get().word !== word) return;
        adopt(trajectory, 1);
        // the slow rendition is rendered in the background, so the SLOW PLAY button has something
        // to play the moment it is pressed
        void primeSlow(word, body);
        // the phones are held open in the background too, so the scrubber has a sound ready for
        // every position the hand can reach
        void primeHolds(word, body, trajectory.spec);
      } catch (e) {
        set({ phase: "error", error: e instanceof Error ? e.message : String(e) });
      }
    },

    setItem: async (word, focus) => {
      set({ focus });
      await get().setWord(word);
    },

    setFocus: async (focus) => {
      const spec = get().spec;
      const phone = findPhone(spec, focus);
      const base = restingNeutralOr(get());
      set({
        focus,
        focusPhone: phone,
        artic: phone ? patchArtic(base, phone.targets.artic) : base,
      });
    },

    playTarget: async () => {
      const { word, body, volume, speed } = get();
      try {
        // THE TARGET PLAYS ITS OWN TIME, so the learner's map goes: the transport's time is the
        // target's time again.
        transport.setTimeMap(null);
        // THE SPEED IS A RENDER RATE, NOT A PLAYBACK RATE: the word asked for is the one the
        // engine rendered at the current rate, so a slow word keeps its own pitch.
        const track = await loadTrack(word, body, speed);
        if (get().trajectory !== track) adopt(track, speed);
        set({ phase: "played" });
        await transport.play(track, { volume });
      } catch (e) {
        set({ phase: "error", error: e instanceof Error ? e.message : String(e) });
      }
    },

    playSlow: async () => {
      const { word, body, volume } = get();
      try {
        set({ rendering: true });
        // THE TARGET PLAYS ITS OWN TIME, so the learner's map goes: the transport's time is the
        // target's time again.
        transport.setTimeMap(null);
        // The slow track is rendered by the engine, not resampled by the browser: the word keeps
        // its pitch and its vowel shapes, and only takes longer.
        const track = await loadTrack(word, body, SLOW_RATE);
        adopt(track, SLOW_RATE);
        set({ phase: "played", rendering: false });
        await transport.play(track, { volume });
      } catch (e) {
        set({
          phase: "error",
          error: e instanceof Error ? e.message : String(e),
          rendering: false,
        });
      }
    },

    setVolume: (volume) => {
      set({ volume });
      transport.setVolume(volume);
    },

    setSpeed: (speed) => {
      set({ speed });
      window.clearTimeout(speedTimer);
      speedTimer = window.setTimeout(() => {
        void applySpeed(speed);
      }, SPEED_DEBOUNCE);
    },

    scrubTo: (t) => {
      const { trajectory, spec, word, body, volume, speed } = get();
      if (!trajectory || !spec) return;
      const plan = planFor(spec, word, body, speed);
      if (!plan) {
        // the holds are not all in yet: ask for them, and scrub once they are
        void primeHolds(word, body, spec).then(() => get().scrubTo(t));
        return;
      }
      if (get().phase !== "played") set({ phase: "played" });

      const { lo, hi, mix } = scrubPosition(plan, t);
      transport.blend(lo?.phone ?? null, hi?.phone ?? null, mix, t, { volume });

      // THE RELEASE IS AN EVENT: it is heard when the hand arrives at the stop, and not again
      // while the hand stays there. The refractory keeps a shaking hand from setting off a
      // string of clicks, and a deliberate return to the stop still sounds again.
      const entered = closureEntered(plan, lastScrubT, t);
      lastScrubT = t;
      if (entered >= 0) {
        const now = performance.now();
        const key = `${planKey(word, body, speed)}|${entered}`;
        const last = firedAt.get(key);
        if (last === undefined || now - last > RELEASE_REFRACTORY_MS) {
          firedAt.set(key, now);
          const closure = plan.closures.find((c) => c.index === entered);
          if (closure) transport.release(closure.phone, { volume });
        }
      }
    },

    scrubRelease: (t) => {
      const trajectory = get().trajectory;
      if (!trajectory) return;
      // THE TARGET PLAYS ON FROM THERE, so the learner's map goes: the transport's time is the
      // target's time again.
      transport.setTimeMap(null);
      lastScrubT = -1;
      transport.scrubEnd(trajectory, t);
      set({ phase: "played" });
    },

    setView: (patch) => set({ view: { ...get().view, ...patch } }),

    startRecording: async () => {
      if (mic) return;
      set({ phase: "recording", error: null });
      heardVoice = false;
      quietSince = 0;
      try {
        mic = await openMic((sample) => get().setMicSample(sample));
      } catch (e) {
        mic = null;
        set({ phase: "error", error: e instanceof Error ? e.message : String(e) });
      }
    },

    stopRecording: async () => {
      const handle = mic;
      mic = null;
      handle?.stop();
      const raw = handle ? await handle.samples() : null;
      const state = get();
      if (!raw || !raw.length) {
        const empty: Attempt = {
          clip: null,
          samples: null,
          sampleRate: 0,
          measurement: null,
          phones: [],
          measuredCount: 0,
          madeCount: 0,
          reason: "Nothing was captured.",
        };
        if (state.phase === "recording") set({ phase: "ready", attempt: empty });
        return;
      }

      // THE ENGINE MEASURES: the capture goes over as samples, and the engine answers with the
      // trimmed ones and what it measured of them. The answer takes a moment, so the drill says so.
      const sampleRate = state.spectrumRate > 0 ? state.spectrumRate : FALLBACK_CAPTURE_RATE;
      const word = state.spec?.word ?? state.word;
      set({ phase: "loading" });
      try {
        const measurement = await invoke<AttemptMeasurement>("measure_attempt", {
          samples: encodeBase64(raw),
          sampleRate,
          word,
          body: state.body,
        });
        const attempt = attemptFromMeasurement(measurement, word, state.body, sampleRate);
        set({ phase: "ready", attempt });
        // THE MEASUREMENT IS WRITTEN TO THE STORE: the drill is where the learner's voice is
        // measured, so this is where the record of it is made. The write cannot fail the drill —
        // it reports what it did, and the attempt panel is already on screen.
        void writeDrillAttempt({
          word,
          focus: state.focus,
          body: bodyKey(state.body),
          targetVersion: state.spec?.version ?? 1,
          ipa: measurement.targetIpa,
          recording: attempt.clip,
        });
      } catch (e) {
        set({ phase: "error", error: e instanceof Error ? e.message : String(e) });
      }
    },

    replayAttempt: async () => {
      const attempt = get().attempt;
      const clip = attempt?.clip;
      if (!clip) return;
      try {
        // THE MAP COMES FIRST: the transport's clock runs on the learner's capture, and the mouth
        // draws the target's track, so the two are joined before the clip starts.
        transport.setTimeMap(learnerTimeMap(attempt?.measurement ?? null, get().spec));
        await transport.playClip(clip);
      } catch (e) {
        set({ phase: "error", error: e instanceof Error ? e.message : String(e) });
      }
    },

    setMicSample: (sample) => {
      set({
        level: sample.level,
        noiseFloor: sample.noiseFloor,
        spectrum: sample.spectrum,
        spectrumRate: sample.sampleRate,
        learner: estimateFormants(sample.spectrum, sample.sampleRate),
      });

      // the voice ended: the recording stops when the learner stops talking
      const now = performance.now();
      if (sample.level > sample.noiseFloor + SPEECH_MARGIN) {
        heardVoice = true;
        quietSince = 0;
      } else if (heardVoice) {
        if (!quietSince) quietSince = now;
        else if (now - quietSince > SILENCE_MS) void get().stopRecording();
      }
    },

    setScorecard: (scorecard) => set({ scorecard }),
  };
});

/**
 * Render the slow rendition in the background, so the SLOW PLAY button has something to play.
 *
 * It is a convenience, not a requirement: if the engine cannot render it, the drill still works
 * and the button simply has nothing to play.
 */
async function primeSlow(word: string, body: BodyMix): Promise<void> {
  try {
    await loadTrack(word, body, SLOW_RATE);
    useStore.setState({ slowReady: true });
  } catch {
    // the slow rendition is optional
  }
}

/**
 * The phones of the word, held open, rendered in the background.
 *
 * The scrubber sounds a phone as soon as the hand reaches it, so the holds have to be ready
 * before the hand arrives — otherwise the first touch of a phone is silent.
 *
 * THEY ARE ASKED FOR AT ONCE: each phone is its own render, and a render is the slowest thing
 * the drill does. One after another, a body's change costs the sum of every phone's render; asked
 * for together, it costs the slowest one.
 */
async function primeHolds(word: string, body: BodyMix, spec: TargetSpec | null): Promise<void> {
  if (!spec) return;
  await Promise.all(spec.phonemes.map((_, index) => loadHold(word, body, index)));
}

/** The neutral articulation to start from: the catalogue's, with the tongue tip at rest. */
function restingNeutralOr(state: DrillState): HumanArtic {
  if (!state.catalog) {
    // the catalogue is loaded before anything is drawn; this is only the shape the type wants
    return {
      jaw: 0.6,
      tbX: 2.9,
      tbY: 6.85,
      ttX: 6.45,
      ttY: 7.3,
      ttCurl: 0,
      root: 0,
      lipAp: 0.7,
      lipProt: 0.2,
      lipWidth: 0.5,
      labiodental: 0,
      velum: -0.15,
      larynx: 0,
      epilarynx: 0,
      ventricular: 0,
      lateral: 0,
      dorsum: 0,
    };
  }
  return restingNeutral(state.catalog);
}
