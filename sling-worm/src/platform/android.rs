// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/sling-worm.md, section "src/platform/android.rs"
// ============================================================================
//! NativeActivity entry points for Raylib's Android backend.

#![allow(unsafe_code)]

use std::ffi::{c_char, c_int, c_void};

extern "C" {
    // The NDK glue's entry point, renamed by build.rs.
    fn sling_worm_native_activity_on_create(
        activity: *mut c_void,
        saved_state: *mut c_void,
        saved_state_size: usize,
    );
}

/// Forwards to the native app glue. Exported from Rust so the symbol survives linking.
///
/// # Safety
/// Only Android may call this, with the pointers it owns.
#[no_mangle]
pub unsafe extern "C" fn ANativeActivity_onCreate(
    activity: *mut c_void,
    saved_state: *mut c_void,
    saved_state_size: usize,
) {
    sling_worm_native_activity_on_create(activity, saved_state, saved_state_size);
}

#[no_mangle]
pub extern "C" fn main(_argc: c_int, _argv: *mut *mut c_char) -> c_int {
    crate::run();
    0
}
