//! The learner store: what the learner tried, what was scored, and how far along they are.
//!
//! WHY THIS LIVES IN THE CORE: the client owns attempt history, and the app must work offline on
//! the target side ([[lat.md/architecture/overview]]), so the durable record of what the learner
//! tried cannot live in the scoring service. SQLite is one file the app owns outright — no
//! server, no account, no migration service.
//!
//! THE SCORECARD IS KEPT VERBATIM: the scorecard is the scoring service's own contract, and its
//! JSON is snake_case ([[lat.md/specs/scoring-spec]]). The store keeps the scorecard exactly as it
//! arrived, so what is stored can be compared with the spec line by line, and the drill reads the
//! same phones back that the service wrote.
//!
//! THE PROJECTION IS FOR QUERIES: `phone_assessments` holds one row per phone with the five
//! scores as columns, so per-phone progress is an aggregate in SQL rather than a scan over JSON.
//! It is a projection of the scorecard, written in the same transaction, and it holds no score of
//! its own: the scorecard is the record, the projection is the index.
//!
//! WHAT IS APPEND-ONLY: an attempt and the phone assessments under it are never rewritten.
//! Triggers refuse the update and the delete, because a score that can change after the fact is
//! not evidence of anything ([[lat.md/adr/0002-native-speaker-norms-as-ground-truth]]). A
//! recording stays deletable, because a retention policy will have to remove audio the learner no
//! longer needs; the attempt row still says what was attempted.
//!
//! AN EXERCISE SESSION IS NOT AN ATTEMPT: a perception run measures what the learner heard, not
//! what they said, so it is kept as its own table as an opaque blob — the template's parameters
//! and the template's result, kept as they arrived. It never reaches `attempts`,
//! `phone_assessments` or `recordings`, because those three are the scorecard's own and a
//! perception exercise has no scorecard ([[lat.md/specs/lesson-package]] §3 R-6).

// @lat: [[lat.md/architecture/exercise-runtime]]

use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::Engine;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use ulid::Ulid;

use crate::exercise::{self, ExerciseSession, Template};
use crate::scorecard::{self, Scorecard};

/// The schema version this code writes. It is the database's `PRAGMA user_version`.
///
/// IT IS BUMPED FOR EVERY TABLE THAT IS ADDED: the schema batch only runs when the version
/// differs, so a table added without a bump would never appear on a database that is already
/// open.
const SCHEMA_VERSION: i64 = 4;

/// The database file's name, inside the app's data folder.
const DATABASE_NAME: &str = "phoneme-coach.sqlite3";

/// The folder the recordings live in, inside the app's data folder.
const RECORDINGS_DIR: &str = "recordings";

/// The longest an attempt id may be. It names a row and a file, so it is kept short.
const MAX_ATTEMPT_ID: usize = 64;

/// The most attempts `list_attempts` will ever return.
const MAX_ATTEMPTS: u32 = 500;

/// The attempts `list_attempts` returns when the caller does not say.
const DEFAULT_ATTEMPTS: u32 = 50;

/// The most exercise sessions `list_exercise_sessions` will ever return.
const MAX_SESSIONS: u32 = 500;

/// The exercise sessions `list_exercise_sessions` returns when the caller does not say.
const DEFAULT_SESSIONS: u32 = 50;

/// The schema. Every statement is idempotent, so opening a store twice is harmless.
const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS attempts (
    id                TEXT    NOT NULL PRIMARY KEY,
    word              TEXT    NOT NULL,
    focus             TEXT,
    body              TEXT    NOT NULL,
    created_at_ms     INTEGER NOT NULL,
    target_version    INTEGER NOT NULL,
    scorecard_version INTEGER,
    scorecard_json    TEXT,
    overall           REAL,
    excluded_json     TEXT    NOT NULL DEFAULT '[]'
);

CREATE TABLE IF NOT EXISTS phone_assessments (
    attempt_id   TEXT    NOT NULL,
    position     INTEGER NOT NULL,
    ipa          TEXT    NOT NULL,
    correctness  REAL,
    accuracy     REAL,
    fluency      REAL,
    completeness REAL,
    prosody      REAL,
    PRIMARY KEY (attempt_id, position),
    FOREIGN KEY (attempt_id) REFERENCES attempts(id)
);

CREATE TABLE IF NOT EXISTS recordings (
    attempt_id  TEXT    NOT NULL PRIMARY KEY,
    file_name   TEXT    NOT NULL,
    bytes       INTEGER NOT NULL,
    sample_rate INTEGER NOT NULL,
    duration_s  REAL    NOT NULL,
    FOREIGN KEY (attempt_id) REFERENCES attempts(id)
);

