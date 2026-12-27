// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/ui.md, section "src/ui/lobby.rs"
// ============================================================================
use std::net::IpAddr;

use super::geometry::{Point, Rect, Size};

/// Longest address that can be typed.
pub const MAX_ADDRESS: usize = 15;
/// Hosts listed at once.
pub const MAX_HOSTS: usize = 3;

/// Where a player is on the way into an online match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Stage {
    Choose,
    Hosting,
    Searching {
        hosts: Vec<IpAddr>,
        typed: String,
    },
    Connecting,
    /// Something went wrong. The text says what.
    Lost(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LobbyAction {
    Host,
    Join,
    Back,
    /// The host at this place in the list.
    Pick(usize),
    Key(char),
    Erase,
    Connect,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LobbyButton {
    pub area: Rect,
    pub label: String,
    pub action: LobbyAction,
    pub primary: bool,
}

/// The rectangles of one lobby screen.
#[derive(Clone, Debug, PartialEq)]
pub struct LobbyLayout {
    pub title: Rect,
    pub message: Rect,
    /// The typed address, on the join screen only.
    pub field: Option<Rect>,
    pub buttons: Vec<LobbyButton>,
}

impl LobbyLayout {
    pub fn new(screen: Size, stage: &Stage) -> LobbyLayout {
        let width = (screen.width * 0.92).min(screen.height * 0.85).max(1.0);
        let left = (screen.width - width) / 2.0;
        // A block placed by shares of the column.
        let block = |x: f32, y: f32, wide: f32, tall: f32| {
            Rect::new(
                left + width * x,
                screen.height * y,
                width * wide,
                screen.height * tall,
            )
        };
        let button = |area: Rect, label: &str, action: LobbyAction, primary: bool| LobbyButton {
            area,
            label: label.to_owned(),
            action,
            primary,
        };
        let mut field = None;
        let mut buttons = Vec::new();
        match stage {
            Stage::Choose => {
                buttons.push(button(
                    block(0.1, 0.34, 0.8, 0.14),
                    "Host a game",
                    LobbyAction::Host,
                    true,
                ));
                buttons.push(button(
                    block(0.1, 0.52, 0.8, 0.14),
                    "Join a game",
                    LobbyAction::Join,
                    true,
                ));
                buttons.push(button(
                    block(0.25, 0.85, 0.5, 0.10),
                    "Back",
                    LobbyAction::Back,
                    false,
                ));
            }
            Stage::Searching { hosts, typed } => {
                for (index, host) in hosts.iter().take(MAX_HOSTS).enumerate() {
                    let area = block(0.0, 0.24 + 0.075 * index as f32, 1.0, 0.065);
                    let label = format!("Join {host}");
                    buttons.push(button(area, &label, LobbyAction::Pick(index), true));
                }
                field = Some(block(0.0, 0.48, 1.0, 0.065));
                let keys = ['1', '2', '3', '4', '5', '6', '7', '8', '9', '.', '0'];
                for (place, key) in keys.into_iter().enumerate() {
                    let area = block(
                        0.34 * (place % 3) as f32,
                        0.56 + 0.075 * (place / 3) as f32,
                        0.32,
                        0.065,
                    );
                    buttons.push(button(area, &key.to_string(), LobbyAction::Key(key), false));
                }
                buttons.push(button(
                    block(0.68, 0.785, 0.32, 0.065),
                    "Erase",
                    LobbyAction::Erase,
                    false,
                ));
                buttons.push(button(
                    block(0.0, 0.88, 0.48, 0.09),
                    "Back",
                    LobbyAction::Back,
                    false,
                ));
                let ready = typed.parse::<IpAddr>().is_ok();
                buttons.push(button(
                    block(0.52, 0.88, 0.48, 0.09),
                    "Connect",
                    LobbyAction::Connect,
                    ready,
                ));
            }
            Stage::Hosting | Stage::Connecting | Stage::Lost(_) => {
                buttons.push(button(
                    block(0.25, 0.85, 0.5, 0.10),
                    "Back",
                    LobbyAction::Back,
                    false,
                ));
            }
        }
        LobbyLayout {
            title: block(0.0, 0.03, 1.0, 0.08),
            message: block(0.0, 0.12, 1.0, 0.11),
            field,
            buttons,
        }
    }

    pub fn action_at(&self, point: Point) -> Option<LobbyAction> {
        self.buttons
            .iter()
            .find(|button| button.area.contains(point))
            .map(|button| button.action)
    }
}
