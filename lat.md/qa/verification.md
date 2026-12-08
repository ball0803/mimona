# Verification

The benchmark for each claim, the gate before each phase, and the manual script for the drill loop.

> Named, runnable checks. A gate either passes with a number or it stops the build.

## Gate 0 — the environment and the target contract

The checks that prove the environment, the pinned build and the target contract.

| Check | How | Passes when |
| --- | --- | --- |
| torchaudio imports | `python -c "import torchaudio; print(torchaudio.__version__)"` | version matches torch's |
| the pinned build exists | `cargo build --release -p chimera-cli` at the pinned SHA | binary runs |
| the mark line is exact | `chimera render speech t.wav "ˈæbˈaʊt" male` | one `ipa@` mark per phoneme, ms precision, 48 kHz WAV |
| marks match the plan | compare the CLI mark line with the `Plan` segments | identical onsets |
| Chimera IPA is inventory-safe | G2P a word list through `render text` | every symbol is in the inventory |
| the target spec is complete | one target per curriculum word | every phoneme has timings, targets and, for vowels, formants |

## Gate 1 — the app shell

| Check | How | Passes when |
| --- | --- | --- |
| the app builds | `cargo build` + `vite build` + `tauri build` | a Linux binary and an Android APK |
| synthesis is native | render a word through the Tauri command | audio matches the CLI render bit-for-bit in length and content |
| **no WASM in the bundle** | `unzip -l` the packaged app, or grep `dist/assets` for `.wasm` | no `.wasm` file ships ([[lat.md/adr/0006-tauri-engine-adapter-over-wasm]]) |
| geometry comes from Rust | render a frame through the Tauri command | the frame's camelCase keys match the frontend's `HumanFrame` type |
| **the mouth moves with the sound** | play the target and compare the mouth canvas between two moments | the pixels differ where the articulators differ — the mouth is drawn from the track, not from a pose looked up per frame |
| the track is the engine's own | render a word, then read a frame's articulators | the frame's geometry is the engine's `compute_new` for the articulation that was sounding |
| the mic works on Linux | record 5 s of speech | non-silent PCM with a plausible noise floor |
| **the mic works on Android** | record 5 s on a real device | non-silent PCM; the permission dialog appears and grants |
| the manifest asks for the mic | `aapt2 dump badging` on the built APK | `android.permission.RECORD_AUDIO` is declared |
| the app is trimmed | list the vendored frontend | only the drill surface remains ([[lat.md/architecture/drill-surface]]) |
| **the voice never dies while the slider is held** | `bun test tests/scrub.test.ts`, against the engine's own holds | every moment of every test word has a carrier sounding — no silence, and no step in the level ([[lat.md/specs/target-spec]]) |
| **a stop's release is heard once per arrival** | drag the slider over a stop and back | the release sounds on arriving, not again while the hand stays, and again on a deliberate return |
| **the emphasis is the engine's own, not a guess** | `bun test tests/emphasis.test.ts`, against the engine's own trajectories | every phone's loudness comes from the frames the engine rendered, and no phone's number is invented |
| **a stop's closure is silent and a vowel is not** | the same test, over all eight test words | the loudest phone in every word is a vowel, and a stop's level stays under half the loudest vowel's |
| **the plan's stress agrees with the measured level** | the same test | the phone the plan marks as stressed is the loudest phone in the word |
| **the ribbon is one line and one control** | open the target screen and drag the strip | one line carries the emphasis, the phone boundaries are dashed, the phone under the hand is named below the strip, the strip scrubs, and the arrow keys walk the phone boundaries |
| **the attempt survives a restart** | `cargo test` in `src-tauri`, the store's own tests | a new store over the same folder reads the attempt back, with its scorecard and its recording ([[lat.md/architecture/store]]) |
| the scorecard is kept verbatim | read an attempt's phones back over IPC | the phones are the scorecard's own, snake_case and unchanged |
| an attempt cannot be rewritten | try to update and then to delete an attempt row | the database refuses both, and the attempt is still there afterwards |
| a phone twice in one attempt counts once | record a word with two /p/ and read the progress | the phone's attempt count is one, and its mean is over one attempt's worth of scores |

The Android mic check is the one that can invalidate the platform choice
([[lat.md/adr/0001-tauri-over-kotlin]]). It is deliberately first.

