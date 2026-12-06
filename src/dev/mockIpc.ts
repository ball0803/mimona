/**
 * The dev mock: the Rust core's answers, served in a plain browser.
 *
 * WHY: the app is a Tauri app. The frontend talks to the Rust core over IPC, and in a plain
 * browser there is no bridge — so the drill cannot load a catalogue, plan a word or draw a vocal
 * tract, and therefore cannot be looked at. The mock answers the same commands from the fixtures
 * the Rust core dumped (`npm run fixtures`), so what is on the screen is the engine's own data:
 * the real catalogue, the real plan, the real geometry, the real audio.
 *
 * WHAT IT IS NOT: a second implementation of the core. It replays answers the engine produced.
 * The one thing it cannot do is compute geometry for an articulation that was not dumped, so it
 * serves the nearest one it has.
 *
 * IN THE APP: the mock installs itself only when there is no real bridge, so the shipped app
 * never sees it and never talks to it.
 */

declare global {
  interface Window {
    __TAURI_INTERNALS__?: {
      invoke: (cmd: string, args?: Record<string, unknown>, options?: unknown) => Promise<unknown>;
    };
  }
}

interface CatalogFixture {
  neutral: Record<string, number>;
  articKeys: string[];
  vowels: { ipa: string; example: string }[];
  vowelTargets: Record<string, Record<string, { artic: Record<string, number>; formants: number[] }>>;
}

interface ModelFixture {
  model: number;
  body: Record<string, number>;
  nPh: number;
  nOr: number;
  pharynxBranches: { base: number; n: number };
  oralBranches: { base: number; n: number };
  glottisPort: number;
}

interface PhonemeFixture {
  ipa: string;
  t0: number;
  t1: number;
  stress: number | null;
  kind: string;
  targets: {
    dominant: string[];
    areaCm2: number | null;
    formantsHz: number[];
    artic: Record<string, number>;
  };
  durationTargetS: number | null;
}

interface SpecFixture {
  version: number;
  word: string;
  body: string;
  focus: string | null;
  sampleRate: number;
  totalDurationS: number;
  phonemes: PhonemeFixture[];
}

interface ItemFixture {
  word: string;
  focus: string;
  body: string;
  spec: SpecFixture;
  sampleRate: number;
  articKey: string;
}

interface GeometryFixture {
  frame: unknown;
  areas: unknown;
  transfer: unknown;
}

interface TrackFixture {
  spec: SpecFixture;
  rate: number;
  frames: unknown[];
}

/** One phone of a word, held open, as the fixture dump wrote it. */
interface SustainFixture {
  ipa: string;
  kind: string;
  f0: number;
  durationS: number;
  entryS: number;
  loopStartS: number;
  loopEndS: number;
  sampleRate: number;
  file: string;
}

interface Fixtures {
  catalog: CatalogFixture;
  model: ModelFixture;
  items: ItemFixture[];
  keys: string[];
  geometry: Map<string, GeometryFixture>;
}

let loading: Promise<Fixtures> | null = null;

async function getJson<T>(path: string): Promise<T> {
  const response = await fetch(path);
  if (!response.ok) throw new Error(`${path}: ${response.status}`);
  return (await response.json()) as T;
}

/** The fixtures, loaded once. */
function fixtures(): Promise<Fixtures> {
  loading = loading ?? Promise.all([
    getJson<CatalogFixture>("/fixtures/catalog.json"),
    getJson<ModelFixture>("/fixtures/model.json"),
    getJson<ItemFixture[]>("/fixtures/targets.json"),
    getJson<string[]>("/fixtures/geometry/index.json"),
  ]).then(([catalog, model, items, keys]) => ({
    catalog,
    model,
    items,
    keys: [...new Set(keys)],
    geometry: new Map<string, GeometryFixture>(),
  }));
  return loading;
}

/** The item for a word. */
function itemFor(items: ItemFixture[], word: string): ItemFixture | undefined {
  return items.find((i) => i.word === word);
}

/** The cache key of an articulation: the articulators in the engine's order, to three decimals. */
function articKey(artic: Record<string, number>, keys: string[]): string {
  return keys.map((k) => (artic[k] ?? 0).toFixed(3)).join(",");
}

/** The dumped articulation nearest the one asked for. */
function nearestKey(wanted: string, keys: string[]): string | undefined {
  if (keys.includes(wanted)) return wanted;
  const want = wanted.split(",").map(Number);
  let best: string | undefined;
  let bestDistance = Infinity;
  for (const key of keys) {
    const have = key.split(",").map(Number);
    let distance = 0;
    for (let i = 0; i < Math.max(want.length, have.length); i++) {
      const x = (want[i] ?? 0) - (have[i] ?? 0);
      distance += x * x;
    }
    if (distance < bestDistance) {
      bestDistance = distance;
      best = key;
    }
  }
  return best;
}

