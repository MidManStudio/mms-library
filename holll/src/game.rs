// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll.md, section "game.rs"
// ============================================================================
use crate::action::{Action, Event, RuleError};
use crate::board::{Board, Coord, Player, PIECES_PER_PLAYER};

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

/// What the game is waiting for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The current player makes a move.
    Move,
    /// The current player, whose piece was just captured, places it back.
    Return,
    Over {
        winner: Player,
    },
}

enum StepKind {
    Move,
    Capture(Player),
}

#[derive(Clone, Debug)]
pub struct Game {
    board: Board,
    scored: [u8; 2],
    current: Player,
    phase: Phase,
    config: Config,
    turn: u32,
}

impl Game {
    /// Opening position. The caller decides `first`, normally by coin flip.
    pub fn new(config: Config, first: Player) -> Game {
        Game::from_board(Board::start(), first, config)
    }

    /// Starts from any position with nothing scored yet.
    pub fn from_board(board: Board, current: Player, config: Config) -> Game {
        Game {
            board,
            scored: [0, 0],
            current,
            phase: Phase::Move,
            config,
            turn: 0,
        }
    }

    pub fn board(&self) -> &Board {
        &self.board
    }

    pub fn current(&self) -> Player {
        self.current
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn config(&self) -> Config {
        self.config
    }

    pub fn scored(&self, player: Player) -> u8 {
        self.scored[player.index()]
    }

    /// Completed moves, passes and captures. Placing a captured piece does not count.
    pub fn turn(&self) -> u32 {
        self.turn
    }

    /// True when an enemy stands next to `at`, ignoring enemies on their own start edge.
    pub fn in_contact(&self, at: Coord, player: Player) -> bool {
        at.neighbors().any(|near| {
            self.board
                .get(near)
                .is_some_and(|other| other != player && !near.is_home(other))
        })
    }

    /// Cells where the pending captured piece may be placed. Empty outside `Phase::Return`.
    pub fn return_options(&self) -> Vec<Coord> {
        match self.phase {
            Phase::Return => return_cells(&self.board, self.current),
            _ => Vec::new(),
        }
    }

    pub fn legal_actions(&self) -> Vec<Action> {
        match self.phase {
            Phase::Over { .. } => Vec::new(),
            Phase::Return => self
                .return_options()
                .into_iter()
                .map(|to| Action::Return { to })
                .collect(),
            Phase::Move => {
                let moves = self.move_actions();
                if moves.is_empty() {
                    vec![Action::Pass]
                } else {
                    moves
                }
            }
        }
    }

    pub fn apply(&mut self, action: Action) -> Result<Event, RuleError> {
        match (self.phase, action) {
            (Phase::Over { .. }, _) => Err(RuleError::GameOver),
            (Phase::Return, Action::Return { to }) => self.do_return(to),
            (Phase::Return, _) | (Phase::Move, Action::Return { .. }) => Err(RuleError::WrongPhase),
            (Phase::Move, Action::Step { from, to }) => self.do_step(from, to),
            (Phase::Move, Action::Enter { from }) => self.do_enter(from),
            (Phase::Move, Action::Pass) => self.do_pass(),
        }
    }

    fn move_actions(&self) -> Vec<Action> {
        let mut actions = Vec::new();
        for from in Coord::all().filter(|&at| self.board.get(at) == Some(self.current)) {
            for to in from.neighbors() {
                if self.check_step(from, to).is_ok() {
                    actions.push(Action::Step { from, to });
                }
            }
            if self.check_enter(from).is_ok() {
                actions.push(Action::Enter { from });
            }
        }
        actions
    }

    fn check_step(&self, from: Coord, to: Coord) -> Result<StepKind, RuleError> {
        let me = self.current;
        if self.board.get(from) != Some(me) {
            return Err(RuleError::NotYourPiece);
        }
        if !from.is_adjacent(to) {
            return Err(RuleError::NotAdjacent);
        }
        if to.is_hole() {
            return Err(RuleError::HoleStep);
        }
        match self.board.get(to) {
            None => Ok(StepKind::Move),
            Some(owner) if owner == me => Err(RuleError::Occupied),
            Some(enemy) if to.is_home(enemy) => Err(RuleError::Immune),
            Some(enemy) => Ok(StepKind::Capture(enemy)),
        }
    }

    fn check_enter(&self, from: Coord) -> Result<(), RuleError> {
        if self.board.get(from) != Some(self.current) {
            return Err(RuleError::NotYourPiece);
        }
        if !from.is_gate() {
            return Err(RuleError::NotAGate);
        }
        if self.in_contact(from, self.current) {
            return Err(RuleError::Contact);
        }
        Ok(())
    }

    fn do_step(&mut self, from: Coord, to: Coord) -> Result<Event, RuleError> {
        let kind = self.check_step(from, to)?;
        let me = self.current;
        self.board.set(from, None);
        self.board.set(to, Some(me));
        self.turn += 1;
        match kind {
            StepKind::Move => {
                self.current = me.other();
                Ok(Event::Moved { from, to })
            }
            StepKind::Capture(victim) => {
                self.current = victim;
                self.phase = Phase::Return;
                Ok(Event::Captured { from, to, victim })
            }
        }
    }

    fn do_enter(&mut self, from: Coord) -> Result<Event, RuleError> {
        self.check_enter(from)?;
        let me = self.current;
        self.board.set(from, None);
        self.scored[me.index()] += 1;
        self.turn += 1;
        if self.scored[me.index()] >= self.config.target {
            self.phase = Phase::Over { winner: me };
        } else {
            self.current = me.other();
        }
        Ok(Event::Scored { player: me, from })
    }

    fn do_return(&mut self, to: Coord) -> Result<Event, RuleError> {
        if !self.return_options().contains(&to) {
            return Err(RuleError::BadReturnCell);
        }
        let player = self.current;
        self.board.set(to, Some(player));
        self.phase = Phase::Move;
        Ok(Event::Returned { player, to })
    }

    fn do_pass(&mut self) -> Result<Event, RuleError> {
        if !self.move_actions().is_empty() {
            return Err(RuleError::MustMove);
        }
        let player = self.current;
        self.current = player.other();
        self.turn += 1;
        Ok(Event::Passed { player })
    }
}

/// Empty start-edge cells of `owner`. When the edge is full (an enemy piece sits on
/// it), any empty ring cell, then any empty cell, so a capture can never get stuck.
fn return_cells(board: &Board, owner: Player) -> Vec<Coord> {
    let empty = |at: &Coord| board.get(*at).is_none() && !at.is_hole();
    let home: Vec<Coord> = Coord::all()
        .filter(|at| at.is_home(owner) && empty(at))
        .collect();
    if !home.is_empty() {
        return home;
    }
    let ring: Vec<Coord> = Coord::all()
        .filter(|at| at.is_ring() && empty(at))
        .collect();
    if !ring.is_empty() {
        return ring;
    }
    Coord::all().filter(empty).collect()
}
