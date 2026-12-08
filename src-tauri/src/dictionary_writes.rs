//! The corpus's writes: a word saved, an attempt linked, and the progress that follows.
//!
//! AN ASSESSMENT NEVER DELETES A WORD: linking an attempt only ever adds rows. A word the
//! learner saved by hand stays, because the learner knew it was hard before any model said so
//! ([[lat.md/product/vision]] → *The personal pronunciation dictionary*).

use std::time::SystemTime;

use chimera::phonetics::ipa;
use rusqlite::Connection;
use ulid::Ulid;

use crate::dictionary::{SaveWordInput, WordAttemptRow, WordRow};
use crate::dictionary_inventory::{ensure_inventory, phone_id_of};
use crate::dictionary_mastery::{recompute_attempt_mastery, touch_mastery};
use crate::dictionary_queries::now_ms;
use crate::dictionary_rows::read_attempts;
use crate::store::Store;

/// The reasons a word may be saved for.
const REASONS: [&str; 4] = ["assessment", "lesson", "manual", "import"];

/// The contexts an attempt may be made in.
const CONTEXTS: [&str; 4] = ["conversation", "reading", "lesson", "manual"];

/// A day in milliseconds.
pub(crate) const DAY_MS: i64 = 86_400_000;

impl Store {
    /// Save a word in the corpus, with its pronunciation and its phones.
    pub fn save_word(&self, input: SaveWordInput) -> Result<WordRow, String> {
        let text = input.text.trim().to_string();
        if text.is_empty() {
            return Err("the word names no word".to_string());
        }
        let language = input.language.trim().to_string();
        if language.is_empty() {
            return Err("the word names no language".to_string());
        }
        let reason = input.reason.trim().to_string();
        if !REASONS.contains(&reason.as_str()) {
            return Err(format!("{reason} is not a reason a word is saved for"));
        }
        let id = format!("wrd_{}", Ulid::from_datetime(SystemTime::now()));
        let created_at_ms = now_ms();
        let accent = input.accent.unwrap_or_default();
        let syllables = input.syllables.unwrap_or_default();
        let ipa = input.ipa.unwrap_or_default();

        self.with_connection(|connection| {
            ensure_inventory(connection)?;
            let transaction = connection
                .unchecked_transaction()
                .map_err(|e| format!("the word could not be written: {e}"))?;
            transaction
                .execute(
                    "INSERT INTO words (id, text, language, reason, source_import, bookmarked,
                                        created_at_ms)
                     VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)",
                    rusqlite::params![
                        id,
                        text,
                        language,
                        reason,
                        input.source_import,
                        created_at_ms
                    ],
                )
                .map_err(|e| format!("the word could not be written: {e}"))?;
            if !ipa.is_empty() {
                write_variant(&transaction, &id, &language, &accent, &ipa, &syllables)?;
            }
            transaction
                .commit()
                .map_err(|e| format!("the word could not be written: {e}"))?;
            Ok(WordRow {
                id,
                text,
                language,
                reason,
                source_import: input.source_import,
                bookmarked: false,
                created_at_ms,
            })
        })
    }

    /// Link an attempt to the word it was about, and the context it was made in.
    pub fn link_attempt(
        &self,
        attempt_id: &str,
        word_id: &str,
        context_kind: &str,
        context_ref: Option<&str>,
    ) -> Result<WordAttemptRow, String> {
        let context_kind = context_kind.trim().to_string();
        if !CONTEXTS.contains(&context_kind.as_str()) {
            return Err(format!(
                "{context_kind} is not a context an attempt is made in"
            ));
        }
        self.with_connection(|connection| {
            ensure_inventory(connection)?;
            let recorded_at_ms: i64 = connection
                .query_row(
                    "SELECT created_at_ms FROM attempts WHERE id = ?1",
                    rusqlite::params![attempt_id],
                    |row| row.get(0),
                )
                .map_err(|_| format!("there is no attempt with the id {attempt_id}"))?;
            let language: String = connection
                .query_row(
                    "SELECT language FROM words WHERE id = ?1",
                    rusqlite::params![word_id],
                    |row| row.get(0),
                )
                .map_err(|_| format!("there is no word with the id {word_id}"))?;
            connection
                .execute(
                    "INSERT INTO word_attempts
                         (attempt_id, word_id, context_kind, context_ref, recorded_at_ms)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    rusqlite::params![
                        attempt_id,
                        word_id,
                        context_kind,
                        context_ref,
                        recorded_at_ms
                    ],
                )
                .map_err(|e| format!("the attempt could not be linked to the word: {e}"))?;
            recompute_progress(connection, word_id)?;
            recompute_attempt_mastery(connection, &language, attempt_id)?;
            let attempts = read_attempts(connection, word_id)?;
            attempts
                .into_iter()
                .find(|attempt| attempt.attempt_id == attempt_id)
                .ok_or_else(|| format!("the attempt {attempt_id} could not be read back"))
        })
    }
}

