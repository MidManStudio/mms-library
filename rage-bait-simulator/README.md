# Rage Bait Simulator

Rage Bait Simulator is a satirical action-obstacle simulator set in a
sun-baked desert, with Android as the first target. Its initial design is
captured in [the game brief](docs/design/game-brief.md); the current
implementation is an early Raylib scene and Android-input spike.

## Layout

- `src/` — Rust application and game systems, organized by responsibility.
- `data/` — authored game data in DixScript (`.mdix`).
- `assets/` — binary media, grouped by asset type.
- `docs/` — architecture, design, system, and build documentation for this game.
- `tests/` — integration tests and shared test fixtures.

Run the desktop input spike with `cargo run -p rage-bait-simulator`. The
Android debug APK is built manually from GitHub Actions; see
[`docs/build/android.md`](docs/build/android.md).
