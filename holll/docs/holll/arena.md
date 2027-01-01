# holll / arena

## Overview

The 3D duel that decides a capture. When a player taps a capturable enemy piece
in a local match, the arena runs a three-pick card draft, then a first-person
duel over floating platforms, and applies the winner back to the board. This
part covers the raylib-free simulation and the app state around it. Screen
layout, input and drawing are in [arena-view](arena-view.md); the first-person
hands and camera are in [anim](anim.md). Research behind the movement and look
is in [design/arena.md](../design/arena.md).

## Modules

### `src/simulation/arena/mod.rs`

**What it does:** Re-exports the arena types from `cards`, `combat`,
`movement`, `spells`, `tuning` and `world`. No raylib types.

**Decisions:** Vectors come from `mid-math`, at the same mid-engine revision as
`mid-net`, instead of a local type.

### `src/simulation/arena/tuning.rs`

**What it does:** Every movement and combat number, in metres and seconds. Run
speed is 10 m/s, a jump rises about 2 m, the highest ledge that can be grabbed
is 2.45 m above the feet, a dash covers about 4 m, and an ice slide reaches
25 m/s and lasts up to 2.8 s.

### `src/simulation/arena/world/mod.rs`

**What it does:** Module list for the arena geometry.

### `src/simulation/arena/world/aabb.rs`

**What it does:** Box overlap with a small slack, and the ray slab test used by
beams, pull and ledge checks.

### `src/simulation/arena/world/block.rs`

**What it does:** Solid blocks and their kinds (board, platform, wall, ledge,
cover, conjured glass), cover damage stages, and the half-turn mirror used by
the layout.

### `src/simulation/arena/world/features.rs`

**What it does:** The ice ring (only its top and underside are solid), ice left
by Ring of Ice, water orbs, the surface under the feet, and far scenery.

### `src/simulation/arena/world/arena.rs`

**What it does:** The arena's contents and queries: clearance, cover damage,
expiry of conjured things, ice underfoot, water, and ray hits.

### `src/simulation/arena/world/layout.rs`

**What it does:** Builds the arena from the owner's sketch: a 22 by 18 m board
to start on with two low walls and a side step, a wide home platform across a
gap, tall walls to bounce between, great pillars at the edges, stepping stones
over the void and one low slab to catch a fall, and the ice ring under the sun
in the middle.

**Decisions:** The second half is the first turned 180 degrees, so neither side
is favoured. The seed only nudges side platforms and places scenery. The low
walls stand 3.5 m in from the board's far edge so vaulting one lands on stone.

### `src/simulation/arena/movement/mod.rs`

**What it does:** The player's body and the order of one fixed step: timers, a
vault if one is running, dash, swimming or sliding and steering, pull, jump,
gravity, collision, then catching a ledge in the air.

**Decisions:** A vault is a scripted motion that ignores input until it ends,
so nothing can turn it into a wall bounce half way.

### `src/simulation/arena/movement/input.rs`

**What it does:** One step of intent (jump and dash are single presses, slide is
held), movement events, and the stick direction from yaw.

### `src/simulation/arena/movement/ledge.rs`

**What it does:** Finds an edge ahead: the body's footprint is swept against
each box, the face must be roughly faced, the top must be between a step and the
reach, and the landing and the headroom must be clear.

**Decisions:** The usual probe forward, then down onto the top, done exactly
against boxes. An obstacle is vaulted over only when it is thin and something
lies within 5 m below the far side; otherwise it is climbed.

### `src/simulation/arena/movement/vault.rs`

**What it does:** Moves the body over or onto a ledge: up first, then across, in
0.2 s plus 0.09 s per metre of rise. Going over keeps at least 7.5 m/s forward.

### `src/simulation/arena/movement/jump.rs`

**What it does:** What a jump press means, in order: a burst out of water, a
ledge ahead (where the player moves, else where they look), a jump from the
ground (long from a slide), or a wall bounce. It also catches a ledge the player
is falling short of while pushing at it.

**Decisions:** A reachable ledge always wins, so only walls too tall to climb
bounce. A bounce keeps speed along the wall, pushes out at 10 m/s, and can be
used once per wall per time in the air.

### `src/simulation/arena/movement/slide.rs`

**What it does:** Sliding, held or tapped. On ice it starts at lower speed,
boosts harder, drags less and lasts longer, and running onto ice mid-slide
gives a fresh push.

### `src/simulation/arena/movement/steer.rs`

**What it does:** Ground and air control, and the bleed of speed above a run.
Ice keeps momentum.

### `src/simulation/arena/movement/collide.rs`

**What it does:** Sweeps each axis in short steps, steps up small lips, records
the wall touched, and lands on the ring.

### `src/simulation/arena/movement/burst.rs`

**What it does:** The dash (once per airtime), the Force Pull tether, and
swimming, which floats the body up and lets a jump burst out.

### `src/simulation/arena/combat/mod.rs`

**What it does:** One duel: state, constructors, the fixed step, timers, falls
and waves.

