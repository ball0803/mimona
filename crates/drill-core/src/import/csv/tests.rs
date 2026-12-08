//! The CSV importer's own tests: the header it needs, the columns it reads, and the rows it
//! refuses.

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

/// The entry a row of the text holds.
fn parse(text: &str) -> Result<ImportedEntry, String> {
    let importer = CsvImporter::new("en-US");
    let rows = read_document(text)?;
    let row = rows.first().ok_or("the CSV holds no row")?;
    importer.parse(row)
}

/// Given a row with a word and an IPA, when it is parsed, then the entry is the row's own.
#[test]
fn a_row_with_a_word_and_an_ipa_is_parsed() {
    let entry = parse("word,ipa\ncat,kæt\n").expect("the row is parsed");

    assert_eq!(entry.word, "cat", "the word is the word column");
    assert_eq!(entry.ipa.as_deref(), Some("kæt"), "the IPA is the ipa column");
    assert_eq!(entry.language, "en-US", "the language is the importer's");
}

/// Given a header without a word column, when the document is read, then it is an error that names
/// the column.
///
/// The importer cannot do without a word, and the error says which column is missing.
#[test]
fn a_header_without_a_word_column_is_an_error_that_names_the_column() {
    let error = read_document("ipa,reading\nkæt,kæt\n").expect_err("the header has no word column");

    assert!(error.contains("word"), "the error says so: {error}");
}

/// Given a row with the wrong number of fields, when the document is read, then it is an error
/// that says which row it was.
#[test]
fn a_row_with_the_wrong_number_of_fields_is_an_error() {
    let error = read_document("word,ipa\ncat\n").expect_err("the row is short");

    assert!(error.contains("row 2"), "the error says so: {error}");
}

/// Given a quoted field, when the document is read, then the field is the text it holds.
#[test]
fn a_quoted_field_may_hold_a_comma() {
    let entry = parse("word,ipa\n\"cat, the animal\",kæt\n").expect("the row is parsed");

    assert_eq!(entry.word, "cat, the animal", "the word is the quoted field");
}

/// Given a quoted field with a doubled quote, when the document is read, then the quote is one.
#[test]
fn a_doubled_quote_is_one_quote() {
    let entry = parse("word,ipa\n\"the \"\"cat\"\"\",kæt\n").expect("the row is parsed");

    assert_eq!(entry.word, "the \"cat\"", "the quote is one quote");
}

/// Given a phonetic column and no ipa column, when the row is parsed, then the phonetic is the
/// IPA.
#[test]
fn the_phonetic_column_is_the_ipa_when_there_is_no_ipa_column() {
    let entry = parse("word,phonetic\ncat,kæt\n").expect("the row is parsed");

    assert_eq!(entry.ipa.as_deref(), Some("kæt"), "the phonetic is the IPA");
}

/// Given a language column, when the row is parsed, then the column names the language.
#[test]
fn the_language_column_names_the_language() {
    let entry = parse("word,ipa,language\ncat,kæt,en-GB\n").expect("the row is parsed");

    assert_eq!(entry.language, "en-GB", "the column names the language");
}

/// Given an accent column, when the row is parsed, then the accent is the column's.
#[test]
fn the_accent_column_is_read() {
    let entry = parse("word,ipa,accent\ncat,kæt,RP\n").expect("the row is parsed");

    assert_eq!(entry.accent.as_deref(), Some("RP"), "the accent is the column's");
}

/// Given a syllables column, when the row is parsed, then the syllables are the column's.
#[test]
fn the_syllables_column_is_read() {
    let entry = parse("word,ipa,syllables\ncat,kæt,1\n").expect("the row is parsed");

    assert_eq!(entry.syllables.as_deref(), Some("1"), "the syllables are the column's");
}

/// Given a row with no word in it, when the row is parsed, then it is an error that says so.
#[test]
fn a_row_with_no_word_in_it_is_an_error() {
    let error = parse("word,ipa\n,kæt\n").expect_err("the row names no word");

    assert!(error.contains("word"), "the error says so: {error}");
}

/// Given an empty file, when the document is read, then it is an error.
#[test]
fn an_empty_file_is_an_error() {
    let error = read_document("").expect_err("the file holds no header");

    assert!(error.contains("header"), "the error says so: {error}");
}

/// Given a header whose names are written in another case, when the row is parsed, then the
/// columns are read anyway.
#[test]
fn the_column_names_are_read_in_any_case() {
    let entry = parse("Word,IPA\ncat,kæt\n").expect("the row is parsed");

    assert_eq!(entry.word, "cat", "the word is the word column");
    assert_eq!(entry.ipa.as_deref(), Some("kæt"), "the IPA is the ipa column");
}

/// Given an importer, when it is asked what it is, then it names its id and its formats.
#[test]
fn the_importer_names_its_id_and_its_formats() {
    let importer = CsvImporter::new("en-US");

    assert_eq!(importer.id(), "csv", "the id is recorded in the import");
    assert!(
        importer.formats().contains(&"csv"),
        "it reads a CSV dictionary: {:?}",
        importer.formats()
    );
}

/// Given a parsed row, when the importer resolves it, then the entry is the platform's own.
#[test]
fn the_importer_resolves_the_row_against_the_inventory() {
    let importer = CsvImporter::new("en-US");
    let rows = read_document("word,ipa\ncat,kæt\n").expect("the document is read");
    let entry = importer.parse(&rows[0]).expect("the row is parsed");

    let resolution = importer.resolve(&entry, &inventory());

    match resolution {
        Resolution::Resolved(canonical) => {
            let canonical = *canonical;
            assert_eq!(canonical.ipa, "kæt", "the reading is used as it stands");
            assert_eq!(canonical.phones.len(), 3, "three phones");
        }
        other => panic!("the entry is resolved: {other:?}"),
    }
}

/// Given a row with a reading that is a script, when the row is parsed, then it is a reading and
/// not an IPA.
#[test]
fn a_script_reading_is_a_reading_and_not_an_ipa() {
    let importer = CsvImporter::new("ja");
    let rows = read_document("word,reading\n猫,ねこ\n").expect("the document is read");
    let entry = importer.parse(&rows[0]).expect("the row is parsed");

    assert_eq!(entry.ipa, None, "a script reading is not an IPA");
    assert_eq!(importer.detect(&entry), Convention::Reading, "it is a reading");
}
