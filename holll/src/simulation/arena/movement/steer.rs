// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/movement/steer.rs"
// ============================================================================

//! Running and air control.

use mid_math::f32::Vec3;

use super::Runner;
use crate::simulation::arena::tuning::{AIR_ACCEL, GROUND_ACCEL, GROUND_BLEED, RUN_SPEED};
use crate::simulation::arena::world::Surface;

impl Runner {
    pub(super) fn steer(&mut self, wish: Vec3, dt: f32, speed_mult: f32) {
        let run = RUN_SPEED * speed_mult;
        let ice = self.surface == Surface::Ice;
        let speed = self.speed();
        let flat = Vec3::new(self.velocity.x, 0.0, self.velocity.z);
        let next = if self.grounded && speed > run + 0.1 {
            // Ice keeps momentum far longer than stone.
            let bleed = if ice {
                GROUND_BLEED * 0.25
            } else {
                GROUND_BLEED
            };
            flat * ((speed - bleed * dt).max(run) / speed)
        } else if self.grounded {
            let gap = wish * run - flat;
            let length = gap.length();
            let step = GROUND_ACCEL * speed_mult * if ice { 0.35 } else { 1.0 } * dt;
            if length <= step {
                wish * run
            } else {
                flat + gap * (step / length)
            }
        } else {
            let length = wish.length();
            if length > 0.0 {
                let toward = wish * (1.0 / length);
                let add = (run * length - flat.dot(toward)).clamp(0.0, AIR_ACCEL * speed_mult * dt);
                flat + toward * add
            } else {
                flat
            }
        };
        self.velocity.x = next.x;
        self.velocity.z = next.z;
    }
}
