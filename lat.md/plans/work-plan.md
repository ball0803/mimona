# Work plan

Every task, its dependencies, its exit criterion, and the gate between phases. Task ids are stable.

> Phase 0 is complete; phases 1–4 are v1 and 5–7 are conditional. Status is in the tables below.

This plan is the **vertical** slice: one language, one word, one attempt, all the way down. The
**horizontal** platform — language packs, the personal dictionary, the exercise runtime, the
curriculum, pluggable assessment providers and content packages — is planned in
[[lat.md/plans/platform-roadmap]] under `P` task ids. The two plans compose: a `P` task waits
for the `T` task it depends on, and no task here is renumbered, rewritten or removed. The
assessment of what the code does against the platform vision is in
[[lat.md/research/platform-gap]].

## Phase 0 — Environment and the pinned build

| ID | Task | Depends on | Done when | Status |
| --- | --- | --- | --- | --- |
| T0.1 | `pip install --user torchaudio==2.9.1` to match torch 2.9.1 | — | `import torchaudio` works and versions match | done |
| T0.2 | Clone Chimera, `git checkout bd269c5d13e9dd04c099eec5fff769ccc5f52c43` | — | `git rev-parse HEAD` matches | done — vendored at `vendor/chimera-vocal-synth` |
| T0.3 | `cargo build --release -p chimera-cli` | T0.2 | binary runs `--help` | done — 68 s build |
| T0.4 | Scaffold the Tauri v2 app: Rust core + React frontend, **Tauri ≥ 2.12** | T0.2 | `tauri build` produces a Linux binary | done — CLI 2.13.0; the core compiles and its tests pass |
| T0.5 | Install the Android toolchain: SDK, NDK, JDK 17; `tauri android init` | T0.4 | `tauri android build` produces an APK | done — JDK 21, NDK r27c, `android init` regenerated `src-tauri/gen/android` for the package `app.mimona`, and `--debug --apk` built `app-universal-debug.apk` (611 MB, four ABIs) |
| T0.6 | Smoke test `render speech`; confirm the `ipa@t0` marks match the `Plan` | T0.3 | identical onsets, 48 kHz WAV | done — `æ@0.110 b@0.255 a@0.336 ʊ@0.451 t@0.546`, 48 kHz mono |
| T0.7 | Write the target spec schema as a JSON Schema | T0.6 | every curriculum phoneme validates | done — `schemas/target-spec.schema.json` |
| T0.8 | `pip install fastapi uvicorn python-multipart`; create a `uv` Python 3.12 venv for the service | — | the service imports | done — `uv venv --python 3.12` at `.venv` holds fastapi 0.165.2, uvicorn 0.55.0 and python-multipart; all three import |

**Gate 0** — target timing and IPA are exact, and both platforms build. See
[[lat.md/qa/verification]].

Two findings from the phase changed the design and are recorded in the graph: the planner
expands `ɚ` to `ɝ`, so the plan's IPA is not the lexicon's IPA
([[lat.md/research/chimera-capabilities]]); and only the fricatives carry a calibrated
constriction area, so `areaCm2` is null for stops and approximants
([[lat.md/specs/target-spec]]).

## Phase 1 — The client shell

