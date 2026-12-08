# ADR-0007 — The browser preview replays the engine's own per-body renders; only the app renders a continuous body

**Status:** Superseded by ADR-0008

**Context.**

The drill's voice is a continuous body: Chimera blends its three calibrated bodies — male, female,
child — into any point in between, and the learner chooses that point on a triangle. The app
renders the body it is asked for, because the Rust core is the engine and the engine blends.

The **browser preview** is not the app. It is the dev mock (`src/dev/mockIpc.ts`), which answers
the core's commands from fixtures the core dumped, because a plain browser has no Tauri bridge and
therefore no engine. The browser could have an engine of its own: the vendored tree carries
Chimera's own `chimera-wasm` crate, and the `wasm32-unknown-unknown` target is installed.

That route was rejected here, for three reasons.

- **The WASM crate has no offline render.** Its API is the realtime AudioWorklet surface
  (`engine_new`, `engine_render`) plus a JSON dispatch for planning and geometry. There is no
  "render this word to a buffer" entry point, so an offline path would mean re-implementing the
  render loop against the worklet's ABI — and the drill needs *offline* renders, because a target
  is rendered once and then played, scrubbed and measured.
- **ADR-0006 settled the direction.** The frontend gets its geometry from Rust over Tauri, and the
  shipped app carries no WASM at all. A browser-only WASM engine would not put WASM in the shipped
  app, but it would put a second, parallel engine surface in the tree, against a decision that was
  taken to keep exactly one.
- **The mock already has a rule for what it cannot do.** It replays the engine's answers and says
  so rather than inventing one. A body between two calibrated ones is the same kind of gap.

The alternative — dump the fixtures for all three calibrated bodies and let the preview answer a
mix with the nearest body's renders — was chosen instead. The preview then shows three real
voices instead of one, and snaps to the nearest calibrated body in between.

**Decision.**

The browser preview replays the engine's own renders, per calibrated body, and a body between two
of them is answered with the nearest one's renders.

- The fixture dump writes one tree per calibrated body — `fixtures/<body>/{audio,trajectory,geometry}`
  — beside the body-independent catalogue and perception content.
- The mock resolves the mix it is asked for to the nearest calibrated body, using the engine's own
  weights, and serves that body's renders.
- The preview says so: the nearest calibrated voice is what the browser can show, and the
  continuous body is the app's.

**Consequences.**

- **The preview shows three voices, the app shows a continuum.** A learner or reviewer looking at
  the browser sees the triangle move and the nearest calibrated body answer it. This is the
  preview's one honest gap — and it is the gap that leaves the triangle in the preview a control
  without a continuous effect: the body moves, the voice steps.
- **The fixtures grow.** Three bodies instead of one: roughly three times the audio and the
  trajectories. They are deterministic renders and they are what make the preview honest.
- **The mock keeps its own copy of the body's weights.** The app's TypeScript program covers
  `src/` only and the vendored tree has its own typecheck, so the mock cannot import the drill's
  `body.ts`; it carries the same arithmetic and points at the source.
- **The exactness of the app is testable; the exactness of the preview is not.** The app's
  continuous body is proved by the Rust core's own tests — a mixed body's pitch and vowel targets
  lie between the presets'. The preview cannot be held to that, and no gate claims it is.
- **Reopening this costs a day, not an afternoon.** The alternative is a browser-only WASM engine
  with an offline render path of its own — the drill's own Rust core compiled to WASM, so the
  preview and the app answer from the same code. If the preview ever has to be exact, that is the
  work, and it is a new ADR rather than a change to this one.

**Related.**

- [[lat.md/adr/0006-tauri-engine-adapter-over-wasm]] — the engine reaches the frontend over
  Tauri, and the shipped app carries no WASM.
- [[lat.md/architecture/drill-surface]] — where the voice control lives.
- [[lat.md/specs/target-spec]] — the body as the engine's mix.
