//! The Yomitan-shaped JSON importer.
//!
//! WHY THIS FORMAT: the vision's dictionary import is modelled on Yomitan's — import a
//! dictionary, get entries ([[lat.md/product/vision]] → *Dictionary import*).
//!
//! WHAT IT READS: `term` (or `expression`) is the word, `reading` is the reading, and `phonetic`
//! is the IPA when the dictionary keeps it apart from the reading. `freq` and `tags` are the
//! dictionary's own bookkeeping, not a pronunciation, and are ignored.
//!
//! THE DICTIONARY DOES NOT DECIDE THE MODEL: whatever the entry says, the importer maps it into
//! the platform's own entry ([[lat.md/architecture/platform-target]] → *The importer adapter*).

use crate::import::reading;
use crate::import::{Convention, DictionaryImporter, ImportedEntry, Inventory, Resolution};

/// The importer for Yomitan-shaped dictionaries.
///
/// THE LANGUAGE IS THE IMPORTER'S: a Yomitan dictionary does not name a language per entry, so
/// the importer is made for the language it is importing into.
#[derive(Clone, Debug)]
pub struct YomitanImporter {
    /// the language the entries are imported into
    language: String,
    /// the accent the entries are imported for, when there is one
    accent: Option<String>,
}

impl YomitanImporter {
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

impl DictionaryImporter for YomitanImporter {
    /// the importer's id — recorded in `imports.importer_id`
    fn id(&self) -> &str {
        "yomitan"
    }

    /// the file shapes it accepts
    fn formats(&self) -> &[&str] {
        &["json", "yomitan"]
    }

    /// the convention this entry is written in
    fn detect(&self, entry: &ImportedEntry) -> Convention {
        reading::detect(entry)
    }

    /// the foreign entry, normalised
    ///
    /// THE PHONETIC IS PREFERRED: it is the IPA when the dictionary keeps it apart from the
    /// reading. Otherwise the reading is used, when the reading is IPA itself — a script reading is
    /// a reading, and a reading is something the platform may have to convert.
    fn parse(&self, raw: &serde_json::Value) -> Result<ImportedEntry, String> {
        let object = raw
            .as_object()
            .ok_or_else(|| String::from("a Yomitan entry must be a JSON object"))?;
        let word = text_field(object, &["term", "expression"])?
            .ok_or_else(|| String::from("the entry names no word"))?;
        let reading = text_field(object, &["reading"])?;
        let phonetic = text_field(object, &["phonetic"])?;
        let ipa = phonetic
            .as_ref()
            .filter(|phonetic| reading::looks_like_ipa(phonetic, &word))
            .or_else(|| {
                reading
                    .as_ref()
                    .filter(|reading| reading::looks_like_ipa(reading, &word))
            })
            .cloned();

        let mut entry = ImportedEntry::new(word, self.language.clone());
        entry.accent = self.accent.clone();
        entry.ipa = ipa;
        entry.reading = reading;
        Ok(entry)
    }

    /// the canonical entry, when the mapping is one-to-one
    fn resolve(&self, entry: &ImportedEntry, inventory: &Inventory) -> Resolution {
        reading::resolve(entry, inventory)
    }
}

/// A text field of the entry, under the names it may have.
///
/// A field that is there but is not text is an error that names the field: a reading that is a
/// number is a dictionary that says something the importer cannot read.
fn text_field(
    object: &serde_json::Map<String, serde_json::Value>,
    names: &[&str],
) -> Result<Option<String>, String> {
    for name in names {
        match object.get(*name) {
            None | Some(serde_json::Value::Null) => continue,
            Some(serde_json::Value::String(text)) => {
                let text = text.trim();
                if !text.is_empty() {
                    return Ok(Some(text.to_string()));
                }
            }
            Some(_) => return Err(format!("the entry's {name} is not a text")),
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
