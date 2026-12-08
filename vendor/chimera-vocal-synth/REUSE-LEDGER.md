# Reuse ledger

Every file kept from upstream Chimera, and what changed in it. The trim is a diff against the
pinned commit `bd269c5d13e9dd04c099eec5fff769ccc5f52c43` of
`https://github.com/jamesondh/chimera-vocal-synth`, not a fork of unknown provenance.

> Update this file in the same commit as any change to a file listed here. A kept file with no
> entry here is a bug in the ledger, not an exception.

## What the tree is now

The vendored Chimera was a physical-model voice synthesiser: a Rust engine in an AudioWorklet with
Play / Speak / Sing / Bestiary / Beatbox over it. Phoneme Coach keeps the drill's half of it — the
vocal tract drawing, the vowel space, the spectrum views and the design system — and takes
everything else from the app's Rust core over Tauri IPC. The tree therefore carries **no WASM, no
audio worklet, no plugin bridge and no 3D head**: the geometry comes from the Rust core
(`airway_model`, `airway_frame`, `airway_areas`, `airway_transfer`) and the constants come from the
catalogue command (`catalog`). The WASM the browser preview uses is built outside this tree, in
`crates/drill-wasm`, and is development-only: the packaged app keeps its Tauri engine and ships no
WebAssembly.

## How to audit the trim

From the app root (`phoneme-coach/`):

```bash
npm run typecheck:frontend          # tsc --noEmit --project vendor/chimera-vocal-synth/tsconfig.json
```

From the vendored tree:

```bash
cd vendor/chimera-vocal-synth
grep -rn "from \".*wasm/engine.ts\"\|from \".*audio/AudioEngine.ts\"\|from \".*audio/pluginBridge.ts\"\|from \"three\"" src/
```

The grep is empty when the parallel UI agent has re-pointed the components it owns. What it still
lists today is only that agent's files:

```
src/ui/components/AnatomyView.tsx   import { engine } from "../../audio/AudioEngine.ts";
src/ui/components/ResizeGrip.tsx    import { grip } from "../../audio/pluginBridge.ts";
src/ui/components/Spectrogram.tsx   import { engine } from "../../audio/AudioEngine.ts";
src/ui/components/SpectrumView.tsx  import { engine } from "../../audio/AudioEngine.ts";
src/ui/components/TubeView.tsx      import { engine } from "../../audio/AudioEngine.ts";
src/ui/components/VowelMap.tsx      import { engine } from "../../audio/AudioEngine.ts";
```

A wider grep (`grep -rn "three\|wasm/engine\|AudioEngine" src/`) is **not** empty and is not meant
to be: the word "three" survives in English prose and in a CSS class name of files nobody may
touch (`src/ui/render/anatomy.ts`, `src/ui/styles.css`, `src/ui/subScores.ts`,
`src/wasm/types.ts`), and `src/ui/tauriEngine.ts` names the deleted WASM facade in its header
comment. The test that matters is that no file *imports* three.js, the WASM engine, the audio
engine or the plugin bridge — which is the grep above.

The `chimera` Rust crate is **not** modified. Only `src/` — the frontend — is trimmed, plus the
vendored `tsconfig.json` and `package.json`.

## Kept files

The files that survive the trim, and the change each one carries.

