# gfx-testbed

## Overview

A graphics stress test for low-end Android phones, built on raylib (through
sola-raylib) and `mid-math` from mid-engine. The target is a Samsung SM-A135F:
Mali-G52, 32-bit Android 14, 1080x2408.

It draws a 256 m procedural meadow with hills, paths, dry patches, grass and
trees, and prints what each frame costs. The phone is the only profiler we have,
so every number worth knowing is on screen.

Controls:

| Button | Choices |
|---|---|
| GRASS | solid blades, alpha-tested cards, off |
| DENSITY | 1 to 4 (clump spacing 1.5 m down to 0.55 m) |
| RANGE | 28, 44 or 64 m of grass |
| WIND | on, off |
| CAM | automatic circuit, or touch (drag to look, two fingers to walk) |

The automatic circuit is the same on every run, so two settings can be compared.
Research notes behind the design are in [research.md](research.md).

The frame time includes the wait for vsync, so it cannot go below about 16.7 ms
on this phone. A `cpu` figure well under that with a low frame rate points at the
GPU.

## Modules

### `src/lib.rs`
**What it does:** Declares the modules and exports `run`.

### `src/main.rs`
**What it does:** Desktop entry point.

**Decisions:** `GFX_SHOT=name.png` saves a frame after 120 frames and exits.
`GFX_PRESS=0,1` presses buttons first. Both are ignored on Android.

### `src/config.rs`
**What it does:** Every tuning number in one place.

**Decisions:** Android renders into a 1606x720 window buffer and the system
scales it to the panel. This keeps 4x MSAA, which a render texture in raylib
would lose.

### `src/world.rs`
**What it does:** The probe grid. One probe per square metre holds height, sun,
open sky, dryness and ground kind. Trees are placed here and stamp their
shadows into the probes.

**Decisions:**
- One grid feeds terrain, grass and trees, so lighting and masks agree.
- Light is baked at start-up: a march towards the sun for shadows and eight
  directions for open sky. There are no real-time shadow maps.

**Tests:** in the file. Determinism, clamping, the spread of sun and shade,
ground kinds and tree placement.

### `src/meshing.rs`
**What it does:** Builds terrain, grass blades, grass cards, trees and the card
texture as plain vertex arrays.

**Decisions:**
- Colour and light are baked into vertex colours, so the fragment shader does
  almost nothing.
- Blades are opaque triangles. Cards use fewer triangles but discard pixels,
  which costs more on Mali. Both are built so the phone can decide.
- Canopy normals point away from one dome centre, so three blobs light as one.

**Tests:** in the file. Winding, matching chunk edges, ground height, density,
card texture coordinates and alpha.

### `src/render.rs`
**What it does:** Uploads meshes, streams grass one chunk per frame, culls
chunks against the camera frustum and draws them front to back.

**Decisions:**
- Grass is merged into one static buffer per chunk. `DrawMeshInstanced` creates
  and deletes a buffer on every call, and ES 2.0 has no core instancing.
- Every mesh carries each attribute its shader reads. Without vertex array
  objects, raylib enables a missing attribute with no buffer behind it.
- A shader that fails to compile is reported on screen. Raylib otherwise falls
  back to its default shader and only logs a warning.

### `src/shaders.rs`
**What it does:** One vertex body and two fragment bodies (opaque and cutout),
prefixed for GLSL ES 1.00 or GLSL 3.30.

**Decisions:** The vertex stage is `highp`. Raylib's default `mediump` tears
thin geometry on Mali (see Tower-Of-Babylon `docs/phone-rendering.md`).

### `src/settings.rs`
**What it does:** Button state and hit testing.

**Tests:** in the file.

### `src/hud.rs`
**What it does:** Draws the buttons and the statistics panel. Frame time is the
average and worst of the last 90 frames.

**Tests:** in the file.

### `src/app.rs`
**What it does:** Window, camera, input and the main loop.

**Decisions:** The renderer is declared after the raylib handle, so its meshes
are freed while the GL context still exists.

### `src/android.rs`
**What it does:** The NativeActivity entry points, the same as Holll's.

### `build.rs`
**What it does:** Builds raylib for Android with CMake and links the native app
glue. Copied from Holll with the entry symbol renamed. It uses OpenGL ES 2.0.

### `android/AndroidManifest.xml`
**What it does:** A landscape NativeActivity with no permissions.

## CI and Workflows

- `.github/workflows/ci.yml`: format check, Clippy with warnings as errors, and
  tests on Linux.
- `.github/workflows/android.yml`: builds the debug-signed ARMv7 APK when run by
  hand with the game set to `gfx-testbed`. It runs `scripts/android_build.py`,
  which reads `android/build.toml`. For this game it also turns on NEON, which
  Rust leaves off for `armv7-linux-androideabi`.

## Fixes and Problems

### `src/meshing.rs`
- Grass roots used the 1 m probe height while the ground is drawn every 2 m, so
  blades floated or sank. `surface_height` now follows the drawn triangles.

### `src/shaders.rs`
- Faded grass left bright and dark specks on distant slopes, because leaning
  tips stayed above ground. Faded blades now sink below it.

### `src/world.rs`
- The automatic camera flew through canopies. A 5 m band along the circuit is
  kept free of trees.

### `src/android.rs`
- Holll writes `unsafe extern` blocks, which need Rust 1.82. This crate uses
  `extern "C"` so it also checks on 1.75.

### Toolchain
- sola-raylib 6.4.1 needs Rust 1.80 or newer. CI uses stable and is unaffected.
  Checks on 1.75 need a patched local copy of sola-raylib.
