import { useEffect, useRef } from "react";
import { VoiceModel } from "./analysis.ts";
import { loadCatalog } from "./catalog.ts";
import { useStore } from "./store.ts";
import { bodyKey, type BodyMix } from "./body.ts";
import type { Catalog } from "./contract.ts";

/**
 * The engine's rate. The drill renders the target in the Rust core and the geometry is drawn from
 * the same core, so there is no audio worklet to drop the rate to 32 kHz on a slow device any
 * more: the geometry is always the engine's 48 kHz one.
 */
const SAMPLE_RATE = 48000;

/**
 * Shared main-thread acoustic models, most recent last (rebuilt on body / sample-rate change).
 * A body is continuous, so only the last few are kept; an evicted one is freed in the engine too
 * (components read the current body's model on every render, so none holds an evicted one).
 */
const cache = new Map<string, VoiceModel>();
const KEEP = 8;

export function getModel(body: BodyMix, sampleRate: number, catalog: Catalog): VoiceModel {
  const key = `${bodyKey(body)}@${sampleRate}`;
  let m = cache.get(key);
  if (m) cache.delete(key);
  else m = new VoiceModel(body, sampleRate, catalog);
  cache.set(key, m);
  if (cache.size > KEEP) {
    const [oldest, old] = cache.entries().next().value!;
    cache.delete(oldest);
    old.dispose();
  }
  return m;
}

export function useModel(): React.MutableRefObject<VoiceModel | null> {
  const preview = useStore((s) => s.preview);
  const body = useStore((s) => s.body);
  // the body being previewed is the body on screen: the hand is on the triangle, and the airway
  // follows it at once; the committed body is the one on screen otherwise
  const current = preview ?? body;
  const ref = useRef<VoiceModel | null>(null);
  useEffect(() => {
    let alive = true;
    ref.current = null;
    // the catalogue comes from the Rust core over IPC, and the Rust core builds the airway model
    // over IPC: the model is handed out once it has answered, so a draw loop never sees a model
    // without its geometry
    void loadCatalog().then(
      (catalog) => {
        if (!alive) return;
        const m = getModel(current, SAMPLE_RATE, catalog);
        void m.ready.then(
          () => {
            if (alive) ref.current = m;
          },
          (e) => console.error("the airway model could not be built:", e),
        );
      },
      (e) => console.error("the catalogue could not be loaded:", e),
    );
    return () => {
      alive = false;
    };
  }, [current]);
  return ref;
}
