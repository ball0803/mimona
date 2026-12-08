//! The geometry commands and the catalogue over Tauri's real IPC boundary.
//!
//! WHY: the unit tests in `geometry.rs` call the Rust functions directly, so they cannot see a
//! mismatch between the argument names the frontend sends (`sampleRate`, `modelId`) and the ones
//! the command reads, nor a response key the TypeScript adapter does not declare. A mismatch like
//! that only shows up in the packaged app, where it is hard to debug. These tests drive the very
//! same commands through Tauri's IPC — the way the webview's `invoke` does — and check the JSON
//! that comes back against the shapes `vendor/chimera-vocal-synth/src/ui/tauriEngine.ts` declares.
//!
//! WHERE: inside the crate, as a `#[cfg(test)]` module, rather than in `tests/`. `geometry` is a
//! private module of the library, so an integration test in `tests/` could not reach the commands
//! or the state without making them public — and widening the shipped library's public API for the
//! sake of a test is a worse trade than keeping the test inside the crate.

use std::sync::Mutex;

use chimera::anatomy::human::NEUTRAL;
use serde_json::{json, Value};

use crate::{catalog, exercise, geometry, store, trajectory};

/// The sample rate the app runs at.
const FS: f64 = 48_000.0;

/// The mock app: the geometry commands and the catalogue registered, and the geometry state
/// managed, exactly as `lib.rs` registers and manages them.
fn mock_app() -> tauri::App<tauri::test::MockRuntime> {
    tauri::test::mock_builder()
        .manage(Mutex::new(geometry::GeometryState::new()))
        .invoke_handler(tauri::generate_handler![
            catalog::catalog,
            geometry::airway_model,
            geometry::airway_frame,
            geometry::airway_areas,
            geometry::airway_transfer,
            geometry::drop_airway_model
        ])
        .build(tauri::test::mock_context(tauri::test::noop_assets()))
        .expect("the mock app builds")
}

/// The mock webview the commands are invoked on.
fn mock_webview(
    app: &tauri::App<tauri::test::MockRuntime>,
) -> tauri::WebviewWindow<tauri::test::MockRuntime> {
    tauri::WebviewWindowBuilder::new(app, "main", Default::default())
        .build()
        .expect("the mock webview builds")
}

/// Call a command over IPC, the way the webview's `invoke` does.
///
/// The arguments are the JSON the frontend sends: camelCase keys, the values as the TypeScript
/// adapter writes them.
fn invoke(
    webview: &tauri::WebviewWindow<tauri::test::MockRuntime>,
    cmd: &str,
    args: Value,
) -> Result<Value, Value> {
    let request = tauri::webview::InvokeRequest {
        cmd: cmd.into(),
        callback: tauri::ipc::CallbackFn(0),
        error: tauri::ipc::CallbackFn(1),
        url: if cfg!(any(windows, target_os = "android")) {
            "http://tauri.localhost"
        } else {
            "tauri://localhost"
        }
        .parse()
        .expect("a local URL"),
        body: tauri::ipc::InvokeBody::Json(args),
        headers: Default::default(),
        invoke_key: tauri::test::INVOKE_KEY.to_string(),
    };
    tauri::test::get_ipc_response(webview, request)
        .map(|body| body.deserialize::<Value>().expect("the response is JSON"))
}

/// The articulation of the female "i" vowel, as the frontend sends it: the neutral articulation
/// with the calibrated vowel on top of it, in the camelCase the TypeScript type declares.
fn vowel_artic() -> Value {
    let mut artic = NEUTRAL;
    let table = chimera::phonetics::planner::vowel_table();
    if let Some(bodies) = table.get("female") {
        if let Some(vowel) = bodies.get("i") {
            for (key, x) in vowel.artic.iter() {
                artic.set(key, x);
            }
        }
    }
    serde_json::to_value(artic).expect("the articulation as JSON")
}

/// The neutral articulation, as the frontend sends it.
fn neutral_artic() -> Value {
    serde_json::to_value(NEUTRAL).expect("the articulation as JSON")
}

/// Build a model over IPC and return its id.
fn model_id(webview: &tauri::WebviewWindow<tauri::test::MockRuntime>) -> u64 {
    let body = invoke(
        webview,
        "airway_model",
        json!({ "body": "female", "sampleRate": FS }),
    )
    .expect("the model");
    body["model"]
        .as_u64()
        .expect("the model carries an id")
}

