import { defineConfig, type Plugin } from "vite";
import react from "@vitejs/plugin-react";
import { createReadStream, existsSync, watch, type FSWatcher } from "node:fs";
import { spawn } from "node:child_process";
import { fileURLToPath } from "node:url";

// The drill lives in the vendored tree; the app mounts it through one named import. The app's
// TypeScript program sees only `src/`, so the import is declared in `src/chimera-ui.d.ts` and
// resolved here — the vendored sources are never typechecked by the app's program, they have
// their own.
const drill = fileURLToPath(
  new URL("./vendor/chimera-vocal-synth/src/ui/drill/DrillApp.tsx", import.meta.url),
);

// The design system's own panels and chips, and the playback transport. The screen uses the
// drill's components so the two templates look like one app, and it plays the engine's audio
// through the transport so the app keeps ONE audio context and ONE master gain.
const ui = fileURLToPath(
  new URL("./vendor/chimera-vocal-synth/src/ui/components/Screen.tsx", import.meta.url),
);
const transport = fileURLToPath(
  new URL("./vendor/chimera-vocal-synth/src/ui/transport.ts", import.meta.url),
);

// The browser's engine, and the dictionary it spells words with. Both are served in development
// only: the packaged app asks the Rust core over Tauri and carries no WebAssembly
// (lat.md/adr/0006-tauri-engine-adapter-over-wasm).
const engine = fileURLToPath(
  new URL("./crates/target/wasm32-unknown-unknown/release/drill_wasm.wasm", import.meta.url),
);
const dictionary = fileURLToPath(
  new URL("./vendor/chimera-vocal-synth/public/data/cmudict.txt.gz", import.meta.url),
);

// The Rust sources the browser's engine is built from. The engine is a build artefact, and a
// build artefact does not change when its source does — so these are watched, and the engine is
// rebuilt when they change. The build output lives in `crates/target`, which is NOT watched: a
// watcher that saw its own output would rebuild for ever.
const coreSources = [
  fileURLToPath(new URL("./crates/drill-core/src", import.meta.url)),
  fileURLToPath(new URL("./crates/drill-wasm/src", import.meta.url)),
];

// The manifests that change what the engine is built from: a dependency or a feature is a
// different engine, so a change to one of them is a change to the engine.
const coreManifests = [
  fileURLToPath(new URL("./crates/Cargo.toml", import.meta.url)),
  fileURLToPath(new URL("./crates/drill-core/Cargo.toml", import.meta.url)),
  fileURLToPath(new URL("./crates/drill-wasm/Cargo.toml", import.meta.url)),
];

/**
 * The browser's engine, served in development.
 *
 * THE ENGINE IS BUILT, NOT SERVED FROM THE SOURCE TREE: it is the drill's Rust core compiled to
 * WebAssembly (`npm run build:wasm`), and the dev server hands it over like any other file.
 */
function enginePlugin(): Plugin {
  return {
    name: "phoneme-coach-engine",
    apply: "serve",
    configureServer(server) {
      server.middlewares.use("/drill.wasm", (_req, res, next) => {
        if (!existsSync(engine)) {
          next();
          return;
        }
        res.setHeader("Content-Type", "application/wasm");
        // A rebuilt engine must reach the browser: the drill asks the engine for commands by
        // name, and an engine that predates a command refuses it.
        res.setHeader("Cache-Control", "no-store");
        createReadStream(engine).pipe(res);
      });
      server.middlewares.use("/cmudict.txt.gz", (_req, res, next) => {
        if (!existsSync(dictionary)) {
          next();
          return;
        }
        res.setHeader("Content-Type", "application/gzip");
        createReadStream(dictionary).pipe(res);
      });
    },
  };
}

/**
 * The engine is rebuilt when the Rust core changes.
 *
 * WHY THE SERVER BUILDS IT: the browser's engine is a build artefact, and a build artefact does
 * not change when its source does. Left alone, a Rust edit leaves the browser holding an engine
 * that predates it, and the drill asks that engine for a command it has never heard of — so the
 * error names a missing command rather than a stale engine, and the fix looks like a change to
 * the drill rather than a rebuild. So the server rebuilds the engine and reloads the page: the
 * reload is what carries the new engine over, because the worker fetches the module once and
 * keeps it.
 */
function engineRebuildPlugin(): Plugin {
  return {
    name: "phoneme-coach-engine-rebuild",
    apply: "serve",
    configureServer(server) {
      let building = false;
      let pending = false;

      const build = (): void => {
        if (building) {
          pending = true;
          return;
        }
        building = true;
        server.config.logger.info("the Rust core changed: rebuilding the engine");
        const child = spawn(
          "cargo",
          [
            "build",
            "--manifest-path",
            "crates/Cargo.toml",
            "-p",
            "drill-wasm",
            "--target",
            "wasm32-unknown-unknown",
            "--release",
          ],
          { cwd: server.config.root, stdio: "inherit" },
        );
        child.on("close", (code) => {
          building = false;
          if (code === 0) {
            server.config.logger.info("the engine is rebuilt: reloading the page");
            server.ws.send({ type: "full-reload" });
          } else {
            server.config.logger.error("the engine did not build");
          }
          if (pending) {
            pending = false;
            build();
          }
        });
      };

      let timer: ReturnType<typeof setTimeout> | null = null;
      const schedule = (): void => {
        if (timer !== null) clearTimeout(timer);
        timer = setTimeout(build, 250);
      };

      const watchers: FSWatcher[] = [];
      for (const dir of coreSources) {
        watchers.push(watch(dir, { recursive: true }, schedule));
      }
      for (const manifest of coreManifests) {
        watchers.push(watch(manifest, schedule));
      }
      server.httpServer?.on("close", () => {
        for (const watcher of watchers) watcher.close();
      });
    },
  };
}

// Tauri serves the frontend on a fixed port in dev and from ../dist in a bundle.
export default defineConfig({
  plugins: [react(), enginePlugin(), engineRebuildPlugin()],
  worker: { format: "es" },
  clearScreen: false,
  resolve: {
    alias: {
      "@chimera/drill": drill,
      "@chimera/ui": ui,
      "@chimera/transport": transport,
    },
    // One React, one ReactDOM, one store. Two copies of React means the hooks in one copy read
    // a different store than the hooks in the other.
    dedupe: ["react", "react-dom", "zustand"],
  },
  server: {
    host: "127.0.0.1",
    port: 1420,
    strictPort: true,
    watch: {
      // The drill is in the vendor tree, so the vendor tree must be watched: it is the app's
      // source now, not a dependency. The Rust crates are not: a rebuild of the engine changes
      // a build artefact, not a source file, and reloading on every `cargo` write would be noise.
      ignored: ["**/src-tauri/**", "**/scoring-service/**", "**/crates/**"],
    },
  },
  envPrefix: ["VITE_", "TAURI_ENV_"],
  build: {
    target: "es2022",
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
  },
});
