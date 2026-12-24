// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/simulation.md, section "src/simulation/board/geometry.rs"
// ============================================================================
use std::fmt;

use super::player::Player;

/// Cells per side, counting the center row and column.
pub const SIZE: u8 = 11;
/// Index of the center row and column.
pub const CENTER: u8 = 5;
/// Pieces each player starts with.
pub const PIECES_PER_PLAYER: u8 = 18;

const LAST: u8 = SIZE - 1;
const DIRECTIONS: [(i8, i8); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

/// A cell on the board. Row 0 is the top edge, column 0 the left edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Coord {
    row: u8,
    col: u8,
}

/// The hole, the center cell. Nothing can stand on it.
pub const HOLE: Coord = Coord {
    row: CENTER,
    col: CENTER,
};

/// The four cells that touch the hole straight on: north, east, south, west.
pub const GATES: [Coord; 4] = [
    Coord {
        row: CENTER - 1,
        col: CENTER,
    },
    Coord {
        row: CENTER,
        col: CENTER + 1,
    },
    Coord {
        row: CENTER + 1,
        col: CENTER,
    },
    Coord {
        row: CENTER,
        col: CENTER - 1,
    },
];

impl Coord {
    pub const fn new(row: u8, col: u8) -> Option<Coord> {
        if row < SIZE && col < SIZE {
            Some(Coord { row, col })
        } else {
            None
        }
    }

    pub const fn row(self) -> u8 {
        self.row
    }

    pub const fn col(self) -> u8 {
        self.col
    }

    /// Every cell, row by row.
    pub fn all() -> impl Iterator<Item = Coord> {
        (0..SIZE).flat_map(|row| (0..SIZE).map(move |col| Coord { row, col }))
    }

    pub fn offset(self, d_row: i8, d_col: i8) -> Option<Coord> {
        let row = u8::try_from(i16::from(self.row) + i16::from(d_row)).ok()?;
        let col = u8::try_from(i16::from(self.col) + i16::from(d_col)).ok()?;
        Coord::new(row, col)
    }

    /// The up to eight surrounding cells, diagonals included.
    pub fn neighbors(self) -> impl Iterator<Item = Coord> {
        DIRECTIONS
            .into_iter()
            .filter_map(move |(d_row, d_col)| self.offset(d_row, d_col))
    }

    /// True when `other` is one step away in any of the eight directions.
    pub fn is_adjacent(self, other: Coord) -> bool {
        self != other && self.row.abs_diff(other.row) <= 1 && self.col.abs_diff(other.col) <= 1
    }

    pub fn is_hole(self) -> bool {
        self == HOLE
    }

    pub fn is_gate(self) -> bool {
        GATES.contains(&self)
    }

    /// True for the two gates on the side away from `player`'s start edge.
    pub fn is_far_gate(self, player: Player) -> bool {
        self.is_gate()
            && match player {
                Player::O => self.row > CENTER || self.col > CENTER,
                Player::X => self.row < CENTER || self.col < CENTER,
            }
    }

    /// True on the outer ring of cells.
    pub fn is_ring(self) -> bool {
        self.row == 0 || self.row == LAST || self.col == 0 || self.col == LAST
    }

    /// True on the start edge (the L shape) of `player`.
    pub fn is_home(self, player: Player) -> bool {
        let (row, col) = (self.row, self.col);
        match player {
            Player::O => {
                (row == 0 && col < LAST && col != CENTER) || (col == 0 && row > 0 && row != CENTER)
            }
            Player::X => {
                (col == LAST && row != CENTER)
                    || (row == LAST && col > 0 && col < LAST && col != CENTER)
            }
        }
    }

    pub(super) fn index(self) -> usize {
        usize::from(self.row) * usize::from(SIZE) + usize::from(self.col)
    }
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.row, self.col)
    }
}
