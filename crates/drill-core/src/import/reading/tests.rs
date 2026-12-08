//! The reading paths' own tests: the four ways a reading becomes a pronunciation, and the phone
//! rule that decides whether a reading can be named at all.

use super::*;
use crate::import::{ImportedEntry, Inventory, InventoryPhone};

/// The inventory the tests resolve against: one phone per symbol, each with its own stable key.
fn inventory() -> Inventory {
    let mut inventory = Inventory::new();
    for symbol in ["k", "l", "t", "æ", "b", "ʌ", "ɾ", "ɚ", "ɝ", "p", "ɹ", "eɪ", "aɪ"] {
        inventory.add(
            "en-US",
            InventoryPhone {
                phone_id: format!("en-US.test.{symbol}"),
                ipa: symbol.to_string(),
                kind: None,
            },
        );
    }
    inventory
}

/// An entry in a language, with nothing else filled in.
fn entry(word: &str, language: &str) -> ImportedEntry {
    ImportedEntry::new(word, language)
}

/// Given an entry that carries an IPA, when it is resolved, then every symbol becomes the
/// inventory's own key for it, in the order the reading gives.
///
/// The key is the inventory's, never the IPA string: the reading is how the phone is shown, and
/// the key is what it is.
#[test]
fn an_entry_with_an_ipa_is_resolved_against_the_inventory() {
    let mut imported = entry("cat", "en-US");
    imported.ipa = Some(String::from("kæt"));

    let resolution = resolve(&imported, &inventory());

    match resolution {
        Resolution::Resolved(canonical) => {
            let canonical = *canonical;
            assert_eq!(canonical.word, "cat", "the word is the word");
            assert_eq!(canonical.ipa, "kæt", "the reading is used as it stands");
            assert_eq!(canonical.phones.len(), 3, "three phones");
            assert_eq!(canonical.phones[0].phone_id, "en-US.test.k", "the first key");
            assert_eq!(canonical.phones[1].phone_id, "en-US.test.æ", "the second key");
            assert_eq!(canonical.phones[2].phone_id, "en-US.test.t", "the third key");
            assert_eq!(canonical.phones[0].ipa, "k", "the phone keeps its IPA");
        }
        other => panic!("the entry is resolved: {other:?}"),
    }
}

/// Given a symbol the inventory does not have, when the entry is resolved, then it is unresolved
/// and the reason names the symbol.
///
/// The reason names the symbol, so the learner is told what is missing rather than that something
/// is.
#[test]
fn a_symbol_that_is_not_in_the_inventory_is_unresolved_and_names_the_symbol() {
    let mut imported = entry("cat", "en-US");
    imported.ipa = Some(String::from("kæq"));

    let resolution = resolve(&imported, &inventory());

    match resolution {
        Resolution::Unresolved { word, reason } => {
            assert_eq!(word, "cat", "the word is named");
            assert!(reason.contains("q"), "the reason names the symbol: {reason}");
        }
        other => panic!("the entry is unresolved: {other:?}"),
    }
}

/// Given a symbol that names several phones, when the entry is resolved, then it is ambiguous and
/// the alternatives are named.
///
/// Nothing is chosen: the alternatives are the readings the learner may confirm.
#[test]
fn a_symbol_that_names_several_phones_is_ambiguous() {
    let mut stocked = inventory();
    stocked.add(
        "en-US",
        InventoryPhone {
            phone_id: String::from("en-US.test.ae.other"),
            ipa: String::from("æ"),
            kind: None,
        },
    );
    let mut imported = entry("cat", "en-US");
    imported.ipa = Some(String::from("kæt"));

    let resolution = resolve(&imported, &stocked);

    match resolution {
        Resolution::Ambiguous { word, alternatives } => {
            assert_eq!(word, "cat", "the word is named");
            assert_eq!(alternatives.len(), 2, "two readings are offered");
            assert_eq!(alternatives[0].phones[1].phone_id, "en-US.test.æ", "the first reading");
            assert_eq!(
                alternatives[1].phones[1].phone_id,
                "en-US.test.ae.other",
                "the second reading"
            );
        }
        other => panic!("the entry is ambiguous: {other:?}"),
    }
}