CREATE TABLE IF NOT EXISTS exercise_sessions (
    id              TEXT NOT NULL PRIMARY KEY,
    template        TEXT NOT NULL,
    kind            TEXT NOT NULL,
    exercise_id     TEXT NOT NULL,
    parameters_json TEXT NOT NULL,
    result_json     TEXT NOT NULL,
    at              TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS phone_assessments_by_ipa ON phone_assessments (ipa);

CREATE INDEX IF NOT EXISTS exercise_sessions_by_exercise ON exercise_sessions (exercise_id);

CREATE TRIGGER IF NOT EXISTS attempts_are_append_only_update
BEFORE UPDATE ON attempts
BEGIN
    SELECT RAISE(ABORT, 'an attempt is never rewritten');
END;

CREATE TRIGGER IF NOT EXISTS attempts_are_append_only_delete
BEFORE DELETE ON attempts
BEGIN
    SELECT RAISE(ABORT, 'an attempt is never deleted');
END;

CREATE TRIGGER IF NOT EXISTS phone_assessments_are_append_only_update
BEFORE UPDATE ON phone_assessments
BEGIN
    SELECT RAISE(ABORT, 'a phone assessment is never rewritten');
END;

CREATE TRIGGER IF NOT EXISTS phone_assessments_are_append_only_delete
BEFORE DELETE ON phone_assessments
BEGIN
    SELECT RAISE(ABORT, 'a phone assessment is never deleted');
END;

CREATE TRIGGER IF NOT EXISTS exercise_sessions_are_append_only_update
BEFORE UPDATE ON exercise_sessions
BEGIN
    SELECT RAISE(ABORT, 'an exercise session is never rewritten');
END;

CREATE TRIGGER IF NOT EXISTS exercise_sessions_are_append_only_delete
BEFORE DELETE ON exercise_sessions
BEGIN
    SELECT RAISE(ABORT, 'an exercise session is never deleted');
END;

CREATE TABLE IF NOT EXISTS words (
    id            TEXT    NOT NULL PRIMARY KEY,
    text          TEXT    NOT NULL,
    language      TEXT    NOT NULL,
    reason        TEXT    NOT NULL,
    source_import TEXT,
    bookmarked    INTEGER NOT NULL DEFAULT 0,
    created_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS word_variants (
    id             TEXT    NOT NULL PRIMARY KEY,
    word_id        TEXT    NOT NULL REFERENCES words(id),
    accent         TEXT    NOT NULL,
    ipa            TEXT    NOT NULL,
    syllables      TEXT,
    primary_variant INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS phonemes (
    language TEXT NOT NULL,
    phone_id TEXT NOT NULL,
    ipa      TEXT NOT NULL,
    kind     TEXT,
    PRIMARY KEY (language, phone_id)
);

CREATE TABLE IF NOT EXISTS word_phones (
    variant_id TEXT    NOT NULL REFERENCES word_variants(id),
    position   INTEGER NOT NULL,
    phone_id   TEXT    NOT NULL,
    ipa        TEXT    NOT NULL,
    PRIMARY KEY (variant_id, position)
);

CREATE TABLE IF NOT EXISTS word_attempts (
    attempt_id     TEXT    NOT NULL PRIMARY KEY REFERENCES attempts(id),
    word_id        TEXT    NOT NULL REFERENCES words(id),
    context_kind   TEXT    NOT NULL,
    context_ref    TEXT,
    recorded_at_ms INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS word_progress (
    word_id       TEXT    NOT NULL PRIMARY KEY REFERENCES words(id),
    first_seen_ms INTEGER NOT NULL,
    last_seen_ms  INTEGER NOT NULL,
    attempts      INTEGER NOT NULL,
    overall       REAL,
    first_overall REAL,
    trend         REAL
);

CREATE TABLE IF NOT EXISTS phone_mastery (
    language TEXT    NOT NULL,
    phone_id TEXT    NOT NULL,
    attempts INTEGER NOT NULL,
    scored   INTEGER NOT NULL,
    mean     REAL,
    last     REAL,
    PRIMARY KEY (language, phone_id)
);

CREATE TABLE IF NOT EXISTS word_schedule (
    word_id          TEXT    NOT NULL PRIMARY KEY REFERENCES words(id),
    due_at_ms        INTEGER NOT NULL,
    interval_days    INTEGER NOT NULL,
    rule             TEXT    NOT NULL,
    last_practiced_ms INTEGER
);

CREATE TABLE IF NOT EXISTS imports (
    id          TEXT    NOT NULL PRIMARY KEY,
    importer_id TEXT    NOT NULL,
    source      TEXT    NOT NULL,
    at_ms       INTEGER NOT NULL,
    entries     INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS import_entries (
    import_id TEXT NOT NULL REFERENCES imports(id),
    word_id   TEXT NOT NULL REFERENCES words(id),
    PRIMARY KEY (import_id, word_id)
);

CREATE TABLE IF NOT EXISTS import_choices (
    id                TEXT    NOT NULL PRIMARY KEY,
    import_id         TEXT    NOT NULL REFERENCES imports(id),
    word              TEXT    NOT NULL,
    language          TEXT    NOT NULL,
    accent            TEXT,
    syllables         TEXT,
    alternatives_json TEXT    NOT NULL
);

CREATE INDEX IF NOT EXISTS words_by_language        ON words (language);
CREATE INDEX IF NOT EXISTS words_by_text            ON words (text);
CREATE INDEX IF NOT EXISTS word_attempts_by_word    ON word_attempts (word_id);
CREATE INDEX IF NOT EXISTS word_phones_by_variant   ON word_phones (variant_id);
CREATE INDEX IF NOT EXISTS phone_mastery_by_phone   ON phone_mastery (language, phone_id);
CREATE INDEX IF NOT EXISTS word_schedule_by_due     ON word_schedule (due_at_ms);
CREATE INDEX IF NOT EXISTS import_choices_by_import ON import_choices (import_id);

CREATE TRIGGER IF NOT EXISTS word_attempts_are_append_only_update
BEFORE UPDATE ON word_attempts
BEGIN
    SELECT RAISE(ABORT, 'a word attempt context is never rewritten');
END;
"#;

/// The per-phone progress, derived from the assessments.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PhoneProgress {
    /// the phone's IPA
    pub ipa: String,
    /// how many attempts contain this phone
    pub attempts: u32,
    /// how many of those attempts scored it on at least one dimension
    pub scored: u32,
    /// whether the target phone was produced
    pub correctness: Option<DimensionProgress>,
    /// how close the formants are to the native band
    pub accuracy: Option<DimensionProgress>,
    /// how the duration compares to the native distribution
    pub fluency: Option<DimensionProgress>,
    /// which phones were actually produced
    pub completeness: Option<DimensionProgress>,
    /// the F0 contour, the stress peak and the intonation
    pub prosody: Option<DimensionProgress>,
}

/// One dimension's progress over the attempts that scored it.
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DimensionProgress {
    /// the mean of the scored values
    pub mean: f64,
    /// how many attempts contributed to the mean
    pub scored: u32,
}

/// One attempt, as the app lists them.
#[derive(Serialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AttemptRow {
    /// the attempt's id
    pub id: String,
    /// the word the learner was asked to say
    pub word: String,
    /// the phone the item was about
    pub focus: Option<String>,
    /// the body the target was rendered for
    pub body: String,
    /// when the attempt was made, in milliseconds since the epoch
    pub created_at_ms: i64,
    /// the target contract's version
    pub target_version: u32,
    /// the scorecard's version, when the attempt was scored
    pub scorecard_version: Option<u32>,
    /// the attempt's overall score
    pub overall: Option<f64>,
    /// the dimensions left out of the overall mean
    pub excluded: Vec<String>,
    /// whether the attempt has a recording
    pub has_recording: bool,
}

/// What the drill hands the store to record an attempt.
///
/// The envelope is camelCase, like the rest of the app's own data. The scorecard inside it is the
/// scoring service's own, and stays snake_case.
#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AttemptInput {
    /// the attempt's id, when the caller already has one
    #[serde(default)]
    pub id: Option<String>,
    /// the word the learner was asked to say
    pub word: String,
    /// the phone the item was about
    #[serde(default)]
    pub focus: Option<String>,
    /// the body the target was rendered for
    pub body: String,
    /// the target contract's version
    pub target_version: u32,
    /// when the attempt was made, in milliseconds since the epoch
    #[serde(default)]
    pub created_at_ms: Option<i64>,
    /// the scorecard, when the attempt has been scored
    #[serde(default)]
    pub scorecard: Option<Scorecard>,
    /// the recording, when the attempt has one
    #[serde(default)]
    pub recording: Option<RecordingInput>,
}

/// A recording, as it comes off the microphone.
///
/// The audio is base64 rather than raw bytes because Tauri's raw IPC body is not available on
/// Android ([[lat.md/architecture/tauri-client]]), and a base64 string crosses the same JSON
/// boundary as everything else.
#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecordingInput {
    /// the WAV file, base64 encoded
    pub wav_base64: String,
}

/// The learner store: the database, and the folder it lives in.
///
/// The connection is opened on first use rather than when the app starts, so a machine that
/// cannot write to its data folder still starts the app and says so when the store is used.
pub struct Store {
    /// the app's data folder
    root: PathBuf,
    /// the open database, once it has been opened
    connection: Mutex<Option<Connection>>,
}

impl Store {
    /// A store rooted at a folder.
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            connection: Mutex::new(None),
        }
    }

    /// Run `work` against the database, opening it if this is the first call.
    pub(crate) fn with_connection<T>(
        &self,
        work: impl FnOnce(&Connection) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut held = self
            .connection
            .lock()
            .map_err(|_| "the store's lock is poisoned".to_string())?;
        if held.is_none() {
            let connection = open_database(&self.root)?;
            *held = Some(connection);
        }
        let connection = held
            .as_ref()
            .ok_or("the store's database could not be opened")?;
        work(connection)
    }

    /// Record an attempt, and return it as the app lists attempts.
    pub fn record(&self, input: AttemptInput) -> Result<AttemptRow, String> {
        let attempt = Attempt::prepare(input)?;
        let written = self.write(attempt)?;
        Ok(written)
    }

    /// The attempts, newest first.
    pub fn list(&self, limit: Option<u32>) -> Result<Vec<AttemptRow>, String> {
        let limit = limit.unwrap_or(DEFAULT_ATTEMPTS).clamp(1, MAX_ATTEMPTS);
        self.with_connection(|connection| {
            let mut statement = connection
                .prepare(
                    "SELECT a.id, a.word, a.focus, a.body, a.created_at_ms, a.target_version,
                            a.scorecard_version, a.overall, a.excluded_json,
                            EXISTS (SELECT 1 FROM recordings r WHERE r.attempt_id = a.id)
                       FROM attempts a
                      ORDER BY a.created_at_ms DESC, a.id DESC
                      LIMIT ?1",
                )
                .map_err(|e| format!("the attempts could not be read: {e}"))?;
            let rows = statement
                .query_map(params![limit], read_attempt_row)
                .map_err(|e| format!("the attempts could not be read: {e}"))?;
            let mut attempts = Vec::new();
            for row in rows {
                attempts.push(row.map_err(|e| format!("an attempt could not be read: {e}"))?);
            }
            Ok(attempts)
        })
    }

    /// The scorecard's phones for one attempt, as the scorecard wrote them.
    pub fn phones(&self, attempt_id: &str) -> Result<Vec<scorecard::PhoneScore>, String> {
        self.with_connection(|connection| {
            let stored: Option<Option<String>> = connection
                .query_row(
                    "SELECT scorecard_json FROM attempts WHERE id = ?1",
                    params![attempt_id],
                    |row| row.get(0),
                )
                .optional()
                .map_err(|e| format!("the attempt could not be read: {e}"))?;
            let scorecard_json = match stored {
                None => return Err(format!("there is no attempt with the id {attempt_id}")),
                Some(None) => return Ok(Vec::new()),
                Some(Some(json)) => json,
            };
            let card: Scorecard = serde_json::from_str(&scorecard_json)
                .map_err(|e| format!("the attempt's scorecard could not be read: {e}"))?;
            Ok(card.phones)
        })
    }

    /// The per-phone progress, for one phone or for all of them.
    pub fn progress(&self, ipa: Option<&str>) -> Result<Vec<PhoneProgress>, String> {
        self.with_connection(|connection| {
            let mut statement = connection
                .prepare(
                    "WITH per_attempt AS (
                         SELECT attempt_id,
                                ipa,
                                AVG(correctness)  AS correctness,
                                AVG(accuracy)     AS accuracy,
                                AVG(fluency)      AS fluency,
                                AVG(completeness) AS completeness,
                                AVG(prosody)      AS prosody
                           FROM phone_assessments
                          WHERE (?1 IS NULL OR ipa = ?1)
                          GROUP BY attempt_id, ipa
                     )
                     SELECT ipa,
                            COUNT(*) AS attempts,
                            SUM(CASE WHEN correctness IS NOT NULL
                                      OR accuracy IS NOT NULL
                                      OR fluency IS NOT NULL
                                      OR completeness IS NOT NULL
                                      OR prosody IS NOT NULL
                                     THEN 1 ELSE 0 END) AS scored,
                            COUNT(correctness)  AS scored_correctness,
                            AVG(correctness)    AS mean_correctness,
                            COUNT(accuracy)     AS scored_accuracy,
                            AVG(accuracy)       AS mean_accuracy,
                            COUNT(fluency)      AS scored_fluency,
                            AVG(fluency)        AS mean_fluency,
                            COUNT(completeness) AS scored_completeness,
                            AVG(completeness)   AS mean_completeness,
                            COUNT(prosody)      AS scored_prosody,
                            AVG(prosody)        AS mean_prosody
                       FROM per_attempt
                      GROUP BY ipa
                      ORDER BY ipa",
                )
                .map_err(|e| format!("the progress could not be read: {e}"))?;
            let rows = statement
                .query_map(params![ipa], read_progress)
                .map_err(|e| format!("the progress could not be read: {e}"))?;
            let mut progress = Vec::new();
            for row in rows {
                progress.push(row.map_err(|e| format!("the progress could not be read: {e}"))?);
            }
            Ok(progress)
        })
    }

    /// Record an exercise session, and return it as it was stored.
    ///
    /// THE SESSION IS A BLOB: the parameters and the result are kept exactly as they arrived, so
    /// the template that wrote them reads back what it wrote and the store learns nothing about
    /// what a perception run contains.
    pub fn record_session(&self, session: ExerciseSession) -> Result<ExerciseSession, String> {
        let mut session = session;
        if session.id.trim().is_empty() {
            session.id = format!("ses_{}", Ulid::from_datetime(SystemTime::now()));
        }
        check_session_id(&session.id)?;
        if session.exercise_id.trim().is_empty() {
            return Err("the session names no exercise".to_string());
        }
        if session.kind.trim().is_empty() {
            return Err("the session names no kind".to_string());
        }
        if session.at.trim().is_empty() {
            session.at = exercise::now_rfc3339();
        }

        let parameters_json = serde_json::to_string(&session.parameters)
            .map_err(|e| format!("the session's parameters could not be read: {e}"))?;
        let result_json = serde_json::to_string(&session.result)
            .map_err(|e| format!("the session's result could not be read: {e}"))?;
        let template = session.template.name().to_string();

        self.with_connection(|connection| {
            connection
                .execute(
                    "INSERT INTO exercise_sessions
                         (id, template, kind, exercise_id, parameters_json, result_json, at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![
                        session.id,
                        template,
                        session.kind,
                        session.exercise_id,
                        parameters_json,
                        result_json,
                        session.at,
                    ],
                )
                .map_err(|e| {
                    if is_unique_violation(&e) {
                        format!("there is already a session with the id {}", session.id)
                    } else {
                        format!("the session could not be written: {e}")
                    }
                })?;
            Ok(())
        })?;

        Ok(session)
    }

    /// The exercise sessions, newest first.
    ///
    /// THE ORDER IS THE TIMESTAMP'S: the sessions carry the time they were run, and they are
    /// listed in the reverse of it, so the learner sees the last thing they did first.
    pub fn list_sessions(&self, limit: Option<u32>) -> Result<Vec<ExerciseSession>, String> {
        let limit = limit.unwrap_or(DEFAULT_SESSIONS).clamp(1, MAX_SESSIONS);
        self.with_connection(|connection| {
            let mut statement = connection
                .prepare(
                    "SELECT id, template, kind, exercise_id, parameters_json, result_json, at
                       FROM exercise_sessions
                      ORDER BY at DESC, id DESC
                      LIMIT ?1",
                )
                .map_err(|e| format!("the exercise sessions could not be read: {e}"))?;
            let rows = statement
                .query_map(params![limit], read_session_row)
                .map_err(|e| format!("the exercise sessions could not be read: {e}"))?;
            let mut sessions = Vec::new();
            for row in rows {
                sessions.push(row.map_err(|e| format!("a session could not be read: {e}"))?);
            }
            Ok(sessions)
        })
    }

    /// Write a prepared attempt: the rows, and the recording.
    fn write(&self, attempt: Attempt) -> Result<AttemptRow, String> {
        // The recording is written to its own folder, beside the database rather than inside it.
        let recordings = self.root.join(RECORDINGS_DIR);
        let mut written: Option<PathBuf> = None;

        let result = self.with_connection(|connection| {
            let transaction = connection
                .unchecked_transaction()
                .map_err(|e| format!("the attempt could not be written: {e}"))?;

            let card = attempt.scorecard.as_ref();
            let (excluded, scorecard_json) = match card {
                Some(card) => (
                    serde_json::to_string(&card.totals.excluded)
                        .map_err(|e| format!("the scorecard's excluded list could not be read: {e}"))?,
                    Some(
                        serde_json::to_string(card)
                            .map_err(|e| format!("the scorecard could not be written: {e}"))?,
                    ),
                ),
                None => ("[]".to_string(), None),
            };
            transaction
                .execute(
                    "INSERT INTO attempts
                         (id, word, focus, body, created_at_ms, target_version,
                          scorecard_version, scorecard_json, overall, excluded_json)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                    params![
                        attempt.id,
                        attempt.word,
                        attempt.focus,
                        attempt.body,
                        attempt.created_at_ms,
                        attempt.target_version,
                        card.map(|card| card.version),
                        scorecard_json,
                        card.and_then(|card| card.totals.overall),
                        excluded,
                    ],
                )
                .map_err(|e| {
                    if is_unique_violation(&e) {
                        format!("there is already an attempt with the id {}", attempt.id)
                    } else {
                        format!("the attempt could not be written: {e}")
                    }
                })?;

            if let Some(card) = card {
                for (position, phone) in card.phones.iter().enumerate() {
                    write_phone(&transaction, &attempt.id, position as i64, phone)
                        .map_err(|e| format!("the attempt's phones could not be written: {e}"))?;
                }
            }

            // The recording's file is written before the rows are committed, and taken away again
            // if the commit fails: a file with no row is a leftover, a row with no file is a lie.
            if let Some(recording) = attempt.recording.as_ref() {
                let path = write_recording(&recordings, &attempt.id, recording)?;
                written = Some(path);
                transaction
                    .execute(
                        "INSERT INTO recordings (attempt_id, file_name, bytes, sample_rate, duration_s)
                         VALUES (?1, ?2, ?3, ?4, ?5)",
                        params![
                            attempt.id,
                            recording_file_name(&attempt.id),
                            recording.bytes.len() as i64,
                            recording.sample_rate,
                            recording.duration_s,
                        ],
                    )
                    .map_err(|e| format!("the recording could not be written: {e}"))?;
            }

            transaction
                .commit()
                .map_err(|e| format!("the attempt could not be written: {e}"))?;

            Ok(AttemptRow {
                id: attempt.id.clone(),
                word: attempt.word.clone(),
                focus: attempt.focus.clone(),
                body: attempt.body.clone(),
                created_at_ms: attempt.created_at_ms,
                target_version: attempt.target_version,
                scorecard_version: card.map(|card| card.version),
                overall: card.and_then(|card| card.totals.overall),
                excluded: card
                    .map(|card| card.totals.excluded.clone())
                    .unwrap_or_default(),
                has_recording: attempt.recording.is_some(),
            })
        });

        if result.is_err() {
            if let Some(path) = written {
                let _ = std::fs::remove_file(path);
            }
        }
        result
    }
}

