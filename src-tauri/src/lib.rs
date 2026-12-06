//! The Tauri commands and the app entry point.

mod catalog;
mod geometry;
mod scorecard;
mod store;
mod target;
mod trajectory;

#[cfg(test)]
mod fixtures;

#[cfg(test)]
mod ipc_tests;

use std::sync::Mutex;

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

/// Plan a word: the phoneme timeline and each phoneme's parameters, without audio.
#[tauri::command]
fn plan_target(word: String, body: String) -> Result<target::TargetSpec, String> {
    target::plan(&word, &body)
}

/// Plan a word and render it to 48 kHz mono samples.
#[tauri::command]
fn render_target(word: String, body: String) -> Result<RenderedTarget, String> {
    let rendered = target::render(&word, &body)?;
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
            catalog::catalog,
            trajectory::word_trajectory,
            trajectory::word_sustain,
            geometry::airway_model,
            geometry::airway_frame,
            geometry::airway_areas,
            geometry::airway_transfer,
            geometry::drop_airway_model,
            store::record_attempt,
            store::list_attempts,
            store::attempt_phones,
            store::phone_progress
        ])
        .run(tauri::generate_context!())
        .expect("error while running the Phoneme Coach application");
}
