// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/scenes/blocks/mod.rs"
// ============================================================================
//! Cube-column hills with a surface baked over them, and rocks that the land
//! places itself: boulders under cliffs and slabs on ledges.

mod terrain;

use std::rc::Rc;

use mid_math::ran_gen::Pcg32;

use crate::shared::config::{CHUNK, CHUNKS, SEED};
use crate::shared::field::Land;
use crate::shared::meshing::{MeshData, Rock};
use crate::shared::settings::Shape;
use crate::shared::world::{chunk_index, World};
use terrain::Columns;

pub struct Blocks {
    world: Rc<World>,
    columns: Columns,
    rocks: Vec<Vec<Rock>>,
}

impl Blocks {
    pub fn new(world: Rc<World>, shape: Shape) -> Self {
        let columns = Columns::new(&world, shape);
        let rocks = (0..CHUNKS * CHUNKS)
            .map(|i| rocks(&columns, i % CHUNKS, i / CHUNKS))
            .collect();
        Self {
            world,
            columns,
            rocks,
        }
    }
}

fn rocks(columns: &Columns, cx: usize, cz: usize) -> Vec<Rock> {
    let mut rng = Pcg32::new(SEED ^ chunk_index(cx, cz) as u64, 43);
    let mut out = Vec::new();
    for _ in 0..160 {
        let x = (cx * CHUNK) as f32 + rng.range_f32(1.0, CHUNK as f32 - 1.0);
        let z = (cz * CHUNK) as f32 + rng.range_f32(1.0, CHUNK as f32 - 1.0);
        let size = rng.range_f32(0.0, 1.0);
        let keep = rng.range_f32(0.0, 1.0);
        let (ix, iz) = (x as i32, z as i32);
        let here = columns.top(ix, iz);
        let around =
            [(2, 0), (-2, 0), (0, 2), (0, -2)].map(|(dx, dz)| columns.top(ix + dx, iz + dz) - here);
        let above = around.iter().copied().fold(0.0, f32::max);
        let below = around.iter().copied().fold(0.0, f32::min);
        let shore = here > columns.water - 1.5 && here < columns.water + 0.5;
        let (radius, tall) = if above >= 2.0 && below > -2.0 && keep < 0.45 {
            // Boulder at the foot of a slope.
            (0.45 + size * 0.75, 0.35 + size * 0.5)
        } else if below <= -2.0 && keep < 0.15 {
            // Slab on a ledge.
            (0.8 + size * 0.6, 0.22)
        } else if shore && keep < 0.10 {
            (0.4 + size * 0.5, 0.3 + size * 0.3)
        } else {
            continue;
        };
        out.push(Rock {
            x,
            y: columns.surface(x, z) + tall * 0.25,
            z,
            radius,
            tall,
        });
    }
    out
}

impl Land for Blocks {
    fn surface(&self, x: f32, z: f32) -> f32 {
        self.columns.surface(x, z)
    }

    fn terrain(&self, cx: usize, cz: usize) -> MeshData {
        self.columns.mesh(&self.world, cx, cz)
    }

    fn rocks(&self, cx: usize, cz: usize) -> &[Rock] {
        &self.rocks[chunk_index(cx, cz)]
    }

    fn water_level(&self) -> f32 {
        self.columns.water
    }
}