/// Record one attempt, and return it as the app lists attempts.
#[tauri::command]
pub fn record_attempt(
    store: tauri::State<'_, Store>,
    input: AttemptInput,
) -> Result<AttemptRow, String> {
    store.record(input)
}

/// The attempts, newest first.
#[tauri::command]
pub fn list_attempts(
    store: tauri::State<'_, Store>,
    limit: Option<u32>,
) -> Result<Vec<AttemptRow>, String> {
    store.list(limit)
}

/// The scorecard's phones for one attempt.
#[tauri::command]
pub fn attempt_phones(
    store: tauri::State<'_, Store>,
    attempt_id: String,
) -> Result<Vec<scorecard::PhoneScore>, String> {
    store.phones(&attempt_id)
}

/// The per-phone progress, for one phone or for all of them.
#[tauri::command]
pub fn phone_progress(
    store: tauri::State<'_, Store>,
    ipa: Option<String>,
) -> Result<Vec<PhoneProgress>, String> {
    store.progress(ipa.as_deref())
}

/// Score a run of a perception exercise and record it as a session.
///
/// THE RUN IS SCORED HERE, BY THE CORE: the client sends the exercise and what the learner chose,
/// and the core turns that into the run. One answer key, and the client never keeps a second copy
/// of it.
///
/// THE SESSION IS NEVER AN ATTEMPT: a perception run is kept in its own table, and nothing it
/// carries reaches the scorecard's tables. The exercise is stored as the session's parameters,
/// verbatim, so the run can be read back later without re-deriving it from the content.
#[tauri::command]
pub fn record_exercise_session(
    store: tauri::State<'_, Store>,
    exercise: exercise::PerceptionExercise,
    answers: Vec<exercise::PerceptionAnswer>,
) -> Result<exercise::PerceptionRun, String> {
    let run = exercise::score(&exercise, &answers)?;
    let session = ExerciseSession {
        id: String::new(),
        template: Template::Perception,
        kind: exercise.kind.name().to_string(),
        exercise_id: exercise.id.clone(),
        parameters: serde_json::to_value(&exercise)
            .map_err(|e| format!("the exercise could not be read: {e}"))?,
        result: serde_json::to_value(&run)
            .map_err(|e| format!("the run could not be read: {e}"))?,
        at: run.at.clone(),
    };
    store.record_session(session)?;
    Ok(run)
}

