// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/net.md, section "src/net/service.rs"
// ============================================================================
//! The one object the app talks to for two-phone play.

use std::net::IpAddr;
use std::sync::mpsc::Receiver;
use std::time::Instant;

use mid_net_transport_quinn::QuinnTransport;
use tokio::runtime::Handle;

use super::lan::{self, Beacon, Scanner};
use super::link::{Link, Listener};
use super::peer::Peer;
use super::protocol::Msg;

pub const DISCOVERY_PORT: u16 = 47810;
pub const GAME_PORT: u16 = 47811;
/// How long a closed connection lives on so that its goodbye gets out.
const LINGER_MS: u64 = 400;

/// Something that happened on the network.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NetEvent {
    HostFound(IpAddr),
    Connected,
    Received(Msg),
    /// The connection failed or ended. The text is for the player.
    Lost(String),
}

/// What the app needs from a network, so tests can stand in for it.
pub trait Network {
    fn host(&mut self) -> Result<(), String>;
    fn search(&mut self) -> Result<(), String>;
    fn join(&mut self, address: IpAddr) -> Result<(), String>;
    fn send(&mut self, msg: Msg);
    fn leave(&mut self);
    /// Call once per frame.
    fn poll(&mut self) -> Vec<NetEvent>;
    fn addresses(&self) -> Vec<String>;
}

/// A device with no networking: every attempt says so.
#[derive(Debug, Default)]
pub struct NoNetwork;

impl Network for NoNetwork {
    fn host(&mut self) -> Result<(), String> {
        Err("networking is not available".to_owned())
    }

    fn search(&mut self) -> Result<(), String> {
        self.host()
    }

    fn join(&mut self, _address: IpAddr) -> Result<(), String> {
        self.host()
    }

    fn send(&mut self, _msg: Msg) {}

    fn leave(&mut self) {}

    fn poll(&mut self) -> Vec<NetEvent> {
        Vec::new()
    }

    fn addresses(&self) -> Vec<String> {
        Vec::new()
    }
}

/// The real network.
pub struct Service {
    discovery_port: u16,
    game_port: u16,
    started: Instant,
    link: Option<Link>,
    beacon: Option<Beacon>,
    listener: Option<Listener>,
    scanner: Option<Scanner>,
    dialing: Option<Receiver<Result<QuinnTransport, String>>>,
    peer: Option<Peer>,
    closing: Vec<(Peer, u64)>,
    failed: Vec<String>,
}

impl Default for Service {
    fn default() -> Self {
        Service::new()
    }
}

impl Service {
    pub fn new() -> Service {
        Service::with_ports(DISCOVERY_PORT, GAME_PORT)
    }

    pub fn with_ports(discovery_port: u16, game_port: u16) -> Service {
        Service {
            discovery_port,
            game_port,
            started: Instant::now(),
            link: None,
            beacon: None,
            listener: None,
            scanner: None,
            dialing: None,
            peer: None,
            closing: Vec::new(),
            failed: Vec::new(),
        }
    }

    fn now_ms(&self) -> u64 {
        u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX)
    }

    fn link(&mut self) -> Result<&Link, String> {
        if self.link.is_none() {
            self.link = Some(Link::new()?);
        }
        self.link
            .as_ref()
            .ok_or_else(|| "networking is not available".to_owned())
    }

    /// Dropping a connection spawns a goodbye task, so every place that may
    /// drop one must be inside the runtime.
    fn runtime(&self) -> Option<Handle> {
        self.link.as_ref().map(Link::handle)
    }

    fn adopt(&mut self, peer: Result<Peer, String>) {
        match peer {
            Ok(peer) => self.peer = Some(peer),
            Err(error) => self.failed.push(error),
        }
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        let runtime = self.runtime();
        let _inside = runtime.as_ref().map(Handle::enter);
        self.peer = None;
        self.closing.clear();
        self.listener = None;
        self.dialing = None;
    }
}

impl Network for Service {
    fn host(&mut self) -> Result<(), String> {
        self.leave();
        let port = self.game_port;
        let listener = self.link()?.listen(port)?;
        self.listener = Some(listener);
        // Hosting still works by typed address when the beacon cannot start.
        self.beacon = Beacon::new(self.discovery_port).ok();
        Ok(())
    }

    fn search(&mut self) -> Result<(), String> {
        self.leave();
        self.scanner = Some(Scanner::new(self.discovery_port)?);
        Ok(())
    }

    fn join(&mut self, address: IpAddr) -> Result<(), String> {
        self.leave();
        let port = self.game_port;
        self.dialing = Some(self.link()?.connect(address, port)?);
        Ok(())
    }

    fn send(&mut self, msg: Msg) {
        if let Some(peer) = self.peer.as_mut() {
            if let Err(error) = peer.send(msg) {
                self.failed.push(error);
            }
        }
    }

    fn leave(&mut self) {
        let runtime = self.runtime();
        let _inside = runtime.as_ref().map(Handle::enter);
        let now = self.now_ms();
        if let Some(mut peer) = self.peer.take() {
            // A failed goodbye only means the other side notices by timeout.
            let _ = peer.send(Msg::Bye);
            peer.poll(now);
            self.closing.push((peer, now + LINGER_MS));
        }
        self.beacon = None;
        self.listener = None;
        self.scanner = None;
        self.dialing = None;
        self.failed.clear();
    }

    fn poll(&mut self) -> Vec<NetEvent> {
        let runtime = self.runtime();
        let _inside = runtime.as_ref().map(Handle::enter);
        let now = self.now_ms();
        for (peer, until) in &mut self.closing {
            peer.poll(now);
            if now >= *until {
                peer.close();
            }
        }
        self.closing.retain(|(_, until)| now < *until);

        let mut events: Vec<NetEvent> = self.failed.drain(..).map(NetEvent::Lost).collect();
        if let Some(beacon) = &self.beacon {
            beacon.poll();
        }
        if let Some(scanner) = self.scanner.as_mut() {
            events.extend(scanner.poll(now).into_iter().map(NetEvent::HostFound));
        }
        if self.peer.is_none() {
            if let Some(transport) = self
                .listener
                .as_ref()
                .and_then(|l| l.incoming.try_recv().ok())
            {
                self.adopt(Peer::host(transport, now));
            }
            if let Some(outcome) = self.dialing.as_ref().and_then(|d| d.try_recv().ok()) {
                self.dialing = None;
                // The nonce only has to differ between attempts.
                let nonce = (now as u32) ^ std::process::id();
                self.adopt(outcome.and_then(|transport| Peer::guest(transport, nonce, now)));
            }
        }
        if let Some(peer) = self.peer.as_mut() {
            events.extend(peer.poll(now));
        }
        events
    }

    fn addresses(&self) -> Vec<String> {
        lan::local_addresses()
    }
}
