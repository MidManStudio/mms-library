// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/ui.md, section "src/ui/controller.rs"
// ============================================================================
use super::notice::Notice;
use crate::simulation::board::Coord;
use crate::simulation::rules::{Action, Event, Game, Phase, RuleError};

/// A press that reached the match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tap {
    /// A board cell, the hole included.
    Cell(Coord),
    Pass,
}

/// What a press did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Ignored,
    Selected(Coord),
    Deselected,
    Applied(Event),
    Rejected(RuleError),
}

/// What the board should mark for the player about to act.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Highlights {
    pub selected: Option<Coord>,
    pub steps: Vec<Coord>,
    pub captures: Vec<Coord>,
    /// The selected piece can go into the hole.
    pub enter: bool,
    /// Cells where a captured piece may be placed.
    pub returns: Vec<Coord>,
}

/// Turns presses into rule actions: pick a piece, then pick where it goes.
#[derive(Clone, Debug)]
pub struct Controller {
    game: Game,
    selected: Option<Coord>,
    notice: Notice,
    last_action: Option<Action>,
}

impl Controller {
    pub fn new(game: Game) -> Controller {
        Controller {
            game,
            selected: None,
            notice: Notice::Quiet,
            last_action: None,
        }
    }

    pub fn game(&self) -> &Game {
        &self.game
    }

    pub fn notice(&self) -> Notice {
        self.notice
    }

    /// The last action that changed the game, for sending to the other phone.
    pub fn last_action(&self) -> Option<Action> {
        self.last_action
    }

    /// Applies an action chosen on the other phone.
    pub fn apply_remote(&mut self, action: Action) -> Outcome {
        self.apply(action)
    }

    /// True when the current player has no move and must pass.
    pub fn can_pass(&self) -> bool {
        self.game.phase() == Phase::Move && self.game.legal_actions() == [Action::Pass]
    }

    pub fn highlights(&self) -> Highlights {
        let mut marks = Highlights::default();
        match self.game.phase() {
            Phase::Over { .. } => {}
            Phase::Return => marks.returns = self.game.return_options(),
            Phase::Move => {
                marks.selected = self.selected;
                let Some(selected) = self.selected else {
                    return marks;
                };
                for action in self.game.legal_actions() {
                    match action {
                        Action::Step { from, to } if from == selected => {
                            if self.game.board().get(to).is_some() {
                                marks.captures.push(to);
                            } else {
                                marks.steps.push(to);
                            }
                        }
                        Action::Enter { from } if from == selected => marks.enter = true,
                        _ => {}
                    }
                }
            }
        }
        marks
    }

    /// If tapping `at` would legally attempt a capture with the selected piece,
    /// returns `(from, to)` without modifying the board.
    pub fn pending_capture(&self, at: Coord) -> Option<(Coord, Coord)> {
        if self.game.phase() != Phase::Move {
            return None;
        }
        let from = self.selected?;
        self.game
            .is_legal_capture(from, at)
            .then_some((from, at))
    }

    /// Applies a capture after the attacker wins the 3D arena duel.
    pub fn finish_capture_won(&mut self, from: Coord, to: Coord) -> Outcome {
        self.apply(Action::Step { from, to })
    }

    /// Resolves a capture after the defender wins the 3D arena duel.
    pub fn finish_capture_lost(&mut self, from: Coord, to: Coord) -> Outcome {
        match self.game.repel_capture(from, to) {
            Ok(event) => {
                self.selected = None;
                self.last_action = None;
                self.notice = Notice::Event(event);
                Outcome::Applied(event)
            }
            Err(error) => {
                self.notice = Notice::Rejected(error);
                Outcome::Rejected(error)
            }
        }
    }

    pub fn tap(&mut self, tap: Tap) -> Outcome {
        match (self.game.phase(), tap) {
            (Phase::Over { .. }, _) | (Phase::Return, Tap::Pass) => Outcome::Ignored,
            (Phase::Return, Tap::Cell(to)) => self.apply(Action::Return { to }),
            (Phase::Move, Tap::Pass) if self.can_pass() => self.apply(Action::Pass),
            (Phase::Move, Tap::Pass) => Outcome::Ignored,
            (Phase::Move, Tap::Cell(at)) => self.tap_cell(at),
        }
    }

    fn tap_cell(&mut self, at: Coord) -> Outcome {
        if self.game.board().get(at) == Some(self.game.current()) {
            return if self.selected == Some(at) {
                self.select(None)
            } else {
                self.select(Some(at))
            };
        }
        let Some(from) = self.selected else {
            return Outcome::Ignored;
        };
        if at.is_hole() {
            self.apply(Action::Enter { from })
        } else if from.is_adjacent(at) {
            self.apply(Action::Step { from, to: at })
        } else {
            self.select(None)
        }
    }

    fn select(&mut self, piece: Option<Coord>) -> Outcome {
        self.selected = piece;
        if matches!(self.notice, Notice::Rejected(_)) {
            self.notice = Notice::Quiet;
        }
        match piece {
            Some(at) => Outcome::Selected(at),
            None => Outcome::Deselected,
        }
    }

    fn apply(&mut self, action: Action) -> Outcome {
        match self.game.apply(action) {
            Ok(event) => {
                self.selected = None;
                self.last_action = Some(action);
                self.notice = Notice::Event(event);
                Outcome::Applied(event)
            }
            Err(error) => {
                self.notice = Notice::Rejected(error);
                Outcome::Rejected(error)
            }
        }
    }
}
