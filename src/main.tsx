import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { installDevEngine } from "./dev/bridge";
import "./styles.css";
// The drill's design system: the vendored stylesheet carries the tokens, the chrome and the
// screens. It is the app's stylesheet now — the vendor tree is the app's source, not a dependency.
import "../vendor/chimera-vocal-synth/src/ui/styles.css";

const root = document.getElementById("root");
if (!root) throw new Error("no #root element");

/**
 * Put an engine under the drill, then mount it.
 *
 * THE ENGINE COMES FIRST: the drill asks for the catalogue as it starts, so the bridge has to be
 * there before the first call. In the app that bridge is Tauri's own and nothing is loaded; in a
 * browser it is the drill's own Rust core, compiled to WebAssembly
 * ([[lat.md/adr/0008-browser-preview-runs-the-drills-own-core]]).
 *
 * THE CONTAINER IS AN ARGUMENT: the element is found and checked once, at the top level, and the
 * narrowed element is handed in — a check inside this function would be re-read at mount time,
 * and the element is already known to be there.
 */
async function start(container: HTMLElement): Promise<void> {
  try {
    await installDevEngine();
  } catch (error: unknown) {
    ReactDOM.createRoot(container).render(
      <div className="shell-error">
        <h1>Phoneme Coach</h1>
        <p>The engine did not start, so there is nothing to show.</p>
        <pre>{error instanceof Error ? error.message : String(error)}</pre>
      </div>,
    );
    return;
  }

  ReactDOM.createRoot(container).render(
    <React.StrictMode>
      <App />
    </React.StrictMode>,
  );
}

void start(root);
