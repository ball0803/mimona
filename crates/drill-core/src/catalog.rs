//! The engine's catalogue: the constants the frontend draws the vowel space and the articulators
//! from.
//!
//! WHY: the WASM facade answered one `catalog` call with everything constant the UI needed
//! (`vendor/chimera-vocal-synth/crates/chimera-wasm/src/api.rs`): the neutral articulation, the
//! articulator names, the reference vowels and the calibrated vowel table. The Tauri core serves
//! the geometry over IPC now ([[lat.md/adr/0006]]), but the catalogue was still mirrored by hand in
//! TypeScript — and the calibrated vowels were imported straight out of the Rust crate's generated
//! JSON (`crates/chimera/src/phonetics/vowelTargets.generated.json`), a layering inversion that
//! let the frontend depend on a file inside the vendored tree. This module holds the whole
//! catalogue, so the numbers the frontend draws are the engine's own and cannot drift from them.
//!
//! Every value here is read from the upstream API, not re-implemented: the neutral articulation is
//! `anatomy::human::NEUTRAL`, the articulator names are `anatomy::human::ArticKey::NAMES`, the
//! reference vowels are `phonetics::vowel_data::VOWELS`, and the calibrated vowels are
//! `phonetics::planner::vowel_table()`. The JSON is camelCase, which is what the TypeScript types
//! declare.

use std::collections::BTreeMap;

use chimera::anatomy::human::{ArticKey, ArticPatch, HumanArtic, NEUTRAL};
use chimera::phonetics::planner::VowelTable;
use serde::Serialize;

/// One reference vowel of the vowel space: its IPA symbol and an example word.
///
/// The engine's own reference vowels carry more: the per-body reference formants the calibration
/// is fitted against, and the height and back coordinates that place the vowel in the vowel map.
/// The frontend needs the symbol and the example, so those are what the catalogue carries.
#[derive(Serialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ReferenceVowel {
    /// the vowel's IPA symbol
    pub ipa: &'static str,
    /// an example word, or a description where there is no English word
    pub example: &'static str,
}

/// One calibrated vowel: the articulation it needs and the formants it gives.
///
/// The articulation is the engine's own `ArticPatch` — a *partial* articulation, so the JSON
/// carries only the articulators the vowel moves, in the canonical order, keyed by the articulator
/// name. That is exactly the `Partial<HumanArtic>` the TypeScript side declares: the patch
/// serialises itself as a map of the keys it has (`anatomy::human`, `impl Serialize for
/// ArticPatch`), and `HumanArtic`'s own camelCase field names are those same articulator names.
///
/// The formants are the first three of the table's (F1, F2, F3). The engine fits a fourth formant
/// for many vowels, but the target contract already carries three (`target.rs`, `PhonemeTargets`
/// — "F1, F2, F3 in Hz") and the frontend reads only F1 and F2, so the catalogue keeps the same
/// three and the array has the same length for every vowel.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct VowelTarget {
    /// the articulator coordinates the vowel needs, over the neutral articulation
    pub artic: ArticPatch,
    /// the formants the vowel gives, in Hz: F1, F2 and F3
    pub formants: Vec<f64>,
}

/// The engine's catalogue: everything constant the frontend draws from.
///
/// The shape is the one the WASM facade's `catalog` call had, trimmed to what the kept frontend
/// uses: the neutral articulation, the articulator names, the reference vowels and the calibrated
/// vowel table.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Catalog {
    /// the neutral (schwa-like) articulation every articulation starts from
    pub neutral: HumanArtic,
    /// the articulators, in the engine's canonical order
    pub artic_keys: Vec<&'static str>,
    /// the reference vowels of the vowel space
    pub vowels: Vec<ReferenceVowel>,
    /// the calibrated vowels of each body, by body name and then by IPA symbol
    pub vowel_targets: BTreeMap<String, BTreeMap<String, VowelTarget>>,
}

/// The engine's catalogue: the neutral articulation, the articulator names, the reference vowels
/// and the calibrated vowel table.
pub fn catalog() -> Result<Catalog, String> {
    build()
}

/// The catalogue, read from the engine.
fn build() -> Result<Catalog, String> {
    let table = vowel_table()?;

    let vowels = chimera::phonetics::vowel_data::VOWELS
        .iter()
        .map(|v| ReferenceVowel {
            ipa: v.ipa,
            example: v.example,
        })
        .collect();

    let vowel_targets = table
        .iter()
        .map(|(body, calibrated)| {
            let vowels = calibrated
                .iter()
                .map(|(ipa, vowel)| {
                    (
                        ipa.clone(),
                        VowelTarget {
                            artic: vowel.artic,
                            formants: vowel.formants.iter().copied().take(3).collect(),
                        },
                    )
                })
                .collect();
            (body.clone(), vowels)
        })
        .collect();

    Ok(Catalog {
        neutral: NEUTRAL,
        artic_keys: ArticKey::NAMES.to_vec(),
        vowels,
        vowel_targets,
    })
}

