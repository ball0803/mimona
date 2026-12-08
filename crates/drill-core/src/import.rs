//! The importer's vocabulary: what a foreign dictionary says, and what the platform says.
//!
//! WHY THIS LIVES IN THE CORE: an importer is a mapping, and a mapping is pure — it reads an entry
//! and returns an entry. The core has no filesystem, so the file is read by the host and handed
//! over as bytes, and everything that decides what those bytes *mean* lives here. That is what
//! makes an importer testable without a disk and shareable with the browser preview.
//!
//! AN IMPORTED DICTIONARY DOES NOT DICTATE THE INTERNAL DATA MODEL: the importer maps into the
//! platform's own representation and no further ([[lat.md/architecture/platform-target]] → *The
//! importer adapter*). Everything the platform understands is named here — the entry, the
//! convention, the canonical entry, the resolution — and a new dictionary format is a new
//! implementation of [`DictionaryImporter`], never a new shape.
//!
//! THE PHONE ID IS NOT THE IPA: two dictionaries transcribe the same sound differently, so the
//! identity of a phone is a stable key that the language's inventory owns, and the IPA is one
//! rendering of it ([[lat.md/product/decisions]] → *D13*).

use std::collections::BTreeMap;

/// How a dictionary writes its pronunciations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Convention {
    /// the entry carries an IPA transcription directly
    Ipa,
    /// the entry carries a written reading in the language's own script
    Reading,
    /// the entry carries a language-specific reading that needs converting
    LanguageSpecific,
}

/// One entry, as the foreign dictionary writes it.
///
/// This is the parsed foreign shape. It is deliberately loose: it is what a dictionary may carry,
/// not what the platform requires.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportedEntry {
    /// the word as written
    pub word: String,
    /// the language the word is in
    pub language: String,
    /// the accent, when the dictionary names one
    pub accent: Option<String>,
    /// the IPA, when the dictionary gives one
    pub ipa: Option<String>,
    /// the written reading, when the dictionary gives one instead
    pub reading: Option<String>,
    /// the syllable breakdown, when the dictionary gives one
    pub syllables: Option<String>,
}

impl ImportedEntry {
    /// A new entry, with nothing optional filled in.
    pub fn new(word: impl Into<String>, language: impl Into<String>) -> Self {
        Self {
            word: word.into(),
            language: language.into(),
            accent: None,
            ipa: None,
            reading: None,
            syllables: None,
        }
    }
}

/// One phone of a canonical pronunciation entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonicalPhone {
    /// the language's stable key for this phone — never an IPA string
    pub phone_id: String,
    /// the IPA representation of it
    pub ipa: String,
}

/// The platform's own pronunciation entry.
///
/// This is what the dictionary ends up as: a word, its language, its accent, its ordered phones
/// and its syllables. The phones carry **both** the stable id and the IPA, so the entry is
/// readable without the inventory and the identity survives a change of transcription.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonicalEntry {
    /// the word as written
    pub word: String,
    /// the language the word is in
    pub language: String,
    /// the accent, when the entry is accent-specific
    pub accent: Option<String>,
    /// the reading, as IPA
    pub ipa: String,
    /// the ordered phones
    pub phones: Vec<CanonicalPhone>,
    /// the syllable breakdown, when there is one
    pub syllables: Option<String>,
}

/// What came of resolving an imported entry.
///
/// A mapping that is not one-to-one is not silently decided. It is surfaced, and the learner
/// confirms it ([[lat.md/product/vision]] → *Dictionary import*).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Resolution {
    /// one entry, mapped
    Resolved(Box<CanonicalEntry>),
    /// the mapping is not one-to-one — the alternatives are named, for the learner to confirm
    Ambiguous {
        /// the word the alternatives are for
        word: String,
        /// the readings it may be read as
        alternatives: Vec<CanonicalEntry>,
    },
    /// the entry cannot be mapped at all
    Unresolved {
        /// the word that could not be mapped
        word: String,
        /// why it could not be mapped, in words
        reason: String,
    },
}

/// One phone of a language's inventory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InventoryPhone {
    /// the language's stable key for this phone
    pub phone_id: String,
    /// the IPA representation of it
    pub ipa: String,
    /// the phone's manner, when the language's inventory names one
    pub kind: Option<String>,
}

/// A language's phones: the stable key, the IPA that shows it, and the mapping back.
///
/// The inventory is where the distinction between two transcriptions of one sound lives. A lookup
/// that finds one phone resolves; one that finds several is ambiguous; one that finds none is
/// unresolved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Inventory {
    /// `(language, phone_id)` → the phone
    pub phones: BTreeMap<(String, String), InventoryPhone>,
    /// `(language, ipa)` → the phone ids that IPA may name
    pub by_ipa: BTreeMap<(String, String), Vec<String>>,
}

impl Inventory {
    /// An empty inventory.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add one phone to the inventory.
    pub fn add(&mut self, language: &str, phone: InventoryPhone) {
        self.phones
            .insert((language.to_string(), phone.phone_id.clone()), phone.clone());
        self.by_ipa
            .entry((language.to_string(), phone.ipa.clone()))
            .or_default()
            .push(phone.phone_id);
    }

    /// The phone ids an IPA may name in a language.
    ///
    /// **Several means ambiguous**, and the caller must say so rather than pick one.
    pub fn resolve_ipa(&self, language: &str, ipa: &str) -> Vec<&str> {
        self.by_ipa
            .get(&(language.to_string(), ipa.to_string()))
            .map(|ids| ids.iter().map(String::as_str).collect())
            .unwrap_or_default()
    }

    /// The phone an id names, in a language.
    pub fn phone(&self, language: &str, phone_id: &str) -> Option<&InventoryPhone> {
        self.phones
            .get(&(language.to_string(), phone_id.to_string()))
    }
}

/// A dictionary importer: turns a foreign entry into the platform's own entry.
pub trait DictionaryImporter {
    /// the importer's id — recorded in `imports.importer_id`
    fn id(&self) -> &str;

    /// the file shapes it accepts
    fn formats(&self) -> &[&str];

    /// the convention this entry is written in
    fn detect(&self, entry: &ImportedEntry) -> Convention;

    /// the foreign entry, normalised
    fn parse(&self, raw: &serde_json::Value) -> Result<ImportedEntry, String>;

    /// the canonical entry, when the mapping is one-to-one
    fn resolve(&self, entry: &ImportedEntry, inventory: &Inventory) -> Resolution;
}

/// The importer for Yomitan-shaped JSON dictionaries.
pub mod yomitan;

/// The importer for header-driven CSV dictionaries.
pub mod csv;

/// The reading paths the two adapters share.
///
/// THE PATHS ARE THE MODULE'S OWN AND NOT AN ADAPTER'S: the two formats are parsers, and what
/// happens to a reading after it is parsed is the same for both, so the paths belong beside the
/// adapters and not inside one of them
/// ([[lat.md/architecture/platform-target]] → *The importer adapter*).
pub(crate) mod reading;

/// The phone rule the reading paths resolve against.
///
/// THE PHONES ARE SEPARATE: the inventory's lookup is its own rule, and it is the rule the phone
/// identity rests on ([[lat.md/product/decisions]] → *D13*).
pub(crate) mod phones;
