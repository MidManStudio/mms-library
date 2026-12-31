// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/sling-worm.md, section "src/physics/worm.rs"
// ============================================================================
//! Floppy worm body chain driven by `jiggle_core`'s Verlet solver with two-way
//! mass coupling and elastic side-wall plane colliders.

use jiggle_core::math::V3;
use jiggle_core::params::AuthoringParams;
use jiggle_core::types::{Collider, COLLIDER_PLANE};
use jiggle_core::world::World;
use mid_math::Vec2;

use crate::config::{WALL_LEFT, WALL_RIGHT, WORM_SEGMENTS, WORM_SEGMENT_LEN, WORM_UNITS_PER_METER};

/// Bridges the kinematic arcade head to a `jiggle_core` Verlet chain.
pub struct WormRig {
    world: World,
    rig: usize,
    nodes: Vec<Vec2>,
    pub squash: f32,
}

impl WormRig {
    /// Builds a trailing worm chain starting at `head`.
    pub fn new(head: Vec2) -> Self {
        let mut world = World::new();
        world.fixed_dt = 1.0 / 60.0;
        world.max_steps = 4;
        world.cfg.gravity = [0.0, -7.2, 0.0];
        world.cfg.coupling_passes = 3;
        // Fast slingshot launches must whip the tail instead of snapping to rest.
        world.cfg.teleport_distance = 0.0;
        world.cfg.sleep_frames = 0;

        let left_wall = Collider {
            kind: COLLIDER_PLANE,
            flags: 0,
            radius: 0.0,
            half_height: 0.0,
            center: [WALL_LEFT / WORM_UNITS_PER_METER, 0.0, 0.0, 0.0],
            axis: [1.0, 0.0, 0.0, 0.0],
            extents: [0.0; 4],
            rot: [0.0; 4],
        };
        let right_wall = Collider {
            kind: COLLIDER_PLANE,
            flags: 0,
            radius: 0.0,
            half_height: 0.0,
            center: [WALL_RIGHT / WORM_UNITS_PER_METER, 0.0, 0.0, 0.0],
            axis: [-1.0, 0.0, 0.0, 0.0],
            extents: [0.0; 4],
            rot: [0.0; 4],
        };
        world.colliders.push(left_wall);
        world.colliders.push(right_wall);

        let mut rest = Vec::with_capacity(WORM_SEGMENTS + 1);
        for i in 0..=WORM_SEGMENTS {
            let p = Vec2::new(head.x, head.y + i as f32 * WORM_SEGMENT_LEN);
            rest.push(to_jiggle(p));
        }

        let mut params = Vec::with_capacity(WORM_SEGMENTS);
        for i in 0..WORM_SEGMENTS {
            let t = i as f32 / (WORM_SEGMENTS - 1).max(1) as f32;
            params.push(AuthoringParams {
                stiffness: 0.14 * (1.0 - t * 0.6),
                soften: 0.35,
                root_stretch: 0.05,
                angle_limit: 0.92,
                angle_limit_soften: 0.25,
                stretch: 0.18,
                drag: 0.075,
                air_drag: 0.04,
                gravity: 1.0,
                collision_radius: (13.0 - t * 5.0) / WORM_UNITS_PER_METER,
                blend: 1.0,
                ignore_root_motion: 0.0,
                wind_response: 0.6,
                impulse_response: 1.0,
                mass: 1.0 + t * 0.8,
                angle_limited: false,
                collide: true,
                segment_collision: false,
            });
        }

        let rig = world.add_chain_with_tip(&rest, &params, 0.85);
        // Slightly heavier tail tip gives launches a visible whip through coupling.
        world.set_mass(rig, WORM_SEGMENTS, 2.4);
        world.set_collider_list(rig, &[0, 1]);

        let nodes = (0..=WORM_SEGMENTS)
            .map(|i| Vec2::new(head.x, head.y + i as f32 * WORM_SEGMENT_LEN))
            .collect();

        Self {
            world,
            rig,
            nodes,
            squash: 0.0,
        }
    }

    /// Resets the worm chain back below `head`.
    pub fn reset(&mut self, head: Vec2) {
        *self = Self::new(head);
    }

    /// Triggers a short squash-and-stretch pop on launch or wall bounce.
    pub fn bump_squash(&mut self, amount: f32) {
        self.squash = (self.squash + amount).clamp(-0.45, 0.55);
    }

    /// Steps the `jiggle_core` chain so it trails `head` along `head_vel`.
    pub fn step(&mut self, head: Vec2, head_vel: Vec2, dt: f32) {
        let dir = if head_vel.length_sq() > 25.0 {
            head_vel.normalize_or_zero() * -1.0
        } else {
            Vec2::new(0.0, 1.0)
        };

        let mut pose = Vec::with_capacity(WORM_SEGMENTS + 1);
        for i in 0..=WORM_SEGMENTS {
            let p = head + dir * (i as f32 * WORM_SEGMENT_LEN);
            pose.push(to_jiggle(p));
        }

        self.world.set_pose(self.rig, &pose, None);
        if self.world.step(dt).is_ok() {
            for i in 0..=WORM_SEGMENTS {
                let pos = self.world.world_pos(self.rig, i);
                if pos.x.is_finite() && pos.y.is_finite() {
                    self.nodes[i] = from_jiggle(pos);
                }
            }
            self.nodes[0] = head;
        }

        self.squash *= (1.0 - dt * 10.0).clamp(0.0, 1.0);
    }

    /// Returns the world positions of every node from head (`0`) to tail tip.
    pub fn nodes(&self) -> &[Vec2] {
        &self.nodes
    }

    /// Returns the visual radius for node `i`, tapering smoothly toward the tail.
    pub fn node_radius(&self, i: usize) -> f32 {
        let t = i as f32 / WORM_SEGMENTS.max(1) as f32;
        let base = 18.0 * (1.0 - t * 0.52);
        let stretch_factor = 1.0 + if i == 0 { self.squash } else { -self.squash * 0.28 };
        (base * stretch_factor).max(6.0)
    }
}

fn to_jiggle(p: Vec2) -> V3 {
    V3::new(p.x / WORM_UNITS_PER_METER, -p.y / WORM_UNITS_PER_METER, 0.0)
}

fn from_jiggle(v: V3) -> Vec2 {
    Vec2::new(v.x * WORM_UNITS_PER_METER, -v.y * WORM_UNITS_PER_METER)
}

#[cfg(test)]
mod tests {
    use super::WormRig;
    use mid_math::Vec2;

    #[test]
    fn worm_chain_trails_moving_head_and_stays_finite() {
        let start = Vec2::new(270.0, 500.0);
        let mut rig = WormRig::new(start);
        for step in 0..30 {
            let head = Vec2::new(start.x + step as f32 * 4.0, start.y - step as f32 * 8.0);
            rig.step(head, Vec2::new(240.0, -480.0), 1.0 / 60.0);
        }
        let nodes = rig.nodes();
        assert_eq!(nodes.len(), crate::config::WORM_SEGMENTS + 1);
        for n in nodes {
            assert!(n.x.is_finite() && n.y.is_finite());
        }
        assert!(nodes.last().unwrap().y > nodes[0].y);
    }
}
