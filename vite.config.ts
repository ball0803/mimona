import { defineConfig, type Plugin } from "vite";
import react from "@vitejs/plugin-react";
import { createReadStream, existsSync, statSync } from "node:fs";
import { join, normalize } from "node:path";
import { fileURLToPath } from "node:url";

// The drill lives in the vendored tree; the app mounts it through one named import. The app's
// TypeScript program sees only `src/`, so the import is declared in `src/chimera-ui.d.ts` and
// resolved here — the vendored sources are never typechecked by the app's program, they have
// their own.
const drill = fileURLToPath(
  new URL("./vendor/chimera-vocal-synth/src/ui/drill/DrillApp.tsx", import.meta.url),
);

const fixtures = fileURLToPath(new URL("./fixtures/", import.meta.url));

/**
 * The browser mock's fixtures, served in development.
 *
 * The fixtures are the Rust core's own answers, dumped by `npm run fixtures`. They live outside
 * `public/` on purpose: `public/` is copied verbatim into the shipped bundle, and the app does
 * not need them — it asks the Rust core for everything.
 */
function fixturesPlugin(): Plugin {
  return {
    name: "phoneme-coach-fixtures",
    apply: "serve",
    configureServer(server) {
      server.middlewares.use("/fixtures", (req, res, next) => {
        const relative = normalize(decodeURIComponent((req.url ?? "").replace(/^\/+/, "")));
        const path = join(fixtures, relative);
        if (!path.startsWith(fixtures) || !existsSync(path) || !statSync(path).isFile()) {
          next();
          return;
        }
        res.setHeader(
          "Content-Type",
          path.endsWith(".json") ? "application/json" : "application/octet-stream",
        );
        createReadStream(path).pipe(res);
      });
    },
  };
}

// Tauri serves the frontend on a fixed port in dev and from ../dist in a bundle.
export default defineConfig({
  plugins: [react(), fixturesPlugin()],
  worker: { format: "es" },
  clearScreen: false,
  resolve: {
    alias: {
      "@chimera/drill": drill,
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
      // source now, not a dependency.
      ignored: ["**/src-tauri/**", "**/scoring-service/**"],
    },
  },
  envPrefix: ["VITE_", "TAURI_ENV_"],
  build: {
    target: "es2022",
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
  },
});
