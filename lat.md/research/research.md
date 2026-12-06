# Research

What was verified before any code was written: the feasibility verdict, what Chimera actually provides, and what this machine can run.

> Every fact here was read in the source or produced by running a command — not recalled.

## Index

The documents in this section and what each one holds.
- [[feasibility]] — The verdict, the reasoning, the risks and the source map
- [[chimera-capabilities]] — The specific upstream APIs the design depends on
- [[environment]] — The local toolchain, the blockers, and the fix commands
- [[platform-gap]] — What the platform vision asks for against what the code actually does


| Doc | Holds |
| --- | --- |
| [[feasibility]] | The verdict, the architecture it implies, the risks, and the source map |
| [[chimera-capabilities]] | The specific Chimera APIs the design depends on, with file and line references |
| [[environment]] | The local toolchain, the blockers, and the exact fix commands |
| [[platform-gap]] | The current state measured against the platform vision, with the conflicts and constraints |

## How this research was done

Every claim was checked against the upstream source at commit
`bd269c5d13e9dd04c099eec5fff769ccc5f52c43`, or by running the command on this machine and
reading the output. Where a number appears, it came from one of those two places.

Three sources of external material were consulted and are recorded with their licences in
[[feasibility]]: the TSP Speech Database (Simplified BSD), the
`english_us_arpa` acoustic model and dictionary (CC BY 4.0), and the wav2vec2 phone CTC models.
