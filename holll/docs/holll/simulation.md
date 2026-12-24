# holll: simulation

The rules engine. It has no Raylib types and no platform code. A front end drives
it through `Game::legal_actions` and `Game::apply`.

## Modules

### `src/simulation/mod.rs`

**What it does:** Declares the `board` and `rules` modules.

### `src/simulation/board/mod.rs`

**What it does:** Re-exports the board types.

### `src/simulation/board/player.rs`

**What it does:** `Player`, either O or X.

### `src/simulation/board/geometry.rs`

**What it does:** `Coord`, the hole, the four gates, neighbors, and the start
edge of each side.

**Decisions:**
- The board is 11 by 11 with the hole as the center cell. The drawn board has 10
  pieces on each edge around an empty middle cell, and the gate marks sit in the
  four cells straight next to the center.
- A start edge is a rule on the coordinate (`Coord::is_home`), so contact,
  immunity, and return cells all read one definition.
- `Coord` fields are private. `Coord::new` is the only way to build one from
  outside the module, so every coordinate is on the board.

**Tests:** `tests/integration/board.rs`

### `src/simulation/board/grid.rs`

**What it does:** `Board`, which holds the pieces. The hole cell is never
occupied, and `Board::set` refuses it.

**Tests:** `tests/integration/board.rs`

### `src/simulation/board/text.rs`

**What it does:** The text form of a board: `Display`, `Board::parse`, and
`ParseError`. Tests use it now and save files can use it later.

**Tests:** `tests/integration/board.rs`

### `src/simulation/rules/mod.rs`

**What it does:** Re-exports the rule types.

### `src/simulation/rules/action.rs`

**What it does:** `Action` (what a player asks for), `Event` (what happened), and
`RuleError` (why an action was refused).

**Decisions:** A refused action leaves the game unchanged, so the interface can
show the reason and let the player try again.

### `src/simulation/rules/coin.rs`

**What it does:** The coin flip that picks who starts.

**Decisions:** The flip is a hash of a seed passed in by the caller. The app
passes the clock, and tests pass fixed numbers.

**Tests:** `tests/integration/rules.rs`

### `src/simulation/rules/config.rs`

**What it does:** `Config` holds the match target, the gate rule (`Gates`),
whether the second player opens with two moves, and the stall limit.

**Decisions:**
- "All must go" is a target of 18, because only a side's own pieces score for it.
- `Config::race` gives the default rules. `classic` turns both fairness rules off.

**Tests:** `tests/integration/variants.rs`

### `src/simulation/rules/contact.rs`

**What it does:** Contact means an enemy in any of the eight neighbors, except an
enemy on its own start edge. It is only used for hole entry. Normal steps and
captures ignore it.

**Tests:** `tests/integration/rules.rs`

### `src/simulation/rules/returns.rs`

**What it does:** The cells where a captured piece may be placed.

**Decisions:** The owner picks an empty cell of their own start edge. A captured
piece was never standing on that edge, so a cell is free unless enemy pieces fill
the rest. Then the outer ring is used.

**Tests:** `tests/integration/rules.rs`

### `src/simulation/rules/game.rs`

**What it does:** `Game` holds the board, the score, whose turn it is, and the
phase. It lists legal actions and applies one at a time.

**Decisions:**
- A piece on its own start edge cannot be captured.
- After a capture the phase becomes `Return` and the turn passes to the owner of
  the captured piece. Placing it does not use a move.
- A pass is only legal when no other action is.
- The second player's first turn holds two moves. A capture ends the turn, so the
  owner of the captured piece always moves next.
- The open gate changes after every completed move, passes included. Placing a
  captured piece is not a move.
- `Game::seeded` draws the gates from the seed, offset so that they do not follow
  the coin flip made from the same seed. `reseed` lets a computer player look
  ahead on a copy without learning which gate opens next.
- The stall limit counts completed moves since the last score. A capture on the
  last counted move ends the match without placing the piece.
- Legal actions are found by trying every step from every piece. That is cheap at
  this size and keeps one code path for checking and listing moves.

**Tests:** `tests/integration/rules.rs`, `tests/integration/variants.rs`

### `tests/integration/main.rs`

**What it does:** Builds all integration tests as one binary. `Cargo.toml` sets
`autotests = false`, so only the files listed here are tests.

### `tests/integration/support.rs`

**What it does:** Small helpers that build positions for tests.

### `tests/integration/board.rs`

**What it does:** Geometry, the opening layout, and the text form. The opening
layout is compared with `tests/fixtures/start_board.txt`.

### `tests/integration/rules.rs`

**What it does:** Movement, captures, immunity, the return phase, hole entry,
contact, winning, passing, and the coin.

### `tests/integration/variants.rs`

**What it does:** Far gates, the two-move turn, turning and random gates, and the
stall limit.

## Fixes and Problems

### `src/simulation/board/text.rs`
- `Board::parse` accepted a piece on the hole cell and stored it there. The parse
  tests caught it. The hole cell is now checked first and only `#` is accepted.

### `src/simulation/rules/game.rs`
- The starter could reach the hole first too easily. Rule sets were added to
  even this out. See `design/balance.md`.
- Both sides could camp next to the gates for ever. The stall limit ends such a
  match.
- Open: with far gates, a strong enough defence still leads to many called
  matches. This needs playtesting.
- Open: early in a match the only free start cell is usually the one the captured
  piece left, so the owner has no real choice where to place it.
