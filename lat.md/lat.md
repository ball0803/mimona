# Phoneme Coach Knowledge Graph

Canonical knowledge graph for Phoneme Coach: an ELSA-style pronunciation coach built on the Chimera physical-model voice synthesiser, and the long-term direction that turns it into a language-independent platform.

> The canonical knowledge graph for Phoneme Coach. Every section id and wiki link resolves from this root, `lat.md/lat.md`.

- [[README]] — Entry point, reading order and conventions
- [[agents]] — The house rules for anyone changing this codebase
- [[adr]] — Architecture Decision Records: the settled forks and their consequences
- [[architecture]] — System design: client, core, scoring service, and the tab we keep
- [[plans]] — Task-level work plan with dependencies and per-phase gates
- [[product]] — Product intent, the native-speaking goal, curriculum scope, and the platform vision
- [[qa]] — Verification strategy, benchmarks, and the gates that can halt the build
- [[research]] — Feasibility, what Chimera actually provides, and the local environment
- [[specs]] — Technical specifications: the target contract and the scoring contract

## Graph map

Every section in the graph, what it holds, and when to read it.

| Section | Holds | Read it when |
| --- | --- | --- |
| [[research]] | Feasibility verdict, verified Chimera capabilities, environment facts, the gap against the platform vision, and the evidence behind the L1 strands | deciding whether to build at all, or what the vision still needs |
| [[architecture]] | Tauri client, Rust core, scoring service, the Speak+Play tab, the platform layers | shaping or changing the system |
| [[adr]] | Why each fork was settled the way it was | reviewing a decision, or proposing to change one |
| [[product]] | Who this is for, what "native speaking" means as a measurable goal, the curriculum and its evidence, the platform vision | changing scope or adding a feature |
| [[specs]] | The target spec, the scoring spec and the lesson-package spec — the contracts code must satisfy | writing or reviewing code |
| [[plans]] | Task IDs, dependencies, gates, the platform roadmap | picking up work, or checking what is left |
| [[qa]] | How each claim gets proven, including the MFA alignment benchmark | verifying anything |

## The two horizons

This graph holds two things at once, and they are not the same thing.

The **vertical slice** is what ships: an English pronunciation drill that renders a target from a
physical model, records the learner, and compares them. That is [[lat.md/plans/work-plan]] — tasks
`T0` to `T7`.

The **platform** is the long-term direction: the same application for any language, with a personal
pronunciation dictionary, three reusable exercise types, a curriculum, language packs, pluggable
assessment providers and community content packages. That is [[lat.md/product/vision]], assessed
against the code in [[lat.md/research/platform-gap]], designed in
[[lat.md/architecture/platform-target]], and planned in [[lat.md/plans/platform-roadmap]] — tasks
`P1` to `P7`.

Neither replaces the other. The slice is the substrate; the platform is where it goes next.

## Conventions

Every section opens with a leading paragraph of at most 250 characters. That sentence is the
section's identity in search results and in `lat locate` output; detail belongs in the
paragraphs and lists that follow it.

Source files link back into the graph with `// @lat: [[section-id]]` comments so the graph stays
anchored to the code it describes. See [[lat.md/research/feasibility]] for the verified facts this
graph rests on, and [[lat.md/plans/work-plan]] for the task list.
