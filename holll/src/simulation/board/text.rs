// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/simulation.md, section "src/simulation/board/text.rs"
// ============================================================================
use std::fmt;

use super::geometry::{Coord, SIZE};
use super::grid::Board;
use super::player::Player;

/// Why a board text failed to parse.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    WrongRowCount(usize),
    WrongRowLength { row: u8, len: usize },
    BadChar { at: Coord, found: char },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::WrongRowCount(n) => write!(f, "expected {SIZE} rows, found {n}"),
            ParseError::WrongRowLength { row, len } => {
                write!(f, "row {row} has {len} cells, expected {SIZE}")
            }
            ParseError::BadChar { at, found } => write!(f, "unexpected '{found}' at {at}"),
        }
    }
}

impl std::error::Error for ParseError {}

impl Board {
    /// Reads the text form written by `Display`: `O`, `X`, `.` and `#` for the hole.
    pub fn parse(text: &str) -> Result<Board, ParseError> {
        let rows: Vec<&str> = text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        if rows.len() != usize::from(SIZE) {
            return Err(ParseError::WrongRowCount(rows.len()));
        }
        for (row, line) in (0..SIZE).zip(&rows) {
            let len = line.chars().count();
            if len != usize::from(SIZE) {
                return Err(ParseError::WrongRowLength { row, len });
            }
        }

        let mut board = Board::empty();
        for (at, found) in Coord::all().zip(rows.iter().flat_map(|line| line.chars())) {
            let piece = match found {
                '#' if at.is_hole() => None,
                _ if at.is_hole() => return Err(ParseError::BadChar { at, found }),
                'O' => Some(Player::O),
                'X' => Some(Player::X),
                '.' => None,
                _ => return Err(ParseError::BadChar { at, found }),
            };
            board.cells[at.index()] = piece;
        }
        Ok(board)
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for at in Coord::all() {
            if at.col() == 0 && at.row() > 0 {
                writeln!(f)?;
            }
            let symbol = match self.get(at) {
                Some(player) => player.symbol(),
                None if at.is_hole() => '#',
                None => '.',
            };
            write!(f, "{symbol}")?;
        }
        Ok(())
    }
}
