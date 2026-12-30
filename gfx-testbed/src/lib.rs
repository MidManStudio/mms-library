// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/lib.rs"
// ============================================================================
//! A graphics stress test for low-end Android phones.

#![deny(unsafe_code)]

#[cfg(target_os = "android")]
mod android;
mod app;
pub mod config;
mod hud;
pub mod meshing;
mod render;
pub mod settings;
mod shaders;
pub mod world;

pub use app::run;
