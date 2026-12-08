//! The engine's catalogue, served over Tauri.
//!
//! THE NUMBERS ARE THE CORE'S: `drill-core` holds the catalogue — the neutral articulation, the
//! articulator names, the reference vowels and the calibrated vowel table — so the app and the
//! browser preview read the very same ones.

pub use drill_core::catalog::Catalog;

/// The engine's catalogue: the neutral articulation, the articulator names, the reference vowels
/// and the calibrated vowel table.
#[tauri::command]
pub fn catalog() -> Result<Catalog, String> {
    drill_core::catalog::catalog()
}
