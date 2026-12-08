//! The scoring service's scorecard, and the rules a scorecard may never break.
//!
//! WHY THIS MODULE IS SNAKE_CASE: the scorecard is the scoring service's own contract, and the
//! spec says the app mirrors it verbatim rather than renaming it on the way in
//! ([[lat.md/specs/scoring-spec]]). So the types here are snake_case, unlike the rest of the Rust
//! core, which is camelCase. The one exception is the formants, whose keys are `F1`, `F2` and
//! `F3` in the spec's own JSON, and are spelled that way here too.
//!
//! WHAT IS VALIDATED: the spec's hard rules, checked before a scorecard is written to the store.
//! A score without a reference is not a score, it is a number
//! ([[lat.md/adr/0002-native-speaker-norms-as-ground-truth]]), and a failed measurement is a
//! null **with a reason**, never a zero. Both are checked here rather than in the drill, because
//! the store is where a score becomes durable: a score that got in without its reference could
//! not be caught later.
//!
//! THE THREE NEW FIELDS: version 2 adds what the provider knows about its own answer — how much
//! it trusts itself, what it could not judge, and whether the attempt was understood at all
//! ([[lat.md/architecture/platform-target]] → *The scorecard contract*). The confidence is never
//! the correctness of the pronunciation and it is never folded into the totals; the
//! intelligibility flag is never a pronunciation score, because word error rate is a
//! corpus-level metric and is used here only as a coarse "was it understood?"
//! ([[lat.md/agents/agent-rules]] → *Never grade pronunciation on ASR text*).
//!
//! READING AN OLD SCORECARD: the two required fields default, so a version-1 scorecard already in
//! a learner's database still reads, and there is simply no confidence to report. Writing one is
//! stricter: a version-2 scorecard with no confidence, or with no limitations, is refused by name.
//!
//! THE VERSION: the spec says the service rejects an unknown scorecard version rather than
//! guessing. The store refuses one too, for the same reason — a scorecard it cannot read is not
//! a scorecard it may keep.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests;

/// The scorecard contract's version.
pub const SCORECARD_VERSION: u32 = 2;

/// The five sub-scores, by the key the scorecard names them.
pub const SUB_SCORES: [&str; 5] = [
    "correctness",
    "accuracy",
    "fluency",
    "completeness",
    "prosody",
];

/// One attempt's scorecard: the version, what the learner was asked to say, what the provider says
/// about its own answer, one entry per phone, and the totals.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct Scorecard {
    /// the scorecard's version
    pub version: u32,
    /// the attempt's id
    pub attempt_id: String,
    /// what the learner was asked to say
    pub target: ScorecardTarget,
    /// how much the provider trusts its own answer; absent only on a version-1 scorecard
    #[serde(default)]
    pub confidence: Option<Confidence>,
    /// what this attempt could not be judged on; empty only on a version-1 scorecard
    #[serde(default)]
    pub limitations: Vec<String>,
    /// whether the attempt was understood at all
    #[serde(default)]
    pub intelligibility: Option<Intelligibility>,
    /// one entry per phone
    pub phones: Vec<PhoneScore>,
    /// the attempt's totals
    pub totals: Totals,
}

/// How much the provider trusts its own answer.
///
/// The number is what travels: the spec's JSON writes it as a number, not as an object. A provider
/// that wraps the number in an object of its own is read too, so the attempt is not lost.
#[derive(Serialize, Clone, Copy, Debug, PartialEq)]
#[serde(transparent)]
pub struct Confidence {
    /// the number, in 0.0..=1.0
    pub value: f64,
}

impl<'de> Deserialize<'de> for Confidence {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Raw {
            Number(f64),
            Wrapped { value: f64 },
        }
        match Raw::deserialize(deserializer)? {
            Raw::Number(value) => Ok(Confidence { value }),
            Raw::Wrapped { value } => Ok(Confidence { value }),
        }
    }
}

/// Whether the attempt was understood at all — a coarse flag, never a pronunciation score.
///
/// Word error rate is a corpus-level metric, and here it says only "was it understood?"
/// ([[lat.md/agents/agent-rules]] → *Never grade pronunciation on ASR text*).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct Intelligibility {
    /// whether the attempt was understood
    pub understood: bool,
    /// where the flag came from — "wer" for the word error rate
    pub source: String,
}

/// What the learner was asked to say.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct ScorecardTarget {
    /// the word
    pub word: String,
    /// the phone the item was about
    pub focus: Option<String>,
    /// the target contract's version
    pub version: u32,
}

/// One phone's measurements, its reference, and the five scores made from them.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct PhoneScore {
    /// the phone's IPA
    pub ipa: String,
    /// "vowel", "fricative", … — the engine's own classification
    pub kind: String,
    /// where the phone sits in the target
    pub target: Span,
    /// where the phone sits in the learner's attempt
    pub learner: Span,
    /// what was measured
    pub measurements: PhoneMeasurements,
    /// the distribution the measurements were compared against
    pub reference: Option<PhoneReference>,
    /// the five scores; a null one is a measurement that failed
    pub scores: Scores,
    /// why each null score is null
    #[serde(default)]
    pub reasons: BTreeMap<String, String>,
}

/// Where a phone sits in time.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Span {
    /// the start, in seconds
    pub t0: f64,
    /// the end, in seconds
    pub t1: f64,
}