#[test]
fn airway_model_over_ipc_answers_the_frontend_shape() {
    let app = mock_app();
    let webview = mock_webview(&app);

    let body = invoke(
        &webview,
        "airway_model",
        json!({ "body": "female", "sampleRate": 48_000 }),
    )
    .expect("the model answers");

    assert!(body.is_object(), "the answer is an object: {body}");
    for key in [
        "model",
        "body",
        "nPh",
        "nOr",
        "pharynxBranches",
        "oralBranches",
        "glottisPort",
    ] {
        assert!(body.get(key).is_some(), "the answer must have {key}: {body}");
    }
    assert!(body["model"].as_u64().is_some(), "the model has an id");
    assert!(body["nPh"].as_u64().is_some(), "the pharynx has nodes");
    assert!(body["nOr"].as_u64().is_some(), "the oral tube has nodes");
    for tube in ["pharynxBranches", "oralBranches"] {
        assert!(
            body[tube]["base"].as_u64().is_some(),
            "{tube} has a base: {body}"
        );
        assert!(body[tube]["n"].as_u64().is_some(), "{tube} has a count: {body}");
    }
    assert!(
        body["glottisPort"].as_u64().is_some(),
        "the glottis has a port: {body}"
    );
    // the body's own dimensions, as the frontend's `HumanBody` declares them
    for key in [
        "name",
        "scale",
        "pharynx",
        "tongueRadius",
        "lipWidth",
        "foldLength",
        "openPhase",
    ] {
        assert!(
            body["body"].get(key).is_some(),
            "the body must have {key}: {body}"
        );
    }
}

#[test]
fn airway_model_over_ipc_accepts_the_body_the_frontend_sends() {
    // the frontend's `BodyMix` is an object of the two weights (`{ female, child }`), not a
    // preset name: the adapter sends `this.body` as it is
    let app = mock_app();
    let webview = mock_webview(&app);

    let named = invoke(
        &webview,
        "airway_model",
        json!({ "body": "female", "sampleRate": FS }),
    )
    .expect("the named body answers");
    let mixed = invoke(
        &webview,
        "airway_model",
        json!({ "body": { "female": 1.0, "child": 0.0 }, "sampleRate": FS }),
    )
    .expect("the mixed body answers");

    assert_eq!(
        named["body"], mixed["body"],
        "the name and the weights name the same body"
    );
    assert_eq!(
        named["nPh"], mixed["nPh"],
        "the name and the weights give the same tube"
    );
    assert_eq!(
        named["model"], mixed["model"],
        "the same body and rate give the same model"
    );
}

#[test]
fn airway_frame_over_ipc_answers_the_camel_case_frame_keys() {
    let app = mock_app();
    let webview = mock_webview(&app);
    let id = model_id(&webview);

    let frame = invoke(
        &webview,
        "airway_frame",
        json!({ "modelId": id, "artic": neutral_artic() }),
    )
    .expect("the frame answers");

    assert!(frame.is_object(), "the answer is an object: {frame}");
    for key in [
        "outer",
        "inner",
        "tongue",
        "velum",
        "upperLip",
        "lowerLip",
        "upperTeeth",
        "lowerTeeth",
        "jawBone",
        "epiglottis",
        "nasalCavity",
        "glottis",
        "grid",
        "length",
        "pharynxLength",
        "teethS",
        "lipS",
        "velumPort",
        "lipArea",
        "tongueCenter",
        "tongueRadius",
        "tip",
        "splitIndex",
    ] {
        assert!(frame.get(key).is_some(), "the frame must have {key}: {frame}");
    }
    let outer = frame["outer"]
        .as_array()
        .expect("the outer wall is an array of points");
    assert!(!outer.is_empty(), "the outer wall has points");
    for point in outer {
        assert!(
            point.get("x").and_then(serde_json::Value::as_f64).is_some(),
            "a point has an x: {point}"
        );
        assert!(
            point.get("y").and_then(serde_json::Value::as_f64).is_some(),
            "a point has a y: {point}"
        );
    }
    assert!(
        frame["pharynxLength"].as_f64().unwrap_or(0.0) > 0.0,
        "the frame has a pharynx length: {frame}"
    );
}

#[test]
fn airway_areas_over_ipc_answers_the_camel_case_area_keys() {
    let app = mock_app();
    let webview = mock_webview(&app);
    let id = model_id(&webview);

    let areas = invoke(
        &webview,
        "airway_areas",
        json!({ "modelId": id, "artic": neutral_artic() }),
    )
    .expect("the areas answer");

    for key in ["phAreas", "orAreas", "phLen", "orLen"] {
        assert!(areas.get(key).is_some(), "the answer must have {key}: {areas}");
    }
    for (label, key) in [("pharyngeal", "phAreas"), ("oral", "orAreas")] {
        let xs = areas[key]
            .as_array()
            .unwrap_or_else(|| panic!("{key} is an array: {areas}"));
        assert!(!xs.is_empty(), "{label} areas are not empty");
        for x in xs {
            let x = x
                .as_f64()
                .unwrap_or_else(|| panic!("a {label} area is a number: {x}"));
            assert!(x.is_finite(), "a {label} area must be finite, got {x}");
            assert!(x >= 0.0, "a {label} area must not be negative, got {x}");
        }
    }
    assert!(
        areas["phLen"].as_f64().unwrap_or(0.0) > 0.0,
        "the pharynx has a length: {areas}"
    );
    assert!(
        areas["orLen"].as_f64().unwrap_or(0.0) > 0.0,
        "the oral tube has a length: {areas}"
    );
}

