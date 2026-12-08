//! The header-driven CSV importer.
//!
//! WHY A HEADER: a CSV dictionary has no shape of its own — the first row says what the columns
//! hold, and the importer maps them ([[lat.md/product/vision]] → *Dictionary import*).
//!
//! WHAT IT READS: `word`, `ipa` or `phonetic`, `reading`, `accent`, `language`, `syllables`. A
//! header without the `word` column is an error that names the column.
//!
//! THE DICTIONARY DOES NOT DECIDE THE MODEL: whatever the columns say, the importer maps them
//! into the platform's own entry ([[lat.md/architecture/platform-target]] → *The importer
//! adapter*).

use crate::import::reading;
use crate::import::{Convention, DictionaryImporter, ImportedEntry, Inventory, Resolution};

mod reader;

/// The column that names the word.
const WORD: &str = "word";
/// The column that holds the IPA.
const IPA: &str = "ipa";
/// The column that holds the IPA, under its other name.
const PHONETIC: &str = "phonetic";
/// The column that holds the written reading.
const READING: &str = "reading";
/// The column that holds the accent.
const ACCENT: &str = "accent";
/// The column that holds the language.
const LANGUAGE: &str = "language";
/// The column that holds the syllable breakdown.
const SYLLABLES: &str = "syllables";

/// The rows of a CSV dictionary, as the objects the importer parses.
///
/// THE HEADER IS CHECKED FIRST: a dictionary without a `word` column cannot be imported, and the
/// error says which column is missing.
pub fn read_document(text: &str) -> Result<Vec<serde_json::Value>, String> {
    let table = reader::read(text)?;
    if !table.has_column(WORD) {
        return Err(format!("the CSV header has no {WORD} column"));
    }
    Ok(table.into_rows())
}

/// The importer for header-driven CSV dictionaries.
///
/// THE LANGUAGE IS THE IMPORTER'S, UNLESS THE COLUMN SAYS OTHERWISE: a column named `language`
/// names the language of its own row.
#[derive(Clone, Debug)]
pub struct CsvImporter {
    /// the language the entries are imported into
    language: String,
    /// the accent the entries are imported for, when there is one
    accent: Option<String>,
}

impl CsvImporter {
    /// An importer for a language.
    pub fn new(language: impl Into<String>) -> Self {
        Self {
            language: language.into(),
            accent: None,
        }
    }

    /// An importer for a language and an accent.
    pub fn with_accent(language: impl Into<String>, accent: Option<String>) -> Self {
        Self {
            language: language.into(),
            accent,
        }
    }
}

impl DictionaryImporter for CsvImporter {
    /// the importer's id — recorded in `imports.importer_id`
    fn id(&self) -> &str {
        "csv"
    }

    /// the file shapes it accepts
    fn formats(&self) -> &[&str] {
        &["csv"]
    }

    /// the convention this entry is written in
    fn detect(&self, entry: &ImportedEntry) -> Convention {
        reading::detect(entry)
    }

    /// the foreign entry, normalised
    ///
    /// THE COLUMNS ARE READ BY NAME: a header is written by hand, so the lookup ignores the case
    /// and the spaces around a column's name.
    fn parse(&self, raw: &serde_json::Value) -> Result<ImportedEntry, String> {
        let columns = raw
            .as_object()
            .ok_or_else(|| String::from("a CSV row must be an object of columns"))?;
        let word = match column(columns, WORD)? {
            Some(word) => word,
            None if has_column(columns, WORD) => {
                return Err(String::from("the row names no word"));
            }
            None => return Err(format!("the CSV has no {WORD} column")),
        };
        let ipa = match column(columns, IPA)? {
            Some(ipa) => Some(ipa),
            None => column(columns, PHONETIC)?,
        };
        let accent = match column(columns, ACCENT)? {
            Some(accent) => Some(accent),
            None => self.accent.clone(),
        };
        let language = match column(columns, LANGUAGE)? {
            Some(language) => language,
            None => self.language.clone(),
        };

        let mut entry = ImportedEntry::new(word, language);
        entry.accent = accent;
        entry.ipa = ipa;
        entry.reading = column(columns, READING)?;
        entry.syllables = column(columns, SYLLABLES)?;
        Ok(entry)
    }

    /// the canonical entry, when the mapping is one-to-one
    fn resolve(&self, entry: &ImportedEntry, inventory: &Inventory) -> Resolution {
        reading::resolve(entry, inventory)
    }
}

/// A column of the row, under the name the header gave it.
///
/// AN EMPTY COLUMN IS NO COLUMN: a row that leaves a cell blank says nothing about it.
fn column(
    columns: &serde_json::Map<String, serde_json::Value>,
    name: &str,
) -> Result<Option<String>, String> {
    for (key, value) in columns {
        if !key.trim().eq_ignore_ascii_case(name) {
            continue;
        }
        return match value {
            serde_json::Value::String(text) => {
                let text = text.trim();
                Ok(Some(text.to_string()).filter(|text| !text.is_empty()))
            }
            serde_json::Value::Null => Ok(None),
            _ => Err(format!("the {name} column is not a text")),
        };
    }
    Ok(None)
}

/// Whether the row has the column at all, whatever it holds.
fn has_column(columns: &serde_json::Map<String, serde_json::Value>, name: &str) -> bool {
    columns
        .keys()
        .any(|key| key.trim().eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests;
