# Specifications

The contracts code must satisfy: what a target is, and what a score is. Both are frozen interfaces between the client, the core and the scoring service.

> Two specs in v1: the target contract and the scoring contract. Anything that needs a third is a sign the boundary is wrong.

## Index

The contracts this section holds, and what each one binds.
- [[target-spec]] — The target: audio, phoneme timings, and the parameters to score against
- [[scoring-spec]] — The scorecard: five sub-scores, each with a measurement and a reference
- [[lesson-package]] — The lesson package: what a lesson declares, what it may score, and what it must say when it cannot


| Spec | Contract |
| --- | --- |
| [[target-spec]] | The target: audio, phoneme timings, and the physical parameters to score against |
| [[scoring-spec]] | The scorecard: five sub-scores, each with a measurement and a reference distribution |
| [[lesson-package]] | The lesson package: a content contract for a lesson, and the rules it must obey |

## Boundary

The client sends **audio plus the target phone sequence** to the scoring service, and receives
**a phone timeline plus a scorecard** back. Both directions are specified; nothing else crosses.

| Direction | Payload | Spec |
| --- | --- | --- |
| client → service | recorded PCM, the target's phone sequence and timings | [[lat.md/specs/target-spec]] |
| service → client | phone timeline, measurements, sub-scores | [[lat.md/specs/scoring-spec]] |
| client → core | word, body, focus phoneme | [[lat.md/specs/target-spec]] |
| core → client | target audio, plan, targets | [[lat.md/specs/target-spec]] |

**The lesson package is not a third boundary.** It binds nothing that crosses a process: it is the
content contract a lesson obeys, sitting on the client side of the boundary above. It is specified
here because a lesson that violates it produces a score that cannot be explained, not because it
opens a new one.

## Versioning

Both specs carry a `version` field. The service rejects an unknown version rather than guessing,
because a silently mismatched scoring formula produces plausible-looking wrong scores — the worst
failure mode this product has.