#[test]
fn airway_transfer_over_ipc_answers_360_frequencies_with_a_vowels_formants() {
    let app = mock_app();
    let webview = mock_webview(&app);
    let id = model_id(&webview);

    let transfer = invoke(
        &webview,
        "airway_transfer",
        json!({ "modelId": id, "artic": vowel_artic() }),
    )
    .expect("the transfer function answers");

    for key in ["freqs", "db", "formants"] {
        assert!(
            transfer.get(key).is_some(),
            "the answer must have {key}: {transfer}"
        );
    }
    let freqs = transfer["freqs"]
        .as_array()
        .unwrap_or_else(|| panic!("freqs is an array: {transfer}"));
    let db = transfer["db"]
        .as_array()
        .unwrap_or_else(|| panic!("db is an array: {transfer}"));
    assert_eq!(freqs.len(), 360, "there are 360 frequencies");
    assert_eq!(db.len(), 360, "there are 360 responses");

    let first = freqs[0].as_f64().unwrap_or(0.0);
    let last = freqs[359].as_f64().unwrap_or(0.0);
    assert!((first - 60.0).abs() < 1e-9, "the first frequency is 60 Hz: {first}");
    assert!(
        (last - 8000.0).abs() < 1e-6,
        "the last frequency is 8000 Hz: {last}"
    );
    for f in freqs {
        let f = f.as_f64().unwrap_or(0.0);
        assert!(f.is_finite() && f > 0.0, "a frequency is positive: {f}");
    }
    for d in db {
        let d = d.as_f64().unwrap_or(f64::NAN);
        assert!(d.is_finite(), "a response is finite: {d}");
    }

    let formants = transfer["formants"]
        .as_array()
        .unwrap_or_else(|| panic!("formants is an array: {transfer}"));
    assert!(!formants.is_empty(), "a vowel has formant peaks");
    assert!(formants.len() <= 5, "at most five formants are reported");
    for formant in formants {
        let f = formant.as_f64().unwrap_or(0.0);
        assert!(f.is_finite(), "a formant is finite: {f}");
        assert!(
            (150.0..=8000.0).contains(&f),
            "a formant is between 150 Hz and 8 kHz, got {f}"
        );
    }
    // the formants of a front vowel sit in the vowel space the frontend draws
    let f1 = formants[0].as_f64().unwrap_or(0.0);
    assert!(
        (250.0..=450.0).contains(&f1),
        "the first formant of /i/ is near 300 Hz, got {f1}"
    );
    let f2 = formants[1].as_f64().unwrap_or(0.0);
    assert!(
        (1800.0..=3200.0).contains(&f2),
        "the second formant of /i/ is near 2300 Hz, got {f2}"
    );
}

#[test]
fn an_unknown_model_over_ipc_is_an_error_not_a_panic() {
    let app = mock_app();
    let webview = mock_webview(&app);

    let error = invoke(
        &webview,
        "airway_frame",
        json!({ "modelId": 9_999, "artic": neutral_artic() }),
    )
    .expect_err("an unknown model is an error");

    assert!(error.is_string(), "the error is a string: {error}");
    let message = error.as_str().unwrap_or_default();
    assert!(
        message.contains("9999"),
        "the error names the model: {message}"
    );
}

#[test]
fn a_bad_sample_rate_over_ipc_is_an_error_not_a_panic() {
    let app = mock_app();
    let webview = mock_webview(&app);

    for rate in [json!(0), json!(-1), json!(1_000_000.0)] {
        let error = invoke(
            &webview,
            "airway_model",
            json!({ "body": "female", "sampleRate": rate }),
        )
        .expect_err("a bad sample rate is an error");
        assert!(error.is_string(), "the error is a string: {error}");
    }
}

#[test]
fn a_dropped_model_over_ipc_is_gone() {
    let app = mock_app();
    let webview = mock_webview(&app);
    let id = model_id(&webview);

    invoke(
        &webview,
        "drop_airway_model",
        json!({ "modelId": id }),
    )
    .expect("the model drops");

    let error = invoke(
        &webview,
        "airway_frame",
        json!({ "modelId": id, "artic": neutral_artic() }),
    )
    .expect_err("a dropped model's id is invalid");
    assert!(error.is_string(), "the error is a string: {error}");
}

