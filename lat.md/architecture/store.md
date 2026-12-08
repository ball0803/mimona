# Learner store

The durable record of what the learner tried: attempts, their scorecards, their recordings, and the progress that follows from them.

> One SQLite file the app owns outright, append-only where it matters, with a projection that makes per-phone progress a query.

## Why it lives in the client

The store is on the client's side of the boundary, not the service's: the app must work offline on the target side ([[lat.md/architecture/overview]]), and a learner's attempt cannot live in a compute service called over the network.

SQLite is one file the app owns outright — no server, no account, no migration service.

## The schema

Fifteen tables, at schema version 4 (`PRAGMA user_version`).

| Table | Holds | Rule |
| --- | --- | --- |
| `attempts` | one row per attempt: the word, the focus, the body, the timestamp, the target version, the scorecard's version and JSON, the overall score, the excluded dimensions | **append-only** — a trigger refuses the update and the delete |
| `phone_assessments` | per attempt, per phone: the position, the IPA, and the five sub-scores as columns | **append-only**, and tied to the attempt that produced it |
| `recordings` | per attempt: the file name, the byte count, the sample rate, the duration | deletable — a retention policy will have to remove audio the learner no longer needs, while the attempt row still says what was attempted |
| `exercise_sessions` | one row per exercise run: the template, the kind, the exercise, the parameters, the result, the timestamp | **append-only**, and kept apart from the three above |
| `words` | the dictionary entries: the text, the language, the reason it was saved, the import that added it, whether it is bookmarked, when it was saved | never deleted by an assessment; only an import removes the words it added |
| `word_variants` | one pronunciation of a word: the accent, the IPA, the syllable breakdown, whether it is the primary one | goes with the word |
| `phonemes` | the language's inventory: the stable phone key, the IPA that shows it, the manner | the key is not the IPA |
| `word_phones` | the ordered phones of one pronunciation, each with its stable key and its IPA | goes with the pronunciation |
| `word_attempts` | which word an attempt was about, the context it was made in, when | **append-only** — the context of an attempt is written once |
| `word_progress` | per word: first seen, last seen, attempt count, the latest overall, the first overall, the trend | derived, and recomputed from the attempts |
| `phone_mastery` | per language and phone: attempts, scored, mean, last | derived — this is what turns a list of words into a recurring-problem detector |
| `word_schedule` | per word: when it is next due, the interval, the rule that scheduled it, when it was last practised | the rule is stated to the learner |
| `imports` | which importer ran, over what source, when, how many entries | provenance, so an import can be undone |
| `import_entries` | the words an import added | goes with the import |
| `import_choices` | a reading an import could not choose for itself: the word, and the readings it may be read as | goes with the import, and is answered once |

The append-only rule is not a style choice. A score that can change after the fact is not evidence of anything ([[lat.md/adr/0002-native-speaker-norms-as-ground-truth]]), and the store is where a score becomes durable.

**An exercise session is not an attempt.** A perception run measures what the learner *heard*, not
what they said, so it never reaches `attempts`, `phone_assessments` or `recordings` — those three
are the scorecard's own, and a perception exercise has no scorecard. Its parameters and its result
are kept as they arrived, so the store learns nothing about what a run contains
([[lat.md/architecture/exercise-runtime]]).

**A word is never deleted by an assessment.** A word the learner saved by hand stays, because the
learner knew it was hard before any model said so
([[lat.md/product/vision]] → *The personal pronunciation dictionary*). Only an import may be
undone, and only for the words that import added.

## The word corpus

The dictionary's own tables: the words the learner saved, their pronunciations, the attempts made against them, and the review schedule that follows.

The corpus is the second layer of the store, and it is one SQLite file with the attempts, so a
word and the evidence about it cannot drift apart ([[lat.md/architecture/platform-target]] →
*Layer 5*).

**The phone's identity is a key, not an IPA string.** Two dictionaries write the same sound
differently — `r` and `ɹ` — so `phonemes.phone_id` is a stable key the language pack owns, and
the IPA is only how that phone is shown. The key is minted from the **engine's own** canonical
symbol, so it is the same phone in every dictionary and it survives a change of transcription.
The English inventory is not written out by hand: it is discovered by asking the engine — its
ARPAbet table for the base phones and its English front end for the allophones it writes into a
plan ([[lat.md/research/chimera-capabilities]]).

**The drill is what fills the corpus.** The drill is where the learner's voice is measured, so it
is where the attempt is written: the word the learner practised is saved once and reused after
that, the attempt carries the word, the focus, the body, the target contract's version, when it
was made and the learner's own WAV, and the attempt is linked to the word it was about with the
drill's context. The attempt is written with **no scorecard**, because the scoring service does
not exist yet and a score without a reference distribution is not a score
([[lat.md/agents/agent-rules]] → *Every score names a measurement and a reference*). The
measurement itself — the target's IPA against the IPA the engine heard — stays in the drill, and
the store keeps the evidence that the attempt happened.
([[lat.md/architecture/drill-surface]] → *The drill loop*)

