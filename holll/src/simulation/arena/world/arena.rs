// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/world/arena.rs"
// ============================================================================

use mid_math::f32::Vec3;

use super::aabb::Aabb;
use super::block::Block;
use super::features::{IcePatch, IceRing, Scenery, Surface, WaterOrb};

/// Everything solid or magical in one duel arena.
#[derive(Clone, Debug)]
pub struct Arena {
    pub blocks: Vec<Block>,
    pub rings: Vec<IceRing>,
    pub patches: Vec<IcePatch>,
    pub orbs: Vec<WaterOrb>,
    pub scenery: Vec<Scenery>,
    /// Feet positions of the attacker and defender.
    pub spawns: [Vec3; 2],
    /// The platform each side calls home; enemies stay on the second.
    pub homes: [Aabb; 2],
}

impl Arena {
    /// A bare arena from hand-placed blocks, used by tests.
    pub fn from_blocks(blocks: Vec<Block>, spawns: [Vec3; 2]) -> Arena {
        let everywhere = Aabb::new(Vec3::new(-1e4, -1e4, -1e4), Vec3::new(1e4, 1e4, 1e4));
        Arena {
            blocks,
            rings: Vec::new(),
            patches: Vec::new(),
            orbs: Vec::new(),
            scenery: Vec::new(),
            spawns,
            homes: [everywhere; 2],
        }
    }

    /// True when no solid block in the arena overlaps `space`.
    pub fn is_clear(&self, space: &Aabb) -> bool {
        !self
            .blocks
            .iter()
            .any(|block| block.is_solid() && block.bounds.overlaps(space))
    }

    /// Applies damage to block `index`. Returns true when the block shatters now.
    pub fn damage_cover(&mut self, index: usize, damage: f32) -> bool {
        let Some(block) = self.blocks.get_mut(index) else {
            return false;
        };
        if block.broken || !block.is_breakable() || damage <= 0.0 {
            return false;
        }
        block.hp = (block.hp - damage).max(0.0);
        block.broken = block.hp <= 0.0;
        block.broken
    }

    pub fn add_temporary_block(&mut self, block: Block) {
        self.blocks.push(block);
    }

    /// Counts down conjured blocks, ice and water, and drops expired ones.
    pub fn tick(&mut self, dt: f32) {
        for block in &mut self.blocks {
            if block.temporary && !block.broken {
                block.ttl -= dt;
                if block.ttl <= 0.0 {
                    block.broken = true;
                }
            }
        }
        self.blocks
            .retain(|block| !(block.temporary && block.broken));
        for patch in &mut self.patches {
            patch.ttl -= dt;
        }
        self.patches.retain(|patch| patch.ttl > 0.0);
        for orb in &mut self.orbs {
            orb.ttl -= dt;
        }
        self.orbs.retain(|orb| orb.ttl > 0.0);
    }

    /// What a body standing at `feet` is standing on.
    pub fn surface_at(&self, feet: Vec3) -> Surface {
        let on_ring = self
            .rings
            .iter()
            .any(|r| (feet.y - r.center.y).abs() < 0.1 && r.covers(feet.x, feet.z, 0.2));
        if on_ring || self.patches.iter().any(|patch| patch.covers(feet)) {
            Surface::Ice
        } else {
            Surface::Stone
        }
    }

    pub fn in_water(&self, point: Vec3) -> bool {
        self.orbs.iter().any(|orb| orb.contains(point))
    }

    /// Finds the nearest solid block hit by a unit ray.
    pub fn raycast(&self, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        for (idx, block) in self.blocks.iter().enumerate() {
            if !block.is_solid() {
                continue;
            }
            if let Some(dist) = block.bounds.ray_intersect(origin, dir, max_dist) {
                if best.is_none_or(|(_, best_dist)| dist < best_dist) {
                    best = Some((idx, dist));
                }
            }
        }
        best
    }
}
