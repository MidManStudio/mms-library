// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/shared/impostor.rs"
// ============================================================================
//! Far trees as camera-facing cards: photographs of one tree from eight sides,
//! drawn on strips trimmed to its outline so little empty space is shaded.
//! The photographs are rasterised on the CPU once, at start-up.

use crate::shared::meshing::{self, MeshData, Surface};
use crate::shared::world::{chunk_index, Tree, World};

/// Sides photographed. Also used by the shader.
pub const VIEWS: usize = 8;
const CELL_W: usize = 64;
const CELL_H: usize = 128;
/// Horizontal strips each card is cut into.
const STRIPS: usize = 6;

pub struct Atlas {
    /// RGBA, `VIEWS` cells in one row.
    pub pixels: Vec<u8>,
    /// Half width, lowest and highest point of the card in metres, at scale 1.
    half: f32,
    low: f32,
    high: f32,
    /// Trimmed half width of each strip, bottom first.
    strips: [f32; STRIPS],
}

impl Atlas {
    pub const WIDTH: usize = CELL_W * VIEWS;
    pub const HEIGHT: usize = CELL_H;

    /// Photographs `tree`, a mesh standing at the origin.
    pub fn bake(tree: &MeshData) -> Self {
        let points: Vec<[f32; 3]> = tree
            .positions
            .chunks(3)
            .map(|p| [p[0], p[1], p[2]])
            .collect();
        let half = points.iter().map(|p| p[0].hypot(p[2])).fold(0.1, f32::max);
        let low = points.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        let high = points.iter().map(|p| p[1]).fold(f32::MIN, f32::max);
        let mut pixels = vec![0u8; Self::WIDTH * Self::HEIGHT * 4];
        for view in 0..VIEWS {
            let angle = view as f32 / VIEWS as f32 * std::f32::consts::TAU;
            let (sin, cos) = angle.sin_cos();
            // Cell pixel x, pixel y and nearness for a point seen from `angle`.
            let project = |p: [f32; 3]| {
                let right = p[0] * sin - p[2] * cos;
                [
                    (right / half * 0.5 + 0.5) * (CELL_W - 1) as f32,
                    (high - p[1]) / (high - low) * (CELL_H - 1) as f32,
                    p[0] * cos + p[2] * sin,
                ]
            };
            let mut nearest = vec![f32::MIN; CELL_W * CELL_H];
            for (t, corners) in points.chunks(3).enumerate() {
                let [a, b, c] = [
                    project(corners[0]),
                    project(corners[1]),
                    project(corners[2]),
                ];
                let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                if area.abs() < 1e-6 {
                    continue;
                }
                let span = |i: usize, limit: usize| {
                    let low = a[i].min(b[i]).min(c[i]).floor().max(0.0) as usize;
                    let high = a[i].max(b[i]).max(c[i]).ceil().min((limit - 1) as f32) as usize;
                    low..=high
                };
                for y in span(1, CELL_H) {
                    for x in span(0, CELL_W) {
                        let (px, py) = (x as f32, y as f32);
                        let edge = |u: [f32; 3], v: [f32; 3]| {
                            ((v[0] - u[0]) * (py - u[1]) - (v[1] - u[1]) * (px - u[0])) / area
                        };
                        let w = [edge(b, c), edge(c, a), edge(a, b)];
                        if w.iter().any(|w| *w < -0.001) {
                            continue;
                        }
                        let depth = w[0] * a[2] + w[1] * b[2] + w[2] * c[2];
                        if depth <= nearest[y * CELL_W + x] {
                            continue;
                        }
                        nearest[y * CELL_W + x] = depth;
                        let at = (y * Self::WIDTH + view * CELL_W + x) * 4;
                        for channel in 0..3 {
                            let color =
                                |v: usize| f32::from(tree.colors[(t * 3 + v) * 4 + channel]);
                            pixels[at + channel] =
                                (w[0] * color(0) + w[1] * color(1) + w[2] * color(2)) as u8;
                        }
                        pixels[at + 3] = 255;
                    }
                }
            }
        }
        let mut atlas = Self {
            pixels,
            half,
            low,
            high,
            strips: [0.0; STRIPS],
        };
        atlas.trim();
        atlas
    }

