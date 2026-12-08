//! The review schedule: when a word is next due, and the rule that says so.
//!
//! THE RULE IS STATED TO THE LEARNER: a word's next review is not only a date. The rule that
//! chose it is written beside the interval, so the learner is told why the word is coming back
//! ([[lat.md/product/learning-path]] → *R-6 — Spacing, not repetition*).
//!
//! THE TEXT AND THE NUMBER LIVE TOGETHER: one entry holds both, so the sentence the learner
//! reads and the interval the store keeps cannot drift apart.

use rusqlite::Connection;

use crate::dictionary::ScheduleRow;
use crate::dictionary_collections::correctness_floor;
use crate::dictionary_queries::now_ms;
use crate::dictionary_writes::DAY_MS;
use crate::store::Store;

/// A rule that schedules a word, with the interval it schedules.
struct ScheduleRule {
    /// how many days until the word is due again
    interval_days: u32,
    /// the rule, in the learner's language
    rule: &'static str,
}

/// The rules that can schedule a word.
///
/// The order is the order they are tried in: a word that was never attempted is new, a word that
/// failed is due again at once, a word that has been clean three times waits a week, a word that
/// has been tried once waits a day, and a word that is clean waits three days.
const RULES: [ScheduleRule; 4] = [
    ScheduleRule {
        interval_days: 1,
        rule: "review tomorrow: a new word",
    },
    ScheduleRule {
        interval_days: 1,
        rule: "review daily: the last attempt had a failing sound",
    },
    ScheduleRule {
        interval_days: 3,
        rule: "review in 3 days: the last attempt was clean",
    },
    ScheduleRule {
        interval_days: 7,
        rule: "review in 7 days: three clean attempts in a row",
    },
];

/// What the word's attempts say about how it is going.
struct AttemptState {
    /// how many attempts the word has
    attempts: u32,
    /// whether the latest attempt had a phone that failed
    failing: bool,
    /// how many clean attempts the word ends with
    clean_in_a_row: u32,
    /// when the word was last attempted
    last_practiced_ms: Option<i64>,
}

/// The rule that schedules a word, given what its attempts say.
///
/// THE RULE NAMES THE ATTEMPT IT IS ABOUT, so it has to be true of that attempt: a word that was
/// pronounced well is not told it had a failing sound. A word that has been tried once and was
/// clean is therefore on the clean rule, not on the failing one — the failing rule is for a word
/// whose last attempt actually failed.
fn rule_for(state: &AttemptState) -> &'static ScheduleRule {
    match (state.attempts, state.failing, state.clean_in_a_row) {
        (0, _, _) => &RULES[0],
        (_, true, _) => &RULES[1],
        (_, _, 3..) => &RULES[3],
        _ => &RULES[2],
    }
}

/// What the word's attempts say.
fn attempt_state(connection: &Connection, word_id: &str) -> Result<AttemptState, String> {
    let mut statement = connection
        .prepare(
            "SELECT a.created_at_ms,
                    (SELECT COUNT(*) FROM phone_assessments pa
                      WHERE pa.attempt_id = a.id AND pa.correctness IS NOT NULL
                        AND pa.correctness < ?1)
               FROM attempts a
               JOIN word_attempts wa ON wa.attempt_id = a.id
              WHERE wa.word_id = ?2
              ORDER BY a.created_at_ms ASC, a.id ASC",
        )
        .map_err(|e| format!("the word's attempts could not be read: {e}"))?;
    let rows = statement
        .query_map(rusqlite::params![correctness_floor(), word_id], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?))
        })
        .map_err(|e| format!("the word's attempts could not be read: {e}"))?;
    let mut attempts = 0u32;
    let mut clean_in_a_row = 0u32;
    let mut last_practiced_ms = None;
    for row in rows {
        let (created_at_ms, failing) =
            row.map_err(|e| format!("an attempt could not be read: {e}"))?;
        attempts += 1;
        clean_in_a_row = match failing == 0 {
            true => clean_in_a_row + 1,
            false => 0,
        };
        last_practiced_ms = Some(created_at_ms);
    }
    let failing = clean_in_a_row == 0 && attempts > 0;
    Ok(AttemptState {
        attempts,
        failing,
        clean_in_a_row,
        last_practiced_ms,
    })
}

impl Store {
    /// Schedule the word's next review, and say which rule scheduled it.
    pub fn schedule_word(&self, word_id: &str) -> Result<ScheduleRow, String> {
        self.with_connection(|connection| {
            let exists: i64 = connection
                .query_row(
                    "SELECT COUNT(*) FROM words WHERE id = ?1",
                    rusqlite::params![word_id],
                    |row| row.get(0),
                )
                .map_err(|e| format!("the word could not be read: {e}"))?;
            if exists == 0 {
                return Err(format!("there is no word with the id {word_id}"));
            }
            let state = attempt_state(connection, word_id)?;
            let rule = rule_for(&state);
            let due_at_ms = now_ms() + i64::from(rule.interval_days) * DAY_MS;
            connection
                .execute(
                    "INSERT OR REPLACE INTO word_schedule
                         (word_id, due_at_ms, interval_days, rule, last_practiced_ms)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    rusqlite::params![
                        word_id,
                        due_at_ms,
                        rule.interval_days,
                        rule.rule,
                        state.last_practiced_ms
                    ],
                )
                .map_err(|e| format!("the word's schedule could not be written: {e}"))?;
            Ok(ScheduleRow {
                word_id: word_id.to_string(),
                due_at_ms,
                interval_days: rule.interval_days,
                rule: rule.rule.to_string(),
                last_practiced_ms: state.last_practiced_ms,
            })
        })
    }
}
