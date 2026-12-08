//! The corpus tests' shared helpers: a store that goes away with the test, and the way a word
//! and an attempt are written.

use crate::dictionary::{DictionaryEntry, ListWordsInput, SaveWordInput, WordSummary};
use crate::store::Store;

/// A store in a folder that goes away with the test.
pub(crate) fn store() -> (tempfile::TempDir, Store) {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let store = Store::new(folder.path().to_path_buf());
    (folder, store)
}

/// Save a word by hand, with the reading the learner typed.
pub(crate) fn save_by_hand(store: &Store, text: &str, reading: &str) -> String {
    store
        .save_word(SaveWordInput {
            text: text.to_string(),
            language: String::from("en-US"),
            reason: String::from("manual"),
            accent: None,
            ipa: Some(reading.to_string()),
            syllables: None,
            source_import: None,
        })
        .expect("the word is saved")
        .id
}

/// Save a word that an import brought in.
pub(crate) fn save_imported(
    store: &Store,
    import_id: &str,
    text: &str,
    reading: &str,
    phones: &[(&str, &str)],
) -> String {
    store
        .save_imported_entry(
            &DictionaryEntry {
                word: text.to_string(),
                language: String::from("en-US"),
                accent: None,
                ipa: reading.to_string(),
                phones: phones
                    .iter()
                    .map(|(phone_id, ipa)| (String::from(*phone_id), String::from(*ipa)))
                    .collect(),
                syllables: None,
            },
            import_id,
        )
        .expect("the entry is written")
        .id
}

/// The words of one collection.
pub(crate) fn words_in(store: &Store, collection: &str) -> Vec<WordSummary> {
    store
        .list_words(ListWordsInput {
            collection: Some(collection.to_string()),
            ..Default::default()
        })
        .expect("the words are listed")
}

/// Write an attempt and its phone assessments, the way the store writes them.
///
/// The attempt carries the overall the scorecard's totals carried, and each phone carries the
/// correctness the scorecard gave it.
pub(crate) fn seed_attempt(
    store: &Store,
    attempt_id: &str,
    word: &str,
    created_at_ms: i64,
    overall: Option<f64>,
    phones: &[(&str, Option<f64>)],
) {
    store
        .with_connection(|connection| {
            connection
                .execute(
                    "INSERT INTO attempts
                         (id, word, focus, body, created_at_ms, target_version,
                          scorecard_version, scorecard_json, overall, excluded_json)
                     VALUES (?1, ?2, NULL, 'female', ?3, 1, NULL, NULL, ?4, '[]')",
                    rusqlite::params![attempt_id, word, created_at_ms, overall],
                )
                .map_err(|e| e.to_string())?;
            for (position, (ipa, correctness)) in phones.iter().enumerate() {
                connection
                    .execute(
                        "INSERT INTO phone_assessments
                             (attempt_id, position, ipa, correctness, accuracy, fluency,
                              completeness, prosody)
                         VALUES (?1, ?2, ?3, ?4, NULL, NULL, NULL, NULL)",
                        rusqlite::params![attempt_id, position as i64, ipa, correctness],
                    )
                    .map_err(|e| e.to_string())?;
            }
            Ok(())
        })
        .expect("the attempt is written");
}

/// Link an attempt to a word, as the drill does.
pub(crate) fn link(store: &Store, attempt_id: &str, word_id: &str) {
    store
        .link_attempt(attempt_id, word_id, "manual", None)
        .expect("the attempt is linked");
}

/// The ids of the words in a collection.
pub(crate) fn ids(words: &[WordSummary]) -> Vec<String> {
    words.iter().map(|word| word.id.clone()).collect()
}
