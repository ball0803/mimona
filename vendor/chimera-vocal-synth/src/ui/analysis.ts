/**
 * Main-thread acoustic model mirroring the worklet's airway (same topology & node counts, in the
 * engine): geometry frames for drawing, the transfer function and formants for display, and
 * vowel-space interpolation for the vowel map. Never runs inside the audio thread.
 *
 * The geometry comes from the Rust core over Tauri (`src/ui/tauriEngine.ts`) instead of from the
 * WASM engine, so every call answers asynchronously. A draw loop cannot await inside its
 * requestAnimationFrame callback, so each answer is kept in a cache that is refreshed in the
 * background when the articulation moved, and the loop reads the cache. `ready` resolves once the
 * Rust core has built the airway model and answered the first geometry: a component awaits it
 * before its first draw (`useModel` does), so the values below are never asked for too early.
 *
 * THE CONSTANTS COME FROM THE CATALOGUE: the neutral articulation, the articulator keys and the
 * calibrated vowels are the Rust core's (`src-tauri/src/catalog.rs`, read through
 * `src/ui/catalog.ts`), so the frontend holds no copy of the engine's tables and cannot drift
 * from them. The catalogue is a constructor argument, not a module-level constant.
 */
import {
  airwayModel,
  dropAirwayModel,
  airwayFrame,
  airwayAreas,
  airwayTransfer,
  TractMap,
  type AirwayAreas,
  type AirwayModelInfo,
  type TransferFunction,
} from "./tauriEngine.ts";
import type { HumanArtic, HumanBody, HumanFrame } from "../wasm/types.ts";
import type { Catalog, VowelTarget } from "./contract.ts";

import { bodyWeights, type BodyMix } from "./body.ts";

/** Language-specific vowels that the planner sings but the vowel space leaves out: Mandarin's
 *  apical vowels ɿ ʅ and retracted u̠ ʊ̠, and Finnish's calibrated æ̞ u̝ ɑ̠, which would sit on
 *  top of the English u ʊ æ ɑ the map is drawn for.*/
const NOT_ON_THE_MAP = new Set(["ɿ", "ʅ", "u̠", "ʊ̠", "æ̞", "u̝", "ɑ̠"]);

/** How often the geometry is refreshed at most (ms). The IPC channel is shared with the audio, and
 *  the drawing lags by one refresh, which the eye cannot see. */
const REFRESH_MS = 40;

export interface VowelPoint {
  ipa: string;
  example: string;
  F1: number;
  F2: number;
  artic: Partial<HumanArtic>;
}

/**
 * One answer from the Rust core, kept so the drawing code can read it synchronously: the value,
 * the key it answers, and the request in flight. At most one request is in flight and at most one
 * goes out per refresh, so a fast-moving articulation cannot flood the IPC channel; the draw loop
 * asks again on the next frame, which picks up the newer articulation.
 */
class Answer<T> {
  private value: T | null = null;
  private key = "";
  private lastAsk = 0;
  private inflight: Promise<T> | null = null;

  constructor(private readonly ask: (artic: HumanArtic) => Promise<T>) {}

  /** The answer for the articulation: the last one, while a newer one is on its way. */
  get(artic: HumanArtic, key: string): T | null {
    if (this.value === null || this.key !== key) this.refresh(artic, key);
    return this.value;
  }

  /** Put an answer in the cache (the first geometry, fetched when the model was built). */
  seed(value: T, key: string): void {
    this.value = value;
    this.key = key;
  }

  /** Ask the Rust core for the articulation's answer, if it is time and the channel is free. */
  private refresh(artic: HumanArtic, key: string): void {
    if (this.inflight) return;
    const now = Date.now();
    if (this.value !== null && now - this.lastAsk < REFRESH_MS) return;
    this.lastAsk = now;
    const p = this.ask(artic);
    this.inflight = p;
    p.then(
      (v) => {
        this.value = v;
        this.key = key;
        this.inflight = null;
      },
      (e) => {
        this.inflight = null;
        console.error("the vocal tract geometry did not arrive:", e);
      },
    );
  }
}

