// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/movement/burst.rs"
// ============================================================================

//! Dash, the Force Pull tether, and swimming in a water orb.

use mid_math::f32::Vec3;

use super::input::{facing, MoveEvent, MoveInput};
use super::Runner;
use crate::simulation::arena::tuning::{
    DASH_COOLDOWN, DASH_EXIT_SPEED, DASH_SPEED, DASH_TIME, PULL_ACCEL, PULL_SPEED, PULL_TIME,
    WATER_ACCEL, WATER_RISE, WATER_SPEED,
};

/// Being dragged toward a point by Force Pull.
#[derive(Clone, Copy, Debug)]
pub struct Pull {
    pub target: Vec3,
    pub time: f32,
}

fn approach(from: Vec3, to: Vec3, step: f32) -> Vec3 {
    let gap = to - from;
    let length = gap.length();
    if length <= step {
        to
    } else {
        from + gap * (step / length)
    }
}

impl Runner {
    /// Drags the runner so its feet head for `target`.
    pub fn start_pull(&mut self, target: Vec3) {
        self.pull = Some(Pull {
            target,
            time: PULL_TIME,
        });
        self.dash_time = 0.0;
        self.vault = None;
        self.grounded = false;
        self.sliding = false;
    }

    pub(super) fn apply_pull(&mut self, dt: f32) {
        let Some(mut pull) = self.pull else {
            return;
        };
        let gap = pull.target - self.position;
        self.velocity = approach(
            self.velocity,
            gap.normalize_or_zero() * PULL_SPEED,
            PULL_ACCEL * dt,
        );
        self.grounded = false;
        pull.time -= dt;
        if pull.time <= 0.0 || gap.length() < 1.8 {
            self.pull = None;
            // Leave with a small pop so the landing clears the edge.
            self.velocity.y = self.velocity.y.max(6.0);
        } else {
            self.pull = Some(pull);
        }
    }

    pub(super) fn start_dash(&mut self, input: MoveInput, wish: Vec3, events: &mut Vec<MoveEvent>) {
        if !input.dash || self.dash_cooldown > 0.0 || (self.air_dash_used && !self.grounded) {
            return;
        }
        let dir = if wish.length() > 0.2 {
            wish.normalize_or_zero()
        } else {
            facing(input.yaw)
        };
        self.dash_exit = self.speed().max(DASH_EXIT_SPEED);
        self.velocity = dir * DASH_SPEED;
        self.dash_time = DASH_TIME;
        self.dash_cooldown = DASH_COOLDOWN;
        self.air_dash_used = !self.grounded;
        self.sliding = false;
        self.pull = None;
        events.push(MoveEvent::Dashed);
    }

    /// Keeps a dash level until it ends.
    pub(super) fn dash_step(&mut self, dt: f32) {
        self.dash_time -= dt;
        self.velocity.y = 0.0;
        if self.dash_time <= 0.0 {
            let exit = self.dash_exit;
            self.set_speed(exit);
        }
    }

    /// Water drags the body and floats it up toward the surface.
    pub(super) fn swim(&mut self, wish: Vec3, dt: f32) {
        let flat = Vec3::new(self.velocity.x, 0.0, self.velocity.z);
        let flat = approach(flat, wish * WATER_SPEED, WATER_ACCEL * 0.6 * dt);
        let rise = self.velocity.y
            + (WATER_RISE - self.velocity.y).clamp(-WATER_ACCEL * dt, WATER_ACCEL * dt);
        self.velocity = Vec3::new(flat.x, rise, flat.z);
        self.grounded = false;
        self.sliding = false;
        self.air_dash_used = false;
        self.used_wall = Vec3::ZERO;
    }
}
