//! The adapter's own tests: the dispatch, on the host.
//!
//! WHY THE DISPATCH AND NOT THE EXPORTS: the exports are a C ABI over a raw pointer, and a test
//! that had to write a request into the module's memory would be testing the plumbing twice over.
//! The dispatch is the whole of the adapter's behaviour, and it is a plain function, so it is
//! tested as one.

use drill_core::exercise::{PerceptionAnswer, PerceptionExercise};
use serde_json::{Value, json};

use crate::commands::dispatch;
use crate::dictionary;
use crate::scoring;
use crate::state;

/// A small dictionary: a handful of words, so the tests do not read the 868 KB cmudict.
const DICTIONARY: &str = "about\tAH B AW T\nright\tR AY T\nlight\tL AY T\nship\tSH IH P\n";

/// The smallest exercise the perception template can score: one item, one stimulus.
const EXERCISE: &str = r#"{
  "id": "test.minimal_pair",
  "kind": "minimal_pair",
  "instruction": "Which one did you hear?",
  "scoring": { "kind": "choice_accuracy", "intoScorecard": false },
  "items": [
    {
      "id": "item-1",
      "prompt": "Which one did you hear?",
      "stimuli": [ { "kind": "text", "value": "right", "body": "male" } ],
      "options": [
        { "id": "right", "label": "right", "ipa": "ɹˈaɪt" },
        { "id": "light", "label": "light", "ipa": "lˈaɪt" }
      ],
      "stimulusOptions": [ 0 ]
    }
  ]
}"#;

/// The module speaks with the test dictionary.
///
/// THE INSTALL HAPPENS ONCE: the core installs its dictionary in a process-wide slot and refuses a
/// second one, so the threads of the test binary take turns over the same install.
fn speak_with_the_test_dictionary() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        dictionary::install(DICTIONARY).expect("the test dictionary is installed");
    });
    let installed = drill_core::dictionary::installed().expect("the test dictionary");
    state::set_dictionary(Some(installed));
}

/// The exercise the tests score.
fn the_exercise() -> PerceptionExercise {
    serde_json::from_str(EXERCISE).expect("the test exercise")
}

/// The answers the tests score with: every item answered, and the right option chosen.
fn the_answers() -> Vec<PerceptionAnswer> {
    vec![PerceptionAnswer {
        item_id: "item-1".to_string(),
        play: 0,
        choice: 0,
    }]
}

/// A request with the given fields, as JSON.
fn request(fields: &str) -> String {
    format!("{{\"fn\": {fields}}}")
}

#[test]
fn the_catalogue_answers_with_its_own_keys() {
    let catalogue = dispatch(&request("\"catalog\"")).expect("the catalogue");
    for key in ["neutral", "articKeys", "vowels", "vowelTargets"] {
        assert!(catalogue.get(key).is_some(), "the catalogue must have {key}");
    }
}

#[test]
fn a_planned_target_names_the_body_it_was_planned_for() {
    speak_with_the_test_dictionary();
    let plan = dispatch(&request(
        "\"plan_target\", \"word\": \"right\", \"body\": \"female\"",
    ))
    .expect("a plan");

    assert!(plan.get("body").is_some(), "the spec names the body");
    assert_eq!(plan["body"]["female"], json!(1.0), "the female body");
    assert!(
        plan["phonemes"].as_array().is_some_and(|p| !p.is_empty()),
        "the spec carries the phones"
    );
}

#[test]
fn a_track_carries_its_audio_and_its_frames() {
    speak_with_the_test_dictionary();
    let track = dispatch(&request(
        "\"word_trajectory\", \"word\": \"right\", \"body\": \"female\", \"rate\": 1.0",
    ))
    .expect("a track");

    assert!(
        track["frames"].as_array().is_some_and(|f| !f.is_empty()),
        "the track carries frames"
    );
    assert!(
        track["samples"].as_array().is_some_and(|s| !s.is_empty()),
        "the track carries audio"
    );
}

#[test]
fn an_unknown_command_is_an_error() {
    let error = dispatch(&request("\"nonsense\"")).expect_err("an unknown command must fail");
    assert!(error.contains("nonsense"), "unhelpful error: {error}");
}

#[test]
fn a_malformed_request_is_an_error() {
    let error = dispatch("{ this is not json").expect_err("a malformed request must fail");
    assert!(error.contains("JSON"), "unhelpful error: {error}");
}