#[test]
fn catalog_over_ipc_answers_the_frontend_catalogue_shape() {
    let app = mock_app();
    let webview = mock_webview(&app);

    let catalogue = invoke(&webview, "catalog", json!({})).expect("the catalogue answers");

    assert!(catalogue.is_object(), "the answer is an object: {catalogue}");
    for key in ["neutral", "articKeys", "vowels", "vowelTargets"] {
        assert!(
            catalogue.get(key).is_some(),
            "the answer must have {key}: {catalogue}"
        );
    }

    let keys = catalogue["articKeys"]
        .as_array()
        .unwrap_or_else(|| panic!("articKeys is an array: {catalogue}"));
    assert_eq!(keys.len(), 17, "seventeen articulators");
    assert_eq!(keys.first().and_then(|k| k.as_str()), Some("jaw"));
    assert_eq!(keys.last().and_then(|k| k.as_str()), Some("dorsum"));

    let vowels = catalogue["vowels"]
        .as_array()
        .unwrap_or_else(|| panic!("vowels is an array: {catalogue}"));
    let ipas: Vec<&str> = vowels
        .iter()
        .filter_map(|v| v["ipa"].as_str())
        .collect();
    assert!(ipas.contains(&"i"), "the reference vowels have i");
    assert!(ipas.contains(&"ɑ"), "the reference vowels have ɑ");

    let female_i = &catalogue["vowelTargets"]["female"]["i"];
    assert!(
        female_i["formants"]
            .as_array()
            .is_some_and(|f| f.len() == 3),
        "the female i carries three formants: {female_i}"
    );
    assert!(
        female_i["artic"].is_object(),
        "the female i carries its articulators: {female_i}"
    );

    // the neutral articulation is the full one, in the camelCase the frontend's type declares
    let neutral = catalogue["neutral"]
        .as_object()
        .unwrap_or_else(|| panic!("neutral is an object: {catalogue}"));
    for key in [
        "jaw",
        "tbX",
        "tbY",
        "ttX",
        "ttY",
        "ttCurl",
        "root",
        "lipAp",
        "lipProt",
        "lipWidth",
        "labiodental",
        "velum",
        "larynx",
        "epilarynx",
        "ventricular",
        "lateral",
        "dorsum",
    ] {
        assert!(
            neutral.get(key).is_some(),
            "the neutral must have {key}: {neutral:?}"
        );
    }
}

#[test]
fn the_frontend_argument_names_are_camel_case() {
    let app = mock_app();
    let webview = mock_webview(&app);

    // the Rust argument is `sample_rate`; the frontend sends `sampleRate`, and only that
    let error = invoke(
        &webview,
        "airway_model",
        json!({ "body": "female", "sample_rate": FS }),
    )
    .expect_err("the snake_case argument name is not accepted");
    assert!(error.is_string(), "the error is a string: {error}");

    // the Rust argument is `model_id`; the frontend sends `modelId`, and only that
    let error = invoke(
        &webview,
        "airway_frame",
        json!({ "model_id": 0, "artic": neutral_artic() }),
    )
    .expect_err("the snake_case argument name is not accepted");
    assert!(error.is_string(), "the error is a string: {error}");
}

/// The mock app for the store's commands, with a store over a folder of its own.
fn mock_store_app(folder: &std::path::Path) -> tauri::App<tauri::test::MockRuntime> {
    tauri::test::mock_builder()
        .manage(store::Store::new(folder.to_path_buf()))
        .invoke_handler(tauri::generate_handler![
            store::record_attempt,
            store::list_attempts,
            store::attempt_phones,
            store::phone_progress
        ])
        .build(tauri::test::mock_context(tauri::test::noop_assets()))
        .expect("the mock app builds")
}

/// The scorecard the frontend sends: the service's own contract, so snake_case.
fn scorecard_json() -> Value {
    json!({
        "version": 2,
        "attempt_id": "att_ipc_0000000000000000000001",
        "target": { "word": "buttercup", "focus": "ə", "version": 1 },
        "confidence": 0.72,
        "limitations": ["no native-speaker reference for /ɹ/ yet"],
        "intelligibility": { "understood": true, "source": "wer" },
        "phones": [{
            "ipa": "ə",
            "kind": "vowel",
            "target": { "t0": 0.11, "t1": 0.24 },
            "learner": { "t0": 0.13, "t1": 0.27 },
            "measurements": {
                "formants_hz": { "F1": 612.0, "F2": 1385.0, "F3": 2480.0 },
                "duration_s": 0.14,
                "duration_delta_s": 0.03,
                "f0_hz": 118.0,
                "identity_posterior": 0.74,
                "identity_runner_up": { "ipa": "ʌ", "posterior": 0.19 }
            },
            "reference": {
                "source": "tsp",
                "duration_median_s": 0.11,
                "duration_sd_s": 0.03,
                "f1_median_hz": 505.0,
                "f1_sd_hz": 45.0,
                "speakers": 1,
                "version": "tsp-1"
            },
            "scores": {
                "correctness": 0.86,
                "accuracy": 0.62,
                "fluency": 0.78,
                "completeness": 1.0,
                "prosody": 0.71
            },
            "reasons": {}
        }],
        "totals": {
            "correctness": 0.88,
            "accuracy": 0.64,
            "fluency": 0.81,
            "completeness": 0.97,
            "prosody": 0.7,
            "overall": 0.8,
            "excluded": []
        }
    })
}

