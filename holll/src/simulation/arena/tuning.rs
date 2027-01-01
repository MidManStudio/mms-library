// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/tuning.rs"
// ============================================================================

//! Movement and combat numbers, in metres and seconds. Change the feel here.

/// The movement runs in fixed steps of this length.
pub const TICK: f32 = 1.0 / 60.0;

pub const GRAVITY: f32 = 26.0;
pub const RUN_SPEED: f32 = 10.0;
pub const GROUND_ACCEL: f32 = 90.0;
pub const AIR_ACCEL: f32 = 30.0;
/// How fast speed above a run bleeds off while running on the ground.
pub const GROUND_BLEED: f32 = 16.0;
pub const MAX_SPEED: f32 = 26.0;

pub const JUMP_SPEED: f32 = 10.2;
/// Time after leaving a ledge in which a jump still works.
pub const COYOTE_TIME: f32 = 0.10;
/// A jump pressed this long before landing still happens.
pub const JUMP_BUFFER: f32 = 0.12;

pub const SLIDE_MIN_SPEED: f32 = 6.0;
pub const SLIDE_BOOST: f32 = 6.0;
pub const SLIDE_MAX_SPEED: f32 = 17.0;
pub const SLIDE_DRAG: f32 = 5.0;
pub const SLIDE_TIME: f32 = 0.9;
/// A slide tapped rather than held still lasts this long.
pub const SLIDE_TAP_TIME: f32 = 0.45;
/// Extra forward speed when jumping out of a slide.
pub const LONG_JUMP_BOOST: f32 = 3.0;

/// Sliding on ice starts slower, boosts harder, and lasts much longer.
pub const ICE_SLIDE_MIN_SPEED: f32 = 3.0;
pub const ICE_SLIDE_BOOST: f32 = 10.0;
pub const ICE_SLIDE_MAX_SPEED: f32 = 25.0;
pub const ICE_SLIDE_DRAG: f32 = 1.0;
pub const ICE_SLIDE_TIME: f32 = 2.8;

pub const DASH_SPEED: f32 = 26.0;
pub const DASH_TIME: f32 = 0.16;
pub const DASH_COOLDOWN: f32 = 1.0;
/// Speed kept when a dash ends, if the runner was slower before it.
pub const DASH_EXIT_SPEED: f32 = 13.0;

pub const WALL_JUMP_UP: f32 = 9.8;
pub const WALL_JUMP_OUT: f32 = 10.0;
/// Time after touching a wall in which a wall jump still works.
pub const WALL_MEMORY: f32 = 0.18;
pub const WALL_SLIDE_SPEED: f32 = 3.5;

/// Ledges this far above the feet or lower are stepped onto while running.
pub const STEP_HEIGHT: f32 = 0.45;
/// Highest ledge, above the feet, that a jump or a mantle can reach.
pub const VAULT_MAX_RISE: f32 = 2.45;
/// How far ahead of the body a ledge is grabbed from, standing still.
pub const VAULT_REACH: f32 = 0.95;
/// Obstacles thinner than this are vaulted over instead of climbed onto.
pub const VAULT_THIN: f32 = 1.4;
pub const VAULT_BASE_TIME: f32 = 0.20;
pub const VAULT_TIME_PER_METRE: f32 = 0.09;

pub const WATER_RISE: f32 = 6.5;
pub const WATER_ACCEL: f32 = 34.0;
pub const WATER_SPEED: f32 = 6.0;
pub const WATER_BURST: f32 = 13.0;

pub const PULL_SPEED: f32 = 24.0;
pub const PULL_ACCEL: f32 = 160.0;
pub const PULL_TIME: f32 = 0.9;

pub const HALF_WIDTH: f32 = 0.35;
pub const STAND_HEIGHT: f32 = 1.8;
pub const SLIDE_HEIGHT: f32 = 0.9;
pub const EYE_HEIGHT_STAND: f32 = 1.58;
pub const EYE_HEIGHT_SLIDE: f32 = 0.78;

/// Below this height a player has fallen into the abyss.
pub const KILL_HEIGHT: f32 = -32.0;

/// Base combat stats before boost cards.
pub const BASE_HEALTH: f32 = 100.0;
pub const BASE_MANA: f32 = 100.0;
pub const MANA_REGEN_PER_SEC: f32 = 18.0;
pub const COVER_DEFAULT_HP: f32 = 60.0;
pub const STONE_WALL_HP: f32 = 95.0;
pub const STONE_WALL_TTL: f32 = 8.0;
pub const GLASS_PLATFORM_TTL: f32 = 7.0;
pub const GLASS_PLATFORM_HP: f32 = 40.0;
pub const ENEMY_ATTACK_CAP: usize = 2;
pub const ENEMY_SIGHT: f32 = 90.0;
pub const MAX_PITCH: f32 = 1.45;
pub const FORCE_SHIELD_ABSORB: f32 = 65.0;
pub const FORCE_PULL_RANGE: f32 = 36.0;
/// Force Pull picks a target within this angle of the crosshair.
pub const FORCE_PULL_CONE_COS: f32 = 0.957;
pub const MAGMA_TIME: f32 = 9.0;
pub const PUNCH_COOLDOWN: f32 = 0.34;
pub const PUNCH_RANGE: f32 = 3.2;
pub const ICE_PATCH_TIME: f32 = 9.0;
pub const WATER_ORB_TIME: f32 = 10.0;
pub const WATER_ORB_RADIUS: f32 = 2.9;