/// The exercise sessions, newest first.
#[tauri::command]
pub fn list_exercise_sessions(
    store: tauri::State<'_, Store>,
    limit: Option<u32>,
) -> Result<Vec<ExerciseSession>, String> {
    store.list_sessions(limit)
}

/// An attempt, checked and ready to write.
struct Attempt {
    id: String,
    word: String,
    focus: Option<String>,
    body: String,
    created_at_ms: i64,
    target_version: u32,
    scorecard: Option<Scorecard>,
    recording: Option<Recording>,
}

impl Attempt {
    /// Check the input, and settle the things the caller left open.
    ///
    /// The checks here are the ones the drill cannot be trusted to have made: that the scorecard
    /// describes the attempt it is attached to, and that every score in it has a reference.
    fn prepare(input: AttemptInput) -> Result<Attempt, String> {
        let word = input.word.trim().to_string();
        if word.is_empty() {
            return Err("the attempt names no word".to_string());
        }
        let body = input.body.trim().to_string();
        if body.is_empty() {
            return Err("the attempt names no body".to_string());
        }
        if input.target_version == 0 {
            return Err("the attempt names no target version".to_string());
        }

        if let Some(card) = input.scorecard.as_ref() {
            scorecard::validate(card)?;
            if card.target.word != word {
                return Err(format!(
                    "the scorecard is for the word {}, but the attempt is for {word}",
                    card.target.word
                ));
            }
            if card.target.version != input.target_version {
                return Err(format!(
                    "the scorecard was made against the target version {}, but the attempt says {}",
                    card.target.version, input.target_version
                ));
            }
        }

        // The scorecard names the attempt it belongs to, so it is the source of the id when the
        // caller did not bring one.
        let id = match (input.id, input.scorecard.as_ref()) {
            (Some(id), _) => id,
            (None, Some(card)) => card.attempt_id.clone(),
            (None, None) => format!("att_{}", Ulid::from_datetime(SystemTime::now())),
        };
        check_attempt_id(&id)?;

        if let Some(card) = input.scorecard.as_ref() {
            if card.attempt_id != id {
                return Err(format!(
                    "the scorecard is for the attempt {}, but the attempt is {id}",
                    card.attempt_id
                ));
            }
        }

        let recording = match input.recording {
            Some(recording) => Some(Recording::decode(&recording)?),
            None => None,
        };

        let created_at_ms = match input.created_at_ms {
            Some(created) => created,
            None => SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|since| since.as_millis() as i64)
                .unwrap_or(0),
        };

