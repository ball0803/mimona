//! The commands the browser asks for.
//!
//! THEY ARE THE APP'S COMMANDS, WITH THE APP'S NAMES: the drill cannot tell whether it is talking
//! to the app's Tauri bridge or to this adapter, so both answer the same call with the same
//! arguments and the same shapes.

use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::{Value, json};

use drill_core::catalog;
use drill_core::exercise::{self, PerceptionAnswer, PerceptionExercise};
use drill_core::measure;
use drill_core::target::{self, BodyArg};
use drill_core::trajectory;

use crate::dictionary;
use crate::sessions;
use crate::state;

/// The sample rate the engine runs at, and the one the app answers with.
const SAMPLE_RATE: f64 = 48_000.0;

/// How long a held phone is held, when the caller does not say.
const HOLD_SECONDS: f64 = 2.0;

/// How many sessions a list returns, when the caller does not say.
const SESSION_LIMIT: usize = 5;

/// The command the request names, and its answer.
///
/// The answer is the command's own value, or an error message. Nothing here panics: every failure
/// the core reports comes back as the core's own words, so the learner sees the same message the
/// app shows.
pub fn dispatch(request: &str) -> Result<Value, String> {
    let request: Value =
        serde_json::from_str(request).map_err(|e| format!("the request is not JSON: {e}"))?;
    let name = request
        .get("fn")
        .and_then(Value::as_str)
        .ok_or_else(|| "the request names no command".to_string())?;
    match name {
        "dictionary_load" => load_dictionary(&request),
        "catalog" => to_value(&catalog::catalog()?),
        "plan_target" => plan_target(&request),
        "render_target" => render_target(&request),
        "word_trajectory" => word_trajectory(&request),
        "word_sustain" => word_sustain(&request),
        "measure_attempt" => measure_attempt(&request),
        "stimulus_trajectory" => stimulus_trajectory(&request),
        "perception_exercises" => to_value(&exercise::perception_exercises()?),
        "record_exercise_session" => record_exercise_session(&request),
        "list_exercise_sessions" => list_exercise_sessions(&request),
        "airway_model" => airway_model(&request),
        "airway_frame" => airway_frame(&request),
        "airway_areas" => airway_areas(&request),
        "airway_transfer" => airway_transfer(&request),
        "drop_airway_model" => drop_airway_model(&request),
        other => Err(format!("unknown command {other:?}")),
    }
}

/// The dictionary the module speaks with.
fn load_dictionary(request: &Value) -> Result<Value, String> {
    let text: String = arg(request, "text")?;
    dictionary::install(&text)?;
    Ok(json!({}))
}

/// A word planned for a body: the phoneme timeline and the parameters for each phoneme.
fn plan_target(request: &Value) -> Result<Value, String> {
    let word: String = arg(request, "word")?;
    let body = body(request)?;
    to_value(&target::plan(&word, body.mix(), state::dictionary()?)?)
}

/// A word planned and rendered for a body: the plan and the audio.
fn render_target(request: &Value) -> Result<Value, String> {
    let word: String = arg(request, "word")?;
    let body = body(request)?;
    to_value(&target::render(&word, body.mix(), state::dictionary()?)?)
}

/// A word rendered as a track: the audio, and the mouth that made it.
fn word_trajectory(request: &Value) -> Result<Value, String> {
    let word: String = arg(request, "word")?;
    let body = body(request)?;
    let rate = rate(request)?;
    to_value(&trajectory::trajectory(
        &word,
        body.mix(),
        rate,
        state::dictionary()?,
    )?)
}

/// One phone of a word, held open: the constant sound of that position.
fn word_sustain(request: &Value) -> Result<Value, String> {
    let word: String = arg(request, "word")?;
    let body = body(request)?;
    let phone_index = optional_arg::<usize>(request, "phoneIndex")?.unwrap_or(0);
    let seconds = optional_arg::<f64>(request, "seconds")?.unwrap_or(HOLD_SECONDS);
    // THE HELD PHONE READS THE CORE'S INSTALLED DICTIONARY: it cannot take one as an argument, so
    // the core's own message is what says whether there is one.
    state::dictionary()?;
    to_value(&target::sustain_phone(
        &word,
        body.mix(),
        phone_index,
        seconds,
    )?)
}

/// Measure the learner's own voice against the plan for the word.
///
/// THE SAME CALL THE APP MAKES: the browser preview and the app both ask the core to measure the
/// capture, so the numbers the drill draws are the same numbers in both.
fn measure_attempt(request: &Value) -> Result<Value, String> {
    let samples: String = arg(request, "samples")?;
    let sample_rate: u32 = arg(request, "sampleRate")?;
    let word: String = arg(request, "word")?;
    let body = body(request)?;
    to_value(&measure::measure_attempt(
        &samples,
        sample_rate,
        &word,
        body.mix(),
        state::dictionary()?,
    )?)
}

/// A stimulus of either kind, rendered as a track: the audio, and the mouth that made it.
///
/// THE KIND IS NAMED, NOT GUESSED: a stimulus is either a word spoken through the dictionary or an
/// explicit IPA, and a lesson that meant one and got the other would hear the wrong word.
fn stimulus_trajectory(request: &Value) -> Result<Value, String> {
    let kind: String = arg(request, "kind")?;
    let value: String = arg(request, "value")?;
    let body = body(request)?;
    let rate = rate(request)?;
    match kind.as_str() {
        // "word" is the adapter's own name for the dictionary's path; "text" is the name the
        // shipped content gives a stimulus, and the client sends the content's own name.
        "word" | "text" => to_value(&trajectory::trajectory(
            &value,
            body.mix(),
            rate,
            state::dictionary()?,
        )?),
        "ipa" => to_value(&trajectory::ipa_trajectory(&value, body.mix(), rate)?),
        other => Err(format!("unknown stimulus kind {other:?}; have word, ipa")),
    }
}