Two Android facts that the mic check depends on, both verified against the Tauri 2.13 source:
the manifest `tauri android init` generates does **not** declare `RECORD_AUDIO`, so it has to
be added; and `PermissionResponse` has only `Allow`, `Deny` and `Default`, of which `Allow` is
documented as unsupported for Android runtime permissions — the OS prompt is a separate step
([[lat.md/architecture/tauri-client]]).

## Gate 2 — alignment

| Check | How | Passes when |
| --- | --- | --- |
| the vocab mapping is complete | unit-test the generated map | every one of the 72 consonants and 35 vowels maps |
| **alignment agrees with MFA** | align the TSP recordings with the CTC pipeline, compare to `alignment.tsv.gz` | **≥90 % of phone boundaries within 20 ms** |
| the TSP audio is present | `tools/tsp/fetch.sh` | `~/datasets/tsp` holds the 48 kHz WAVs — the alignments alone are not enough to align |
| no insertions | run on clean speech | no spurious phones |
| timing is sane | run on the TSP corpus | per-phone durations land inside the native distribution |

The MFA comparison needs the TSP **audio**, which is a 254 MB fetch
(`tools/tsp/fetch.sh` → `~/datasets/tsp`). The alignments in `alignment.tsv.gz` are the
reference to compare against, not a substitute for the audio.

If this gate fails, stop. Do not build the UI on top of an alignment that cannot locate phonemes.

## Gate 3 — scoring

The checks that prove every sub-score traces to a measurement and a norm.

| Check | How | Passes when |
| --- | --- | --- |
| the norms are derived | run the derivation over `alignment.tsv.gz` | every curriculum phone has a distribution with a speaker count |
| the norms are acoustically sane | compare native /ɪ/ and /iː/ F1 and F2 | the separation matches the known acoustic difference |
| every score has a reference | assert over the scorecard schema | no scored dimension lacks a `reference` block |
| no score from a transcript | code review | no WER value enters a sub-score |
| the transforms are bounded | property test the scoring functions | every sub-score lands in \[0, 1] |
| the golden scorecards move only where expected | regenerate the fixtures | the diff names each changed sub-score |

## Gate 4 — the drill loop

The checks that prove the drill loop and its four visuals work.

| Check | How | Passes when |
| --- | --- | --- |
| the loop completes | record and score one attempt end to end | a scorecard and all four visuals |
| the visuals are aligned | overlay target and learner spectrograms | the boundaries line up with the phoneme timeline |
| the instruction is actionable | read the generated coaching text for each focus phone | it names an articulator and a target in cm; and **an area in cm² when the phone has one** |
| the turn-around is acceptable | time 10 attempts | under 2 s each |

Only the fricatives carry a calibrated constriction area, so the coaching text names an area
for /θ/ and /ð/ and does not invent one for the stops and approximants
([[lat.md/specs/target-spec]]).

## The browser preview

How the drill is looked at, and looked at honestly, in a browser.

The frontend is verified in a browser, because the DOM is inspectable there — but the app is a
Tauri app, and in a plain browser there is no IPC bridge. Without one the drill cannot load a
catalogue, plan a word or draw a vocal tract, so there is nothing to look at.

So the browser runs **the drill's own core**, compiled to WebAssembly, and it runs it in **Web
Workers**:

| Step | What it does |
| --- | --- |
| `npm run build:wasm` | compiles `crates/drill-core` to `wasm32-unknown-unknown` as `crates/target/wasm32-unknown-unknown/release/drill_wasm.wasm` |
| the dev server | serves that engine at `/drill.wasm`, with the CMU dictionary at `/cmudict.txt.gz`; it also **rebuilds the engine when the Rust core changes** and reloads the page, so the engine the browser runs is never older than the code that asks it questions |
| `src/dev/wasmWorker.ts` | the engine in a worker: it loads `/drill.wasm`, fetches and inflates `/cmudict.txt.gz` itself, installs the dictionary, and answers requests over the raw C ABI — `drill_alloc`, `drill_call`, `drill_result_ptr` — with JSON requests and JSON answers |
| `src/dev/wasmEngine.ts` | the page's side of that boundary: it keeps a pool of six workers and routes requests over them |
| `src/dev/bridge.ts` | installs `window.__TAURI_INTERNALS__` **only when there is no real bridge**, and only in a development build (`import.meta.env.DEV`), so the packaged app keeps its Tauri engine and carries no WASM |