| Upstream path | Change | Why |
| --- | --- | --- |
| `src/ui/tauriEngine.ts` | **changed** — the crate's generated JSON and the `NEUTRAL`, `ARTIC_KEYS`, `VOWELS`, `VOWEL_TARGETS`, `VowelTarget` constants are gone; what is left is the IPC geometry facade and the pure maths | the catalogue command serves all of it now (`src-tauri/src/catalog.rs`) |
| `src/ui/analysis.ts` | **changed** — `VoiceModel` takes the catalogue as a constructor argument, computes the vowel space in `load()`, and derives the cache keys from `catalog.articKeys` | the constants are the engine's, not the frontend's copy |
| `src/ui/useModel.ts` | **changed** — `getModel(body, sampleRate, catalog)`; `useModel()` reads the body being **previewed** from the drill store, or the body itself when nothing is being previewed, and the catalogue from `loadCatalog()`; the sample rate is the constant 48 kHz | no audio worklet any more, so nothing can drop to 32 kHz; and the mouth follows the body under the learner's hand while it is being chosen |
| `src/ui/store.ts` | **changed** — the store holds the track instead of a bare render, and the playhead lives outside it; the speed is the rate the track was **rendered** at, every rendered track is cached by word, body and rate, and the store carries the actions that scrub the word. The scrub asks a **scrub plan** for the carriers to blend and for the closure the hand has just arrived at, and a stop's release is fired as a one-shot event on that arrival. The voice is a **continuous body**: the store holds the body's mix, and the track, the held phones and the scrub plan are cached by that mix, so two bodies never share a render. `setWord` now takes the **plan before the render**: it asks for `plan_target`, adopts it — the phone timeline, the focus phone's articulation, the mouth's resting shape — and only then renders the track, so the drill shows the new body at once and the voice follows the render. The drill no longer blanks itself when a target is already on screen, because a body change is a re-render, not a new target. The held phones are asked for **at once** (`Promise.all` in `primeHolds`) rather than one after another. A measured attempt is also **written to the app's store**: `stopRecording` hands the word, the focus, the body, the target's version, the engine's own reading and the learner's WAV to the app's helper (`src/dictionary/attemptWriter.ts`, imported across the tree boundary) and the write is not awaited, so a store that cannot be reached never takes the drill down | the playhead moves sixty times a second; the store would re-render the whole drill for a number only the drawing reads. The speed is a render, not a playback rate, so a slow word keeps its pitch. The release is an event and not a carrier, because a stop's own sound is its closure. The plan is free next to the render, so waiting for it before showing the body would be a wait with nothing to show for it ([[lat.md/specs/target-spec]]) |
| `src/ui/body.ts` | **changed** — one line: the drill re-exports `BodyName` for its own callers. The presets, the blend, the labels and the body key are upstream's | the drill's voice is a continuous body again, so the triangle's own helpers are used as they are |
| `src/ui/components/BodyPad.tsx` | unchanged | the body's triangle pad, byte for byte: the drill's voice is a continuous body again, so the pad is upstream's own file. It drags a point between male, female and child, shows the body while the hand is on it and commits it when the hand lets go |
| `src/ui/colors.ts` | **changed** — a yellow for the sounds the learner did not make | amber means "the sound" everywhere else, so the off flag needs its own colour |
| `src/ui/render/anatomy.ts` | **changed** — the mouth crop, the crop-aware drawing, and the larynx left out of the mouth view | a screen that asks a learner to move their mouth shows the mouth |
| `src/ui/components/AnatomyView.tsx` | **changed** — it draws the track's frame and telemetry while the sound plays, and takes the readings from the store; at rest it draws at a slow frame rate instead of every frame, and not at all when scrolled out of view | the mouth has to move with the sound, and the frames come from the track; the face still blinks when nothing else happens, so it is slowed rather than stopped |
| `src/ui/components/VowelMap.tsx` | **changed** — the marker's reference is the model's own table | the norms are the scoring service's business |
| `src/ui/useCanvas.ts` | unchanged | the canvas helper |
| `src/ui/usePhosphor.ts` | **changed** — the effect returns early when the canvas is not mounted yet, instead of reading a null ref; the loop now draws only while a frame can show something new, asks `frameGate.ts` whether that is so, stops asking for frames at rest, and does not draw a canvas scrolled out of view | a component that renders nothing on its first pass has no canvas to draw on; measured on the drill at rest, every canvas repainting an unchanged picture cost about 400 ms of main-thread time a second — 41% of one core |
| `src/ui/mouthWords.ts` | unchanged | the mouth-shape words |
| `src/ui/styles.css` | **changed** — a `--yellow` token in `:root`, next to the amber | the drill's CSS may not hardcode a colour, and the attempt panel needs the colour of a sound that was not made — the one `colors.ts` already had and the stylesheet did not |
| `src/ui/render/vector.ts`, `geom.ts`, `readouts.ts`, `profile.ts` | unchanged | the 2D canvas renderers |
| `src/ui/components/Screen.tsx`, `Controls.tsx`, `Encoder.tsx`, `SpectrumView.tsx` | unchanged | they are the drill's panels |
| `src/ui/components/Spectrogram.tsx` | **changed** — it tells the phosphor loop that it is still awake while it holds slices or the microphone is open | the waterfall scrolls with the clock, so it cannot simply stop at rest like the still panels |
| `src/wasm/types.ts` | unchanged | types only, erased at build time — no WASM |
| `src/worklet/protocol.ts` | unchanged | types only; the kept renderers' signatures use `TelemetryMessage` |

## New files

The files this project adds to the vendored tree, and why they are not upstream.

