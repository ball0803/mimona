# Plans

The task-level work plan, with dependencies, per-phase gates, and the critical path.

> Task ids are stable. A task is done when its exit criterion is met, not when the code compiles.

## Index

The documents in this section and what each one holds.
- [[work-plan]] — Every task, its dependencies, its exit criterion, and the gates
- [[platform-roadmap]] — The platform track: the phases, the new task ids, and the acceptance criteria


| Doc | Holds |
| --- | --- |
| [[work-plan]] | Every task, its dependencies, its exit criterion, and the gates between phases |
| [[platform-roadmap]] | The platform phases, the `P` task ids, and the acceptance criteria per phase |

## The two plans

`T` tasks are the **vertical** slice; `P` tasks are the **horizontal** platform.

`T` tasks build one language, one word, one attempt, all the way down. `P` tasks build the
platform the slice sits in: language independence, the dictionary, the exercise runtime, the
curriculum, packs, providers and packages.

The two compose; neither renumbers the other. See [[lat.md/plans/platform-roadmap]] for how they
fit.

## How to read it

Tasks are `T<phase>.<n>`. The dependency graph at the end shows the critical path; the gates
between phases are the points where the build can be stopped and re-planned. A gate that fails
means fix the thing behind the gate, not work around it.

## Phase shape

What each phase establishes, and the gate that has to pass before the next one.

| Phase | What it establishes | Gate |
| --- | --- | --- |
| 0 | the environment, the pinned build, the target contract | target timing and IPA are exact |
| 1 | the app shell and the target pipeline | a target renders and plays on both platforms |
| 2 | capture and alignment | ≥90 % phone-boundary agreement with MFA |
| 3 | scoring | every sub-score traces to a measurement and a norm |
| 4 | the drill loop and the visuals | a learner sees what to change and how to change it |
| 5 | norms at scale | optional, parallelisable |
| 6 | realtime coaching | optional, gated on the product decision |
| 7 | hardening | ongoing |

## Rules

The rules that govern how tasks are defined and when phases start.

- A phase does not start until the previous phase's gate passes.
- A task's exit criterion is written as an observable fact, not an intention.
- Scope changes are new tasks or new decisions, never edits to a settled one
  ([[lat.md/adr/adr]]).
