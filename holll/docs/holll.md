# holll

## Overview

Holll is a two-player board game. Each side starts with 18 pieces on an L-shaped
edge of an 11 by 11 board and tries to get its own pieces into the hole in the
center. The crate holds the rules, the interface models, a 3D arena duel that
decides captures, and a Raylib front end for desktop and Android. The rules are in
[design/rules.md](design/rules.md) and the on-screen behavior is in
[design/interface.md](design/interface.md).

The code is grouped by responsibility. `simulation` and `ui` use no Raylib
types, so their behavior is covered by tests that need no window.

The crate version stays at `0.0.1` while it is in active development, following
the Rust and crate guidelines. Rage Bait Simulator inherits the workspace
version, so the two differ on purpose.

## Parts

- [simulation](holll/simulation.md) - the board, the rules, and their tests.
- [ui](holll/ui.md) - screen layout, setup, tap handling, and their tests.
- [app](holll/app.md) - entry points, window loop, input, drawing, and Android.
- [net](holll/net.md) - two-phone play on the local network.
- [arena](holll/arena.md) - the duel simulation: movement, 16 spells, boost
  cards, the draft, and tests.
- [arena-view](holll/arena-view.md) - the duel HUD, input, renderer and shaders.
- [anim](holll/anim.md) - the first-person hands (FK and IK) and camera.

## CI and Workflows

- `.github/workflows/ci.yml` - runs `cargo fmt --all -- --check`, Clippy with
  warnings denied, and `cargo test --workspace`, which includes this crate.
- `.github/workflows/android.yml` - builds the APK when `holll` is picked in the
  game list. See [build/android.md](build/android.md).