/// Score a run of a perception exercise and record it as a session.
fn record_exercise_session(request: &Value) -> Result<Value, String> {
    let exercise: PerceptionExercise = arg(request, "exercise")?;
    let answers: Vec<PerceptionAnswer> = arg(request, "answers")?;
    let (session, run) = sessions::record(&exercise, &answers)?;
    let mut value = to_value(&session)?;
    // THE RUN RIDES ALONG WITH THE SESSION: the session is what is stored, but the client reads
    // the run's own fields (how many were right, the accuracy) off the answer, so they are
    // carried alongside the session's own fields.
    if let Some(session) = value.as_object_mut() {
        if let Ok(run) = to_value(&run) {
            if let Some(run) = run.as_object() {
                for (key, value) in run {
                    session.entry(key.clone()).or_insert_with(|| value.clone());
                }
            }
        }
    }
    Ok(value)
}

/// The recorded sessions, newest first.
fn list_exercise_sessions(request: &Value) -> Result<Value, String> {
    let limit = optional_arg::<u64>(request, "limit")?.unwrap_or(SESSION_LIMIT as u64);
    if limit == 0 {
        return Err("the session limit must be a positive number, got 0".to_string());
    }
    to_value(&sessions::list(limit as usize))
}

/// An airway model for a body: the numbers the frontend needs to draw the tract.
fn airway_model(request: &Value) -> Result<Value, String> {
    let body = body(request)?;
    let sample_rate = optional_arg::<f64>(request, "sampleRate")?.unwrap_or(SAMPLE_RATE);
    state::with_geometry(|geometry| to_value(&geometry.create(body.mix(), sample_rate)?))
}

/// The tract frame for an articulation: the outlines the frontend draws.
fn airway_frame(request: &Value) -> Result<Value, String> {
    let model_id = model_id(request)?;
    let artic = articulation(request)?;
    state::with_geometry(|geometry| to_value(&geometry.frame(model_id, artic)?))
}

/// The tract's area function for an articulation: the constrictions and their lengths.
fn airway_areas(request: &Value) -> Result<Value, String> {
    let model_id = model_id(request)?;
    let artic = articulation(request)?;
    state::with_geometry(|geometry| to_value(&geometry.areas(model_id, artic)?))
}

/// The vocal-tract transfer function for an articulation, and its formant peaks.
fn airway_transfer(request: &Value) -> Result<Value, String> {
    let model_id = model_id(request)?;
    let artic = articulation(request)?;
    state::with_geometry(|geometry| to_value(&geometry.transfer(model_id, artic)?))
}

/// Release a model: its id is invalid afterwards.
fn drop_airway_model(request: &Value) -> Result<Value, String> {
    let model_id = model_id(request)?;
    state::with_geometry(|geometry| geometry.release(model_id))?;
    Ok(json!({}))
}

/// The body the caller named or mixed.
fn body(request: &Value) -> Result<BodyArg, String> {
    arg(request, "body")
}

/// The speaking rate, which defaults to the engine's own.
fn rate(request: &Value) -> Result<f64, String> {
    let rate = optional_arg::<f64>(request, "rate")?.unwrap_or(1.0);
    if !rate.is_finite() || rate <= 0.0 {
        return Err(format!(
            "the speaking rate must be a positive number, got {rate:?}"
        ));
    }
    Ok(rate)
}

/// The airway model's id.
fn model_id(request: &Value) -> Result<u64, String> {
    arg(request, "modelId")
}

/// The articulation the caller named, over the neutral one.
///
/// WHY IT IS MERGED OVER THE NEUTRAL ARTICULATION: the caller names the articulators it moves and
/// leaves the rest where they are, and the neutral articulation is where every articulation
/// starts from.
///
/// WHY IT GOES THROUGH JSON: the adapter depends on the core, not on the engine under it, so the
/// core's articulation type cannot be named here. The neutral articulation is read from the
/// catalogue — the core's own neutral one — and the caller's values are merged over it, so the
/// core reads back exactly the articulation that was asked for.
fn articulation<T: Serialize + DeserializeOwned>(request: &Value) -> Result<T, String> {
    let given = request.get("artic").cloned().unwrap_or(Value::Null);
    let mut merged = neutral()?;
    if let (Some(merged), Some(given)) = (merged.as_object_mut(), given.as_object()) {
        for (key, value) in given {
            merged.insert(key.clone(), value.clone());
        }
    }
    serde_json::from_value(merged).map_err(|e| format!("artic: {e}"))
}

/// The neutral articulation, as JSON: the one every articulation starts from.
///
/// IT IS CACHED: the frontend asks for a frame every time the mouth moves, and the catalogue is
/// read once per thread.
fn neutral() -> Result<Value, String> {
    state::neutral()
}

/// An argument of the request, read by name.
fn arg<T: DeserializeOwned>(request: &Value, key: &str) -> Result<T, String> {
    serde_json::from_value(request.get(key).cloned().unwrap_or(Value::Null))
        .map_err(|e| format!("{key}: {e}"))
}

/// An argument of the request, read by name, when the caller may leave it out.
fn optional_arg<T: DeserializeOwned>(request: &Value, key: &str) -> Result<Option<T>, String> {
    match request.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(value) => serde_json::from_value(value.clone())
            .map(Some)
            .map_err(|e| format!("{key}: {e}")),
    }
}

/// A value as JSON.
fn to_value<T: Serialize>(value: &T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|e| e.to_string())
}
