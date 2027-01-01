// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/mod.rs"
// ============================================================================

//! The duel arena: a fast run, slide, vault and dash over floating platforms,
//! with spells on top. Plain numbers only, so it runs in tests with no window.

pub mod cards;
mod combat;
mod movement;
pub mod spells;
mod tuning;
mod world;

pub use cards::*;
pub use combat::*;
pub use movement::{
    facing, find_ledge, Ledge, MoveEvent, MoveInput, Pull, Runner, RunnerModifiers, Vault,
};
pub use spells::*;
pub use tuning::*;
pub use world::{Aabb, Arena, Block, BlockKind, IcePatch, IceRing, Scenery, Surface, WaterOrb};
