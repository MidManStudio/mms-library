# sling-worm

## Overview

Portrait-first Android (`armeabi-v7a`, OpenGL ES 2.0) vertical endless slingshot arcade game inside `MidManStudio/mms-library`. Players drag to aim a floppy worm in brief slow motion, bounce off elastic side walls, slice or cling inside falling fruits for boosted launches, collect coins, trigger Rush frenzy mode, dodge explosive and rotten rival-worm fruits, and stay above the spinning blender.

Gameplay balance rules are written in `@tier(low)` Ubel Stratum (`ubel/sling_rules.ubl`), the head kinematics use `mid-math` (`Vec2`) from `Mid-D-Man/mid-engine`, and the 9-segment trailing worm body runs on `jiggle_core` from `MidManStudio/unity-chem-sim` with two-way mass coupling and side-wall plane colliders. Rendering uses `sola-raylib = "=6.4.1"` matching the other games in this repository.

## Modules

### `Cargo.toml`
**What it does:** Declares the `sling-worm` library (`cdylib`, `rlib`) and dependencies (`mid-math` pinned to the same revision as `holll` and `gfx-testbed`, `jiggle_core` pinned to `MidManStudio/unity-chem-sim`, and `sola-raylib = "=6.4.1"` with `nobuild` on Android).

**Decisions:**
- Shares the exact `mid-engine` commit revision used by `holll` and `gfx-testbed` so the workspace compiles one copy of `mid-math`.
- Keeps `jiggle_core` as a git dependency so its zero-dependency Verlet solver builds identically on desktop and `armv7-linux-androideabi`.

### `build.rs`
**What it does:** Compiles `ubel/sling_rules.ubl` into `libsling_rules.a` when `UBEL_BIN` is set (`--ptr-bits 32 --long-bits 32` for ARMv7) and builds `libraylib.a` plus `android_native_app_glue.c` for Android OpenGL ES 2.0.

**Decisions:**
- Gates `ubel-llvm` execution behind `UBEL_BIN` so plain `cargo test --workspace` succeeds without requiring a prebuilt `ubel_stratum` binary, while `.github/workflows/android.yml` builds and links the real Ubel rules into the APK.
- Declares `cargo::rustc-check-cfg=cfg(ubel_rules_linked)` to avoid `unexpected_cfgs` warnings under Clippy `-D warnings`.
- Renames `ANativeActivity_onCreate` in `android_native_app_glue.c` to `sling_worm_native_activity_on_create`, matching `gfx-testbed`.

### `android/AndroidManifest.xml`
**What it does:** Configures the `NativeActivity` entry point for `com.midmanstudio.slingworm` locked to `sensorPortrait`, requiring OpenGL ES 2.0 (`0x00020000`) and loading `libsling_worm.so`.

### `android/build.toml`
**What it does:** Registers `sling-worm` with `scripts/android_build.py` targeting `armv7-linux-androideabi` at API 29.

### `ubel/sling_rules.ubl`
**What it does:** Implements pure `@tier(low)` balance functions (`sw_boost_for_fruit`, `sw_midair_power`, `sw_combo_score`, `sw_rush_gain`, `sw_timescale_for_aim`, `sw_spawn_interval`) compiled to `@ubel_sw_*` symbols.

**Decisions:**
- Keeps every rule numeric and heap-free (`i32`, `float`, `bool`) so the emitted LLVM IR links cleanly into ARMv7 Android without pulling in a GC runtime.

### `ubel/ubel_shim.c`
**What it does:** Supplies minimal `abort()`-backed definitions for `ubel_panic`, `ubel_trap_div_zero`, and `ubel_trap_no_return` when linking `libsling_rules.a`.

### `src/lib.rs`
**What it does:** Crate root denying `unsafe_code` by default and re-exporting `app::run`.

### `src/main.rs`
**What it does:** Desktop entry point calling `sling_worm::run()`.

### `src/android.rs`
**What it does:** Exports `ANativeActivity_onCreate` and `main` for Android's native app glue.

