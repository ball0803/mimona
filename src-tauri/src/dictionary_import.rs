//! The import's provenance, and the undo of an import.
//!
//! AN IMPORT CAN BE UNDONE, AND ONLY FOR ITS OWN WORDS: the import records the words it added,
//! so deleting it removes exactly those — except the ones that carry attempts, because an
//! attempt is evidence and is never deleted
//! ([[lat.md/agents/agent-rules]] → *Every score names a measurement and a reference*).
//!
//! THE IMPORT DOES NOT DICTATE THE DATA MODEL: the importer maps a foreign entry into the
//! corpus's own shape and no further
//! ([[lat.md/architecture/platform-target]] → *The importer adapter*).

use std::time::SystemTime;

use rusqlite::Connection;
use ulid::Ulid;

use crate::dictionary::{DeleteImportReport, DictionaryEntry, WordRow};
use crate::dictionary_inventory::ensure_inventory;
use crate::dictionary_mastery::touch_mastery;
use crate::dictionary_queries::now_ms;
use crate::dictionary_writes::write_variant;
use crate::store::Store;

impl Store {
    /// Record that an import ran, over what source. Returns the import's id.
    pub fn begin_import(&self, importer_id: &str, source: &str) -> Result<String, String> {
        let importer_id = importer_id.trim().to_string();
        if importer_id.is_empty() {
            return Err("the import names no importer".to_string());
        }
        let source = source.trim().to_string();
        if source.is_empty() {
            return Err("the import names no source".to_string());
        }
        let id = format!("imp_{}", Ulid::from_datetime(SystemTime::now()));
        self.with_connection(|connection| {
            connection
                .execute(
                    "INSERT INTO imports (id, importer_id, source, at_ms, entries)
                     VALUES (?1, ?2, ?3, ?4, 0)",
                    rusqlite::params![id, importer_id, source, now_ms()],
                )
                .map_err(|e| format!("the import could not be written: {e}"))?;
            Ok(())
        })?;
        Ok(id)
    }

    /// Write one imported entry as a word, its variant and its phones, linked to the import.
    pub fn save_imported_entry(
        &self,
        entry: &DictionaryEntry,
        import_id: &str,
    ) -> Result<WordRow, String> {
        self.with_connection(|connection| {
            ensure_inventory(connection)?;
            let transaction = connection
                .unchecked_transaction()
                .map_err(|e| format!("the imported word could not be written: {e}"))?;
            let row = save_entry(&transaction, entry, import_id)?;
            transaction
                .commit()
                .map_err(|e| format!("the imported word could not be written: {e}"))?;
            Ok(row)
        })
    }

    /// Close the import, recording how many entries it added.
    pub fn end_import(&self, import_id: &str) -> Result<u32, String> {
        self.with_connection(|connection| {
            let entries: i64 = connection
                .query_row(
                    "SELECT COUNT(*) FROM import_entries WHERE import_id = ?1",
                    rusqlite::params![import_id],
                    |row| row.get(0),
                )
                .map_err(|e| format!("the import's entries could not be read: {e}"))?;
            connection
                .execute(
                    "UPDATE imports SET entries = ?2 WHERE id = ?1",
                    rusqlite::params![import_id, entries],
                )
                .map_err(|e| format!("the import could not be written: {e}"))?;
            Ok(entries as u32)
        })
    }

    /// Delete an import, and every word it added that carries no attempt.
    ///
    /// A word with attempts is kept, because the attempt is the evidence, and the report says how
    /// many words were kept.
    ///
    /// THE DELETION IS ONE ACT: the import's entries, the words and the import itself are
    /// written in a single transaction, so the deletion either happens entirely or not at all. A
    /// half-done deletion would leave words that no import points at, and words nothing can
    /// remove.
    pub fn delete_import(&self, import_id: &str) -> Result<DeleteImportReport, String> {
        self.with_connection(|connection| {
            let transaction = connection
                .unchecked_transaction()
                .map_err(|e| format!("the import could not be deleted: {e}"))?;
            let words = import_words(&transaction, import_id)?;
            // The import's entries go first: a word that is about to be removed must not be
            // pointed at by a row that is still there.
            transaction
                .execute(
                    "DELETE FROM import_entries WHERE import_id = ?1",
                    rusqlite::params![import_id],
                )
                .map_err(|e| format!("the import's entries could not be deleted: {e}"))?;
            // The choices go with the entries: a reading the learner never answered belongs to the
            // import that raised it, so an undone import leaves nothing waiting for an answer.
            transaction
                .execute(
                    "DELETE FROM import_choices WHERE import_id = ?1",
                    rusqlite::params![import_id],
                )
                .map_err(|e| format!("the import's choices could not be deleted: {e}"))?;
            let mut removed = 0u32;
            let mut kept = 0u32;
            for word_id in words {
                let attempts: i64 = transaction
                    .query_row(
                        "SELECT COUNT(*) FROM word_attempts WHERE word_id = ?1",
                        rusqlite::params![word_id],
                        |row| row.get(0),
                    )
                    .map_err(|e| format!("the word's attempts could not be read: {e}"))?;
                if attempts > 0 {
                    // The word survives the import, so it must not keep pointing at it.
                    transaction
                        .execute(
                            "UPDATE words SET source_import = NULL WHERE id = ?1",
                            rusqlite::params![word_id],
                        )
                        .map_err(|e| format!("the word could not be written: {e}"))?;
                    kept += 1;
                    continue;
                }
                delete_word(&transaction, &word_id)?;
                removed += 1;
            }
            transaction
                .execute(
                    "DELETE FROM imports WHERE id = ?1",
                    rusqlite::params![import_id],
                )
                .map_err(|e| format!("the import could not be deleted: {e}"))?;
            transaction
                .commit()
                .map_err(|e| format!("the import could not be deleted: {e}"))?;
            Ok(DeleteImportReport { removed, kept })
        })
    }
}

