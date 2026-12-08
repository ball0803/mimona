//! The recurring-problem detector's own tests: which sounds repeat across the saved words.

use super::{link, save_by_hand, seed_attempt, store};
use crate::dictionary::ListWordsInput;

/// Given two saved words that contain the same phone, when the recurring detector is read, then
/// it names that phone.
///
/// The detector is a query over the mastery, not a new subsystem.
#[test]
fn the_recurring_detector_names_the_phone_that_repeats_across_saved_words() {
    let (_folder, store) = store();
    save_by_hand(&store, "bird", "bɹɪd");
    save_by_hand(&store, "rhyme", "ɹaɪm");

    let phones = store
        .recurring_phones(None)
        .expect("the recurring phones are read");

    assert_eq!(phones.len(), 1, "one phone repeats");
    assert_eq!(phones[0].ipa, "ɹ", "it is the phone both words have");
    assert_eq!(phones[0].words, 2, "it is in both words");
    let words = store
        .list_words(ListWordsInput {
            collection: Some(String::from("phone")),
            phone_id: Some(phones[0].phone_id.clone()),
            ..Default::default()
        })
        .expect("the words are listed");
    assert_eq!(words.len(), 2, "the phone collection names the two words");
}

/// Given two phones that recur across the same number of words, when the detector is read, then
/// the one that has been measured comes first.
///
/// A phone nobody has been measured on is not yet known to be weak, so it does not outrank a
/// phone that was measured and found weak.
#[test]
fn a_measured_phone_outranks_an_unmeasured_one_that_recurs_as_often() {
    let (_folder, store) = store();
    save_by_hand(&store, "bird", "bɹɪd");
    save_by_hand(&store, "roar", "ɹɔɹ");
    let cat = save_by_hand(&store, "cat", "kæt");
    let hat = save_by_hand(&store, "hat", "hæt");
    seed_attempt(
        &store,
        "att_00000000000000000000000001",
        "cat",
        1_700_000_000_000,
        Some(0.3),
        &[("t", Some(0.3))],
    );
    link(&store, "att_00000000000000000000000001", &cat);
    seed_attempt(
        &store,
        "att_00000000000000000000000002",
        "hat",
        1_700_000_100_000,
        Some(0.3),
        &[("t", Some(0.3))],
    );
    link(&store, "att_00000000000000000000000002", &hat);

    let phones = store
        .recurring_phones(None)
        .expect("the recurring phones are read");

    let measured = phones
        .iter()
        .position(|phone| phone.ipa == "t")
        .expect("the measured phone is in the list");
    let unmeasured = phones
        .iter()
        .position(|phone| phone.ipa == "ɹ")
        .expect("the unmeasured phone is in the list");
    assert!(
        measured < unmeasured,
        "the measured phone comes first: {phones:?}"
    );
}
