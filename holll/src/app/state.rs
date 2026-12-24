// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/app/state.rs"
// ============================================================================
use crate::simulation::board::Player;
use crate::simulation::rules::{coin_flip, Game, Phase};
use crate::ui::controller::{Controller, Tap};
use crate::ui::geometry::{Point, Size};
use crate::ui::layout::Layout;
use crate::ui::menu::{MenuAction, MenuLayout};
use crate::ui::setup::Setup;

/// One match in progress.
#[derive(Clone, Debug)]
pub struct Session {
    controller: Controller,
    first: Player,
    leave_armed: bool,
}

impl Session {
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
}

/// The whole app without a window: the setup screen or a match.
#[derive(Clone, Debug)]
pub struct AppState {
    size: Size,
    setup: Setup,
    session: Option<Session>,
}

impl AppState {
    pub fn new(size: Size) -> AppState {
        AppState {
            size,
            setup: Setup::default(),
            session: None,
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

    /// `None` while the setup screen is showing.
    pub fn session(&self) -> Option<&Session> {
        self.session.as_ref()
    }

    /// Handles one press. `seed` feeds the coin flip when a match starts.
    pub fn press(&mut self, at: Point, seed: u64) {
        if self.session.is_some() {
            self.press_match(at, seed);
        } else {
            self.press_setup(at, seed);
        }
    }

    fn press_setup(&mut self, at: Point, seed: u64) {
        match MenuLayout::new(self.size).action_at(at) {
            Some(MenuAction::Start) => self.start(seed),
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
                self.start(seed);
            } else if layout.overlay_menu_button().contains(at) {
                self.session = None;
            }
            return;
        }
        if layout.menu_button().contains(at) {
            if session.leave_armed {
                self.session = None;
            } else {
                session.leave_armed = true;
            }
            return;
        }
        session.leave_armed = false;
        if layout.pass_button().contains(at) {
            session.controller.tap(Tap::Pass);
        } else if let Some(cell) = layout.cell_at(at) {
            session.controller.tap(Tap::Cell(cell));
        }
    }

    fn start(&mut self, seed: u64) {
        let first = coin_flip(seed);
        self.session = Some(Session {
            controller: Controller::new(Game::seeded(self.setup.config(), first, seed)),
            first,
            leave_armed: false,
        });
    }
}
