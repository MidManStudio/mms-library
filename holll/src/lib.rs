// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll.md, section "lib.rs"
// ============================================================================
//! Rules engine for the center-hole board game. No rendering or input here.

#![forbid(unsafe_code)]

mod action;
mod board;
mod game;

pub use action::{Action, Event, RuleError};
pub use board::{Board, Coord, ParseError, Player, CENTER, GATES, HOLE, PIECES_PER_PLAYER, SIZE};
pub use game::{Config, Game, Phase};
