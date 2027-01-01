// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/shared/world.rs"
// ============================================================================
//! The probe grid: one record per square metre holding everything the terrain,
//! grass and trees read, baked once at start-up.

use mid_math::noise::{Fbm, Simplex};
use mid_math::ran_gen::Pcg32;

use crate::shared::config::{
    CHUNK, CHUNKS, CIRCUIT_RADIUS, SEED, SUN_DIR, TREES_PER_CHUNK, WORLD_SIZE,
};

/// Probes along one world edge.
pub const SIDE: usize = WORLD_SIZE + 1;
/// Height of a tree canopy above its foot, at scale 1.
pub const CANOPY_HEIGHT: f32 = 3.2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Ground {
    #[default]
    Meadow,
    Path,
    Sand,
    Rock,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Probe {
    pub height: f32,
    /// Direct sun reaching the point, 0 to 255.
    pub sun: u8,
    /// Share of the sky visible from the point, 0 to 255.
    pub sky: u8,
    /// 0 is lush, 255 is straw.
    pub dry: u8,
    pub ground: Ground,
}

pub struct Tree {
    pub x: f32,
    pub z: f32,
    pub scale: f32,
    pub seed: u32,
    /// Sun at the foot before any tree shadows were stamped.
    pub sun: u8,
}

pub struct World {
    probes: Vec<Probe>,
    /// Height of the water surface.
    pub water: f32,
    /// Trees per chunk, indexed by `chunk_index`.
    pub trees: Vec<Vec<Tree>>,
}

pub fn chunk_index(cx: usize, cz: usize) -> usize {
    cz * CHUNKS + cx
}

fn to_byte(value: f32) -> u8 {
    (value.clamp(0.0, 1.0) * 255.0) as u8
}

impl World {
    pub fn generate() -> Self {
        let mut world = Self::from_noise();
        world.classify();
        world.bake_light();
        world.plant_trees();
        world
    }

    fn from_noise() -> Self {
        let hills = Fbm::new(Simplex::from_seed(SEED))
            .octaves(4)
            .frequency(1.0 / 96.0);
        let bumps = Simplex::from_seed(SEED + 1);
        let mut probes = vec![Probe::default(); SIDE * SIDE];
        for (i, probe) in probes.iter_mut().enumerate() {
            let (x, z) = ((i % SIDE) as f32, (i / SIDE) as f32);
            probe.height =
                hills.sample_2d(x, z) * 11.0 + bumps.sample_2d(x / 11.0, z / 11.0) * 0.35;
        }
        // The lowest tenth of the ground is under water, whatever the noise gives.
        let mut heights: Vec<f32> = probes.iter().map(|p| p.height).collect();
        heights.sort_by(f32::total_cmp);
        Self {
            water: heights[heights.len() / 10],
            probes,
            trees: Vec::new(),
        }
    }

    fn classify(&mut self) {
        let paths = Simplex::from_seed(SEED + 2);
        let dryness = Simplex::from_seed(SEED + 3);
        for i in 0..self.probes.len() {
            let (x, z) = ((i % SIDE) as f32, (i / SIDE) as f32);
            let normal = self.normal(x, z);
            let height = self.probes[i].height;
            let ground = if normal[1] < 0.80 {
                Ground::Rock
            } else if height < self.water + 0.45 {
                Ground::Sand
            } else if paths.sample_2d(x / 70.0, z / 70.0).abs() < 0.05 {
                Ground::Path
            } else {
                Ground::Meadow
            };
            self.probes[i].ground = ground;
            self.probes[i].dry = to_byte((dryness.sample_2d(x / 27.0, z / 27.0) - 0.15) * 2.2);
        }
    }

    /// Marches towards the sun for shadows and around the point for open sky.
    fn bake_light(&mut self) {
        let flat = (SUN_DIR[0] * SUN_DIR[0] + SUN_DIR[2] * SUN_DIR[2]).sqrt();
        let (dx, dz, rise) = (SUN_DIR[0] / flat, SUN_DIR[2] / flat, SUN_DIR[1] / flat);
        const D: f32 = std::f32::consts::FRAC_1_SQRT_2;
        const AROUND: [(f32, f32); 8] = [
            (1.0, 0.0),
            (D, D),
            (0.0, 1.0),
            (-D, D),
            (-1.0, 0.0),
            (-D, -D),
            (0.0, -1.0),
            (D, -D),
        ];
        for i in 0..self.probes.len() {
            let (x, z) = ((i % SIDE) as f32, (i / SIDE) as f32);
            let height = self.probes[i].height;
            let mut block = 0.0f32;
            for step in 1..=18 {
                let d = step as f32 * 2.0;
                block = block.max(self.height(x + dx * d, z + dz * d) - (height + rise * d));
            }
            let mut open = 0.0;
            for (ox, oz) in AROUND {
                let mut steep = 0.0f32;
                for d in [2.0, 5.0, 10.0] {
                    steep = steep.max((self.height(x + ox * d, z + oz * d) - height) / d);
                }
                open += 1.0 / (1.0 + steep * 1.6);
            }
            self.probes[i].sun = to_byte(1.0 - block / 1.2);
            self.probes[i].sky = to_byte(open / AROUND.len() as f32);
        }
    }

    fn plant_trees(&mut self) {
        for cz in 0..CHUNKS {
            for cx in 0..CHUNKS {
                let mut rng = Pcg32::new(SEED ^ chunk_index(cx, cz) as u64, 7);
                let mut trees = Vec::new();
                for _ in 0..TREES_PER_CHUNK {
                    let x = (cx * CHUNK) as f32 + rng.range_f32(2.0, CHUNK as f32 - 2.0);
                    let z = (cz * CHUNK) as f32 + rng.range_f32(2.0, CHUNK as f32 - 2.0);
                    let scale = rng.range_f32(0.8, 1.35);
                    let seed = rng.next_u32();
                    let probe = self.nearest(x, z);
                    let centre = WORLD_SIZE as f32 / 2.0;
                    let off_circuit = ((x - centre).hypot(z - centre) - CIRCUIT_RADIUS).abs();
                    if probe.ground == Ground::Meadow && probe.dry < 150 && off_circuit > 5.0 {
                        trees.push(Tree {
                            x,
                            z,
                            scale,
                            seed,
                            sun: probe.sun,
                        });
                    }
                }
                self.trees.push(trees);
            }
        }
        // Baked shadows: an ellipse away from the sun, and less sky at the foot.
        let flat = (SUN_DIR[0] * SUN_DIR[0] + SUN_DIR[2] * SUN_DIR[2]).sqrt();
        let throw = flat / SUN_DIR[1];
        let feet: Vec<(f32, f32, f32)> = self
            .trees
            .iter()
            .flatten()
            .map(|tree| (tree.x, tree.z, tree.scale))
            .collect();
        for (x, z, scale) in feet {
            let reach = CANOPY_HEIGHT * scale * throw;
            let shadow = (x - SUN_DIR[0] / flat * reach, z - SUN_DIR[2] / flat * reach);
            self.stamp(shadow, 2.5 * scale, |probe, k| {
                probe.sun = (f32::from(probe.sun) * (1.0 - 0.85 * (k * 2.0).min(1.0))) as u8;
            });
            self.stamp((x, z), 2.0 * scale, |probe, k| {
                probe.sky = (f32::from(probe.sky) * (1.0 - 0.4 * k)) as u8;
            });
        }
    }

    /// Runs `change` on every probe within `radius`, with 1 at the centre.
    fn stamp(&mut self, at: (f32, f32), radius: f32, change: impl Fn(&mut Probe, f32)) {
        let last = (SIDE - 1) as f32;
        let span = |c: f32| {
            (c - radius).clamp(0.0, last) as usize..=(c + radius).clamp(0.0, last) as usize
        };
        for z in span(at.1) {
            for x in span(at.0) {
                let (dx, dz) = (x as f32 - at.0, z as f32 - at.1);
                let k = 1.0 - (dx * dx + dz * dz) / (radius * radius);
                if k > 0.0 {
                    change(&mut self.probes[z * SIDE + x], k);
                }
            }
        }
    }

    /// The probe at a grid point, clamped to the world.
    pub fn probe(&self, x: i32, z: i32) -> Probe {
        let clamp = |v: i32| v.clamp(0, SIDE as i32 - 1) as usize;
        self.probes[clamp(z) * SIDE + clamp(x)]
    }

    pub fn nearest(&self, x: f32, z: f32) -> Probe {
        self.probe(x.round() as i32, z.round() as i32)
    }

    /// Ground height between probes.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let (fx, fz) = (x.floor(), z.floor());
        let (tx, tz) = (x - fx, z - fz);
        let (ix, iz) = (fx as i32, fz as i32);
        let near = self.probe(ix, iz).height * (1.0 - tx) + self.probe(ix + 1, iz).height * tx;
        let far =
            self.probe(ix, iz + 1).height * (1.0 - tx) + self.probe(ix + 1, iz + 1).height * tx;
        near * (1.0 - tz) + far * tz
    }

    pub fn normal(&self, x: f32, z: f32) -> [f32; 3] {
        let dx = self.height(x + 1.0, z) - self.height(x - 1.0, z);
        let dz = self.height(x, z + 1.0) - self.height(x, z - 1.0);
        let length = (dx * dx + 4.0 + dz * dz).sqrt();
        [-dx / length, 2.0 / length, -dz / length]
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::OnceLock;

    use super::*;

    pub(crate) fn world() -> &'static World {
        static WORLD: OnceLock<World> = OnceLock::new();
        WORLD.get_or_init(World::generate)
    }

    #[test]
    fn generation_repeats() {
        let again = World::generate();
        for (x, z) in [(3, 7), (128, 128), (250, 11)] {
            assert_eq!(again.probe(x, z).height, world().probe(x, z).height);
            assert_eq!(again.probe(x, z).sun, world().probe(x, z).sun);
        }
    }

    #[test]
    fn probes_clamp_to_the_world() {
        assert_eq!(world().probe(-9, -9).height, world().probe(0, 0).height);
        assert_eq!(world().probe(9999, 0).height, world().probe(256, 0).height);
    }

    #[test]
    fn the_bake_has_both_sun_and_shade() {
        let world = world();
        let lit = world.probes.iter().filter(|p| p.sun > 200).count();
        let shaded = world.probes.iter().filter(|p| p.sun < 100).count();
        assert!(lit > world.probes.len() / 2, "lit {lit}");
        assert!(shaded > 500, "shaded {shaded}");
    }

    #[test]
    fn every_ground_kind_appears_and_meadow_leads() {
        let count = |kind| world().probes.iter().filter(|p| p.ground == kind).count();
        let meadow = count(Ground::Meadow);
        for kind in [Ground::Path, Ground::Sand, Ground::Rock] {
            assert!(count(kind) > 0, "{kind:?} missing");
            assert!(meadow > count(kind), "{kind:?} outnumbers meadow");
        }
    }

    #[test]
    fn trees_exist_and_sit_in_their_chunk() {
        let world = world();
        assert!(world.trees.iter().map(Vec::len).sum::<usize>() > 100);
        for (index, trees) in world.trees.iter().enumerate() {
            for tree in trees {
                let (cx, cz) = (tree.x as usize / CHUNK, tree.z as usize / CHUNK);
                assert_eq!(chunk_index(cx, cz), index);
            }
        }
    }
}
