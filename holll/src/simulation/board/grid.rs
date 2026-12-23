// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/simulation.md, section "src/simulation/board/grid.rs"
// ============================================================================
use std::fmt;

use super::geometry::{Coord, SIZE};
use super::player::Player;

pub(super) const CELLS: usize = SIZE as usize * SIZE as usize;

/// Piece placement only. Turn order and score live in `Game`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Board {
    pub(super) cells: [Option<Player>; CELLS],
}

impl Default for Board {
    fn default() -> Self {
        Board::empty()
    }
}

impl fmt::Debug for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Board(\n{self}\n)")
    }
}

impl Board {
    pub const fn empty() -> Board {
        Board {
            cells: [None; CELLS],
        }
    }

    /// The opening position: 18 pieces per side on their start edges.
    pub fn start() -> Board {
        let mut board = Board::empty();
        for at in Coord::all() {
            for player in [Player::O, Player::X] {
                if at.is_home(player) {
                    board.cells[at.index()] = Some(player);
                }
            }
        }
        board
    }

    pub fn get(&self, at: Coord) -> Option<Player> {
        self.cells[at.index()]
    }

    /// Puts a piece (or clears the cell). Returns false for the hole, which stays empty.
    pub fn set(&mut self, at: Coord, piece: Option<Player>) -> bool {
        if at.is_hole() {
            return false;
        }
        self.cells[at.index()] = piece;
        true
    }

    pub fn count(&self, player: Player) -> usize {
        self.cells.iter().filter(|c| **c == Some(player)).count()
    }
}