| ID | Task | Depends on | Done when | Status |
| --- | --- | --- | --- | --- |
| T1.0a | Rust geometry commands: airway model, frame, areas, transfer function | T0.4 | the kept components' geometry comes from Rust over `invoke` | done — 5 commands in `src-tauri/src/geometry.rs`, 13 tests |
| T1.0b | Rust commands for the rest of the engine facade: the catalog (neutral articulation, articulator keys, vowel table, vowel data), IPA tokenisation, utterance planning, rest tip | T1.0a | `src/wasm/engine.ts` has no remaining caller in the kept frontend | done — the catalogue command in `src-tauri/src/catalog.rs` (5 unit tests, 1 IPC test) serves the neutral articulation, the articulator keys, the reference vowels and the calibrated vowel table; the IPA segmentation and the utterance plan are served by Rust inside the plan commands, so the frontend reads each phoneme's IPA off the plan and never tokenises a string itself; the resting tongue tip is the engine's own `rest_tip` maths, ported as a pure function to `vendor/chimera-vocal-synth/src/ui/artic.ts` because a two-line function does not earn an IPC round trip |
| T1.0c | Rust telemetry timeline for target playback: the articulation and flow over the rendered word | T1.0a | the target playback shows the model's articulator moving, without a WASM engine | done — `src-tauri/src/trajectory.rs` renders the word once and returns the track: the audio, the articulators, the vocal-tract geometry and the voice's own telemetry, at 30 frames a second. The mouth is drawn from that track, so it cannot disagree with the sound ([[lat.md/adr/0006-tauri-engine-adapter-over-wasm]]) |
| T1.0d | The `tauriEngine.ts` adapter in the trimmed frontend, and the re-pointing of every kept component that imported the WASM facade | T1.0a, T1.0b | no kept file imports `src/wasm/engine.ts`; the bundle carries no `.wasm` | done — the adapter is in `vendor/chimera-vocal-synth/src/ui/tauriEngine.ts` and `vendor/chimera-vocal-synth/src/ui/analysis.ts` is its only importer in the kept frontend; `src/wasm/engine.ts` is deleted, and the only file left under `src/wasm/` is `types.ts`, which declares no runtime values, so every import of it is `import type` and erases at compile time. The bundle carries no `.wasm`: there is no `.wasm` file anywhere in the vendored tree and the Vite config never mentions one. The drill's own commands reach Rust directly over `invoke` — `catalog`, `word_trajectory` and the five geometry commands |
| T1.1 | Vendor Chimera's frontend; remove Sing, Beatbox, Bestiary, the plugin bridge and the rig | T1.0d | only the drill surface remains ([[lat.md/architecture/drill-surface]]) | done — the vendored tree is trimmed to the drill surface: the WASM engine, the worklet implementations, the rig, the song and show modes and the 3D head are gone; the bundle carries no `.wasm` |
| T1.2 | Rust commands `plan_target`, `render_target` over the `chimera` crate | T0.4 | the target spec is produced by the command | done — both commands exist in `src-tauri/src/lib.rs`, with 7 passing tests |
| T1.3 | **Android microphone capture** — permission handler, `RECORD_AUDIO`, WebView `getUserMedia` | T0.5, T1.1 | 5 s of non-silent PCM on a real device | not started — the manifest lacks `RECORD_AUDIO` today |
| T1.4 | Linux microphone capture with level metering and a noise-floor estimate | T1.1 | same, on Linux | done — `src/ui/mic.ts` captures the level, the noise floor and the spectrum; the samples themselves come through a `ScriptProcessorNode`, and the capture is kept in the browser so the learner can hear it back. The recording stops by itself when the voice stops |
| T1.5 | SQLite store: attempts, scores, recordings, progress | T1.1 | an attempt survives an app restart | done — the store is in `src-tauri/src/store.rs`: one SQLite file in the app data folder, holding the attempts, the scorecards verbatim, the per-phone projection and the recordings, with attempts and phone assessments append-only by trigger. Four commands — `record_attempt`, `list_attempts`, `attempt_phones`, `phone_progress` — over Tauri's IPC, and 15 unit tests plus an IPC round trip. The progress query groups by attempt and phone first, so a phone that appears twice in one attempt counts once in its mean ([[lat.md/architecture/store]]) |
| T1.6 | Cache rendered targets by `(word, body, mode)` | T1.2 | a second request is a cache hit | done — the store keeps every rendered track in a map keyed by word, body and rate, so the half-speed rendition is rendered once in the background and the SLOW PLAY button has something to play the moment it is pressed; the map is bounded at forty tracks, oldest first |

**Gate 1** — the app runs on Linux and Android, plays a target, and records a learner.
T1.3 is the task that can invalidate the platform choice
([[lat.md/adr/0001-tauri-over-kotlin]]); it is deliberately early.

## Phase 2 — Capture and alignment

| ID | Task | Depends on | Done when |
| --- | --- | --- | --- |
| T2.1 | Scoring service skeleton: FastAPI, `POST /score` taking WAV + target phone sequence | T0.8 | returns a phone timeline |
| T2.2 | Generate the CTC-token-to-IPA mapping from the model tokenizer crossed with the inventory | T2.1 | unit-tested against all 72 consonants and 35 vowels |
| T2.3 | Forced alignment against the known target phone sequence | T2.2 | per-phone `t0`/`t1` plus posteriors |
| T2.3a | Fetch the TSP audio: `tools/tsp/fetch.sh` → `~/datasets/tsp` | — | the 48 kHz WAVs are on disk — the alignments alone cannot be aligned against |
| T2.4 | **Benchmark against MFA** on the TSP alignments | T2.3, T2.3a | ≥90 % of phone boundaries within 20 ms |
| T2.5 | Fallback path: reject the attempt or escalate to MFA rather than return a bad alignment | T2.4 | no silent garbage alignments |

**Gate 2** — this decides whether the product works. If alignment cannot find the learner's
phonemes, nothing downstream matters. See [[lat.md/qa/verification]].

## Phase 3 — Scoring

| ID | Task | Depends on | Done when |
| --- | --- | --- | --- |
| T3.1 | LPC formants on aligned vowel frames, order 12 | T2.3 | F1/F2/F3 per aligned vowel |
| T3.2 | Derive the native norms from `tools/tsp/alignment.tsv.gz` | T2.4 | every curriculum phone has centre and spread, with a speaker count |
| T3.3 | Fluency: duration against the native per-phone distribution, by word position | T3.2, T2.3 | bounded 0–1 |
| T3.4 | Accuracy: formant distance against `vowel_table()` and the native band | T3.1, T3.2 | bounded 0–1, normalised by the native spread |
| T3.5 | Correctness: acoustic signature, with the CTC posterior as a relative cross-check | T3.1, T2.3 | never an identity verdict from CTC alone |
| T3.6 | Consonant cues: manner and place from spectral structure | T3.1 | /s/ and /ʃ/ separable |
| T3.7 | Prosody: YIN F0 contour, stress peak, intonation class | T2.3 | stress peak located |
| T3.8 | Completeness: segment presence, voicing, closure duration | T2.3 | a dropped /t/ is detected |
| T3.9 | Combine into the five sub-scores and the overall score | T3.3–T3.8 | every score traces to a measurement and a norm ([[lat.md/specs/scoring-spec]]) |
| T3.10 | Golden scorecard fixtures for a fixed set of attempts | T3.9 | regenerating produces a reviewable diff |

