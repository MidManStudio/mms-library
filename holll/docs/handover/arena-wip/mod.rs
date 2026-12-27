// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/mod.rs"
// ============================================================================
//! The duel arena: floating platforms over an abyss and the movement on them.

mod aabb;
mod level;
mod runner;
pub mod tuning;

pub use aabb::Aabb;
pub use level::{Arena, Block, BlockKind};
pub use runner::{MoveEvent, MoveInput, Runner};