**Decisions:** `step_frame` holds presses until a tick runs. At 60 fps a frame
can be a hair shorter than a tick, and a press on that frame was lost.

### `src/simulation/arena/combat/types.rs`

**What it does:** Duel input and events, enemies, projectiles, beams, effects,
the pull state and the outcome.

### `src/simulation/arena/combat/casting.rs`

**What it does:** Casts a spell when ready, launches bolts, and throws magma
punches, alternating arms.

**Decisions:** While Magma Hands burns, the second button punches instead of
casting; its cooldown starts when the magma goes out. Force Pull spends nothing
when there is nothing to pull.

### `src/simulation/arena/combat/force.rs`

**What it does:** Aim assisted targeting for Force Pull (a foe within about 17
degrees of the crosshair, else a platform top near the aim, else the exact
point hit), then the yank on the foe or the tether on the player. Works in the
air.

### `src/simulation/arena/combat/utility.rs`

**What it does:** Ring of Ice (knockback and a 7 m sheet of ice), Force Shield,
Wind Geyser, the still water orb, Stone Wall and Glass Platform.

### `src/simulation/arena/combat/projectiles.rs`

**What it does:** Bolt travel, hits, piercing, glass shards and the returning
axe.

### `src/simulation/arena/combat/damage.rs`

**What it does:** Damage to cover, enemies and the player, respawns, and the
enemy under a ray.

### `src/simulation/arena/combat/beams.rs`

**What it does:** Electric Zap and the Antimatter Beam, and expiry of beams and
effects.

### `src/simulation/arena/combat/enemies.rs`

**What it does:** The defender and practice waves, which stay on the far home
platform.

### `src/simulation/arena/spells.rs`

**What it does:** All 16 spells and their numbers.

- Primary (7): `Fireball`, `ElectricZap`, `WindSlice`, `LightAxe`,
  `AntimatterBeam`, `GlassBall`, `TripleLight`.
- Secondary (9): `RingOfIce`, `ForceShield`, `ForcePull`, `WindGeyser`,
  `StoneWall`, `LightningBird`, `GlassPlatform`, `MagmaHands`, `BigWaterBall`.

### `src/simulation/arena/cards.rs`

**What it does:** `StatKind` (health, speed, damage, jump, mana), boost tiers
5 to 100 percent that stack, and the three round draft (base spell, secondary
magic, boost card) with a 10 second countdown that picks for the player.

### `src/app/arena.rs`

**What it does:** The `Draft`, `Playing`, `Paused` and `Result` phases for a
capture. After each tick it turns duel events into hand cues and updates the
camera, so hands and camera share one pose.

### `src/app/state.rs`

In local matches, tapping a capturable enemy piece opens the arena instead of
applying the capture. Online matches capture directly until duel netcode exists.

### `src/simulation/rules/game.rs`

Adds `is_legal_capture` and `repel_capture`, so a failed capture sends the
attacker back to an open start-edge cell and passes the turn to the defender.

### `src/ui/controller.rs`

Adds `pending_capture`, `finish_capture_won` and `finish_capture_lost`, so the
app can pause before applying a capture and resolve it after the duel.

## Tests

### `tests/integration/arena.rs`

Level mirroring and clear spawns, box tests, running, sliding and long jumps,
vaulting instead of bouncing at short walls, climbing over the void, wall
bounces on tall walls, dash limits, faster and longer ice slides, water lift,
pull, the ring and its hole, cover breaking, spell and boost numbers, the draft,
spell casting, magma punches, the water orb, ice underfoot, Force Pull in the
air, latched presses, both capture outcomes, and the layouts on phone screens.

## CI and Workflows

- `.github/workflows/ci.yml` checks formatting, Clippy with warnings denied and
  the workspace tests.
- `.github/workflows/android.yml` builds the ARMv7 APK. See
  [build/android.md](../build/android.md).

## Fixes and Problems

### `src/simulation/arena/movement/jump.rs`

- A short wall threw the player back. The touch jump button counted as pressed
  every frame it was held, so it fired a wall bounce as soon as the body left
  the ground against the wall, and 2 m cover was above the old vault limit.
  Presses are now single, ledges are tried first, and the reach is 2.45 m.

### `src/simulation/arena/movement/ledge.rs`

- Vaulting a wall on the board's far edge dropped the player into the abyss.
  Going over now needs ground past the wall.

### `src/simulation/arena/combat/force.rs`

- Force Pull seemed dead in the air: it needed an exact ray hit, spent mana on a
  miss, and ground steering cancelled it.

### `src/simulation/arena/combat/mod.rs`

- Presses on short frames were dropped.

### `src/app/arena.rs`

- The standalone main menu arena button was removed; the arena only opens on a
  capture.

### Earlier builds

- `E0603` in the renderer from importing `Block` through a private module, and
  `E0308` from `nearest_enemy_except` returning a tuple.
- Online two-phone captures stay direct board captures until duel netcode exists.
