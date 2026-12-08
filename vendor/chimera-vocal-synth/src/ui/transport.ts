/**
 * The playback transport: the target's audio, and the playhead that moves with it.
 *
 * WHY A MODULE AND NOT THE STORE: the playhead moves sixty times a second. Putting it in the
 * store would re-render the whole drill sixty times a second, for a number only the mouth
 * drawing reads. So it lives here, beside the audio it is derived from, and the drawing asks it
 * where it is.
 *
 * THE CLOCK IS THE AUDIO'S: the playhead comes from the audio context's own clock, not from a
 * timer. A timer drifts; the audio's clock does not. So the mouth cannot slide away from the
 * sound it is supposed to be making.
 *
 * THE AUDIO IS NEVER RESAMPLED: a slow word is a slow *render*, not the same samples played
 * slower. Resampling is what lowers a voice's pitch, so the browser never does it — the engine
 * renders the slow track and the browser plays it as it is.
 *
 * THE AUDIO IS BUILT ONCE: a track's samples are copied into an `AudioBuffer` the first time it
 * plays and kept for as long as the track is alive. Scrubbing restarts the source at a new
 * place many times a second, and rebuilding a buffer each time would cost more than the sound.
 */
import type { SustainedPhone, Trajectory } from "./contract.ts";
import { BlendSlots, type BlendSlot } from "./blendSlots.ts";

/** The audio context the target's audio is played through. */
let context: AudioContext | null = null;

/** The gain everything plays through: the volume the learner set. */
let master: GainNode | null = null;

/** The source playing now, if any. */
let source: AudioBufferSourceNode | null = null;

/** The gain the source plays through, so a change of place can be faded. */
let env: GainNode | null = null;

/** The audio clock's time when the current source started. */
let startedAt = 0;

/** The track time at `startedAt`. */
let offset = 0;

/** How long the track is (s). */
let duration = 0;

/** How loud it plays. */
let volume = 1;

/** Whether the audio is playing now. */
let playing = false;

/** Whether the playhead is pinned: the learner is scrubbing, so the head stays under the hand. */
let scrubbing = false;

/**
 * How a moment of the transport maps onto the track's own time.
 *
 * WHY: while the learner's own clip plays, the transport's time is the LEARNER's time, and the
 * track the mouth draws is the TARGET's. The map is what joins them: it takes the learner's time
 * and gives back the target's time at the same moment. With no map the transport's time is the
 * track's time, which is the truth when the target itself is playing.
 */
let timeMap: ((t: number) => number) | null = null;

/** What to call when the audio ends. */
let onEnd: (() => void) | null = null;

/** The components told when the playhead moves. */
const listeners = new Set<() => void>();

/** The animation frame that tells the listeners the playhead moved. */
let raf = 0;

/** The rendered audio of each track, kept for as long as the track is alive. */
const buffers = new WeakMap<Trajectory, AudioBuffer>();

/** The built grain of each held phone, kept for as long as the phone is alive. */
const sustains = new WeakMap<SustainedPhone, BuiltSustain>();

/** How many samples of the grain are crossfaded into each other, so the loop does not click. */
const GRAIN_FADE = 64;

/**
 * How long a change of place is faded (s). A hard cut clicks.
 *
 * THE FADE IS LONG ENOUGH TO CROSS ON: the learner drags from one phone to the next, and the two
 * sounds meet in the middle — a change of place is a transition, not a cut.
 */
const CROSSFADE = 0.07;

/**
 * How long the blend's gains are ramped (s). It is short, because the mix follows the hand: the
 * ramp is there to keep the gain from stepping, not to lag behind the hand.
 */
const MIX_SMOOTH = 0.012;

/** A held phone's buffer, and the part of it that loops. */
interface BuiltSustain {
  buffer: AudioBuffer;
  /** where the loop starts (s into the buffer) */
  loopStart: number;
  /** where the loop ends (s into the buffer) */
  loopEnd: number;
  /** where the release after the grain starts (s into the buffer) */
  releaseStart: number;
}

