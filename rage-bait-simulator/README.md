# Rage Bait Simulator

Rage Bait Simulator is a satirical action-obstacle simulator set in a
sun-baked desert. Its initial design is captured in
[the game brief](docs/design/game-brief.md); implementation and engine
dependencies will be added system by system.

## Layout

- `src/` — Rust application and game systems, organized by responsibility.
- `data/` — authored game data in DixScript (`.mdix`).
- `assets/` — binary media, grouped by asset type.
- `docs/` — architecture, design, system, and build documentation for this game.
- `tests/` — integration tests and shared test fixtures.

Run the current scaffold with `cargo run -p rage-bait-simulator`.
