# Tauri client

The Tauri v2 application: a Rust core driving Chimera's crates, Chimera's own React frontend trimmed to the Speak and Play tab, packaged for Linux and Android from one codebase.

> One Rust core, one React UI, two packaging targets. Behaviour never forks by platform.

## Why Tauri

Settled in [[lat.md/adr/0001-tauri-over-kotlin]]. In short: Chimera's UI is already React + MIT,
so the education surface is a trim rather than a rewrite, and Chimera's core is already Rust, so
the same crate serves the desktop and the phone.

## Rust side

The Tauri Rust crate depends on Chimera's `chimera` crate directly, as a path or git dependency
pinned to commit `bd269c5d13e9dd04c099eec5fff769ccc5f52c43`. There is no release tag upstream,
so the pin is a SHA — see [[lat.md/research/environment]].

The core is used through its public API rather than through the CLI subprocess:

| Need | Chimera API | Purpose |
| --- | --- | --- |
| Plan a word | `plan_utterance`, `PlanOptions.english_speech = true` | phoneme sequence with `t0`, `t1`, `ipa`, `stress` |
| Vowel targets | `vowel_table()`, `vowel_artic(ipa, body)` | F1/F2/F3 and the articulator patch |
| Consonant targets | `PhonemeDef` in the inventory | articulator coords, dominant articulators, constriction area, duration |
| Render audio | `HumanVoice` + `schedule(plan.gestures)` | the 48 kHz target WAV |
| Analyse audio | `estimate_formants`, `power_spectrum_db`, `yin_pitch` | the learner's own measurements, when on-device |

Tauri commands exposed to the frontend are deliberately coarse: `plan_target`, `render_target`,
`word_trajectory`, `sample_rate`, `catalog`, and the five geometry commands (`airway_model`,
`airway_frame`, `airway_areas`, `airway_transfer`, `drop_airway_model`). No command returns a
score — the client never computes one ([[lat.md/architecture/overview]]).

### The trajectory command

`word_trajectory` renders the word once and returns the whole track: the audio, the articulators
at every moment, the vocal-tract geometry those articulators produced, and the voice's own
telemetry — see [[lat.md/specs/target-spec]].

It exists because the mouth has to move with the sound, and a picture of the vocal tract is
expensive to compute. Asking for a frame per animation frame would put a geometry request on the
bridge sixty times a second, which is what [[lat.md/adr/0006-tauri-engine-adapter-over-wasm]] rules out. So the whole track is
computed once, in the same render that makes the audio, and the frontend looks up the frame for
the playhead.

The frames cannot be blended into one another: each articulation's outline has its own number of
points. The nearest frame is the honest answer, and at 30 frames a second it reads as movement.

The command takes an optional `rate`: the speed the word is planned at. It is a time scale and
not a playback rate, so the slow track keeps the word's pitch — see
[[lat.md/specs/target-spec]]. The frontend never resamples the target's audio, because resampling
is what lowers a voice's pitch.

The second command, `word_sustain`, holds one phone of the word open and answers with that
phone's constant sound. It is what the scrubber sounds while the learner's hand is on the slider
— see [[lat.md/specs/target-spec]].

The microphone is captured in the webview through `getUserMedia`, and the attempt is written to
the store — the drill records every attempt and links it to the word it was about
([[lat.md/architecture/store]] → *The drill is what fills the corpus*). The scoring service does
not exist, so the attempt is stored with **no scorecard**: the measurement is real evidence, and
a score without a reference distribution is not a score
([[lat.md/agents/agent-rules]] → *Every score names a measurement and a reference*).

## React side

The frontend is Chimera's, vendored and trimmed:

