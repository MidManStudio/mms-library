// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/ui.md, section "src/ui/setup.rs"
// ============================================================================
use super::menu::MenuAction;
use crate::simulation::board::PIECES_PER_PLAYER;
use crate::simulation::rules::Config;

const DEFAULT_TARGET: u8 = 10;

/// The choices made before a match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    target: u8,
}

impl Default for Setup {
    fn default() -> Self {
        Setup {
            target: DEFAULT_TARGET,
        }
    }
}

impl Setup {
    /// Pieces each side has to get into the hole to win.
    pub fn target(&self) -> u8 {
        self.target
    }

    /// Changes the target. `Start` changes nothing here.
    pub fn apply(&mut self, action: MenuAction) {
        let wanted = match action {
            MenuAction::Decrease => self.target.saturating_sub(1),
            MenuAction::Increase => self.target.saturating_add(1),
            MenuAction::Set(target) => target,
            MenuAction::All => PIECES_PER_PLAYER,
            MenuAction::Start => self.target,
        };
        self.target = wanted.clamp(1, PIECES_PER_PLAYER);
    }

    pub fn config(&self) -> Config {
        Config::race(self.target).unwrap_or_else(Config::all)
    }
}
