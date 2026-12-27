// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/ui.md, section "src/ui/setup.rs"
// ============================================================================

use super::menu::MenuAction;
use crate::simulation::board::PIECES_PER_PLAYER;
use crate::simulation::rules::{Config, Gates, DEFAULT_QUIET_LIMIT};

const DEFAULT_TARGET: u8 = 10;
const ALL_RULES: [RuleSet; 4] = [
    RuleSet::FarGates,
    RuleSet::TurningGate,
    RuleSet::RandomGate,
    RuleSet::Classic,
];
const QUIET_LIMITS: [Option<u16>; 3] = [Some(DEFAULT_QUIET_LIMIT), Some(60), None];

/// The rule sets offered on the setup screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RuleSet {
    /// Each side enters from its far gates, and the second player opens with
    /// two moves.
    #[default]
    FarGates,
    /// One open gate that turns clockwise after every move.
    TurningGate,
    /// One open gate that jumps at random after every move.
    RandomGate,
    /// All four gates and nothing else.
    Classic,
}

impl RuleSet {
    pub fn next(self) -> RuleSet {
        match self {
            RuleSet::FarGates => RuleSet::TurningGate,
            RuleSet::TurningGate => RuleSet::RandomGate,
            RuleSet::RandomGate => RuleSet::Classic,
            RuleSet::Classic => RuleSet::FarGates,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            RuleSet::FarGates => "Far gates",
            RuleSet::TurningGate => "Turning gate",
            RuleSet::RandomGate => "Random gate",
            RuleSet::Classic => "Classic",
        }
    }

    pub fn summary(self) -> &'static str {
        match self {
            RuleSet::FarGates => "Use your far gates. Second player opens with two moves.",
            RuleSet::TurningGate => "One gate is open. It turns after every move.",
            RuleSet::RandomGate => "One gate is open. It jumps after every move.",
            RuleSet::Classic => "All four gates are open to both sides.",
        }
    }

    fn apply(self, config: Config) -> Config {
        match self {
            RuleSet::FarGates => config.with_gates(Gates::Far).with_double_reply(true),
            RuleSet::TurningGate => config.classic().with_gates(Gates::Turning { every: 1 }),
            RuleSet::RandomGate => config.classic().with_gates(Gates::Random),
            RuleSet::Classic => config.classic(),
        }
    }
}

/// The choices made before a match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Setup {
    target: u8,
    rules: RuleSet,
    limit: usize,
}

impl Default for Setup {
    fn default() -> Self {
        Setup {
            target: DEFAULT_TARGET,
            rules: RuleSet::default(),
            limit: 0,
        }
    }
}

impl Setup {
    /// Pieces each side has to get into the hole to win.
    pub fn target(&self) -> u8 {
        self.target
    }

    pub fn rules(&self) -> RuleSet {
        self.rules
    }

    /// Moves without a score before the match is called, if limited.
    pub fn quiet_limit(&self) -> Option<u16> {
        QUIET_LIMITS[self.limit]
    }

    /// The choices as small numbers, for sending to the other phone.
    pub fn to_wire(&self) -> (u8, u8, u8) {
        let rules = ALL_RULES.iter().position(|&r| r == self.rules).unwrap_or(0);
        (self.target, rules as u8, self.limit as u8)
    }

    /// `None` when the numbers name no choice this version knows.
    pub fn from_wire(target: u8, rules: u8, limit: u8) -> Option<Setup> {
        let limit = usize::from(limit);
        if !(1..=PIECES_PER_PLAYER).contains(&target) || limit >= QUIET_LIMITS.len() {
            return None;
        }
        Some(Setup {
            target,
            rules: *ALL_RULES.get(usize::from(rules))?,
            limit,
        })
    }

    /// Changes one choice. Navigation buttons leave the target unchanged.
    pub fn apply(&mut self, action: MenuAction) {
        let wanted = match action {
            MenuAction::Decrease => self.target.saturating_sub(1),
            MenuAction::Increase => self.target.saturating_add(1),
            MenuAction::Set(target) => target,
            MenuAction::All => PIECES_PER_PLAYER,
            MenuAction::NextRules => {
                self.rules = self.rules.next();
                self.target
            }
            MenuAction::NextLimit => {
                self.limit = (self.limit + 1) % QUIET_LIMITS.len();
                self.target
            }
            MenuAction::Start | MenuAction::Online | MenuAction::Arena => self.target,
        };
        self.target = wanted.clamp(1, PIECES_PER_PLAYER);
    }

    pub fn config(&self) -> Config {
        let base = Config::race(self.target).unwrap_or_else(Config::all);
        self.rules.apply(base).with_quiet_limit(self.quiet_limit())
    }
}
