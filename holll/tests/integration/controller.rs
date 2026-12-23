// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/ui.md, section "tests/integration/controller.rs"
// ============================================================================
use holll::simulation::board::{Player, HOLE};
use holll::simulation::rules::{Event, Phase, RuleError};
use holll::ui::controller::{Controller, Outcome, Tap};
use holll::ui::notice::Notice;

use crate::support::{at, position};

use Player::{O, X};

#[test]
fn selecting_a_piece_marks_its_moves_and_tapping_again_clears_them() {
    let mut controller = Controller::new(position(&[(3, 3, O), (3, 4, X)], O));
    assert_eq!(
        controller.tap(Tap::Cell(at(3, 3))),
        Outcome::Selected(at(3, 3))
    );
    let marks = controller.highlights();
    assert_eq!(marks.selected, Some(at(3, 3)));
    assert_eq!(marks.captures, vec![at(3, 4)]);
    assert_eq!(marks.steps.len(), 7);
    assert!(!marks.enter);

    assert_eq!(controller.tap(Tap::Cell(at(3, 3))), Outcome::Deselected);
    assert_eq!(controller.highlights().selected, None);
}

#[test]
fn only_the_player_to_move_can_select() {
    let mut controller = Controller::new(position(&[(3, 3, O), (8, 8, X)], O));
    assert_eq!(controller.tap(Tap::Cell(at(8, 8))), Outcome::Ignored);
    assert_eq!(controller.tap(Tap::Cell(at(5, 2))), Outcome::Ignored);
}

#[test]
fn a_second_tap_moves_and_passes_the_turn() {
    let mut controller = Controller::new(position(&[(3, 3, O), (8, 8, X)], O));
    controller.tap(Tap::Cell(at(3, 3)));
    let outcome = controller.tap(Tap::Cell(at(4, 3)));
    assert!(matches!(outcome, Outcome::Applied(Event::Moved { .. })));
    assert_eq!(controller.game().current(), X);
    assert_eq!(controller.highlights().selected, None);
}

#[test]
fn a_tap_far_from_the_piece_only_deselects() {
    let mut controller = Controller::new(position(&[(3, 3, O)], O));
    controller.tap(Tap::Cell(at(3, 3)));
    assert_eq!(controller.tap(Tap::Cell(at(8, 8))), Outcome::Deselected);
    assert_eq!(controller.game().turn(), 0);
}

#[test]
fn a_refused_move_keeps_the_piece_selected_and_says_why() {
    let mut controller = Controller::new(position(&[(1, 9, O), (0, 10, X)], O));
    controller.tap(Tap::Cell(at(1, 9)));
    assert_eq!(
        controller.tap(Tap::Cell(at(0, 10))),
        Outcome::Rejected(RuleError::Immune)
    );
    assert_eq!(controller.highlights().selected, Some(at(1, 9)));
    assert_eq!(
        controller.notice().text(),
        "A piece on its own start edge cannot be captured."
    );
    controller.tap(Tap::Cell(at(1, 9)));
    assert_eq!(controller.notice(), Notice::Quiet);
}

#[test]
fn a_capture_asks_the_owner_to_place_the_piece() {
    let mut controller = Controller::new(position(&[(3, 3, O), (3, 4, X)], O));
    controller.tap(Tap::Cell(at(3, 3)));
    controller.tap(Tap::Cell(at(3, 4)));
    assert_eq!(controller.game().phase(), Phase::Return);
    assert_eq!(controller.highlights().returns.len(), 18);
    assert_eq!(
        controller.notice().text(),
        "O captured a piece. X places it back."
    );

    assert_eq!(
        controller.tap(Tap::Cell(at(6, 6))),
        Outcome::Rejected(RuleError::BadReturnCell)
    );
    assert_eq!(controller.tap(Tap::Pass), Outcome::Ignored);
    let outcome = controller.tap(Tap::Cell(at(10, 2)));
    assert!(matches!(outcome, Outcome::Applied(Event::Returned { .. })));
    assert_eq!(controller.game().phase(), Phase::Move);
    assert_eq!(controller.game().current(), X);
}

#[test]
fn tapping_the_hole_sinks_the_selected_gate_piece() {
    let mut controller = Controller::new(position(&[(4, 5, O)], O));
    controller.tap(Tap::Cell(at(4, 5)));
    assert!(controller.highlights().enter);
    let outcome = controller.tap(Tap::Cell(HOLE));
    assert!(matches!(outcome, Outcome::Applied(Event::Scored { .. })));
    assert_eq!(controller.game().scored(O), 1);
}

#[test]
fn an_enemy_next_to_the_gate_piece_blocks_the_hole() {
    let mut controller = Controller::new(position(&[(4, 5, O), (3, 4, X)], O));
    controller.tap(Tap::Cell(at(4, 5)));
    assert!(!controller.highlights().enter);
    assert_eq!(
        controller.tap(Tap::Cell(HOLE)),
        Outcome::Rejected(RuleError::Contact)
    );
}

#[test]
fn pass_works_only_when_there_is_no_move() {
    let mut free = Controller::new(position(&[(3, 3, O)], O));
    assert!(!free.can_pass());
    assert_eq!(free.tap(Tap::Pass), Outcome::Ignored);

    let mut stuck = Controller::new(position(&[(8, 8, X)], O));
    assert!(stuck.can_pass());
    assert!(matches!(
        stuck.tap(Tap::Pass),
        Outcome::Applied(Event::Passed { .. })
    ));
    assert_eq!(stuck.game().current(), X);
}