#[test]
fn an_attempt_over_ipc_is_recorded_and_read_back() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let app = mock_store_app(folder.path());
    let webview = mock_webview(&app);

    let attempt = invoke(
        &webview,
        "record_attempt",
        json!({
            "input": {
                "id": "att_ipc_0000000000000000000001",
                "word": "buttercup",
                "focus": "ə",
                "body": "female",
                "targetVersion": 1,
                "createdAtMs": 1_700_000_000_000i64,
                "scorecard": scorecard_json()
            }
        }),
    )
    .expect("the attempt is recorded");

    // the attempt row is the app's own data, so it is camelCase
    assert_eq!(attempt["id"], "att_ipc_0000000000000000000001", "the attempt keeps its id");
    assert_eq!(attempt["word"], "buttercup", "the attempt keeps its word");
    assert_eq!(attempt["createdAtMs"], 1_700_000_000_000i64, "the attempt keeps its time");
    assert_eq!(attempt["targetVersion"], 1, "the attempt keeps its target version");
    assert_eq!(attempt["overall"], 0.8, "the attempt carries its overall score");
    assert_eq!(attempt["hasRecording"], false, "the attempt has no recording");
    assert!(attempt.get("created_at_ms").is_none(), "the row has no snake_case key");

    let attempts = invoke(&webview, "list_attempts", json!({ "limit": 10 }))
        .expect("the attempts are listed");
    let attempts = attempts.as_array().expect("the attempts are an array");
    assert_eq!(attempts.len(), 1, "the attempt is listed");
    assert_eq!(attempts[0]["id"], "att_ipc_0000000000000000000001", "it is the same attempt");

    // the scorecard is the service's own contract, so it comes back snake_case
    let phones = invoke(
        &webview,
        "attempt_phones",
        json!({ "attemptId": "att_ipc_0000000000000000000001" }),
    )
    .expect("the phones are read");
    let phones = phones.as_array().expect("the phones are an array");
    assert_eq!(phones.len(), 1, "the scorecard has one phone");
    let phone = &phones[0];
    assert_eq!(phone["ipa"], "ə", "the phone keeps its IPA");
    assert_eq!(phone["kind"], "vowel", "the phone keeps its kind");
    assert!(
        phone["measurements"]["identity_runner_up"].is_object(),
        "the phone keeps the runner-up: {phone}"
    );
    assert!(
        phone["measurements"].get("identityRunnerUp").is_none(),
        "the phone has no camelCase runner-up: {phone}"
    );
    assert!(
        phone["measurements"]["formants_hz"]["F1"].as_f64().is_some(),
        "the formants keep the spec's own keys: {phone}"
    );
    assert_eq!(
        phone["scores"]["correctness"], 0.86,
        "the phone keeps its score: {phone}"
    );

    // the progress is the app's own data, so it is camelCase
    let progress = invoke(&webview, "phone_progress", json!({ "ipa": "ə" }))
        .expect("the progress is read");
    let progress = progress.as_array().expect("the progress is an array");
    assert_eq!(progress.len(), 1, "one phone has progress");
    assert_eq!(progress[0]["ipa"], "ə", "it is the phone that was scored");
    assert_eq!(progress[0]["attempts"], 1, "the attempt counts once");
    assert_eq!(progress[0]["scored"], 1, "the attempt scored it");
    assert_eq!(
        progress[0]["correctness"]["mean"], 0.86,
        "the mean is the attempt's score: {progress:?}"
    );
    assert_eq!(
        progress[0]["correctness"]["scored"], 1,
        "one attempt contributed: {progress:?}"
    );
}

#[test]
fn an_attempt_that_was_never_written_is_an_error_over_ipc() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let app = mock_store_app(folder.path());
    let webview = mock_webview(&app);

    let error = invoke(
        &webview,
        "attempt_phones",
        json!({ "attemptId": "att_nothing" }),
    )
    .expect_err("the unknown attempt is an error");

    assert!(error.is_string(), "the error is a string: {error}");
    let message = error.as_str().unwrap_or_default();
    assert!(
        message.contains("no attempt with the id"),
        "the error names the attempt: {message}"
    );
}

#[test]
fn an_attempt_that_was_never_scored_has_no_phones_over_ipc() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let app = mock_store_app(folder.path());
    let webview = mock_webview(&app);

    invoke(
        &webview,
        "record_attempt",
        json!({
            "input": {
                "id": "att_ipc_0000000000000000000002",
                "word": "pepper",
                "body": "female",
                "targetVersion": 1
            }
        }),
    )
    .expect("the attempt is recorded");

    let phones = invoke(
        &webview,
        "attempt_phones",
        json!({ "attemptId": "att_ipc_0000000000000000000002" }),
    )
    .expect("the phones are read");

    assert!(
        phones.as_array().expect("the phones are an array").is_empty(),
        "an unscored attempt has no phones: {phones}"
    );
}

/// The mock app for the exercise runtime's commands, with a store over a folder of its own.
fn mock_exercise_app(folder: &std::path::Path) -> tauri::App<tauri::test::MockRuntime> {
    tauri::test::mock_builder()
        .manage(store::Store::new(folder.to_path_buf()))
        .invoke_handler(tauri::generate_handler![
            exercise::perception_exercises,
            trajectory::stimulus_trajectory,
            store::record_exercise_session,
            store::list_exercise_sessions
        ])
        .build(tauri::test::mock_context(tauri::test::noop_assets()))
        .expect("the mock app builds")
}

