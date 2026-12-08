//! The inventory the import resolves against: the pack's phones, and the language they are read
//! in.
//!
//! THE PHONE ID IS NOT THE IPA: the phone's identity is a stable key the pack owns, and the IPA
//! is only how that phone is shown ([[lat.md/product/decisions]] → *D13*). So the import resolves
//! its readings against the pack's own keys, not against the strings a dictionary wrote.
//!
//! THE PACK'S LANGUAGE IS THE PACK'S: an English import resolves against the English pack even
//! when the file says "en" or "en-GB", because the phone's identity is the pack's key and not the
//! language label the file happened to use.

// @lat: [[lat.md/product/decisions]]

use drill_core::import::{Inventory, InventoryPhone};

use crate::dictionary_inventory::ensure_inventory;
use crate::store::Store;

/// The inventory the import resolves against, under the language imported into.
///
/// THE PACK'S PHONES ARE THE ENGLISH PACK'S: the phone's identity is the pack's key, so an
/// English import resolves against the English pack even when the file says "en".
pub(crate) fn inventory_for(store: &Store, language: &str) -> Result<Inventory, String> {
    store.with_connection(|connection| {
        ensure_inventory(connection)?;
        let mut inventory = Inventory::new();
        let mut statement = connection
            .prepare("SELECT language, phone_id, ipa, kind FROM phonemes")
            .map_err(|e| format!("the phone inventory could not be read: {e}"))?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, Option<String>>(3)?,
                ))
            })
            .map_err(|e| format!("the phone inventory could not be read: {e}"))?;
        for row in rows {
            let (owned, phone_id, ipa, kind) =
                row.map_err(|e| format!("the phone inventory could not be read: {e}"))?;
            inventory.add(
                &owned,
                InventoryPhone {
                    phone_id,
                    ipa,
                    kind,
                },
            );
        }
        if !has_phones(&inventory, language) && is_english(language) {
            for phone in english_phones(&inventory) {
                inventory.add(language, phone);
            }
        }
        Ok(inventory)
    })
}

/// Whether the language is the English pack's.
pub(crate) fn is_english(language: &str) -> bool {
    let lower = language.trim().to_ascii_lowercase();
    lower == "en" || lower.starts_with("en-") || lower.starts_with("en_")
}

/// Whether the inventory has phones for the language.
pub(crate) fn has_phones(inventory: &Inventory, language: &str) -> bool {
    inventory
        .phones
        .keys()
        .any(|(owned, _)| owned == language)
}

/// The pack's English phones.
fn english_phones(inventory: &Inventory) -> Vec<InventoryPhone> {
    inventory
        .phones
        .iter()
        .filter(|((owned, _), _)| is_english(owned))
        .map(|(_, phone)| phone.clone())
        .collect()
}
