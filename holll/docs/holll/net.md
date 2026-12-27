# holll: net

Two-phone play on the local network. The host and the guest each run the same
rules engine and exchange only actions.

## Modules

### `src/net/mod.rs`

**What it does:** Declares the network modules and re-exports the public types.

### `src/net/protocol.rs`

**What it does:** The messages: `Start` (settings and seed), `Move` (one action
with its number), `Again`, and `Bye`, with their mid-net wire forms.

**Decisions:** Only actions cross the network. The seed makes the coin and the
gates the same on both phones.

### `src/net/peer.rs`

**What it does:** One connection, as a mid-net `Driver` over QUIC, with one
reliable ordered channel.

### `src/net/link.rs`

**What it does:** Listens and connects with `web-transport-quinn`.

**Decisions:**
- The host uses a self signed certificate that the guest does not verify. This
  suits a private Wi-Fi and is not safe on a public one.
- The `ring` crypto backend is used, for the armv7 Android build.

### `src/net/lan.rs`

**What it does:** Finds hosts by UDP broadcast on port 47810 and lists this
phone's addresses.

### `src/net/service.rs`

**What it does:** The `Network` trait the app uses, and `Service`, the real one.
The game itself uses UDP port 47811.

### `tests/integration/online.rs`

**What it does:** Two apps host and join over a real connection on one machine,
play moves, stay identical, and one leaves. It uses ports 47930 to 47932.
Broadcast discovery is not covered by a test.

## Fixes and Problems

### `src/net/service.rs`
- Closing a connection panicked with "there is no reactor running".
  `QuinnTransport`'s `Drop` in mid-net-transport-quinn spawns a task, so it must
  run inside the Tokio runtime. Holll now enters the runtime wherever a
  connection can be dropped. The cause is still in mid-net.
- Open: a phone that sleeps or switches apps for about ten seconds loses the
  match, and there is no way to rejoin.
