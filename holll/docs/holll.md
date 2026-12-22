# holll

## Overview

Rules engine for Holll, a two-player board game about getting pieces into a
hole in the center of the board. The crate has no dependencies and no
rendering. A later front end drives it through `Game::legal_actions` and
`Game::apply`. The rules are written up in [design/rules.md](design/rules.md).

The crate version stays at `0.0.1` while it is in active development, following
the Rust and crate guidelines. The other game in this workspace inherits the
workspace version, so the two differ on purpose.

## Modules

### `lib.rs`

**What it does:** Declares the modules, re-exports the public types, and
forbids unsafe code for the whole crate.

### `board.rs`

**What it does:** Board geometry and piece placement. `Coord` is a checked cell
position, `Player` is O or X, and `Board` holds the cells. It also owns the
start edges, the gates, and a text form (`Display` and `Board::parse`) used by
tests and later by save files.

**Decisions:**
- The board is 11 by 11 with the hole as the center cell. The drawn board has
  10 pieces along each edge around an empty middle cell, and the four gate marks
  sit in the four cells straight next to the center, so the center row and
  column are real cells.
- A start edge is a rule on the coordinate (`Coord::is_home`) instead of a
  stored list, so contact, immunity, and the return cells all read the same
  definition.
- `Coord` fields are private. `Coord::new` is the only way to build one from
  outside the crate, so every coordinate is on the board.
- The hole cell is never occupied. `Board::set` refuses it.

**Tests:** `tests/board_tests.rs`. Covers the opening layout against the drawn
board, 18 pieces per side, the half-turn symmetry of the setup, gates, edge
neighbors, the hole, and parse errors.

### `action.rs`

**What it does:** The vocabulary between a front end and the rules: `Action`
(what a player asks for), `Event` (what happened, for animation and logs), and
`RuleError` (why an action was refused).

**Decisions:**
- A refused action leaves the game unchanged, so a UI can show the error and let
  the player try again.
- Capture is a normal `Step` onto an enemy cell. The return of the captured
  piece is its own `Return` action, because the owner makes that choice.

### `game.rs`

**What it does:** The rules. `Game` holds the board, the score, whose turn it is,
and the phase. It lists legal actions and applies one at a time.

**Decisions:**
- Contact means an enemy in any of the eight neighbors, except an enemy on its
  own start edge. It is only checked for hole entry. Normal steps and captures
  ignore it.
- A piece on its own start edge cannot be captured, so a captured piece was
  never standing on its edge and at least one of the 18 edge cells is free
  unless enemy pieces fill the rest. The outer ring fallback covers that case.
- After a capture the phase becomes `Return` and the turn passes to the owner of
  the captured piece. Placing it does not use a move or count as a turn.
- `Config` is a race to a target from 1 to 18. "All must go" is a target of 18,
  because only a side's own pieces score for it.
- The caller picks the first player, so the coin flip stays out of the engine
  and the tests stay deterministic.
- A pass is only legal when no other action is. A win ends the match without
  passing the turn.
- Legal actions are found by trying every step from every piece. That is cheap
  at this size and keeps one code path for checking and listing moves. It can be
  indexed later if an AI needs the speed.

**Tests:** `tests/rules_tests.rs`. Covers movement, captures, start edge
immunity, the return phase and its fallback, gate entry, contact, the exemption
for enemies on their start edge, the race target, passing, and phase errors.

### `tests/board_tests.rs`

Integration tests for `board.rs`. The opening layout test compares the start
position with the text form of the drawn board.

### `tests/rules_tests.rs`

Integration tests for `game.rs`. Positions are built piece by piece so each test
shows only the pieces that matter.

## CI and Workflows

- `.github/workflows/ci.yml` - runs `cargo fmt --all -- --check`, Clippy with
  warnings denied, and `cargo test --workspace`. This crate is covered because
  it is a workspace member.

## Fixes and Problems

### `board.rs`
- `Board::parse` accepted a piece character on the hole cell and stored it
  there. Found by the parse tests before the first delivery. The hole cell is
  now checked first and only `#` is accepted on it.
