// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/world/block.rs"
// ============================================================================

use mid_math::f32::Vec3;

use super::aabb::Aabb;
use crate::simulation::arena::tuning::COVER_DEFAULT_HP;

/// What a block is for, which also decides how it is drawn and whether it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    /// A piece of the board: the two start platforms.
    Grid,
    /// A large floating platform.
    Platform,
    /// Tall and thin, for bouncing off.
    Wall,
    /// Low, for vaulting over.
    Ledge,
    /// Breakable tactical cover that cracks and shatters under spells.
    Cover,
    /// Temporary floating glass conjured by the Glass Platform spell.
    GlassPlatform,
}

#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub bounds: Aabb,
    pub kind: BlockKind,
    pub hp: f32,
    pub max_hp: f32,
    pub broken: bool,
    pub temporary: bool,
    pub ttl: f32,
}

impl Block {
    /// A solid permanent block given by the center of its top face, footprint, and thickness.
    pub fn slab(
        kind: BlockKind,
        x: f32,
        top: f32,
        z: f32,
        wide: f32,
        deep: f32,
        thick: f32,
    ) -> Block {
        let breakable = matches!(kind, BlockKind::Cover);
        let max_hp = if breakable { COVER_DEFAULT_HP } else { 0.0 };
        Block {
            bounds: Aabb::new(
                Vec3::new(x - wide / 2.0, top - thick, z - deep / 2.0),
                Vec3::new(x + wide / 2.0, top, z + deep / 2.0),
            ),
            kind,
            hp: max_hp,
            max_hp,
            broken: false,
            temporary: false,
            ttl: 0.0,
        }
    }

    /// A breakable cover block with explicit health.
    pub fn cover(x: f32, top: f32, z: f32, wide: f32, deep: f32, thick: f32, hp: f32) -> Block {
        let mut block = Block::slab(BlockKind::Cover, x, top, z, wide, deep, thick);
        block.hp = hp;
        block.max_hp = hp;
        block
    }

    /// A conjured block that disappears when `ttl` reaches zero or its HP runs out.
    pub fn temporary(kind: BlockKind, bounds: Aabb, hp: f32, ttl: f32) -> Block {
        Block {
            bounds,
            kind,
            hp,
            max_hp: hp,
            broken: false,
            temporary: true,
            ttl,
        }
    }

    pub fn is_solid(&self) -> bool {
        !self.broken
    }

    pub fn is_breakable(&self) -> bool {
        self.max_hp > 0.0
    }

    /// Visual damage stage: 0 intact, 1 cracked, 2 critical, 3 broken.
    pub fn cover_stage(&self) -> u8 {
        if self.broken {
            return 3;
        }
        if !self.is_breakable() {
            return 0;
        }
        let ratio = self.hp / self.max_hp;
        if ratio > 0.66 {
            0
        } else if ratio > 0.33 {
            1
        } else {
            2
        }
    }

    /// The same block turned half way around the middle of the arena.
    pub(super) fn mirrored(self) -> Block {
        let (min, max) = (self.bounds.min, self.bounds.max);
        Block {
            bounds: Aabb::new(
                Vec3::new(-max.x, min.y, -max.z),
                Vec3::new(-min.x, max.y, -min.z),
            ),
            ..self
        }
    }
}