/** The geometry for an articulation: the nearest one that was dumped. */
async function geometryFor(fx: Fixtures, artic: Record<string, number>): Promise<GeometryFixture> {
  const wanted = articKey(artic, fx.catalog.articKeys);
  const key = nearestKey(wanted, fx.keys);
  if (!key) throw new Error("no geometry was dumped");
  const cached = fx.geometry.get(key);
  if (cached) return cached;
  const geometry = await getJson<GeometryFixture>(`/fixtures/geometry/${encodeURIComponent(key)}.json`);
  fx.geometry.set(key, geometry);
  return geometry;
}

/** The target's audio: the engine's render, as raw floats. */
async function audioFor(word: string, suffix: string): Promise<number[]> {
  const response = await fetch(`/fixtures/audio/${encodeURIComponent(word)}${suffix}.f32`);
  if (!response.ok) return [];
  const buffer = await response.arrayBuffer();
  return Array.from(new Float32Array(buffer));
}

/**
 * The word's whole track: the mouth's frames, moment by moment, and the audio beside them.
 *
 * The same track the Rust core answers with — the frames are the engine's own geometry for the
 * articulations that were sounding, so the mock's mouth moves exactly as the app's does.
 *
 * THE RATE PICKS THE TRACK: only the word as planned and the word at half speed were dumped, so
 * a rate between them is answered with the nearer one. The mock says so rather than inventing a
 * track it cannot have — the same rule it follows for the geometry it did not dump.
 */
async function trajectoryFor(word: string, rate: number): Promise<unknown> {
  const suffix = rate < 1 ? ".slow" : "";
  const track = await getJson<TrackFixture>(
    `/fixtures/trajectory/${encodeURIComponent(word)}${suffix}.json`,
  );
  return {
    spec: track.spec,
    samples: await audioFor(word, suffix),
    sampleRate: 48000,
    rate: track.rate,
    frames: track.frames,
  };
}

/**
 * One phone of the word, held open: the constant sound of that position.
 *
 * THE MOCK SERVES THE ENGINE'S OWN HOLDS: the drill's scrubber holds a phone open rather than
 * playing a slice of the word again, and the mock has no engine of its own — so the engine's
 * holds were dumped beside the word's track.
 */
async function sustainFor(word: string, index: number): Promise<unknown> {
  const held = await getJson<SustainFixture[]>(
    `/fixtures/trajectory/${encodeURIComponent(word)}.sustain.json`,
  );
  const phone = held[index];
  if (!phone) throw new Error(`the word ${word} has no held phone ${index}`);
  const response = await fetch(`/fixtures/audio/${encodeURIComponent(phone.file)}`);
  const samples = response.ok ? Array.from(new Float32Array(await response.arrayBuffer())) : [];
  return {
    ipa: phone.ipa,
    kind: phone.kind,
    f0: phone.f0,
    durationS: phone.durationS,
    entryS: phone.entryS,
    loopStartS: phone.loopStartS,
    loopEndS: phone.loopEndS,
    samples,
    sampleRate: phone.sampleRate,
  };
}

/** Answer a command the way the Rust core would. */
async function mockInvoke(cmd: string, args: Record<string, unknown> = {}): Promise<unknown> {
  const fx = await fixtures();
  const word = typeof args.word === "string" ? args.word : "";

  switch (cmd) {
    case "catalog":
      return fx.catalog;
    case "sample_rate":
      return 48000;
    case "plan_target": {
      const item = itemFor(fx.items, word);
      if (!item) throw new Error(`no fixture for the word ${word}`);
      return item.spec;
    }
    case "render_target": {
      const item = itemFor(fx.items, word);
      if (!item) throw new Error(`no fixture for the word ${word}`);
      return {
        spec: item.spec,
        samples: await audioFor(item.word, ""),
        sampleRate: item.sampleRate,
      };
    }
    case "word_trajectory": {
      const item = itemFor(fx.items, word);
      if (!item) throw new Error(`no fixture for the word ${word}`);
      const rate = typeof args.rate === "number" ? args.rate : 1;
      return trajectoryFor(item.word, rate);
    }
    case "word_sustain": {
      const item = itemFor(fx.items, word);
      if (!item) throw new Error(`no fixture for the word ${word}`);
      const index = typeof args.phoneIndex === "number" ? args.phoneIndex : 0;
      return sustainFor(item.word, index);
    }
    case "airway_model":
      return fx.model;
    case "airway_frame":
      return (await geometryFor(fx, (args.artic ?? {}) as Record<string, number>)).frame;
    case "airway_areas":
      return (await geometryFor(fx, (args.artic ?? {}) as Record<string, number>)).areas;
    case "airway_transfer":
      return (await geometryFor(fx, (args.artic ?? {}) as Record<string, number>)).transfer;
    case "drop_airway_model":
      return undefined;
    default:
      throw new Error(`the mock has no command "${cmd}"`);
  }
}

/**
 * Install the mock, if there is no real bridge.
 *
 * Called once, before the drill mounts: the drill asks for the catalogue as it starts, so the
 * bridge has to be there before the first call.
 */
export function installDevMock(): void {
  if (window.__TAURI_INTERNALS__) return;
  window.__TAURI_INTERNALS__ = { invoke: mockInvoke };
  console.info("phoneme-coach: the dev mock is answering the Rust core's commands");
}