#[test]
fn a_body_out_of_range_is_an_error_not_a_panic() {
    speak_with_the_test_dictionary();
    let error = dispatch(&request(
        "\"plan_target\", \"word\": \"right\", \"body\": { \"female\": 5.0, \"child\": 0.0 }",
    ))
    .expect_err("a body out of range must fail");
    assert!(
        error.contains("between 0 and 1"),
        "unhelpful error: {error}"
    );
}

#[test]
fn a_phone_that_is_not_there_is_an_error_not_a_panic() {
    speak_with_the_test_dictionary();
    let error = dispatch(&request(
        "\"word_sustain\", \"word\": \"right\", \"body\": \"female\", \"phoneIndex\": 99, \
         \"seconds\": 1.0",
    ))
    .expect_err("a phone that is not there must fail");
    assert!(error.contains("no phone"), "unhelpful error: {error}");
}

#[test]
fn a_recorded_session_comes_back_out_of_the_list() {
    let recorded = dispatch(
        &json!({
            "fn": "record_exercise_session",
            "exercise": the_exercise(),
            "answers": the_answers(),
        })
        .to_string(),
    )
    .expect("a recorded session");

    assert_eq!(recorded["exerciseId"], json!("test.minimal_pair"));
    assert_eq!(recorded["correct"], json!(1), "the answer was right");
    assert_eq!(recorded["result"]["accuracy"], json!(1.0));

    let sessions = dispatch(&request("\"list_exercise_sessions\", \"limit\": 5"))
        .expect("the sessions");
    let sessions = sessions.as_array().expect("a list of sessions");
    assert!(!sessions.is_empty(), "the session was recorded");
    assert_eq!(
        sessions[0]["exerciseId"],
        json!("test.minimal_pair"),
        "the newest session is the one that was recorded"
    );
}

/// The adapter scores the run itself, because the browser's target has no clock — so its rule has
/// to be the core's rule, and this is what holds it there.
#[test]
fn the_adapter_scores_the_run_the_way_the_core_does() {
    let exercise = the_exercise();
    let answers = the_answers();

    let core_run = drill_core::exercise::score(&exercise, &answers).expect("the core's run");
    let adapter_run = scoring::score(&exercise, &answers).expect("the adapter's run");

    assert_eq!(adapter_run.exercise_id, core_run.exercise_id);
    assert_eq!(adapter_run.kind, core_run.kind);
    assert_eq!(adapter_run.template, core_run.template);
    assert_eq!(adapter_run.items, core_run.items);
    assert_eq!(adapter_run.correct, core_run.correct);
    assert_eq!(adapter_run.total, core_run.total);
    assert_eq!(adapter_run.accuracy, core_run.accuracy);
}

/// A run the learner got wrong is scored as wrong, and the refusals are the core's.
#[test]
fn a_wrong_answer_and_a_missing_one_are_refused_as_they_are_in_the_core() {
    let exercise = the_exercise();
    let wrong = vec![PerceptionAnswer {
        item_id: "item-1".to_string(),
        play: 0,
        choice: 1,
    }];

    let run = scoring::score(&exercise, &wrong).expect("the wrong run");
    assert_eq!(run.correct, 0, "the wrong answer is not right");
    assert_eq!(run.accuracy, 0.0);

    let missing = scoring::score(&exercise, &[]).expect_err("an unanswered item must fail");
    let core_missing = drill_core::exercise::score(&exercise, &[]).expect_err("the core refuses it");
    assert_eq!(missing, core_missing, "the adapter refuses what the core refuses");
}

#[test]
fn loading_the_same_dictionary_twice_succeeds_both_times() {
    speak_with_the_test_dictionary();
    let text = serde_json::to_string(DICTIONARY).expect("the dictionary as JSON");

    let first = dispatch(&format!("{{\"fn\": \"dictionary_load\", \"text\": {text}}}"))
        .expect("the first load");
    assert_eq!(first, json!({}));

    let second = dispatch(&format!("{{\"fn\": \"dictionary_load\", \"text\": {text}}}"))
        .expect("the second load");
    assert_eq!(second, json!({}));
}

#[test]
fn a_second_dictionary_is_refused() {
    speak_with_the_test_dictionary();
    let error = dispatch(&request(
        "\"dictionary_load\", \"text\": \"ship\\tSH IH P\\n\"",
    ))
    .expect_err("a second dictionary must be refused");
    assert!(
        error.contains("already installed"),
        "unhelpful error: {error}"
    );
}

