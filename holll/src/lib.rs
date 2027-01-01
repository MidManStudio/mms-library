// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/lib.rs"
// ============================================================================
//! Holll: a two-player board game about getting pieces into a center hole.

#![deny(unsafe_code)]

pub mod anim;
pub mod app;
mod input;
pub mod net;
mod rendering;
pub mod simulation;
pub mod ui;

pub use app::run;
