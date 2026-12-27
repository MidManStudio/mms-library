// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/simulation.md, section "tests/integration/rules.rs"
// ============================================================================
use holll::simulation::board::{Board, Coord, Player, GATES, HOLE};
use holll::simulation::rules::{
    coin_flip, in_contact, Action, Config, Event, Game, Phase, RuleError,
};

use crate::support::{at, position, step};

use Player::{O, X};

fn contact(game: &Game, cell: Coord, player: Player) -> bool {
    in_contact(game.board(), cell, player)
}

#[test]
fn a_piece_steps_one_cell_in_any_of_eight_directions() {
    let game = position(&[(3, 3, O)], O);
    let steps = game.legal_actions();
    assert_eq!(steps.len(), 8);
    for to in at(3, 3).neighbors() {
        assert!(steps.contains(&Action::Step { from: at(3, 3), to }));
    }
}

#[test]
fn steps_longer_than_one_cell_are_refused() {
    let mut game = position(&[(3, 3, O)], O);
    assert_eq!(
        game.apply(step((3, 3), (3, 5))),
        Err(RuleError::NotAdjacent)
    );
    assert_eq!(
        game.apply(step((3, 3), (3, 3))),
        Err(RuleError::NotAdjacent)
    );
}

#[test]
fn a_move_passes_the_turn() {
    let mut game = position(&[(3, 3, O), (8, 8, X)], O);
    let event = game.apply(step((3, 3), (3, 4))).expect("legal");
    assert_eq!(
        event,
        Event::Moved {
            from: at(3, 3),
            to: at(3, 4)
        }
    );
    assert_eq!(game.current(), X);
    assert_eq!(game.turn(), 1);
}

#[test]
fn only_the_current_players_pieces_move() {
    let mut game = position(&[(3, 3, O), (8, 8, X)], O);
    assert_eq!(
        game.apply(step((8, 8), (8, 7))),
        Err(RuleError::NotYourPiece)
    );
    assert_eq!(
        game.apply(step((6, 6), (6, 7))),
        Err(RuleError::NotYourPiece)
    );
}

#[test]
fn a_piece_cannot_step_onto_a_friend() {
    let mut game = position(&[(3, 3, O), (3, 4, O)], O);
    assert_eq!(game.apply(step((3, 3), (3, 4))), Err(RuleError::Occupied));
}

#[test]
fn the_hole_is_never_a_plain_step_target() {
    let mut diagonal = position(&[(4, 4, O)], O);
    assert_eq!(
        diagonal.apply(Action::Step {
            from: at(4, 4),
            to: HOLE
        }),
        Err(RuleError::HoleStep)
    );
    let mut straight = position(&[(4, 5, O)], O);
    assert_eq!(
        straight.apply(Action::Step {
            from: at(4, 5),
            to: HOLE
        }),
        Err(RuleError::HoleStep)
    );
}

#[test]
fn stepping_onto_an_enemy_captures_it() {
    let mut game = position(&[(3, 3, O), (3, 4, X)], O);
    let event = game.apply(step((3, 3), (3, 4))).expect("legal");
    assert_eq!(
        event,
        Event::Captured {
            from: at(3, 3),
            to: at(3, 4),
            victim: X
        }
    );
    assert_eq!(game.board().get(at(3, 4)), Some(O));
    assert_eq!(game.board().get(at(3, 3)), None);
    assert_eq!(game.phase(), Phase::Return);
    assert_eq!(game.current(), X);
}

#[test]
fn a_piece_against_any_edge_cannot_be_captured() {
    let mut game = position(&[(1, 9, O), (0, 10, X)], O);
    assert_eq!(game.apply(step((1, 9), (0, 10))), Err(RuleError::Immune));

    // The top edge is O's own start edge, but an X piece there is safe too.
    let mut far_side = position(&[(1, 3, O), (0, 3, X)], O);
    assert_eq!(far_side.apply(step((1, 3), (0, 3))), Err(RuleError::Immune));
}

#[test]
fn stepping_onto_an_empty_enemy_start_cell_is_allowed() {
    let mut game = position(&[(1, 9, O)], O);
    assert!(game.apply(step((1, 9), (0, 10))).is_ok());
}

#[test]
fn the_captured_piece_returns_to_an_empty_cell_of_its_own_edge() {
    let mut game = position(&[(3, 3, O), (3, 4, X)], O);
    game.apply(step((3, 3), (3, 4))).expect("capture");
    let options = game.return_options();
    assert_eq!(options.len(), 18);
    assert!(options.iter().all(|c| c.is_home(X)));

    assert_eq!(
        game.apply(Action::Return { to: at(3, 3) }),
        Err(RuleError::BadReturnCell)
    );
    let event = game
        .apply(Action::Return { to: at(10, 1) })
        .expect("home cell");
    assert_eq!(
        event,
        Event::Returned {
            player: X,
            to: at(10, 1)
        }
    );
    assert_eq!(game.phase(), Phase::Move);
    assert_eq!(game.current(), X);
    assert_eq!(game.turn(), 1);
    assert_eq!(game.board().count(X), 1);
}

#[test]
fn a_full_start_edge_falls_back_to_the_outer_ring() {
    let mut pieces: Vec<(u8, u8, Player)> = Coord::all()
        .filter(|c| c.is_home(X))
        .skip(1)
        .map(|c| (c.row(), c.col(), X))
        .collect();
    let blocked = Coord::all().find(|c| c.is_home(X)).expect("home cell");
    pieces.push((blocked.row(), blocked.col(), O));
    pieces.push((3, 4, X));
    pieces.push((3, 3, O));
    let mut game = position(&pieces, O);

    game.apply(step((3, 3), (3, 4))).expect("capture");
    let options = game.return_options();
    assert!(!options.is_empty());
    assert!(options.iter().all(|c| c.is_ring() && !c.is_home(X)));
}