/**
 * The blend's sounds, each keyed by the phone it is sounding.
 *
 * THE KEY IS THE PHONE AND NOT ITS PLACE IN THE MIX: the hand's place decides which phone is
 * under it and which one it is moving towards, and those two swap when the hand crosses a
 * boundary. Keyed by place, the swap tore down the sound that was already playing and started it
 * again — the grain restarted in the middle of the word, and a stop's release clicked a second
 * time on top of the first. Keyed by the phone, the sound that continues goes on sounding, and
 * only the sound the hand has left is faded out.
 */
const slots = new BlendSlots();

/**
 * Told when the playhead moves.
 *
 * The playhead is not in the store — it moves sixty times a second, and the store would re-render
 * the whole drill for a number only a few things read. So the listeners are told instead, and
 * they decide for themselves what to re-render.
 *
 * @returns a function that stops telling this listener
 */
export function onTick(fn: () => void): () => void {
  listeners.add(fn);
  return () => listeners.delete(fn);
}

/** The loop that tells the listeners the playhead moved. */
function tick(): void {
  raf = requestAnimationFrame(tick);
  for (const fn of listeners) fn();
}

/**
 * Tell the listeners the playhead moved, once, without waiting for a frame.
 *
 * The sound ending and the sound being stopped both change where the playhead is, and both stop
 * the frame loop — so the views that follow the playhead would keep the last frame's number and
 * show a position the sound is no longer at.
 */
function announce(): void {
  for (const fn of listeners) fn();
}

/** The audio context, made on first use. */
function audio(): AudioContext {
  context = context ?? new AudioContext();
  return context;
}

/**
 * The gain everything plays through, made on first use.
 *
 * THE MASTER IS WIRED TO THE SPEAKERS HERE, ONCE, WHEN IT IS MADE. A gain node that is never
 * connected to the destination carries sound nowhere: the sources play, the playhead moves, and
 * the learner hears silence. Nothing else in this file touches the destination, so this is the
 * one place the graph has to be closed.
 */
function masterGain(ctx: AudioContext): GainNode {
  if (!master) {
    master = ctx.createGain();
    master.gain.value = volume;
    master.connect(ctx.destination);
  }
  master.gain.value = volume;
  return master;
}

/**
 * Wake the audio context up.
 *
 * A context may only start inside a gesture, so the first thing the learner touches has to wake
 * it. The slider calls this when the hand goes down, before it starts scrubbing.
 */
export function wake(): void {
  const ctx = audio();
  if (ctx.state === "suspended") void ctx.resume();
}

/** Whether the audio is playing now. */
export function isPlaying(): boolean {
  return playing;
}

/** How long the track is (s). */
export function trackDuration(): number {
  return duration;
}

/**
 * The playhead: where in the track the audio is (s).
 *
 * The audio's own clock, so the mouth follows the sound and not the wall. While the learner is
 * scrubbing it is pinned to the position their hand is at, so the mouth holds the articulation of
 * that position instead of running on past it.
 */
export function playhead(): number {
  if (!playing || !context || scrubbing) return offset;
  const elapsed = context.currentTime - startedAt;
  const t = offset + elapsed;
  return t > duration ? duration : t;
}

/**
 * Set how a moment of the transport maps onto the track's own time, or clear the map.
 *
 * The map is what joins the learner's own playback to the target's track: while the learner hears
 * their voice back, the transport's time is the learner's time, and the mouth has to be shown the
 * target's articulation at the matching moment. With no map the transport's time is the track's
 * time, which is the truth when the target itself is playing.
 */
export function setTimeMap(fn: ((t: number) => number) | null): void {
  timeMap = fn;
}

/** The playhead, as the track's own time: the playhead itself when there is no map. */
export function trackTime(): number {
  const t = playhead();
  return timeMap ? timeMap(t) : t;
}

/** The track's samples, copied into an audio buffer once and kept. */
function bufferFor(ctx: AudioContext, trajectory: Trajectory): AudioBuffer {
  const cached = buffers.get(trajectory);
  if (cached) return cached;
  const samples = trajectory.samples;
  const buffer = ctx.createBuffer(1, samples.length, trajectory.sampleRate);
  const channel = buffer.getChannelData(0);
  for (let i = 0; i < samples.length; i++) channel[i] = samples[i] ?? 0;
  buffers.set(trajectory, buffer);
  return buffer;
}

