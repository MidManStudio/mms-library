// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/net.md, section "src/net/mod.rs"
// ============================================================================
//! Two-phone play over the local network, on mid-net and QUIC.

mod lan;
mod link;
mod peer;
pub mod protocol;
mod service;

pub use protocol::Msg;
pub use service::{NetEvent, Network, NoNetwork, Service, DISCOVERY_PORT, GAME_PORT};
