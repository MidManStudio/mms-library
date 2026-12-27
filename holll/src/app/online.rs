// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/app/online.rs"
// ============================================================================
//! The lobby, and keeping two phones on the same match.

use std::net::IpAddr;

use super::state::{AppState, Session};
use crate::net::{Msg, NetEvent};
use crate::simulation::board::Player;
use crate::simulation::rules::Phase;
use crate::ui::controller::Outcome;
use crate::ui::geometry::Point;
use crate::ui::lobby::{LobbyAction, LobbyLayout, Stage, MAX_ADDRESS, MAX_HOSTS};
use crate::ui::setup::Setup;

/// The host plays O and the guest plays X. The coin still picks who starts.
const HOST_SIDE: Player = Player::O;
const GUEST_SIDE: Player = Player::X;

#[derive(Clone, Debug)]
pub struct Online {
    stage: Stage,
    hosting: bool,
    /// Number of the next action in the match.
    seq: u32,
}

impl Online {
    pub(super) fn new() -> Online {
        Online {
            stage: Stage::Choose,
            hosting: false,
            seq: 0,
        }
    }

    pub fn stage(&self) -> &Stage {
        &self.stage
    }

    pub fn hosting(&self) -> bool {
        self.hosting
    }

    pub(super) fn take_seq(&mut self) -> u32 {
        let seq = self.seq;
        self.seq += 1;
        seq
    }
}

impl AppState {
    /// Call once per frame to receive from the other phone.
    pub fn update(&mut self, seed: u64) {
        for event in self.network.poll() {
            self.on_network(event, seed);
        }
    }

    pub(super) fn press_lobby(&mut self, at: Point) {
        let Some(online) = self.online.as_mut() else {
            return;
        };
        let Some(action) = LobbyLayout::new(self.size, &online.stage).action_at(at) else {
            return;
        };
        match action {
            LobbyAction::Host => match self.network.host() {
                Ok(()) => {
                    online.hosting = true;
                    online.stage = Stage::Hosting;
                }
                Err(error) => online.stage = Stage::Lost(error),
            },
            LobbyAction::Join => match self.network.search() {
                Ok(()) => {
                    online.stage = Stage::Searching {
                        hosts: Vec::new(),
                        typed: String::new(),
                    };
                }
                Err(error) => online.stage = Stage::Lost(error),
            },
            LobbyAction::Back => {
                if online.stage == Stage::Choose {
                    self.online = None;
                } else {
                    self.network.leave();
                    *online = Online::new();
                }
            }
            LobbyAction::Pick(index) => {
                if let Stage::Searching { hosts, .. } = &online.stage {
                    if let Some(&host) = hosts.get(index) {
                        self.dial(host);
                    }
                }
            }
            LobbyAction::Key(key) => {
                if let Stage::Searching { typed, .. } = &mut online.stage {
                    if typed.len() < MAX_ADDRESS {
                        typed.push(key);
                    }
                }
            }
            LobbyAction::Erase => {
                if let Stage::Searching { typed, .. } = &mut online.stage {
                    typed.pop();
                }
            }
            LobbyAction::Connect => {
                if let Stage::Searching { typed, .. } = &online.stage {
                    if let Ok(host) = typed.parse() {
                        self.dial(host);
                    }
                }
            }
        }
    }

    fn dial(&mut self, host: IpAddr) {
        let result = self.network.join(host);
        if let Some(online) = self.online.as_mut() {
            online.stage = match result {
                Ok(()) => Stage::Connecting,
                Err(error) => Stage::Lost(error),
            };
        }
    }

    fn on_network(&mut self, event: NetEvent, seed: u64) {
        // Anything still arriving after leaving is of no interest.
        let Some(online) = self.online.as_mut() else {
            return;
        };
        match event {
            NetEvent::HostFound(address) => {
                if let Stage::Searching { hosts, .. } = &mut online.stage {
                    if hosts.len() < MAX_HOSTS && !hosts.contains(&address) {
                        hosts.push(address);
                    }
                }
            }
            NetEvent::Connected => {
                if online.hosting {
                    self.host_match(seed);
                }
            }
            NetEvent::Received(msg) => self.on_message(msg, seed),
            NetEvent::Lost(reason) => {
                if online.stage != Stage::Choose {
                    self.fail(reason);
                }
            }
        }
    }

    fn on_message(&mut self, msg: Msg, seed: u64) {
        let Some(online) = self.online.as_mut() else {
            return;
        };
        match msg {
            Msg::Start {
                target,
                rules,
                limit,
                seed: match_seed,
            } if !online.hosting => match Setup::from_wire(target, rules, limit) {
                Some(setup) => {
                    online.seq = 0;
                    self.session = Some(Session::new(setup, match_seed, Some(GUEST_SIDE)));
                }
                None => self.fail("The host runs a different version of the game.".to_owned()),
            },
            Msg::Move { seq, action } => {
                let expected = online.seq;
                let applied = self.session.as_mut().is_some_and(|session| {
                    // Only the other player's own turn, in order, is accepted.
                    seq == expected
                        && !session.my_turn()
                        && matches!(session.controller.apply_remote(action), Outcome::Applied(_))
                });
                if applied {
                    online.seq += 1;
                } else {
                    self.fail("The two phones fell out of step.".to_owned());
                }
            }
            Msg::Again => {
                let finished = self.session.as_ref().is_some_and(|session| {
                    matches!(session.controller.game().phase(), Phase::Over { .. })
                });
                if online.hosting && finished {
                    self.host_match(seed);
                }
            }
            Msg::Bye => self.fail("The other player left.".to_owned()),
            Msg::Start { .. } => {}
        }
    }

    /// The host picks the seed, tells the guest, and both build the same match.
    pub(super) fn host_match(&mut self, seed: u64) {
        let (target, rules, limit) = self.setup.to_wire();
        self.network.send(Msg::Start {
            target,
            rules,
            limit,
            seed,
        });
        if let Some(online) = self.online.as_mut() {
            online.seq = 0;
        }
        self.session = Some(Session::new(self.setup, seed, Some(HOST_SIDE)));
    }

    fn fail(&mut self, reason: String) {
        self.session = None;
        self.network.leave();
        if let Some(online) = self.online.as_mut() {
            *online = Online::new();
            online.stage = Stage::Lost(reason);
        }
    }
}