#[test]
fn actions_must_match_the_phase() {
    let mut game = position(&[(3, 3, O), (3, 4, X)], O);
    assert_eq!(
        game.apply(Action::Return { to: at(10, 1) }),
        Err(RuleError::WrongPhase)
    );
    game.apply(step((3, 3), (3, 4))).expect("capture");
    assert_eq!(game.apply(Action::Pass), Err(RuleError::WrongPhase));
    assert_eq!(game.apply(step((3, 4), (3, 5))), Err(RuleError::WrongPhase));
}

#[test]
fn every_gate_lets_a_free_piece_into_the_hole() {
    for gate in GATES {
        let mut game = position(&[(gate.row(), gate.col(), O)], O);
        let event = game.apply(Action::Enter { from: gate }).expect("legal");
        assert_eq!(
            event,
            Event::Scored {
                player: O,
                from: gate
            }
        );
        assert_eq!(game.scored(O), 1);
        assert_eq!(game.board().get(gate), None);
        assert_eq!(game.current(), X);
    }
}

#[test]
fn only_gate_pieces_can_enter() {
    let mut game = position(&[(4, 4, O)], O);
    assert_eq!(
        game.apply(Action::Enter { from: at(4, 4) }),
        Err(RuleError::NotAGate)
    );
}

#[test]
fn an_adjacent_enemy_blocks_entry_even_diagonally() {
    let mut game = position(&[(4, 5, O), (3, 4, X)], O);
    assert_eq!(
        game.apply(Action::Enter { from: at(4, 5) }),
        Err(RuleError::Contact)
    );
    assert!(!game
        .legal_actions()
        .contains(&Action::Enter { from: at(4, 5) }));
}

#[test]
fn an_enemy_two_cells_away_does_not_block_entry() {
    let mut game = position(&[(4, 5, O), (2, 5, X)], O);
    assert!(game.apply(Action::Enter { from: at(4, 5) }).is_ok());
}

#[test]
fn contact_ignores_enemies_on_their_own_start_edge() {
    let on_edge = position(&[(1, 9, O), (0, 10, X), (1, 10, X)], O);
    assert!(!contact(&on_edge, at(1, 9), O));

    let off_edge = position(&[(1, 9, O), (2, 9, X)], O);
    assert!(contact(&off_edge, at(1, 9), O));
}

#[test]
fn contact_does_not_stop_a_piece_from_moving_or_capturing() {
    let mut game = position(&[(4, 5, O), (3, 5, X)], O);
    let actions = game.legal_actions();
    assert!(actions.contains(&step((4, 5), (4, 4))));
    assert!(actions.contains(&step((4, 5), (3, 5))));
    assert!(game.apply(step((4, 5), (4, 4))).is_ok());
}

#[test]
fn reaching_the_target_wins_and_ends_the_match() {
    let mut game = Game::from_board(
        {
            let mut board = Board::empty();
            board.set(GATES[0], Some(O));
            board
        },
        O,
        Config::race(1).expect("valid target").classic(),
    );
    game.apply(Action::Enter { from: GATES[0] }).expect("legal");
    assert_eq!(game.phase(), Phase::Over { winner: Some(O) });
    assert!(game.legal_actions().is_empty());
    assert_eq!(game.apply(Action::Pass), Err(RuleError::GameOver));
}

#[test]
fn config_limits_the_target() {
    assert!(Config::race(0).is_none());
    assert!(Config::race(19).is_none());
    assert_eq!(Config::race(10).map(Config::target), Some(10));
    assert_eq!(Config::all().target(), 18);
}

#[test]
fn a_player_with_no_moves_must_pass_and_only_then() {
    let mut stuck = position(&[(8, 8, X)], O);
    assert_eq!(stuck.legal_actions(), [Action::Pass]);
    assert_eq!(stuck.apply(Action::Pass), Ok(Event::Passed { player: O }));
    assert_eq!(stuck.current(), X);

    let mut free = position(&[(3, 3, O)], O);
    assert_eq!(free.apply(Action::Pass), Err(RuleError::MustMove));
}

#[test]
fn the_opening_position_has_moves_for_either_first_player() {
    for first in [O, X] {
        let game = Game::new(Config::all(), first);
        assert_eq!(game.current(), first);
        assert_eq!(game.phase(), Phase::Move);
        assert!(!game.legal_actions().contains(&Action::Pass));
        assert!(!game.legal_actions().is_empty());
    }
}

#[test]
fn the_opening_offers_only_plain_steps() {
    let game = Game::new(Config::all(), O);
    for action in game.legal_actions() {
        assert!(matches!(action, Action::Step { .. }));
    }
}

#[test]
fn a_full_exchange_runs_through_capture_return_and_play_on() {
    let mut game = position(&[(3, 3, O), (3, 4, X), (8, 8, X)], O);
    game.apply(step((3, 3), (3, 4))).expect("capture");
    game.apply(Action::Return { to: at(10, 10) })
        .expect("return");
    assert_eq!(game.current(), X);
    game.apply(step((8, 8), (8, 7))).expect("x moves on");
    assert_eq!(game.current(), O);
    assert_eq!(game.turn(), 2);
}

#[test]
fn the_coin_is_repeatable_and_lands_on_both_sides() {
    assert_eq!(coin_flip(42), coin_flip(42));
    let heads = (0..1000).filter(|&seed| coin_flip(seed) == O).count();
    assert!((400..=600).contains(&heads), "O started {heads} of 1000");
}