/// What was measured on one phone.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct PhoneMeasurements {
    /// the measured formants, in Hz, when the phone is a vowel
    pub formants_hz: Option<Formants>,
    /// the measured duration, in seconds
    pub duration_s: Option<f64>,
    /// how much longer or shorter the learner was than the target
    pub duration_delta_s: Option<f64>,
    /// the measured pitch, in Hz
    pub f0_hz: Option<f64>,
    /// the CTC posterior for this phone's identity — a relative comparison against the competing
    /// phones, and never the correctness score on its own
    pub identity_posterior: Option<f64>,
    /// the closest competing phone and its posterior
    pub identity_runner_up: Option<RunnerUp>,
}

/// The three formants of a vowel, in Hz.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct Formants {
    /// the first formant
    #[serde(rename = "F1")]
    pub f1: f64,
    /// the second formant
    #[serde(rename = "F2")]
    pub f2: f64,
    /// the third formant
    #[serde(rename = "F3")]
    pub f3: f64,
}

/// The closest competing phone, and how close the CTC reading came to it.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct RunnerUp {
    /// the competing phone's IPA
    pub ipa: String,
    /// its posterior
    pub posterior: f64,
}

/// The native-speaker distribution one phone's measurements were compared against.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct PhoneReference {
    /// where the reference comes from — "tsp" for the reference corpus
    pub source: String,
    /// the native median duration, in seconds
    pub duration_median_s: Option<f64>,
    /// the native duration spread, in seconds
    pub duration_sd_s: Option<f64>,
    /// the native median F1, in Hz
    pub f1_median_hz: Option<f64>,
    /// the native F1 spread, in Hz
    pub f1_sd_hz: Option<f64>,
    /// how many speakers the distribution came from
    #[serde(default)]
    pub speakers: Option<u32>,
    /// the norms' version, so a stored score can be traced to the norms it was computed against
    #[serde(default)]
    pub version: Option<String>,
}

/// The five sub-scores, and the one number they become.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct Scores {
    /// whether the target phone was produced
    pub correctness: Option<f64>,
    /// how close the formants are to the native band
    pub accuracy: Option<f64>,
    /// how the duration compares to the native distribution
    pub fluency: Option<f64>,
    /// which phones were actually produced
    pub completeness: Option<f64>,
    /// the F0 contour, the stress peak and the intonation
    pub prosody: Option<f64>,
}

/// The attempt's totals.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct Totals {
    /// whether the target phone was produced
    pub correctness: Option<f64>,
    /// how close the formants are to the native band
    pub accuracy: Option<f64>,
    /// how the duration compares to the native distribution
    pub fluency: Option<f64>,
    /// which phones were actually produced
    pub completeness: Option<f64>,
    /// the F0 contour, the stress peak and the intonation
    pub prosody: Option<f64>,
    /// the mean of the five, weighted by how many phones each dimension applies to
    pub overall: Option<f64>,
    /// the dimensions left out of the mean
    #[serde(default)]
    pub excluded: Vec<String>,
}

impl Scores {
    /// Each sub-score with its key, in the order the spec names them.
    pub fn each(&self) -> [(&'static str, Option<f64>); 5] {
        [
            ("correctness", self.correctness),
            ("accuracy", self.accuracy),
            ("fluency", self.fluency),
            ("completeness", self.completeness),
            ("prosody", self.prosody),
        ]
    }
}

/// Check a scorecard against the spec's hard rules.
///
/// Returns the first thing that is wrong, naming it — the drill says what is wrong rather than
/// keeping something it cannot explain.
pub fn validate(card: &Scorecard) -> Result<(), String> {
    if card.version != SCORECARD_VERSION {
        return Err(format!(
            "the scorecard's version is {}, and this app reads version {SCORECARD_VERSION}",
            card.version
        ));
    }
    // From version 2 on, a scorecard says how much the provider trusts its own answer and what it
    // could not judge. A scorecard that says neither is refused: a number with no account of
    // itself is not a score the learner may act on.
    if card.confidence.is_none() {
        return Err(format!(
            "the scorecard for the word {} reports no confidence",
            card.target.word
        ));
    }
    if card.limitations.is_empty() {
        return Err(format!(
            "the scorecard for the word {} reports no limitations",
            card.target.word
        ));
    }
    for phone in &card.phones {
        validate_phone(phone)?;
    }
    Ok(())
}

/// Check one phone's entry: a score needs a reference, and a failed measurement needs a reason.
fn validate_phone(phone: &PhoneScore) -> Result<(), String> {
    for (key, value) in phone.scores.each() {
        match value {
            Some(_) => {
                match &phone.reference {
                    None => {
                        return Err(format!(
                            "/{}/ has a {key} score but no reference distribution",
                            phone.ipa
                        ))
                    }
                    Some(reference) if reference.source.trim().is_empty() => {
                        return Err(format!(
                            "/{}/ has a {key} score against a reference that names no source",
                            phone.ipa
                        ))
                    }
                    Some(_) => {}
                }
            }
            None => {
                if !phone.reasons.contains_key(key) {
                    return Err(format!(
                        "/{}/ has no {key} score and no reason for its absence",
                        phone.ipa
                    ));
                }
            }
        }
    }
    Ok(())
}
