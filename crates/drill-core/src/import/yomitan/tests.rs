//! The Yomitan importer's own tests: the fields it reads, and the entries it refuses.

use serde_json::json;

use super::*;
use crate::import::{Convention, Inventory, InventoryPhone, Resolution};

/// The inventory the tests resolve against.
fn inventory() -> Inventory {
    let mut inventory = Inventory::new();
    for symbol in ["k", "æ", "t"] {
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

/// Given a term entry with a reading, when it is parsed, then the word and the reading are the
/// entry's own.
///
/// The reading is the reading, and the IPA is taken from it when the reading is IPA itself.
#[test]
fn a_term_entry_with_a_reading_is_parsed() {
    let importer = YomitanImporter::new("en-US");

    let entry = importer
        .parse(&json!({"term": "cat", "reading": "kæt"}))
        .expect("the entry is parsed");

    assert_eq!(entry.word, "cat", "the word is the term");
    assert_eq!(entry.language, "en-US", "the language is the one imported into");
    assert_eq!(entry.ipa.as_deref(), Some("kæt"), "the reading is IPA here");
    assert_eq!(entry.reading.as_deref(), Some("kæt"), "the reading is kept");
}

/// Given a term entry with a phonetic, when it is parsed, then the phonetic is the IPA.
///
/// The dictionary keeps the IPA apart from the reading when it can, and the IPA is what the
/// platform reads.
#[test]
fn a_phonetic_is_preferred_over_the_reading() {
    let importer = YomitanImporter::new("en-US");

    let entry = importer
        .parse(&json!({"term": "cat", "reading": "cat", "phonetic": "ˈkæt"}))
        .expect("the entry is parsed");

    assert_eq!(entry.ipa.as_deref(), Some("ˈkæt"), "the phonetic is the IPA");
    assert_eq!(entry.reading.as_deref(), Some("cat"), "the reading is kept");
}

/// Given a term entry whose reading is a script, when it is parsed, then the reading is a reading
/// and not an IPA.
///
/// A script reading needs a conversion the platform may not have.
#[test]
fn a_script_reading_is_a_reading_and_not_an_ipa() {
    let importer = YomitanImporter::new("ja");

    let entry = importer
        .parse(&json!({"term": "猫", "reading": "ねこ"}))
        .expect("the entry is parsed");

    assert_eq!(entry.reading.as_deref(), Some("ねこ"), "the reading is kept");
    assert_eq!(entry.ipa, None, "a script reading is not an IPA");
    assert_eq!(importer.detect(&entry), Convention::Reading, "it is a reading");
}

/// Given a term entry with no word, when it is parsed, then it is an error that says so.
#[test]
fn an_entry_without_a_word_is_an_error() {
    let importer = YomitanImporter::new("en-US");

    let error = importer
        .parse(&json!({"reading": "kæt"}))
        .expect_err("the entry has no word");

    assert!(error.contains("word"), "the error says so: {error}");
}

/// Given a term entry that is not an object, when it is parsed, then it is an error.
#[test]
fn an_entry_that_is_not_an_object_is_an_error() {
    let importer = YomitanImporter::new("en-US");

    let error = importer
        .parse(&json!("cat"))
        .expect_err("the entry is not an object");

    assert!(error.contains("object"), "the error says so: {error}");
}

/// Given a term entry whose reading is not text, when it is parsed, then it is an error that names
/// the field.
#[test]
fn a_reading_that_is_not_text_is_an_error_that_names_the_field() {
    let importer = YomitanImporter::new("en-US");

    let error = importer
        .parse(&json!({"term": "cat", "reading": 42}))
        .expect_err("the reading is not text");

    assert!(error.contains("reading"), "the error says so: {error}");
}

/// Given a term entry with an expression, when it is parsed, then the expression is the word.
#[test]
fn an_expression_names_the_word() {
    let importer = YomitanImporter::new("ja");

    let entry = importer
        .parse(&json!({"expression": "猫", "reading": "ねこ"}))
        .expect("the entry is parsed");

    assert_eq!(entry.word, "猫", "the word is the expression");
}

/// Given a term entry with a frequency and tags, when it is parsed, then they are ignored.
///
/// They are the dictionary's own bookkeeping, not a pronunciation.
#[test]
fn the_freq_and_the_tags_are_ignored() {
    let importer = YomitanImporter::new("en-US");

    let entry = importer
        .parse(&json!({"term": "cat", "reading": "kæt", "freq": 12, "tags": ["noun"]}))
        .expect("the entry is parsed");

    assert_eq!(entry.word, "cat", "the word is the term");
    assert_eq!(entry.ipa.as_deref(), Some("kæt"), "the reading is IPA here");
}

/// Given an importer, when it is asked what it is, then it names its id and its formats.
#[test]
fn the_importer_names_its_id_and_its_formats() {
    let importer = YomitanImporter::new("en-US");

    assert_eq!(importer.id(), "yomitan", "the id is recorded in the import");
    assert!(
        importer.formats().contains(&"json"),
        "it reads a JSON dictionary: {:?}",
        importer.formats()
    );
}

/// Given a parsed entry, when the importer resolves it, then the entry is the platform's own.
#[test]
fn the_importer_resolves_the_entry_against_the_inventory() {
    let importer = YomitanImporter::new("en-US");
    let entry = importer
        .parse(&json!({"term": "cat", "reading": "kæt"}))
        .expect("the entry is parsed");

    let resolution = importer.resolve(&entry, &inventory());

    match resolution {
        Resolution::Resolved(canonical) => {
            let canonical = *canonical;
            assert_eq!(canonical.ipa, "kæt", "the reading is used as it stands");
            assert_eq!(canonical.phones.len(), 3, "three phones");
            assert_eq!(canonical.phones[0].phone_id, "en-US.test.k", "the first key");
        }
        other => panic!("the entry is resolved: {other:?}"),
    }
}
