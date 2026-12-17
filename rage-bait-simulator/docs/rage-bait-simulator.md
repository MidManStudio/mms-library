# rage-bait-simulator

## Overview

Rust package for Rage Bait Simulator. The design brief is recorded in
[design/game-brief.md](design/game-brief.md); implementation and engine
integrations will be documented here as they are added. Android is the first
target platform.

## Parts

- [Game brief](design/game-brief.md) - premise, core loop, hazards, character
  sculpting, camera shifts, and death/card-draft rules.
- [Implementation plan](design/implementation-plan.md) - proposed architecture,
  milestones, validation targets, and unresolved design choices.
- [Android build](build/android.md) - target settings, packaging, and workflow.

## Modules

### `build.rs`

**What it does:** Builds Raylib for Android with the NDK and links Android's
native app glue. Desktop builds use the Raylib binding's normal native build.

**Decisions:**
- Android disables the binding crate's bundled CMake build because its current
  Android target parsing does not correctly handle Rust's standard API-neutral
  target triple. The package builds Raylib with explicit NDK API and ABI values.

### `src/main.rs`

**What it does:** Provides the initial executable entry point.

**Decisions:**
- Starts the shared Raylib application loop for desktop smoke testing.

### `src/lib.rs`

**What it does:** Runs a minimal 3D desert scene and exposes the C `main`
entry point Raylib's Android NativeActivity backend calls.

### `src/touch_controls.rs`

**What it does:** Assigns Android touch fingers to floating movement, camera
look, or an action button and maps them to a frame of input. The button is only
a control spike; nearby-interaction logic is not implemented yet.

**Tests:** Unit tests cover two-axis stick movement, camera drag, and action
button assignment.

## CI and Workflows

- `.github/workflows/ci.yml` - downloads the source archive for the repository's
  SHA-256 object format, then checks Rust formatting, Clippy, and workspace tests.
- `.github/workflows/android.yml` - manually builds, verifies, and uploads an
  ARMv7 debug APK.

## Fixes and Problems
