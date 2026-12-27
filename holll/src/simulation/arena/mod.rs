// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/mod.rs"
// ============================================================================

//! The 3D duel arena: movement, spells, boost cards, breakable covers, and
//! practice combat without Raylib.

mod aabb;
pub mod cards;
pub mod duel;
mod level;
mod runner;
pub mod spells;
pub mod tuning;
mod vec3;

pub use aabb::Aabb;
pub use cards::{
    DerivedStats, DraftCard, DraftRound, DraftState, StatBonuses, StatCard, StatKind, BOOST_TIERS,
    DRAFT_SECONDS,
};
pub use duel::{
    ActiveBeam, ActiveEffect, ActiveProjectile, ArenaDuel, DuelOutcome, EffectKind, Enemy,
    EnemyKind, ForcePullState, SimEvent,
};
pub use level::{Arena, Block, BlockKind};
pub use runner::{MoveEvent, MoveInput, Runner, RunnerModifiers};
pub use spells::{
    SpellId, SpellSlot, SpellSpec, ALL_SPELLS, PRIMARY_SPELLS, SECONDARY_SPELLS,
};
pub use vec3::Vec3;
