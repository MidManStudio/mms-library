// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/movement/collide.rs"
// ============================================================================

//! Moving the body through the arena without passing through anything.

use mid_math::f32::Vec3;

use super::Runner;
use crate::simulation::arena::tuning::{HALF_WIDTH, STEP_HEIGHT, WALL_MEMORY};
use crate::simulation::arena::world::{Aabb, Arena, Block};

const SUBSTEP: f32 = 0.2;

/// The box a body with its feet at `feet` fills.
pub(super) fn body(feet: Vec3, height: f32) -> Aabb {
    Aabb::new(
        Vec3::new(feet.x - HALF_WIDTH, feet.y, feet.z - HALF_WIDTH),
        Vec3::new(feet.x + HALF_WIDTH, feet.y + height, feet.z + HALF_WIDTH),
    )
}

fn first_hit<'a>(arena: &'a Arena, bounds: &Aabb) -> Option<&'a Block> {
    arena
        .blocks
        .iter()
        .find(|block| block.is_solid() && block.bounds.overlaps(bounds))
}

/// Whether something holds up a body at `feet`.
pub(super) fn supported(arena: &Arena, feet: Vec3, height: f32) -> bool {
    let below = Vec3::new(feet.x, feet.y - 0.05, feet.z);
    !arena.is_clear(&body(below, height))
        || arena.rings.iter().any(|ring| {
            (feet.y - ring.center.y).abs() < 0.06 && ring.covers(feet.x, feet.z, HALF_WIDTH * 0.5)
        })
}

impl Runner {
    pub(super) fn travel(&mut self, arena: &Arena, dt: f32) {
        let v = self.velocity;
        let longest = v.x.abs().max(v.y.abs()).max(v.z.abs()) * dt;
        let pieces = (longest / SUBSTEP).ceil().max(1.0);
        let part = dt / pieces;
        for _ in 0..pieces as u32 {
            self.move_flat(0, self.velocity.x * part, arena);
            self.move_flat(2, self.velocity.z * part, arena);
            self.move_up_down(self.velocity.y * part, arena);
        }
        if self.grounded {
            self.grounded = supported(arena, self.position, self.height());
        }
    }

    fn move_flat(&mut self, axis: usize, distance: f32, arena: &Arena) {
        if distance == 0.0 {
            return;
        }
        if axis == 0 {
            self.position.x += distance;
        } else {
            self.position.z += distance;
        }
        let Some(hit) = first_hit(arena, &self.bounds()) else {
            return;
        };
        let top = hit.bounds.max.y;
        // Small lips are stepped onto without losing speed.
        if self.grounded && top - self.position.y <= STEP_HEIGHT {
            let stepped = Vec3::new(self.position.x, top, self.position.z);
            if arena.is_clear(&body(stepped, self.height())) {
                self.position = stepped;
                return;
            }
        }
        let (low, high) = if axis == 0 {
            (hit.bounds.min.x, hit.bounds.max.x)
        } else {
            (hit.bounds.min.z, hit.bounds.max.z)
        };
        let (stop, face) = if distance > 0.0 {
            (low - HALF_WIDTH, low)
        } else {
            (high + HALF_WIDTH, high)
        };
        let mut away = Vec3::ZERO;
        let mut touch = Vec3::new(self.position.x, self.position.y + 1.2, self.position.z);
        if axis == 0 {
            self.position.x = stop;
            self.velocity.x = 0.0;
            away.x = -distance.signum();
            touch.x = face;
        } else {
            self.position.z = stop;
            self.velocity.z = 0.0;
            away.z = -distance.signum();
            touch.z = face;
        }
        self.wall = away;
        self.wall_point = touch;
        self.wall_time = WALL_MEMORY;
    }

    fn move_up_down(&mut self, distance: f32, arena: &Arena) {
        self.position.y += distance;
        let height = self.height();
        if let Some(hit) = first_hit(arena, &self.bounds()) {
            if distance <= 0.0 {
                self.position.y = hit.bounds.max.y;
                self.grounded = true;
            } else {
                self.position.y = hit.bounds.min.y - height;
            }
            self.velocity.y = 0.0;
            return;
        }
        for ring in &arena.rings {
            if !ring.covers(self.position.x, self.position.z, HALF_WIDTH * 0.5) {
                continue;
            }
            let (top, bottom) = (ring.center.y, ring.center.y - ring.thick);
            let before = self.position.y - distance;
            if distance <= 0.0 && before >= top - 0.001 && self.position.y < top {
                self.position.y = top;
                self.grounded = true;
                self.velocity.y = 0.0;
            } else if distance > 0.0
                && before + height <= bottom + 0.001
                && self.position.y + height > bottom
            {
                self.position.y = bottom - height;
                self.velocity.y = 0.0;
            }
        }
    }
}