**Gate 3** — no sub-score without a named measurement and a named reference distribution.

## Phase 4 — The drill loop and the visuals

| ID | Task | Depends on | Done when |
| --- | --- | --- | --- |
| T4.0 | Playing the target: hold a phone open under the hand, and play the word slowly at its own pitch | T1.6 | the sound under the hand is that position's constant sound and not the phone played again; **the voice never dies while the hand is on the word** — a stop carries no voice of its own, so the time it occupies in the word is the crossfade between the carriers either side of it, and its release is heard once where the hand arrives; the word plays on to its end when the hand lets go; the slow rendition keeps the word's pitch |
| T4.1 | Wire the drill loop: play target → record → submit → review | T1.6, T2.1, T3.9 | one attempt completes end to end |
| T4.2 | Spectrogram overlay: target above, learner below, aligned on phoneme boundaries | T4.1 | the boundaries line up |
| T4.3 | Phoneme timeline diff: target vs learner, flagging shifted, missing and extra phones | T4.1 | each difference is visible |
| T4.4 | F1/F2 vowel chart: target point, learner point, native norm band | T4.1 | all three are visible at once |
| T4.5 | 3D articulator view showing the target articulator position | T4.1 | the goal is visible |
| T4.6 | Rule-generated coaching text from the dominant articulators, targets and area | T4.1 | it names an articulator and a target in cm; and an area in cm² **when the phone has one** — only the fricatives do ([[lat.md/specs/target-spec]]) |
| T4.7 | The scorecard panel with the five sub-scores and a drill-down per score | T4.1 | each score links to its measurement |
| T4.8 | Attempt history and per-phone progress | T1.5 | progress persists |

**Gate 4** — a learner can see *what* was wrong and *what to move*. Then the manual script runs
on both platforms ([[lat.md/qa/verification]]).

## Phase 5 — Norms at scale

A larger reference corpus, so more phones and more word positions have norms.

| ID | Task | Depends on | Done when |
| --- | --- | --- | --- |
| T5.1 | Fetch a larger native corpus and clear its licence | — | the corpus is on disk |
| T5.2 | MFA-align it with `english_us_arpa` | T5.1 | phone alignments, reproducible |
| T5.3 | Re-derive the norms | T3.2 | the norm table grows, with speaker counts |
| T5.4 | Per-accent norm sets, if an accent source exists | T5.1 | accent-aware scoring becomes possible |

## Phase 6 — Realtime coaching

Live feedback while the learner is still speaking, on top of the post-hoc scorer.

| ID | Task | Depends on | Done when |
| --- | --- | --- | --- |
| T6.1 | Streaming capture to the service | T2.1 | frames flow both ways |
| T6.2 | Streaming partial forced alignment | T2.3 | the timeline updates every ~100 ms |
| T6.3 | Live formant tracking on a rolling buffer | T3.1 | F1/F2 stable within ~50 ms |
| T6.4 | Live per-phone coaching hints, reusing the post-hoc scorer | T4.6 | first hint within 300 ms |
| T6.5 | Live articulator cues | T4.5 | the on-screen cue follows the audio |

## Phase 7 — Hardening

Everything that makes the product durable: layout, offline use, progress and privacy.

| ID | Task |
| --- | --- |
| T7.1 | Mobile-responsive layout |
| T7.2 | On-device scoring, using the Rust analysis path, for offline use |
| T7.3 | Attempt history, progress and per-phone mastery tracking |
| T7.4 | Curriculum authoring beyond the pilot set ([[lat.md/product/curriculum]]) |
| T7.5 | Accent calibration onboarding |
| T7.6 | Recording retention policy and deletion |

## Critical path

```
T0.1 → T0.2 → T0.4 → T1.1 → T1.3 ─┐
                          T0.8 → T2.1 → T2.2 → T2.3 → T2.4 → T3.2 → T3.9 → T4.1 → T4.4
                                                    │
                                            T3.1 ──┘
```

**Two gates carry the project:** T1.3 (does the Android mic work at all) and T2.4 (can we find
the learner's phonemes). Everything else is assembly.

## Risks that could force a re-plan

The failures that would change the plan, and what we do about each.

| Trigger | Response |
| --- | --- |
| T1.3 — the Android WebView cannot capture audio | write a small Tauri plugin exposing raw PCM frames over IPC; if that fails too, reconsider Kotlin |
| T2.4 — alignment under 90 % | tune the CTC blank prior, try the XLSR-53 model, or move MFA into the runtime path |
| Accent bias makes identity unusable | drop identity scoring entirely; score vowels acoustically only, and say so |
| The corpus will not cover the curriculum | shrink the curriculum to the corpus, not the other way round |
| No learner corpus is obtainable | ship accent-blind v1, state the limitation in the UI, plan for collecting calibration data |