export class VoiceModel {
  readonly body: BodyMix;
  /** the vowels the vowel space draws; filled when the catalogue arrives (before `ready` settles) */
  vowels: VowelPoint[] = [];
  /**
   * Resolves when the Rust core has built the airway model and answered the first geometry. The
   * model's values below are only there after it: a component awaits this before its first draw.
   */
  readonly ready: Promise<void>;
  /** the engine's catalogue: the neutral articulation, the articulator keys, the vowels */
  private readonly catalog: Catalog;
  private info: AirwayModelInfo | null = null;
  private tractMap: TractMap | null = null;
  private disposed = false;
  private readonly frames: Answer<HumanFrame>;
  private readonly areasAnswer: Answer<AirwayAreas>;
  private readonly transferAnswer: Answer<TransferFunction>;

  constructor(body: BodyMix, sampleRate: number, catalog: Catalog) {
    this.body = body;
    this.catalog = catalog;
    this.frames = new Answer((a) => airwayFrame(this.requireModel(), a));
    this.areasAnswer = new Answer((a) => airwayAreas(this.requireModel(), a));
    this.transferAnswer = new Answer((a) => airwayTransfer(this.requireModel(), a));
    this.ready = this.load(sampleRate);
  }

  /** Build the airway model and fetch the first geometry (the neutral articulation). */
  private async load(sampleRate: number): Promise<void> {
    // the vowel space comes from the catalogue's calibrated vowels, blended by the body's
    // weights (as the engine plans them; the formants are a blend too, close to what this body
    // produces)
    this.vowels = this.vowelSpace();
    const info = await airwayModel(this.body, sampleRate);
    if (this.disposed) {
      // the model was freed while it was being built
      await dropAirwayModel(info).catch((e) => console.error("the airway model was not freed:", e));
      return;
    }
    this.info = info;
    this.tractMap = new TractMap(info.body);
    // the neutral geometry seeds the caches: the drawing has a tract to draw before the
    // component's own articulation arrives, and the first refresh goes out at once
    const neutral = this.catalog.neutral;
    const [frame, areas, transfer] = await Promise.all([
      airwayFrame(info, neutral),
      airwayAreas(info, neutral),
      airwayTransfer(info, neutral),
    ]);
    this.frames.seed(frame, this.frameKey(neutral));
    this.areasAnswer.seed(areas, this.frameKey(neutral));
    this.transferAnswer.seed(transfer, this.transferKey(neutral));
  }

  /**
   * The vowel space the map draws: the catalogue's reference vowels, with the calibrated
   * articulation and formants of this body blended over its weights. The vowel space (chart, pad,
   * readouts) leaves out the Mandarin-only vowels (NOT_ON_THE_MAP); the planner still sings them.
   */
  private vowelSpace(): VowelPoint[] {
    const parts = bodyWeights(this.body)
      .filter(([, w]) => w > 0)
      .map(([n, w]) => ({ w, table: this.catalog.vowelTargets[n] ?? {} }));
    return this.catalog.vowels
      .filter((v) => !NOT_ON_THE_MAP.has(v.ipa) && parts.every((p) => p.table[v.ipa]?.formants.length >= 2))
      .map((v) => {
        const at = (f: (t: VowelTarget) => number | undefined) => {
          let acc = 0, ws = 0;
          for (const p of parts) {
            const x = f(p.table[v.ipa]);
            if (x !== undefined) (acc += p.w * x), (ws += p.w);
          }
          return ws > 0 ? acc / ws : undefined;
        };
        const artic: Partial<HumanArtic> = {};
        for (const k of this.catalog.articKeys) {
          const x = at((t) => t.artic[k]);
          if (x !== undefined) artic[k] = x;
        }
        // the filter above keeps only the vowels every body has two formants for, so the blend has both
        const F1 = at((t) => t.formants[0]) ?? 0;
        const F2 = at((t) => t.formants[1]) ?? 0;
        return { ipa: v.ipa, example: v.example, F1, F2, artic };
      });
  }

  /** The cache key of an articulation: the frame's precision (the WASM engine's key). */
  private frameKey(a: HumanArtic): string {
    return this.catalog.articKeys.map((k) => a[k].toFixed(3)).join(",");
  }

  /** The cache key of an articulation: the transfer function's coarser precision. */
  private transferKey(a: HumanArtic): string {
    return this.catalog.articKeys.map((k) => a[k].toFixed(2)).join(",");
  }

  /** The model's identity, as the Rust core reported it. */
  private requireModel(): AirwayModelInfo {
    if (!this.info) throw new Error("the airway model is not ready: await VoiceModel.ready first");
    return this.info;
  }

