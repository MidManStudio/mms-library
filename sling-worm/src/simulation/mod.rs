// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/sling-worm.md, section "src/simulation/mod.rs"
// ============================================================================
//! Pure fixed-step game simulation decoupled from rendering and platform I/O.

pub mod sim;

pub use sim::*;
