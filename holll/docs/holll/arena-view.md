# holll / arena view

## Overview

How the duel is controlled and seen: the HUD layout from the owner's sketch,
touch and desktop input, and the raylib renderer with its procedural sky and
shaders. The simulation is in [arena](arena.md) and the hands in
[anim](anim.md).

## Modules

### `src/ui/arena.rs`

**What it does:** Re-exports the HUD and screen layouts.

### `src/ui/arena/hud.rs`

**What it does:** The move stick low on the left, and Spell 1, Spell 2, Jump,
Slide and Dash clustered low on the right, with health and mana top left and
Pause and Quit top right.

**Decisions:** Button positions are offsets from Jump measured from the sketch,
in units of the screen height (less on narrow windows), with a margin of 9
percent of that unit. The stick rests where drawn and floats under a thumb that
lands elsewhere on the left.

### `src/ui/arena/screens.rs`

**What it does:** Draft, pause and result button layouts, sized from the screen
height so they stay large on 1080p phones.

### `src/input/arena.rs`

**What it does:** Builds one frame of input: a single press on menus, duel
controls while playing.

### `src/input/arena/keys.rs`

**What it does:** WASD, mouse look, Space jump, C or Ctrl slide, Shift dash,
left button Spell 1, right button, E or Q Spell 2, P or Escape pause.

### `src/input/arena/touch.rs`

**What it does:** Each finger keeps the job it started with: stick, button or
look. A finger on a button also turns the view when dragged, so the player can
aim while firing or jumping. Spell 1 repeats while held, Slide is held, and
Spell 2, Jump and Dash act once per tap.

### `src/rendering/arena.rs`

**What it does:** Draw order: sky, world, enemies, effects, glass and water,
hands, HUD, then the controls or the draft, pause or result screen. Holds the
sun direction every shader uses.

### `src/rendering/arena/shaders.rs`

**What it does:** One body per shader with a header per platform: GLSL 100 on
Android, GLSL 330 on desktop.

- Sky: computed from each pixel's view ray. A black disk with a ragged yellow
  corona, two drifting bands of noise for the rays, and a gradient into the
  abyss. The noise wraps around the disk, so it has no seam.
- World: gold light from the sun and violet from below, the board's dashed
  grid with studs, ice, haze toward the horizon and a fade into the depths.
  The vertex alpha picks the material.
- Hands: the skin texture, with a moving molten crust weighted by how much of
  each vertex belongs to a hand.
- Water: a fresnel rim, caustics and a wobbling surface.

**Decisions:** A procedural sky rather than a cubemap: no texture memory, sharp
on any screen, and it moves. Fragment shaders ask for `highp` where the GPU has
it, for Mali.

### `src/rendering/arena/gpu.rs`

**What it does:** Loads shaders, the arms mesh and texture, the ring and disc
meshes, and wraps the few raylib calls with no safe binding: mesh upload and
update, mesh drawing, and clearing depth alone.

**Decisions:** Unsafe code is allowed only here and in `app/android.rs`.
Materials are never unloaded, since they borrow shaders and textures that free
themselves.

On screens taller than 720 pixels the sky, world and hands are drawn into a
720 pixel high texture and stretched up, while the HUD stays native. This is
the pixel budget `gfx-testbed` uses on the A13, without changing the window, so
the board screens and touch mapping are untouched.

### `src/rendering/arena/sky.rs`

**What it does:** Draws the sky as one full screen pass before the 3D scene.

### `src/rendering/arena/world.rs`

**What it does:** Platforms and scenery, the ring, spell ice, edge lines and
cover cracks, then glass and water.

### `src/rendering/arena/actors.rs`

**What it does:** Enemies and the shield rings.

### `src/rendering/arena/effects.rs`

**What it does:** Bolts, beams, bursts and the pull line. The player's own bolts
and beams start at the right fingertip.

### `src/rendering/arena/viewmodel.rs`

**What it does:** Draws the hands after clearing depth so walls never cut them,
with the muzzle flash and magma embers.

### `src/rendering/arena/hud.rs`

**What it does:** Bars, crosshair and hit marker, enemy bars, banner, tints for
water and damage, and the top buttons.

### `src/rendering/arena/controls.rs`

**What it does:** The stick and the five round buttons with icons, spell names
and cooldown sweeps.

### `src/rendering/arena/overlays.rs`

**What it does:** The card draft, pause and result screens.

## Tests

Layout checks in `tests/integration/arena.rs` cover margins, overlap and thumb
size on 800x360, 1100x720, 1600x720 and 2408x1080.

The look was checked with screenshots on a virtual display at 1600x720 and
2408x1080, on GL 3.3 and on OpenGL ES 2 (Mesa). The shaders also pass `glslangValidator` as GLSL
ES 1.00. It has not been run on a phone.

## CI and Workflows

The same as [arena](arena.md).

## Fixes and Problems

### `src/rendering/arena/shaders.rs`

- A noise function named `noise3` collided with a GLSL built-in on desktop.

### `src/ui/arena/screens.rs`

- Draft and pause buttons were capped at sizes that looked tiny on a 1080p
  screen.

### `src/input/arena.rs`

- Gates desktop mouse events off while a finger is down, since Android mirrors
  touches as the mouse.
