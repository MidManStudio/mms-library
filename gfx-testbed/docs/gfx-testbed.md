# gfx-testbed

## Overview

A graphics stress test for low-end Android phones, built on raylib (through
sola-raylib) and `mid-math` from mid-engine. The target is a Samsung SM-A135F:
Mali-G52, 32-bit Android 14. Each graphics experiment is a scene in its own
folder under `src/scenes/`, drawn by the shared code in `src/shared/`, which is
written to be lifted into mid-engine later.

| Button | Choices |
|---|---|
| Scene | Meadow, Blocks |
| GFX | Low, Mid, High, Ultra ("custom" once density or range is changed) |
| VIEW | third person, first person, automatic circuit |
| GRASS | cards, blades, off |
| DENSITY | 1 to 4 |
| RANGE | 28, 44 or 64 m of grass |
| Shape (Blocks only) | Smooth, Terraces, Cubes |

Left thumb: joystick (push far to run). Right thumb: look. JUMP and RUN at the
bottom right. Desktop: WASD, shift, space, mouse drag.

| Level | Grass | Near trees | Trees become cards beyond | Water |
|---|---|---|---|---|
| Low | density 1, 28 m | 1 blob | 24 m | one scrolling layer |
| Mid | density 2, 44 m | 3 blobs | 48 m | flow map |
| High | density 3, 44 m | 5 blobs | 80 m | flow map |
| Ultra | density 4, 64 m | 5 blobs | 170 m | flow map with glints |

The frame time includes the wait for vsync, so it cannot go below about 16.7 ms.
A low frame rate with a small `cpu` figure points at the GPU.

References and research: [references.md](references.md), [research.md](research.md).

## Modules

### `src/lib.rs`
Declares the modules and exports `run`.

### `src/main.rs`
Desktop entry point. `GFX_SHOT=name.png` saves a frame and exits, `GFX_PRESS=0,6`
presses buttons first, `GFX_AT=x,z,yaw` moves the walker. Desktop only.

### `src/app.rs`
Window, scene switching and the main loop. On a notched phone the window is
narrower than the requested buffer, and raylib letterboxes it. The app fills the
whole buffer instead and corrects touch positions to match.

### `src/android.rs`
The NativeActivity entry points, the same as Holll's.

### `src/scenes/mod.rs`
Builds a scene. A scene only implements `shared::field::Land`: ground height,
terrain mesh, rocks and water level.

### `src/scenes/meadow/mod.rs`
The probe grid as rolling ground, with stones in the shallows.

### `src/scenes/blocks/mod.rs` and `src/scenes/blocks/terrain.rs`
Heights quantised into one metre columns, drawn as cubes, as a smooth surface
averaged at the corners, or with two metre terraces. The walker stands on the
same numbers the mesh is built from. Rock shows only on cliffs; boulders sit
under slopes and slabs on ledges.

**Tests:** the walked height matches the mesh, cube faces, terrace treads.

### `src/shared/config.rs`
World sizes and tuning numbers.

### `src/shared/world.rs`
The probe grid: one probe per square metre with height, sun, open sky, dryness
and ground kind, plus trees and their baked shadows. The water level is the
lowest tenth of the ground.

### `src/shared/meshing.rs`
Terrain, grass blades and cards, trees, boxes and rocks as plain vertex arrays
with light baked into the colours.

### `src/shared/field.rs`
Builds every chunk of a scene, streams grass one chunk per frame, culls against
the frustum and draws front to back. Each mesh is one static buffer.

### `src/shared/gpu.rs`
Mesh upload, shader passes and textures. The only module that talks to the GPU.

### `src/shared/shaders.rs`
GLSL for both ES 1.00 and desktop 3.30. Vertex stages are `highp`, because
raylib's default `mediump` tears thin geometry on Mali.

### `src/shared/water.rs`
A flat sheet over low ground. Each vertex carries depth and flow; one packed
cellular noise texture draws highlights and foam. The flow runs along banks and
parts round rocks.

### `src/shared/impostor.rs`
Far trees as cards. One tree is rasterised from eight sides on the CPU at
start-up, and each card is cut into strips trimmed to the outline.

### `src/shared/player.rs`
Walking, running, jumping, swimming depth, a spring-arm third person camera and
the low-poly walker. Grass bends away from its feet.

### `src/shared/input.rs`
Multi-touch joystick, look drag and buttons, as plain logic over touch points.

### `src/shared/settings.rs`
Button state, layout and quality presets.

### `src/shared/hud.rs`
Buttons, statistics and thumb controls.

### `build.rs`
Builds raylib for Android with CMake (OpenGL ES 2.0) and links the native glue.

### `android/AndroidManifest.xml`
A landscape NativeActivity with no permissions.

## CI and Workflows

- `.github/workflows/ci.yml`: format, Clippy with warnings as errors, and tests.
- `.github/workflows/android.yml`: builds the debug APK for `gfx-testbed` and
  turns on NEON, which Rust leaves off for `armv7-linux-androideabi`.

## Fixes and Problems

### `src/app.rs`
- A sky coloured strip showed at the bottom of the screen on the A135F. The
  notch made the window narrower than the buffer. The viewport now fills it.

### `src/shared/player.rs`
- The third person camera ended up inside cube columns. A spring arm now stops
  it short of ground and water.

### `src/shared/shaders.rs`
- Faded grass left specks on distant slopes because leaning tips stayed above
  ground. Faded blades sink below it.

### `src/shared/meshing.rs`
- Grass roots used the 1 m probe height while the ground is drawn every 2 m.
  `surface_height` follows the drawn triangles.

### Toolchain
- sola-raylib 6.4.1 needs Rust 1.80 or newer. CI uses stable and is unaffected.
  Checks on 1.75 need a patched local copy of sola-raylib.