        Ok(Attempt {
            id,
            word,
            focus: input.focus,
            body,
            created_at_ms,
            target_version: input.target_version,
            scorecard: input.scorecard,
            recording,
        })
    }
}

/// A recording, decoded and measured.
struct Recording {
    bytes: Vec<u8>,
    sample_rate: u32,
    duration_s: f64,
}

impl Recording {
    /// Decode the base64 audio, and read what the WAV header says about it.
    fn decode(input: &RecordingInput) -> Result<Recording, String> {
        let bytes = decode_base64(&input.wav_base64)?;
        let header = read_wav_header(&bytes)?;
        Ok(Recording {
            bytes,
            sample_rate: header.sample_rate,
            duration_s: header.duration_s,
        })
    }
}

/// Decode base64, accepting the padded and the unpadded form.
fn decode_base64(text: &str) -> Result<Vec<u8>, String> {
    use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD};

    STANDARD
        .decode(text.as_bytes())
        .or_else(|_| STANDARD_NO_PAD.decode(text.as_bytes()))
        .map_err(|e| format!("the recording is not valid base64: {e}"))
}

/// What a WAV file's header says.
struct WavHeader {
    /// how many samples a second the audio is
    sample_rate: u32,
    /// how long the audio is, in seconds
    duration_s: f64,
}

/// Read a WAV file's header: the format block and the size of the audio.
///
/// The chunks are walked rather than assumed to sit where a canonical header puts them, because a
/// file with a `LIST` chunk in front of its audio is still a WAV file.
fn read_wav_header(bytes: &[u8]) -> Result<WavHeader, String> {
    if bytes.len() < 12 {
        return Err("the recording is too short to be a WAV file".to_string());
    }
    if &bytes[0..4] != b"RIFF" {
        return Err("the recording is not a WAV file: it does not begin with RIFF".to_string());
    }
    if &bytes[8..12] != b"WAVE" {
        return Err("the recording is not a WAV file: it does not begin with WAVE".to_string());
    }

    let mut format: Option<(u16, u32, u32)> = None;
    let mut audio_bytes: Option<u64> = None;
    let mut at = 12usize;
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let size = u32::from_le_bytes([
            bytes[at + 4],
            bytes[at + 5],
            bytes[at + 6],
            bytes[at + 7],
        ]) as usize;
        let body = at + 8;
        if body + size > bytes.len() {
            return Err("the recording's WAV file ends inside a chunk".to_string());
        }
        if id == b"fmt " {
            if size < 16 {
                return Err("the recording's WAV format block is too short".to_string());
            }
            let audio_format = u16::from_le_bytes([bytes[body], bytes[body + 1]]);
            let sample_rate = u32::from_le_bytes([
                bytes[body + 4],
                bytes[body + 5],
                bytes[body + 6],
                bytes[body + 7],
            ]);
            let byte_rate = u32::from_le_bytes([
                bytes[body + 8],
                bytes[body + 9],
                bytes[body + 10],
                bytes[body + 11],
            ]);
            format = Some((audio_format, sample_rate, byte_rate));
        } else if id == b"data" {
            audio_bytes = Some(size as u64);
        }
        // Chunks are word aligned: an odd-sized chunk is followed by a pad byte.
        at = body + size + (size % 2);
    }

    let (audio_format, sample_rate, byte_rate) =
        format.ok_or("the recording's WAV file has no format block")?;
    if audio_format != 1 && audio_format != 0xFFFE {
        return Err(format!(
            "the recording is in the WAV format {audio_format}, and this app reads PCM"
        ));
    }
    if !(8_000..=192_000).contains(&sample_rate) {
        return Err(format!(
            "the recording's sample rate is {sample_rate} Hz, which is not a rate a microphone records"
        ));
    }
    if byte_rate == 0 {
        return Err("the recording's WAV header names no byte rate".to_string());
    }
    let audio_bytes = audio_bytes.ok_or("the recording's WAV file has no audio")?;
    Ok(WavHeader {
        sample_rate,
        duration_s: audio_bytes as f64 / byte_rate as f64,
    })
}

/// Check an attempt id: it names a row and a file, so it must be neither empty nor a path.
fn check_attempt_id(id: &str) -> Result<(), String> {
    if id.is_empty() {
        return Err("the attempt has no id".to_string());
    }
    if id.len() > MAX_ATTEMPT_ID {
        return Err(format!(
            "the attempt's id is {} characters, and the longest is {MAX_ATTEMPT_ID}",
            id.len()
        ));
    }
    if !id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(format!(
            "the attempt's id {id} has a character that is not a letter, a digit, an underscore or a dash"
        ));
    }
    Ok(())
}

/// Check a session id: it names a row, so it must be neither empty nor a path.
fn check_session_id(id: &str) -> Result<(), String> {
    if id.is_empty() {
        return Err("the session has no id".to_string());
    }
    if id.len() > MAX_ATTEMPT_ID {
        return Err(format!(
            "the session's id is {} characters, and the longest is {MAX_ATTEMPT_ID}",
            id.len()
        ));
    }
    if !id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return Err(format!(
            "the session's id {id} has a character that is not a letter, a digit, an underscore or a dash"
        ));
    }
    Ok(())
}