    /// The widest any view gets within each strip.
    fn trim(&mut self) {
        for strip in 0..STRIPS {
            let rows = (STRIPS - 1 - strip) * CELL_H / STRIPS..(STRIPS - strip) * CELL_H / STRIPS;
            let mut widest = 0.0f32;
            for y in rows {
                for x in 0..Self::WIDTH {
                    if self.pixels[(y * Self::WIDTH + x) * 4 + 3] > 0 {
                        let from_middle = ((x % CELL_W) as f32 + 0.5) / CELL_W as f32 - 0.5;
                        widest = widest.max(from_middle.abs() * 2.0);
                    }
                }
            }
            // One texel of margin for filtering.
            self.strips[strip] = (widest + 2.0 / CELL_W as f32).min(1.0) * self.half;
        }
    }

    /// Share of the card's rectangle that is still drawn after trimming.
    pub fn drawn_share(&self) -> f32 {
        self.strips.iter().sum::<f32>() / (STRIPS as f32 * self.half)
    }

    /// Cards for every tree of a chunk. Position is the foot plus height; `wind`
    /// carries the sideways offset the shader applies and the tree's turn.
    pub fn cards(&self, world: &World, ground: Surface, cx: usize, cz: usize) -> MeshData {
        let mut mesh = MeshData::default();
        for tree in &world.trees[chunk_index(cx, cz)] {
            let foot = ground(tree.x, tree.z) - 0.1;
            let turn = (tree.seed % 1024) as f32 / 1024.0;
            let shade = (0.55 + 0.45 * meshing::share(tree.sun)) * 255.0;
            let color = [shade as u8, shade as u8, shade as u8, 255];
            let step = (self.high - self.low) / STRIPS as f32;
            for (strip, &width) in self.strips.iter().enumerate() {
                let (y0, y1) = (strip as f32 * step, (strip + 1) as f32 * step);
                for (side, y) in [
                    (-1.0, y0),
                    (1.0, y0),
                    (1.0, y1),
                    (-1.0, y0),
                    (1.0, y1),
                    (-1.0, y1),
                ] {
                    let height = foot + (self.low + y) * tree.scale;
                    mesh.push(
                        [tree.x, height, tree.z],
                        color,
                        [side * width * tree.scale, turn],
                    );
                    mesh.uv.extend_from_slice(&[
                        0.5 + side * width / self.half * 0.5,
                        1.0 - y / (self.high - self.low),
                    ]);
                }
            }
        }
        mesh
    }
}

/// The tree that gets photographed: full detail, alone at the origin.
pub fn specimen() -> MeshData {
    let mut mesh = MeshData::default();
    let tree = Tree {
        x: 0.0,
        z: 0.0,
        scale: 1.0,
        seed: 7,
        sun: 255,
    };
    meshing::tree(&mut mesh, &meshing::sphere(true), &tree, 0.0, 2);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_view_holds_a_tree_and_clear_sky() {
        let atlas = Atlas::bake(&specimen());
        for view in 0..VIEWS {
            let solid = (0..CELL_H)
                .flat_map(|y| (0..CELL_W).map(move |x| (x, y)))
                .filter(|&(x, y)| atlas.pixels[(y * Atlas::WIDTH + view * CELL_W + x) * 4 + 3] > 0)
                .count();
            let all = CELL_W * CELL_H;
            assert!(
                solid > all / 6 && solid < all * 4 / 5,
                "view {view}: {solid}"
            );
        }
    }

    #[test]
    fn strips_are_trimmed_to_the_trunk() {
        let atlas = Atlas::bake(&specimen());
        assert!(atlas.strips[0] < atlas.half * 0.4, "{:?}", atlas.strips);
        assert!(atlas.drawn_share() < 0.85, "{}", atlas.drawn_share());
    }
}
