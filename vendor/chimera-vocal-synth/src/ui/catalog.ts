/**
 * The engine's catalogue, served over IPC.
 *
 * WHY: the catalogue used to be mirrored by hand in TypeScript and the calibrated vowels were
 * imported straight out of the Rust crate's generated JSON — a layering inversion that let the
 * frontend depend on a file inside the vendored tree. The Rust core serves the whole catalogue as
 * one command now (`src-tauri/src/catalog.rs`), so the numbers the frontend draws are the engine's
 * own and cannot drift from them.
 *
 * The catalogue is the one thing the frontend cannot invent: the neutral articulation every
 * articulation starts from, the articulators in the engine's canonical order, the reference vowels
 * of the vowel space, and the calibrated vowels of each body.
 */
import { invoke } from "@tauri-apps/api/core";
import type { Catalog } from "./contract.ts";

/** The catalogue, loaded once per session: it never changes while the app runs. */
let pending: Promise<Catalog> | null = null;

/**
 * The catalogue, over IPC. The promise is kept, so the drill asks the Rust core once however many
 * screens want the vowel space; a failed call is not cached, so a retry after the core is up
 * works.
 */
export function loadCatalog(): Promise<Catalog> {
  if (!pending) {
    pending = invoke<Catalog>("catalog").catch((e: unknown) => {
      pending = null;
      throw e;
    });
  }
  return pending;
}
