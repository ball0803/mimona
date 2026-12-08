//! The module's state: the answer buffer, the dictionary, and the airway models.
//!
//! WHY IT IS THREAD-LOCAL: the module is the browser's engine, and a browser tab has one thread.
//! The state is per-thread so that the module needs no synchronisation at all — and so that the
//! host-side tests, which run on many threads, do not share a dictionary or a set of airway
//! models with each other.

use std::cell::RefCell;

use drill_core::dictionary::Dictionary;
use drill_core::geometry::GeometryState;
use serde_json::Value;

thread_local! {
    /// the answer of the last call, read with `drill_result_ptr` and `drill_result_len`
    static RESULT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    /// the dictionary this module speaks with, once one has been handed to it
    static DICTIONARY: RefCell<Option<&'static Dictionary>> = const { RefCell::new(None) };
    /// the airway models the frontend draws from; the ids are handed out by the core and are
    /// never reused
    static GEOMETRY: RefCell<GeometryState> = RefCell::new(GeometryState::new());
    /// the neutral articulation, as JSON — kept because the frontend asks for a frame every time
    /// the mouth moves, and the catalogue is not cheap to read
    static NEUTRAL: RefCell<Option<Value>> = const { RefCell::new(None) };
}

/// Put the answer of a call in the result buffer, replacing the last one.
///
/// WHY A REPLACEMENT AND NOT AN APPEND: the answer is read as one piece, after the call, and the
/// next call replaces it — a buffer that grew would leave the client reading the tail of an old
/// answer.
pub fn set_result(bytes: Vec<u8>) {
    RESULT.with(|result| *result.borrow_mut() = bytes);
}

/// The pointer to the result buffer's bytes, or null when there is no answer.
pub fn result_ptr() -> *const u8 {
    RESULT.with(|result| {
        let bytes = result.borrow();
        if bytes.is_empty() {
            return std::ptr::null();
        }
        bytes.as_ptr()
    })
}

/// The result buffer's length in bytes.
pub fn result_len() -> usize {
    RESULT.with(|result| result.borrow().len())
}

/// The dictionary this module speaks with.
///
/// THE MESSAGE IS THE CORE'S: the core has its own words for a missing dictionary, and the
/// learner-visible message should be the same one the app gives.
pub fn dictionary() -> Result<&'static Dictionary, String> {
    let installed = DICTIONARY.with(|slot| {
        let slot = slot.borrow();
        match *slot {
            Some(dictionary) => Some(dictionary),
            None => None,
        }
    });
    installed.ok_or_else(|| "no CMU dictionary is installed".to_string())
}

/// Remember the dictionary this module speaks with.
pub fn set_dictionary(dictionary: Option<&'static Dictionary>) {
    DICTIONARY.with(|slot| *slot.borrow_mut() = dictionary);
}

/// The airway models the frontend draws from, for as long as the caller needs them.
///
/// WHY A CLOSURE AND NOT A BORROW: the models live in a thread-local, and a borrow of it cannot
/// outlive the closure that reaches it — so the work is done inside.
pub fn with_geometry<T>(work: impl FnOnce(&mut GeometryState) -> T) -> T {
    GEOMETRY.with(|geometry| work(&mut geometry.borrow_mut()))
}

/// The neutral articulation, as JSON: the one every articulation starts from.
///
/// WHY AS JSON: the adapter depends on the core, not on the engine under it, so the core's
/// articulation type cannot be named here — and the neutral one is the core's own, read from the
/// catalogue.
pub fn neutral() -> Result<Value, String> {
    NEUTRAL.with(|neutral| {
        if let Some(value) = neutral.borrow().as_ref() {
            return Ok(value.clone());
        }
        let value = serde_json::to_value(drill_core::catalog::catalog()?.neutral)
            .map_err(|e| e.to_string())?;
        *neutral.borrow_mut() = Some(value.clone());
        Ok(value)
    })
}
