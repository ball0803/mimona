# Learner store

The durable record of what the learner tried: attempts, their scorecards, their recordings, and the progress that follows from them.

> One SQLite file the app owns outright, append-only where it matters, with a projection that makes per-phone progress a query.

## Why it lives in the client

The store is on the client's side of the boundary, not the service's: the app must work offline on the target side ([[lat.md/architecture/overview]]), and a learner's attempt cannot live in a compute service called over the network.

SQLite is one file the app owns outright — no server, no account, no migration service.

## The schema

Three tables, at schema version 1 (`PRAGMA user_version`).

| Table | Holds | Rule |
| --- | --- | --- |
| `attempts` | one row per attempt: the word, the focus, the body, the timestamp, the target version, the scorecard's version and JSON, the overall score, the excluded dimensions | **append-only** — a trigger refuses the update and the delete |
| `phone_assessments` | per attempt, per phone: the position, the IPA, and the five sub-scores as columns | **append-only**, and tied to the attempt that produced it |
| `recordings` | per attempt: the file name, the byte count, the sample rate, the duration | deletable — a retention policy will have to remove audio the learner no longer needs, while the attempt row still says what was attempted |

The append-only rule is not a style choice. A score that can change after the fact is not evidence of anything ([[lat.md/adr/0002-native-speaker-norms-as-ground-truth]]), and the store is where a score becomes durable.

## The scorecard is kept verbatim

The scorecard is the scoring service's own contract, and its JSON is snake_case ([[lat.md/specs/scoring-spec]]). The store keeps it exactly as it arrived, so what is stored can be compared with the spec line by line, and the drill reads back the same phones the service wrote.

The scorecard inside the attempt envelope is the one snake_case thing in an otherwise camelCase app: the app's own data is camelCase, the service's contract is not, and the mirror is spelled that way on purpose.

## The projection is for queries

`phone_assessments` holds one row per phone with the five scores as columns, so per-phone progress is an aggregate in SQL rather than a scan over JSON.

It is a projection of the scorecard, written in the same transaction, and it holds no score of its own: **the scorecard is the record, the projection is the index**.

The projection's score columns are built from the scorecard's own five sub-score names, so the index cannot drift from the contract it mirrors.

A repeated IPA inside one attempt counts once in the mean. The progress query groups by attempt and IPA first, and by IPA second, so a word with two /p/ in it cannot weigh twice in its own average.

## The commands

Four commands, all in the Rust core.

| Command | Returns |
| --- | --- |
| `record_attempt` | the attempt as the app lists attempts |
| `list_attempts` | the attempts, newest first |
| `attempt_phones` | one attempt's scorecard phones, as the scorecard wrote them |
| `phone_progress` | per-phone progress: how many attempts, how many scored, and each dimension's mean |

`attempt_phones` distinguishes two absences, because they mean different things: an attempt that was never written is an error, and an attempt that was written but never scored is an empty list.

## What v1 does not hold

The store's tables grow in the platform direction ([[lat.md/architecture/platform-target]]).

`words` for the dictionary, `imports` for provenance, `word_progress` and `phone_mastery` for the derived progress, and the exercise progress that schedules review. Those are later tasks, and they compose with this schema rather than replacing it.