| Kept | From | Why |
| --- | --- | --- |
| `Spectrogram.tsx` | `src/ui/components/` | target vs learner spectrogram |
| `SpectrumView.tsx` | `src/ui/components/` | spectrum display |
| `VowelMap.tsx` + `VowelPoint` | `src/ui/components/`, `src/ui/analysis.ts` | F1/F2 vowel chart with target and native norm band |
| `AnatomyView.tsx` | `src/ui/components/` | the head in profile and the vocal tract, cropped to the mouth |
| `Screen.tsx`, `Controls.tsx` | `src/ui/components/` | the panel chrome and the input primitives |
| `render/anatomy.ts` | `src/ui/render/` | the tract drawing, the mouth crop and the pressure and airflow overlays |

Removed: the Sing, Beatbox and Bestiary modes, the plugin bridge, the bestiary and creature
visuals, the song and MIDI surface, the DAW-plugin link, the rig playground, the 3D head
(`AnatomyView3D.tsx`, `beams3d.ts`), the body pad, the score view and the action bar. See
[[lat.md/architecture/drill-surface]].

### Where the trimmed frontend lives

The trimmed frontend stays in the vendored tree, at `vendor/chimera-vocal-synth/src/`, and the
app's Vite build points at it.

The vendored checkout is a **git repository of its own**, pinned at
`bd269c5d13e9dd04c099eec5fff769ccc5f52c43`, so the trim shows up as a diff against that commit
rather than as an untracked fork — which is what [[lat.md/architecture/drill-surface]]
requires. The Rust crate under `crates/` is never modified; only `src/` is trimmed.

The app's own `src/` holds the shell that mounts the trimmed frontend, not a copy of it. A copy
would be a second thing to keep in sync with the vendored one.

Because the two trees are separate, the trimmed frontend needs its own typecheck: the app's
`tsconfig.json` includes only the app's `src/`. `npm run lint:all` runs both, so the frontend
that ships cannot drift out of typecheck.

### The boundary between them

The app's TypeScript program covers `src/` only, and with stricter settings than the vendored
tree's own program. So the drill cannot be imported into it: that would pull the vendored sources
into a program they were never written for.

So the app meets the vendored tree through module specifiers, and the two halves meet at them:

| Specifier | The declaration | The resolution |
| --- | --- | --- |
| `@chimera/drill` | `src/chimera-ui.d.ts` | `vendor/chimera-vocal-synth/src/ui/drill/DrillApp.tsx` |
| `@chimera/ui` | `src/chimera-ui.d.ts` | `vendor/chimera-vocal-synth/src/ui/components/Screen.tsx` |
| `@chimera/transport` | `src/chimera-ui.d.ts` | `vendor/chimera-vocal-synth/src/ui/transport.ts` |

`resolve.alias` in `vite.config.ts` maps each one to the vendored file it names. The
declarations live together in one file because the reasoning is the same for all three: the app
names the shape it expects, and the vendored sources keep their own typecheck.

**`@chimera/ui` is the design system's own panels and chips.** The perception surface uses the
vendored `Screen` and `Chip` rather than a second set of rules, so the two exercise templates look
like one app.

**`@chimera/transport` is the one playback path.** The transport holds the app's single
`AudioContext` and its single master gain, so the drill's target audio and the perception
template's stimulus audio are the same sound through the same volume. The perception surface never
makes a context of its own
([[lat.md/architecture/exercise-runtime]] §The surface).

The vendored tree keeps its own `tsconfig.json` and its own program, and `resolve.dedupe` keeps
one copy of React, ReactDOM and Zustand — two copies of React means the hooks in one copy read a
different store than the hooks in the other.

The drill's own contract — the Rust core's types and the scorecard's — lives with the drill, in
`vendor/chimera-vocal-synth/src/ui/contract.ts`, because that is where it is read.

## Audio path

Chimera's browser path renders audio in a WASM engine inside an AudioWorklet. The Tauri path
replaces that with a **native Rust render** into a buffer the frontend hands to an
`AudioContext`. The consequences:

- No WASM copy step, and no `wasm32-unknown-unknown` build in the app. The repository does build
  that target, but only for the development-only browser preview, in `crates/drill-wasm`; it never
  reaches the shipped bundle
  ([[lat.md/adr/0008-browser-preview-runs-the-drills-own-core]]).
