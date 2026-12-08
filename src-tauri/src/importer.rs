//! The host side of the import: the file, the adapter, and the corpus.
//!
//! WHY THE FILE IS READ HERE: the core has no filesystem — an importer is a mapping, and a
//! mapping is pure ([[lat.md/architecture/platform-target]] → *The importer adapter*). So this
//! module reads the file, hands it to the adapter, and writes what comes back into the corpus.
//!
//! WHAT THE REPORT SAYS: an entry that could not be mapped is neither dropped nor guessed. It is
//! reported, with the reason — the symbol that is missing, or the readings the learner may
//! confirm — and it is not written into the corpus
//! ([[lat.md/product/vision]] → *Dictionary import*).
//!
//! THE IMPORT IS RECORDED: the corpus keeps what an import added, so the learner can undo it
//! ([[lat.md/architecture/platform-target]] → *Layer 5*).

// @lat: [[lat.md/architecture/platform-target]]

use drill_core::import::csv::CsvImporter;
use drill_core::import::yomitan::YomitanImporter;
use drill_core::import::{CanonicalEntry, DictionaryImporter, ImportedEntry, Inventory, Resolution};
use serde::{Deserialize, Serialize};

mod inventory;

use crate::dictionary::DictionaryEntry;
use crate::dictionary_choices::{ChoiceDraft, ChoicePhone, ChoiceReading};
use crate::importer::inventory::{has_phones, inventory_for, is_english};
use crate::store::Store;

/// What the app hands the store to import a dictionary.
#[derive(Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ImportDictionaryInput {
    /// the file the dictionary is in
    pub path: String,
    /// the format the file is in: `yomitan` or `csv`
    pub format: String,
    /// the language the words are in
    pub language: String,
    /// the accent the words are read in, when the file names one
    #[serde(default)]
    pub accent: Option<String>,
}

/// What an import did.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    /// the import's id — the learner can undo it by this
    pub import_id: String,
    /// the importer that ran
    pub importer_id: String,
    /// the file that was read
    pub source: String,
    /// how many words were written
    pub imported: u32,
    /// the words whose reading the learner has to confirm
    pub ambiguous: Vec<AmbiguousEntry>,
    /// the words that could not be read, and why
    pub unresolved: Vec<UnresolvedEntry>,
}

/// A word whose reading is not one-to-one.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct AmbiguousEntry {
    /// the word
    pub word: String,
    /// the readings it may be read as
    pub alternatives: Vec<ChoiceReading>,
}

/// A word that could not be read.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct UnresolvedEntry {
    /// the word, when the entry named one
    pub word: Option<String>,
    /// why it could not be read, in words
    pub reason: String,
}

/// The importers the app can import with.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct ImporterSummary {
    /// the importer's id
    pub id: String,
    /// the file shapes it accepts
    pub formats: Vec<String>,
}

/// The importers the app can import with.
#[tauri::command]
pub fn dictionary_importers() -> Vec<ImporterSummary> {
    vec![
        summary("yomitan", &["json", "yomitan"]),
        summary("csv", &["csv"]),
    ]
}

/// Import a dictionary into the corpus.
#[tauri::command]
pub fn import_dictionary(
    store: tauri::State<'_, Store>,
    input: ImportDictionaryInput,
) -> Result<ImportReport, String> {
    run_import(&store, &input)
}

/// The summary of one importer.
fn summary(id: &str, formats: &[&str]) -> ImporterSummary {
    ImporterSummary {
        id: id.to_string(),
        formats: formats.iter().map(|format| format.to_string()).collect(),
    }
}

