//! The import's own tests: what an import adds, and what deleting it takes away.

use super::{ids, link, save_imported, seed_attempt, store};
use crate::dictionary::ListWordsInput;

/// Given an import that added two words, when the import is deleted, then the word without an
/// attempt is removed and the word with an attempt is kept.
#[test]
fn deleting_an_import_removes_its_words_and_keeps_one_that_has_attempts() {
    let (_folder, store) = store();
    let import_id = store
        .begin_import("test.importer", "test.csv")
        .expect("the import is begun");
    let kept = save_imported(
        &store,
        &import_id,
        "bird",
        "bɹɪd",
        &[("en-US.approximant.%C9%B9", "ɹ")],
    );
    let removed = save_imported(
        &store,
        &import_id,
        "rhyme",
        "ɹaɪm",
        &[("en-US.approximant.%C9%B9", "ɹ")],
    );
    seed_attempt(
        &store,
        "att_00000000000000000000000009",
        "bird",
        1_700_000_000_000,
        Some(0.5),
        &[],
    );
    link(&store, "att_00000000000000000000000009", &kept);
    let entries = store.end_import(&import_id).expect("the import is closed");
    assert_eq!(entries, 2, "the import added two entries");

    let report = store
        .delete_import(&import_id)
        .expect("the import is deleted");

    assert_eq!(report.removed, 1, "the word without an attempt is removed");
    assert_eq!(report.kept, 1, "the word with an attempt is kept");
    let words = store
        .list_words(ListWordsInput::default())
        .expect("the words are listed");
    assert_eq!(
        ids(&words),
        vec![kept.clone()],
        "only the word with the attempt is left"
    );
    assert_ne!(kept, removed, "the two words were different");
    let source: Option<String> = store
        .with_connection(|connection| {
            connection
                .query_row(
                    "SELECT source_import FROM words WHERE id = ?1",
                    rusqlite::params![kept],
                    |row| row.get(0),
                )
                .map_err(|e| e.to_string())
        })
        .expect("the word is read");
    assert!(
        source.is_none(),
        "the word that was kept does not point at the import that is gone"
    );
}

/// Given an import that has been deleted, when the store is asked about it, then none of it is
/// left.
///
/// The deletion is one act: the import, its entries and the words it added all go together, so
/// nothing is left behind that points at an import which is gone.
#[test]
fn a_deleted_import_leaves_no_trace_of_itself() {
    let (_folder, store) = store();
    let import_id = store
        .begin_import("test.importer", "test.csv")
        .expect("the import is begun");
    save_imported(
        &store,
        &import_id,
        "bird",
        "bɹɪd",
        &[("en-US.approximant.%C9%B9", "ɹ")],
    );
    store.end_import(&import_id).expect("the import is closed");

    store
        .delete_import(&import_id)
        .expect("the import is deleted");

    let imports: i64 = store
        .with_connection(|connection| {
            connection
                .query_row(
                    "SELECT COUNT(*) FROM imports WHERE id = ?1",
                    rusqlite::params![import_id],
                    |row| row.get(0),
                )
                .map_err(|e| e.to_string())
        })
        .expect("the import is counted");
    assert_eq!(imports, 0, "the import is gone");
    let entries: i64 = store
        .with_connection(|connection| {
            connection
                .query_row(
                    "SELECT COUNT(*) FROM import_entries WHERE import_id = ?1",
                    rusqlite::params![import_id],
                    |row| row.get(0),
                )
                .map_err(|e| e.to_string())
        })
        .expect("the entries are counted");
    assert_eq!(entries, 0, "the import's entries are gone");
    let words = store
        .list_words(ListWordsInput::default())
        .expect("the words are listed");
    assert!(words.is_empty(), "no word of the import is left");
}
