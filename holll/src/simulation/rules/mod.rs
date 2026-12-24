// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/simulation.md, section "src/simulation/rules/mod.rs"
// ============================================================================
//! Turns, contact, capture, scoring.

mod action;
mod coin;
mod config;
mod contact;
mod game;
mod returns;

pub use action::{Action, Event, RuleError};
pub use coin::coin_flip;
pub use config::{Config, Gates, DEFAULT_QUIET_LIMIT};
pub use contact::in_contact;
pub use game::{Game, Phase};
