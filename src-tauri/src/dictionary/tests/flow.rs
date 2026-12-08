//! The corpus's own end-to-end journey: the learner saves words, repeats one badly, and asks the
//! corpus what to work on.

use super::{ids, link, save_by_hand, seed_attempt, store, words_in};
use crate::dictionary::ListWordsInput;

/// Given a learner who saves two words, repeats one of them badly, and then asks the corpus what
/// to work on, then every part of the corpus tells the same story.
#[test]
fn the_whole_journey_tells_the_same_story() {
    let (_folder, store) = store();
    let bird = save_by_hand(&store, "bird", "bɹɪd");
    save_by_hand(&store, "rhyme", "ɹaɪm");
    seed_attempt(
        &store,
        "att_00000000000000000000000001",
        "bird",
        1_700_000_000_000,
        Some(0.5),
        &[("ɹ", Some(0.4))],
    );
    link(&store, "att_00000000000000000000000001", &bird);

    let words = store
        .list_words(ListWordsInput::default())
        .expect("the words are listed");
    assert_eq!(words.len(), 2, "both saved words are in the corpus");

    assert_eq!(
        ids(&words_in(&store, "problematic")),
        vec![bird.clone()],
        "the word that failed is the one to work on"
    );

    let record = store.word_record(&bird).expect("the record is read");
    assert_eq!(
        record.word.problem_phones.len(),
        1,
        "the record names the phone that failed"
    );
    assert_eq!(
        record.recommendations.len(),
        1,
        "the record says what to work on"
    );
    assert!(
        record.recommendations[0].contains("/ɹ/"),
        "it names the sound to practise: {:?}",
        record.recommendations
    );

    let phones = store
        .recurring_phones(None)
        .expect("the recurring phones are read");
    assert_eq!(phones.len(), 1, "one phone repeats");
    assert_eq!(phones[0].ipa, "ɹ", "it is the phone both words have");
    assert_eq!(phones[0].words, 2, "it is in both words");

    let schedule = store.schedule_word(&bird).expect("the word is scheduled");
    assert_eq!(
        schedule.rule, "review daily: the last attempt had a failing sound",
        "the rule names the attempt it is about"
    );
    assert_eq!(schedule.interval_days, 1, "the word comes back tomorrow");

    let due = store
        .due_words(None)
        .expect("the words that are due are listed");
    assert!(due.is_empty(), "the word is not due yet");
}
