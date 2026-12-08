//! The readings waiting for the learner: what is kept, what the pick writes, and what an undone
//! import takes with it.

use super::{ids, store};
use crate::dictionary::ListWordsInput;
use crate::dictionary_choices::{ChoiceDraft, ChoicePhone, ChoiceReading};

/// A choice with two candidate readings, as the importer raises it.
pub(super) fn draft(import_id: &str) -> ChoiceDraft {
    ChoiceDraft {
        import_id: import_id.to_string(),
        word: String::from("beat"),
        language: String::from("en-US"),
        accent: None,
        syllables: None,
        alternatives: vec![
            ChoiceReading {
                ipa: String::from("bit"),
                phones: vec![ChoicePhone {
                    phone_id: String::from("en-US.vowel.%C9%98"),
                    ipa: String::from("ɪ"),
                }],
            },
            ChoiceReading {
                ipa: String::from("bæt"),
                phones: vec![ChoicePhone {
                    phone_id: String::from("en-US.vowel.%C3%A6"),
                    ipa: String::from("æ"),
                }],
            },
        ],
    }
}

/// Given an ambiguous reading, when the store is asked what is waiting, then it is waiting.
///
/// The choice is kept with the import, not only reported: an import that mentioned a choice and
/// forgot it would leave the word out of the corpus with no way back to it.
#[test]
fn a_reading_the_learner_must_choose_waits_in_the_corpus() {
    let (_folder, store) = store();
    let import_id = store
        .begin_import("test.importer", "test.csv")
        .expect("the import is begun");

    store.save_import_choice(&draft(&import_id)).expect("the choice is kept");

    let pending = store
        .pending_import_choices()
        .expect("the choices are listed");
    assert_eq!(pending.len(), 1, "the choice is waiting");
    assert_eq!(pending[0].word, "beat", "it is the word that was ambiguous");
    assert_eq!(pending[0].alternatives.len(), 2, "both readings are named");
    assert_eq!(
        pending[0].alternatives[1].ipa, "bæt",
        "the readings are kept as they were offered"
    );
}

/// Given a waiting choice, when the learner picks a reading, then that reading is the word's.
///
/// The stored value is the pick: the word is written with the reading the learner chose, and the
/// choice is answered, so it does not wait twice.
#[test]
fn the_reading_the_learner_chooses_is_the_one_that_is_stored() {
    let (_folder, store) = store();
    let import_id = store
        .begin_import("test.importer", "test.csv")
        .expect("the import is begun");
    let choice_id = store
        .save_import_choice(&draft(&import_id))
        .expect("the choice is kept");

    let row = store
        .confirm_import_choice(&choice_id, 1)
        .expect("the choice is answered");

    assert_eq!(row.text, "beat", "the word is written");
    let words = store
        .list_words(ListWordsInput::default())
        .expect("the words are listed");
    assert_eq!(ids(&words), vec![row.id.clone()], "the word is in the corpus");
    let record = store.word_record(&row.id).expect("the record is read");
    assert_eq!(record.variants.len(), 1, "the word has one pronunciation");
    assert_eq!(
        record.variants[0].ipa, "bæt",
        "the stored reading is the one the learner picked"
    );
    let pending = store
        .pending_import_choices()
        .expect("the choices are listed");
    assert!(pending.is_empty(), "the answered choice is gone");
}

/// Given a choice that has been answered, when it is answered again, then the store refuses.
///
/// A choice is answered once: answering it twice would write the word twice.
#[test]
fn a_choice_that_is_answered_twice_is_refused() {
    let (_folder, store) = store();
    let import_id = store
        .begin_import("test.importer", "test.csv")
        .expect("the import is begun");
    let choice_id = store
        .save_import_choice(&draft(&import_id))
        .expect("the choice is kept");
    store
        .confirm_import_choice(&choice_id, 0)
        .expect("the choice is answered");

    let error = store
        .confirm_import_choice(&choice_id, 1)
        .expect_err("the second answer is refused");

    assert!(
        error.contains("could not be read"),
        "the error says so: {error}"
    );
    let words = store
        .list_words(ListWordsInput::default())
        .expect("the words are listed");
    assert_eq!(words.len(), 1, "the word was written once");
}

/// Given an import that is deleted, when the store is asked what is waiting, then nothing is.
///
/// A choice belongs to the import that raised it, so an undone import leaves nothing waiting for
/// an answer.
#[test]
fn deleting_an_import_takes_its_waiting_choices_with_it() {
    let (_folder, store) = store();
    let import_id = store
        .begin_import("test.importer", "test.csv")
        .expect("the import is begun");
    store
        .save_import_choice(&draft(&import_id))
        .expect("the choice is kept");

    store
        .delete_import(&import_id)
        .expect("the import is deleted");

    let pending = store
        .pending_import_choices()
        .expect("the choices are listed");
    assert!(pending.is_empty(), "no choice of that import is left");
}
