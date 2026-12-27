// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/net.md, section "src/net/protocol.rs"
// ============================================================================
//! What the two phones say to each other.

use mid_net_wire::{impl_net_serialize, NetMessageType};

use crate::simulation::board::Coord;
use crate::simulation::rules::Action;

const AGAIN: u8 = 0;
const BYE: u8 = 1;

/// A message between the host and the guest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Msg {
    /// Sent by the host: the match settings and the seed for the coin and gates.
    Start {
        target: u8,
        rules: u8,
        limit: u8,
        seed: u64,
    },
    /// One rule action. `seq` counts the actions of the match from 0.
    Move { seq: u32, action: Action },
    /// The sender wants a rematch.
    Again,
    /// The sender is leaving.
    Bye,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct StartMsg {
    pub target: u8,
    pub rules: u8,
    pub limit: u8,
    pub seed: u64,
}

impl_net_serialize!(StartMsg {
    target: raw(),
    rules: raw(),
    limit: raw(),
    seed: raw()
});

impl NetMessageType for StartMsg {
    const ID: u16 = 10;
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MoveMsg {
    pub seq: u32,
    pub kind: u8,
    pub from_row: u8,
    pub from_col: u8,
    pub to_row: u8,
    pub to_col: u8,
}

impl_net_serialize!(MoveMsg {
    seq: raw(),
    kind: raw(),
    from_row: raw(),
    from_col: raw(),
    to_row: raw(),
    to_col: raw()
});

impl NetMessageType for MoveMsg {
    const ID: u16 = 11;
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SignalMsg {
    pub code: u8,
}

impl_net_serialize!(SignalMsg { code: raw() });

impl NetMessageType for SignalMsg {
    const ID: u16 = 12;
}

impl MoveMsg {
    pub fn new(seq: u32, action: Action) -> MoveMsg {
        let (kind, from, to) = match action {
            Action::Step { from, to } => (0, Some(from), Some(to)),
            Action::Enter { from } => (1, Some(from), None),
            Action::Return { to } => (2, None, Some(to)),
            Action::Pass => (3, None, None),
        };
        let cell = |c: Option<Coord>| c.map_or((0, 0), |c| (c.row(), c.col()));
        let ((from_row, from_col), (to_row, to_col)) = (cell(from), cell(to));
        MoveMsg {
            seq,
            kind,
            from_row,
            from_col,
            to_row,
            to_col,
        }
    }

    /// `None` when the message names a cell off the board or an unknown kind.
    pub fn action(&self) -> Option<Action> {
        let from = Coord::new(self.from_row, self.from_col);
        let to = Coord::new(self.to_row, self.to_col);
        match self.kind {
            0 => Some(Action::Step {
                from: from?,
                to: to?,
            }),
            1 => Some(Action::Enter { from: from? }),
            2 => Some(Action::Return { to: to? }),
            3 => Some(Action::Pass),
            _ => None,
        }
    }
}

impl SignalMsg {
    pub fn again() -> SignalMsg {
        SignalMsg { code: AGAIN }
    }

    pub fn bye() -> SignalMsg {
        SignalMsg { code: BYE }
    }

    pub fn msg(&self) -> Option<Msg> {
        match self.code {
            AGAIN => Some(Msg::Again),
            BYE => Some(Msg::Bye),
            _ => None,
        }
    }
}
