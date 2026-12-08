# ADR-0008 — The browser preview runs the drill's own core, compiled to WebAssembly

**Status:** Accepted

**Context.**

The drill's voice is a continuous body: Chimera blends its three calibrated bodies — male, female,
child — into any point in between, and the learner chooses that point on a triangle
([[lat.md/architecture/drill-surface]]). The app renders the body it is asked for, because the Rust
core is the engine and the engine blends.

**ADR-0007** decided that the browser preview could not do that. It replayed the engine's dumped
renders, one tree per calibrated body, and a body between two of them was answered with the
nearest one's renders. The consequence was recorded plainly: *"the preview shows three voices, the
app shows a continuum"* — the body moves, the voice steps. The triangle in the preview was a control
without a continuous effect.

ADR-0007 rejected the browser-WASM route for three reasons. Two of them no longer hold, and the
third was answered by doing the work.

- **"The WASM crate has no offline render."** The vendored `chimera-wasm` crate exposes a realtime
  AudioWorklet surface plus a JSON dispatch, and no offline render. But the drill does not need the
  vendored crate's surface: it needs the *drill's* engine, and the drill's engine renders offline by
  construction — `target::render` returns a buffer of samples, and `trajectory::trajectory` returns
  the audio with the mouth that made it. That is the same call the app makes over Tauri.
- **"ADR-0006 settled the direction: the frontend gets its geometry from Rust over Tauri, and the
  shipped app carries no WASM at all."** ADR-0006 is about the *shipped app*. A WASM engine in the
  browser preview is not the shipped app. ADR-0006's own consequence — no `wasm32` build step in the
  app's build — still holds, because the preview's engine is a development-only artefact.
- **"The mock already has a rule for what it cannot do."** The rule was right and it was the reason
  the gap was visible. But a rule for what the preview cannot do is not the same as a preview that
  can do the thing.

What changed underneath is that the drill's engine is no longer inside the Tauri crate. It was
extracted into `crates/drill-core` — the target contract, the trajectory, the geometry, the catalogue
and the exercise runtime, with no Tauri, no filesystem and no SQLite — and `src-tauri` became a thin
wrapper over it. A crate with no host in it compiles to `wasm32-unknown-unknown`. The browser can
therefore run the *same* code the app runs, and the preview's gap was not a limitation of the browser
at all: it was a limitation of where the engine happened to live.

**Decision.**

The browser preview runs the drill's own core, compiled to WebAssembly, and the fixture-replaying
mock is gone.

- `crates/drill-wasm` is a `wasm32-unknown-unknown` `cdylib` that exposes `drill-core` over a raw C
  ABI — `drill_alloc`, `drill_free`, `drill_call`, `drill_result_ptr`, `drill_result_len` — with a
  JSON request (`{"fn": "<command>", ...args}`) and a JSON answer, the same convention the vendored
  Chimera browser crate uses. No wasm-bindgen: the core is a plain Rust crate, and the adapter is
  the only thing that knows about the browser.
- The adapter answers **the app's commands with the app's names and argument shapes** — `catalog`,
  `plan_target`, `render_target`, `word_trajectory`, `word_sustain`, `stimulus_trajectory`,
  `perception_exercises`, `record_exercise_session`, `list_exercise_sessions`, `airway_model`,
  `airway_frame`, `airway_areas`, `airway_transfer`, `drop_airway_model` — so the drill cannot tell
  whether it is talking to Tauri or to the preview.
- `src/dev/bridge.ts` installs the engine under `window.__TAURI_INTERNALS__` **only when there is no
  real bridge**, and only in a development build: `import.meta.env.DEV` is false in a packaged app,
  so the WebAssembly never reaches the shipped bundle and the app keeps its own Tauri engine.
- The dev server builds the engine (`npm run build:wasm`) and serves it, with the CMU dictionary, at
  `/drill.wasm` and `/cmudict.txt.gz`.
- The engine runs in **Web Workers**, not on the page's thread. `src/dev/wasmWorker.ts` is the
  engine in a worker: it loads `/drill.wasm`, fetches and inflates `/cmudict.txt.gz` itself,
  installs the dictionary and answers requests. The reason is the cost of a render. A held phone
  is about a second of voice through a simulated airway, and it takes the best part of a second to
  compute; the browser's JavaScript thread is also the thread that draws the drill, so a render
  there is a **frozen page**. The Tauri app never had this problem — the crate renders in Rust,
  on the thread that answers the IPC message, and the webview's own thread never waits for it —
  and the worker is how the browser gets that same shape.
