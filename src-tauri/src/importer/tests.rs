//! The importer host's own tests: what an import writes into the corpus, and what it reports
//! instead of writing.

use std::path::PathBuf;

use rusqlite::Connection;

use crate::dictionary::{ListWordsInput, SaveWordInput};
use crate::dictionary_inventory::ensure_inventory;
use crate::importer::{run_import, ImportDictionaryInput};
use crate::store::Store;

/// A store in a folder that goes away with the test.
fn store() -> (tempfile::TempDir, Store) {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let store = Store::new(folder.path().to_path_buf());
    (folder, store)
}

/// A file with the text in it, in a folder that goes away with the test.
fn file(name: &str, text: &str) -> (tempfile::TempDir, PathBuf) {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let path = folder.path().join(name);
    std::fs::write(&path, text).expect("the file is written");
    (folder, path)
}

/// The import of a file, in a format.
fn import(store: &Store, path: &PathBuf, format: &str) -> crate::importer::ImportReport {
    run_import(
        store,
        &ImportDictionaryInput {
            path: path.display().to_string(),
            format: format.to_string(),
            language: String::from("en-US"),
            accent: None,
        },
    )
    .expect("the import runs")
}

/// The words in the corpus.
fn words(store: &Store) -> Vec<String> {
    store
        .list_words(ListWordsInput {
            language: Some(String::from("en-US")),
            ..Default::default()
        })
        .expect("the words are listed")
        .into_iter()
        .map(|word| word.text)
        .collect()
}

/// Given a Yomitan dictionary, when it is imported, then its words are in the corpus.
#[test]
fn a_yomitan_dictionary_is_imported_into_the_corpus() {
    let (_folder, store) = store();
    let (_files, path) = file(
        "dictionary.json",
        r#"[{"term": "cat", "reading": "kæt", "freq": 3, "tags": ["noun"]}]"#,
    );

    let report = import(&store, &path, "yomitan");

    assert_eq!(report.imported, 1, "one word was written");
    assert_eq!(report.ambiguous.len(), 0, "nothing was ambiguous");
    assert_eq!(report.unresolved.len(), 0, "nothing was unresolved");
    assert_eq!(words(&store), vec![String::from("cat")], "the word is in the corpus");
}

/// Given a CSV dictionary, when it is imported, then its words are in the corpus.
#[test]
fn a_csv_dictionary_is_imported_into_the_corpus() {
    let (_folder, store) = store();
    let (_files, path) = file(
        "dictionary.csv",
        "word,ipa,accent\ncat,kæt,RP\n",
    );

    let report = import(&store, &path, "csv");

    assert_eq!(report.imported, 1, "one word was written");
    assert_eq!(words(&store), vec![String::from("cat")], "the word is in the corpus");
}