/** Silence the source that is playing, and leave the playhead where it is. */
function silence(): void {
  for (const slot of slots.all()) {
    slot.source.onended = null;
    try {
      slot.source.stop();
    } catch {
      // the source had already stopped; there is nothing to silence
    }
    slot.source.disconnect();
    slot.gain.disconnect();
  }
  slots.clear();
  if (source) {
    source.onended = null;
    try {
      source.stop();
    } catch {
      // the source had already stopped; there is nothing to silence
    }
    source.disconnect();
    source = null;
  }
  if (env) {
    env.disconnect();
    env = null;
  }
}

/**
 * What to call when the audio ends.
 *
 * It is set once, not per playback: a word that is scrubbed and let go ends the same way a word
 * that was played to the end does, and the drill's phase has to follow both.
 */
export function setOnEnd(fn: (() => void) | null): void {
  onEnd = fn;
}

/**
 * Play a track.
 *
 * @param trajectory the track: its samples and its rate
 * @param opts from: where to start (s); volume: how loud (0..1)
 */
export async function play(
  trajectory: Trajectory,
  opts: { from?: number; volume?: number } = {},
): Promise<void> {
  const ctx = audio();
  if (ctx.state === "suspended") await ctx.resume();
  silence();

  const samples = trajectory.samples;
  if (!samples.length) return;

  volume = opts.volume ?? volume;
  duration = samples.length / trajectory.sampleRate;
  const from = Math.max(0, Math.min(duration, opts.from ?? 0));

  const src = ctx.createBufferSource();
  src.buffer = bufferFor(ctx, trajectory);
  const g = ctx.createGain();
  g.gain.value = volume;
  src.connect(g).connect(masterGain(ctx));

  src.onended = () => {
    if (source !== src) return;
    source = null;
    env = null;
    playing = false;
    scrubbing = false;
    offset = 0;
    if (raf) {
      cancelAnimationFrame(raf);
      raf = 0;
    }
    onEnd?.();
    announce();
  };

  src.start(0, from);
  source = src;
  env = g;
  startedAt = ctx.currentTime;
  offset = from;
  playing = true;
  scrubbing = false;
  if (!raf) raf = requestAnimationFrame(tick);
}

/**
 * The blend: the hand's place in the word decides how much of each carrier is sounding.
 *
 * THE BLEND IS THE TRANSITION: the two carriers the hand is between are played together, and the
 * hand's place between them is the mix. So the sound moves from one carrier into the next as the
 * hand moves — it never snaps, and it never sits on one waiting for the next.
 *
 * THE VOICE NEVER STOPS: both carriers sound at once, so there is always a voice under the hand,
 * and the mix is equal-power, so the level does not dip as the hand crosses a boundary.
 *
 * @param lo the carrier under the hand
 * @param hi the carrier it is moving towards, or null when it is the last one
 * @param at where in the word the hand is (s): the playhead is pinned there, so the mouth holds
 * that position's articulation
 */
export function blend(
  lo: SustainedPhone | null,
  hi: SustainedPhone | null,
  mix: number,
  at: number,
  opts: { volume?: number } = {},
): void {
  const ctx = audio();
  if (ctx.state === "suspended") void ctx.resume();
  volume = opts.volume ?? volume;
  const m = Math.max(0, Math.min(1, mix));

  const wanted = new Set<SustainedPhone>();
  if (lo) wanted.add(lo);
  if (hi && hi !== lo) wanted.add(hi);
  slots.prune(wanted, fadeOut);

  const slotLo = lo ? slots.acquire(lo, () => startSlot(lo, ctx)) : null;
  const slotHi = hi && hi !== lo ? slots.acquire(hi, () => startSlot(hi, ctx)) : null;
  setGain(slotLo, equalPower(1 - m));
  setGain(slotHi, equalPower(m));

  offset = at;
  playing = true;
  scrubbing = true;
  if (!raf) raf = requestAnimationFrame(tick);
}

/**
 * A phone's release: the burst at the end of a stop, played once.
 *
 * THE RELEASE IS AN EVENT AND NOT A CARRIER: it is not looped and it is not part of the blend —
 * it is the sound of the stop letting go, heard when the hand arrives at the stop. It rings out
 * on its own, so it is deliberately not tracked among the blend's sounds and not cut short by a
 * later blend.
 */