#[test]
fn the_commands_that_need_a_dictionary_say_so_when_there_is_none() {
    let error = dispatch(&request(
        "\"plan_target\", \"word\": \"right\", \"body\": \"female\"",
    ));
    // the dictionary may or may not be installed in this thread — the answer must be one or the
    // other, and never a panic
    if let Err(error) = error {
        assert!(error.contains("dictionary"), "unhelpful error: {error}");
    }
}

#[test]
fn the_geometry_commands_answer_with_their_own_shapes() {
    let model: Value = dispatch(&request(
        "\"airway_model\", \"body\": \"female\", \"sampleRate\": 48000",
    ))
    .expect("a model");
    let id = model["model"].as_u64().expect("the model's id");

    let frame = dispatch(&format!(
        "{{\"fn\": \"airway_frame\", \"modelId\": {id}, \"artic\": {{\"jaw\": 0.2}}}}"
    ))
    .expect("a frame");
    assert!(frame.get("inner").is_some(), "a frame carries the tract");

    let areas = dispatch(&format!(
        "{{\"fn\": \"airway_areas\", \"modelId\": {id}, \"artic\": {{\"jaw\": 0.2}}}}"
    ))
    .expect("the areas");
    assert!(areas.get("phAreas").is_some(), "the areas carry the pharynx");

    let transfer = dispatch(&format!(
        "{{\"fn\": \"airway_transfer\", \"modelId\": {id}, \"artic\": {{\"jaw\": 0.2}}}}"
    ))
    .expect("the transfer function");
    assert!(
        transfer["freqs"].as_array().is_some_and(|f| f.len() == 360),
        "the transfer function is 360 frequencies"
    );

    let dropped = dispatch(&format!("{{\"fn\": \"drop_airway_model\", \"modelId\": {id}}}"))
        .expect("the dropped model");
    assert_eq!(dropped, json!({}), "a dropped model answers with nothing");

    let error = dispatch(&format!("{{\"fn\": \"airway_frame\", \"modelId\": {id}, \"artic\": {{}}}}"))
        .expect_err("a dropped model's id is invalid");
    assert!(error.contains("no airway model"), "unhelpful error: {error}");
}

/// THE BROWSER PREVIEW ANSWERS THE MEASUREMENT: the same command the app answers, with the same
/// shape, because both of them call the core's own measurement.
#[test]
fn the_measurement_answers_with_its_own_keys() {
    speak_with_the_test_dictionary();
    let capture = drill_core::measure::encode_base64(&capture_bytes());

    let answer = dispatch(&format!(
        "{{\"fn\": \"measure_attempt\", \"samples\": {capture:?}, \"sampleRate\": 16000, \
         \"word\": \"about\", \"body\": \"female\"}}"
    ))
    .expect("the measurement");

    for key in [
        "sampleRate",
        "durationS",
        "samples",
        "trimmedLeadS",
        "trimmedTailS",
        "trimmedInnerS",
        "frames",
        "peaks",
        "phones",
        "targetIpa",
        "heardIpa",
        "extras",
        "missing",
        "stressOff",
        "reason",
    ] {
        assert!(answer.get(key).is_some(), "the answer must have {key}: {answer}");
    }
    let phones = answer["phones"]
        .as_array()
        .unwrap_or_else(|| panic!("phones is an array: {answer}"));
    assert!(!phones.is_empty(), "the word has phones: {answer}");
    assert!(
        phones
            .iter()
            .all(|p| p.get("ipa").is_some() && p.get("kind").is_some()),
        "the phones name themselves: {phones:?}"
    );
}

/// The capture the measurement is given: a vowel, a silence, and another vowel.
fn capture_bytes() -> Vec<u8> {
    let sr = 16_000f64;
    let mut samples: Vec<f32> = Vec::new();
    for (freq, seconds) in [(260.0f64, 0.3f64), (200.0, 0.3)] {
        let period = (sr / freq).round() as usize;
        for i in 0..(seconds * sr).round() as usize {
            let excitation = if i % period == 0 { 1.0 } else { 0.0 };
            samples.push((excitation * 0.5) as f32);
        }
        for _ in 0..(0.2 * sr).round() as usize {
            samples.push(0.0);
        }
    }
    samples
        .iter()
        .flat_map(|s| s.to_le_bytes())
        .collect::<Vec<u8>>()
}
