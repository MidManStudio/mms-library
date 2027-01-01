// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/movement/input.rs"
// ============================================================================

//! What a runner is told to do, and what happened when it did.

use mid_math::f32::Vec3;

/// Boosts from the cards that change movement.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunnerModifiers {
    pub speed_mult: f32,
    pub jump_mult: f32,
}

impl Default for RunnerModifiers {
    fn default() -> Self {
        RunnerModifiers {
            speed_mult: 1.0,
            jump_mult: 1.0,
        }
    }
}

/// One fixed step of player intent. `jump` and `dash` are single presses;
/// `slide` is held.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MoveInput {
    pub forward: f32,
    pub strafe: f32,
    pub yaw: f32,
    pub jump: bool,
    pub slide: bool,
    pub dash: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveEvent {
    Jumped,
    LongJumped,
    WallJumped,
    /// Went over a thin obstacle.
    Vaulted,
    /// Climbed onto a ledge.
    Mantled,
    Slid,
    Dashed,
    Splashed,
    Landed,
}

/// Unit forward vector on the floor for a yaw. Yaw 0 looks along +z.
pub fn facing(yaw: f32) -> Vec3 {
    Vec3::new(yaw.sin(), 0.0, yaw.cos())
}

/// The direction the stick asks for, no longer than 1.
pub(super) fn wish_direction(input: MoveInput) -> Vec3 {
    let forward = facing(input.yaw);
    // Right of a player looking along +z is -x.
    let right = Vec3::new(-forward.z, 0.0, forward.x);
    let wish = forward * input.forward + right * input.strafe;
    let length = wish.length();
    if length > 1.0 {
        wish * (1.0 / length)
    } else {
        wish
    }
}
