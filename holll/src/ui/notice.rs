// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/ui.md, section "src/ui/notice.rs"
// ============================================================================
use crate::simulation::board::{Coord, CENTER};
use crate::simulation::rules::{Event, RuleError};

/// The last thing worth telling the players.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Notice {
    #[default]
    Quiet,
    Event(Event),
    Rejected(RuleError),
}

impl Notice {
    /// One sentence for the side panel, empty when there is nothing to say.
    pub fn text(&self) -> String {
        match *self {
            Notice::Quiet | Notice::Event(Event::Moved { .. }) => String::new(),
            Notice::Event(Event::Captured { victim, .. }) => {
                let attacker = victim.other().symbol();
                let lost = victim.symbol();
                format!("{attacker} captured a piece. {lost} places it back.")
            }
            Notice::Event(Event::Scored { player, .. }) => {
                format!("{} got a piece into the hole.", player.symbol())
            }
            Notice::Event(Event::Returned { player, .. }) => {
                format!("{} placed the piece. Now move.", player.symbol())
            }
            Notice::Event(Event::Passed { player }) => {
                format!("{} had no move and passed.", player.symbol())
            }
            Notice::Rejected(error) => sentence(&error.to_string()),
        }
    }
}

/// The compass name of a gate.
pub fn gate_name(gate: Coord) -> &'static str {
    if gate.row() < CENTER {
        "north"
    } else if gate.row() > CENTER {
        "south"
    } else if gate.col() > CENTER {
        "east"
    } else {
        "west"
    }
}

fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => format!("{}{}.", first.to_uppercase(), chars.as_str()),
        None => String::new(),
    }
}
