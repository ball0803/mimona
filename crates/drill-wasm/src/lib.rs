//! The drill's engine, in the browser: `drill-core` compiled to WebAssembly, behind a raw C ABI.
//!
//! WHY THIS EXISTS: the browser preview used to replay the engine's dumped renders, and only the
//! three calibrated bodies had been dumped. A body between two of them could therefore only be
//! answered with the nearest one's renders — the body triangle moved the body while the voice
//! stepped between three voices. The engine has no such gap: it blends the three bodies
//! continuously. So the browser runs the drill's *own* core, and what the preview renders is what
//! the app renders, body for body.
//!
//! THE BOUNDARY IS A C ABI, not wasm-bindgen: the core is a plain Rust crate with no host in it,
//! so the adapter speaks the same convention the vendored Chimera browser crate uses — the client
//! allocates a buffer in the module's memory, writes a JSON request into it, calls, and reads the
//! JSON answer out of the module's result buffer.
//!
//! THE REQUEST IS ONE OBJECT: `{"fn": "<command>", ...args}` — the command's name and its
//! arguments in one piece, because the arguments are named by the command and the client already
//! speaks that shape. The answer is the command's own value, or `{"error": "<message>"}` when the
//! command failed, and the return code says which it was (0 for an answer, 1 for an error).
//!
//! A PANIC IS AN ERROR, NOT A DEATH: the module is a browser's whole engine, so a panic that
//! unwound out of a command would leave the page with a dead engine and no explanation. Every
//! command therefore runs inside a `catch_unwind`, and a panic becomes an ordinary error result.
//! That is also why no profile here sets `panic = "abort"`: unwinding is what the catch needs.
//!
//! BUT THE BROWSER'S TARGET CANNOT UNWIND: `wasm32-unknown-unknown` has the abort panic strategy,
//! and Rust refuses `panic = "unwind"` for it, so there the catch is a safety net that only bites
//! where unwinding exists. The one panic the engine can actually raise in the browser is the
//! clock's — the standard library has no time source on that target — and it is kept away from the
//! module rather than caught: see `crate::scoring`.

mod commands;
mod dictionary;
mod scoring;
mod sessions;
mod state;

#[cfg(test)]
mod tests;

use std::panic::{AssertUnwindSafe, catch_unwind};

use serde_json::json;

/// Allocate `len` bytes in the module's linear memory.
///
/// WHY A RAW POINTER: the client has no way to write into the module's memory other than a
/// pointer into it, and the request it writes is JSON text it built itself. A zero-length request
/// is refused with a null pointer, because there is nothing to write.
///
/// # Safety
/// The returned pointer is valid for `len` bytes and belongs to the caller, who must hand it back
/// to `drill_free` exactly once. The bytes are zeroed.
#[no_mangle]
pub extern "C" fn drill_alloc(len: usize) -> *mut u8 {
    if len == 0 {
        return std::ptr::null_mut();
    }
    let buffer = vec![0u8; len].into_boxed_slice();
    Box::into_raw(buffer) as *mut u8
}

/// Free a buffer the caller allocated with `drill_alloc`.
///
/// # Safety
/// `ptr` must be a pointer returned by `drill_alloc` with the same `len`, and it must not have
/// been freed already.
#[no_mangle]
pub extern "C" fn drill_free(ptr: *mut u8, len: usize) {
    if ptr.is_null() || len == 0 {
        return;
    }
    // SAFETY: the pointer and the length come from `drill_alloc`, which allocated a boxed slice
    // of exactly this length; the slice is dropped once, here, and never used again.
    unsafe { drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len))) };
}

/// Run one command and leave its answer in the module's result buffer.
///
/// The answer is read with `drill_result_ptr` and `drill_result_len` after this returns, and it
/// stays valid until the next call. The request buffer belongs to the caller and is not kept.
///
/// # Safety
/// `ptr..ptr + len` must be readable for `len` bytes — a buffer from `drill_alloc`.
#[no_mangle]
pub extern "C" fn drill_call(ptr: *const u8, len: usize) -> u32 {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        // SAFETY: the caller promises the buffer is readable for `len` bytes.
        let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
        let request = std::str::from_utf8(bytes)
            .map_err(|e| format!("the request is not UTF-8: {e}"))?;
        commands::dispatch(request)
    }));

    let (code, value) = match outcome {
        Ok(Ok(value)) => (0u32, value),
        Ok(Err(message)) => (1u32, json!({ "error": message })),
        Err(_) => (
            1u32,
            json!({ "error": "the engine panicked while answering the request" }),
        ),
    };

    let bytes = serde_json::to_vec(&value).unwrap_or_else(|_| {
        b"{\"error\":\"the answer could not be written as JSON\"}".to_vec()
    });
    state::set_result(bytes);
    code
}

/// The pointer to the result buffer's bytes.
///
/// A null pointer means there is no answer yet — the buffer is empty.
#[no_mangle]
pub extern "C" fn drill_result_ptr() -> *const u8 {
    state::result_ptr()
}

/// The result buffer's length in bytes.
#[no_mangle]
pub extern "C" fn drill_result_len() -> usize {
    state::result_len()
}
