# rage-bait-simulator

## Overview

Rust package for Rage Bait Simulator. The design brief is recorded in
[design/game-brief.md](design/game-brief.md); implementation and engine
integrations will be documented here as they are added.

## Parts

- [Game brief](design/game-brief.md) - premise, core loop, hazards, character
  sculpting, camera shifts, and death/card-draft rules.

## Modules

### `src/main.rs`

**What it does:** Provides the initial executable entry point.

**Decisions:**
- Keep the initial entry point minimal until implementation begins.

## CI and Workflows

- `.github/workflows/ci.yml` - downloads the source archive for the repository's
  SHA-256 object format, then checks Rust formatting, Clippy, and workspace tests.

## Fixes and Problems
