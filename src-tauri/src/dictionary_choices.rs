//! The readings an import could not choose for itself.
//!
//! WHY A CHOICE IS KEPT AND NOT ONLY REPORTED: a reading the platform cannot map to one phone
//! is the learner's to make. The alternatives are named and the learner picks — so the choice
//! belongs to the corpus, with the import that raised it, and not to the report that happened to
//! mention it ([[lat.md/plans/platform-roadmap]] → *P5.9*).
//!
//! THE STORED VALUE IS THE PICK: the reading the learner chose is written as the word's
//! pronunciation and linked to the import, so undoing that import takes the word with it.
//!
//! THE ALTERNATIVES ARE STORED AS THEY ARE: the readings are the corpus's own shape, so they are
//! kept verbatim as JSON and read back unchanged
//! ([[lat.md/architecture/store]] → *The word corpus*).

use std::time::SystemTime;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use ulid::Ulid;

use crate::dictionary::{DictionaryEntry, WordRow};
use crate::dictionary_import::save_entry;
use crate::dictionary_inventory::ensure_inventory;
use crate::store::Store;

/// One reading the learner may confirm.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ChoiceReading {
    /// the reading, as IPA
    pub ipa: String,
    /// the ordered phones, each with its stable key and its IPA
    pub phones: Vec<ChoicePhone>,
}

/// One phone of a reading.
#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ChoicePhone {
    /// the pack's stable key — never the IPA
    pub phone_id: String,
    /// the IPA representation
    pub ipa: String,
}

/// A reading waiting for the learner, before the corpus has an id for it.
#[derive(Clone, Debug)]
pub struct ChoiceDraft {
    /// the import that raised the choice
    pub import_id: String,
    /// the word
    pub word: String,
    /// the language the word is in
    pub language: String,
    /// the accent, when the entry is accent-specific
    pub accent: Option<String>,
    /// the syllable breakdown, when there is one
    pub syllables: Option<String>,
    /// the readings it may be read as
    pub alternatives: Vec<ChoiceReading>,
}

/// A reading waiting for the learner, as the app sees it.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PendingChoice {
    /// the choice's id
    pub id: String,
    /// the import that raised it
    pub import_id: String,
    /// the word
    pub word: String,
    /// the language the word is in
    pub language: String,
    /// the accent, when the entry is accent-specific
    pub accent: Option<String>,
    /// the syllable breakdown, when there is one
    pub syllables: Option<String>,
    /// the readings it may be read as
    pub alternatives: Vec<ChoiceReading>,
}

/// What the app hands the store to confirm a reading.
#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ConfirmChoiceInput {
    /// the choice the learner is answering
    pub choice_id: String,
    /// which of the alternatives they picked
    pub index: usize,
}

