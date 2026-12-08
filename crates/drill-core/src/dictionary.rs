//! The CMU dictionary: the grapheme-to-phoneme reader the engine's own front end uses.
//!
//! WHY IT IS A VALUE AND NOT A GLOBAL: the core has no filesystem, so the dictionary cannot be
//! read here — the host reads it and hands it over. The functions that plan a word take it as an
//! argument, so the caller (the app, or the browser's WebAssembly adapter) owns the dictionary
//! and the core only borrows it.
//!
//! WHY THERE IS ALSO AN INSTALLED ONE: two of the core's own functions cannot take it as an
//! argument — the held phone, because the app's command's shape is fixed, and the shipped
//! exercise content, because it is checked against the engine when it is parsed. So the host
//! installs the dictionary once per process, and those two read it from here.
//!
//! WHERE THE BYTES COME FROM: the vendored `cmudict.txt.gz`, gunzipped in memory. Nothing here
//! opens a file.

use std::io::Read;
use std::sync::OnceLock;

use chimera::phonetics::english::EnglishG2P;

/// The CMU dictionary, loaded into the engine's own grapheme-to-phoneme reader.
///
/// THE READER IS THE ENGINE'S: `EnglishG2P` is the front end the planner itself uses, so the
/// words this dictionary spells are the words the engine speaks — there is no second pronunciation
/// model to disagree with.
#[derive(Clone, Debug)]
pub struct Dictionary {
    g2p: EnglishG2P,
}

impl Dictionary {
    /// The dictionary from the CMUdict text itself ("word\tPHONES" lines).
    pub fn from_text(text: &str) -> Result<Self, String> {
        let mut g2p = EnglishG2P::new();
        g2p.load_dict(text);
        Ok(Dictionary { g2p })
    }

    /// The dictionary from the gzip-compressed CMUdict.
    ///
    /// THE INFLATION IS IN MEMORY: the compressed dictionary is the file the repository ships, so
    /// the host hands the bytes over and the core expands them itself — there is no path here, and
    /// no temporary file.
    pub fn from_gzip(bytes: &[u8]) -> Result<Self, String> {
        let mut text = String::new();
        flate2::read::GzDecoder::new(bytes)
            .read_to_string(&mut text)
            .map_err(|e| format!("the CMU dictionary could not be inflated: {e}"))?;
        Dictionary::from_text(&text)
    }

    /// The engine's reader, for the caller that wants to speak a word itself.
    pub fn g2p(&self) -> &EnglishG2P {
        &self.g2p
    }
}

/// The dictionary installed for this process, if the host installed one.
static INSTALLED: OnceLock<&'static Dictionary> = OnceLock::new();

/// Install the dictionary this process speaks with.
///
/// THE SAME DICTIONARY MAY BE INSTALLED AGAIN: the host installs it once per call it makes, and
/// the calls come from everywhere, so installing the very same dictionary twice is a no-op. A
/// *different* dictionary is refused: two dictionaries in one process would mean two pronunciations
/// of the same word, and the learner would hear whichever one the last caller installed.
pub fn install(dictionary: &'static Dictionary) -> Result<(), String> {
    match INSTALLED.set(dictionary) {
        Ok(()) => Ok(()),
        // the one that is already in is this very dictionary: two callers raced, and the loser
        // gets the same dictionary the winner installed
        Err(installed) if std::ptr::eq(installed, dictionary) => Ok(()),
        Err(_) => Err("another CMU dictionary is already installed".to_string()),
    }
}

/// The dictionary installed for this process.
pub fn installed() -> Result<&'static Dictionary, String> {
    INSTALLED
        .get()
        .copied()
        .ok_or_else(|| "no CMU dictionary is installed".to_string())
}

#[cfg(test)]
pub(crate) mod testing {
    //! The vendored dictionary, for the core's own tests.
    //!
    //! WHY THE TESTS MAY READ A FILE: the library itself never opens one — the host hands the
    //! dictionary over — but a test has no host to hand it over, so the test reads the vendored
    //! copy the app ships and installs it. This code is compiled only for tests, so the WebAssembly
    //! build of the core has no filesystem at all.

    use super::{Dictionary, install};

    /// The vendored CMU dictionary, loaded once per test process.
    pub fn dictionary() -> &'static Dictionary {
        static DICTIONARY: std::sync::OnceLock<Dictionary> = std::sync::OnceLock::new();
        let dictionary = DICTIONARY.get_or_init(|| {
            let path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../vendor/chimera-vocal-synth/public/data/cmudict.txt.gz"
            );
            let bytes = std::fs::read(path).expect("the vendored CMU dictionary");
            Dictionary::from_gzip(&bytes).expect("the vendored CMU dictionary")
        });
        install(dictionary).expect("the dictionary is installed");
        dictionary
    }
}
