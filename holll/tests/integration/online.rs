// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/net.md, section "tests/integration/online.rs"
// ============================================================================
//! Two apps playing each other over a real connection on this machine.

use std::thread::sleep;
use std::time::Duration;

use holll::app::state::AppState;
use holll::net::Service;
use holll::simulation::board::Player;
use holll::simulation::rules::{Action, Phase};
use holll::ui::geometry::Size;
use holll::ui::layout::Layout;
use holll::ui::lobby::{LobbyAction, LobbyLayout, Stage};
use holll::ui::menu::MenuLayout;

const SCREEN: Size = Size {
    width: 720.0,
    height: 1600.0,
};

fn app(discovery: u16, game: u16) -> AppState {
    AppState::with_network(SCREEN, Box::new(Service::with_ports(discovery, game)))
}

fn open_lobby(app: &mut AppState) {
    app.press(MenuLayout::new(SCREEN).online.center(), 1);
}

fn lobby(app: &mut AppState, action: LobbyAction) {
    let stage = app.online().expect("in the lobby").stage().clone();
    let button = LobbyLayout::new(SCREEN, &stage)
        .buttons
        .into_iter()
        .find(|button| button.action == action)
        .expect("button on this screen");
    app.press(button.area.center(), 1);
}

/// Runs both apps until `done`, or fails after ten seconds.
fn pump(host: &mut AppState, guest: &mut AppState, done: impl Fn(&AppState, &AppState) -> bool) {
    for _ in 0..1000 {
        host.update(12345);
        guest.update(999);
        if done(host, guest) {
            return;
        }
        sleep(Duration::from_millis(10));
    }
    panic!(
        "timed out: host {:?}, guest {:?}",
        host.online().map(|o| o.stage().clone()),
        guest.online().map(|o| o.stage().clone())
    );
}

fn turns(app: &AppState) -> Option<(u32, Phase)> {
    app.session()
        .map(|s| (s.controller().game().turn(), s.controller().game().phase()))
}

/// Presses the first legal plain step on whichever phone is to move.
fn step_once(host: &mut AppState, guest: &mut AppState) {
    let mover = if host.session().expect("match").my_turn() {
        &mut *host
    } else {
        &mut *guest
    };
    let session = mover.session().expect("match");
    let game = session.controller().game();
    let (from, to) = game
        .legal_actions()
        .into_iter()
        .find_map(|action| match action {
            Action::Step { from, to } => Some((from, to)),
            _ => None,
        })
        .expect("a step");
    let layout = Layout::new(SCREEN);
    mover.press(layout.cell_center(from), 0);
    mover.press(layout.cell_center(to), 0);
}

#[test]
fn a_guest_joins_by_address_and_the_two_stay_in_step() {
    let mut host = app(47930, 47931);
    let mut guest = app(47932, 47931);
    open_lobby(&mut host);
    lobby(&mut host, LobbyAction::Host);
    assert_eq!(
        host.online().map(|o| o.stage().clone()),
        Some(Stage::Hosting)
    );

    open_lobby(&mut guest);
    lobby(&mut guest, LobbyAction::Join);
    for key in "127.0.0.1".chars() {
        lobby(&mut guest, LobbyAction::Key(key));
    }
    lobby(&mut guest, LobbyAction::Connect);

    pump(&mut host, &mut guest, |h, g| {
        h.session().is_some() && g.session().is_some()
    });
    assert_eq!(host.session().and_then(|s| s.side()), Some(Player::O));
    assert_eq!(guest.session().and_then(|s| s.side()), Some(Player::X));

    for expected in 1..=8 {
        step_once(&mut host, &mut guest);
        pump(&mut host, &mut guest, |h, g| {
            turns(h).is_some_and(|t| t.0 == expected) && turns(h) == turns(g)
        });
        let (h, g) = (
            host.session().expect("host"),
            guest.session().expect("guest"),
        );
        assert_eq!(h.controller().game().board(), g.controller().game().board());
        assert_eq!(
            h.controller().game().current(),
            g.controller().game().current()
        );
    }

    // The player who is not to move cannot act.
    let waiting = if host.session().expect("match").my_turn() {
        &mut guest
    } else {
        &mut host
    };
    let before = turns(waiting);
    let menu_free_cell = Layout::new(SCREEN).board().center();
    waiting.press(menu_free_cell, 0);
    assert_eq!(turns(waiting), before);

    // Leaving tells the other phone.
    let menu = Layout::new(SCREEN).menu_button().center();
    host.press(menu, 0);
    host.press(menu, 0);
    assert!(host.session().is_none() && host.online().is_none());
    pump(&mut host, &mut guest, |_, g| {
        matches!(g.online().map(|o| o.stage()), Some(Stage::Lost(_)))
    });
}

#[test]
fn going_back_from_the_lobby_returns_to_setup() {
    let mut alone = AppState::new(SCREEN);
    open_lobby(&mut alone);
    lobby(&mut alone, LobbyAction::Host);
    assert!(matches!(
        alone.online().map(|o| o.stage()),
        Some(Stage::Lost(_))
    ));
    lobby(&mut alone, LobbyAction::Back);
    lobby(&mut alone, LobbyAction::Back);
    assert!(alone.online().is_none());
}
