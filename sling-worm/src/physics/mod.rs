// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/sling-worm.md, section "src/physics/mod.rs"
// ============================================================================
//! Soft-body worm Verlet rigging and collision helpers backed by `jiggle_core`.

pub mod worm;

pub use worm::WormRig;