/// The perception exercises answer the frontend's shape: an array, camelCase keys, and the
/// template's own names.
#[test]
fn the_perception_exercises_over_ipc_answer_the_frontend_shape() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let app = mock_exercise_app(folder.path());
    let webview = mock_webview(&app);

    let exercises = invoke(&webview, "perception_exercises", json!({}))
        .expect("the exercises answer");
    let exercises = exercises.as_array().expect("the exercises are an array");
    assert!(
        exercises.len() >= 3,
        "the app ships one exercise per perception kind, got {}",
        exercises.len()
    );

    let exercise = &exercises[0];
    assert!(
        exercise["id"]
            .as_str()
            .is_some_and(|id| id.starts_with("en.perception.")),
        "the exercise names itself: {exercise}"
    );
    assert!(
        exercise["kind"].as_str().is_some_and(|kind| matches!(
            kind,
            "minimal_pair" | "pronunciation_choice" | "prosody_choice"
        )),
        "the kind is one of the template's: {exercise}"
    );
    assert_eq!(exercise["scoring"]["kind"], "choice_accuracy");
    assert_eq!(
        exercise["scoring"]["intoScorecard"], false,
        "a perception exercise never writes to the scorecard"
    );

    let item = &exercise["items"][0];
    assert!(item["id"].as_str().is_some(), "the item names itself: {item}");
    assert!(item["prompt"].as_str().is_some(), "the item has a prompt: {item}");
    assert!(
        item["stimulusOptions"].is_array(),
        "the answer key is camelCase: {item}"
    );
    assert!(item["stimuli"].is_array(), "the item has stimuli: {item}");
    assert!(item["options"].is_array(), "the item has options: {item}");

    let stimulus = &item["stimuli"][0];
    assert!(
        stimulus["kind"]
            .as_str()
            .is_some_and(|kind| matches!(kind, "text" | "ipa")),
        "the stimulus says how it is written: {stimulus}"
    );
    assert!(stimulus["value"].as_str().is_some(), "the stimulus has a value");
    assert!(stimulus["body"].as_str().is_some(), "the stimulus has a body");

    let option = &item["options"][0];
    assert!(option["id"].as_str().is_some(), "the option names itself: {option}");
    assert!(option["label"].as_str().is_some(), "the option has a label");
    assert!(option["ipa"].as_str().is_some(), "the option has an IPA");
}

/// A stimulus is played over IPC, whichever kind it is, and comes back as a track.
#[test]
fn a_stimulus_over_ipc_answers_a_track() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let app = mock_exercise_app(folder.path());
    let webview = mock_webview(&app);

    let track = invoke(
        &webview,
        "stimulus_trajectory",
        json!({ "kind": "ipa", "value": "ʃˈɪp", "body": "male" }),
    )
    .expect("the stimulus answers");

    assert_eq!(track["sampleRate"], 48_000, "the track is at the engine's rate");
    assert!(
        track["frames"]
            .as_array()
            .is_some_and(|frames| !frames.is_empty()),
        "the track carries frames: {track}"
    );
    assert!(
        track["samples"]
            .as_array()
            .is_some_and(|samples| !samples.is_empty()),
        "the track carries audio"
    );

    let error = invoke(
        &webview,
        "stimulus_trajectory",
        json!({ "kind": "song", "value": "right", "body": "male" }),
    )
    .expect_err("an unknown kind is an error");
    assert!(error.is_string(), "the error is a string: {error}");
}

/// THE BODY COMES IN EITHER WAY OVER IPC: a preset name, or the two weights of a body between
/// the presets. An unknown name is an error, not a fallback to the male body.
#[test]
fn a_body_over_ipc_may_be_named_or_mixed() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let app = mock_exercise_app(folder.path());
    let webview = mock_webview(&app);

    let named = invoke(
        &webview,
        "stimulus_trajectory",
        json!({ "kind": "ipa", "value": "ʃˈɪp", "body": "female" }),
    )
    .expect("the named body answers");
    assert!(
        named["samples"]
            .as_array()
            .is_some_and(|samples| !samples.is_empty()),
        "the named body's track carries audio"
    );

    let mixed = invoke(
        &webview,
        "stimulus_trajectory",
        json!({
            "kind": "ipa",
            "value": "ʃˈɪp",
            "body": { "female": 0.5, "child": 0.2 }
        }),
    )
    .expect("the mixed body answers");
    assert_eq!(
        mixed["spec"]["body"]["female"], serde_json::json!(0.5),
        "the track's spec says the body it was planned for"
    );
    assert_eq!(mixed["spec"]["body"]["child"], serde_json::json!(0.2));

    let error = invoke(
        &webview,
        "stimulus_trajectory",
        json!({ "kind": "ipa", "value": "ʃˈɪp", "body": "giant" }),
    )
    .expect_err("an unknown body is an error");
    assert!(error.is_string(), "the error is a string: {error}");
    let message = error.as_str().unwrap_or_default();
    assert!(
        message.contains("unknown body"),
        "the error names the unknown body: {message}"
    );

    let error = invoke(
        &webview,
        "stimulus_trajectory",
        json!({
            "kind": "ipa",
            "value": "ʃˈɪp",
            "body": { "female": 1.5, "child": 0.0 }
        }),
    )
    .expect_err("a weight out of range is an error");
    assert!(error.is_string(), "the error is a string: {error}");
}

