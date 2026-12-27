# holll / arena

The 3D arena duel mode restored from `docs/handover/arena-wip/` and wired into
the documented Holll capture flow: the arena only opens when a player attempts
to capture an enemy piece on the board, runs the 3-pick card draft (base spell,
secondary magic, random stat boost), then plays the 3D duel and applies the
result back to the board.

## Modules

### `src/simulation/arena/mod.rs`

Re-exports the arena simulation types (`Aabb`, `Arena`, `Block`, `BlockKind`,
`MoveEvent`, `MoveInput`, `Runner`, `RunnerModifiers`, `Vec3`, plus `cards`,
`duel`, `spells`, and `tuning`). Contains no Raylib types.

### `src/simulation/arena/vec3.rs`

Minimal `Copy` 3D vector matching the subset of `mid_math::f32::Vec3` used by
the arena. Kept local so `holll/Cargo.toml` and `Cargo.lock` require no
dependency changes without a local Cargo toolchain; it can later be replaced
with `mid-math`.

### `src/simulation/arena/tuning.rs`

Movement constants from `arena-wip` plus combat constants for base health,
base mana, regeneration, breakable cover HP, temporary block lifetimes, force
shield absorption, force pull range/speed, and the two-attacker enemy cap.

### `src/simulation/arena/aabb.rs`

Axis-aligned bounding boxes with overlap slack (`EPSILON = 0.001`), point
containment, and slab-method ray intersection (`ray_intersect`).

### `src/simulation/arena/level.rs`

Mirrored floating-platform arena layout with `BlockKind::Grid`, `Platform`,
`Wall`, `Ledge`, `Cover`, and `GlassPlatform`. Adds cover health, crack stage
(`0` intact, `1` cracked, `2` critical, `3` broken), temporary TTL countdown,
block removal, and solid-block raycasting.

### `src/simulation/arena/runner.rs`

Restored movement runner supporting run, slide, long jump, coyote time, jump
buffering, wall slide, wall bounce, ledge vault, and abyss fall detection.
Extended with `RunnerModifiers` for Speed and Jump boost cards, `eye_position`,
`add_impulse`, `reset`, and `is_wall_sliding`.

### `src/simulation/arena/spells.rs`

Defines all 16 spells:

- Primary (7): `Fireball`, `ElectricZap`, `WindSlice`, `LightAxe`,
  `AntimatterBeam`, `GlassBall`, `TripleLight`.
- Secondary (9): `RingOfIce`, `ForceShield`, `ForcePull`, `WindGeyser`,
  `StoneWall`, `LightningBird`, `GlassPlatform`, `MagmaHands`, `BigWaterBall`.

### `src/simulation/arena/cards.rs`

Defines `StatKind` (`Health`, `Speed`, `Damage`, `Jump`, `Mana`),
`BOOST_TIERS = [5, 10, 25, 50, 100]`, stacking `StatBonuses`, `DerivedStats`,
and `DraftState` (3 rounds: Base Spell, Secondary Magic, Random Boost Card,
each with a 10 second countdown that auto-picks card 0 at zero).

### `src/simulation/arena/duel.rs`

Raylib-free duel simulation (`ArenaDuel`). `ArenaDuel::for_capture` creates a
1v1 duel against the defending piece carrying the defender's `Player` side,
tracks `DuelOutcome` (`Ongoing`, `AttackerWon`, `DefenderWon`), deals fall
damage in capture mode instead of free respawns, resolves all 16 spells, and
handles breakable covers.

### `src/simulation/rules/game.rs`

Adds `is_legal_capture` and `repel_capture` so a failed capture attempt sends
the attacker back to an open start-edge cell and passes the turn to the
defender without changing any existing rule behavior.

### `src/ui/controller.rs`

Adds `pending_capture`, `finish_capture_won`, and `finish_capture_lost` so the
app layer can pause before applying a legal capture and resolve it once the 3D
arena duel ends.

### `src/ui/arena.rs`

Pure geometry layouts for `ArenaHudLayout` (left movement pad, right look zone,
jump/slide/primary/secondary touch buttons, Pause/Cancel buttons),
`DraftLayout`, `PauseLayout`, and `ResultLayout`.

### `src/input/arena.rs`

Maps desktop keyboard/mouse input and multi-touch input (`get_touch_point_count`
and `get_touch_position` with `u32` indices matching `sola-raylib = 6.4.1`)
into `ArenaFrameInput`.

### `src/rendering/arena.rs`