/// Open the database, and bring it up to this version's schema.
fn open_database(root: &Path) -> Result<Connection, String> {
    std::fs::create_dir_all(root)
        .map_err(|e| format!("the store's folder could not be created: {e}"))?;
    let connection = Connection::open(root.join(DATABASE_NAME))
        .map_err(|e| format!("the store's database could not be opened: {e}"))?;
    connection
        .execute_batch("PRAGMA foreign_keys = ON;")
        .map_err(|e| format!("the store's database could not be opened: {e}"))?;

    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(|e| format!("the store's schema version could not be read: {e}"))?;
    if version > SCHEMA_VERSION {
        return Err(format!(
            "the store was written by a newer version of the app: its schema is {version}, and this app reads {SCHEMA_VERSION}"
        ));
    }
    if version < SCHEMA_VERSION {
        connection
            .execute_batch(SCHEMA)
            .map_err(|e| format!("the store's schema could not be created: {e}"))?;
        connection
            .pragma_update(None, "user_version", SCHEMA_VERSION)
            .map_err(|e| format!("the store's schema version could not be written: {e}"))?;
    }
    Ok(connection)
}

/// Write one phone's assessment.
fn write_phone(
    transaction: &rusqlite::Transaction<'_>,
    attempt_id: &str,
    position: i64,
    phone: &scorecard::PhoneScore,
) -> Result<(), rusqlite::Error> {
    let columns = scorecard::SUB_SCORES.join(", ");
    let placeholders = (1..=scorecard::SUB_SCORES.len())
        .map(|index| format!("?{}", index + 3))
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "INSERT INTO phone_assessments (attempt_id, position, ipa, {columns}) \
         VALUES (?1, ?2, ?3, {placeholders})"
    );

    let scores = phone.scores.each();
    let mut values: Vec<rusqlite::types::Value> = Vec::with_capacity(3 + scorecard::SUB_SCORES.len());
    values.push(rusqlite::types::Value::Text(attempt_id.to_string()));
    values.push(rusqlite::types::Value::Integer(position));
    values.push(rusqlite::types::Value::Text(phone.ipa.clone()));
    for key in scorecard::SUB_SCORES {
        let score = scores
            .iter()
            .find(|(name, _)| *name == key)
            .and_then(|(_, score)| *score);
        values.push(match score {
            Some(score) => rusqlite::types::Value::Real(score),
            None => rusqlite::types::Value::Null,
        });
    }

    transaction.execute(&sql, rusqlite::params_from_iter(values))?;
    Ok(())
}

/// The recording's file name, inside the recordings folder.
///
/// The attempt id is checked before this is ever called, so it has no separators in it.
fn recording_file_name(attempt_id: &str) -> String {
    format!("{attempt_id}.wav")
}

/// Write the recording's file, and return where it went.
///
/// The file is written under its final name through a temporary one, so a reader never sees a
/// half-written recording, and so a failed write leaves nothing behind.
fn write_recording(
    recordings: &Path,
    attempt_id: &str,
    recording: &Recording,
) -> Result<PathBuf, String> {
    std::fs::create_dir_all(recordings)
        .map_err(|e| format!("the recordings folder could not be created: {e}"))?;
    let name = recording_file_name(attempt_id);
    let final_path = recordings.join(&name);
    let temporary_path = recordings.join(format!("{name}.part"));
    std::fs::write(&temporary_path, &recording.bytes)
        .map_err(|e| format!("the recording could not be written: {e}"))?;
    if let Err(e) = std::fs::rename(&temporary_path, &final_path) {
        let _ = std::fs::remove_file(&temporary_path);
        return Err(format!("the recording could not be written: {e}"));
    }
    Ok(final_path)
}

/// Whether an error is the database refusing a second row with the same key.
fn is_unique_violation(error: &rusqlite::Error) -> bool {
    matches!(
        error,
        rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error {
                code: rusqlite::ffi::ErrorCode::ConstraintViolation,
                ..
            },
            _
        )
    )
}

/// Read one attempt row.
fn read_attempt_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<AttemptRow> {
    let excluded_json: String = row.get(8)?;
    let excluded: Vec<String> = serde_json::from_str(&excluded_json).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(8, rusqlite::types::Type::Text, Box::new(e))
    })?;
    Ok(AttemptRow {
        id: row.get(0)?,
        word: row.get(1)?,
        focus: row.get(2)?,
        body: row.get(3)?,
        created_at_ms: row.get(4)?,
        target_version: row.get::<_, i64>(5)? as u32,
        scorecard_version: row.get::<_, Option<i64>>(6)?.map(|v| v as u32),
        overall: row.get(7)?,
        excluded,
        has_recording: row.get(9)?,
    })
}

/// Read one exercise session row.
///
/// THE BLOB IS READ BACK AS JSON: the store does not know what a template's result holds, so it
/// keeps the JSON as it is and hands it to the template that wrote it.
fn read_session_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<ExerciseSession> {
    let template: String = row.get(1)?;
    let parameters_json: String = row.get(4)?;
    let result_json: String = row.get(5)?;
    Ok(ExerciseSession {
        id: row.get(0)?,
        template: Template::from_name(&template).unwrap_or(Template::Perception),
        kind: row.get(2)?,
        exercise_id: row.get(3)?,
        parameters: serde_json::from_str(&parameters_json).unwrap_or(serde_json::Value::Null),
        result: serde_json::from_str(&result_json).unwrap_or(serde_json::Value::Null),
        at: row.get(6)?,
    })
}

/// Read a phone's progress.
fn read_progress(row: &rusqlite::Row<'_>) -> rusqlite::Result<PhoneProgress> {
    Ok(PhoneProgress {
        ipa: row.get(0)?,
        attempts: row.get::<_, i64>(1)? as u32,
        scored: row.get::<_, i64>(2)? as u32,
        correctness: read_dimension(row, 3, 4)?,
        accuracy: read_dimension(row, 5, 6)?,
        fluency: read_dimension(row, 7, 8)?,
        completeness: read_dimension(row, 9, 10)?,
        prosody: read_dimension(row, 11, 12)?,
    })
}