/// A run is scored and recorded over IPC: the client sends the exercise and the answers, and the
/// core answers with the run it scored.
#[test]
fn a_session_over_ipc_is_recorded_and_read_back() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let app = mock_exercise_app(folder.path());
    let webview = mock_webview(&app);

    let exercises = invoke(&webview, "perception_exercises", json!({}))
        .expect("the exercises answer");
    let exercise = &exercises.as_array().expect("an array")[0];
    let answers: Vec<Value> = exercise["items"]
        .as_array()
        .expect("the items are an array")
        .iter()
        .map(|item| {
            json!({
                "itemId": item["id"],
                "play": 0,
                "choice": item["stimulusOptions"][0]
            })
        })
        .collect();
    let item_count = answers.len();

    let run = invoke(
        &webview,
        "record_exercise_session",
        json!({ "exercise": exercise, "answers": answers }),
    )
    .expect("the run is recorded");

    assert_eq!(run["template"], "perception", "the run names its template");
    assert_eq!(run["kind"], exercise["kind"], "the run names its kind");
    assert_eq!(run["exerciseId"], exercise["id"], "the run names its exercise");
    assert_eq!(run["correct"], item_count, "the core scored every answer");
    assert_eq!(run["total"], item_count);
    assert_eq!(run["accuracy"], 1.0, "every answer was right");
    assert!(run["at"].as_str().is_some(), "the run is stamped");

    let sessions = invoke(&webview, "list_exercise_sessions", json!({ "limit": 10 }))
        .expect("the sessions are listed");
    let sessions = sessions.as_array().expect("the sessions are an array");
    assert_eq!(sessions.len(), 1, "the session is listed");
    let session = &sessions[0];
    assert_eq!(session["template"], "perception", "the template is named");
    assert_eq!(session["kind"], exercise["kind"], "the kind is named");
    assert_eq!(session["exerciseId"], exercise["id"], "the exercise is named");
    assert_eq!(
        session["result"]["correct"], item_count,
        "the result comes back as it was scored"
    );
    assert_eq!(
        session["parameters"]["id"], exercise["id"],
        "the exercise is stored as the parameters"
    );
    assert!(session["at"].as_str().is_some(), "the session is stamped");
    assert!(
        session.get("exercise_id").is_none(),
        "the row has no snake_case key: {session}"
    );
}

/// A wrong answer is scored wrong: the run the core returns is the score of what the learner
/// chose, not of what the key says.
#[test]
fn a_wrong_answer_over_ipc_is_scored_wrong() {
    let folder = tempfile::tempdir().expect("a temporary folder");
    let app = mock_exercise_app(folder.path());
    let webview = mock_webview(&app);

    let exercises = invoke(&webview, "perception_exercises", json!({}))
        .expect("the exercises answer");
    let exercise = &exercises.as_array().expect("an array")[0];
    let answers: Vec<Value> = exercise["items"]
        .as_array()
        .expect("the items are an array")
        .iter()
        .map(|item| {
            let right = item["stimulusOptions"][0].as_u64().unwrap_or(0) as usize;
            let wrong = if right == 0 { 1 } else { 0 };
            json!({ "itemId": item["id"], "play": 0, "choice": wrong })
        })
        .collect();

    let run = invoke(
        &webview,
        "record_exercise_session",
        json!({ "exercise": exercise, "answers": answers }),
    )
    .expect("the run is recorded");

    assert_eq!(run["correct"], 0, "every answer was wrong: {run}");
    assert_eq!(run["accuracy"], 0.0);
    assert_eq!(run["items"][0]["correct"], false);
}

/// The mock app for the measurement, with the measurement's own command registered.
fn mock_measure_app() -> tauri::App<tauri::test::MockRuntime> {
    tauri::test::mock_builder()
        .invoke_handler(tauri::generate_handler![crate::measure_attempt])
        .build(tauri::test::mock_context(tauri::test::noop_assets()))
        .expect("the mock app builds")
}

