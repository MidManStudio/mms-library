// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/simulation.md, section "tests/integration/variants.rs"
// ============================================================================
use holll::simulation::board::{Board, Coord, Player, GATES, HOLE};
use holll::simulation::rules::{Action, Config, Game, Gates, Phase, RuleError};

use crate::support::{at, step};

use Player::{O, X};

const NORTH: Coord = GATES[0];
const EAST: Coord = GATES[1];
const SOUTH: Coord = GATES[2];
const WEST: Coord = GATES[3];

fn config() -> Config {
    Config::race(3).expect("valid target")
}

fn board(pieces: &[(Coord, Player)]) -> Board {
    let mut board = Board::empty();
    for &(cell, player) in pieces {
        assert!(board.set(cell, Some(player)));
    }
    board
}

fn play(game: &mut Game, from: (u8, u8), to: (u8, u8)) {
    game.apply(step(from, to)).expect("legal move");
}

fn can_enter(game: &Game, gate: Coord) -> bool {
    game.clone().apply(Action::Enter { from: gate }).is_ok()
}

#[test]
fn far_gates_give_each_side_the_two_opposite_its_edge() {
    for (player, allowed) in [(O, [SOUTH, EAST]), (X, [NORTH, WEST])] {
        for gate in GATES {
            let mut game = Game::from_board(board(&[(gate, player)]), player, config());
            let result = game.apply(Action::Enter { from: gate });
            if allowed.contains(&gate) {
                assert!(result.is_ok(), "{player:?} at {gate}");
            } else {
                assert_eq!(result, Err(RuleError::WrongGate), "{player:?} at {gate}");
            }
        }
    }
}

#[test]
fn the_second_player_opens_with_two_moves_and_only_then() {
    let mut game = Game::new(config(), O);
    assert_eq!(game.double_turn(), None);
    play(&mut game, (0, 4), (1, 4));
    assert_eq!((game.current(), game.double_turn()), (X, Some(2)));
    play(&mut game, (10, 1), (9, 1));
    assert_eq!((game.current(), game.double_turn()), (X, Some(1)));
    play(&mut game, (9, 1), (10, 1));
    assert_eq!((game.current(), game.double_turn()), (O, None));
    play(&mut game, (1, 4), (2, 4));
    play(&mut game, (10, 1), (9, 1));
    assert_eq!((game.current(), game.double_turn()), (O, None));
}

#[test]
fn classic_rules_alternate_from_the_first_move() {
    let mut game = Game::new(config().classic(), O);
    play(&mut game, (0, 4), (1, 4));
    play(&mut game, (10, 1), (9, 1));
    assert_eq!(game.current(), O);
}

#[test]
fn a_capture_ends_a_two_move_turn() {
    let pieces = board(&[(at(3, 3), O), (at(3, 5), X), (at(8, 8), X)]);
    let mut game = Game::from_board(pieces, O, config());
    play(&mut game, (3, 3), (3, 4));
    assert_eq!(game.double_turn(), Some(2));
    play(&mut game, (3, 5), (3, 4));
    assert_eq!(game.phase(), Phase::Return);
    assert_eq!((game.current(), game.double_turn()), (O, None));
    let cell = game.return_options()[0];
    game.apply(Action::Return { to: cell }).expect("place it");
    assert_eq!(game.current(), O);
}

#[test]
fn a_turning_gate_opens_clockwise_after_every_move() {
    let rules = config().classic().with_gates(Gates::Turning { every: 1 });
    let pieces = board(&[(SOUTH, O), (at(2, 2), O), (at(8, 8), X)]);
    let mut game = Game::from_board(pieces, O, rules);
    assert_eq!(
        (game.open_gate(), game.next_gate()),
        (Some(NORTH), Some(EAST))
    );
    assert_eq!(
        game.apply(Action::Enter { from: SOUTH }),
        Err(RuleError::ClosedGate)
    );
    play(&mut game, (2, 2), (2, 3));
    assert_eq!(game.open_gate(), Some(EAST));
    play(&mut game, (8, 8), (8, 7));
    assert_eq!(game.open_gate(), Some(SOUTH));
    assert!(can_enter(&game, SOUTH));
    game.apply(Action::Enter { from: SOUTH })
        .expect("open gate");
    assert_eq!(game.open_gate(), Some(WEST));
}

