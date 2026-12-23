# Holll

A two-player board game. Each side starts with 18 pieces along an L-shaped edge of
an 11 by 11 board and tries to get its own pieces into the hole in the center.
Two players share one screen. There is no computer opponent yet.

```sh
cargo run -p holll
cargo test -p holll
```

For Android, run the **Android APK** workflow and pick `holll`.

## Layout

- `src/simulation/` - board and rules, no Raylib.
- `src/ui/` - screen layout and tap handling, no Raylib.
- `src/app/`, `src/input/`, `src/rendering/` - the Raylib front end.
- `android/` - manifest and build settings.
- `assets/`, `data/` - empty for now.
- `tests/` - integration tests and fixtures.
- `docs/` - rules, interface, and per-file notes.
