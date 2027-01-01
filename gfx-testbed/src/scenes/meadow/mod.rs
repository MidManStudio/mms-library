// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/scenes/meadow/mod.rs"
// ============================================================================
//! Rolling meadow straight from the probe grid, with rocks along the water.

use std::rc::Rc;

use mid_math::ran_gen::Pcg32;

use crate::shared::config::{CHUNK, CHUNKS, SEED};
use crate::shared::field::Land;
use crate::shared::meshing::{self, MeshData, Rock};
use crate::shared::world::{chunk_index, World};

pub struct Meadow {
    world: Rc<World>,
    rocks: Vec<Vec<Rock>>,
}

impl Meadow {
    pub fn new(world: Rc<World>) -> Self {
        let rocks = (0..CHUNKS * CHUNKS)
            .map(|i| rocks(&world, i % CHUNKS, i / CHUNKS))
            .collect();
        Self { world, rocks }
    }
}

/// Stones in the shallows and boulders on steep ground.
fn rocks(world: &World, cx: usize, cz: usize) -> Vec<Rock> {
    let mut rng = Pcg32::new(SEED ^ chunk_index(cx, cz) as u64, 41);
    let mut out = Vec::new();
    for _ in 0..60 {
        let x = (cx * CHUNK) as f32 + rng.range_f32(1.0, CHUNK as f32 - 1.0);
        let z = (cz * CHUNK) as f32 + rng.range_f32(1.0, CHUNK as f32 - 1.0);
        let radius = rng.range_f32(0.35, 1.0);
        let keep = rng.range_f32(0.0, 1.0);
        let height = meshing::surface_height(world, x, z);
        let shore = height > world.water - 0.7 && height < world.water + 0.2;
        let steep = world.normal(x, z)[1] < 0.82;
        if (shore && keep < 0.45) || (steep && keep < 0.06) {
            out.push(Rock {
                x,
                y: height + radius * 0.2,
                z,
                radius,
                tall: radius * 0.65,
            });
        }
    }
    out
}

impl Land for Meadow {
    fn surface(&self, x: f32, z: f32) -> f32 {
        meshing::surface_height(&self.world, x, z)
    }

    fn terrain(&self, cx: usize, cz: usize) -> MeshData {
        meshing::terrain(&self.world, cx, cz)
    }

    fn rocks(&self, cx: usize, cz: usize) -> &[Rock] {
        &self.rocks[chunk_index(cx, cz)]
    }

    fn water_level(&self) -> f32 {
        self.world.water
    }
}
