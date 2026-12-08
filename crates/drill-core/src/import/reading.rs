//! The reading paths: the four ways a reading becomes a pronunciation.
//!
//! WHY THE PATHS ARE SHARED: every adapter reads a foreign entry and hands it over; what happens
//! next is the same whatever the file looked like. So the paths live here, and the adapters are
//! only the parsers that get an entry into the shape the paths read.
//!
//! THE RULE THE PATHS PROTECT: a reading is never guessed. A reading the platform cannot name
//! exactly is either unresolved — with the reason naming the symbol — or ambiguous, with the
//! alternatives named for the learner to confirm
//! ([[lat.md/product/vision]] → *Dictionary import*).
//!
//! THE PHONE ID IS NOT THE IPA: the reading's symbols are looked up in the inventory, and a
//! symbol that names several phones is ambiguous rather than resolved
//! ([[lat.md/product/decisions]] → *D13*).

use chimera::phonetics::inventory;
use chimera::phonetics::ipa;

use crate::import::phones;
use crate::import::{Convention, ImportedEntry, Inventory, Resolution};

/// Whether the language's pack can turn a reading into a pronunciation.
///
/// THE v1 CONVERTER IS THE ENGLISH PACK'S: the CMUdict path, which is the engine's own
/// grapheme-to-phoneme reader ([[lat.md/architecture/platform-target]] → *The importer adapter*).
pub(crate) fn has_converter(language: &str) -> bool {
    let lower = language.trim().to_ascii_lowercase();
    lower == "en" || lower.starts_with("en-") || lower.starts_with("en_")
}

/// The convention an entry is written in.
pub(crate) fn detect(entry: &ImportedEntry) -> Convention {
    if entry.ipa.as_ref().is_some_and(|ipa| !ipa.trim().is_empty()) {
        return Convention::Ipa;
    }
    let reading = entry
        .reading
        .as_ref()
        .map(|reading| reading.trim())
        .filter(|reading| !reading.is_empty());
    match reading {
        Some(reading) if looks_like_ipa(reading, &entry.word) => Convention::Ipa,
        Some(_) if has_converter(&entry.language) => Convention::LanguageSpecific,
        Some(_) => Convention::Reading,
        None if has_converter(&entry.language) => Convention::LanguageSpecific,
        None => Convention::Reading,
    }
}

/// Whether a reading is an IPA transcription rather than a spelling.
///
/// THE ENGINE DECIDES: a reading is IPA when the engine's own IPA front end knows every symbol in
/// it. A script reading — kana, Cyrillic, Han — holds symbols the engine does not know, and a
/// spelling is the word's own letters.
pub(crate) fn looks_like_ipa(reading: &str, word: &str) -> bool {
    let reading = reading.trim();
    if reading.is_empty() || reading.eq_ignore_ascii_case(word.trim()) {
        return false;
    }
    let gaps = gaps_of(reading);
    gaps.unknown.is_empty() && gaps.no_sound.is_empty()
}

/// The canonical entry, or why there is not one.
pub(crate) fn resolve(entry: &ImportedEntry, inventory: &Inventory) -> Resolution {
    match detect(entry) {
        Convention::Ipa => resolve_ipa(entry, inventory),
        Convention::Reading => Resolution::Unresolved {
            word: entry.word.clone(),
            reason: no_converter_reason(&entry.language),
        },
        Convention::LanguageSpecific => resolve_with_the_pack(entry, inventory),
    }
}

/// The reading the entry carries, resolved against the inventory.
///
/// THE READING IS USED AS IT STANDS: the words are the dictionary's, and the phones are the
/// inventory's keys for the symbols the reading gives.
fn resolve_ipa(entry: &ImportedEntry, inventory: &Inventory) -> Resolution {
    let Some(ipa) = ipa_of(entry) else {
        return Resolution::Unresolved {
            word: entry.word.clone(),
            reason: String::from("the entry carries no reading"),
        };
    };
    let phones = match split_into_phones(&ipa) {
        Ok(phones) => phones,
        Err(reason) => {
            return Resolution::Unresolved {
                word: entry.word.clone(),
                reason,
            };
        }
    };
    phones::assemble(entry, &ipa, &phones, inventory)
}