### `src/config.rs`
**What it does:** Holds virtual portrait arena dimensions (`540x960`), physics constants, drag/slow-mo bounds, worm geometry parameters, and coin-unlockable worm palettes.

### `src/rules.rs`
**What it does:** Binds the compiled `@ubel_sw_*` symbols when `ubel_rules_linked` is active and provides an identical scalar fallback otherwise.

**Tests:** Inline unit tests verify mid-air power decay, combo/Rush scoring, and spawn interval clamping.

### `src/worm.rs`
**What it does:** Wraps `jiggle_core::World` to simulate a 9-segment trailing worm chain anchored at the arcade head position with two-way mass coupling (`coupling_passes = 3`, heavier tip mass `2.4`) and left/right `COLLIDER_PLANE` wall bounds.

**Decisions:**
- Converts between screen-space Y-down coordinates and `jiggle_core`'s Y-up meter coordinates at the wrapper boundary so gravity naturally pulls the tail downward.
- Disables `teleport_distance` so rapid slingshot launches whip the tail instead of snapping it back to rest.

**Tests:** Inline test checks that all nodes remain finite and trail behind a moving head across 30 steps.

### `src/sim.rs`
**What it does:** Pure game simulation managing `Title`, `Playing`, and `GameOver` phases, touch/mouse drag slingshot aiming, slow-motion stamina, elastic side-wall bounce arc prediction, fruit slicing vs. clinging, fruit-to-fruit splits, coins, Rush frenzy mode, explosive and rotten rival-worm hazards, juice particles, popups, and palette unlocks.

**Tests:** Inline tests verify trajectory arc wall clamping and blender game-over transition.

### `src/render.rs`
**What it does:** Draws the letterboxed `540x960` portrait arena, scrolling altitude bands, wobbling placeholder fruits, split halves, dotted bounce trajectory arc, capsule-bridged soft-body worm with eyes, spinning blender blades and froth, HUD, title overlay, and game-over overlay using `sola-raylib`.

### `src/app.rs`
**What it does:** Initializes the window, polls touch/mouse pointer input, runs the fixed `60 Hz` simulation accumulator, and drives rendering.

### `tests/mid_engine_stdlib/ecs_handle.ubl`
**What it does:** Experimental `@tier(low)` Ubel Stratum handle wrappers for `mid-ecs` (`World`, spawn/despawn, two-call children/parent idioms).

### `tests/mid_engine_stdlib/jiggle_abi.ubl`
**What it does:** Experimental `@tier(low)` Ubel Stratum extern declarations for `jiggle_core`'s 7 `jgl_*` C exports (ABI v2).

### `tests/mid_engine_stdlib/sling_worm_smoke.ubl`
**What it does:** Combined smoke test checking `mid-ecs` world spawning alongside `jiggle_core` ABI version and struct sizes.

## CI and Workflows

- `.github/workflows/android.yml` - adds `sling-worm` as the default `workflow_dispatch` choice, builds `ubel-llvm` from `MidManStudio/ubel_stratum` (`master`), exports `UBEL_BIN`, enables `-C target-feature=+neon` on ARMv7, and runs `scripts/android_build.py build --game sling-worm`.
- `.github/workflows/ci.yml` - runs `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` including `sling-worm` unit tests.

## Fixes and Problems

### Environment validation
- `rustc`, `cargo`, `clang`, and the Android NDK are not installed in the authoring container, so compilation and APK packaging run through GitHub Actions rather than locally in the container. All Rust, Ubel Stratum, TOML, XML, and workflow syntax was statically checked against the cloned `mms-library`, `mid-engine`, `ubel_stratum`, and `unity-chem-sim` sources.

### `mdix-scaffold` packaging
- `lib_replacements.py` skips dot-prefixed directories such as `.github/` inside archives, so `.github/workflows/android.yml` travels at the archive root as `ROOT_android.yml` with an explicit `overrides::` entry pointing to `.github/workflows/android.yml`.
- Root `Cargo.toml` travels as `ROOT_Cargo.toml` so its override cannot redirect `sling-worm/Cargo.toml`.
