# Phoneme Coach knowledge graph

Entry point for the Phoneme Coach knowledge graph — the research, the architecture decisions, the contracts, and the plan, written as cross-linked markdown.

Every section below belongs to the graph. Section ids and wiki links resolve from the graph root, [[lat.md/lat.md]]. Source files link back into the graph with `// @lat: [[section-id]]` comments, so the graph stays anchored to the code it describes.

## Where to start

Read the section that matches the task at hand rather than the whole graph — each one is self-contained.

- [[research]] — feasibility, what Chimera actually provides, this machine's environment, and the gap between the code and the platform vision
- [[architecture]] — the Tauri client, the Rust core, the scoring service, the tab we keep, and the platform layers
- [[adr]] — the settled forks, with the consequences each one creates
- [[product]] — who this is for, what "native speaking" means as a measurable goal, the English pronunciation curriculum and its evidence, and the long-term platform direction
- [[specs]] — the target contract and the scoring contract that code must satisfy
- [[plans]] — the task-level work plan, its dependencies, its gates, and the platform roadmap
- [[qa]] — how every claim gets proven, and which benchmark can halt the build

## The one-paragraph version

What the app does, in one paragraph: hear a target, record yourself, see how you differ from a native speaker.

Phoneme Coach teaches English pronunciation by letting a learner hear a target word, record
themselves, and see exactly how their articulators and formants differ from a native speaker's.
Chimera supplies the target audio, the exact phoneme timings, the vowel formant targets, and the
articulator coordinates; the app scores the learner against real native-speaker norms rather
than against another synthesiser. See [[lat.md/research/feasibility]] for the evidence.

## The longer horizon

That paragraph is the **vertical slice**. The **platform** is where it goes next.

The platform is the same application for any language, with a personal pronunciation dictionary,
three reusable exercise types, a curriculum, language packs, pluggable assessment providers and
community content packages.

Four documents carry the platform, and they are read in this order:

| Document | What it answers |
| --- | --- |
| [[lat.md/product/vision]] | what the platform is for, and the principles that govern it |
| [[lat.md/research/platform-gap]] | what exists today against that vision, and where the two conflict |
| [[lat.md/architecture/platform-target]] | what the architecture becomes — the pack boundary, the providers, the runtime |
| [[lat.md/plans/platform-roadmap]] | the order of the work, with dependencies and acceptance criteria |

The open forks the platform raises are recorded alongside the existing ones in
[[lat.md/product/decisions]], as D8 to D14.

## Working with the graph

The graph is maintained with the `lat` CLI. `lat check` validates wiki links, `@lat:` code
references, section structure, and directory index consistency.

```bash
lat check                        # validate the whole graph
lat locate "Section Name"        # find a section by name
lat section "file#Section"       # show a section with its links and refs
lat refs "file#Section"          # find what references a section
lat search "natural language"    # semantic search across all sections
```

## Conventions

Every section opens with a leading paragraph of at most 250 characters — that sentence is the
section's identity in search results and command output. Detail goes in the paragraphs and lists
that follow.

A section records **what the project does and why**: design decisions with rationale, domain
concepts, contracts, constraints, and test specifications. It does not restate source code — the
code is the source of truth, and sections are the anchors it points back to.

To add a section, create the file, add it to its directory's index, link it from the root index
if the directory is new, then run `lat check`.