3D Raylib renderer using `begin_mode3D` and `RaylibDraw3D` primitives verified
against `sola-raylib = 6.4.1`. Imports `Block` and `BlockKind` through their
public re-exports from `crate::simulation::arena`. Colors the defending piece
with `theme::player(duel.defender)` and renders the 3-pick card draft, duel
HUD, touch controls, pause overlay, and duel result overlay.

### `src/app/arena.rs`

State machine for `ArenaPhase::Draft`, `Playing`, `Paused`, and `Result`.
Tracks the originating `CaptureTarget` and emits `ArenaAction::{Stay, Cancel,
Finish}` back to `AppState`.

### `src/app/state.rs`

In local single-phone matches, tapping a legally capturable enemy piece opens
`ArenaState::for_capture` instead of applying the capture immediately. Online
two-phone matches continue using direct board captures until duel netcode is
implemented. The setup screen keeps only the two original play buttons.

## Tests

### `tests/integration/arena.rs`

Covers mirrored level generation, AABB slack and ray intersection, run/slide and
long jump, ledge vault and abyss detection, cover damage stages and shattering,
all 16 spell specs, all 5 boost tiers and stacking, 3-round draft timeout
auto-pick, casting spells in `ArenaDuel`, full capture-triggered flow (3-pick
draft -> duel win -> board capture and `Phase::Return`), and defender-win flow
(attacker returns to start edge and turn passes to defender).

## Fixes and Problems

- Fixed `E0603` in `src/rendering/arena.rs`: import `Block` and `BlockKind`
  from `crate::simulation::arena` rather than the private `level` submodule.
- Fixed `E0308` in `src/simulation/arena/duel.rs`: map `nearest_enemy_except`
  result `Option<(usize, f32)>` to `Option<usize>` with `.map(|(idx, _)| idx)`.
- Removed the standalone main-menu arena button and restored the original setup
  screen (`ui/menu.rs`, `ui/setup.rs`, `rendering/menu.rs`) so the arena only
  opens on a capture attempt as documented.
- Online two-phone capture duels remain direct board captures until
  host-authoritative duel netcode is built.

## v1.0.2 Fixes (Samsung Galaxy A13 Device Feedback)

1. **High-Precision GLES2 Shader & Zero Z-Fighting (`src/rendering/arena.rs`, `src/app/mod.rs`)**:
   - Follows `tower-of-babylon/docs/phone-rendering.md`: loads a copy of raylib's default ES 2.0 shader with `precision highp float;` in the vertex shader (and fragment shader under `GL_FRAGMENT_PRECISION_HIGH`) on Android. Fixes 16-bit vertex rounding tearing thin geometry at 10-40 m on Mali GPUs.
   - Removes the coplanar `draw_grid(20, 5.0)` at `y = 0`, inflates solid block wireframes by `6 cm`, offsets dual-sided cover cracks by `5 cm`, lifts ground rings to `14 cm`, adds raised non-overlapping runway stripes (`+5 cm`) on `Grid`/`Platform` slabs for unmistakable speed perception, and draws translucent glass platforms and FX after all opaque geometry.
2. **Full-Game Landscape Orientation (`android/AndroidManifest.xml`, `src/ui/arena.rs`)**:
   - Switches `android:screenOrientation` from `portrait` to `sensorLandscape`.
   - Tightens `DraftLayout` and `ArenaHudLayout` proportions for wide short viewports (`800x360`, `1600x720`, `1100x720`).
3. **Hidden Face-Down Card Draft with Flip Animation (`src/simulation/arena/cards.rs`, `src/app/arena.rs`, `src/rendering/arena.rs`)**:
   - All 3 cards start face-down (`?` mystery backs with round-colored border and inner frame).
   - Picking a card triggers a `0.34 s` horizontal flip animation and holds the revealed face for `1.15 s` (or tap again to advance immediately). Timeout auto-picks a hidden card and flips it open before advancing.
   - Displays a compact picked-card loadout strip (`1: ... | 2: ... | 3: ...`).
4. **Persistent Multi-Touch Movement (`src/input/arena.rs`, `src/rendering/arena.rs`)**:
   - Gates desktop mouse events off whenever `touch_count > 0`, preventing Android touch-to-mouse emulation from hijacking firing when dragging the joystick.
   - Tracks `move_touch_id` and `look_touch_id` across frames via `get_touch_point_id` so thumbs keep steering past the circle edge and move + look + shoot work simultaneously.
   - Draws a live movable thumb knob with directional chevrons and a live `SPD` HUD readout.
