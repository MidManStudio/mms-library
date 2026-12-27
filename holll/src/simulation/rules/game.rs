// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/simulation.md, section "src/simulation/rules/game.rs"
// ============================================================================
use std::cmp::Ordering;

use super::action::{Action, Event, RuleError};
use super::config::{Config, Gates};
use super::contact::in_contact;
use super::returns::return_cells;
use crate::simulation::board::{Board, Coord, Player, GATES};

/// What the game is waiting for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// The current player makes a move.
    Move,
    /// The current player, whose piece was just captured, places it back.
    Return,
    /// `winner` is `None` for a draw.
    Over { winner: Option<Player> },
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
    moves_left: u8,
    double_turn: bool,
    quiet: u16,
    /// Index into `GATES` of the open gate, used by the one-gate rules.
    open: usize,
    random: u64,
}

impl Game {
    /// Opening position. The caller decides `first`, normally by coin flip.
    pub fn new(config: Config, first: Player) -> Game {
        Game::from_board(Board::start(), first, config)
    }

    /// Like `new`, with `seed` picking the first open gate and any random ones.
    pub fn seeded(config: Config, first: Player, seed: u64) -> Game {
        let mut game = Game::new(config, first);
        // Offset so the gate does not follow the coin flip made from the same seed.
        game.random = seed ^ 0x5851_F42D_4C95_7F2D;
        game.open = (game.draw_number() % 4) as usize;
        game
    }

    /// Replaces the random source. A computer player uses this on its own copy
    /// so that looking ahead cannot reveal which gate opens next.
    pub fn reseed(&mut self, seed: u64) {
        self.random = seed;
    }

    /// The one open gate, or `None` when the rules do not close gates.
    pub fn open_gate(&self) -> Option<Coord> {
        match self.config.gates() {
            Gates::Turning { .. } | Gates::Random => Some(GATES[self.open]),
            Gates::Any | Gates::Far => None,
        }
    }

    /// The gate that opens after the open one, when that can be known.
    pub fn next_gate(&self) -> Option<Coord> {
        match self.config.gates() {
            Gates::Turning { .. } => Some(GATES[(self.open + 1) % GATES.len()]),
            _ => None,
        }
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
            moves_left: 1,
            double_turn: false,
            quiet: 0,
            open: 0,
            random: 0,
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

    /// Moves still to take in a two-move turn, or `None` in a normal turn.
    pub fn double_turn(&self) -> Option<u8> {
        self.double_turn.then_some(self.moves_left)
    }

    /// Moves left before the match is called, unless someone scores.
    pub fn moves_until_called(&self) -> Option<u16> {
        self.config
            .quiet_limit()
            .map(|limit| limit.saturating_sub(self.quiet))
    }

    /// The gates the current player may enter from now, pieces and contact aside.
    pub fn entry_gates(&self) -> Vec<Coord> {
        let far_only = self.config.gates() == Gates::Far;
        let open = self.open_gate();
        GATES
            .into_iter()
            .filter(|gate| !far_only || gate.is_far_gate(self.current))
            .filter(|&gate| open.is_none_or(|only| only == gate))
            .collect()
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

    /// True when stepping from `from` onto `to` would legally attempt a capture.
    pub fn is_legal_capture(&self, from: Coord, to: Coord) -> bool {
        self.phase == Phase::Move && matches!(self.check_step(from, to), Ok(StepKind::Capture(_)))
    }

    /// Resolves a failed capture duel: sends the attacker back to an open
    /// start-edge cell and passes the turn to the defender.
    pub fn repel_capture(&mut self, from: Coord, to: Coord) -> Result<Event, RuleError> {
        match self.phase {
            Phase::Over { .. } => return Err(RuleError::GameOver),
            Phase::Return => return Err(RuleError::WrongPhase),
            Phase::Move => {}
        }
        let StepKind::Capture(victim) = self.check_step(from, to)? else {
            return Err(RuleError::WrongPhase);
        };
        let me = self.current;
        self.board.set(from, None);
        let fallback = return_cells(&self.board, me)
            .into_iter()
            .next()
            .unwrap_or(from);
        self.board.set(fallback, Some(me));
        self.turn += 1;
        self.shift_gate();
        self.hand_over(victim);
        self.count_quiet_move();
        Ok(Event::Moved { from, to: fallback })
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
            Some(_) if to.is_ring() => Err(RuleError::Immune),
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
        if self.config.gates() == Gates::Far && !from.is_far_gate(self.current) {
            return Err(RuleError::WrongGate);
        }
        if self.open_gate().is_some_and(|open| open != from) {
            return Err(RuleError::ClosedGate);
        }
        if in_contact(&self.board, from, self.current) {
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
        self.shift_gate();
        let event = match kind {
            StepKind::Move => {
                self.end_move();
                Event::Moved { from, to }
            }
            StepKind::Capture(victim) => {
                // A capture ends the turn, a two-move turn included.
                self.hand_over(victim);
                self.phase = Phase::Return;
                Event::Captured { from, to, victim }
            }
        };
        self.count_quiet_move();
        Ok(event)
    }

    fn do_enter(&mut self, from: Coord) -> Result<Event, RuleError> {
        self.check_enter(from)?;
        let me = self.current;
        self.board.set(from, None);
        self.scored[me.index()] += 1;
        self.turn += 1;
        self.shift_gate();
        self.quiet = 0;
        if self.scored[me.index()] >= self.config.target() {
            self.phase = Phase::Over { winner: Some(me) };
        } else {
            self.end_move();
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
        self.turn += 1;
        self.shift_gate();
        self.end_move();
        self.count_quiet_move();
        Ok(Event::Passed { player })
    }

    /// Moves the open gate on, after a move.
    fn shift_gate(&mut self) {
        match self.config.gates() {
            Gates::Turning { every } if self.turn.is_multiple_of(u32::from(every.max(1))) => {
                self.open = (self.open + 1) % GATES.len();
            }
            Gates::Random => {
                let step = 1 + (self.draw_number() % 3) as usize;
                self.open = (self.open + step) % GATES.len();
            }
            _ => {}
        }
    }

    /// SplitMix64.
    fn draw_number(&mut self) -> u64 {
        self.random = self.random.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.random;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn end_move(&mut self) {
        if self.moves_left > 1 {
            self.moves_left -= 1;
        } else {
            self.hand_over(self.current.other());
        }
    }

    /// Passes the turn. The second player's first turn holds two moves.
    fn hand_over(&mut self, to: Player) {
        self.current = to;
        self.double_turn = self.config.double_reply() && self.turn == 1;
        self.moves_left = if self.double_turn { 2 } else { 1 };
    }

    /// Calls the match when too many moves pass without a score.
    fn count_quiet_move(&mut self) {
        self.quiet = self.quiet.saturating_add(1);
        if self.moves_until_called() == Some(0) {
            let winner = match self.scored(Player::O).cmp(&self.scored(Player::X)) {
                Ordering::Greater => Some(Player::O),
                Ordering::Less => Some(Player::X),
                Ordering::Equal => None,
            };
            self.phase = Phase::Over { winner };
        }
    }
}
