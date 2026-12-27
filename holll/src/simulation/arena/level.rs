// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/level.rs"
// ============================================================================

use super::aabb::Aabb;
use super::tuning::COVER_DEFAULT_HP;
use super::vec3::Vec3;

/// What a block is for, which also decides how it is drawn and whether it breaks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    /// A piece of the board: the start and middle platforms.
    Grid,
    Platform,
    /// Tall and thin, for bouncing off.
    Wall,
    /// Low, for vaulting.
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
    fn mirrored(self) -> Block {
        let (min, max) = (self.bounds.min.to_array(), self.bounds.max.to_array());
        Block {
            bounds: Aabb::new(
                Vec3::new(-max[0], min[1], -max[2]),
                Vec3::new(-min[0], max[1], -min[2]),
            ),
            ..self
        }
    }
}

/// The platforms, covers, and spawn points of one duel arena.
#[derive(Clone, Debug)]
pub struct Arena {
    pub blocks: Vec<Block>,
    pub spawns: [Vec3; 2],
}

impl Arena {
    /// Both halves are the same turned around, so neither side is favoured.
    /// The seed nudges the floating platforms.
    pub fn generate(seed: u64) -> Arena {
        use BlockKind::{Grid, Ledge, Platform, Wall};

        let mut state = seed;
        let mut jitter = move |spread: f32| {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            let unit = ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32;
            (unit * 2.0 - 1.0) * spread
        };

        let half = [
            Block::slab(Grid, 0.0, 0.0, -30.0, 14.0, 12.0, 1.5),
            Block::slab(Ledge, 0.0, 1.0, -27.0, 5.0, 0.6, 1.0),
            Block::cover(-4.2, 2.2, -25.8, 2.6, 0.8, 2.2, COVER_DEFAULT_HP),
            Block::cover(4.2, 2.2, -25.8, 2.6, 0.8, 2.2, COVER_DEFAULT_HP),
            Block::slab(Platform, 0.0, -0.5, -18.5, 5.0, 5.0, 1.0),
            Block::cover(0.0, 1.3, -18.5, 2.4, 0.8, 1.8, COVER_DEFAULT_HP),
            Block::slab(
                Platform,
                -9.0,
                0.5 + jitter(0.5),
                -15.0 + jitter(1.0),
                4.5,
                4.5,
                0.8,
            ),
            Block::slab(
                Platform,
                9.5,
                1.2 + jitter(0.5),
                -13.0 + jitter(1.0),
                4.5,
                4.5,
                0.8,
            ),
            // A short corridor to bounce along across the long gap.
            Block::slab(Wall, -3.8, 5.0, -10.0, 0.6, 6.0, 8.0),
            Block::slab(Wall, 3.8, 5.0, -10.0, 0.6, 6.0, 8.0),
            Block::slab(
                Platform,
                -10.0 + jitter(1.0),
                -1.0,
                -6.0 + jitter(1.0),
                3.5,
                3.5,
                0.8,
            ),
            Block::slab(
                Platform,
                10.0 + jitter(1.0),
                2.4,
                -4.0 + jitter(1.0),
                3.5,
                3.5,
                0.8,
            ),
            Block::slab(Ledge, -2.2, 1.1, 0.0, 0.5, 3.0, 1.1),
            Block::cover(2.4, 2.0, -2.2, 2.2, 0.8, 2.0, COVER_DEFAULT_HP),
        ];

        let mut blocks = vec![Block::slab(Grid, 0.0, 0.0, 0.0, 9.0, 8.0, 1.5)];
        for block in half {
            blocks.push(block);
            blocks.push(block.mirrored());
        }

        Arena {
            blocks,
            spawns: [Vec3::new(0.0, 0.0, -32.0), Vec3::new(0.0, 0.0, 32.0)],
        }
    }

    pub fn from_blocks(blocks: Vec<Block>, spawns: [Vec3; 2]) -> Arena {
        Arena { blocks, spawns }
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
        if block.hp <= 0.0 {
            block.broken = true;
            true
        } else {
            false
        }
    }

    pub fn add_temporary_block(&mut self, block: Block) {
        self.blocks.push(block);
    }

    /// Counts down temporary blocks and removes any expired or shattered ones.
    pub fn tick_blocks(&mut self, dt: f32) {
        for block in &mut self.blocks {
            if block.temporary && !block.broken {
                block.ttl -= dt;
                if block.ttl <= 0.0 {
                    block.broken = true;
                }
            }
        }
        self.blocks.retain(|block| !(block.temporary && block.broken));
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