/// Given an entry whose reading is a script the platform cannot read, when it is resolved, then it
/// is unresolved and the reason names the two ways out.
///
/// There is no external phonemizer in v1, so the reason says so and names the other way: the
/// learner's own correction.
#[test]
fn a_reading_in_a_script_is_unresolved_and_names_the_two_ways_out() {
    let mut imported = entry("猫", "ja");
    imported.reading = Some(String::from("ねこ"));

    let resolution = resolve(&imported, &inventory());

    match resolution {
        Resolution::Unresolved { word, reason } => {
            assert_eq!(word, "猫", "the word is named");
            assert!(
                reason.contains("phonemizer"),
                "the reason names the external phonemizer: {reason}"
            );
            assert!(
                reason.contains("by hand"),
                "the reason names the manual correction: {reason}"
            );
        }
        other => panic!("the entry is unresolved: {other:?}"),
    }
}

/// Given an English word with no reading at all, when it is resolved, then the pack's own
/// converter reads it and the planner's own IPA is the reading.
///
/// The converter is the engine's: no grapheme-to-phoneme rule is written here.
#[test]
fn an_english_word_without_a_reading_is_read_by_the_pack() {
    crate::dictionary::testing::dictionary();
    let imported = entry("buttercup", "en-US");

    let resolution = resolve(&imported, &inventory());

    match resolution {
        Resolution::Resolved(canonical) => {
            let canonical = *canonical;
            assert_eq!(canonical.ipa, "bˈʌɾɚkʌp", "the engine's own reading");
            assert_eq!(canonical.phones.len(), 7, "seven phones");
            assert_eq!(canonical.phones[0].phone_id, "en-US.test.b", "the first key");
            assert_eq!(canonical.phones[2].phone_id, "en-US.test.ɾ", "the flap is its own phone");
        }
        other => panic!("the entry is resolved: {other:?}"),
    }
}

/// Given an English word whose vowel is a diphthong, when it is resolved, then the reading names
/// the diphthong as one phone.
///
/// The planner expands a diphthong into the two halves it is spoken in, and those halves are a
/// synthesis detail — the inventory holds the language's phonemes — so the reading is written with
/// the phoneme, which is a phone the inventory owns.
#[test]
fn a_diphthong_is_read_as_the_phone_the_inventory_names() {
    crate::dictionary::testing::dictionary();
    let imported = entry("late", "en-US");

    let resolution = resolve(&imported, &inventory());

    match resolution {
        Resolution::Resolved(canonical) => {
            let canonical = *canonical;
            assert_eq!(canonical.ipa, "lˈeɪt", "the diphthong is one phone");
            assert_eq!(canonical.phones.len(), 3, "three phones");
            assert_eq!(
                canonical.phones[1].phone_id,
                "en-US.test.eɪ",
                "the diphthong's own key"
            );
        }
        other => panic!("the entry is resolved: {other:?}"),
    }
}

/// Given a reading that is the word's own spelling, when the convention is detected, then it is
/// not IPA.
///
/// A spelling is not a transcription, and treating it as one would resolve the word to the letters
/// it is written with.
#[test]
fn a_reading_that_is_the_word_itself_is_not_ipa() {
    let mut imported = entry("cat", "en-US");
    imported.reading = Some(String::from("cat"));

    assert_eq!(detect(&imported), Convention::LanguageSpecific);
}

/// Given a reading the engine can say, when the convention is detected, then it is IPA.
#[test]
fn a_reading_the_engine_can_say_is_ipa() {
    let mut imported = entry("cat", "en-US");
    imported.reading = Some(String::from("kæt"));

    assert_eq!(detect(&imported), Convention::Ipa);
}

/// Given an entry that carries an IPA, when the convention is detected, then it is IPA, whatever
/// the reading says.
#[test]
fn an_entry_with_an_ipa_is_detected_as_ipa() {
    let mut imported = entry("猫", "ja");
    imported.ipa = Some(String::from("kæt"));
    imported.reading = Some(String::from("ねこ"));

    assert_eq!(detect(&imported), Convention::Ipa);
}