| Path | Why |
| --- | --- |
| `src/ui/tauriEngine.ts` | the adapter that replaces the WASM facade — [[lat.md/adr/0006-tauri-engine-adapter-over-wasm]] |
| `src/ui/contract.ts` | the drill's contracts with the Rust core and the scoring service: the target, the trajectory, the catalogue and the scorecard |
| `src/ui/catalog.ts` | the catalogue over IPC |
| `src/ui/artic.ts` | the articulation helpers: the neutral with the tongue tip at rest, and the sparse patches the plan gives |
| `src/ui/mic.ts` | the microphone: the level, the room's noise floor, the spectrum, and the capture the learner hears back |
| `src/ui/items.ts` | the drill's items — the word and the phone to drill |
| `src/ui/subScores.ts` | the sub-score texts |
| `src/ui/trajectory.ts` | the track prepared for drawing: the frames, the telemetry as typed arrays, and the lookup for a moment in it |
| `src/ui/transport.ts` | the playback transport: the audio, the playhead that moves with the audio's own clock, the cached audio buffer, and the hold — a phone's steady sound on a loop, cut to a whole number of pitch periods and crossfaded so the loop does not click. It never resamples: a slow word is a slow render, not the same samples played slower, and a held phone is the engine's own render too. The blend's sounds are keyed by the phone they are sounding, and a stop's release is a separate one-shot that rings out on its own. A sound that continues must not restart when the hand crosses a boundary, and a release is an event rather than a carrier ([[lat.md/specs/target-spec]]). **Changed** — a clip that cannot be decoded is refused in plain words instead of letting the browser's own message through, which talked about a buffer and a codec and told the learner nothing about their own voice |
| `src/ui/emphasis.ts` | the word's emphasis, measured off the engine's own render: each phone's loudness and pitch under it, and the level and pitch curves over the word. Pure arithmetic over the trajectory's frames, so it can be checked against the engine's own answers without a sound |
| `src/ui/scrub.ts` | the scrub plan: which phones of a word carry the voice, which are closures, and the windows the carriers cross over in — pure arithmetic over the plan's own timings and the holds' own samples, so it can be checked against the engine's own answers without a sound |
| `src/ui/blendSlots.ts` | the blend's sounds, keyed by the phone each one is sounding, so a sound that continues keeps its source and only the sound the hand has left is faded out |
| `src/ui/attempt.ts` | what the learner said, measured against the model's own target for that vowel — and, for a body between the calibrated ones, against the blend of them. **Changed** — a capture with no samples in it holds no clip: a WAV with no audio in it is a file no browser can decode, so the attempt offers no playback that would fail, and the engine's reason is shown instead |
| `src/ui/attemptAudio.ts` | the capture's samples over the bridge: base64 of little-endian f32, in chunks, so the samples reach the Rust core as bytes rather than as a JSON array of floats |
| `src/ui/attemptMap.ts` | the map from the learner's own time to the target's, so the mouth draws the target's articulation while the learner hears their own voice back |
| `src/ui/drill/` | the drill's screens: the target, the word ribbon, the measurement, the record panel, the scorecard, the attempt panel, the settings row. The **word ribbon** is one strip that is scrubbed, sounded and read at once: the hand drags on it and the sound plays under the hand, and the same strip shows the word's phones as blocks that are as wide as the phone lasts and as tall as the phone sounds, under the engine's own level curve and pitch contour — the record panel carries the SLOW PLAY button, the settings row is one strip inside the target's frame — the voice is a continuous body, so the strip carries upstream's triangle pad beside the three chips that name the calibrated bodies, and the four overlay readings are chips that light when they are on, and the output's volume and speed are a bounded pair of sliders — and the target screen no longer claims to be watch-only |
| `src/ui/drill/DrillApp.tsx` | the drill's screen, and the one prop the app hands it: the **word to practise**. The prop is set on the store the way the item picker sets it, so a learner who practises a word from the dictionary hears that word's target |
| `src/ui/drill/AttemptPanel.tsx` | the attempt panel: what the engine measured of the learner's own voice. The target's IPA and the IPA the engine heard, one column per phone, so the two rows are read against each other; the learner's own waveform with the plan's planned length under it and the learner's own hold under that; and the phone table, which says in words what is off — never said, nearer another vowel, too short, too long, the stress not heard. It measures and does not score: every number names what it was measured against ([[lat.md/adr/0009-the-engine-measures-the-learners-attempt]]) |
| `src/ui/drill/attemptIpa.ts` | the engine's IPA strings read against the plan. The strings carry no separators, so the plan's phones are the anchor: for each phone the parser takes the one symbol the engine could have written there — the phone's own IPA, the vowel the measurement was nearer to, or the missing mark — and an extra sound, written in parentheses, takes no phone's place. A string that does not fit the plan reads as nothing, and the panel then shows the plain text rather than highlighting symbols against the wrong phone |
| `src/ui/drill/learnerRibbon.ts` | **new** — the learner's own voice as a picture of time: the capture's level drawn across the word's own span, one factor for the whole capture, so the two lines start together and end together however slowly or quickly the word was said — the lengths are not rescaled with it, so each column still carries the length the learner actually held against the model's own. It reads the sounds from the engine's own IPA (through `attemptIpa.ts`), so a sound that was not made is the engine's empty-set mark and a vowel made as another vowel is the vowel they made |
| `src/ui/drill/WordRibbon.tsx` | the word ribbon: one strip that is scrubbed, sounded and read at once. Each phone is a block as wide as the phone lasts and as tall as the phone sounds, under the engine's own level curve and its pitch contour; the plan's own lexical stress caps the phone that carries the word's weight. The hand scrubs on it and the arrow keys walk the phone boundaries. **Changed** — the learner's own line is drawn over the model's once they have spoken the word (white, against the model's amber), with their own sounds and lengths under each column, so "my stress is on the wrong syllable" is visible on the strip itself |
| `src/ui/drill/drill.css` | the drill's own rules — its layout and the shape of its parts. It does not restate the design system: every colour, radius and spacing is one of the vendored stylesheet's custom properties, and the drill's rules only lay the surface out. It gives the word ribbon its strip and its readout — and the key to the two lines on it, the model's amber and the learner's white — the settings their one strip of chips and sliders, the slow button the sound's own colour, and the attempt panel its two IPA rows, its waveform and its phone table. The drill grows past the viewport instead of squeezing its panels into it, and the wall is as tall as its panels need, so no panel is crushed |
| `src/ui/drill/mouthIpa.ts` | the sound at the lips: the symbol of the phone sounding now |
| `src/ui/frameGate.ts` | one place that knows whether a frame drawn now can show anything new: the last input, the store's last change, and whether the sound is playing. Every canvas loop asks it, so a still screen costs nothing — measured on the drill at rest, the main thread went from 413 ms a second (41% of one core) to 73 ms (7%) |