/// Write a word's pronunciation, and the phones the reading is made of.
///
/// THE PHONES COME FROM THE ENGINE: the reading is split by the engine's own tokenizer, so the
/// word's phones are the engine's phones and not a guess made here.
pub(crate) fn write_variant(
    transaction: &rusqlite::Transaction<'_>,
    word_id: &str,
    language: &str,
    accent: &str,
    reading: &str,
    syllables: &str,
) -> Result<String, String> {
    let variant_id = format!("wvr_{}", Ulid::from_datetime(SystemTime::now()));
    transaction
        .execute(
            "INSERT INTO word_variants (id, word_id, accent, ipa, syllables, primary_variant)
             VALUES (?1, ?2, ?3, ?4, ?5, 1)",
            rusqlite::params![variant_id, word_id, accent, reading, syllables],
        )
        .map_err(|e| format!("the word's pronunciation could not be written: {e}"))?;
    for (position, segment) in ipa::tokenize_ipa(reading).iter().enumerate() {
        let phone_id = phone_id_of(transaction, language, &segment.ipa);
        if phone_id.is_empty() {
            continue;
        }
        transaction
            .execute(
                "INSERT INTO word_phones (variant_id, position, phone_id, ipa)
                 VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![variant_id, position as i64, phone_id, segment.ipa],
            )
            .map_err(|e| format!("the word's phones could not be written: {e}"))?;
        touch_mastery(transaction, language, &phone_id)?;
    }
    Ok(variant_id)
}

/// Recompute a word's progress, from the attempts that were linked to it.
///
/// THE PROGRESS IS DERIVED: it is recomputed from the attempts every time one is linked, so it
/// cannot drift from the evidence ([[lat.md/architecture/platform-target]] → *Layer 5*).
pub(crate) fn recompute_progress(connection: &Connection, word_id: &str) -> Result<(), String> {
    let (attempts, first_seen_ms, last_seen_ms, first_overall, overall): (
        i64,
        i64,
        i64,
        Option<f64>,
        Option<f64>,
    ) = connection
        .query_row(
            "SELECT COUNT(*), MIN(a.created_at_ms), MAX(a.created_at_ms),
                    (SELECT a3.overall FROM attempts a3
                       JOIN word_attempts wa3 ON wa3.attempt_id = a3.id
                      WHERE wa3.word_id = ?1
                      ORDER BY a3.created_at_ms ASC, a3.id ASC LIMIT 1),
                    (SELECT a2.overall FROM attempts a2
                       JOIN word_attempts wa2 ON wa2.attempt_id = a2.id
                      WHERE wa2.word_id = ?1
                      ORDER BY a2.created_at_ms DESC, a2.id DESC LIMIT 1)
               FROM attempts a
               JOIN word_attempts wa ON wa.attempt_id = a.id
              WHERE wa.word_id = ?1",
            rusqlite::params![word_id],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )
        .map_err(|e| format!("the word's progress could not be read: {e}"))?;
    if attempts == 0 {
        return Ok(());
    }
    let trend = match (overall, first_overall) {
        (Some(overall), Some(first)) => Some(overall - first),
        _ => None,
    };
    connection
        .execute(
            "INSERT OR REPLACE INTO word_progress
                 (word_id, first_seen_ms, last_seen_ms, attempts, overall, first_overall, trend)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![
                word_id,
                first_seen_ms,
                last_seen_ms,
                attempts,
                overall,
                first_overall,
                trend
            ],
        )
        .map_err(|e| format!("the word's progress could not be written: {e}"))?;
    Ok(())
}
