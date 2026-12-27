# holll: ui

Screen layout and tap handling. Nothing here uses Raylib types, so every rule
about what a press does is tested without a window.

## Modules

### `src/ui/mod.rs`

**What it does:** Declares the interface modules.

### `src/ui/geometry.rs`

**What it does:** `Point`, `Size`, and `Rect`.

### `src/ui/layout.rs`

**What it does:** Places the board, the side panel, and the in-match buttons for
one screen size, and finds the cell under a point.

**Decisions:**
- A wide screen puts the panel beside the board and a tall screen puts it below.
- All cells are the same size. The drawn board has a narrow center row and
  column, which would leave very small tap targets for the gate cells on a phone.

**Tests:** `tests/integration/layout.rs`

### `src/ui/menu.rs`

**What it does:** Rectangles of the setup screen and the action under a point.

**Tests:** `tests/integration/menu.rs`

### `src/ui/setup.rs`

**What it does:** The choices made before a match: the target (1 to 18, starting
at 10), the rule set (`RuleSet`), and the stall limit.

**Tests:** `tests/integration/menu.rs`

### `src/ui/notice.rs`

**What it does:** Turns the last event or refusal into one sentence, and names
gates by compass direction.

**Tests:** `tests/integration/controller.rs`

### `src/ui/controller.rs`

**What it does:** Turns taps into rule actions and reports what the board should
highlight. One tap selects a piece and the next tap picks its destination.

**Decisions:**
- Tapping your own piece always selects it, even when it is next to the selected
  one.
- Tapping a cell that is not adjacent only deselects.
- A refused move keeps the piece selected and shows the reason.
- The hole is entered by selecting a gate piece and tapping the hole.

**Tests:** `tests/integration/controller.rs`

### `tests/integration/layout.rs`

**What it does:** Hit testing, overlap, and bounds across several screen sizes,
including very small ones.

### `tests/integration/menu.rs`

**What it does:** Setup screen hit testing and target limits.

### `tests/integration/controller.rs`

**What it does:** Selection, moving, refusals, capture placement, hole entry, and
passing.

### `src/ui/lobby.rs`

**What it does:** The stages of the lobby and the buttons of each screen,
including a number pad for typing the host's address.

**Tests:** `tests/integration/online.rs`

## Fixes and Problems

None yet.