/// Read one dimension's progress: how many attempts scored it, and their mean.
///
/// A dimension that was never scored is `None` rather than a mean of nothing: the app says it has
/// no reading for this sound yet, instead of showing a zero it did not measure.
fn read_dimension(
    row: &rusqlite::Row<'_>,
    scored_at: usize,
    mean_at: usize,
) -> rusqlite::Result<Option<DimensionProgress>> {
    let scored: i64 = row.get(scored_at)?;
    if scored == 0 {
        return Ok(None);
    }
    let mean: f64 = row.get(mean_at)?;
    Ok(Some(DimensionProgress {
        mean,
        scored: scored as u32,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder the store can use, which goes away with the test.
    fn root() -> tempfile::TempDir {
        tempfile::tempdir().expect("a temporary folder")
    }

    /// A WAV file: the header the browser's recorder writes, and a tenth of a second of silence.
    fn wav() -> Vec<u8> {
        let sample_rate = 48_000u32;
        let samples = (sample_rate / 10) as usize;
        let mut bytes = Vec::with_capacity(44 + samples * 2);
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&((36 + samples * 2) as u32).to_le_bytes());
        bytes.extend_from_slice(b"WAVE");
        bytes.extend_from_slice(b"fmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&sample_rate.to_le_bytes());
        bytes.extend_from_slice(&(sample_rate * 2).to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&((samples * 2) as u32).to_le_bytes());
        bytes.extend(std::iter::repeat(0).take(samples * 2));
        bytes
    }

    /// A scorecard for one word, with one phone scored on every dimension.
    fn scorecard(attempt_id: &str, word: &str) -> Scorecard {
        Scorecard {
            version: scorecard::SCORECARD_VERSION,
            attempt_id: attempt_id.to_string(),
            target: scorecard::ScorecardTarget {
                word: word.to_string(),
                focus: Some("ə".to_string()),
                version: 1,
            },
            confidence: Some(scorecard::Confidence { value: 0.82 }),
            limitations: vec![String::from(
                "the prosody score is measured but is not included in the overall",
            )],
            intelligibility: Some(scorecard::Intelligibility {
                understood: true,
                source: String::from("wer"),
            }),
            phones: vec![scorecard::PhoneScore {
                ipa: "ə".to_string(),
                kind: "vowel".to_string(),
                target: scorecard::Span { t0: 0.11, t1: 0.24 },
                learner: scorecard::Span { t0: 0.13, t1: 0.27 },
                measurements: scorecard::PhoneMeasurements {
                    formants_hz: None,
                    duration_s: Some(0.14),
                    duration_delta_s: Some(0.03),
                    f0_hz: Some(118.0),
                    identity_posterior: Some(0.74),
                    identity_runner_up: None,
                },
                reference: Some(scorecard::PhoneReference {
                    source: "tsp".to_string(),
                    duration_median_s: Some(0.11),
                    duration_sd_s: Some(0.03),
                    f1_median_hz: Some(505.0),
                    f1_sd_hz: Some(45.0),
                    speakers: Some(1),
                    version: Some("tsp-1".to_string()),
                }),
                scores: scorecard::Scores {
                    correctness: Some(0.86),
                    accuracy: Some(0.62),
                    fluency: Some(0.78),
                    completeness: Some(1.0),
                    prosody: Some(0.71),
                },
                reasons: Default::default(),
            }],
            totals: scorecard::Totals {
                correctness: Some(0.88),
                accuracy: Some(0.64),
                fluency: Some(0.81),
                completeness: Some(0.97),
                prosody: Some(0.7),
                overall: Some(0.8),
                excluded: vec!["prosody".to_string()],
            },
        }
    }

    /// An attempt with nothing but a word.
    fn plain_attempt(word: &str) -> AttemptInput {
        AttemptInput {
            id: None,
            word: word.to_string(),
            focus: None,
            body: "female".to_string(),
            target_version: 1,
            created_at_ms: Some(1_700_000_000_000),
            scorecard: None,
            recording: None,
        }
    }

    /// A perception session, with the parameters and the result the template would hand over.
    fn session(exercise_id: &str, at: &str) -> ExerciseSession {
        ExerciseSession {
            id: String::new(),
            template: Template::Perception,
            kind: "minimal_pair".to_string(),
            exercise_id: exercise_id.to_string(),
            parameters: serde_json::json!({ "played": 1 }),
            result: serde_json::json!({ "correct": 2, "total": 3 }),
            at: at.to_string(),
        }
    }

    /// A session survives the app restarting, with its parameters and its result readable.
    #[test]
    fn a_session_survives_the_app_restarting() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        let recorded = store
            .record_session(session("en.perception.minimal_pairs", "2026-03-01T09:00:00.000000Z"))
            .expect("the session is recorded");
        assert!(!recorded.id.is_empty(), "the store named the session");

        // A new store over the same folder is the app starting again.
        let reopened = Store::new(folder.path().to_path_buf());
        let sessions = reopened
            .list_sessions(None)
            .expect("the sessions are read");

        assert_eq!(sessions.len(), 1, "the session is still there");
        assert_eq!(sessions[0], recorded, "the session is the same one");
        assert_eq!(
            sessions[0].parameters,
            serde_json::json!({ "played": 1 }),
            "the parameters come back as they went in"
        );
        assert_eq!(
            sessions[0].result,
            serde_json::json!({ "correct": 2, "total": 3 }),
            "the result comes back as it went in"
        );
        assert_eq!(sessions[0].template, Template::Perception);
    }

    /// The sessions are listed newest first.
    #[test]
    fn the_sessions_are_listed_newest_first() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        store
            .record_session(session("en.perception.minimal_pairs", "2026-03-01T09:00:00.000000Z"))
            .expect("the older session is recorded");
        store
            .record_session(session("en.perception.pronunciation_choice", "2026-04-02T10:00:00.000000Z"))
            .expect("the newer session is recorded");

        let sessions = store.list_sessions(None).expect("the sessions are read");
        assert_eq!(sessions.len(), 2);
        assert_eq!(
            sessions[0].exercise_id, "en.perception.pronunciation_choice",
            "the newest session is first"
        );
        assert_eq!(sessions[1].exercise_id, "en.perception.minimal_pairs");
    }

    /// A database written by the old schema gains the exercise table: the schema is run again
    /// when the version is older than this code's.
    #[test]
    fn a_store_written_by_the_old_schema_gains_the_exercise_table() {
        let folder = root();
        {
            let connection = Connection::open(folder.path().join(DATABASE_NAME))
                .expect("a database");
            connection
                .execute_batch("PRAGMA user_version = 1;")
                .expect("the old version is written");
        }

        let store = Store::new(folder.path().to_path_buf());
        store
            .record_session(session("en.perception.minimal_pairs", "2026-03-01T09:00:00.000000Z"))
            .expect("the session is recorded, so the table is there");

        let sessions = store.list_sessions(None).expect("the sessions are read");
        assert_eq!(sessions.len(), 1, "the table was created by the migration");
    }

    /// A session is never rewritten.
    #[test]
    fn a_session_is_never_rewritten() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        store
            .record_session(session("en.perception.minimal_pairs", "2026-03-01T09:00:00.000000Z"))
            .expect("the session is recorded");

        let error = store
            .with_connection(|connection| {
                connection
                    .execute(
                        "UPDATE exercise_sessions SET kind = 'other'",
                        [],
                    )
                    .map_err(|e| e.to_string())
            })
            .expect_err("the update is refused");
        assert!(error.contains("never rewritten"), "the error says so: {error}");
    }

    /// A session with no id, no kind or no exercise is refused.
    #[test]
    fn a_session_that_names_nothing_is_refused() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());

        let mut nothing = session("", "2026-03-01T09:00:00.000000Z");
        nothing.exercise_id = String::new();
        let error = store
            .record_session(nothing)
            .expect_err("the session names no exercise");
        assert!(error.contains("no exercise"), "the error says so: {error}");

        let mut nothing = session("en.perception.minimal_pairs", "2026-03-01T09:00:00.000000Z");
        nothing.kind = String::new();
        let error = store
            .record_session(nothing)
            .expect_err("the session names no kind");
        assert!(error.contains("no kind"), "the error says so: {error}");
    }

    #[test]
    fn an_attempt_survives_the_app_restarting() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        let recorded = store
            .record(plain_attempt("buttercup"))
            .expect("the attempt is recorded");

        // A new store over the same folder is the app starting again.
        let reopened = Store::new(folder.path().to_path_buf());
        let attempts = reopened.list(None).expect("the attempts are read");

        assert_eq!(attempts.len(), 1, "the attempt is still there");
        assert_eq!(attempts[0], recorded, "the attempt is the same one");
    }

    #[test]
    fn a_scored_attempt_is_stored_verbatim() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        let card = scorecard("att_01HZZZZZZZZZZZZZZZZZZZZZZZ", "buttercup");
        let mut input = plain_attempt("buttercup");
        input.scorecard = Some(card.clone());
        store.record(input).expect("the attempt is recorded");

        let phones = store
            .phones("att_01HZZZZZZZZZZZZZZZZZZZZZZZ")
            .expect("the phones are read");
        assert_eq!(phones, card.phones, "the scorecard's phones come back unchanged");
    }

    #[test]
    fn a_scorecard_that_names_another_word_is_refused() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        let mut input = plain_attempt("buttercup");
        input.scorecard = Some(scorecard("att_01HZZZZZZZZZZZZZZZZZZZZZZZ", "pepper"));

        let error = store.record(input).expect_err("the mismatch is refused");
        assert!(error.contains("buttercup"), "the error names the word: {error}");
    }

    #[test]
    fn a_score_without_a_reference_is_refused() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        let mut card = scorecard("att_01HZZZZZZZZZZZZZZZZZZZZZZZ", "buttercup");
        card.phones[0].reference = None;
        let mut input = plain_attempt("buttercup");
        input.scorecard = Some(card);

        let error = store.record(input).expect_err("the score is refused");
        assert!(error.contains("reference"), "the error says what is missing: {error}");
    }

    #[test]
    fn a_recording_is_written_and_measured() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        let mut input = plain_attempt("buttercup");
        input.recording = Some(RecordingInput {
            wav_base64: base64::engine::general_purpose::STANDARD.encode(wav()),
        });
        let recorded = store.record(input).expect("the attempt is recorded");

        assert!(recorded.has_recording, "the attempt says it has a recording");
        let file = folder.path().join(RECORDINGS_DIR).join(format!("{}.wav", recorded.id));
        assert!(file.exists(), "the recording's file is there: {}", file.display());
        let bytes = std::fs::read(&file).expect("the recording is readable");
        assert_eq!(&bytes[0..4], b"RIFF", "it is the recording that was sent");
    }

    #[test]
    fn the_progress_is_the_mean_of_the_scored_attempts() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        for (index, correctness) in [(1usize, 0.6f64), (2, 0.8)] {
            let mut card = scorecard(&format!("att_{index:026}"), "buttercup");
            card.phones[0].scores.correctness = Some(correctness);
            let mut input = plain_attempt("buttercup");
            input.scorecard = Some(card);
            store.record(input).expect("the attempt is recorded");
        }

        let progress = store.progress(Some("ə")).expect("the progress is read");
        assert_eq!(progress.len(), 1, "one phone has progress");
        assert_eq!(progress[0].ipa, "ə", "it is the phone that was scored");
        assert_eq!(progress[0].attempts, 2, "both attempts count");
        assert_eq!(progress[0].scored, 2, "both attempts scored it");
        let correctness = progress[0].correctness.expect("correctness was scored");
        assert_eq!(correctness.scored, 2, "both attempts contributed");
        assert!(
            (correctness.mean - 0.7).abs() < 1e-9,
            "the mean is 0.7: {}",
            correctness.mean
        );
    }

    #[test]
    fn a_phone_that_was_never_scored_has_no_progress() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        store
            .record(plain_attempt("buttercup"))
            .expect("the attempt is recorded");

        let progress = store.progress(None).expect("the progress is read");
        assert!(progress.is_empty(), "an unscored attempt has no phone progress");
    }

    #[test]
    fn the_same_ipa_twice_in_one_attempt_is_one_attempt_in_the_mean() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        let mut card = scorecard("att_01HZZZZZZZZZZZZZZZZZZZZZZZ", "pepper");
        card.phones[0].ipa = "p".to_string();
        // "pepper" has two /p/: the second one scores worse, and must not be counted twice.
        card.phones.push(card.phones[0].clone());
        card.phones[1].scores.correctness = Some(0.4);
        let mut input = plain_attempt("pepper");
        input.scorecard = Some(card);
        store.record(input).expect("the attempt is recorded");

        let progress = store.progress(Some("p")).expect("the progress is read");
        assert_eq!(progress.len(), 1, "the phone has progress");
        assert_eq!(progress[0].attempts, 1, "the attempt counts once");
    }

    #[test]
    fn an_attempt_is_never_rewritten() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        store
            .record(plain_attempt("buttercup"))
            .expect("the attempt is recorded");

        let connection = store
            .with_connection(|connection| {
                connection
                    .execute(
                        "UPDATE attempts SET word = 'pepper' WHERE id = (SELECT id FROM attempts)",
                        [],
                    )
                    .map_err(|e| e.to_string())
            })
            .expect_err("the update is refused");
        assert!(connection.contains("never rewritten"), "the error says so: {connection}");
    }

    #[test]
    fn an_attempt_is_never_deleted() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        store
            .record(plain_attempt("buttercup"))
            .expect("the attempt is recorded");

        let error = store
            .with_connection(|connection| {
                connection
                    .execute("DELETE FROM attempts", [])
                    .map_err(|e| e.to_string())
            })
            .expect_err("the delete is refused");
        assert!(error.contains("never deleted"), "the error says so: {error}");
    }

    #[test]
    fn an_attempt_id_that_is_a_path_is_refused() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        let mut input = plain_attempt("buttercup");
        input.id = Some("../escape".to_string());

        let error = store.record(input).expect_err("the id is refused");
        assert!(error.contains("character"), "the error says why: {error}");
    }

    #[test]
    fn the_same_attempt_id_twice_is_refused() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        let mut input = plain_attempt("buttercup");
        input.id = Some("att_01HZZZZZZZZZZZZZZZZZZZZZZZ".to_string());
        store.record(input.clone()).expect("the attempt is recorded");

        let error = store.record(input).expect_err("the second attempt is refused");
        assert!(error.contains("already"), "the error says so: {error}");
    }

    #[test]
    fn a_recording_that_is_not_a_wav_is_refused() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        let mut input = plain_attempt("buttercup");
        input.recording = Some(RecordingInput {
            wav_base64: base64::engine::general_purpose::STANDARD.encode(b"not a wav file"),
        });

        let error = store.record(input).expect_err("the recording is refused");
        assert!(error.contains("WAV"), "the error says what it is: {error}");
    }

    #[test]
    fn a_newer_schema_is_refused() {
        let folder = root();
        let store = Store::new(folder.path().to_path_buf());
        store
            .with_connection(|connection| {
                connection
                    .execute_batch(&format!("PRAGMA user_version = {};", SCHEMA_VERSION + 1))
                    .map_err(|e| e.to_string())
            })
            .expect("the version is written");

        let reopened = Store::new(folder.path().to_path_buf());
        let error = reopened
            .list(None)
            .expect_err("the newer schema is refused");
        assert!(error.contains("newer"), "the error says so: {error}");
    }
}