/// The import itself, without the Tauri wrapper.
///
/// THE ORDER IS THE CONTRACT: the file is read, the adapter is made, the entries are parsed and
/// resolved, and only what resolved is written. The import is opened before the first word and
/// closed after the last, so the corpus knows what it added even when some entries did not.
fn run_import(store: &Store, input: &ImportDictionaryInput) -> Result<ImportReport, String> {
    let path = input.path.trim();
    if path.is_empty() {
        return Err(String::from("the import names no file"));
    }
    let language = input.language.trim();
    if language.is_empty() {
        return Err(String::from("the import names no language"));
    }
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    let importer = adapter_for(&input.format, language, input.accent.clone())?;
    let raw_entries = read_entries(&input.format, &bytes)?;

    // THE DICTIONARY IS INSTALLED IF IT CAN BE: an import that carries its own IPA needs no
    // converter, and the entries that do need one are unresolved with the reason that says so.
    crate::dictionary().ok();

    let inventory = inventory_for(store, language)?;
    let import_id = store.begin_import(importer.id(), path)?;
    let mut report = ImportReport {
        import_id: import_id.clone(),
        importer_id: importer.id().to_string(),
        source: path.to_string(),
        imported: 0,
        ambiguous: Vec::new(),
        unresolved: Vec::new(),
    };
    for raw in raw_entries {
        let mut entry = match importer.parse(&raw) {
            Ok(entry) => entry,
            Err(reason) => {
                report.unresolved.push(UnresolvedEntry {
                    word: None,
                    reason,
                });
                continue;
            }
        };
        entry.language = language_of(&entry, &inventory, language);
        match importer.resolve(&entry, &inventory) {
            Resolution::Resolved(canonical) => {
                store.save_imported_entry(&entry_of(&canonical), &import_id)?;
                report.imported += 1;
            }
            Resolution::Ambiguous { word, alternatives } => {
                let readings: Vec<ChoiceReading> = alternatives.iter().map(reading_of).collect();
                // THE CHOICE IS KEPT AND NOT ONLY REPORTED: the reading is the learner's to make,
                // so the alternatives wait in the corpus until the learner answers them.
                store.save_import_choice(&ChoiceDraft {
                    import_id: import_id.clone(),
                    word: word.clone(),
                    language: entry.language.clone(),
                    accent: entry.accent.clone(),
                    syllables: entry.syllables.clone(),
                    alternatives: readings.clone(),
                })?;
                report.ambiguous.push(AmbiguousEntry {
                    word,
                    alternatives: readings,
                });
            }
            Resolution::Unresolved { word, reason } => {
                report.unresolved.push(UnresolvedEntry {
                    word: Some(word),
                    reason,
                });
            }
        }
    }
    report.imported = store.end_import(&import_id)?;
    Ok(report)
}

/// The adapter for the format the file is in.
fn adapter_for(
    format: &str,
    language: &str,
    accent: Option<String>,
) -> Result<Box<dyn DictionaryImporter>, String> {
    match format.trim().to_ascii_lowercase().as_str() {
        "yomitan" | "json" => Ok(Box::new(YomitanImporter::with_accent(language, accent))),
        "csv" => Ok(Box::new(CsvImporter::with_accent(language, accent))),
        other => Err(format!("{other:?} is not a format the importer reads")),
    }
}

/// The entries the file holds, in the adapter's own shape.
fn read_entries(format: &str, bytes: &[u8]) -> Result<Vec<serde_json::Value>, String> {
    match format.trim().to_ascii_lowercase().as_str() {
        "yomitan" | "json" => {
            let document: serde_json::Value = serde_json::from_slice(bytes)
                .map_err(|e| format!("the file is not a JSON dictionary: {e}"))?;
            match document {
                serde_json::Value::Array(entries) => Ok(entries),
                _ => Err(String::from(
                    "a Yomitan dictionary is a JSON array of term entries",
                )),
            }
        }
        "csv" => {
            let text = String::from_utf8(bytes.to_vec())
                .map_err(|e| format!("the file is not UTF-8 text: {e}"))?;
            drill_core::import::csv::read_document(&text)
        }
        other => Err(format!("{other:?} is not a format the importer reads")),
    }
}

/// The corpus's own shape, from the platform's own entry.
fn entry_of(canonical: &CanonicalEntry) -> DictionaryEntry {
    DictionaryEntry {
        word: canonical.word.clone(),
        language: canonical.language.clone(),
        accent: canonical.accent.clone(),
        ipa: canonical.ipa.clone(),
        phones: canonical
            .phones
            .iter()
            .map(|phone| (phone.phone_id.clone(), phone.ipa.clone()))
            .collect(),
        syllables: canonical.syllables.clone(),
    }
}

/// One reading the learner may confirm.
fn reading_of(canonical: &CanonicalEntry) -> ChoiceReading {
    ChoiceReading {
        ipa: canonical.ipa.clone(),
        phones: canonical
            .phones
            .iter()
            .map(|phone| ChoicePhone {
                phone_id: phone.phone_id.clone(),
                ipa: phone.ipa.clone(),
            })
            .collect(),
    }
}

/// The language the entry is read in.
///
/// THE PACK'S LANGUAGE WINS FOR THE ENGLISH PACK: a phone's identity is the pack's key, so an
/// entry that names "en" or "en-GB" is read in the pack's language — the only pack that ships.
/// Another language is left alone, because another language's pack is not ours to speak for.
fn language_of(entry: &ImportedEntry, inventory: &Inventory, imported: &str) -> String {
    if has_phones(inventory, &entry.language)
        || !is_english(&entry.language)
        || !has_phones(inventory, imported)
    {
        return entry.language.clone();
    }
    imported.to_string()
}

#[cfg(test)]
mod tests;
