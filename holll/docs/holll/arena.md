# holll / arena

The 3D arena practice mode restored from `docs/handover/arena-wip/` and expanded
with all 16 spells, `+5/+10/+25/+50/+100` stat boost cards across five stats,
breakable covers, a 3-round pre-duel card draft, three enemy archetypes, touch
controls, and a Raylib 3D renderer.

## Modules

### `src/simulation/arena/mod.rs`

Re-exports the arena simulation types so callers import from
`holll::simulation::arena`. Contains no Raylib types.

### `src/simulation/arena/vec3.rs`

Minimal `Copy` 3D vector matching the subset of `mid_math::f32::Vec3` used by
the arena (`new`, `from_array`, `to_array`, `dot`, `cross`, `length`,
`distance`, `normalize_or_zero`, and arithmetic operators). Kept local so
`holll/Cargo.toml` and `Cargo.lock` need no unverified dependency changes
without a local Cargo toolchain; it can later be replaced with `mid-math`.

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

Each spell carries mana cost, cooldown, damage, projectile speed, radius, range,
duration, RGB color, and short summary text.

### `src/simulation/arena/cards.rs`

Defines `StatKind` (`Health`, `Speed`, `Damage`, `Jump`, `Mana`),
`BOOST_TIERS = [5, 10, 25, 50, 100]`, stacking `StatBonuses`, `DerivedStats`,
and `DraftState` (3 rounds: Base Spell, Secondary Magic, Random Boost Card, with
a 10 second countdown that auto-picks card 0 at zero).

### `src/simulation/arena/duel.rs`

Raylib-free combat simulation (`ArenaDuel`). Steps movement on the fixed
`tuning::TICK`, resolves projectile/beam/area spells, spawns temporary stone
walls and glass platforms, cracks and shatters covers, handles enemy
telegraphs/windups across Striker, Sentinel, and Flanker archetypes, and
respawns cleared waves.

### `src/ui/arena.rs`

Pure geometry layouts for `ArenaHudLayout` (left movement pad, right look zone,
jump/slide/primary/secondary touch buttons, top-bar buttons), `DraftLayout`,
`SpellbookLayout` (all 16 spells and the 5x5 boost matrix), and `PauseLayout`.

### `src/input/arena.rs`

Maps desktop keyboard/mouse input (WASD/Arrows, Space, Shift/C/Ctrl, mouse look
and buttons, E/Q, B, R, P/Tab) and multi-touch input (`get_touch_point_count` /
`get_touch_position` with `u32` indices matching `sola-raylib = 6.4.1`) into
`ArenaFrameInput`.

### `src/rendering/arena.rs`

3D Raylib renderer using `begin_mode3D` and `RaylibDraw3D` primitives verified
against `sola-raylib = 6.4.1`. Draws concentric abyss rings, four gate landmark
arches, arena blocks with cobalt/amber/lime trims, cover crack diagonals, enemy
silhouettes with projected 2D HP and telegraph bars, spell projectiles/beams
and area effects, perimeter HUD, touch controls, card draft overlay, spellbook
drawer, and pause overlay.

### `src/app/arena.rs`

State machine for `ArenaPhase::Draft`, `Playing`, `Spellbook`, and `Paused`,
connecting UI hit tests, countdown auto-pick, spell swapping, stat stacking,
and duel stepping.

## Tests

### `tests/integration/arena.rs`

Covers mirrored level generation, AABB slack and ray intersection, run/slide and
long jump, ledge vault and abyss detection, cover damage stages and shattering,
all 16 spell specs, all 5 boost tiers and stacking, 3-round draft timeout
auto-pick, casting Stone Wall/Glass Platform/Force Shield/Fireball in
`ArenaDuel`, and `AppState` navigation from the setup screen into the arena,
spellbook, and back to the menu.

## Fixes and Problems

- `vec3.rs` avoids modifying `holll/Cargo.toml` or `Cargo.lock` to add
  `mid-math` without a local `cargo` toolchain to verify lockfile resolution.
- `android/AndroidManifest.xml` remains `portrait` to avoid disturbing the
  existing board layout; landscape orientation can be switched separately after
  two-phone testing.
- Code was checked by static analysis against `sola-raylib = 6.4.1` crate
  sources, `rustfmt` conventions, and Clippy rules, because `rustc` and `cargo`
  were not available in the authoring environment. Run `Rust CI` and
  `Android APK` on GitHub Actions to verify compilation and tests.
