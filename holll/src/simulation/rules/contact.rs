// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/simulation.md, section "src/simulation/rules/contact.rs"
// ============================================================================
use crate::simulation::board::{Board, Coord, Player};

/// True when an enemy of `player` stands next to `at`, ignoring enemies on
/// their own start edge.
pub fn in_contact(board: &Board, at: Coord, player: Player) -> bool {
    at.neighbors().any(|near| {
        board
            .get(near)
            .is_some_and(|other| other != player && !near.is_home(other))
    })
}
