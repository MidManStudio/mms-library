// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/world/mod.rs"
// ============================================================================

//! The arena itself: solid blocks, the ice ring, spell-made ice and water, and
//! the generated layout.

mod aabb;
mod arena;
mod block;
mod features;
mod layout;

pub use aabb::Aabb;
pub use arena::Arena;
pub use block::{Block, BlockKind};
pub use features::{IcePatch, IceRing, Scenery, Surface, WaterOrb};
