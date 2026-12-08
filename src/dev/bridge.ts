/// <reference types="vite/client" />
/**
 * The bridge the drill talks to, when there is no Tauri one.
 *
 * IN THE APP: the Tauri bridge is already there, and this returns without loading anything.
 *
 * IN A BROWSER: the dev engine is loaded — the drill's own Rust core, compiled to WebAssembly —
 * and it answers the same commands the app's bridge answers.
 *
 * THE PRODUCTION BUILD DROPS THE ENGINE: `import.meta.env.DEV` is false in a packaged app, so
 * the dynamic import below is dead code and the WebAssembly never reaches the bundle
 * ([[lat.md/adr/0006-tauri-engine-adapter-over-wasm]]).
 */

declare global {
  interface Window {
    __TAURI_INTERNALS__?: {
      invoke: (cmd: string, args?: Record<string, unknown>, options?: unknown) => Promise<unknown>;
    };
  }
}

/** Put an engine under the drill, if the drill has no bridge of its own. */
export async function installDevEngine(): Promise<void> {
  if (window.__TAURI_INTERNALS__) return;
  if (!import.meta.env.DEV) {
    throw new Error("the browser needs the dev engine, and a packaged app has the real one");
  }
  const { installWasmEngine } = await import("./wasmEngine");
  await installWasmEngine();
}
