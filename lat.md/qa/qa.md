# Quality assurance

How every claim in this graph gets proven, and which benchmarks can halt the build.

> A claim without a named verification is a guess. This section names the verification for each.

## Index

The documents in this section and what each one holds.
- [[verification]] — The benchmark for each claim, and the gates between phases


| Doc | Holds |
| --- | --- |
| [[verification]] | The benchmark for each claim, and the gates between phases |

## The three claims that matter

Most of the design rests on three claims. Each has a benchmark, and each benchmark can fail.

| Claim | Benchmark | Consequence of failure |
| --- | --- | --- |
| Chimera gives exact target timings and targets | `render speech` mark line matches the `Plan` to the millisecond | the whole target contract is wrong |
| Forced alignment is accurate on learner audio | ≥90 % phone-boundary agreement with MFA on the TSP alignments | the product cannot locate the learner's phonemes; stop and fix alignment |
| Native norms are derivable and useful | per-phone distributions with a stated speaker count, sanity-checked against known vowel differences | the scoring contract is unanchored |

The second one is the gate that decides whether this works. It is checked against MFA ground truth
that upstream already provides, so no new corpus is needed to run it
([[lat.md/qa/verification]]).

## Verification layers

The layers of verification, what each covers, and when it runs.

| Layer | What it covers | When |
| --- | --- | --- |
| **Unit** | the normaliser, the vocab mapping, the scoring transforms, the norms derivation | every change |
| **Contract** | the target spec and the scoring spec against the reference implementation | when a spec changes |
| **Engine-backed** | the frontend's pure logic against the engine's own answers, taken from the WebAssembly build the browser preview runs | every change to synthesis or scoring |
| **Golden** | rendered target audio and scorecards against stored fixtures — **planned, not built yet** | every change to synthesis or scoring |
| **Benchmark** | alignment against MFA; norms against known acoustic facts | before each phase gate |
| **Manual** | the drill loop on Linux and on a real Android device | before any release |

## Golden fixtures

Two fixture sets, neither of which exists in the repository today:

- **Target fixtures** — for each curriculum word, the rendered audio plus the full target spec.
  A change in Chimera's planner, the inventory or the body definitions changes these, and the diff
  is reviewed as a *behavioural* change. **Not built yet.**
- **Score fixtures** — for a fixed set of recorded attempts, the phone timeline and the scorecard.
  A change in the scoring code changes these, and the diff shows exactly which sub-score moved
  and by how much. **Not built yet** — this is the planned Phase-3 item **T3.10**
  ([[lat.md/plans/work-plan]]).

What exists today is the layer beneath them: the frontend's pure logic is checked against the
**engine itself**, through the same WebAssembly build the browser preview runs
([[lat.md/adr/0008-browser-preview-runs-the-drills-own-core]]), so there is no stored render to
drift from. The golden diff is the reviewable unit of change for a system whose output is acoustic.

## Manual verification

The drill loop is verified by hand on both platforms, because two things cannot be automated:
whether the Android microphone path works at all, and whether a learner's eye can follow the
feedback. The manual script is in [[lat.md/qa/verification]].

## What QA does not cover in v1

The gaps left open in v1, listed so they are not mistaken for coverage.

- Load and performance testing beyond a single word attempt.
- Multi-device sync (there is none).
- Accessibility beyond what the vendored UI already provides — noted as a gap, not a claim.