- The synthesis cost that the browser pays at 48 kHz becomes native work — the difference
  matters on a phone.
- The app's own renders happen in Rust, on the thread that answers the IPC message, so the
  webview's thread never waits on one. That is the same property the browser preview gets from
  its Web Workers ([[lat.md/adr/0008-browser-preview-runs-the-drills-own-core]]).
- The learner's mic is captured through the WebView's `getUserMedia`, not through a Rust audio
  backend. That keeps one capture path across Linux and Android.

## The engine facade

How the trimmed frontend gets its geometry, and why it is Rust over Tauri rather than WASM.

Chimera's kept visual components draw from `VoiceModel` in `src/ui/analysis.ts`, which calls
five WASM-backed functions in `src/wasm/engine.ts`. That module calls into the WASM engine at
**import time**, so keeping it would mean shipping WASM — which this architecture forbids. The
WASM crate cannot be trimmed to a smaller buildable surface either: its whole non-realtime API
is a single `chimera_call` symbol dispatching on a JSON function name
(`crates/chimera-wasm/src/api.rs`), so any reduction means editing the vendored crate.

So the frontend gets a **Tauri-backed adapter** instead. Rust exposes the same values the
WASM facade returned — the tract model, a frame for an articulation, the constriction areas, the
transfer function and its formant peaks — over `invoke`, and the frontend keeps one module,
`src/ui/tauriEngine.ts`, with the small API the kept components already call. The mapping from
each WASM call to its Rust source is in [[lat.md/adr/0006-tauri-engine-adapter-over-wasm]].

`HumanFrame` and `HumanArtic` serialise as `camelCase`, which is the shape the TypeScript
types already declare, so the Rust side returns values the frontend expects without a
reshaping layer. The engine's runtime telemetry is the same story: `HumanVoice::telemetry()`
writes the fields the worklet used to stream.

The vendored `chimera` crate stays byte-identical to the pinned commit, so the trim is a
frontend-only diff that stays auditable against upstream.

### The geometry commands

What Rust serves the frontend, and the shape of each answer.

| Command | Arguments | Answers |
| --- | --- | --- |
| `airway_model` | `body`, `sampleRate` | the model's id, the body's dimensions, the pharynx and oral node counts, their branch ranges, and the glottis port |
| `airway_frame` | `modelId`, `artic` | the tract frame — the outlines the frontend draws |
| `airway_areas` | `modelId`, `artic` | the constriction areas per node, and the two tube lengths |
| `airway_transfer` | `modelId`, `artic` | 360 log-spaced frequencies from 60 Hz to 8 kHz, the response in dB, and up to five formant peaks |
| `drop_airway_model` | `modelId` | nothing — the model is released |

Tauri converts a command's arguments to camelCase for the frontend, so `modelId` and
`sampleRate` are what the JavaScript passes. A model is built at the engine's oversampled rate,
as the WASM engine built it, and asking for the same body and rate again returns the same
model rather than a second copy.

The `body` argument is the frontend's `BodyMix`, an object of the two weights
(`{ female, child }`); the Rust side also accepts a preset name (`"female"`), but the adapter
sends the weights.

The boundary is covered by a test, not by the unit tests: `src-tauri/src/ipc_tests.rs` drives
these commands through Tauri's own IPC with the camelCase arguments the frontend sends, and
checks the answers against the TypeScript types. Tauri's `test` feature is enabled as a
dev-dependency, so the shipped build compiles `tauri` exactly as before.

### The catalogue command

The engine's constants, served in one call, so the frontend stops mirroring them.

| Command | Arguments | Answers |
| --- | --- | --- |
| `catalog` | none | the neutral articulation, the articulator names, the reference vowels and the calibrated vowel table |

The catalogue is what the WASM facade's `catalog` call answered
([[lat.md/adr/0006-tauri-engine-adapter-over-wasm]]). The frontend mirrored the neutral
articulation, the articulator names and the reference vowels as TypeScript constants, and
imported the calibrated vowels straight out of the Rust crate's generated JSON
(`crates/chimera/src/phonetics/vowelTargets.generated.json`) — a layering inversion that let the
frontend depend on a file inside the vendored tree. The command removes it: the frontend's
`VOWEL_TARGETS` becomes the answer of `catalog`, and the two hand-copied constants become the
engine's own.

