//! The drill's engine-facing core: the target contract, the trajectory, the geometry, the
//! catalogue and the exercise runtime.
//!
//! WHY IT IS ITS OWN CRATE: the same engine has to run in two places — the Tauri app, and a
//! browser preview compiled to WebAssembly — and a preview that replays dumped fixtures is not
//! the engine: it moves the body but steps the voice between three calibrated bodies. So the
//! engine-facing Rust lives here, with no Tauri and no filesystem, and both hosts call it.
//!
//! WHAT THAT MEANS HERE: the crate depends on the vendored Chimera core and on nothing else that
//! belongs to a host. It never reads a file — the CMU dictionary is handed to it as bytes — and it
//! never touches SQLite. The Tauri crate is the thin wrapper: it loads the dictionary from disk
//! once, keeps the learner store, and serves the same commands over IPC as it always did.
//!
//! THE DICTIONARY: a word is planned through the CMU dictionary, so the host reads it and hands
//! it over — `dictionary::Dictionary::from_gzip` inflates the compressed dictionary in memory, and
//! the functions that plan a word take it as an argument. Two of the core's own functions cannot
//! take it as one — the held phone and the shipped exercise content — so the host also installs
//! it with `dictionary::install`, and they read the installed one.

pub mod catalog;
pub mod dictionary;
pub mod exercise;
pub mod geometry;
pub mod import;
pub mod measure;
pub mod target;
pub mod trajectory;

/// The body's continuous mix: the two weights that place a body between the three calibrated
/// bodies. Re-exported here so a caller needs one import for the whole core.
pub use chimera::anatomy::human::BodyMix;
