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
//! THE VERSION: the spec says the service rejects an unknown scorecard version rather than
//! guessing. The store refuses one too, for the same reason — a scorecard it cannot read is not
//! a scorecard it may keep.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// The scorecard contract's version.
pub const SCORECARD_VERSION: u32 = 1;

/// The five sub-scores, by the key the scorecard names them.
pub const SUB_SCORES: [&str; 5] = [
    "correctness",
    "accuracy",
    "fluency",
    "completeness",
    "prosody",
];

/// One attempt's scorecard: the version, what the learner was asked to say, one entry per phone,
/// and the totals.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "snake_case")]
pub struct Scorecard {
    /// the scorecard's version
    pub version: u32,
    /// the attempt's id
    pub attempt_id: String,
    /// what the learner was asked to say
    pub target: ScorecardTarget,
    /// one entry per phone
    pub phones: Vec<PhoneScore>,
    /// the attempt's totals
    pub totals: Totals,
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

#[cfg(test)]
mod tests {
    use super::*;

    /// A phone with a reference and five made-up scores: the shape a good scorecard has.
    fn phone() -> PhoneScore {
        PhoneScore {
            ipa: "ə".into(),
            kind: "vowel".into(),
            target: Span { t0: 0.11, t1: 0.24 },
            learner: Span { t0: 0.13, t1: 0.27 },
            measurements: PhoneMeasurements {
                formants_hz: Some(Formants {
                    f1: 612.0,
                    f2: 1385.0,
                    f3: 2480.0,
                }),
                duration_s: Some(0.14),
                duration_delta_s: Some(0.03),
                f0_hz: Some(118.0),
                identity_posterior: Some(0.74),
                identity_runner_up: Some(RunnerUp {
                    ipa: "ʌ".into(),
                    posterior: 0.19,
                }),
            },
            reference: Some(PhoneReference {
                source: "tsp".into(),
                duration_median_s: Some(0.11),
                duration_sd_s: Some(0.03),
                f1_median_hz: Some(505.0),
                f1_sd_hz: Some(45.0),
                speakers: Some(1),
                version: Some("tsp-1".into()),
            }),
            scores: Scores {
                correctness: Some(0.86),
                accuracy: Some(0.62),
                fluency: Some(0.78),
                completeness: Some(1.0),
                prosody: Some(0.71),
            },
            reasons: BTreeMap::new(),
        }
    }

    /// A scorecard carrying one phone.
    fn card() -> Scorecard {
        Scorecard {
            version: SCORECARD_VERSION,
            attempt_id: "att_01HZZZZZZZZZZZZZZZZZZZZZZZ".into(),
            target: ScorecardTarget {
                word: "buttercup".into(),
                focus: Some("ə".into()),
                version: 1,
            },
            phones: vec![phone()],
            totals: Totals {
                correctness: Some(0.88),
                accuracy: Some(0.64),
                fluency: Some(0.81),
                completeness: Some(0.97),
                prosody: Some(0.7),
                overall: Some(0.8),
                excluded: Vec::new(),
            },
        }
    }

    #[test]
    fn a_good_scorecard_validates() {
        assert!(validate(&card()).is_ok());
    }

    #[test]
    fn an_unknown_version_is_refused() {
        let mut card = card();
        card.version = 99;
        let error = validate(&card).expect_err("the version is refused");
        assert!(error.contains("99"), "the error names the version: {error}");
    }

    #[test]
    fn a_score_without_a_reference_is_refused() {
        let mut card = card();
        card.phones[0].reference = None;
        let error = validate(&card).expect_err("the score is refused");
        assert!(error.contains("/ə/"), "the error names the phone: {error}");
        assert!(error.contains("reference"), "the error says what is missing: {error}");
    }

    #[test]
    fn a_score_against_a_reference_that_names_no_source_is_refused() {
        let mut card = card();
        card.phones[0].reference.as_mut().expect("a reference").source = "  ".into();
        let error = validate(&card).expect_err("the score is refused");
        assert!(error.contains("source"), "the error says what is missing: {error}");
    }

    #[test]
    fn a_failed_measurement_without_a_reason_is_refused() {
        let mut card = card();
        card.phones[0].scores.fluency = None;
        let error = validate(&card).expect_err("the null is refused");
        assert!(error.contains("fluency"), "the error names the dimension: {error}");
    }

    #[test]
    fn a_failed_measurement_with_a_reason_is_kept() {
        let mut card = card();
        card.phones[0].scores.fluency = None;
        card.phones[0]
            .reasons
            .insert("fluency".into(), "no native-speaker reference for this sound yet".into());
        assert!(validate(&card).is_ok());
    }

    #[test]
    fn the_sub_scores_are_named_in_the_specs_order() {
        let names: Vec<&str> = phone().scores.each().iter().map(|(key, _)| *key).collect();
        assert_eq!(
            names, SUB_SCORES.to_vec(),
            "the sub-scores are the spec's five, in the spec's order"
        );
    }

    #[test]
    fn the_formants_are_the_specs_own_keys() {
        // the spec's JSON writes F1, F2 and F3 — the mirror has to spell them the same way
        let json = serde_json::to_value(phone()).expect("the phone as JSON");
        let formants = &json["measurements"]["formants_hz"];
        assert!(formants.get("F1").is_some(), "the JSON has F1: {formants}");
        assert!(formants.get("F2").is_some(), "the JSON has F2: {formants}");
        assert!(formants.get("F3").is_some(), "the JSON has F3: {formants}");
    }

    #[test]
    fn the_scorecard_is_snake_case() {
        let json = serde_json::to_value(card()).expect("the scorecard as JSON");
        assert!(json.get("attempt_id").is_some(), "the JSON has attempt_id: {json}");
        assert!(json.get("attemptId").is_none(), "the JSON has no attemptId: {json}");
        let phone = &json["phones"][0];
        let measurements = &phone["measurements"];
        assert!(
            measurements.get("identity_runner_up").is_some(),
            "the phone has identity_runner_up"
        );
        assert!(
            measurements.get("identityRunnerUp").is_none(),
            "the phone has no identityRunnerUp"
        );
    }
}