## New files outside the vendored tree

The Rust side of the same decision. These are in the app's own crate, not in the vendored one.

| Path | Why |
| --- | --- |
| `src-tauri/src/geometry.rs` | the Rust commands the adapter calls: the airway model, a frame, the constriction areas and the transfer function |
| `src-tauri/src/catalog.rs` | the catalogue command: the neutral articulation, the articulator keys, the reference vowels and the calibrated vowels |
| `src-tauri/src/trajectory.rs` | the trajectory command: the word's audio and the mouth that made it, in one render — [[lat.md/specs/target-spec]] |
| `crates/drill-core/` | the engine-facing Rust core, extracted from `src-tauri` so the same engine runs in the Tauri app and in a browser preview compiled to WebAssembly: the target contract, the trajectory, the geometry, the catalogue, the dictionary and the exercise runtime, with no Tauri, no filesystem and no SQLite. The Tauri crate is a thin wrapper over it. **Changed** — the formant reading now band-limits the capture to the rate nearest 12 kHz before the LPC, because an order-12 LPC resolves F1 from F2 only in a band that narrow: at the capture's own 48 kHz or 24 kHz it returned no root at all, which is why every vowel read as not said |
| `crates/drill-wasm/` | the `wasm32-unknown-unknown` `cdylib` that exposes `drill-core` over a raw C ABI (`drill_alloc`, `drill_free`, `drill_call`, `drill_result_ptr`, `drill_result_len`) with a JSON request and answer convention. It answers the app's commands with the app's names and argument shapes, so the drill cannot tell whether it is talking to Tauri or to the preview — [[lat.md/adr/0008-browser-preview-runs-the-drills-own-core]] |
| `src/dev/bridge.ts` | installs `window.__TAURI_INTERNALS__` only when there is no real bridge and only in a development build (`import.meta.env.DEV`), so the packaged app keeps its Tauri engine and carries no WebAssembly |
| `src/dev/wasmEngine.ts` | the browser side of that C ABI: it allocates a buffer in the module's memory, writes a JSON request into it, calls, and reads the JSON answer out of the module's result buffer. It keeps a **pool of six workers** and routes requests over them, because a body's change is several renders at once — the word's track and one held phone per phone — and the pool makes the wait the slowest render rather than the sum. The airway models cannot move between engines, so the frame, areas and transfer commands for a model go back to the worker that made it. **Changed** — a refusal of a command the drill asks for is now reported as what it is: an engine older than the code, with the rebuild named. The bare refusal named the missing command, which read like a bug in the drill rather than a stale binary |
| `src/dev/wasmWorker.ts` | the engine in a Web Worker: it loads `/drill.wasm`, fetches and inflates `/cmudict.txt.gz` itself, installs the dictionary and answers requests. A render is slow, and the page's own thread is the one that draws the drill, so a render there is a frozen page — the Tauri crate has never had that problem, because it renders in Rust on the thread that answers the IPC message, and the worker is how the browser gets that same shape |
| `tests/engine.ts` | the bun tests' ground truth: the same WASM engine, asked for the plan, the held phones and the trajectories the frontend's pure scrubber and emphasis logic is checked against. It replaces the old `fixtures/` dump, so the test data and the browser preview are the same numbers by construction |
| `tests/attempt.test.ts` | the attempt's plumbing, checked against the contract: the samples come back bit for bit, the clip is the trimmed capture, a capture with nothing in it holds no clip at all, the counts are the measurement's, and the map joins the learner's time to the target's |
| `tests/attemptIpa.test.ts` | the engine's IPA strings read against the plan: one symbol per phone, the off vowel is the vowel the learner made, a sound not made is the missing mark, an extra sound takes no phone's place, and a string that does not fit the plan reads as nothing |
| `tests/learnerRibbon.test.ts` | the learner's own voice as a picture of time: the capture's level is drawn in the model's columns, the line is scaled against the learner's own loudest moment, the sounds are the engine's own reading (a sound not made is the missing mark, an off vowel is the vowel they made), the lengths are the learner's own against the model's planned ones, and an added sound is placed in the model's time |
| `tests/staleEngine.test.ts` | the browser engine's refusal, when the engine is older than the code that calls it: a refused command the drill asks for is named as a stale engine with the rebuild named, and every other error keeps its own words |
| `scripts/verify-wasm-engine.mjs` | the gate that proves the WASM engine answers the app's commands correctly, including that a mixed body's formants interpolate continuously between the calibrated bodies |

