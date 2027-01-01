// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/ui/arena.rs"
// ============================================================================

//! Screen layouts and tap areas for the arena duel.

mod hud;
mod screens;

pub use hud::{ArenaHudLayout, Circle, HudButton};
pub use screens::{DraftLayout, PauseLayout, ResultLayout};
