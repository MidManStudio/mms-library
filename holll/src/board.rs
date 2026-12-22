// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll.md, section "board.rs"
// ============================================================================
use std::fmt;

/// Cells per side, counting the narrow center row and column.
pub const SIZE: u8 = 11;
/// Index of the center row and column.
pub const CENTER: u8 = 5;
/// Pieces each player starts with.
pub const PIECES_PER_PLAYER: u8 = 18;

const LAST: u8 = SIZE - 1;
const CELLS: usize = SIZE as usize * SIZE as usize;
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

/// The two sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Player {
    O,
    X,
}

impl Player {
    pub const fn other(self) -> Player {
        match self {
            Player::O => Player::X,
            Player::X => Player::O,
        }
    }

    pub const fn index(self) -> usize {
        match self {
            Player::O => 0,
            Player::X => 1,
        }
    }

    pub const fn symbol(self) -> char {
        match self {
            Player::O => 'O',
            Player::X => 'X',
        }
    }
}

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

    fn index(self) -> usize {
        usize::from(self.row) * usize::from(SIZE) + usize::from(self.col)
    }
}

impl fmt::Display for Coord {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {})", self.row, self.col)
    }
}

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

/// Piece placement only. Turn order and score live in `Game`.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Board {
    cells: [Option<Player>; CELLS],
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
        let mut board = Board::empty();
        for (row, line) in (0..SIZE).zip(rows) {
            let len = line.chars().count();
            if len != usize::from(SIZE) {
                return Err(ParseError::WrongRowLength { row, len });
            }
            for (col, found) in (0..SIZE).zip(line.chars()) {
                let at = Coord { row, col };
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
        }
        Ok(board)
    }
}

impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in 0..SIZE {
            if row > 0 {
                writeln!(f)?;
            }
            for col in 0..SIZE {
                let at = Coord { row, col };
                let symbol = match self.get(at) {
                    Some(player) => player.symbol(),
                    None if at.is_hole() => '#',
                    None => '.',
                };
                write!(f, "{symbol}")?;
            }
        }
        Ok(())
    }
}