**A stale engine cannot hide behind a misleading error.** The engine is a build artefact, and a
build artefact does not change when its source does: a Rust edit that adds a command leaves the
browser holding an engine that has never heard of it, and the refusal — `unknown command
"measure_attempt"` — reads like a bug in the drill rather than a binary that is out of date. Two
things stop that. The dev server watches the Rust sources and the manifests that change what the
engine is built from, rebuilds the engine when they change, and reloads the page to carry the new
one over — the reload is required, because the worker fetches the module once and keeps it. And an
engine that refuses a command the drill legitimately asks for is reported as what it is: an
engine older than the code, with the rebuild named.

**The engine is not on the page's thread.** A render is slow — a held phone is about a second of
voice through a simulated airway — and the browser's JavaScript thread is also the thread that
draws the drill, so a render there is a frozen page. The app has never had this problem: the
Tauri crate renders in Rust, on the thread that answers the IPC message, and the webview's own
thread never waits for it. The worker is how the browser gets that same shape. The pool of six
exists because a body's change is several renders at once — the word's track, and one held phone
per phone — and a pool makes the wait the slowest render rather than the sum.

The airway models are the one piece of state that cannot move between engines: a model is created
in one engine and its id is meaningless in another, so the frame, areas and transfer commands for
a model go back to the engine that made it. Everything else is a pure function of its arguments,
and any engine can answer it.

Every number on the screen in the browser is the engine's own — the real catalogue, the real plan,
the real geometry, the real audio — because it is the same crate the app calls
([[lat.md/adr/0008-browser-preview-runs-the-drills-own-core]]). The preview is not a stand-in for
the engine; it is the engine, in a different host.

**The drill shows the new body before the voice for it is rendered.** Planning a word is
arithmetic and costs nothing next to rendering it, so the store asks for the plan first, adopts
it — the phone timeline, the focus phone's articulation, the formant targets, the mouth's resting
shape — and only then renders the track. The body change is visible at once; the voice follows the
render. The drill also stops blanking itself when a target is already on screen, because a body
change is a re-render, not a new target.

Two boundaries the preview does not share with the app, both stated so no gate claims them:

- **No clock.** `wasm32-unknown-unknown` has no time source and the standard library's clock
  panics there, so a run recorded in the preview carries an empty timestamp.
- **The dictionary crosses as text.** The core takes the CMU dictionary as an argument and the
  adapter's boundary is JSON, so the browser inflates the gzip and hands over ~3.3 MB of plain
  text. The worker does the inflating now, so the page's thread never carries it.

### What the preview is checked for

The numbers below were measured in the browser preview on this machine, and they are the checks
that keep the preview honest about being the real engine.

| Check | How | Passes when |
| --- | --- | --- |
| the page does not freeze | measure the gap between two animation frames during a render | the worst gap is 23–97 ms — a render on the page's own thread froze the page for about 950 ms |
| the visible target changes at once | release the body slider and watch the formant readout, the phone timeline and the mouth's resting shape | they change 26 ms after the hand lets go |
| the audio follows the render | time the word's audio and the animated mouth frames against the release | they arrive about 620 ms later, because that is the render |
| the held phones come at once | change a body and time the five held phones | they render in parallel in about 1.4 s, against about 5.5 s one after another |

**The drill is not instant, and it will not become instant.** The engine renders in WebAssembly
at roughly 1.3 times real time; natively it is about 2.6 times real time, so a word of about
0.85 s of audio costs about 0.62 s in the browser and about 0.32 s natively. The drill renders
**offline** because the ribbon's emphasis is measured off the rendered frames and the scrubber
needs the whole word's audio and each phone held open. Chimera's own browser app does not pay
that cost, because it renders in real time inside an AudioWorklet. The workers took away the
freeze; the render's cost is still there, and the graph should not pretend otherwise.

The frontend's pure logic is tested against this engine rather than against a snapshot of one:
`tests/scrub.test.ts` and `tests/emphasis.test.ts` ask the WASM engine for the plan, the holds
and the trajectories they reason about ([[lat.md/adr/0008-browser-preview-runs-the-drills-own-core]]).

### The layout check

The drill's layout is checked in the browser, because that is where the DOM is inspectable. The
numbers below are what the check found at the time it ran.

