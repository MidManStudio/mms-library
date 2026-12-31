// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/sling-worm.md, section "src/lib.rs"
// ============================================================================
//! Sling Worm: portrait vertical slingshot arcade game for Android and desktop.

#![deny(unsafe_code)]

#[cfg(target_os = "android")]
mod android;
mod app;
pub mod config;
mod render;
pub mod rules;
pub mod sim;
pub mod worm;

pub use app::run;
