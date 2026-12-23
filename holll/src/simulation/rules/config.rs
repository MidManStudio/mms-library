// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/simulation.md, section "src/simulation/rules/config.rs"
// ============================================================================
use crate::simulation::board::PIECES_PER_PLAYER;

/// Match settings chosen before play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    target: u8,
}

impl Config {
    /// First player to get `target` of their own pieces into the hole wins.
    /// Returns `None` outside `1..=18`.
    pub const fn race(target: u8) -> Option<Config> {
        if target == 0 || target > PIECES_PER_PLAYER {
            None
        } else {
            Some(Config { target })
        }
    }

    /// Every piece must go in: a race to the full 18.
    pub const fn all() -> Config {
        Config {
            target: PIECES_PER_PLAYER,
        }
    }

    pub const fn target(self) -> u8 {
        self.target
    }
}