/// A synthetic capture of one vowel with a silence around it, as base64 of little-endian f32 —
/// the shape the client hands the measurement over in.
///
/// IT IS BUILT BY HAND: a pulse train through two resonators, at the formants of the vowel, so
/// the capture carries a vowel the measurement can find.
fn synthetic_capture() -> String {
    let sr = 16_000f64;
    let n = (0.4 * sr).round() as usize;
    let period = (sr / 220.0).round() as usize;
    let bands = [(623.0f64, 70.0f64, 1.0f64), (1714.0, 110.0, 0.8)];
    let mut states = [[0.0f64; 2]; 2];
    let mut samples: Vec<f32> = vec![0.0; (0.2 * sr).round() as usize];
    for i in 0..n {
        let excitation = if i % period == 0 { 1.0 } else { 0.0 };
        let mut value = 0.0;
        for (k, (freq, bandwidth, gain)) in bands.iter().enumerate() {
            let r = (-std::f64::consts::PI * bandwidth / sr).exp();
            let theta = 2.0 * std::f64::consts::PI * freq / sr;
            let b = 2.0 * r * theta.cos();
            let c = -r * r;
            let y = excitation + b * states[k][0] + c * states[k][1];
            states[k][1] = states[k][0];
            states[k][0] = y;
            value += gain * y;
        }
        samples.push(value as f32);
    }
    let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs())).max(1e-9);
    let mut samples: Vec<f32> = samples.iter().map(|s| s / peak * 0.5).collect();
    samples.extend(vec![0.0; (0.2 * sr).round() as usize]);
    let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
    drill_core::measure::encode_base64(&bytes)
}

/// THE MEASUREMENT OVER IPC ANSWERS THE FRONTEND'S SHAPE: the camelCase keys the TypeScript
/// contract declares, and the numbers the drill draws.
#[test]
fn a_measurement_over_ipc_answers_the_frontend_shape() {
    let app = mock_measure_app();
    let webview = mock_webview(&app);

    let measurement = invoke(
        &webview,
        "measure_attempt",
        json!({
            "samples": synthetic_capture(),
            "sampleRate": 16_000,
            "word": "bad",
            "body": "male",
        }),
    )
    .expect("the measurement answers");

    assert!(measurement.is_object(), "the answer is an object: {measurement}");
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
        assert!(
            measurement.get(key).is_some(),
            "the answer must have {key}: {measurement}"
        );
    }

    let phones = measurement["phones"]
        .as_array()
        .unwrap_or_else(|| panic!("phones is an array: {measurement}"));
    assert_eq!(phones.len(), 3, "the word has three phones: {phones:?}");
    for phone in phones {
        assert!(
            phone["ipa"].as_str().is_some(),
            "the phone names its IPA: {phone}"
        );
        assert!(
            phone["kind"].as_str().is_some(),
            "the phone names its kind: {phone}"
        );
        assert!(
            phone.get("measured").is_some(),
            "the phone carries its measurement: {phone}"
        );
        assert!(
            phone.get("durationS").is_some(),
            "the phone carries its duration: {phone}"
        );
    }

    // THE VOWEL WAS MEASURED: the capture carries a vowel, and the measurement found it.
    let vowel = &phones[1];
    assert_eq!(vowel["ipa"], "æ", "the middle phone is the vowel: {vowel}");
    let f1 = vowel["measured"]["f1"].as_f64().expect("F1 was measured");
    let f2 = vowel["measured"]["f2"].as_f64().expect("F2 was measured");
    assert!(
        (f1 - 623.0).abs() < 623.0 * 0.2,
        "F1 must be near the vowel's: {f1}"
    );
    assert!(
        (f2 - 1714.0).abs() < 1714.0 * 0.2,
        "F2 must be near the vowel's: {f2}"
    );
    assert!(!vowel["off"].as_bool().expect("the phone is flagged"), "the vowel is the right one");
    assert!(
        measurement["reason"].is_null(),
        "the attempt was measured: {measurement}"
    );
    assert_eq!(
        measurement["heardIpa"], measurement["targetIpa"],
        "the learner said the target's own vowel: {measurement}"
    );

    assert!(
        measurement["heardIpa"].as_str().is_some(),
        "the reading is there: {measurement}"
    );
    assert!(
        measurement["samples"].as_str().is_some(),
        "the trimmed audio comes back: {measurement}"
    );
}

/// A CAPTURE THAT IS NOT BASE64 IS AN ERROR OVER IPC, NOT A PANIC.
#[test]
fn a_capture_that_is_not_base64_is_an_error_over_ipc() {
    let app = mock_measure_app();
    let webview = mock_webview(&app);

    let error = invoke(
        &webview,
        "measure_attempt",
        json!({
            "samples": "not base64!",
            "sampleRate": 16_000,
            "word": "about",
            "body": "female",
        }),
    )
    .expect_err("a capture that is not base64 is an error");

    assert!(error.is_string(), "the error is a string: {error}");
}

/// THE ARGUMENT NAMES ARE CAMEL CASE: the Rust argument is `sample_rate`; the frontend sends
/// `sampleRate`, and only that.
#[test]
fn the_measurement_argument_names_are_camel_case() {
    let app = mock_measure_app();
    let webview = mock_webview(&app);

    let error = invoke(
        &webview,
        "measure_attempt",
        json!({
            "samples": synthetic_capture(),
            "sample_rate": 16_000,
            "word": "about",
            "body": "female",
        }),
    )
    .expect_err("the snake_case argument name is not accepted");
    assert!(error.is_string(), "the error is a string: {error}");
}
