# MMS Library

A collection of independently maintained MidManStudio games. Each game lives
in a top-level directory and owns its source, data, assets, documentation, and
tests. The root Cargo workspace provides shared build and test commands without
coupling game implementations.

## Games

- [Rage Bait Simulator](rage-bait-simulator/README.md) — initial Rust game
  scaffold.

## Repository commands

```sh
cargo fmt --all -- --check
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

Authored structured game data uses DixScript (`.mdix`). Keep game behavior in
Rust, binary media in each game's `assets/`, and game-specific documentation
inside its `docs/` directory. Add shared code only when multiple games need the
same stable functionality.

Repository-wide documentation and commenting rules are in
[docs/DOCUMENTATION_AND_COMMENTING_GUIDELINES.md](docs/DOCUMENTATION_AND_COMMENTING_GUIDELINES.md).

GitHub Actions runs the workspace checks on pushes and pull requests. Platform
builds such as Android APKs and WebAssembly are added per game when its target
and packaging requirements are known.
