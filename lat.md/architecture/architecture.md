# Architecture

The system design of Phoneme Coach: a Tauri client wrapping Chimera's Rust core and its React UI, a scoring service, and the one tab we keep. Each document here owns the how behind a decision recorded in [[lat.md/adr/adr]].

> Eight documents: the system overview, the client, the core, the scoring service, the drill surface, the exercise runtime, the learner store, and the data flow.

## Index

The documents in this section and what each one owns.
- [[overview]] — The whole system: components, boundaries, and the attempt flow
- [[tauri-client]] — The Tauri v2 app: Rust commands, React frontend, Linux and Android
- [[drill-surface]] — The drill surface, trimmed from Chimera's five modes
- [[exercise-runtime]] — The three exercise templates, the session model, and the perception template
- [[scoring-service]] — The Python service that aligns, scores and holds the norms
- [[store]] — The learner's own store: attempts, scorecards, recordings, and progress
- [[platform-target]] — The platform architecture: the pack boundary, the providers, the runtime


| Doc | Owns |
| --- | --- |
| [[overview]] | The whole system: components, boundaries, and the end-to-end attempt flow |
| [[tauri-client]] | The Tauri v2 app: Rust commands, the React frontend, Linux and Android packaging |
| [[drill-surface]] | The drill surface, trimmed from Chimera's five modes |
| [[exercise-runtime]] | The exercise templates, the session model, and the perception template |
| [[scoring-service]] | The Python service that aligns, scores, and holds the reference norms |
| [[store]] | The learner's own store: the attempts, the scorecards, the recordings, and the progress |
| [[platform-target]] | The platform layers: language packs, assessment providers, the exercise runtime, the learner store |
| [research](../research/feasibility.md) | The verified Chimera capabilities this design depends on |

## Principles

The rules every document in this section honours.

- **One Rust core, two packaging targets.** Behaviour must not fork by platform.
  See [[lat.md/adr/0001-tauri-over-kotlin]].
- **Every score names a measurement and a reference distribution.** No exceptions.
  See [[lat.md/adr/0002-native-speaker-norms-as-ground-truth]].
- **The reference data is upstream's, and its licences travel with it.**
  See [[lat.md/adr/0004-tsp-as-reference-corpus]].