/// Given a dictionary whose entry names a word the platform cannot read, when it is imported, then
/// the entry is reported and nothing is written.
///
/// The reason names the two ways out, so the learner is not left with a silent gap.
#[test]
fn an_entry_the_platform_cannot_read_is_reported_and_not_written() {
    let (_folder, store) = store();
    let (_files, path) = file("dictionary.json", r#"[{"term": "猫", "reading": "ねこ"}]"#);

    let report = run_import(
        &store,
        &ImportDictionaryInput {
            path: path.display().to_string(),
            format: String::from("yomitan"),
            language: String::from("ja"),
            accent: None,
        },
    )
    .expect("the import runs");

    assert_eq!(report.imported, 0, "nothing was written");
    assert_eq!(report.unresolved.len(), 1, "the entry is reported");
    let unresolved = &report.unresolved[0];
    assert_eq!(unresolved.word.as_deref(), Some("猫"), "the word is named");
    assert!(
        unresolved.reason.contains("phonemizer"),
        "the reason names the external phonemizer: {}",
        unresolved.reason
    );
    assert!(
        unresolved.reason.contains("by hand"),
        "the reason names the manual correction: {}",
        unresolved.reason
    );
}

/// Given a symbol the inventory names twice, when the dictionary is imported, then the word is
/// ambiguous and is not written.
///
/// The learner confirms the reading; the importer does not choose one.
#[test]
fn an_ambiguous_entry_is_reported_and_not_written() {
    let (_folder, store) = store();
    // the pack's phones are there first, so the inventory is the pack's own
    store
        .with_connection(|connection: &Connection| ensure_inventory(connection))
        .expect("the inventory is written");
    store
        .with_connection(|connection: &Connection| {
            connection
                .execute(
                    "INSERT OR REPLACE INTO phonemes (language, phone_id, ipa, kind)
                     VALUES ('en-US', 'en-US.test.k2', 'k', NULL)",
                    [],
                )
                .map_err(|e| e.to_string())
        })
        .expect("the second phone is written");
    let (_files, path) = file("dictionary.json", r#"[{"term": "cat", "reading": "kæt"}]"#);

    let report = import(&store, &path, "yomitan");

    assert_eq!(report.imported, 0, "nothing was written");
    assert_eq!(report.ambiguous.len(), 1, "the word is ambiguous");
    let ambiguous = &report.ambiguous[0];
    assert_eq!(ambiguous.word, "cat", "the word is named");
    assert_eq!(ambiguous.alternatives.len(), 2, "two readings are offered");
    assert!(words(&store).is_empty(), "the word is not in the corpus");
}

/// Given a dictionary with no reading, when it is imported, then the pack's own converter reads
/// the words.
///
/// The reading is the planner's own, and the phones are the inventory's keys.
#[test]
fn a_dictionary_without_a_reading_is_read_by_the_pack() {
    let (_folder, store) = store();
    let (_files, path) = file("dictionary.json", r#"[{"term": "buttercup"}]"#);

    let report = import(&store, &path, "yomitan");

    assert_eq!(report.imported, 1, "one word was written");
    assert_eq!(
        report.unresolved.len(),
        0,
        "nothing was unresolved: {:?}",
        report.unresolved
    );
    assert_eq!(
        words(&store),
        vec![String::from("buttercup")],
        "the word is in the corpus"
    );
}

/// Given an import that ran, when it is undone, then the words it added are gone.
#[test]
fn the_import_is_recorded_and_can_be_undone() {
    let (_folder, store) = store();
    let (_files, path) = file("dictionary.json", r#"[{"term": "cat", "reading": "kæt"}]"#);

    let report = import(&store, &path, "yomitan");

    let deleted = store.delete_import(&report.import_id).expect("the import is deleted");
    assert_eq!(deleted.removed, 1, "the word was removed");
    assert_eq!(deleted.kept, 0, "no word was kept");
    assert!(words(&store).is_empty(), "the corpus is empty again");
}

/// Given a file that is not there, when it is imported, then it is an error that says so.
#[test]
fn a_file_that_is_not_there_is_an_error() {
    let (_folder, store) = store();

    let error = run_import(
        &store,
        &ImportDictionaryInput {
            path: String::from("/nowhere/dictionary.json"),
            format: String::from("yomitan"),
            language: String::from("en-US"),
            accent: None,
        },
    )
    .expect_err("the file is not there");

    assert!(
        error.contains("/nowhere/dictionary.json"),
        "the error names the file: {error}"
    );
}

/// Given a format the importer does not read, when it is imported, then it is an error that names
/// the format.
#[test]
fn a_format_the_importer_does_not_read_is_an_error() {
    let (_folder, store) = store();
    let (_files, path) = file("dictionary.txt", "cat");

    let error = run_import(
        &store,
        &ImportDictionaryInput {
            path: path.display().to_string(),
            format: String::from("txt"),
            language: String::from("en-US"),
            accent: None,
        },
    )
    .expect_err("the format is not read");

    assert!(error.contains("txt"), "the error names the format: {error}");
}

/// Given a word the learner saved by hand, when it is imported, then the corpus keeps both.
///
/// The import adds its own words; it does not take the learner's away.
#[test]
fn an_import_does_not_touch_the_words_the_learner_saved() {
    let (_folder, store) = store();
    store
        .save_word(SaveWordInput {
            text: String::from("bird"),
            language: String::from("en-US"),
            reason: String::from("manual"),
            accent: None,
            ipa: Some(String::from("bɹɪd")),
            syllables: None,
            source_import: None,
        })
        .expect("the word is saved");
    let (_files, path) = file("dictionary.json", r#"[{"term": "cat", "reading": "kæt"}]"#);

    import(&store, &path, "yomitan");

    let mut texts = words(&store);
    texts.sort();
    assert_eq!(
        texts,
        vec![String::from("bird"), String::from("cat")],
        "both words are in the corpus"
    );
}
