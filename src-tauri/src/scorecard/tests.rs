//! The scorecard's own tests: what a scorecard may say, and what it may never say.
//!
//! The tests are about the contract, not about the store: a scorecard is written and read as
//! JSON, so it is written and read as JSON here, and the rules are checked on the card that
//! comes back.

use std::collections::BTreeMap;

use serde_json::Value;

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
        confidence: Some(Confidence { value: 0.72 }),
        limitations: vec!["no native-speaker reference for /ɹ/ yet".into()],
        intelligibility: Some(Intelligibility {
            understood: true,
            source: "wer".into(),
        }),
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

/// The same card as the spec's JSON: the shape the scoring service sends.
fn card_json() -> Value {
    serde_json::to_value(card()).expect("the card as JSON")
}

/// A version-2 card as the scoring service sends it: the spec's own JSON.
fn version_two_json() -> Value {
    let mut json = card_json();
    json["version"] = serde_json::json!(2);
    json["confidence"] = serde_json::json!(0.72);
    json["limitations"] = serde_json::json!(["no native-speaker reference for /ɹ/ yet"]);
    json["intelligibility"] = serde_json::json!({ "understood": true, "source": "wer" });
    json
}

/// The card without one key, as the scoring service would send it.
fn without(json: &Value, key: &str) -> Value {
    let mut json = json.clone();
    json.as_object_mut().expect("an object").remove(key);
    json
}

/// Given a version-2 scorecard that says how much the provider trusts itself and what it could
/// not judge, when it is validated, then it is accepted.
#[test]
fn a_version_two_scorecard_with_a_confidence_and_its_limitations_validates() {
    let card: Scorecard =
        serde_json::from_value(version_two_json()).expect("the card is read");
    let outcome = validate(&card);
    assert!(outcome.is_ok(), "the card is accepted: {outcome:?}");
}

/// Given a version-2 scorecard with no confidence, when it is validated, then it is refused and
/// the error names the confidence.
#[test]
fn a_version_two_scorecard_without_a_confidence_is_refused() {
    let json = without(&version_two_json(), "confidence");
    let card: Scorecard = serde_json::from_value(json).expect("the card is read");
    let error = validate(&card).expect_err("the score is refused");
    assert!(
        error.contains("confidence"),
        "the error says what is missing: {error}"
    );
}

/// Given a version-2 scorecard with no limitations, when it is validated, then it is refused and
/// the error names the limitations.
#[test]
fn a_version_two_scorecard_without_its_limitations_is_refused() {
    let json = without(&version_two_json(), "limitations");
    let card: Scorecard = serde_json::from_value(json).expect("the card is read");
    let error = validate(&card).expect_err("the score is refused");
    assert!(
        error.contains("limitations"),
        "the error says what is missing: {error}"
    );
}

/// Given a version-1 scorecard out of a learner's history, when it is read, then it still reads
/// and reports no confidence.
#[test]
fn a_version_one_scorecard_still_reads_and_reports_no_confidence() {
    let mut json = card_json();
    json["version"] = serde_json::json!(1);
    let json = without(&without(&json, "confidence"), "limitations");
    let card: Scorecard = serde_json::from_value(json).expect("the old card is read");
    assert_eq!(card.version, 1, "the old card keeps its version");
    assert!(
        card.confidence.is_none(),
        "the old card reports no confidence"
    );
    assert!(
        card.limitations.is_empty(),
        "the old card reports no limitations"
    );
    let written = serde_json::to_value(&card).expect("the card as JSON");
    let reported = written.get("confidence").cloned().unwrap_or_default();
    assert!(
        reported.is_null(),
        "the old card reports no confidence: {written}"
    );
}

/// Given a scorecard whose confidence is wrapped in an object of its own, when it is read, then
/// the number is read.
#[test]
fn a_confidence_wrapped_in_an_object_is_read_too() {
    let mut json = version_two_json();
    json["confidence"] = serde_json::json!({ "value": 0.72 });
    let card: Scorecard = serde_json::from_value(json).expect("the card is read");
    let confidence = card.confidence.expect("a confidence");
    assert_eq!(confidence.value, 0.72, "the number is read");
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

/// Given a scorecard, when it is written as JSON, then the three new fields keep the spec's own
/// snake_case keys, and the confidence is the number itself.
#[test]
fn the_new_fields_keep_the_specs_own_keys() {
    let json = serde_json::to_value(card()).expect("the scorecard as JSON");
    assert!(json.get("confidence").is_some(), "the JSON has confidence: {json}");
    assert!(
        json.get("limitations").is_some(),
        "the JSON has limitations: {json}"
    );
    assert!(
        json.get("intelligibility").is_some(),
        "the JSON has intelligibility: {json}"
    );
    assert!(
        json["confidence"].is_number(),
        "the confidence is the number itself: {json}"
    );
    let intelligibility = &json["intelligibility"];
    assert!(
        intelligibility.get("understood").is_some(),
        "the intelligibility has understood: {intelligibility}"
    );
    assert!(
        intelligibility.get("source").is_some(),
        "the intelligibility has source: {intelligibility}"
    );
}
