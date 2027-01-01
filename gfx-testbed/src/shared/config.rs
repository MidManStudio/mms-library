// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/shared/config.rs"
// ============================================================================
//! Tuning values. Raise them to push the phone harder.

/// World edge length in metres.
pub const WORLD_SIZE: usize = 256;
/// Chunk edge length in metres.
pub const CHUNK: usize = 32;
/// Chunks along one world edge.
pub const CHUNKS: usize = WORLD_SIZE / CHUNK;
/// Terrain vertex spacing in metres.
pub const TERRAIN_STEP: usize = 2;
pub const SEED: u64 = 0x4D4D_5331;

/// Direction towards the sun. Not normalised.
pub const SUN_DIR: [f32; 3] = [0.55, 0.55, 0.40];
/// Sky and fog colour.
pub const SKY: [u8; 3] = [158, 196, 232];
pub const FOG_START: f32 = 45.0;
pub const FOG_END: f32 = 190.0;

/// Grass clump spacing in metres per density level. Smaller is denser.
pub const CLUMP_SPACING: [f32; 4] = [1.5, 1.05, 0.75, 0.55];
pub const BLADES_PER_CLUMP: u32 = 8;
/// Grass draw distance in metres per range level.
pub const GRASS_RANGE: [f32; 3] = [28.0, 44.0, 64.0];
pub const TREES_PER_CHUNK: u32 = 7;
/// Radius of the automatic camera circuit around the world centre, in metres.
pub const CIRCUIT_RADIUS: f32 = 58.0;
/// Sideways tip movement per metre of height.
pub const WIND: f32 = 0.16;

/// Window buffer on Android. The system scales it up to the 2408x1080 panel.
pub const ANDROID_SIZE: (i32, i32) = (1606, 720);
pub const DESKTOP_SIZE: (i32, i32) = (1606, 720);
