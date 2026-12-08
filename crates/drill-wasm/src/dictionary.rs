//! The dictionary this module speaks with.
//!
//! WHY THE MODULE KEEPS ONE: the core installs its dictionary in a process-wide slot and refuses
//! a second, different one — two dictionaries in one process would mean two pronunciations of the
//! same word, and the learner would hear whichever one was installed last. The browser therefore
//! hands its dictionary over once and keeps it for the life of the module.
//!
//! THE SAME TEXT AGAIN IS A NO-OP: the client may load the dictionary more than once, and the
//! second load of the same text must succeed rather than fail on the core's refusal. So the text
//! is remembered by its fingerprint, and the very same dictionary — the same pointer — is
//! reinstalled, which the core accepts as the no-op it documents.

use std::sync::OnceLock;

use drill_core::dictionary::Dictionary;

use crate::state;

/// The fingerprint of the text the installed dictionary was built from.
///
/// WHY A FINGERPRINT AND NOT THE TEXT: the CMU dictionary is megabytes of text, and the module
/// only needs to know whether the text it is handed again is the text it was given first.
static TEXT: OnceLock<u64> = OnceLock::new();

/// Install the dictionary the module speaks with, or confirm the one that is already installed.
///
/// The text is the CMU dictionary itself ("word\tPHONES" lines), because the browser inflates the
/// gzip itself: the boundary is JSON, so the bytes would have to be encoded to survive it.
pub fn install(text: &str) -> Result<(), String> {
    let fingerprint = fingerprint(text);
    match TEXT.get() {
        Some(installed) if *installed == fingerprint => {
            // THE SAME TEXT AGAIN: the dictionary is already installed, so this call only has to
            // point this thread at it.
            let dictionary = drill_core::dictionary::installed()?;
            state::set_dictionary(Some(dictionary));
            Ok(())
        }
        Some(_) => Err(
            "a CMU dictionary is already installed; the module speaks with the one it was given \
             first"
                .to_string(),
        ),
        None => {
            let dictionary = Dictionary::from_text(text)?;
            // THE DICTIONARY IS LEAKED ON PURPOSE: the core installs it for the life of the
            // process, and it has to be a `&'static` to be installed at all.
            let dictionary: &'static Dictionary = Box::leak(Box::new(dictionary));
            // THE CORE'S OWN REFUSAL IS THE MESSAGE: it is the one that knows a second dictionary
            // is a different one.
            drill_core::dictionary::install(dictionary)?;
            let _ = TEXT.set(fingerprint);
            state::set_dictionary(Some(dictionary));
            Ok(())
        }
    }
}

/// The fingerprint of a text: the FNV-1a hash of its bytes, with the length mixed in.
fn fingerprint(text: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.as_bytes() {
        hash ^= *byte as u64;
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash ^ text.len() as u64
}
