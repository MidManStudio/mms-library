// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/movement/jump.rs"
// ============================================================================

//! What a jump press does: swim up, climb a ledge ahead, jump, or bounce.

use mid_math::f32::Vec3;

use super::input::{facing, MoveEvent};
use super::ledge::{find_ledge, Ledge};
use super::Runner;
use crate::simulation::arena::tuning::{
    JUMP_SPEED, LONG_JUMP_BOOST, MAX_SPEED, VAULT_MAX_RISE, VAULT_REACH, WALL_JUMP_OUT,
    WALL_JUMP_UP, WATER_BURST,
};
use crate::simulation::arena::world::Arena;

impl Runner {
    /// The ledge in the way of where the runner moves, or else where it looks.
    fn ledge_ahead(&self, wish: Vec3, arena: &Arena, reach: f32, max_rise: f32) -> Option<Ledge> {
        let look = facing(self.yaw);
        let moving = (wish.length() > 0.2).then(|| wish.normalize_or_zero());
        moving
            .into_iter()
            .chain([look])
            .find_map(|dir| find_ledge(arena, self.position, dir, reach, max_rise))
    }

    pub(super) fn try_jump(
        &mut self,
        wish: Vec3,
        arena: &Arena,
        speed_mult: f32,
        jump_mult: f32,
        events: &mut Vec<MoveEvent>,
    ) {
        if self.jump_buffer <= 0.0 {
            return;
        }
        if self.in_water {
            self.velocity.y = WATER_BURST * jump_mult;
            self.grounded = false;
            events.push(MoveEvent::Jumped);
        } else if let Some(ledge) = self.ledge_ahead(
            wish,
            arena,
            VAULT_REACH + self.speed() * 0.06,
            VAULT_MAX_RISE * jump_mult.min(1.2),
        ) {
            // A reachable ledge always beats a jump or a wall bounce.
            self.start_vault(ledge, events);
        } else if self.grounded || self.coyote > 0.0 {
            self.velocity.y = JUMP_SPEED * jump_mult;
            if self.sliding {
                let cap = MAX_SPEED * speed_mult;
                let speed = self.speed();
                self.set_speed((speed + LONG_JUMP_BOOST * speed_mult).min(cap).max(speed));
                self.sliding = false;
                events.push(MoveEvent::LongJumped);
            } else {
                events.push(MoveEvent::Jumped);
            }
            self.grounded = false;
            self.coyote = 0.0;
        } else if self.wall_time > 0.0 && self.wall != self.used_wall {
            // Only walls too tall to climb get this far.
            let away = self.wall;
            let flat = Vec3::new(self.velocity.x, 0.0, self.velocity.z);
            let into = flat.dot(away).min(0.0);
            let mut out = flat + away * (WALL_JUMP_OUT * speed_mult - into);
            let look = facing(self.yaw);
            if look.dot(away) > 0.0 {
                out += look * 3.0;
            }
            self.velocity = Vec3::new(out.x, WALL_JUMP_UP * jump_mult, out.z);
            self.used_wall = away;
            self.wall_time = 0.0;
            self.air_dash_used = false;
            events.push(MoveEvent::WallJumped);
        } else {
            return;
        }
        self.jump_buffer = 0.0;
    }

    /// Catches a ledge the runner is falling short of while still pushing at it.
    pub(super) fn auto_mantle(
        &mut self,
        wish: Vec3,
        arena: &Arena,
        dt: f32,
        events: &mut Vec<MoveEvent>,
    ) {
        if self.grounded || self.in_water || self.velocity.y > 3.0 {
            return;
        }
        let toward = match self.pull {
            Some(pull) => {
                let gap = pull.target - self.position;
                Vec3::new(gap.x, 0.0, gap.z).normalize_or_zero()
            }
            None if wish.length() > 0.3 => wish.normalize_or_zero(),
            None => return,
        };
        let reach = 0.35 + self.speed() * dt * 2.0;
        if let Some(ledge) = find_ledge(arena, self.position, toward, reach, 1.6) {
            self.start_vault(ledge, events);
        }
    }
}