## Removed files

The upstream files the trim deletes, by subsystem, with the reason each one went.

| Path | Why it went |
| --- | --- |
| `src/rig/aimNeck.ts`, `body.rig.bin`, `head.ts`, `motion.ts`, `nerves.ts`, `playground.ts`, `pose.ts`, `rig.ts`, `view.ts` | the 3D head's rig — the only reason `three` was a dependency, and the drill draws the tract in 2D |
| `src/song/fit.ts`, `src/song/record.ts`, `src/song/tunes.ts` | Sing's tunes, the word fitting and the clip recording — the drill has no singing |
| `src/show/tele.ts`, `src/show/transport.ts`, `src/show/words.ts` | the duet show's transport, telemetry track and sung words — the drill has no show |
| `src/audio/AudioEngine.ts` | the AudioWorklet facade: the WASM engine in the browser's audio thread |
| `src/audio/pluginBridge.ts` | the DAW-plugin bridge (the plugin is not part of the app) |
| `src/audio/sampleAnalyser.ts` | the offline sample analyser, used by the removed speech and singing paths |
| `src/audio/session.ts` | the playback-session helper for the removed show |
| `src/wasm/chimera.ts` | the WASM module loader — the engine is not in the browser any more |
| `src/wasm/engine.ts` | the WASM engine facade (the plan, the songs, the creatures, the tokeniser) |
| `src/wasm/wire.ts` | the gesture records, written twice with the crate's C ABI — both sides go |
| `src/wasm/wasm.d.ts` | the declarations of the `.wasm` binary |
| `src/worklet/processor.ts` | the AudioWorklet processor |
| `src/worklet/telemetry.ts` | the telemetry codec the worklet wrote |
| `src/main.tsx` | the vendor's own dev entry — the app serves the drill now |
| `src/ui/App.tsx` | the synthesiser's tab shell (Play / Speak / Sing / Bestiary / Beatbox) |
| `src/ui/mount.tsx` | the vendor's React root — the app mounts the drill |
| `src/ui/words.ts` | the speech path's word table (its only importer, `src/ui/speech.ts`, goes) |
| `src/ui/skipped.ts` | the IPA skip table (same importer) |
| `src/ui/speech.ts` | the speech path — the drill's target comes from `render_target` over IPC |
| `src/ui/singing.ts` | the singing state — no singing in the drill |
| `src/ui/creatureLive.ts` | the live creature telemetry — no creatures |
| `src/ui/midi.ts` | the MIDI bridge — no keyboard in the drill |
| `src/ui/pluginState.ts` | the plugin's state bridge — no plugin |
| `src/ui/components/BeatboxPanel.tsx` | the beatbox tab |
| `src/ui/components/BestiaryPanel.tsx` | the bestiary tab |
| `src/ui/components/CreatureView.tsx` | the creature view |
| `src/ui/components/CreatureTubes.tsx` | the creature's tubes |
| `src/ui/components/DuetPage.tsx` | the duet page — the show goes |
| `src/ui/components/SingPanel.tsx` | the Sing tab |
| `src/ui/components/SpeakPanel.tsx` | the Speak tab |
| `src/ui/components/ScoreView.tsx` | the speaking score — the drill scores against the Rust core |
| `src/ui/components/PianoRoll.tsx` | the singer's piano roll |
| `src/ui/components/Keys.tsx` | the MIDI keyboard |
| `src/ui/components/LangPick.tsx` | the language picker — the drill is English |
| `src/ui/components/ActionBar.tsx` | the synthesiser's action bar |
| `src/ui/components/Stroboscope.tsx` | the stroboscope view of the voice |
| `src/ui/components/AnatomyView3D.tsx` | the 3D head view (`three`) |
| `src/ui/components/VoiceControls.tsx` | the synthesiser's voice controls |
| `src/ui/render/anatomy3d.ts` | the 3D anatomy renderer (`three`) |
| `src/ui/render/beams3d.ts` | the 3D beam kit over three.js's fat lines |
| `src/ui/render/petting.ts` | the "petting" reaction of the creatures |
| `src/ui/components/TubeView.tsx` | the tube view — the airway's cross-sections are the tract, and a screen that asks a learner to move their mouth shows the mouth; the cross-sections are now a reading the learner can turn on |
| `src/ui/components/ResizeGrip.tsx` | the panel's resize grip — the drill's panels are fixed |
| `src/dev/mockIpc.ts` | the dev-only mock that replayed dumped fixtures — the browser preview now runs the drill's own engine |

