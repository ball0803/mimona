//! The phones of a reading: the inventory's keys for the symbols the reading gives.
//!
//! WHY THE PHONES ARE SEPARATE: the rule they follow is the phone rule — the IPA is not the
//! identity of a phone, and the identity is a key the language's inventory owns
//! ([[lat.md/product/decisions]] → *D13*). One symbol that names one phone resolves, one that
//! names several is ambiguous, and one that names none is unresolved.

use crate::import::{
    CanonicalEntry, CanonicalPhone, ImportedEntry, Inventory, Resolution,
};

/// The most readings one entry may be offered as.
///
/// THE BOUND IS A BOUND AND NOT A TRUNCATION: past it the entry is unresolved and the reason says
/// which symbols are ambiguous, because a silently shortened list of alternatives is a list the
/// learner cannot confirm.
const MAX_READINGS: usize = 64;

/// The platform's own entry for a reading, or why there is not one.
///
/// THE INVENTORY IS THE LOOKUP: the reading's symbols are looked up in the inventory of the
/// entry's own language, because a language may distinguish two phones another language has as
/// one.
pub(crate) fn assemble(
    entry: &ImportedEntry,
    ipa: &str,
    phones: &[String],
    inventory: &Inventory,
) -> Resolution {
    let language = entry.language.as_str();
    let mut candidates: Vec<Vec<String>> = Vec::with_capacity(phones.len());
    for phone in phones {
        let ids: Vec<String> = inventory
            .resolve_ipa(language, phone)
            .into_iter()
            .map(str::to_string)
            .collect();
        if ids.is_empty() {
            return Resolution::Unresolved {
                word: entry.word.clone(),
                reason: format!("the symbol {phone:?} is not in the {language} inventory"),
            };
        }
        candidates.push(ids);
    }
    let readings = match readings_of(&candidates) {
        Some(readings) => readings,
        None => {
            let symbols: Vec<&str> = phones
                .iter()
                .zip(candidates.iter())
                .filter(|(_, ids)| ids.len() > 1)
                .map(|(phone, _)| phone.as_str())
                .collect();
            return Resolution::Unresolved {
                word: entry.word.clone(),
                reason: format!(
                    "the symbols {} name several phones each, and there are more readings than the learner can confirm",
                    symbols.join(", ")
                ),
            };
        }
    };
    let mut entries: Vec<CanonicalEntry> = readings
        .iter()
        .map(|ids| canonical(entry, ipa, phones, ids))
        .collect();
    match entries.len() {
        1 => match entries.pop() {
            Some(entry) => Resolution::Resolved(Box::new(entry)),
            None => Resolution::Unresolved {
                word: entry.word.clone(),
                reason: String::from("the reading produced no entry"),
            },
        },
        _ => Resolution::Ambiguous {
            word: entry.word.clone(),
            alternatives: entries,
        },
    }
}

/// The platform's own entry, for one reading of the word.
fn canonical(
    entry: &ImportedEntry,
    ipa: &str,
    phones: &[String],
    ids: &[String],
) -> CanonicalEntry {
    CanonicalEntry {
        word: entry.word.clone(),
        language: entry.language.clone(),
        accent: entry.accent.clone(),
        ipa: ipa.to_string(),
        phones: phones
            .iter()
            .zip(ids.iter())
            .map(|(phone, id)| CanonicalPhone {
                phone_id: id.clone(),
                ipa: phone.clone(),
            })
            .collect(),
        syllables: entry.syllables.clone(),
    }
}

/// The readings a word may be read as, when a symbol names more than one phone.
///
/// THE PRODUCT IS THE COUNT: a reading is one choice per phone, so the readings are the choices
/// multiplied together.
fn readings_of(candidates: &[Vec<String>]) -> Option<Vec<Vec<String>>> {
    let mut readings: Vec<Vec<String>> = vec![Vec::new()];
    for options in candidates {
        let mut next: Vec<Vec<String>> = Vec::new();
        for reading in &readings {
            for option in options {
                if next.len() >= MAX_READINGS {
                    return None;
                }
                let mut extended = reading.clone();
                extended.push(option.clone());
                next.push(extended);
            }
        }
        readings = next;
    }
    Some(readings)
}