export function release(phone: SustainedPhone, opts: { volume?: number } = {}): void {
  const ctx = audio();
  if (ctx.state === "suspended") void ctx.resume();
  const loud = opts.volume ?? volume;
  const built = sustainBuffer(ctx, phone);
  if (built.releaseStart >= built.buffer.duration) return;

  const src = ctx.createBufferSource();
  src.buffer = built.buffer;
  const g = ctx.createGain();
  g.gain.value = loud;
  src.connect(g).connect(masterGain(ctx));
  src.onended = () => {
    src.disconnect();
    g.disconnect();
  };
  src.start(0, built.releaseStart);
}

/** A phone's steady sound, playing, at no gain until the mix gives it some. */
function startSlot(phone: SustainedPhone, ctx: AudioContext): BlendSlot {
  const built = sustainBuffer(ctx, phone);
  const src = ctx.createBufferSource();
  src.buffer = built.buffer;
  if (built.loopEnd > built.loopStart) {
    src.loop = true;
    src.loopStart = built.loopStart;
    src.loopEnd = built.loopEnd;
  }
  const g = ctx.createGain();
  g.gain.value = 0;
  src.connect(g).connect(masterGain(ctx));
  src.start(0);

  const slot: BlendSlot = { phone, source: src, gain: g };
  return slot;
}

/** The slot's gain, ramped so the mix follows the hand without a step. */
function setGain(slot: BlendSlot | null, value: number): void {
  if (!slot) return;
  const now = slot.gain.context.currentTime;
  slot.gain.gain.cancelScheduledValues(now);
  slot.gain.gain.setValueAtTime(slot.gain.gain.value, now);
  slot.gain.gain.linearRampToValueAtTime(value * volume, now + MIX_SMOOTH);
}

/** The slot's sound, faded out: a hard cut clicks. */
function fadeOut(slot: BlendSlot): void {
  const now = slot.gain.context.currentTime;
  slot.gain.gain.cancelScheduledValues(now);
  slot.gain.gain.setValueAtTime(slot.gain.gain.value, now);
  slot.gain.gain.linearRampToValueAtTime(0, now + CROSSFADE);
  window.setTimeout(() => {
    try {
      slot.source.stop();
    } catch {
      // the source had already stopped
    }
    slot.source.disconnect();
    slot.gain.disconnect();
  }, CROSSFADE * 1000 + 40);
}

/** The equal-power curve: the two powers sum to one, so the level does not dip in the middle. */
function equalPower(f: number): number {
  return Math.sin((f * Math.PI) / 2);
}

/**
 * The buffer a held phone plays: the grain that goes on sounding, and the release that follows.
 *
 * THE GRAIN IS THE PHONE'S STEADY PART: the transition into the phone and the release at its end
 * are left out, so what goes on sounding is the sound itself and not the phone being articulated
 * again.
 *
 * THE GRAIN IS CUT TO A WHOLE NUMBER OF PITCH PERIODS: a voiced phone's grain is the voice's own
 * waveform, and a loop that does not end where it began is a click. A whole number of periods puts
 * the end and the beginning at the same phase, and the tail is crossfaded into the head so even
 * the waveform's shape is continuous.
 */
function sustainBuffer(ctx: AudioContext, phone: SustainedPhone): BuiltSustain {
  const cached = sustains.get(phone);
  if (cached) return cached;

  const sr = phone.sampleRate;
  const total = phone.samples.length;
  const at = (s: number): number => Math.max(0, Math.min(total, Math.round(s * sr)));
  const start = at(phone.loopStartS);
  let end = at(phone.loopEndS);
  if (phone.f0 > 0) {
    const period = sr / phone.f0;
    const whole = Math.floor((end - start) / period);
    // The trim has to land on a whole sample: a fractional index reads nothing at all, so the
    // release tail and the crossfaded head would both come back as silence.
    if (whole >= 2) end = start + Math.round(whole * period);
  }
  const grainLength = Math.max(0, end - start);
  const fade = Math.min(GRAIN_FADE, Math.floor(grainLength / 8));
  const loopLength = grainLength - fade;

  const buffer = ctx.createBuffer(1, Math.max(1, loopLength + (total - end)), sr);
  const channel = buffer.getChannelData(0);
  for (let i = 0; i < loopLength; i++) {
    const grain = phone.samples[start + i] ?? 0;
    if (i < fade) {
      // the tail crossfaded into the head: the wrap is the waveform continuing
      const tail = phone.samples[end - fade + i] ?? 0;
      const w = i / fade;
      channel[i] = grain * w + tail * (1 - w);
    } else {
      channel[i] = grain;
    }
  }
  for (let i = end; i < total; i++) channel[loopLength + (i - end)] = phone.samples[i] ?? 0;

  const built: BuiltSustain = {
    buffer,
    loopStart: 0,
    loopEnd: loopLength / sr,
    releaseStart: loopLength / sr,
  };
  sustains.set(phone, built);
  return built;
}

