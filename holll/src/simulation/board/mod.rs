// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/simulation.md, section "src/simulation/board/mod.rs"
// ============================================================================
//! Cells, pieces, and the board.

mod geometry;
mod grid;
mod player;
mod text;

pub use geometry::{Coord, CENTER, GATES, HOLE, PIECES_PER_PLAYER, SIZE};
pub use grid::Board;
pub use player::Player;
pub use text::ParseError;