/// Write one imported entry as a word, its variant and its phones, linked to the import.
///
/// THE ENTRY IS WRITTEN IN THE CALLER'S TRANSACTION: a learner confirming a reading writes the
/// word and the answer to that answer in one act, so the word cannot exist without the choice
/// that produced it.
pub(crate) fn save_entry(
    transaction: &rusqlite::Transaction<'_>,
    entry: &DictionaryEntry,
    import_id: &str,
) -> Result<WordRow, String> {
    let word = entry.word.trim().to_string();
    if word.is_empty() {
        return Err("the entry names no word".to_string());
    }
    let language = entry.language.trim().to_string();
    if language.is_empty() {
        return Err("the entry names no language".to_string());
    }
    let id = format!("wrd_{}", Ulid::from_datetime(SystemTime::now()));
    let created_at_ms = now_ms();
    let accent = entry.accent.clone().unwrap_or_default();
    let syllables = entry.syllables.clone().unwrap_or_default();

    transaction
        .execute(
            "INSERT INTO words (id, text, language, reason, source_import, bookmarked,
                                created_at_ms)
             VALUES (?1, ?2, ?3, 'import', ?4, 0, ?5)",
            rusqlite::params![id, word, language, import_id, created_at_ms],
        )
        .map_err(|e| format!("the imported word could not be written: {e}"))?;
    let variant_id = write_variant(
        transaction,
        &id,
        &language,
        &accent,
        &entry.ipa,
        &syllables,
    )?;
    for (position, (phone_id, ipa)) in entry.phones.iter().enumerate() {
        transaction
            .execute(
                "INSERT OR REPLACE INTO word_phones (variant_id, position, phone_id, ipa)
                 VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![variant_id, position as i64, phone_id, ipa],
            )
            .map_err(|e| format!("the imported phones could not be written: {e}"))?;
        transaction
            .execute(
                "INSERT OR IGNORE INTO phonemes (language, phone_id, ipa, kind)
                 VALUES (?1, ?2, ?3, NULL)",
                rusqlite::params![language, phone_id, ipa],
            )
            .map_err(|e| format!("the imported phones could not be written: {e}"))?;
        touch_mastery(transaction, &language, phone_id)?;
    }
    transaction
        .execute(
            "INSERT OR REPLACE INTO import_entries (import_id, word_id) VALUES (?1, ?2)",
            rusqlite::params![import_id, id],
        )
        .map_err(|e| format!("the import's entries could not be written: {e}"))?;
    Ok(WordRow {
        id,
        text: word,
        language,
        reason: String::from("import"),
        source_import: Some(import_id.to_string()),
        bookmarked: false,
        created_at_ms,
    })
}

/// The words an import added.
fn import_words(connection: &Connection, import_id: &str) -> Result<Vec<String>, String> {
    let mut statement = connection
        .prepare("SELECT word_id FROM import_entries WHERE import_id = ?1 ORDER BY word_id")
        .map_err(|e| format!("the import's entries could not be read: {e}"))?;
    let rows = statement
        .query_map(rusqlite::params![import_id], |row| row.get::<_, String>(0))
        .map_err(|e| format!("the import's entries could not be read: {e}"))?;
    let mut words = Vec::new();
    for row in rows {
        words.push(row.map_err(|e| format!("an import entry could not be read: {e}"))?);
    }
    Ok(words)
}

/// Delete a word, and everything that belongs to it.
fn delete_word(connection: &Connection, word_id: &str) -> Result<(), String> {
    connection
        .execute(
            "DELETE FROM word_phones WHERE variant_id IN
                 (SELECT id FROM word_variants WHERE word_id = ?1)",
            rusqlite::params![word_id],
        )
        .map_err(|e| format!("the word's phones could not be deleted: {e}"))?;
    connection
        .execute(
            "DELETE FROM word_variants WHERE word_id = ?1",
            rusqlite::params![word_id],
        )
        .map_err(|e| format!("the word's pronunciations could not be deleted: {e}"))?;
    connection
        .execute(
            "DELETE FROM word_progress WHERE word_id = ?1",
            rusqlite::params![word_id],
        )
        .map_err(|e| format!("the word's progress could not be deleted: {e}"))?;
    connection
        .execute(
            "DELETE FROM word_schedule WHERE word_id = ?1",
            rusqlite::params![word_id],
        )
        .map_err(|e| format!("the word's schedule could not be deleted: {e}"))?;
    connection
        .execute(
            "DELETE FROM words WHERE id = ?1",
            rusqlite::params![word_id],
        )
        .map_err(|e| format!("the word could not be deleted: {e}"))?;
    Ok(())
}
