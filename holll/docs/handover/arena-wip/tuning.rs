// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/tuning.rs"
// ============================================================================
//! Movement numbers, in metres and seconds. Change the feel here.

/// The movement runs in fixed steps of this length.
pub const TICK: f32 = 1.0 / 60.0;
pub const GRAVITY: f32 = 26.0;

pub const RUN_SPEED: f32 = 10.0;
pub const GROUND_ACCEL: f32 = 90.0;
pub const AIR_ACCEL: f32 = 30.0;
/// How fast speed above a run bleeds off while running on the ground.
pub const GROUND_BLEED: f32 = 16.0;
pub const MAX_SPEED: f32 = 22.0;

pub const JUMP_SPEED: f32 = 9.8;
/// Time after leaving a ledge in which a jump still works.
pub const COYOTE_TIME: f32 = 0.10;
/// A jump pressed this long before landing still happens.
pub const JUMP_BUFFER: f32 = 0.12;

pub const SLIDE_MIN_SPEED: f32 = 6.0;
pub const SLIDE_BOOST: f32 = 6.0;
pub const SLIDE_MAX_SPEED: f32 = 17.0;
pub const SLIDE_DRAG: f32 = 5.0;
pub const SLIDE_TIME: f32 = 0.9;
/// Extra forward speed when jumping out of a slide.
pub const LONG_JUMP_BOOST: f32 = 2.5;

pub const WALL_JUMP_UP: f32 = 9.5;
pub const WALL_JUMP_OUT: f32 = 10.0;
/// Time after touching a wall in which a wall jump still works.
pub const WALL_MEMORY: f32 = 0.18;
pub const WALL_SLIDE_SPEED: f32 = 3.5;

/// Ledge heights, above the feet, that can be vaulted.
pub const VAULT_MIN: f32 = 0.25;
pub const VAULT_MAX: f32 = 1.5;

pub const HALF_WIDTH: f32 = 0.35;
pub const STAND_HEIGHT: f32 = 1.8;
pub const SLIDE_HEIGHT: f32 = 0.9;
/// Below this height a player has fallen into the abyss.
pub const KILL_HEIGHT: f32 = -18.0;
