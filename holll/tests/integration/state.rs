// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "tests/integration/state.rs"
// ============================================================================
use holll::app::state::AppState;
use holll::simulation::board::{Coord, Player};
use holll::simulation::rules::{coin_flip, Phase};
use holll::ui::geometry::Size;
use holll::ui::layout::Layout;
use holll::ui::menu::MenuLayout;

use crate::support::at;

use Player::{O, X};

const SCREEN: Size = Size {
    width: 1100.0,
    height: 720.0,
};

fn seed_where_first_is(player: Player) -> u64 {
    (0..).find(|&seed| coin_flip(seed) == player).expect("seed")
}

fn press_cell(app: &mut AppState, cell: Coord) {
    app.press(Layout::new(SCREEN).cell_center(cell), 0);
}

fn start_match(app: &mut AppState, first: Player) {
    let menu = MenuLayout::new(SCREEN);
    app.press(menu.start.center(), seed_where_first_is(first));
}

fn move_piece(app: &mut AppState, from: (u8, u8), to: (u8, u8)) {
    press_cell(app, at(from.0, from.1));
    press_cell(app, at(to.0, to.1));
}

#[test]
fn the_app_opens_on_setup_and_the_coin_picks_who_starts() {
    let mut app = AppState::new(SCREEN);
    assert!(app.session().is_none());
    for first in [O, X] {
        let mut app = AppState::new(SCREEN);
        start_match(&mut app, first);
        let session = app.session().expect("match started");
        assert_eq!(session.first(), first);
        assert_eq!(session.controller().game().current(), first);
    }
    let menu = MenuLayout::new(SCREEN);
    app.press(menu.presets[0].0.center(), 0);
    start_match(&mut app, O);
    let game_target = app
        .session()
        .map(|s| s.controller().game().config().target());
    assert_eq!(game_target, Some(5));
}

#[test]
fn leaving_a_match_takes_two_presses_in_a_row() {
    let mut app = AppState::new(SCREEN);
    start_match(&mut app, O);
    let menu_button = Layout::new(SCREEN).menu_button().center();

    app.press(menu_button, 0);
    assert!(app.session().is_some_and(|s| s.leave_armed()));
    press_cell(&mut app, at(5, 2));
    assert!(app.session().is_some_and(|s| !s.leave_armed()));

    app.press(menu_button, 0);
    app.press(menu_button, 0);
    assert!(app.session().is_none());
}

#[test]
fn a_whole_race_can_be_played_by_pressing_the_screen() {
    let mut app = AppState::new(SCREEN);
    let menu = MenuLayout::new(SCREEN);
    for _ in 0..20 {
        app.press(menu.minus.center(), 0);
    }
    start_match(&mut app, O);

    // O walks one piece from the left edge to the south gate, a far gate for
    // O, while X steps a piece back and forth. X opens with two moves.
    move_piece(&mut app, (6, 0), (6, 1));
    move_piece(&mut app, (10, 2), (9, 2));
    move_piece(&mut app, (9, 2), (10, 2));
    move_piece(&mut app, (6, 1), (6, 2));
    move_piece(&mut app, (10, 2), (9, 2));
    move_piece(&mut app, (6, 2), (6, 3));
    move_piece(&mut app, (9, 2), (10, 2));
    move_piece(&mut app, (6, 3), (6, 4));
    move_piece(&mut app, (10, 2), (9, 2));
    move_piece(&mut app, (6, 4), (6, 5));
    move_piece(&mut app, (9, 2), (10, 2));
    press_cell(&mut app, at(6, 5));
    press_cell(&mut app, at(5, 5));

    let game = app.session().expect("still shown").controller().game();
    assert_eq!(game.phase(), Phase::Over { winner: Some(O) });
    assert_eq!(game.scored(O), 1);

    let layout = Layout::new(SCREEN);
    app.press(layout.rematch_button().center(), seed_where_first_is(X));
    let rematch = app.session().expect("rematch").controller().game();
    assert_eq!(rematch.phase(), Phase::Move);
    assert_eq!(rematch.current(), X);
    assert_eq!(rematch.scored(O), 0);
    assert_eq!(rematch.config().target(), 1);
}