**Search never dead-ends on an unsaved word.** The dictionary's text search still lists saved
matches under its language, collection and phone filters. When no row in that filtered result
exactly matches the typed text, it offers a lookup row. Opening the row asks `list_words` for an
exact case-insensitive `en-US` match without those filters: a saved match opens its record, and
anything else is planned and rendered by `render_target`. The lookup shows the engine's own IPA,
phones, lexical stress, planned durations and reference audio; attempts, scores, schedule and
recommendations are named as absent rather than invented. Saving repeats the exact-match guard,
then writes `reason = manual` with the engine's IPA when rendering succeeded, and refreshes the
list and collections. The current target contract carries no syllable index, so the lookup shows
stress per phone and says that syllable boundaries are unavailable; it never derives them.

**The practice queue is six questions, not a second copy of the words.** Each collection is a
query over the corpus, with its own named threshold: `problematic` (the latest attempt has a
phone below the correctness floor), `low_score` (the mean overall is below the floor, with at
least two attempts), `phone` (the words containing a given phone), `improved` (the latest overall
is at least the improvement margin above the first, and still below the reinforcement ceiling),
`due` (the schedule is past) and `bookmarked`. The recurring-problem detector is a query over
`phone_mastery`, not a new subsystem: a phone that is in several saved words is the learner's
recurring problem, and the `phone` collection names the words. A phone that has been measured
ranks above one that has not, because a phone nobody has been measured on is not yet known to be
weak.

**A schedule states its rule.** A word's next review is not only a date: the rule that chose it
is written beside the interval, in one table in the code, so the sentence the learner reads and
the number the store keeps cannot drift apart
([[lat.md/product/learning-path]] → *R-6 — Spacing, not repetition*).

**Deleting an import removes exactly what it added.** A word the import added and that carries no
attempt goes, with its pronunciations and its phones; a word that carries an attempt stays,
because the attempt is the evidence, and the report says how many were kept and how many were
removed. `words.source_import` is plain text with no foreign key, so a word that survives its
import does not point at a row that is gone. The deletion is **one act**: the import, its entries
and the words it added are written in a single transaction, so it either happens entirely or not
at all, and a half-applied deletion cannot leave words behind that nothing is left to remove.

## The scorecard is kept verbatim

The scorecard is the scoring service's own contract, and its JSON is snake_case ([[lat.md/specs/scoring-spec]]). The store keeps it exactly as it arrived, so what is stored can be compared with the spec line by line, and the drill reads back the same phones the service wrote.

The scorecard inside the attempt envelope is the one snake_case thing in an otherwise camelCase app: the app's own data is camelCase, the service's contract is not, and the mirror is spelled that way on purpose.

## The projection is for queries

`phone_assessments` holds one row per phone with the five scores as columns, so per-phone progress is an aggregate in SQL rather than a scan over JSON.

It is a projection of the scorecard, written in the same transaction, and it holds no score of its own: **the scorecard is the record, the projection is the index**.

The projection's score columns are built from the scorecard's own five sub-score names, so the index cannot drift from the contract it mirrors.

A repeated IPA inside one attempt counts once in the mean. The progress query groups by attempt and IPA first, and by IPA second, so a word with two /p/ in it cannot weigh twice in its own average.

## The commands

Nineteen commands: the store's six, the corpus's eleven, and the importer's two.

| Command | Returns |
| --- | --- |
| `record_attempt` | the attempt as the app lists attempts |
| `list_attempts` | the attempts, newest first |
| `attempt_phones` | one attempt's scorecard phones, as the scorecard wrote them |
| `phone_progress` | per-phone progress: how many attempts, how many scored, and each dimension's mean |
| `record_exercise_session` | the scored run, after the session is written |
| `list_exercise_sessions` | the exercise sessions, newest first |
| `save_word` | the word, as it was saved |
| `list_words` | the words, filtered by language, collection, phone or text |
| `word_record` | a whole word: its pronunciations, its attempts, its per-phone assessment, what to work on |
| `practice_collections` | the six collections, each with its count |
| `recurring_phones` | the phones that repeat across the saved words |
| `schedule_word` | when the word is next due, and the rule that scheduled it |
| `due_words` | the words whose review is due |
| `link_attempt` | the attempt, linked to its word and its context |
| `delete_import` | how many words the import removed, and how many were kept |
| `pending_import_choices` | the readings an import could not choose, and the alternatives each one has |
| `confirm_import_choice` | the word, written with the reading the learner picked |
| `import_dictionary` | what the import did: the words written, the readings to confirm, and the entries that could not be read |
| `dictionary_importers` | the importers the app can import with, and the formats each accepts |

`attempt_phones` distinguishes two absences, because they mean different things: an attempt that was never written is an error, and an attempt that was written but never scored is an empty list.

## What v1 does not hold

The store's tables grow in the platform direction ([[lat.md/architecture/platform-target]]).

The word corpus is in the store now: `words`, `word_variants`, `phonemes`, `word_phones`,
`word_attempts`, `word_progress`, `phone_mastery`, `word_schedule`, `imports` and
`import_entries`. What is still to come is the exercise progress that schedules review, and the
lesson progress that a curriculum reads — those compose with this schema rather than replacing
it.