  /** the body's dimensions (blended, as the engine builds it) */
  get bodyParams(): HumanBody {
    return this.requireModel().body;
  }

  /** template ↔ body coordinates */
  get tract(): TractMap {
    if (!this.tractMap) throw new Error("the airway model is not ready: await VoiceModel.ready first");
    return this.tractMap;
  }

  /** the pharynx tube's node count */
  get nPh(): number {
    return this.requireModel().nPh;
  }

  /** the oral tube's node count */
  get nOr(): number {
    return this.requireModel().nOr;
  }

  /** Free the Rust core's model; this VoiceModel must not be used afterwards. */
  dispose(): void {
    if (this.disposed) return;
    this.disposed = true;
    const info = this.info;
    this.info = null;
    if (info) void dropAirwayModel(info).catch((e) => console.error("the airway model was not freed:", e));
  }

  /** The articulation the engine's array of coordinates describes, over the catalogue's neutral. */
  articFromArray(arr: ArrayLike<number>): HumanArtic {
    const a = { ...this.catalog.neutral };
    this.catalog.articKeys.forEach((k, i) => (a[k] = arr[i]));
    return a;
  }

  /** The tract frame for an articulation: the last answer, refreshed in the background. */
  frame(a: HumanArtic): HumanFrame {
    const f = this.frames.get(a, this.frameKey(a));
    if (!f) throw new Error("the airway model is not ready: await VoiceModel.ready first");
    return f;
  }

  /** The area function the worklet's airway would get for this articulation (cached on the
   *  frame's key: the WASM engine answered in the call, but a fetch per animation frame over IPC
   *  would be far too much traffic). */
  areas(a: HumanArtic): AirwayAreas {
    const ar = this.areasAnswer.get(a, this.frameKey(a));
    if (!ar) throw new Error("the airway model is not ready: await VoiceModel.ready first");
    return ar;
  }

  /** Transfer function (dB) + formants for an articulation (cached on a coarse key). */
  transfer(a: HumanArtic): TransferFunction {
    const tf = this.transferAnswer.get(a, this.transferKey(a));
    if (!tf) throw new Error("the airway model is not ready: await VoiceModel.ready first");
    return tf;
  }

  /** Blend calibrated vowel articulations for a point in (F1, F2) space (inverse-distance, log Hz). */
  articForFormants(F1: number, F2: number): Partial<HumanArtic> {
    const w: { v: VowelPoint; w: number }[] = this.vowels.map((v) => {
      const d1 = Math.log(F1 / v.F1) * 2.2; // F1 differences are perceptually larger
      const d2 = Math.log(F2 / v.F2);
      const d = Math.hypot(d1, d2);
      return { v, w: 1 / Math.pow(d + 0.02, 3) };
    });
    w.sort((p, q) => q.w - p.w);
    const top = w.slice(0, 4);
    const sum = top.reduce((s, x) => s + x.w, 0);
    const keys = ["tbX", "tbY", "jaw", "lipAp", "lipProt", "lipWidth", "root", "larynx", "ttCurl"] as const;
    const out: Partial<HumanArtic> = {};
    for (const k of keys) {
      let acc = 0;
      for (const { v, w: wi } of top) acc += (v.artic[k] ?? this.catalog.neutral[k]) * wi;
      out[k] = acc / sum;
    }
    return out;
  }

  /** s-position (cm from glottis) of each tract node in the telemetry arrays */
  nodeS(phLen: number, orLen: number): Float64Array {
    const nPh = this.nPh, nOr = this.nOr;
    const s = new Float64Array(nPh + nOr);
    for (let i = 0; i < nPh; i++) s[i] = ((i + 0.5) / nPh) * phLen;
    for (let i = 0; i < nOr; i++) s[nPh + i] = phLen + ((i + 0.5) / nOr) * orLen;
    return s;
  }

  /** s-position of a noise-source branch index (pharynx/oral internal branches) */
  branchS(branch: number, phLen: number, orLen: number): number {
    const m = this.requireModel();
    const ph = m.pharynxBranches, or = m.oralBranches;
    if (branch >= ph.base && branch < ph.base + ph.n - 1) return ((branch - ph.base + 1) / ph.n) * phLen;
    if (branch >= or.base && branch < or.base + or.n - 1) return phLen + ((branch - or.base + 1) / or.n) * orLen;
    if (branch === m.glottisPort) return 0.2;
    return -1;
  }
}