/**
 * Let go of the slider: the word plays on from where the hand was, to its end.
 *
 * The scrubbed window stops and a fresh source starts at that place, running to the end of the
 * word. The playhead is released too, so the mouth moves with the word as it plays on.
 */
export function scrubEnd(trajectory: Trajectory, t: number): void {
  const ctx = audio();
  if (ctx.state === "suspended") void ctx.resume();
  if (!trajectory.samples.length) return;

  silence();
  scrubbing = false;

  const buffer = bufferFor(ctx, trajectory);
  duration = buffer.duration;
  const from = Math.max(0, Math.min(duration, t));

  const src = ctx.createBufferSource();
  src.buffer = buffer;
  const g = ctx.createGain();
  const now = ctx.currentTime;
  g.gain.setValueAtTime(0, now);
  g.gain.linearRampToValueAtTime(volume, now + CROSSFADE);
  src.connect(g).connect(masterGain(ctx));

  src.onended = () => {
    if (source !== src) return;
    source = null;
    env = null;
    playing = false;
    offset = 0;
    if (raf) {
      cancelAnimationFrame(raf);
      raf = 0;
    }
    onEnd?.();
    announce();
  };

  src.start(0, from);
  source = src;
  env = g;
  startedAt = now;
  offset = from;
  playing = true;
  if (!raf) raf = requestAnimationFrame(tick);
}

/** Stop the audio and put the playhead back at the start. */
export function stop(): void {
  silence();
  if (raf) {
    cancelAnimationFrame(raf);
    raf = 0;
  }
  playing = false;
  scrubbing = false;
  offset = 0;
  announce();
}

/** Change the volume. The gain node takes it while the audio plays. */
export function setVolume(v: number): void {
  volume = Math.max(0, Math.min(1, v));
  if (master) master.gain.value = volume;
}

/** The volume the audio plays at. */
export function currentVolume(): number {
  return volume;
}

/**
 * Play the learner's own capture back.
 *
 * The clip is the learner's voice, kept in the browser: it is decoded and played through the same
 * gain the target's audio goes through, so the volume the learner set is the volume they hear.
 *
 * IT PLAYS THROUGH THE TRANSPORT, NOT BESIDE IT: the bookkeeping is the same as the target's own
 * playback — the playhead moves, the length is the clip's length, and the mouth reads the playhead
 * — so the learner hears their own voice and sees the target's articulation at the same time.
 */
export async function playClip(clip: Blob, opts: { from?: number } = {}): Promise<void> {
  const ctx = audio();
  if (ctx.state === "suspended") await ctx.resume();
  silence();

  // A CLIP THAT CANNOT BE DECODED IS SAID SO IN PLAIN WORDS: the browser's own message for it
  // talks about a buffer and a codec, which tells a learner nothing about their own voice.
  let buffer: AudioBuffer;
  try {
    buffer = await ctx.decodeAudioData(await clip.arrayBuffer());
  } catch {
    throw new Error("the capture could not be played back");
  }

  const src = ctx.createBufferSource();
  src.buffer = buffer;
  const g = ctx.createGain();
  g.gain.value = volume;
  src.connect(g).connect(masterGain(ctx));

  duration = buffer.duration;
  const from = Math.max(0, Math.min(duration, opts.from ?? 0));

  src.onended = () => {
    if (source !== src) return;
    source = null;
    env = null;
    playing = false;
    scrubbing = false;
    offset = 0;
    if (raf) {
      cancelAnimationFrame(raf);
      raf = 0;
    }
    onEnd?.();
    announce();
  };

  src.start(0, from);
  source = src;
  env = g;
  startedAt = ctx.currentTime;
  offset = from;
  playing = true;
  scrubbing = false;
  if (!raf) raf = requestAnimationFrame(tick);
}
