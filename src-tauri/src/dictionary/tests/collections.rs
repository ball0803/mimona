//! The practice queue's own tests: the six collections, each one a question asked of the corpus.

use super::{ids, link, save_by_hand, seed_attempt, store, words_in};
use crate::dictionary::{ListWordsInput, SaveWordInput};
use crate::dictionary_collections::Collection;

/// Given a word whose latest attempt had a phone that failed, when the collections are read,
/// then the word is in the problematic collection.
///
/// The failing phone is named by its stable id, so the learner is told which sound to work on.
#[test]
fn a_word_with_a_failing_phone_is_in_the_problematic_collection() {
    let (_folder, store) = store();
    let id = save_by_hand(&store, "bird", "bɹɪd");
    seed_attempt(
        &store,
        "att_01HZZZZZZZZZZZZZZZZZZZZZZZ",
        "bird",
        1_700_000_000_000,
        Some(0.5),
        &[("ɹ", Some(0.4))],
    );
    link(&store, "att_01HZZZZZZZZZZZZZZZZZZZZZZZ", &id);

    let words = words_in(&store, "problematic");

    assert_eq!(
        ids(&words),
        vec![id.clone()],
        "the word is in the collection"
    );
    let record = store.word_record(&id).expect("the record is read");
    assert_eq!(record.word.problem_phones.len(), 1, "one phone failed");
    assert!(
        record.word.problem_phones[0].ends_with("%C9%B9"),
        "the failing phone is named by its stable id: {:?}",
        record.word.problem_phones
    );
}

/// Given a word that improved but is not clean yet, when the collections are read, then the word
/// is in the improved collection.
///
/// The word's latest overall is 0.15 or more above its first, and still below the ceiling.
#[test]
fn a_word_that_improved_but_is_not_clean_is_in_the_improved_collection() {
    let (_folder, store) = store();
    let id = save_by_hand(&store, "bird", "bɹɪd");
    seed_attempt(
        &store,
        "att_00000000000000000000000001",
        "bird",
        1_700_000_000_000,
        Some(0.5),
        &[],
    );
    seed_attempt(
        &store,
        "att_00000000000000000000000002",
        "bird",
        1_700_000_100_000,
        Some(0.7),
        &[],
    );
    link(&store, "att_00000000000000000000000001", &id);
    link(&store, "att_00000000000000000000000002", &id);

    let words = words_in(&store, "improved");

    assert_eq!(
        ids(&words),
        vec![id.clone()],
        "the word is in the collection"
    );
    let record = store.word_record(&id).expect("the record is read");
    let trend = record.word.trend.expect("the word has a trend");
    assert!(
        (trend - 0.2).abs() < 1e-9,
        "the word's trend is its latest minus its first: {trend}"
    );
}

/// Given a word whose schedule is past, when the collections are read, then the word is due.
#[test]
fn a_word_whose_schedule_is_past_is_in_the_due_collection() {
    let (_folder, store) = store();
    let id = save_by_hand(&store, "bird", "bɹɪd");
    store.schedule_word(&id).expect("the word is scheduled");
    store
        .with_connection(|connection| {
            connection
                .execute(
                    "UPDATE word_schedule SET due_at_ms = 1000 WHERE word_id = ?1",
                    rusqlite::params![id],
                )
                .map_err(|e| e.to_string())
        })
        .expect("the schedule is moved into the past");

    let words = words_in(&store, "due");

    assert_eq!(ids(&words), vec![id.clone()], "the word is due");
    let due = store
        .due_words(None)
        .expect("the words that are due are listed");
    assert_eq!(
        due.len(),
        1,
        "the word is in the list of the words that are due"
    );
}

/// Given the six collections, when they are read, then each one has its id and its label.
#[test]
fn the_practice_queue_has_its_six_collections() {
    let (_folder, store) = store();
    save_by_hand(&store, "bird", "bɹɪd");

    let summaries = store
        .practice_collections()
        .expect("the collections are read");

    assert_eq!(summaries.len(), 6, "there are six collections");
    let ids: Vec<&str> = summaries
        .iter()
        .map(|summary| summary.id.as_str())
        .collect();
    assert_eq!(
        ids,
        vec![
            "problematic",
            "low_score",
            "phone",
            "improved",
            "due",
            "bookmarked"
        ],
        "the collections are the ones the app filters on"
    );
    let phone = summaries
        .iter()
        .find(|summary| summary.id == Collection::Phone.id())
        .expect("the phone collection is there");
    assert_eq!(
        phone.count, 4,
        "the saved word has four phones in the inventory"
    );
}

/// Given a word that was saved by hand, when it is listed, then it is there and it has no
/// attempt against it.
#[test]
fn a_hand_saved_word_lists_without_an_attempt() {
    let (_folder, store) = store();
    save_by_hand(&store, "bird", "bɹɪd");

    let words = store
        .list_words(ListWordsInput::default())
        .expect("the words are listed");

    assert_eq!(words.len(), 1, "the word is in the list");
    assert_eq!(words[0].attempts, 0, "the word has no attempt");
    assert!(words[0].overall.is_none(), "the word has no overall");
}

/// Given a word with no attempt, when it is saved with an empty text, then the store refuses.
#[test]
fn a_word_with_no_text_is_refused() {
    let (_folder, store) = store();

    let error = store
        .save_word(SaveWordInput {
            text: String::from("  "),
            language: String::from("en-US"),
            reason: String::from("manual"),
            accent: None,
            ipa: None,
            syllables: None,
            source_import: None,
        })
        .expect_err("the word is refused");

    assert!(error.contains("no word"), "the error says so: {error}");
}
