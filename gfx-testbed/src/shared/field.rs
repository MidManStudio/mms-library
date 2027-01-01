// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/shared/field.rs"
// ============================================================================
//! The chunked world every scene is drawn as: terrain, rocks, trees, water and
//! streamed grass, culled and drawn front to back.

#![allow(unsafe_code)]

use std::time::Instant;

use mid_math::camera::Frustum;
use mid_math::{Mat4, Vec3};
use sola_raylib::ffi;

use crate::shared::config::{CHUNK, CHUNKS, CLUMP_SPACING, GRASS_RANGE};
use crate::shared::gpu::{Drawn, GpuMesh, Kit, Pass, View, IDENTITY};
use crate::shared::impostor::Atlas;
use crate::shared::meshing::{self, MeshData, Rock};
use crate::shared::settings::{GrassStyle, Settings};
use crate::shared::water;
use crate::shared::world::{chunk_index, World};

/// Vertical field of view in degrees.
pub const FOV: f32 = 65.0;
pub const NEAR: f32 = 0.2;
pub const FAR: f32 = 400.0;

/// What a scene has to provide. Everything else is shared.
pub trait Land {
    /// Height of the drawn ground, which is also the ground walked on.
    fn surface(&self, x: f32, z: f32) -> f32;
    fn terrain(&self, cx: usize, cz: usize) -> MeshData;
    fn rocks(&self, cx: usize, cz: usize) -> &[Rock];
    fn water_level(&self) -> f32;
}

/// Moves a walker out of tree trunks and boulders.
pub fn push_out(land: &dyn Land, world: &World, p: &mut [f32; 2], radius: f32) {
    let chunk = |v: f32| (v.max(0.0) as usize / CHUNK).min(CHUNKS - 1);
    let (cx, cz) = (chunk(p[0]), chunk(p[1]));
    for j in cz.saturating_sub(1)..=(cz + 1).min(CHUNKS - 1) {
        for i in cx.saturating_sub(1)..=(cx + 1).min(CHUNKS - 1) {
            let trunks = world.trees[chunk_index(i, j)]
                .iter()
                .map(|t| (t.x, t.z, 0.3 * t.scale));
            let rocks = land
                .rocks(i, j)
                .iter()
                .filter(|r| r.tall > 0.45)
                .map(|r| (r.x, r.z, r.radius * 0.9));
            for (x, z, r) in trunks.chain(rocks) {
                let (dx, dz) = (p[0] - x, p[1] - z);
                let distance = dx.hypot(dz);
                if distance < r + radius && distance > 1e-3 {
                    let k = (r + radius) / distance;
                    *p = [x + dx * k, z + dz * k];
                }
            }
        }
    }
}

struct Chunk {
    terrain: Option<GpuMesh>,
    rocks: Option<GpuMesh>,
    trees: Option<GpuMesh>,
    far_trees: Option<GpuMesh>,
    water: Option<GpuMesh>,
    grass: Option<GpuMesh>,
    /// Set once grass has been built for the current style, even if empty.
    grass_built: bool,
    min: Vec3,
    max: Vec3,
}

impl Chunk {
    /// Horizontal distance from a point to the nearest edge of the chunk.
    fn distance(&self, p: Vec3) -> f32 {
        let dx = (self.min.x - p.x).max(p.x - self.max.x).max(0.0);
        let dz = (self.min.z - p.z).max(p.z - self.max.z).max(0.0);
        dx.hypot(dz)
    }
}

pub struct Field {
    chunks: Vec<Chunk>,
    tree_detail: usize,
    grass_key: (GrassStyle, usize),
    pub build_ms: f32,
}

fn tree_mesh(land: &dyn Land, world: &World, i: usize, detail: usize) -> Option<GpuMesh> {
    let ground = |x, z| land.surface(x, z);
    GpuMesh::upload(&meshing::trees(
        world,
        &ground,
        i % CHUNKS,
        i / CHUNKS,
        detail,
    ))
}

impl Field {
    pub fn new(land: &dyn Land, world: &World, atlas: &Atlas, tree_detail: usize) -> Self {
        let ground = |x, z| land.surface(x, z);
        let chunks = (0..CHUNKS * CHUNKS)
            .map(|i| {
                let (cx, cz) = (i % CHUNKS, i / CHUNKS);
                let terrain = land.terrain(cx, cz);
                let (low, high) = terrain
                    .positions
                    .chunks(3)
                    .fold((f32::MAX, f32::MIN), |(low, high), p| {
                        (low.min(p[1]), high.max(p[1]))
                    });
                let mut rocks = MeshData::default();
                for r in land.rocks(cx, cz) {
                    let probe = world.nearest(r.x, r.z);
                    meshing::rock(
                        &mut rocks,
                        r,
                        meshing::share(probe.sun),
                        meshing::share(probe.sky),
                    );
                }
                // Rocks next door still make foam on this side of the border.
                let mut around = Vec::new();
                for j in cz.saturating_sub(1)..=(cz + 1).min(CHUNKS - 1) {
                    for i in cx.saturating_sub(1)..=(cx + 1).min(CHUNKS - 1) {
                        around.extend_from_slice(land.rocks(i, j));
                    }
                }
                let water = water::sheet(&ground, &around, land.water_level(), cx, cz);
                let corner = |x: usize, y: f32, z: usize| {
                    Vec3::new((x * CHUNK) as f32, y, (z * CHUNK) as f32)
                };
                Chunk {
                    terrain: GpuMesh::upload(&terrain),
                    rocks: GpuMesh::upload(&rocks),
                    trees: tree_mesh(land, world, i, tree_detail),
                    far_trees: GpuMesh::upload(&atlas.cards(world, &ground, cx, cz)),
                    water: GpuMesh::upload(&water),
                    grass: None,
                    grass_built: false,
                    min: corner(cx, low - 1.0, cz),
                    // Room for the tallest canopy above the highest ground.
                    max: corner(cx + 1, high.max(land.water_level()) + 7.5, cz + 1),
                }
            })
            .collect();
        Self {
            chunks,
            tree_detail,
            grass_key: (GrassStyle::Off, 0),
            build_ms: 0.0,
        }
    }