/// The reading the pack's own converter produces.
///
/// THE CONVERTER IS THE ENGINE'S: the word is read by the CMUdict front end the planner itself
/// reads with, and no grapheme-to-phoneme rule is written here
/// ([[lat.md/architecture/platform-target]] → *The importer adapter*).
fn resolve_with_the_pack(entry: &ImportedEntry, inventory: &Inventory) -> Resolution {
    let dictionary = match crate::dictionary::installed() {
        Ok(dictionary) => dictionary,
        Err(reason) => {
            return Resolution::Unresolved {
                word: entry.word.clone(),
                reason: format!(
                    "the CMU dictionary is not installed, so the word cannot be read: {reason}. Install the dictionary, or correct the reading by hand"
                ),
            };
        }
    };
    let ipa = match engine_reading(dictionary, &entry.word) {
        Ok(ipa) => ipa,
        Err(reason) => {
            return Resolution::Unresolved {
                word: entry.word.clone(),
                reason,
            };
        }
    };
    let phones = match split_into_phones(&ipa) {
        Ok(phones) => phones,
        Err(reason) => {
            return Resolution::Unresolved {
                word: entry.word.clone(),
                reason,
            };
        }
    };
    phones::assemble(entry, &ipa, &phones, inventory)
}

/// The engine's own reading for the word.
///
/// THE READING IS THE FRONT END'S OWN: the engine's CMUdict reader gives the phonemes the
/// planner plans from, and the reading is those phonemes written with the symbols the inventory
/// names. The planner expands a diphthong into the two halves it is spoken in, and those halves
/// are a synthesis detail — the inventory holds the language's phonemes — so the reading is
/// written with the phonemes, and every one of them is a phone the inventory owns.
///
/// THE STRESS IS THE FRONT END'S TOO: the primary stress is marked where the front end put it,
/// which is the convention the engine's own reading uses.
fn engine_reading(dictionary: &crate::dictionary::Dictionary, word: &str) -> Result<String, String> {
    let phrases = dictionary.g2p().to_phrases(word);
    if phrases.is_empty() {
        return Err(format!("the engine found no pronunciation for {word:?}"));
    }
    let mut reading = String::new();
    for phrase in &phrases {
        for segment in &phrase.segments {
            if segment.ipa == "_" {
                continue;
            }
            if segment.stress == Some(1) {
                reading.push('ˈ');
            }
            reading.push_str(&segment.ipa);
            if segment.word_end == Some(true) {
                reading.push(' ');
            }
        }
    }
    let reading = reading.trim().to_string();
    if reading.is_empty() {
        return Err(format!("the engine found no sounds for {word:?}"));
    }
    Ok(reading)
}

/// The reading the entry carries, as IPA.
fn ipa_of(entry: &ImportedEntry) -> Option<String> {
    entry
        .ipa
        .as_ref()
        .map(|ipa| ipa.trim().to_string())
        .filter(|ipa| !ipa.is_empty())
        .or_else(|| {
            entry
                .reading
                .as_ref()
                .map(|reading| reading.trim().to_string())
                .filter(|reading| !reading.is_empty())
        })
}

/// The reading's phones, as the engine's own IPA front end reads them.
///
/// THE ENGINE SPLITS THE READING: the corpus writes a word's phones the same way, so the phones
/// the importer names are the phones the corpus stores.
fn split_into_phones(ipa: &str) -> Result<Vec<String>, String> {
    let gaps = gaps_of(ipa);
    if !gaps.unknown.is_empty() {
        return Err(format!(
            "the reading {ipa:?} holds symbols the engine does not know: {}",
            gaps.unknown.join(", ")
        ));
    }
    if !gaps.no_sound.is_empty() {
        return Err(format!(
            "the reading {ipa:?} holds symbols the engine has no sound for: {}",
            gaps.no_sound.join(", ")
        ));
    }
    let phones: Vec<String> = ipa::tokenize_ipa(ipa)
        .iter()
        .map(|segment| segment.ipa.clone())
        .collect();
    if phones.is_empty() {
        return Err(format!("the reading {ipa:?} has no sounds in it"));
    }
    Ok(phones)
}

/// What the engine will not say in the reading.
fn gaps_of(ipa: &str) -> ipa::SkippedIpa {
    inventory::init();
    ipa::init();
    ipa::skipped_ipa(ipa)
}

/// Why a reading cannot be converted, and the two ways out.
///
/// THE TWO WAYS OUT ARE NAMED: an external phonemizer, or the learner's own correction — because
/// a reading that was guessed is a reading the learner never chose
/// ([[lat.md/product/vision]] → *Dictionary import*).
fn no_converter_reason(language: &str) -> String {
    format!(
        "the {language} pack has no converter for a written reading: use an external phonemizer, or correct the reading by hand"
    )
}

#[cfg(test)]
#[path = "reading/tests.rs"]
mod tests;
