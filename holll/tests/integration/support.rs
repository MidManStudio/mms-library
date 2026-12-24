// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/simulation.md, section "tests/integration/support.rs"
// ============================================================================
use holll::simulation::board::{Board, Coord, Player};
use holll::simulation::rules::{Action, Config, Game};

pub fn at(row: u8, col: u8) -> Coord {
    Coord::new(row, col).expect("in bounds")
}

/// A classic-rules race to 3 from a position holding only the listed pieces.
pub fn position(pieces: &[(u8, u8, Player)], current: Player) -> Game {
    let mut board = Board::empty();
    for &(row, col, player) in pieces {
        assert!(board.set(at(row, col), Some(player)));
    }
    Game::from_board(
        board,
        current,
        Config::race(3).expect("valid target").classic(),
    )
}

pub fn step(from: (u8, u8), to: (u8, u8)) -> Action {
    Action::Step {
        from: at(from.0, from.1),
        to: at(to.0, to.1),
    }
}