/// The engine's calibrated vowel table.
///
/// WHY: `vowel_table()` parses the generated table with an `expect`, so it is the one upstream
/// call in this command that can panic — and a panic in a command handler leaves the frontend's
/// promise unsettled. The call is caught here and reported as an error instead.
///
/// IT IS ALSO THE MEASUREMENT'S REFERENCE: the attempt measurement reads the same table, blended
/// for the body, so the number on the vowel chart and the number in the measurement are the same
/// measurement of the same calibration.
pub(crate) fn vowel_table() -> Result<&'static VowelTable, String> {
    std::panic::catch_unwind(chimera::phonetics::planner::vowel_table)
        .map_err(|_| "the engine's calibrated vowel table could not be read".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The catalogue, as the command serves it.
    fn catalogue() -> Catalog {
        catalog().expect("the catalogue")
    }

    #[test]
    fn the_artic_keys_are_the_engines_canonical_order() {
        let c = catalogue();

        assert_eq!(c.artic_keys.len(), 17, "seventeen articulators");
        assert_eq!(c.artic_keys.first().copied(), Some("jaw"), "the jaw comes first");
        assert_eq!(c.artic_keys.last().copied(), Some("dorsum"), "the dorsum comes last");
        assert_eq!(
            c.artic_keys,
            ArticKey::NAMES.to_vec(),
            "the names are the engine's own"
        );
    }

    #[test]
    fn the_neutral_articulation_is_the_engines() {
        let c = catalogue();

        assert_eq!(c.neutral, NEUTRAL, "the neutral articulation");
        for key in ArticKey::ALL.iter() {
            assert_eq!(
                c.neutral.get(*key),
                NEUTRAL.get(*key),
                "{} is the engine's own",
                key.name()
            );
        }
    }

    #[test]
    fn the_vowel_targets_carry_the_calibrated_vowels() {
        let c = catalogue();

        let female = c.vowel_targets.get("female").expect("the female body");
        let i = female.get("i").expect("the vowel i of the female body");

        assert_eq!(i.formants.len(), 3, "F1, F2 and F3");
        for f in i.formants.iter() {
            assert!(f.is_finite() && *f > 0.0, "a formant is a positive frequency: {f}");
        }
        assert!(!i.artic.is_empty(), "a vowel moves articulators");
        for (key, x) in i.artic.iter() {
            assert!(x.is_finite(), "{} = {x} is finite", key.name());
        }
    }

    #[test]
    fn the_reference_vowels_are_the_engines() {
        let c = catalogue();

        let ipas: Vec<&str> = c.vowels.iter().map(|v| v.ipa).collect();
        assert!(ipas.contains(&"i"), "the vowel i is a reference vowel");
        assert!(ipas.contains(&"ɑ"), "the vowel ɑ is a reference vowel");
        assert_eq!(
            ipas.len(),
            chimera::phonetics::vowel_data::VOWELS.len(),
            "every reference vowel is served"
        );
        for v in c.vowels.iter() {
            assert!(!v.example.is_empty(), "{} has an example", v.ipa);
        }
    }

    #[test]
    fn the_catalogue_serialises_to_camel_case_keys() {
        let c = catalogue();
        let json = serde_json::to_value(&c).expect("the catalogue as JSON");

        for key in ["neutral", "articKeys", "vowels", "vowelTargets"] {
            assert!(json.get(key).is_some(), "the JSON must have {key}");
        }
        assert_eq!(
            json.as_object().map(|o| o.len()),
            Some(4),
            "the catalogue has exactly four keys"
        );

        // the neutral articulation is the full one: every articulator
        let neutral = json["neutral"].as_object().expect("an object");
        assert_eq!(neutral.len(), 17, "the neutral articulation has every articulator");

        // a calibrated vowel's articulation is a partial one: the keys it has
        let artic = json["vowelTargets"]["female"]["i"]["artic"]
            .as_object()
            .expect("an object");
        assert!(!artic.is_empty(), "the vowel i moves articulators");
        for key in artic.keys() {
            assert!(
                ArticKey::from_name(key).is_some(),
                "{key} is one of the engine's articulators"
            );
        }
        assert!(
            json["vowelTargets"]["female"]["i"]["formants"]
                .as_array()
                .is_some_and(|f| f.len() == 3),
            "the vowel i carries three formants"
        );
    }
}
