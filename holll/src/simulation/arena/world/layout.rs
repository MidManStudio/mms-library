// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/world/layout.rs"
// ============================================================================

//! The generated arena: a board to start on, wide platforms spread over the
//! abyss, tall walls to bounce between, and the ice ring in the middle.

use mid_math::f32::Vec3;

use super::aabb::Aabb;
use super::arena::Arena;
use super::block::{Block, BlockKind};
use super::features::{IceRing, Scenery};
use crate::simulation::arena::tuning::COVER_DEFAULT_HP;

/// Splitmix64, so a seed always builds the same arena.
struct Jitter(u64);

impl Jitter {
    fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 40) as f32 / (1u64 << 24) as f32
    }

    fn spread(&mut self, amount: f32) -> f32 {
        (self.unit() * 2.0 - 1.0) * amount
    }

    fn range(&mut self, low: f32, high: f32) -> f32 {
        low + (high - low) * self.unit()
    }
}

impl Arena {
    /// Both halves are the same turned around, so neither side is favoured.
    /// The seed nudges the side platforms and places the far scenery.
    pub fn generate(seed: u64) -> Arena {
        use BlockKind::{Grid, Ledge, Platform, Wall};

        let mut rng = Jitter(seed);
        let start = Block::slab(Grid, 0.0, 0.0, -44.0, 22.0, 18.0, 2.5);
        let home = Block::slab(Platform, 0.0, -0.5, -23.0, 13.0, 11.0, 1.6);

        let mut half = vec![
            start,
            home,
            // Two low walls along the far edge of the board, and a step at its side.
            Block::slab(Ledge, 5.2, 1.0, -38.5, 4.6, 0.6, 1.0),
            Block::slab(Ledge, -5.2, 1.0, -38.5, 4.6, 0.6, 1.0),
            Block::slab(Platform, -12.4, 1.6, -46.0, 2.8, 4.0, 4.1),
            Block::cover(-7.0, 2.0, -41.0, 3.0, 0.8, 2.0, COVER_DEFAULT_HP),
            Block::cover(7.0, 2.0, -41.0, 3.0, 0.8, 2.0, COVER_DEFAULT_HP),
            Block::cover(0.0, 1.5, -21.5, 3.0, 0.8, 2.0, COVER_DEFAULT_HP),
            // Tall walls past the home platform, for bouncing between.
            Block::slab(Wall, 8.5, 6.5, -15.0, 0.8, 6.0, 14.0),
            Block::slab(Wall, -8.5, 6.5, -15.0, 0.8, 6.0, 14.0),
            // Great pillars at the edges of the view.
            Block::slab(Platform, 25.0, 3.0, -49.0, 8.0, 10.0, 18.0),
            Block::slab(Platform, -27.0, -1.0, -36.0, 10.0, 10.0, 16.0),
            Block::slab(Wall, 25.0, 9.0, -12.0, 3.0, 12.0, 26.0),
        ];
        for (x, top, z, wide, deep) in [
            (17.0, 2.0, -28.0, 9.0, 9.0),
            (-17.0, -2.5, -22.0, 10.0, 10.0),
            (-15.0, 2.6, -8.0, 8.0, 8.0),
            (16.0, -1.2, -7.0, 9.0, 8.0),
            // Stepping stones out over the void, and one low to catch a fall.
            (0.0, -7.0, -32.0, 7.0, 4.5),
            (22.0, -4.0, -38.0, 5.0, 5.0),
            (-19.0, -1.5, -42.0, 4.5, 4.5),
            (21.0, 3.5, -19.0, 4.0, 4.0),
            (-24.0, 0.5, -4.0, 5.0, 5.0),
        ] {
            half.push(Block::slab(
                Platform,
                x + rng.spread(1.0),
                top + rng.spread(0.5),
                z + rng.spread(1.0),
                wide,
                deep,
                1.3,
            ));
        }

        let mut blocks = Vec::with_capacity(half.len() * 2);
        for block in half {
            blocks.push(block);
            blocks.push(block.mirrored());
        }

        let scenery = (0..130)
            .map(|i| {
                // Most of them crowd the line to the sun and back.
                let angle = match i % 3 {
                    0 => rng.spread(0.8),
                    1 => std::f32::consts::PI + rng.spread(0.8),
                    _ => rng.range(0.0, std::f32::consts::TAU),
                };
                let radius = rng.range(72.0, 190.0);
                let size = Vec3::new(
                    rng.range(4.0, 15.0),
                    rng.range(0.8, 3.0),
                    rng.range(4.0, 15.0),
                );
                let height = rng.range(-50.0, 30.0);
                Scenery {
                    center: Vec3::new(angle.sin() * radius, height, angle.cos() * radius),
                    size,
                }
            })
            .collect();

        let mirrored_home = home.mirrored().bounds;
        Arena {
            blocks,
            rings: vec![IceRing {
                center: Vec3::new(0.0, 0.8, 0.0),
                inner: 6.5,
                outer: 12.0,
                thick: 0.7,
            }],
            patches: Vec::new(),
            orbs: Vec::new(),
            scenery,
            spawns: [Vec3::new(0.0, 0.0, -48.0), Vec3::new(0.0, 0.0, 48.0)],
            homes: [Aabb::new(home.bounds.min, home.bounds.max), mirrored_home],
        }
    }
}
