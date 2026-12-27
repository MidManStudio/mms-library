// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/net.md, section "src/net/lan.rs"
// ============================================================================
//! Finding a host on the same Wi-Fi with UDP broadcast.

use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};

const PROBE: &[u8] = b"HOLLL?1";
const REPLY: &[u8] = b"HOLLL!1";
const PROBE_EVERY_MS: u64 = 700;

/// The host's side: answers anyone asking.
pub struct Beacon {
    socket: UdpSocket,
}

impl Beacon {
    pub fn new(port: u16) -> Result<Beacon, String> {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port))
            .and_then(|socket| socket.set_nonblocking(true).map(|()| socket))
            .map_err(|error| format!("could not announce the game: {error}"))?;
        Ok(Beacon { socket })
    }

    pub fn poll(&self) {
        let mut buffer = [0u8; 32];
        while let Ok((length, from)) = self.socket.recv_from(&mut buffer) {
            if &buffer[..length] == PROBE {
                // A lost reply is covered by the next probe.
                let _ = self.socket.send_to(REPLY, from);
            }
        }
    }
}

/// The guest's side: asks the whole network and collects answers.
pub struct Scanner {
    socket: UdpSocket,
    port: u16,
    last_probe: Option<u64>,
}

impl Scanner {
    pub fn new(port: u16) -> Result<Scanner, String> {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))
            .and_then(|socket| {
                socket.set_nonblocking(true)?;
                socket.set_broadcast(true)?;
                Ok(socket)
            })
            .map_err(|error| format!("could not search: {error}"))?;
        Ok(Scanner {
            socket,
            port,
            last_probe: None,
        })
    }

    /// Addresses of hosts that answered since the last call.
    pub fn poll(&mut self, now_ms: u64) -> Vec<IpAddr> {
        if self
            .last_probe
            .is_none_or(|last| now_ms.saturating_sub(last) >= PROBE_EVERY_MS)
        {
            self.last_probe = Some(now_ms);
            for target in broadcast_targets() {
                // Some interfaces refuse broadcast; the others may still work.
                let _ = self
                    .socket
                    .send_to(PROBE, SocketAddr::new(target, self.port));
            }
        }
        let mut found = Vec::new();
        let mut buffer = [0u8; 32];
        while let Ok((length, from)) = self.socket.recv_from(&mut buffer) {
            if &buffer[..length] == REPLY {
                found.push(from.ip());
            }
        }
        found
    }
}

fn broadcast_targets() -> Vec<IpAddr> {
    let mut targets = vec![IpAddr::V4(Ipv4Addr::BROADCAST)];
    for interface in if_addrs::get_if_addrs().unwrap_or_default() {
        if let if_addrs::IfAddr::V4(address) = interface.addr {
            if let Some(broadcast) = address.broadcast {
                targets.push(IpAddr::V4(broadcast));
            }
        }
    }
    targets
}

/// This device's addresses on its networks, for typing into the other phone.
pub fn local_addresses() -> Vec<String> {
    if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter(|interface| !interface.is_loopback())
        .filter_map(|interface| match interface.ip() {
            IpAddr::V4(address) => Some(address.to_string()),
            IpAddr::V6(_) => None,
        })
        .collect()
}
