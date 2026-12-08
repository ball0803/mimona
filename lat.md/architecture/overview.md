# System overview

Phoneme Coach in one page: a Tauri client that owns synthesis and capture, and a scoring service that owns alignment, measurement and reference norms.

> Components, their boundaries, and the end-to-end flow of one learner attempt.

## The components

The client owns synthesis, capture and visuals; the service owns alignment, measurement and norms.

| Component | Language | Owns | Does not own |
| --- | --- | --- | --- |
| **Tauri client** | Rust + React/TS | synthesis, playback, mic capture, all visuals, attempt history | scoring maths, reference data |
| **Chimera core** | Rust | vocal tract, planner, phoneme inventory, articulation, LPC/FFT/YIN analysis | I/O, persistence, networking |
| **Scoring service** | Python | forced alignment, formants, duration stats, sub-scores, norms | synthesis, UI |
| **Reference data** | TSV + JSON | TSP alignments, derived per-phone norms, vocab mapping | runtime logic |
| **Storage** | SQLite | attempts, scores, recordings, curriculum progress ([[lat.md/architecture/store]]) | — |

The **client is the product**; the scoring service is a compute service it calls. That split
follows from the decisions: native Rust for synthesis because the phone must run 48 kHz
([[lat.md/adr/0001-tauri-over-kotlin]]), and Python for scoring because the HF models, the MFA
client and the numpy stack live there ([[lat.md/architecture/scoring-service]]).

## The attempt flow

One learner attempt, from choosing a word to reading the scorecard.

```mermaid
sequenceDiagram
    participant L as Learner
    participant C as Tauri client (Rust + React)
    participant K as Chimera core (Rust)
    participant S as Scoring service (Python)
    participant D as Reference data

    L->>C: pick target word
    C->>K: plan(word, body)
    K-->>C: Plan segments (ipa, t0, t1, stress) + vowel/consonant targets
    C->>K: render target
    K-->>C: 48 kHz WAV
    C-->>L: play target + show the target phoneme timeline
    L->>C: record (48 kHz PCM)
    C->>C: trim, level-normalise, measure noise floor
    C->>S: WAV + target phone sequence
    S->>D: reference norms + CTC token map
    D-->>S: norms
    S->>S: forced align -> formants -> durations -> F0
    S->>D: native distribution per phone
    D-->>S: centre + spread
    S-->>C: phone timeline + sub-scores + measurements
    C-->>L: spectrogram overlay, timeline diff, vowel chart, 3D articulator, coaching text
```

## Boundaries and why

What each component owns, what it deliberately does not own, and why the split is there.

- **The client never computes a score.** It renders measurements and instructions. This keeps the
  scoring rules in one place and lets the norms change without an app release.
- **The service never synthesises.** Target audio comes from the core, so the app works offline
  for the target side and only needs the network for scoring.
- **The core knows nothing about learners.** Chimera's crates are a voice synthesiser; the
  learning model lives above them.
- **A perception run is not an attempt.** The two exercise templates measure different things —
  what the learner produced, and what the learner heard — so they are separate surfaces, and a
  perception session is stored in its own table with nothing of it reaching the scorecard
  ([[lat.md/architecture/exercise-runtime]]).

## Data that crosses the boundary

The client sends two things: the recorded PCM, and the target phone sequence with its exact
timings. The service returns a phone timeline and a scorecard. Both are specified in
[[lat.md/specs/target-spec]] and [[lat.md/specs/scoring-spec]].

## What is deliberately absent from v1

The features left out of v1, and where each one would go if it were added.

- Realtime scoring ([[lat.md/adr/0003-post-hoc-feedback]]).
- Accent-specific norms — no learner corpus exists yet
  ([[lat.md/adr/0004-tsp-as-reference-corpus]]).
- Accounts, sync, and leaderboards. Local storage only.
- Anything outside the drill surface ([[lat.md/architecture/drill-surface]]).