`vowelTargets` is keyed by body and then by IPA symbol, and each entry carries the vowel's
*partial* articulation (only the articulators it moves) and its first three formants — the same
three the target contract carries. The reference vowels carry their IPA symbol and an example
word; the per-body reference formants are the engine's calibration input, not something the
frontend draws, so the catalogue leaves them out.

Every value in the answer is read from the upstream API — `anatomy::human::NEUTRAL`,
`anatomy::human::ArticKey::NAMES`, `phonetics::vowel_data::VOWELS` and
`phonetics::planner::vowel_table()` — so the numbers the frontend draws are the engine's own
and cannot drift from them.

## Linux packaging

`tauri build` produces an AppImage and a `.deb` (plus `rpm` via the Tauri bundler config). The
WebKitGTK system dependencies must be present on the target machine; the Tauri Linux build docs
list them. Nothing else is platform-specific.

## Android packaging

Building for Android, and the one permission path that can break the whole platform.

Requires the Tauri CLI's Android targets: `tauri android init` generates the Gradle project, and
`tauri android build` produces an APK/AAB. The toolchain — Android SDK, NDK r27c and JDK 21 — is
installed and verified on this machine; `tauri android build --debug --apk` produced a working
universal debug APK ([[lat.md/research/environment]]).

**Microphone permission is the one real risk.** Tauri added a webview permission handler in
**2.12**: `on_permission_request` on the webview builder, with `PermissionKind` covering camera
and microphone, and Android support through a JNI bridge in `RustWebChromeClient`. Consequences:

- The app must pin **Tauri ≥ 2.12**, or the Android mic path needs a hand-rolled
  `WebChromeClient`.
- `android.permission.RECORD_AUDIO` must be declared in the generated `AndroidManifest.xml`.
  The manifest `tauri android init` generates does **not** declare it — the built APK declares
  only `INTERNET`, `ACCESS_LOCAL_NETWORK` and Tauri's own receiver permission.
- The handler must allow the microphone kind, otherwise the WebView denies `getUserMedia` and
  capture never starts.
- This is verified in [[lat.md/plans/work-plan]] task T1.3, before any scoring work, because a
  broken mic path invalidates everything downstream.

**On Android, the handler does not grant the permission.** `PermissionResponse` has exactly
three variants — `Allow`, `Deny` and `Default` — and the docs on `Allow` state that it is
**not supported for runtime permissions**; the normal Android permission flow is used instead.
So the webview handler is about the *webview's* request, and the OS prompt is a separate step:
the app must declare `RECORD_AUDIO` **and** the WebView must reach the native runtime-permission
request. A handler that returns `Default` lets the platform flow run, which is the correct
behaviour on Android. Returning `Allow` does not skip the OS dialog.

## Storage

SQLite, in the platform's app data directory: attempts, scores, recordings, and per-phone
curriculum progress. No accounts and no sync in v1 ([[lat.md/product/intent]]).

The store is Rust, in the core, and it opens its database lazily on first use, so a machine
that cannot write to its data folder still starts the app and says so when the store is used.
The schema, the append-only rules and the commands are in [[lat.md/architecture/store]].

## Risks

The things most likely to go wrong on this platform, and what we do about them.

| Risk | Mitigation |
| --- | --- |
| Android WebView mic capture fails or is silent | Verify first (T1.3); fall back to a native plugin exposing PCM frames over IPC |
| Tauri's mobile plugin ecosystem is younger than Kotlin's | Keep the plugin surface tiny; the only hard dependency is mic permission |
| Vendored Chimera UI drifts from upstream | Pin the commit; the trim is a documented diff against upstream, not a fork of unknown provenance |
| 48 kHz synthesis on a low-end phone is slow | Cache rendered targets; measure the first render per word |
