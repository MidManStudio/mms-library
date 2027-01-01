// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/scenes/blocks/terrain.rs"
// ============================================================================
//! Cube columns as the data, and three ways of drawing ground over them. The
//! height walked on is read from the same numbers as the mesh.

use crate::shared::config::{CHUNK, WORLD_SIZE};
use crate::shared::meshing::{self, lit, mix, share, MeshData};
use crate::shared::settings::Shape;
use crate::shared::world::{Ground, World};

/// Columns along one world edge, one metre each.
const SIDE: usize = WORLD_SIZE;
/// Heights are exaggerated so that the blocks form real cliffs.
const STRETCH: f32 = 1.6;

pub struct Columns {
    /// Top of each column, in whole metres.
    tops: Vec<f32>,
    /// Ground height at each grid corner for the two baked surfaces.
    corners: Vec<f32>,
    pub shape: Shape,
    pub water: f32,
}

/// Flattens the middle of each metre step into a tread with a rounded riser.
fn terrace(h: f32) -> f32 {
    let t = ((h - h.floor() - 0.25) / 0.5).clamp(0.0, 1.0);
    h.floor() + t * t * (3.0 - 2.0 * t)
}

impl Columns {
    pub fn new(world: &World, shape: Shape) -> Self {
        let tops = (0..SIDE * SIDE)
            .map(|i| {
                let (x, z) = ((i % SIDE) as f32 + 0.5, (i / SIDE) as f32 + 0.5);
                (world.height(x, z) * STRETCH).round()
            })
            .collect();
        let mut columns = Self {
            tops,
            corners: Vec::new(),
            shape,
            water: (world.water * STRETCH).floor() + 0.6,
        };
        // A corner is the average of the four columns that touch it.
        columns.corners = (0..(SIDE + 1) * (SIDE + 1))
            .map(|i| {
                let (x, z) = ((i % (SIDE + 1)) as i32, (i / (SIDE + 1)) as i32);
                let h = (columns.top(x - 1, z - 1)
                    + columns.top(x, z - 1)
                    + columns.top(x - 1, z)
                    + columns.top(x, z))
                    / 4.0;
                if shape == Shape::Terraces {
                    // Two-metre treads read clearly from a distance.
                    terrace(h / 2.0) * 2.0
                } else {
                    h
                }
            })
            .collect();
        columns
    }

    pub fn top(&self, x: i32, z: i32) -> f32 {
        let clamp = |v: i32| v.clamp(0, SIDE as i32 - 1) as usize;
        self.tops[clamp(z) * SIDE + clamp(x)]
    }

    fn corner(&self, x: i32, z: i32) -> f32 {
        let clamp = |v: i32| v.clamp(0, SIDE as i32) as usize;
        self.corners[clamp(z) * (SIDE + 1) + clamp(x)]
    }

    pub fn surface(&self, x: f32, z: f32) -> f32 {
        let (ix, iz) = (x.floor() as i32, z.floor() as i32);
        if self.shape == Shape::Cubes {
            return self.top(ix, iz);
        }
        let (u, v) = (x - x.floor(), z - z.floor());
        let at = |i, j| self.corner(ix + i, iz + j);
        // Same diagonal as the indices below.
        if u + v <= 1.0 {
            at(0, 0) + u * (at(1, 0) - at(0, 0)) + v * (at(0, 1) - at(0, 0))
        } else {
            at(1, 1) + (1.0 - u) * (at(0, 1) - at(1, 1)) + (1.0 - v) * (at(1, 0) - at(1, 1))
        }
    }

    fn color(&self, world: &World, x: f32, z: f32, height: f32, normal: [f32; 3]) -> [u8; 4] {
        let mut probe = world.nearest(x, z);
        probe.ground = if height < self.water + 0.7 {
            Ground::Sand
        } else if probe.ground == Ground::Path {
            Ground::Path
        } else {
            Ground::Meadow
        };
        // Rock only where the surface is truly a cliff.
        let cliff = ((0.78 - normal[1]) / 0.12).clamp(0.0, 1.0);
        let albedo = mix(meshing::ground_albedo(probe), [0.47, 0.45, 0.42], cliff);
        lit(albedo, normal, share(probe.sun), share(probe.sky))
    }

    /// Ground mesh of one chunk in the current shape.
    pub fn mesh(&self, world: &World, cx: usize, cz: usize) -> MeshData {
        if self.shape == Shape::Cubes {
            self.cubes(world, cx, cz)
        } else {
            self.baked(world, cx, cz)
        }
    }

