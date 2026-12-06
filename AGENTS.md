# Phoneme Coach — Agent Orientation

Read this before changing anything. The knowledge graph in `lat.md/` is the source of truth for
what this project is, what has been decided, and what has been built.

> The full house rules live in the graph at `lat.md/agents/agent-rules.md`, and they apply here.

## What this project is

An ELSA-style English pronunciation coach. A learner hears a target word rendered from a
physical model of a human vocal tract, repeats it, and then sees how their formants, durations
and articulators differ from **native speakers'** — with the numeric target to move.

Chimera (MIT, pinned at `bd269c5d13e9dd04c099eec5fff769ccc5f52c43`) supplies the target audio,
the exact phoneme timings, the vowel formant targets and the articulator coordinates.

## The graph

```
lat.md/
├── README.md        entry point and reading order
├── lat.md           root index
├── research/        what was verified, and what this machine can run
├── product/         who it is for, the native-speaking goal, curriculum scope
├── architecture/    the Tauri client, the Rust core, the scoring service, the tab we keep
├── specs/           the target contract and the scoring contract
├── adr/             the settled forks and their consequences
├── plans/           task ids, dependencies, gates
├── qa/              how every claim gets proven
└── agents/          the house rules
```

## Commands

```bash
npm run lat:check            # validate the whole graph
lat locate "Section Name"    # find a section by id
lat section "file#Section"   # show a section with its links and refs
lat search "natural language" # semantic search across all sections
```

The `lat-md` MCP server is configured in `opencode.json`; `lat_locate`, `lat_section`,
`lat_search` and `lat_refs` are available as tools.

## Before starting work

- Run `lat search` for the relevant sections and read them before designing anything
  non-trivial.
- Check [[lat.md/agents/agent-rules]] for the hard rules. In short: research before code, no
  implementation without approval, ground every claim in the upstream source, never grade on
  ASR transcript text, and every score names a measurement and a reference distribution.

## Post-task checklist (REQUIRED)

- [ ] Update `lat.md/` if you added or changed meaningful implemented functionality,
  architecture, tests or behaviour. Keep it a snapshot of the current implemented state, not a
  journal.
- [ ] Run `lat check` — all validations must pass.

Do not consider a task done until both are complete.
