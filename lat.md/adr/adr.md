# Architecture Decision Records

The settled forks in Mimona, each recorded once with its rationale and its consequences. New decisions append a new file; a changed decision supersedes the old one rather than editing it.

> One file per decision, in Nygard format: Context, Decision, Consequences, Status. Immutable once Accepted.

## Index

The settled forks in this project, each with its status and the document that owns the how.
- [[0001-tauri-over-kotlin]] — Tauri (React + Rust) over Kotlin for Linux and Android
- [[0002-native-speaker-norms-as-ground-truth]] — Native-speaker norms are the ground truth for scoring
- [[0003-post-hoc-feedback]] — Post-hoc feedback for v1; realtime deferred
- [[0004-tsp-as-reference-corpus]] — TSP is the reference corpus; larger corpora extend it
- [[0005-acoustic-vowel-scoring-over-ctc-identity]] — Vowels scored acoustically; CTC used for alignment, not identity
- [[0006-tauri-engine-adapter-over-wasm]] — The frontend gets its geometry from Rust over Tauri, not from a WASM engine
- [[0007-browser-preview-replays-per-body-renders]] — The browser preview replays the engine's own per-body renders; only the app renders a continuous body
- [[0008-browser-preview-runs-the-drills-own-core]] — The browser preview runs the drill's own core, compiled to WebAssembly
- [[0009-the-engine-measures-the-learners-attempt]] — The engine measures the learner's own attempt, and the IPA reading is aligned to the target
- [[0010-mimona]] — The product is called Mimona


| # | Decision | Status | Owning doc |
| --- | --- | --- | --- |
| [0001](0001-tauri-over-kotlin.md) | Tauri (React + Rust) over Kotlin for Linux and Android | Accepted | [[lat.md/architecture/tauri-client]] |
| [0002](0002-native-speaker-norms-as-ground-truth.md) | Native-speaker norms are the ground truth for scoring | Accepted | [[lat.md/specs/scoring-spec]] |
| [0003](0003-post-hoc-feedback.md) | Post-hoc feedback for v1; realtime deferred | Accepted | [[lat.md/product/intent]] |
| [0004](0004-tsp-as-reference-corpus.md) | TSP is the reference corpus; larger corpora extend it | Accepted | [[lat.md/research/feasibility]] |
| [0005](0005-acoustic-vowel-scoring-over-ctc-identity.md) | Vowels scored acoustically; CTC used for alignment, not identity | Accepted | [[lat.md/specs/scoring-spec]] |
| [0006](0006-tauri-engine-adapter-over-wasm.md) | The frontend gets its geometry from Rust over Tauri, not from a WASM engine | Accepted | [[lat.md/architecture/tauri-client]] |
| [0007](0007-browser-preview-replays-per-body-renders.md) | The browser preview replays the engine's own per-body renders; only the app renders a continuous body | Superseded by ADR-0008 | [[lat.md/architecture/drill-surface]] |
| [0008](0008-browser-preview-runs-the-drills-own-core.md) | The browser preview runs the drill's own core, compiled to WebAssembly | Accepted | [[lat.md/architecture/drill-surface]] |
| [0009](0009-the-engine-measures-the-learners-attempt.md) | The engine measures the learner's own attempt, and the IPA reading is aligned to the target | Accepted | [[lat.md/architecture/drill-surface]] |
| [0010](0010-mimona.md) | The product is called Mimona | Accepted | [[lat.md/product/product]] |

## Rules of this log

The conventions this log follows: immutable records, one file per decision, why recorded over how.

- ADRs are **immutable**. To change a decision, write a new ADR and mark the old one
  `Superseded by ADR-NNNN`.
- One file, one decision. An ADR records **why**, never **how** — the how lives in
  [[lat.md/architecture/architecture]] and is linked, never duplicated.
- Filenames are zero-padded and monotonic: `0001-…`, `0002-…`.

## Status values

`Proposed` → `Accepted` → later `Deprecated` or `Superseded by ADR-NNNN`. Never edited after
`Accepted`; supersede instead.
