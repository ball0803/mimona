//! The vocal-tract geometry and the transfer function the frontend draws, served over Tauri.
//!
//! THE GEOMETRY IS THE CORE'S: `drill-core` holds the airway models and the numbers the tube is
//! drawn from, so the app and the browser preview measure the same tract. This module is the
//! command surface over it, and the state the app keeps the models in.

use std::sync::{Mutex, MutexGuard};

use chimera::anatomy::human::{BodyMix, HumanArtic, HumanFrame};
use drill_core::geometry::{AirwayAreas, AirwayModelInfo, TransferFunction};

pub use drill_core::geometry::GeometryState;

/// The geometry state, locked. A poisoned lock is an error, not a panic.
fn lock(state: &Mutex<GeometryState>) -> Result<MutexGuard<'_, GeometryState>, String> {
    state
        .lock()
        .map_err(|_| "the geometry state is poisoned".to_string())
}

/// Build the airway model for a body at a sample rate, and return its identity.
#[tauri::command]
pub fn airway_model(
    state: tauri::State<'_, Mutex<GeometryState>>,
    body: BodyMix,
    sample_rate: f64,
) -> Result<AirwayModelInfo, String> {
    lock(&state)?.create(body, sample_rate)
}

/// The tract frame for an articulation: the outlines the frontend draws.
#[tauri::command]
pub fn airway_frame(
    state: tauri::State<'_, Mutex<GeometryState>>,
    model_id: u64,
    artic: HumanArtic,
) -> Result<HumanFrame, String> {
    lock(&state)?.frame(model_id, artic)
}

/// The tract's area function for an articulation: the constrictions and their lengths.
#[tauri::command]
pub fn airway_areas(
    state: tauri::State<'_, Mutex<GeometryState>>,
    model_id: u64,
    artic: HumanArtic,
) -> Result<AirwayAreas, String> {
    lock(&state)?.areas(model_id, artic)
}

/// The vocal-tract transfer function for an articulation, and its formant peaks.
#[tauri::command]
pub fn airway_transfer(
    state: tauri::State<'_, Mutex<GeometryState>>,
    model_id: u64,
    artic: HumanArtic,
) -> Result<TransferFunction, String> {
    lock(&state)?.transfer(model_id, artic)
}

/// Release a model. Its id is invalid afterwards.
#[tauri::command]
pub fn drop_airway_model(
    state: tauri::State<'_, Mutex<GeometryState>>,
    model_id: u64,
) -> Result<(), String> {
    lock(&state)?.release(model_id)
}
