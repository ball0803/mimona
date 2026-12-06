import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import { installDevMock } from "./dev/mockIpc";
import "./styles.css";
// The drill's design system: the vendored stylesheet carries the tokens, the chrome and the
// screens. It is the app's stylesheet now — the vendor tree is the app's source, not a dependency.
import "../vendor/chimera-vocal-synth/src/ui/styles.css";

// The browser has no Tauri bridge, so the dev mock answers the Rust core's commands from the
// fixtures the core dumped. In the app there is a real bridge and the mock installs nothing.
installDevMock();

const root = document.getElementById("root");
if (!root) throw new Error("no #root element");

ReactDOM.createRoot(root).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