impl Store {
    /// Keep a reading the learner has to confirm.
    pub fn save_import_choice(&self, draft: &ChoiceDraft) -> Result<String, String> {
        let id = format!("chc_{}", Ulid::from_datetime(SystemTime::now()));
        let alternatives = serde_json::to_string(&draft.alternatives)
            .map_err(|e| format!("the choice's readings could not be written: {e}"))?;
        self.with_connection(|connection| {
            connection
                .execute(
                    "INSERT INTO import_choices (id, import_id, word, language, accent, syllables,
                                                 alternatives_json)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    rusqlite::params![
                        id,
                        draft.import_id,
                        draft.word,
                        draft.language,
                        draft.accent,
                        draft.syllables,
                        alternatives
                    ],
                )
                .map_err(|e| format!("the choice could not be written: {e}"))?;
            Ok(())
        })?;
        Ok(id)
    }

    /// The readings that are waiting for the learner.
    pub fn pending_import_choices(&self) -> Result<Vec<PendingChoice>, String> {
        self.with_connection(|connection| {
            let mut statement = connection
                .prepare(
                    "SELECT id, import_id, word, language, accent, syllables, alternatives_json
                       FROM import_choices ORDER BY id",
                )
                .map_err(|e| format!("the choices could not be read: {e}"))?;
            let rows = statement
                .query_map([], |row| {
                    let alternatives_json: String = row.get(6)?;
                    let alternatives = readings_of(&alternatives_json)?;
                    Ok(PendingChoice {
                        id: row.get(0)?,
                        import_id: row.get(1)?,
                        word: row.get(2)?,
                        language: row.get(3)?,
                        accent: row.get(4)?,
                        syllables: row.get(5)?,
                        alternatives,
                    })
                })
                .map_err(|e| format!("the choices could not be read: {e}"))?;
            let mut choices = Vec::new();
            for row in rows {
                choices.push(row.map_err(|e| format!("a choice could not be read: {e}"))?);
            }
            Ok(choices)
        })
    }

    /// The learner's pick, written as the word's pronunciation.
    ///
    /// THE PICK AND THE WORD ARE ONE ACT: the word, the choice and the import's count are
    /// written in a single transaction, so a choice cannot be answered twice and a word cannot
    /// exist without the choice that produced it.
    pub fn confirm_import_choice(
        &self,
        choice_id: &str,
        index: usize,
    ) -> Result<WordRow, String> {
        self.with_connection(|connection| {
            ensure_inventory(connection)?;
            let transaction = connection
                .unchecked_transaction()
                .map_err(|e| format!("the reading could not be written: {e}"))?;
            let choice = read_choice(&transaction, choice_id)?;
            let reading = choice.alternatives.get(index).ok_or_else(|| {
                format!("{:?} is not one of the readings for {}", index, choice.word)
            })?;
            let entry = DictionaryEntry {
                word: choice.word.clone(),
                language: choice.language.clone(),
                accent: choice.accent.clone(),
                ipa: reading.ipa.clone(),
                phones: reading
                    .phones
                    .iter()
                    .map(|phone| (phone.phone_id.clone(), phone.ipa.clone()))
                    .collect(),
                syllables: choice.syllables.clone(),
            };
            let row = save_entry(&transaction, &entry, &choice.import_id)?;
            transaction
                .execute(
                    "DELETE FROM import_choices WHERE id = ?1",
                    rusqlite::params![choice_id],
                )
                .map_err(|e| format!("the choice could not be written: {e}"))?;
            transaction
                .execute(
                    "UPDATE imports SET entries =
                       (SELECT COUNT(*) FROM import_entries WHERE import_id = ?1)
                       WHERE id = ?1",
                    rusqlite::params![choice.import_id],
                )
                .map_err(|e| format!("the import's count could not be written: {e}"))?;
            transaction
                .commit()
                .map_err(|e| format!("the reading could not be written: {e}"))?;
            Ok(row)
        })
    }
}

/// The readings a choice holds, read from the JSON the corpus kept.
fn readings_of(json: &str) -> Result<Vec<ChoiceReading>, rusqlite::Error> {
    serde_json::from_str(json).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(6, rusqlite::types::Type::Text, Box::new(e))
    })
}

/// One choice, by its id.
fn read_choice(connection: &Connection, choice_id: &str) -> Result<PendingChoice, String> {
    connection
        .query_row(
            "SELECT id, import_id, word, language, accent, syllables, alternatives_json
               FROM import_choices WHERE id = ?1",
            rusqlite::params![choice_id],
            |row| {
                let alternatives_json: String = row.get(6)?;
                let alternatives = readings_of(&alternatives_json)?;
                Ok(PendingChoice {
                    id: row.get(0)?,
                    import_id: row.get(1)?,
                    word: row.get(2)?,
                    language: row.get(3)?,
                    accent: row.get(4)?,
                    syllables: row.get(5)?,
                    alternatives,
                })
            },
        )
        .map_err(|e| format!("the choice could not be read: {e}"))
}

/// The readings that are waiting for the learner.
#[tauri::command]
pub fn pending_import_choices(
    store: tauri::State<'_, Store>,
) -> Result<Vec<PendingChoice>, String> {
    store.pending_import_choices()
}

/// The learner's pick, written as the word's pronunciation.
#[tauri::command]
pub fn confirm_import_choice(
    store: tauri::State<'_, Store>,
    input: ConfirmChoiceInput,
) -> Result<WordRow, String> {
    store.confirm_import_choice(&input.choice_id, input.index)
}
