// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/level.rs"
// ============================================================================
use mid_math::f32::Vec3;

use super::aabb::Aabb;

/// What a block is for, which also decides how it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    /// A piece of the board: the start and middle platforms.
    Grid,
    Platform,
    /// Tall and thin, for bouncing off.
    Wall,
    /// Low, for vaulting.
    Ledge,
}

#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub bounds: Aabb,
    pub kind: BlockKind,
}

impl Block {
    /// A block given by the center of its top face, its footprint and thickness.
    pub fn slab(kind: BlockKind, x: f32, top: f32, z: f32, wide: f32, deep: f32, thick: f32) -> Block {
        Block {
            bounds: Aabb::new(
                Vec3::new(x - wide / 2.0, top - thick, z - deep / 2.0),
                Vec3::new(x + wide / 2.0, top, z + deep / 2.0),
            ),
            kind,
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
            kind: self.kind,
        }
    }
}

/// The platforms of one duel and where the two players start.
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
            Block::slab(Platform, 0.0, -0.5, -18.5, 5.0, 5.0, 1.0),
            Block::slab(Platform, -9.0, 0.5 + jitter(0.5), -15.0 + jitter(1.0), 4.5, 4.5, 0.8),
            Block::slab(Platform, 9.5, 1.2 + jitter(0.5), -13.0 + jitter(1.0), 4.5, 4.5, 0.8),
            // A short corridor to bounce along across the long gap.
            Block::slab(Wall, -3.8, 5.0, -10.0, 0.6, 6.0, 8.0),
            Block::slab(Wall, 3.8, 5.0, -10.0, 0.6, 6.0, 8.0),
            Block::slab(Platform, -10.0 + jitter(1.0), -1.0, -6.0 + jitter(1.0), 3.5, 3.5, 0.8),
            Block::slab(Platform, 10.0 + jitter(1.0), 2.4, -4.0 + jitter(1.0), 3.5, 3.5, 0.8),
            Block::slab(Ledge, -2.2, 1.1, 0.0, 0.5, 3.0, 1.1),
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

    /// True when nothing in the arena overlaps `space`.
    pub fn is_clear(&self, space: &Aabb) -> bool {
        !self.blocks.iter().any(|block| block.bounds.overlaps(space))
    }
}
