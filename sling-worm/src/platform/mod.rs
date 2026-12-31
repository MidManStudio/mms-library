// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/sling-worm.md, section "src/platform/mod.rs"
// ============================================================================
//! Platform-specific entry glue (Android NativeActivity).

#[cfg(target_os = "android")]
mod android;
