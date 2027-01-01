// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/app/state.rs"
// ============================================================================

use super::arena::{ArenaAction, ArenaState, CaptureTarget};
use super::online::Online;
use crate::net::{Msg, Network, NoNetwork};
use crate::simulation::arena::DuelOutcome;
use crate::simulation::board::Player;
use crate::simulation::rules::{coin_flip, Game, Phase};
use crate::ui::controller::{Controller, Outcome, Tap};
use crate::ui::geometry::{Point, Size};
use crate::ui::layout::Layout;
use crate::ui::menu::{MenuAction, MenuLayout};
use crate::ui::setup::Setup;

/// One match in progress.
#[derive(Clone, Debug)]
pub struct Session {
    pub(super) controller: Controller,
    pub(super) first: Player,
    pub(super) leave_armed: bool,
    /// The side this phone plays online. `None` when both share the screen.
    pub(super) side: Option<Player>,
    pub(super) asked_again: bool,
}

impl Session {
    pub(super) fn new(setup: Setup, seed: u64, side: Option<Player>) -> Session {
        let first = coin_flip(seed);
        Session {
            controller: Controller::new(Game::seeded(setup.config(), first, seed)),
            first,
            leave_armed: false,
            side,
            asked_again: false,
        }
    }

    pub fn controller(&self) -> &Controller {
        &self.controller
    }

    /// Who won the coin flip.
    pub fn first(&self) -> Player {
        self.first
    }

    /// The menu button was pressed once and waits for a second press.
    pub fn leave_armed(&self) -> bool {
        self.leave_armed
    }

    pub fn side(&self) -> Option<Player> {
        self.side
    }

    /// This phone asked for a rematch and waits for the host.
    pub fn asked_again(&self) -> bool {
        self.asked_again
    }

    /// False online while the other player is to act.
    pub fn my_turn(&self) -> bool {
        self.side
            .is_none_or(|side| side == self.controller.game().current())
    }
}

/// The whole app without a window: setup screen, lobby, board match, or a
/// capture-triggered 3D arena duel.
pub struct AppState {
    pub(super) size: Size,
    pub(super) setup: Setup,
    pub(super) session: Option<Session>,
    pub(super) online: Option<Online>,
    pub(super) arena: Option<ArenaState>,
    pub(super) network: Box<dyn Network>,
}

impl AppState {
    /// An app that cannot reach other phones.
    pub fn new(size: Size) -> AppState {
        AppState::with_network(size, Box::new(NoNetwork))
    }

    pub fn with_network(size: Size, network: Box<dyn Network>) -> AppState {
        AppState {
            size,
            setup: Setup::default(),
            session: None,
            online: None,
            arena: None,
            network,
        }
    }

    pub fn size(&self) -> Size {
        self.size
    }

    pub fn resize(&mut self, size: Size) {
        self.size = size;
    }

    pub fn setup(&self) -> Setup {
        self.setup
    }

    /// `None` while no match is showing.
    pub fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    /// `None` when not playing or arranging an online match.
    pub fn online(&self) -> Option<&Online> {
        self.online.as_ref()
    }

    /// `None` when no capture duel is active.
    pub fn arena(&self) -> Option<&ArenaState> {
        self.arena.as_ref()
    }

    pub fn arena_mut(&mut self) -> Option<&mut ArenaState> {
        self.arena.as_mut()
    }

    /// Applies the outcome of a finished capture duel back to the board.
    pub fn apply_arena_action(&mut self, action: ArenaAction) {
        match action {
            ArenaAction::Stay => {}
            ArenaAction::Cancel => {
                self.arena = None;
            }
            ArenaAction::Finish { target, outcome } => {
                self.arena = None;
                if let Some(session) = self.session.as_mut() {
                    match outcome {
                        DuelOutcome::AttackerWon => {
                            let _ = session
                                .controller
                                .finish_capture_won(target.from, target.to);
                        }
                        DuelOutcome::DefenderWon => {
                            let _ = session
                                .controller
                                .finish_capture_lost(target.from, target.to);
                        }
                        DuelOutcome::Ongoing => {}
                    }
                }
            }
        }
    }

    pub fn addresses(&self) -> Vec<String> {
        self.network.addresses()
    }

    /// Handles one press. `seed` feeds the coin flip or capture duel draft.
    pub fn press(&mut self, at: Point, seed: u64) {
        if let Some(arena) = self.arena.as_mut() {
            let action = arena.press_ui(self.size, at);
            self.apply_arena_action(action);
        } else if self.session.is_some() {
            self.press_match(at, seed);
        } else if self.online.is_some() {
            self.press_lobby(at);
        } else {
            self.press_setup(at, seed);
        }
    }

    fn press_setup(&mut self, at: Point, seed: u64) {
        match MenuLayout::new(self.size).action_at(at) {
            Some(MenuAction::Start) => self.session = Some(Session::new(self.setup, seed, None)),
            Some(MenuAction::Online) => self.online = Some(Online::new()),
            Some(action) => self.setup.apply(action),
            None => {}
        }
    }

    fn press_match(&mut self, at: Point, seed: u64) {
        let layout = Layout::new(self.size);
        let Some(session) = self.session.as_mut() else {
            return;
        };
        if matches!(session.controller.game().phase(), Phase::Over { .. }) {
            if layout.rematch_button().contains(at) {
                self.rematch(seed);
            } else if layout.overlay_menu_button().contains(at) {
                self.leave_match();
            }
            return;
        }
        if layout.menu_button().contains(at) {
            if session.leave_armed {
                self.leave_match();
            } else {
                session.leave_armed = true;
            }
            return;
        }
        session.leave_armed = false;
        if !session.my_turn() {
            return;
        }
        let outcome = if layout.pass_button().contains(at) {
            session.controller.tap(Tap::Pass)
        } else if let Some(cell) = layout.cell_at(at) {
            // Local capture attempts enter the 3-pick card draft and 3D arena
            // duel instead of capturing immediately on the board.
            if session.side().is_none() {
                if let Some((from, to)) = session.controller.pending_capture(cell) {
                    let attacker = session.controller.game().current();
                    let target = CaptureTarget {
                        from,
                        to,
                        attacker,
                        defender: attacker.other(),
                    };
                    self.arena = Some(ArenaState::for_capture(seed, target));
                    return;
                }
            }
            session.controller.tap(Tap::Cell(cell))
        } else {
            return;
        };
        let applied = matches!(outcome, Outcome::Applied(_));
        if let (true, Some(action)) = (applied, session.controller.last_action()) {
            if let Some(online) = self.online.as_mut() {
                let seq = online.take_seq();
                self.network.send(Msg::Move { seq, action });
            }
        }
    }

    fn rematch(&mut self, seed: u64) {
        match self.online.as_ref().map(Online::hosting) {
            None => self.session = Some(Session::new(self.setup, seed, None)),
            Some(true) => self.host_match(seed),
            Some(false) => {
                self.network.send(Msg::Again);
                if let Some(session) = self.session.as_mut() {
                    session.asked_again = true;
                }
            }
        }
    }

    fn leave_match(&mut self) {
        self.session = None;
        self.arena = None;
        if self.online.take().is_some() {
            self.network.leave();
        }
    }
}