## Known carve-outs

Files that look like they belong to a removed subsystem but survive because a **kept, untouchable**
file imports them. Removing them breaks that file, so they stay — and the ledger says so, rather
than the tree hiding a broken import.

| File | Imported by | Note |
| --- | --- | --- |
| `src/ui/creatureVisuals.ts` | `src/wasm/types.ts` (the `CreatureDef.visual` field) | the frozen type file reaches it. It goes when `CreatureDef` is pruned from `src/wasm/types.ts` |
| `src/ui/render/expression.ts` | `src/ui/render/anatomy.ts` (the `Expression` face state) | the frozen 2D anatomy renderer reaches it. It goes when the drill's anatomy view stops driving the face from telemetry |

Neither file imports the WASM engine, the audio engine, the plugin bridge or three.js, so neither
keeps a byte of WASM in the tree.

## Configuration changes

| Path | Change | Why |
| --- | --- | --- |
| `tsconfig.json` | `include` narrowed to `["src"]`; `allowImportingTsExtensions` and `noEmit` kept; `"types": ["bun"]` kept (it does not make the typecheck fail — dropping it gives the identical error set, so it can go with the last bun script) | the typecheck must not reach `tools/`, `tests/` or the `crates/` tree, and the tree imports with explicit `.ts` extensions |
| `package.json` | `three` and `@types/three` removed; the `wasm`, `lint:layout`, `dev`, `build`, `preview` and `test` scripts removed | nothing imports three any more, and those scripts only existed to build and serve the standalone synthesiser (the app's root `package.json` has the app's own) |
| `vite.config.ts` | **changed** — the dev server now watches the Rust sources and the manifests that change what the engine is built from, rebuilds the engine when they change, and reloads the page; `/drill.wasm` is served with `Cache-Control: no-store` | the browser's engine is a build artefact, and a build artefact does not change when its source does. A Rust edit that added a command left the browser holding an engine that had never heard of it, and the refusal — `unknown command "measure_attempt"` — read like a bug in the drill rather than a stale binary. The reload is what carries the new engine over, because the worker fetches the module once and keeps it |
