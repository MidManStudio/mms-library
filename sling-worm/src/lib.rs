// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/sling-worm.md, section "src/lib.rs"
// ============================================================================
//! Sling Worm: portrait vertical slingshot arcade game for Android and desktop.

#![deny(unsafe_code)]

mod app;
pub mod config;
pub mod physics;
mod platform;
mod rendering;
pub mod rules;
pub mod simulation;

pub use app::run;