| Check | How | Passes when |
| --- | --- | --- |
| nothing overflows | measure every element in the drill against the viewport, at 1440×900 and 390×844 | no element crosses the viewport, and the page does not scroll sideways — `scrollWidth` equals the viewport width at both sizes |
| the text is readable | read every text node's computed font size and opacity | no text under 11 px and nothing dimmed by opacity — 0 findings at both sizes |
| the touchables come first | read the phone layout's order | the record panel and the target screen come before the attempt, the scorecard and the measurement |
| the attempt panel is not crushed | measure the attempt panel against the panels above it | the panel is as tall as its own content — the IPA rows, the waveform, the phone table and the foot notes all fit inside it, and no panel overlaps another |
| the drill grows rather than squeezes | measure the drill's height against the viewport | the drill is taller than the viewport and the page scrolls — the panels keep their own heights instead of being squeezed into the viewport, because a squeezed panel is one the learner cannot read |
| the IPA rows line up | read the two rows' cells and their columns | one column per phone of the plan, the same columns in both rows, and a sound the learner added in the column it fell before |
| the slider's flag is on the thumb | read the flag's centre and the thumb's travel, at both ends of the slider | they are the same pixel — the flag's centre was the thumb's centre to 0.00 px at 0 %, 25 %, 50 % and 100 %, and the flag stayed inside the viewport throughout |
| the sound follows the hand | drive the slider with a real pointer, and read the Web Audio calls the app makes | one source per move, `loop` on, `loopStart` and `loopEnd` around the hand's place, and `playbackRate` 1 — the browser never resamples |
| the word plays on when the hand lets go | release the slider and read the source that follows | a source with `loop` off at the hand's place, and the playhead running to the end of the word |
| the held sound is constant | tap the audio destination with an analyser while the hand rests on a vowel, and read the signal | the RMS stays flat while the sound is on — one steady sound, not the phone being articulated again |
| the sound changes with the phone | drag from one phone to the next and read the sources | a new source per phone, each with its own grain, and a different steady level for each phone |

## The manual script

The native shell is **not** an automatable surface on this host: WebKit's web document does not
appear in the accessibility tree, and a single-window screenshot needs a human to accept the
desktop portal's consent dialog. See [[lat.md/research/environment]].

So the layers split:

| Surface | How it is verified |
| --- | --- |
| the Rust core | `cargo test` in `src-tauri` — the target contract, the timings, the targets, and the geometry commands over Tauri's IPC |
| the frontend | a browser, where the DOM is inspectable — Chimera's own `tools/e2e.ts` and `playwright-core` are the precedent |
| the packaged shell | by hand, on Linux and on a real Android device |

Run by hand, on Linux and on a real Android device:

1. Open the app; confirm only the Speak and Play surface is present.
2. Pick /ə/; play the target; confirm the focus phoneme is highlighted in the timeline.
3. Record the word; confirm the level meter shows a plausible level and the noise floor is
   reported.
4. Submit; confirm the scorecard shows five sub-scores and each drill-down names a measurement.
5. Compare the spectrograms; confirm the phoneme boundaries line up.
6. Deliberately mispronounce the focus phone; confirm the correctness score falls and the
   instruction changes.
7. Confirm the attempt appears in history and survives an app restart.

## Re-deriving the curriculum's numbers

Every corpus figure in [[lat.md/product/curriculum]] and [[lat.md/product/learning-path]] is
computed from the vendored TSP alignments, not transcribed from a paper. Two scripts re-derive
them, and they are the check that the graph's numbers are still true.

| Check | How | Passes when |
| --- | --- | --- |
| the corpus figures hold | `python3 scripts/curriculum/corpus_analysis.py` | the phone coverage matrix, the phone references and the risk lexicon match the figures in the curriculum |
| the v1 word set holds | `python3 scripts/curriculum/corpus_analysis.py pairs` | every word in §7.3 still has a cell of at least 3 tokens from 3 speakers, and every contrast in §7.4 still has a usable reference on both sides |
| the spelling figures hold | `python3 scripts/curriculum/spelling_analysis.py table` and `... sample` | the curated table and the 152-slot sample match the figures in [[lat.md/product/spelling-strand]] |
| the alignments are the source | `vendor/chimera-vocal-synth/tools/tsp/alignment.tsv.gz` | 45,510 rows — 10,956 word segments and 34,554 phone segments, 1,374 recordings, 1,883 word types |

Re-derive them rather than trusting the documents — the norms are re-derived whenever the scoring
formula changes ([[lat.md/adr/0004-tsp-as-reference-corpus]]).

## Later gates

The gates for the optional phases and the hardening phase.

| Phase | Gate |
| --- | --- |
| 5 | every curriculum phone has a norm from the extended corpus with a stated speaker count |
| 6 | first live hint within 300 ms, with the same scoring code as the post-hoc path |
| 7 | the manual script passes on both platforms with no regressions in the golden fixtures |
