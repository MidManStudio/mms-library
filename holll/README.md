# Holll

Holll is a two-player board game. Each side starts with 18 pieces along an
L-shaped edge of an 11 by 11 board and tries to get its own pieces into a hole
in the center. The rules engine exists and is tested; rendering, input, and an
AI opponent come later.

## Layout

- `src/` - the rules engine, with no rendering or platform dependencies.
- `tests/` - board geometry and rules tests.
- `docs/` - rules, design notes, and per-file documentation for this game.

Run the tests with `cargo test -p holll`. The rules are in
[docs/design/rules.md](docs/design/rules.md).