#[test]
fn a_slower_turning_gate_waits_for_both_players() {
    let rules = config().classic().with_gates(Gates::Turning { every: 2 });
    let mut game = Game::new(rules, O);
    play(&mut game, (0, 4), (1, 4));
    assert_eq!(game.open_gate(), Some(NORTH));
    play(&mut game, (10, 1), (9, 1));
    assert_eq!(game.open_gate(), Some(EAST));
}

#[test]
fn a_random_gate_moves_every_time_and_visits_all_four() {
    let rules = config().classic().with_gates(Gates::Random);
    let mut game = Game::seeded(rules.with_quiet_limit(None), O, 7);
    assert_eq!(game.next_gate(), None);
    let mut seen = Vec::new();
    for round in 0..40 {
        let before = game.open_gate().expect("one gate open");
        if round % 2 == 0 {
            play(&mut game, (0, 4), (1, 4));
            play(&mut game, (10, 1), (9, 1));
        } else {
            play(&mut game, (1, 4), (0, 4));
            play(&mut game, (9, 1), (10, 1));
        }
        assert!(before.is_gate());
        if !seen.contains(&before) {
            seen.push(before);
        }
    }
    assert_eq!(seen.len(), GATES.len());

    let mut single = Game::seeded(rules, O, 7);
    let first = single.open_gate();
    play(&mut single, (0, 4), (1, 4));
    assert_ne!(single.open_gate(), first);
}

#[test]
fn the_first_open_gate_does_not_follow_the_coin() {
    use holll::simulation::rules::coin_flip;

    let rules = config().classic().with_gates(Gates::Random);
    let mut opened = Vec::new();
    for seed in (0..400).filter(|&seed| coin_flip(seed) == O) {
        let gate = Game::seeded(rules, O, seed).open_gate();
        if !opened.contains(&gate) {
            opened.push(gate);
        }
    }
    assert_eq!(opened.len(), GATES.len());
}

#[test]
fn a_match_with_no_score_is_called_as_a_draw() {
    let rules = config().classic().with_quiet_limit(Some(4));
    let pieces = board(&[(at(2, 2), O), (at(8, 8), X)]);
    let mut game = Game::from_board(pieces, O, rules);
    assert_eq!(game.moves_until_called(), Some(4));
    play(&mut game, (2, 2), (2, 3));
    play(&mut game, (8, 8), (8, 7));
    play(&mut game, (2, 3), (2, 2));
    assert_eq!(game.moves_until_called(), Some(1));
    play(&mut game, (8, 7), (8, 8));
    assert_eq!(game.phase(), Phase::Over { winner: None });
    assert!(game.legal_actions().is_empty());
}

#[test]
fn a_score_restarts_the_count_and_the_leader_wins_when_called() {
    let rules = config().classic().with_quiet_limit(Some(3));
    let pieces = board(&[(NORTH, O), (at(2, 2), O), (at(8, 8), X)]);
    let mut game = Game::from_board(pieces, O, rules);
    game.apply(Action::Enter { from: NORTH }).expect("score");
    assert_eq!(game.moves_until_called(), Some(3));
    play(&mut game, (8, 8), (8, 7));
    play(&mut game, (2, 2), (2, 3));
    play(&mut game, (8, 7), (8, 8));
    assert_eq!(game.phase(), Phase::Over { winner: Some(O) });
}

#[test]
fn a_capture_on_the_last_counted_move_ends_the_match() {
    let rules = config().classic().with_quiet_limit(Some(1));
    let pieces = board(&[(at(3, 3), O), (at(3, 4), X)]);
    let mut game = Game::from_board(pieces, O, rules);
    play(&mut game, (3, 3), (3, 4));
    assert_eq!(game.phase(), Phase::Over { winner: None });
    assert!(game.return_options().is_empty());
    assert_eq!(game.board().get(HOLE), None);
}
