// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/simulation.md, section "src/simulation/rules/action.rs"
// ============================================================================
use std::fmt;

use crate::simulation::board::{Coord, Player};

/// One thing a player can do. Which ones are legal depends on the game phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// One step in any of eight directions. Stepping onto an enemy captures it.
    Step { from: Coord, to: Coord },
    /// Go into the hole from a gate cell. Scores the piece.
    Enter { from: Coord },
    /// Place a captured piece back on the board after a capture.
    Return { to: Coord },
    /// Skip the turn. Only legal when no other action is.
    Pass,
}

/// What an applied action did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Moved {
        from: Coord,
        to: Coord,
    },
    Captured {
        from: Coord,
        to: Coord,
        victim: Player,
    },
    Scored {
        player: Player,
        from: Coord,
    },
    Returned {
        player: Player,
        to: Coord,
    },
    Passed {
        player: Player,
    },
}

/// Why an action was refused. The game state is unchanged when one is returned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RuleError {
    GameOver,
    WrongPhase,
    NotYourPiece,
    NotAdjacent,
    HoleStep,
    Occupied,
    Immune,
    NotAGate,
    WrongGate,
    ClosedGate,
    Contact,
    BadReturnCell,
    MustMove,
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            RuleError::GameOver => "the match is over",
            RuleError::WrongPhase => "that action is not allowed right now",
            RuleError::NotYourPiece => "there is no piece of yours there",
            RuleError::NotAdjacent => "a piece moves one step at a time",
            RuleError::HoleStep => "the hole can only be entered straight in from a gate",
            RuleError::Occupied => "one of your own pieces is in the way",
            RuleError::Immune => "a piece on its own start edge cannot be captured",
            RuleError::NotAGate => "only a piece on a gate can enter the hole",
            RuleError::WrongGate => "your side only enters from its two far gates",
            RuleError::ClosedGate => "that gate is closed right now",
            RuleError::Contact => "an enemy is next to that piece, so it cannot enter",
            RuleError::BadReturnCell => "the captured piece cannot go back there",
            RuleError::MustMove => "you cannot pass while you have a legal move",
        };
        f.write_str(text)
    }
}

impl std::error::Error for RuleError {}
