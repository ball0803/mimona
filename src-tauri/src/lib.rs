//! The Tauri commands and the app entry point.
//!
//! THE ENGINE IS THE CORE'S: the target contract, the trajectory, the geometry, the catalogue and
//! the exercise runtime all live in `drill-core`, which has no Tauri and no filesystem — so the
//! same engine can be compiled to WebAssembly and run in the browser preview. This crate is the
//! thin wrapper: it holds the learner store, the scorecard and the commands, and it owns the one
//! thing the core cannot have — the CMU dictionary, read from disk.

mod catalog;
mod dictionary;
mod dictionary_choices;
mod dictionary_collections;
mod dictionary_import;
mod dictionary_inventory;
mod dictionary_mastery;
mod dictionary_queries;
mod dictionary_rows;
mod dictionary_schedule;
mod dictionary_scorecard;
mod dictionary_writes;
mod exercise;
mod geometry;
mod importer;
mod scorecard;
mod store;
mod trajectory;

#[cfg(test)]
mod ipc_tests;

use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

use drill_core::dictionary::Dictionary;
use drill_core::measure;
use drill_core::target;
use serde::Serialize;
use tauri::Manager;

/// A planned target with its audio.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RenderedTarget {
    pub spec: target::TargetSpec,
    pub samples: Vec<f32>,
    pub sample_rate: u32,
}

/// The CMU dictionary this process speaks with, read from disk once.
static DICTIONARY: OnceLock<Result<Dictionary, String>> = OnceLock::new();

/// The CMU dictionary, loaded once per process.
///
/// THE CORE HAS NO FILESYSTEM: the dictionary is read here and handed to the core, which plans
/// words with it. It is installed in the core as well, because the held phone and the shipped
/// exercise content read the installed one.
pub(crate) fn dictionary() -> Result<&'static Dictionary, String> {
    match DICTIONARY.get_or_init(load_dictionary) {
        Ok(dictionary) => {
            drill_core::dictionary::install(dictionary)?;
            Ok(dictionary)
        }
        Err(e) => Err(e.clone()),
    }
}

/// The CMU dictionary, read from the vendored copy.
fn load_dictionary() -> Result<Dictionary, String> {
    let path = cmudict_path()?;
    let shown = path.display().to_string();
    let gz = std::fs::read(&path).map_err(|e| format!("{shown}: {e}"))?;
    Dictionary::from_gzip(&gz).map_err(|e| format!("{shown}: {e}"))
}

/// Where the CMU dictionary lives: an override, then the vendored copy.
fn cmudict_path() -> Result<PathBuf, String> {
    if let Ok(p) = std::env::var("PHONEME_COACH_CMUDICT") {
        return Ok(PathBuf::from(p));
    }
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../vendor/chimera-vocal-synth/public/data/cmudict.txt.gz");
    if dev.exists() {
        return Ok(dev);
    }
    Err("CMUdict not found: set PHONEME_COACH_CMUDICT to cmudict.txt.gz".to_string())
}

/// Plan a word: the phoneme timeline and each phoneme's parameters, without audio.
#[tauri::command]
fn plan_target(word: String, body: target::BodyArg) -> Result<target::TargetSpec, String> {
    target::plan(&word, body.mix(), dictionary()?)
}

/// Plan a word and render it to 48 kHz mono samples.
#[tauri::command]
fn render_target(word: String, body: target::BodyArg) -> Result<RenderedTarget, String> {
    let rendered = target::render(&word, body.mix(), dictionary()?)?;
    Ok(RenderedTarget {
        spec: rendered.spec,
        samples: rendered.samples,
        sample_rate: rendered.sample_rate,
    })
}

/// The engine's sample rate.
#[tauri::command]
fn sample_rate() -> u32 {
    target::FS as u32
}

/// Measure the learner's own voice against the plan for the word.
///
/// THE CAPTURE COMES IN AS BASE64: the bytes are little-endian f32 samples, and the measurement
/// hands back the trimmed audio in the same shape, so the clip the learner hears is exactly the
/// audio that was measured.
#[tauri::command]
fn measure_attempt(
    samples: String,
    sample_rate: u32,
    word: String,
    body: target::BodyArg,
) -> Result<measure::AttemptMeasurement, String> {
    measure::measure_attempt(&samples, sample_rate, &word, body.mix(), dictionary()?)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Mutex::new(geometry::GeometryState::new()))
        .setup(|app| {
            let root = app.path().app_data_dir()?;
            app.manage(store::Store::new(root));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            plan_target,
            render_target,
            sample_rate,
            measure_attempt,
            catalog::catalog,
            trajectory::word_trajectory,
            trajectory::word_sustain,
            trajectory::stimulus_trajectory,
            exercise::perception_exercises,
            geometry::airway_model,
            geometry::airway_frame,
            geometry::airway_areas,
            geometry::airway_transfer,
            geometry::drop_airway_model,
            store::record_attempt,
            store::list_attempts,
            store::attempt_phones,
            store::phone_progress,
            store::record_exercise_session,
            store::list_exercise_sessions,
            dictionary::save_word,
            dictionary::list_words,
            dictionary::word_record,
            dictionary::practice_collections,
            dictionary::recurring_phones,
            dictionary::schedule_word,
            dictionary::due_words,
            dictionary::link_attempt,
            dictionary::delete_import,
            dictionary_choices::pending_import_choices,
            dictionary_choices::confirm_import_choice,
            importer::import_dictionary,
            importer::dictionary_importers
        ])
        .run(tauri::generate_context!())
        .expect("error while running the Phoneme Coach application");
}
