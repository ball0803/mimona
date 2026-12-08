//! The English phone inventory, and the stable keys the corpus mints from it.
//!
//! THE INVENTORY IS THE ENGINE'S: the engine owns the phonology, so the phones are asked for
//! rather than written out here ([[lat.md/research/chimera-capabilities]]). The engine's own
//! ARPAbet table gives the base phones, and the engine's own English front end gives the
//! allophones it writes into a plan, so the inventory is the engine's truth and not a copy of it.
//!
//! THE KEY IS NOT THE IPA STRING: the phone's identity is a stable key the pack owns — the
//! pack, the manner and the engine's canonical symbol, escaped into one token
//! ([[lat.md/product/decisions]] → *D13*). Two dictionaries that write the same sound
//! differently reach the same key, because the key comes from the engine and not from the
//! dictionary.

use std::collections::BTreeSet;

use chimera::phonetics::english;
use chimera::phonetics::inventory;
use rusqlite::Connection;

/// The language the v1 inventory belongs to.
pub(crate) const LANGUAGE: &str = "en-US";

/// The text the engine is asked to say, so its own allophones are discovered.
///
/// THE WORDS ARE A PROBE, NOT A PHONE LIST: the tap and the dark l are whatever the engine's
/// English rules write into the plan it makes, so the probe follows the engine.
const ALLOPHONE_PROBE: &str = "little water ball milk";

/// One phone of the inventory.
struct InventoryPhone {
    /// the phone's IPA, as the engine writes it
    ipa: String,
    /// the phone's manner, as the engine names it
    kind: &'static str,
    /// the pack's stable key for the phone
    phone_id: String,
}

/// The phones of the English pack, as the engine's own tables know them.
fn english_phones() -> Vec<InventoryPhone> {
    let mut symbols: BTreeSet<String> = BTreeSet::new();
    for segment in english::arpabet_to_segments(&arpabet_candidates()) {
        symbols.insert(segment.ipa);
    }
    for phrase in english::EnglishG2P::new().to_phrases(ALLOPHONE_PROBE) {
        for segment in phrase.segments {
            symbols.insert(segment.ipa);
        }
    }
    symbols
        .into_iter()
        .map(|ipa| {
            let kind = phone_kind(&ipa);
            InventoryPhone {
                phone_id: format!("{LANGUAGE}.{kind}.{}", escape_key(&ipa)),
                ipa,
                kind,
            }
        })
        .collect()
}

/// The candidates the engine is asked about, one blob of ARPAbet tokens.
///
/// THE CANDIDATES ARE THE ALPHABET, NOT A LIST: every uppercase string the engine's own table
/// could hold is asked about, so the table the engine owns is the table the inventory is built
/// from.
fn arpabet_candidates() -> String {
    let mut bases: Vec<String> = Vec::new();
    for first in b'A'..=b'Z' {
        bases.push(char::from(first).to_string());
        for second in b'A'..=b'Z' {
            bases.push(format!("{}{}", char::from(first), char::from(second)));
            for third in b'A'..=b'Z' {
                bases.push(format!(
                    "{}{}{}",
                    char::from(first),
                    char::from(second),
                    char::from(third)
                ));
            }
        }
    }
    let mut tokens: Vec<String> = Vec::new();
    for base in bases {
        tokens.push(base.clone());
        tokens.push(format!("{base}1"));
        tokens.push(format!("{base}2"));
    }
    tokens.join(" ")
}

/// The phone's manner, as the engine's own table names it.
///
/// A symbol the engine has no consonant for is a vowel: the English set is vowels and
/// consonants, and the engine's table holds the consonants.
fn phone_kind(ipa: &str) -> &'static str {
    match inventory::consonants().iter().find(|def| def.ipa == ipa) {
        Some(def) => def.manner.as_str(),
        None => "vowel",
    }
}

/// The escaped form of a symbol: one safe token.
///
/// THE ESCAPING IS PERCENT: every byte that is not a letter or a digit is written as its
/// percent-encoded byte, so the key stays a single ASCII token however odd the symbol is.
fn escape_key(symbol: &str) -> String {
    let mut escaped = String::new();
    for byte in symbol.as_bytes() {
        if byte.is_ascii_alphanumeric() {
            escaped.push(char::from(*byte));
        } else {
            escaped.push_str(&format!("%{byte:02X}"));
        }
    }
    escaped
}

/// Put the inventory in the store, if it is not there already.
pub(crate) fn ensure_inventory(connection: &Connection) -> Result<(), String> {
    let count: i64 = connection
        .query_row("SELECT COUNT(*) FROM phonemes", [], |row| row.get(0))
        .map_err(|e| format!("the phone inventory could not be read: {e}"))?;
    if count > 0 {
        return Ok(());
    }
    let transaction = connection
        .unchecked_transaction()
        .map_err(|e| format!("the phone inventory could not be written: {e}"))?;
    for phone in english_phones() {
        transaction
            .execute(
                "INSERT OR IGNORE INTO phonemes (language, phone_id, ipa, kind)
                 VALUES (?1, ?2, ?3, ?4)",
                rusqlite::params![LANGUAGE, phone.phone_id, phone.ipa, phone.kind],
            )
            .map_err(|e| format!("the phone inventory could not be written: {e}"))?;
    }
    transaction
        .commit()
        .map_err(|e| format!("the phone inventory could not be written: {e}"))?;
    Ok(())
}

/// The stable key of a phone, looked up in the inventory.
///
/// The word's own language is preferred, because a language may distinguish two phones the
/// English pack has as one.
pub(crate) fn phone_id_of(connection: &Connection, language: &str, ipa: &str) -> String {
    connection
        .query_row(
            "SELECT phone_id FROM phonemes
              WHERE ipa = ?1 ORDER BY (language = ?2) DESC LIMIT 1",
            rusqlite::params![ipa, language],
            |row| row.get(0),
        )
        .unwrap_or_default()
}

/// The manner of a phone, looked up in the inventory.
pub(crate) fn phone_kind_of(connection: &Connection, language: &str, ipa: &str) -> Option<String> {
    connection
        .query_row(
            "SELECT kind FROM phonemes
              WHERE ipa = ?1 ORDER BY (language = ?2) DESC LIMIT 1",
            rusqlite::params![ipa, language],
            |row| row.get(0),
        )
        .unwrap_or_default()
}
