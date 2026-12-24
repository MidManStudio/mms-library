// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/simulation.md, section "src/simulation/rules/config.rs"
// ============================================================================
use crate::simulation::board::PIECES_PER_PLAYER;

/// Moves without a score before a match is called.
pub const DEFAULT_QUIET_LIMIT: u16 = 120;

/// Which gates lead into the hole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gates {
    /// All four, for both sides.
    Any,
    /// Each side only uses the two gates away from its start edge.
    Far,
    /// One gate is open. It turns clockwise after every `every` moves.
    Turning { every: u8 },
    /// One gate is open. After every move another one opens at random.
    Random,
}

/// Match settings chosen before play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    target: u8,
    gates: Gates,
    double_reply: bool,
    quiet_limit: Option<u16>,
}

impl Config {
    /// First player to get `target` of their own pieces into the hole wins.
    /// Returns `None` outside `1..=18`.
    pub const fn race(target: u8) -> Option<Config> {
        if target == 0 || target > PIECES_PER_PLAYER {
            None
        } else {
            Some(Config {
                target,
                gates: Gates::Far,
                double_reply: true,
                quiet_limit: Some(DEFAULT_QUIET_LIMIT),
            })
        }
    }

    /// Every piece must go in: a race to the full 18.
    pub const fn all() -> Config {
        Config {
            target: PIECES_PER_PLAYER,
            gates: Gates::Far,
            double_reply: true,
            quiet_limit: Some(DEFAULT_QUIET_LIMIT),
        }
    }

    /// The first rule set: all four gates for both sides and no double reply.
    pub const fn classic(self) -> Config {
        Config {
            gates: Gates::Any,
            double_reply: false,
            ..self
        }
    }

    pub const fn with_gates(self, gates: Gates) -> Config {
        Config { gates, ..self }
    }

    pub const fn with_double_reply(self, double_reply: bool) -> Config {
        Config {
            double_reply,
            ..self
        }
    }

    pub const fn with_quiet_limit(self, quiet_limit: Option<u16>) -> Config {
        Config {
            quiet_limit,
            ..self
        }
    }

    pub const fn target(self) -> u8 {
        self.target
    }

    pub const fn gates(self) -> Gates {
        self.gates
    }

    /// The second player's first turn holds two moves.
    pub const fn double_reply(self) -> bool {
        self.double_reply
    }

    pub const fn quiet_limit(self) -> Option<u16> {
        self.quiet_limit
    }
}