    /// Rebuilds trees when their detail changes, then builds at most one chunk
    /// of grass per frame, nearest first, and frees what is far behind.
    pub fn update(&mut self, land: &dyn Land, world: &World, eye: Vec3, settings: &Settings) {
        if settings.tree_detail() != self.tree_detail {
            self.tree_detail = settings.tree_detail();
            for (i, chunk) in self.chunks.iter_mut().enumerate() {
                chunk.trees = tree_mesh(land, world, i, self.tree_detail);
            }
        }
        let key = (settings.grass, settings.density);
        if key != self.grass_key {
            for chunk in &mut self.chunks {
                chunk.grass = None;
                chunk.grass_built = false;
            }
            self.grass_key = key;
        }
        if settings.grass == GrassStyle::Off {
            return;
        }
        let range = GRASS_RANGE[settings.range];
        let mut next: Option<(f32, usize)> = None;
        for (i, chunk) in self.chunks.iter_mut().enumerate() {
            let distance = chunk.distance(eye);
            if distance > range + CHUNK as f32 {
                chunk.grass = None;
                chunk.grass_built = false;
            } else if distance < range && !chunk.grass_built {
                match next {
                    Some((best, _)) if best <= distance => {}
                    _ => next = Some((distance, i)),
                }
            }
        }
        if let Some((_, i)) = next {
            let start = Instant::now();
            let (cx, cz) = (i % CHUNKS, i / CHUNKS);
            let spacing = CLUMP_SPACING[settings.density];
            let ground = |x, z| land.surface(x, z);
            let data = match settings.grass {
                GrassStyle::Cards => meshing::cards(world, &ground, cx, cz, spacing),
                _ => meshing::blades(world, &ground, cx, cz, spacing),
            };
            self.chunks[i].grass = GpuMesh::upload(&data);
            self.chunks[i].grass_built = true;
            self.build_ms = start.elapsed().as_secs_f32() * 1000.0;
        }
    }

    /// Call between `BeginMode3D` and `EndMode3D`.
    pub fn draw(&self, kit: &mut Kit, view: &View, settings: &Settings) -> Drawn {
        let projection = Mat4::perspective_rh_gl(FOV.to_radians(), view.aspect, NEAR, FAR);
        let look = Mat4::look_at_rh(view.eye, view.target, Vec3::new(0.0, 1.0, 0.0));
        let frustum = Frustum::from_view_proj(projection * look);
        let mut visible: Vec<(f32, &Chunk)> = self
            .chunks
            .iter()
            .filter(|c| frustum.test_aabb(c.min, c.max))
            .map(|c| (c.distance(view.eye), c))
            .collect();
        // Front to back, so hidden pixels are rejected before shading.
        visible.sort_by(|a, b| a.0.total_cmp(&b.0));

        let mut drawn = Drawn::default();
        let draw = |pass: &Pass, mesh: &Option<GpuMesh>, drawn: &mut Drawn| {
            if let Some(mesh) = mesh {
                pass.draw(mesh, &IDENTITY, drawn);
            }
        };
        // Trees sway but never fade out.
        kit.solid.set_fade(1.0e6);
        let trees_until = settings.tree_distance();
        for (distance, chunk) in &visible {
            if *distance < trees_until {
                draw(&kit.solid, &chunk.trees, &mut drawn);
            } else {
                draw(&kit.far_tree, &chunk.far_trees, &mut drawn);
            }
            draw(&kit.solid, &chunk.rocks, &mut drawn);
            draw(&kit.solid, &chunk.terrain, &mut drawn);
        }

        let range = GRASS_RANGE[settings.range];
        let pass = match settings.grass {
            GrassStyle::Cards => &mut kit.cutout,
            _ => &mut kit.solid,
        };
        pass.set_fade(range);
        // SAFETY: blades and cards are single sheets seen from both sides.
        unsafe { ffi::rlDisableBackfaceCulling() };
        for (distance, chunk) in &visible {
            if *distance < range && chunk.grass.is_some() {
                draw(pass, &chunk.grass, &mut drawn);
                drawn.grass_chunks += 1;
            }
        }
        // SAFETY: restores the default.
        unsafe { ffi::rlEnableBackfaceCulling() };

        kit.water.set_detail(settings.water_detail());
        for (_, chunk) in &visible {
            draw(&kit.water, &chunk.water, &mut drawn);
        }
        drawn
    }
}
