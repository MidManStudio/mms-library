# holll: app

The platform side: entry points, the window loop, input, drawing, and the Android
files. `app/state.rs` is the one file here with no Raylib types.

## Modules

### `build.rs`

**What it does:** On Android, builds Raylib from source and compiles the NDK glue,
with the same steps as Rage Bait Simulator. It does nothing on desktop.

**Decisions:** The glue's `ANativeActivity_onCreate` is renamed and called from a
Rust export, so the symbol survives linking.

### `src/lib.rs`

**What it does:** Module list and the public `run`. Unsafe code is denied for the
crate and allowed only in `app/android.rs` and `rendering/arena/gpu.rs`.

### `src/main.rs`

**What it does:** Desktop entry point.

### `src/app/mod.rs`

**What it does:** Opens the window and runs the loop: resize, read one press,
draw.

**Decisions:** Android asks for a 0 by 0 window, which Raylib replaces with the
display size. A fixed size would be letterboxed. The arena's shaders and meshes
are loaded once, after the window opens.

### `src/app/state.rs`

**What it does:** The setup screen and the match in progress, and what a press
does in each.

**Decisions:** Leaving a match takes two presses on Menu in a row, so one stray
touch does not throw the game away.

**Tests:** `tests/integration/state.rs`

### `src/app/android.rs`

**What it does:** The exported NativeActivity entry points.

### `src/input/mod.rs`

**What it does:** Declares the input module.

### `src/input/pointer.rs`

**What it does:** Reports where the screen was pressed.

**Decisions:** Raylib reports a new touch as a left click, so one check covers
mouse and touch.

### `src/rendering/mod.rs`

**What it does:** Picks what to draw from the app state. Drawing never changes it.

### `src/rendering/theme.rs`

**What it does:** Colors. The board follows the drawn design: white with blue
lines, red O, purple X, a green hole, and yellow gate marks.

### `src/rendering/convert.rs`

**What it does:** Converts interface geometry to Raylib types.

### `src/rendering/text.rs`

**What it does:** Centered, shrunk-to-fit, and wrapped text.

### `src/rendering/widgets.rs`

**What it does:** Buttons.

### `src/rendering/pieces.rs`

**What it does:** Draws an O or an X.

### `src/rendering/board.rs`

**What it does:** The grid, start edges, hole, gate marks, pieces, and
highlights.

**Decisions:** Far gates are marked in the color of the side that may use them.
With one open gate, that gate is framed and joined to the hole, the next one is a
hollow ring, and closed gates are grey.

### `src/rendering/hud.rs`

**What it does:** The side panel: turn, score, open gate, two-move turn, stall
countdown, messages, and the Menu and Pass buttons.

### `src/rendering/overlay.rs`

**What it does:** The end of match panel with the winner or a draw, Rematch, and
Menu.

### `src/rendering/menu.rs`

**What it does:** The setup screen.

### `android/AndroidManifest.xml`

**What it does:** NativeActivity manifest. The screen is locked to portrait.

### `tests/integration/state.rs`

**What it does:** Plays a whole match by pressing screen positions, and covers
the setup screen and leaving a match.

### `src/app/online.rs`

**What it does:** The lobby and the online match. The host plays O and the guest
plays X.

**Decisions:** An action from the other phone is accepted only in order and only
on that player's turn. Anything else ends the match as out of step.

**Tests:** `tests/integration/online.rs`

### `src/rendering/lobby.rs`

**What it does:** Draws the host, join, and waiting screens.

## Fixes and Problems

### `src/rendering/hud.rs`
- The panel kept asking the player to tap a piece after the match had ended. Found
  in screenshots of a scripted match. The hint is now empty once a side has won.
