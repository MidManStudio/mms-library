// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/simulation.md, section "src/simulation/rules/returns.rs"
// ============================================================================
use crate::simulation::board::{Board, Coord, Player};

/// Empty start-edge cells of `owner`. When the edge is full (an enemy piece sits
/// on it), any empty ring cell, then any empty cell, so a capture never gets stuck.
pub(super) fn return_cells(board: &Board, owner: Player) -> Vec<Coord> {
    let empty = |at: &Coord| board.get(*at).is_none() && !at.is_hole();
    let home: Vec<Coord> = Coord::all()
        .filter(|at| at.is_home(owner) && empty(at))
        .collect();
    if !home.is_empty() {
        return home;
    }
    let ring: Vec<Coord> = Coord::all()
        .filter(|at| at.is_ring() && empty(at))
        .collect();
    if !ring.is_empty() {
        return ring;
    }
    Coord::all().filter(empty).collect()
}
