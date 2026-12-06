# Agents

The rules that govern work in this repository, kept inside the graph so they survive a session and a compaction.

> One document: the house rules for anyone — human or agent — changing this codebase.

## Index

The documents in this section and what each one holds.

- [[agent-rules]] — The hard rules, and the reason behind each one

## How to use the graph

Query it before designing anything non-trivial, and update it in the same commit as the
behaviour it describes. Bare paths in comments are not checked; only `[[wiki links]]` and
`// @lat:` references are.

```bash
lat check                        # validate the whole graph
lat locate "Section Name"        # find a section by name
lat section "file#Section"       # show a section with its links and refs
lat refs "file#Section"          # find what references a section
lat search "natural language"    # semantic search across all sections
```
