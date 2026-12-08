//! The exercise runtime's perception template, served over Tauri.
//!
//! THE CONTENT AND THE RULE ARE THE CORE'S: `drill-core` holds the shipped perception content
//! and the pure scoring rule, so the app and the browser preview offer the same exercises and
//! score them the same way.

pub use drill_core::exercise::{
    now_rfc3339, score, ExerciseSession, PerceptionAnswer, PerceptionExercise, PerceptionRun,
    Template,
};

/// The perception exercises this app ships.
///
/// THE DICTIONARY IS LOADED FIRST: the shipped content is checked against the engine when it is
/// parsed, and a word is planned through the dictionary — so the content cannot be read before
/// the dictionary is there.
#[tauri::command]
pub fn perception_exercises() -> Result<Vec<PerceptionExercise>, String> {
    crate::dictionary()?;
    drill_core::exercise::perception_exercises()
}