- `src/dev/wasmEngine.ts` keeps a **pool of six workers** and routes requests over them. A body's
  change is several renders at once: the word's track, and one held phone per phone. One worker
  would do them one after another, so the learner would wait for all of them; the pool does them
  at once, and the wait becomes the slowest render instead of the sum.
- The **airway models do not move between engines**. A model is created in one engine and its id
  is meaningless in another, so the frame, areas and transfer commands for a model go back to the
  engine that made it. Every other command is a pure function of its arguments, and any engine can
  answer it.
- The dumped fixtures and the mock that replayed them are deleted. Nothing replays a render any more:
  every render in the preview is the engine's own.

**Consequences.**

- **(+) The preview shows the continuum, not three voices.** A body between two calibrated ones is
  answered by the engine's own blend, so the triangle is a real control in the browser too. The
  preview's one honest gap — the reason the triangle was a gimmick — is closed.
- **(+) There is one implementation of the engine, not two.** The preview and the app answer from the
  same crate; a fix to the core reaches both. The fixtures could drift from the commands they stood
  in for; the engine cannot.
- **(+) The fixtures, and the mock that served them, are gone** — about 70 MB of dumped audio and
  trajectories, and the dev bridge that replayed them.
- **(+) The ground truth for the frontend's pure logic comes from the engine now.** The scrubber and
  emphasis tests ask the same engine the app asks, so they test the frontend against real renders
  rather than against a snapshot of one.
- **(+) The page keeps drawing while the engine renders.** Moving the engine off the page's thread
  is what removes the freeze; the page's own thread now only asks and draws. Measured on the
  browser preview: a render on the page's thread froze the page for about 950 ms, while with the
  workers the worst gap between two animation frames during the same render is 23–97 ms. The
  preview now has the shape the app has always had — the thread that draws never waits on the
  engine.
- **(+) A body's change waits for the slowest render, not for the sum.** Five held phones render in
  parallel in about 1.4 s, against about 5.5 s when they were rendered one after another.
- **(−) The render is still a wait, and the drill is not instant.** The engine renders in
  WebAssembly at roughly 1.3 times real time; natively it is about 2.6 times real time, so a word
  of about 0.85 s of audio costs about 0.62 s in the browser and about 0.32 s natively. The drill
  renders **offline**, because the ribbon's emphasis is measured off the rendered frames and the
  scrubber needs the whole word's audio and each phone held open; Chimera's own browser app does
  not pay that, because it renders in real time inside an AudioWorklet. The workers remove the
  freeze; they do not remove the cost of the render.
- **(−) The preview needs a Rust toolchain and a `wasm32` target** to build its engine. That is the
  price of the preview being the real thing, and it is a development-only cost.
- **(−) The browser's target has no clock.** `wasm32-unknown-unknown` has no time source, and the
  standard library's clock *panics* there — which in a browser aborts the module. A run recorded in
  the preview therefore carries an empty timestamp, which the core reads as "now"; the app's own
  clock is used everywhere else.
- **(−) The dictionary crosses the boundary as text.** The core takes the CMU dictionary as an
  argument, and the adapter's boundary is JSON, so the browser inflates the gzip itself and hands
  over ~3.3 MB of plain text. A binary boundary would carry the bytes but would not be JSON.
- **(−) The adapter is a second surface to keep in step with the IPC.** A new command in the app has
  to be added to the adapter too. That is the cost of the preview being a separate host, and it is
  paid by one small file rather than by a second engine.

**Related.**

- [[lat.md/adr/0006-tauri-engine-adapter-over-wasm]] — the shipped app carries no WASM; the
  preview's engine is development-only.
- [[lat.md/adr/0007-browser-preview-replays-per-body-renders]] — **superseded by this ADR**; its
  reason for closing the preview's gap no longer holds.
- [[lat.md/architecture/drill-surface]] — where the voice control lives.
- [[lat.md/qa/verification]] — how the preview is driven and what it proves.