    fn baked(&self, world: &World, cx: usize, cz: usize) -> MeshData {
        let side = CHUNK + 1;
        let mut mesh = MeshData::default();
        for j in 0..side {
            for i in 0..side {
                let (x, z) = ((cx * CHUNK + i) as i32, (cz * CHUNK + j) as i32);
                let dx = self.corner(x + 1, z) - self.corner(x - 1, z);
                let dz = self.corner(x, z + 1) - self.corner(x, z - 1);
                let length = (dx * dx + 4.0 + dz * dz).sqrt();
                let normal = [-dx / length, 2.0 / length, -dz / length];
                let height = self.corner(x, z);
                let color = self.color(world, x as f32, z as f32, height, normal);
                mesh.push([x as f32, height, z as f32], color, [0.0, 0.0]);
            }
        }
        for j in 0..CHUNK {
            for i in 0..CHUNK {
                let a = (j * side + i) as u16;
                let (b, c) = (a + side as u16, a + 1);
                mesh.indices.extend_from_slice(&[a, b, c, c, b, b + 1]);
            }
        }
        mesh
    }

    fn cubes(&self, world: &World, cx: usize, cz: usize) -> MeshData {
        let mut mesh = MeshData::default();
        let mut quad = |corners: [[f32; 3]; 4], color: [u8; 4]| {
            for i in [0, 1, 2, 0, 2, 3] {
                mesh.push(corners[i], color, [0.0, 0.0]);
            }
        };
        for z in (cz * CHUNK) as i32..((cz + 1) * CHUNK) as i32 {
            for x in (cx * CHUNK) as i32..((cx + 1) * CHUNK) as i32 {
                let top = self.top(x, z);
                let (x0, z0) = (x as f32, z as f32);
                let (x1, z1) = (x0 + 1.0, z0 + 1.0);
                let color = self.color(world, x0 + 0.5, z0 + 0.5, top, [0.0, 1.0, 0.0]);
                quad(
                    [[x0, top, z0], [x0, top, z1], [x1, top, z1], [x1, top, z0]],
                    color,
                );
                let probe = world.nearest(x0 + 0.5, z0 + 0.5);
                // Each side: the neighbour, the face normal and the edge along it.
                for (nx, nz, normal, a, b) in [
                    (x + 1, z, [1.0, 0.0, 0.0], (x1, z0), (x1, z1)),
                    (x - 1, z, [-1.0, 0.0, 0.0], (x0, z1), (x0, z0)),
                    (x, z + 1, [0.0, 0.0, 1.0], (x1, z1), (x0, z1)),
                    (x, z - 1, [0.0, 0.0, -1.0], (x0, z0), (x1, z0)),
                ] {
                    let low = self.top(nx, nz);
                    if low >= top {
                        continue;
                    }
                    let albedo = if top - low >= 2.0 {
                        [0.47, 0.45, 0.42]
                    } else {
                        [0.46, 0.33, 0.20]
                    };
                    quad(
                        [
                            [a.0, low, a.1],
                            [a.0, top, a.1],
                            [b.0, top, b.1],
                            [b.0, low, b.1],
                        ],
                        // Walls take little sky light, so lift them off black.
                        lit(mix(albedo, [1.0; 3], 0.12), normal, share(probe.sun), 1.4),
                    );
                }
            }
        }
        mesh
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::world::tests::world;

    #[test]
    fn the_walked_surface_is_the_drawn_one() {
        for shape in [Shape::Smooth, Shape::Terraces] {
            let columns = Columns::new(world(), shape);
            for p in columns.mesh(world(), 2, 3).positions.chunks(3) {
                let height = columns.surface(p[0], p[2]);
                assert!((height - p[1]).abs() < 0.01, "{shape:?} {height} {}", p[1]);
            }
        }
    }

    #[test]
    fn cube_faces_point_outwards() {
        let columns = Columns::new(world(), Shape::Cubes);
        let mesh = columns.mesh(world(), 1, 1);
        for t in mesh.positions.chunks(9) {
            let e: [f32; 3] = std::array::from_fn(|i| t[3 + i] - t[i]);
            let f: [f32; 3] = std::array::from_fn(|i| t[6 + i] - t[i]);
            let up = e[2] * f[0] - e[0] * f[2];
            // Tops face up and walls are vertical.
            assert!(up >= 0.0);
        }
        assert!(mesh.triangles() >= CHUNK * CHUNK * 2);
    }

    #[test]
    fn terraces_keep_whole_steps_flat() {
        assert_eq!(terrace(2.1), 2.0);
        assert_eq!(terrace(2.9), 3.0);
        assert!((terrace(2.5) - 2.5).abs() < 1e-6);
    }
}
