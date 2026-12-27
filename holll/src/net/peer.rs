// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/net.md, section "src/net/peer.rs"
// ============================================================================
//! One connected player: a mid-net driver over a QUIC transport.

use std::sync::Arc;

use mid_net::driver::{Driver, DriverConfig, DriverEvent, Fault, Inbound, Schema};
use mid_net::session::{DisconnectReason, SessionEvent};
use mid_net_transport_quinn::QuinnTransport;
use mid_net_wire::{ChannelKind, MessageRegistry};

use super::protocol::{MoveMsg, Msg, SignalMsg, StartMsg};
use super::service::NetEvent;

/// The reliable, ordered channel every game message uses.
const GAME_CHANNEL: u8 = 4;

pub struct Peer {
    driver: Driver<QuinnTransport>,
    connected: bool,
    ended: bool,
}

fn schema() -> Result<Arc<Schema>, String> {
    let fail = |what: &str| format!("network setup failed: {what}");
    let mut registry = MessageRegistry::new(8);
    registry.register::<StartMsg>().map_err(|_| fail("start"))?;
    registry.register::<MoveMsg>().map_err(|_| fail("move"))?;
    registry
        .register::<SignalMsg>()
        .map_err(|_| fail("signal"))?;
    let mut channels = Schema::default_channels(4).map_err(|_| fail("channels"))?;
    channels
        .define(GAME_CHANNEL, ChannelKind::ReliableOrdered)
        .map_err(|_| fail("game channel"))?;
    let control_reliable = mid_net::driver::CONTROL_RELIABLE_CHANNEL;
    let control_datagram = mid_net::driver::CONTROL_DATAGRAM_CHANNEL;
    Schema::new(registry, channels, control_reliable, control_datagram)
        .map(Arc::new)
        .map_err(|_| fail("schema"))
}

impl Peer {
    pub fn guest(transport: QuinnTransport, nonce: u32, now_ms: u64) -> Result<Peer, String> {
        let driver = Driver::client(
            schema()?,
            DriverConfig::default(),
            transport,
            "holll",
            nonce,
            now_ms,
        )
        .map_err(|_| "could not start the connection".to_owned())?;
        Ok(Peer::wrap(driver))
    }

    pub fn host(transport: QuinnTransport, now_ms: u64) -> Result<Peer, String> {
        let driver = Driver::server_end(schema()?, DriverConfig::default(), transport, 1, now_ms)
            .map_err(|_| "could not accept the connection".to_owned())?;
        Ok(Peer::wrap(driver))
    }

    fn wrap(driver: Driver<QuinnTransport>) -> Peer {
        Peer {
            driver,
            connected: false,
            ended: false,
        }
    }

    pub fn send(&mut self, msg: Msg) -> Result<(), String> {
        let sent = match msg {
            Msg::Start {
                target,
                rules,
                limit,
                seed,
            } => self.driver.send_typed(
                GAME_CHANNEL,
                0,
                StartMsg {
                    target,
                    rules,
                    limit,
                    seed,
                },
            ),
            Msg::Move { seq, action } => {
                self.driver
                    .send_typed(GAME_CHANNEL, 0, MoveMsg::new(seq, action))
            }
            Msg::Again => self.driver.send_typed(GAME_CHANNEL, 0, SignalMsg::again()),
            Msg::Bye => self.driver.send_typed(GAME_CHANNEL, 0, SignalMsg::bye()),
        };
        sent.map_err(|error| format!("could not send: {error:?}"))
    }

    pub fn poll(&mut self, now_ms: u64) -> Vec<NetEvent> {
        self.driver.poll(now_ms);
        let mut events = Vec::new();
        if !self.connected && self.driver.is_connected() {
            self.connected = true;
            events.push(NetEvent::Connected);
        }
        while let Some(message) = self.driver.next_message() {
            match decode(message) {
                Some(msg) => events.push(NetEvent::Received(msg)),
                None => events.push(NetEvent::Lost("received something unreadable".to_owned())),
            }
        }
        while let Some(event) = self.driver.next_event() {
            let reason = match event {
                DriverEvent::Session(SessionEvent::Ended(reason)) => format!("{reason:?}"),
                DriverEvent::Fault(Fault::TransportClosed) => "connection closed".to_owned(),
                _ => continue,
            };
            if !self.ended {
                self.ended = true;
                events.push(NetEvent::Lost(format!("Connection lost ({reason}).")));
            }
        }
        events
    }

    pub fn close(&mut self) {
        self.driver.close(DisconnectReason::Normal);
    }
}

fn decode(message: Inbound) -> Option<Msg> {
    let message = match message.downcast::<MoveMsg>() {
        Ok(found) => {
            return found.action().map(|action| Msg::Move {
                seq: found.seq,
                action,
            })
        }
        Err(other) => other,
    };
    let message = match message.downcast::<StartMsg>() {
        Ok(found) => {
            return Some(Msg::Start {
                target: found.target,
                rules: found.rules,
                limit: found.limit,
                seed: found.seed,
            })
        }
        Err(other) => other,
    };
    message.downcast::<SignalMsg>().ok()?.msg()
}
