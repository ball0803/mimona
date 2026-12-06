# ADR-0006 — The frontend gets its geometry from Rust over Tauri, not from a WASM engine

**Status:** Accepted

**Context.**
The trimmed frontend keeps Chimera's own visual components — `TubeView`, `AnatomyView3D`,
`VowelMap`, `SpectrumView`, `ScoreView`, `Spectrogram`. Each of them draws from `VoiceModel`
in `src/ui/analysis.ts`, and `VoiceModel` calls five WASM-backed functions exported by
`src/wasm/engine.ts`: `airwayModel`, `dropAirwayModel`, `airwayFrame`, `airwayAreas` and
`airwayTransfer`. `src/wasm/engine.ts` calls into the WASM module **at module import time**
(a `call<Catalog>("catalog")`), so any surviving import of it drags the whole engine in.

That collides with the Tauri decision. The app renders natively through the `chimera` Rust
crate, so the shipped app is meant to carry **no WASM at all**
([[lat.md/architecture/tauri-client]]) — and the `wasm32-unknown-unknown` target would be
dead weight on a phone.

The obvious fix — keep a smaller WASM surface — turns out not to exist. The WASM crate exposes
its non-realtime API as a **single** `#[no_mangle] extern "C" fn chimera_call` that dispatches
on a JSON `fn` name (`crates/chimera-wasm/src/api.rs`). There is no smaller buildable subset to
keep: trimming the WASM surface would mean editing the vendored crate, which the pin forbids.

So the question is whether Rust can supply every value the kept components need. It can, and
each mapping is a thin wrapper over a public Rust API:

| Frontend needs | WASM call | Rust source |
| --- | --- | --- |
| tract model for a body | `model` | `HumanAirway::new(fs, body)` |
| frame for an articulation | `frame` | `HumanVocalTract::compute_new(&artic)` |
| constriction areas | `apply` | `HumanAirway::apply(&artic, 0.0)`, then `ph_areas` / `or_areas` |
| transfer function and formants | `transfer` | `AirwayNetwork::linear_elements()` + `transfer_function()` + `find_peaks()` |
| rest tip | `restTip` | `anatomy::human::rest_tip()` |
| IPA segmentation | `tokenizeIpa` | `phonetics::ipa::tokenize_ipa()` |
| utterance plan | `planPhrases` | `phonetics::planner::plan_phrases()` |
| vowel table and targets | `catalog` | `planner::vowel_table()`, `phonetics::vowel_data::VOWELS` |

`HumanFrame` and `HumanArtic` serialise with `rename_all = "camelCase"`, which is exactly the
shape the TypeScript types declare — so the Rust side can return the values the frontend
already expects, with no reshaping layer.

The engine's own runtime telemetry has the same property: `HumanVoice::telemetry()` writes the
same fields the worklet streams (`artic`, `ph_areas`, `or_areas`, `pressure_rms`, `flow`,
`glottal_area`, `f0`, `voicing`, `gate`, `clock`).

**Decision.**
We will replace the WASM facade with a **Tauri-backed adapter** and keep the vendored crate
unmodified.

- The Rust core gains commands that return the geometry and telemetry the kept components
  draw: a per-body airway model, a frame and its areas for a given articulation, and the
  transfer function with its formant peaks.
- The frontend keeps one module, `src/ui/tauriEngine.ts`, exposing the same small API the kept
  components already call. It talks to Rust over `invoke` instead of to WASM over `call`.
- The vendored `chimera` crate stays byte-identical to the pinned commit. The trim is a change
  to the **frontend** only, and stays auditable as a diff against upstream
  ([[lat.md/architecture/drill-surface]]).
- The adapter is asynchronous. `VoiceModel`'s WASM calls were synchronous, so the adapter's
  async surface is confined to the component boundary: a component awaits the values it needs
  before it draws, rather than reading a synchronously-populated cache.

**Consequences.**
- (+) The shipped app carries no WASM, no `wasm32-unknown-unknown` build step, and no
  `wasm` file in the bundle. On a phone that is a real saving, and it removes a whole class of
  "the engine failed to load" failure mode.
- (+) The geometry the learner sees is computed by the same Rust code that produced the audio
  they are hearing, so the picture and the sound cannot disagree.
- (+) The vendored crate is untouched, so `git diff` against the pinned commit is a complete
  and honest record of the trim.
- (−) The frontend needs a rewritten engine facade instead of a deleted one. This is real work:
  every kept component's dependency on the synchronous WASM facade has to be re-pointed at an
  async Tauri adapter.
- (−) Rust must expose the tract geometry as serialisable data. That means a command surface
  for `HumanFrame` and the transfer function, which the browser path never needed because
  WASM returned them in place.
- (−) A per-frame geometry fetch over IPC is more expensive than a WASM call in the same
  process. The frames needed are the target's and the learner's, not a free-running
  synthesiser's, so the count is bounded by the drill loop — but the adapter must not be
  called per animation frame on a phone.
