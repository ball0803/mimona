//! The corpus's own tests: what the words and the attempts do.
//!
//! The tests are about the corpus, not about the scorecard: an attempt and its phone
//! assessments are what the corpus reads, so they are written the way the store writes them and
//! the corpus is asked about them.

mod choices;
mod collections;
mod flow;
mod helpers;
mod import;
mod ipc;
mod recurring;
mod schedule;

pub(crate) use helpers::{ids, link, save_by_hand, save_imported, seed_attempt, store, words_in};

use rusqlite::Connection;

use crate::dictionary::ListWordsInput;
use crate::store::Store;

/// Given a word saved by hand, when the store is asked for the words, then the word is there.
///
/// The word is not deleted by anything and it is not an attempt: the corpus lists what the
/// learner chose to keep.
#[test]
fn a_word_saved_by_hand_survives_and_is_listed() {
    let (_folder, store) = store();
    let id = save_by_hand(&store, "bird", "bɹɪd");

    let words = store
        .list_words(ListWordsInput::default())
        .expect("the words are listed");

    assert_eq!(ids(&words), vec![id], "the word is in the list");
    assert_eq!(words[0].text, "bird", "the word is the one that was saved");
}

/// Given a word saved by hand, when its record is read, then it has no attempt against it.
///
/// A learner knows a word is hard before any model says so, so the corpus keeps the word
/// without inventing an attempt for it.
#[test]
fn a_word_saved_by_hand_appears_with_no_attempt_against_it() {
    let (_folder, store) = store();
    let id = save_by_hand(&store, "bird", "bɹɪd");

    let record = store.word_record(&id).expect("the record is read");

    assert!(record.attempts.is_empty(), "the word has no attempt");
    assert_eq!(
        record.word.attempts, 0,
        "the word's progress counts no attempt"
    );
    assert!(record.word.overall.is_none(), "the word has no overall");
}

/// Given five attempts of one word, when the record is read, then all five are there.
///
/// The attempts are evidence and they are never rewritten: the fifth does not replace the
/// first.
#[test]
fn five_attempts_of_one_word_leave_five_attempts() {
    let (_folder, store) = store();
    let id = save_by_hand(&store, "bird", "bɹɪd");
    let mut attempt_ids = Vec::new();
    for index in 0..5 {
        let attempt_id = format!("att_{index:026}");
        seed_attempt(
            &store,
            &attempt_id,
            "bird",
            1_700_000_000_000 + index,
            Some(0.7),
            &[],
        );
        link(&store, &attempt_id, &id);
        attempt_ids.push(attempt_id);
    }

    let record = store.word_record(&id).expect("the record is read");

    assert_eq!(record.attempts.len(), 5, "every attempt is kept");
    assert_eq!(
        record.attempts[0].attempt_id, attempt_ids[0],
        "the first attempt is still the first"
    );
    assert_eq!(
        record.attempts[4].attempt_id, attempt_ids[4],
        "the fifth attempt is the fifth"
    );
    assert_eq!(
        record.word.attempts, 5,
        "the word's progress counts five attempts"
    );
}

/// Given a word the learner saved by hand, when an assessment is linked to it, then the word is
/// still there.
///
/// An assessment never deletes a word.
#[test]
fn a_word_added_by_hand_is_never_deleted_by_an_assessment() {
    let (_folder, store) = store();
    let id = save_by_hand(&store, "bird", "bɹɪd");
    seed_attempt(
        &store,
        "att_00000000000000000000000009",
        "bird",
        1_700_000_000_000,
        Some(0.5),
        &[("ɹ", Some(0.4))],
    );
    link(&store, "att_00000000000000000000000009", &id);

    let words = store
        .list_words(ListWordsInput::default())
        .expect("the words are listed");

    assert_eq!(ids(&words), vec![id], "the word is still there");
}

/// Given a linked attempt, when its context is rewritten, then the store refuses.
///
/// The context of an attempt is written once and never rewritten.
#[test]
fn a_word_attempt_context_is_never_rewritten() {
    let (_folder, store) = store();
    let id = save_by_hand(&store, "bird", "bɹɪd");
    seed_attempt(
        &store,
        "att_00000000000000000000000009",
        "bird",
        1_700_000_000_000,
        Some(0.5),
        &[],
    );
    link(&store, "att_00000000000000000000000009", &id);

    let error = store
        .with_connection(|connection| {
            connection
                .execute("UPDATE word_attempts SET context_kind = 'lesson'", [])
                .map_err(|e| e.to_string())
        })
        .expect_err("the rewrite is refused");

    assert!(
        error.contains("never rewritten"),
        "the error says so: {error}"
    );
}

/// Given a store written by the old schema, when it is opened, then the dictionary's tables are
/// there.
///
/// The schema is run again when the version is older than this code's, so an existing learner
/// gains the corpus without losing anything.
#[test]
fn a_store_written_by_the_old_schema_gains_the_dictionary_tables() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    {
        let connection =
            Connection::open(folder.path().join("phoneme-coach.sqlite3")).expect("a database");
        connection
            .execute_batch("PRAGMA user_version = 2;")
            .expect("the old version is written");
    }
    let store = Store::new(folder.path().to_path_buf());

    let id = save_by_hand(&store, "bird", "bɹɪd");

    let words = store
        .list_words(ListWordsInput::default())
        .expect("the words are listed");
    assert_eq!(
        ids(&words),
        vec![id],
        "the corpus's tables were created by the migration"
    );
}
