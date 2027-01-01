// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/shared/meshing.rs"
// ============================================================================
//! Builds vertex data on the CPU with all lighting baked into vertex colours.
//! Nothing here touches the GPU.

use mid_math::ran_gen::Pcg32;

use crate::shared::config::{BLADES_PER_CLUMP, CHUNK, SEED, SUN_DIR, TERRAIN_STEP};
use crate::shared::world::{chunk_index, Ground, Probe, Tree, World, CANOPY_HEIGHT};

/// Height of the walkable ground at a point.
pub type Surface<'a> = &'a dyn Fn(f32, f32) -> f32;

#[derive(Default)]
pub struct MeshData {
    pub positions: Vec<f32>,
    pub colors: Vec<u8>,
    /// Card texture coordinates. Empty for everything else.
    pub uv: Vec<f32>,
    /// Height above the root in metres (drives sway and fade), then a phase.
    pub wind: Vec<f32>,
    pub indices: Vec<u16>,
}

impl MeshData {
    pub fn vertices(&self) -> usize {
        self.positions.len() / 3
    }

    pub fn triangles(&self) -> usize {
        if self.indices.is_empty() {
            self.vertices() / 3
        } else {
            self.indices.len() / 3
        }
    }

    pub fn push(&mut self, position: [f32; 3], color: [u8; 4], wind: [f32; 2]) {
        self.positions.extend_from_slice(&position);
        self.colors.extend_from_slice(&color);
        self.wind.extend_from_slice(&wind);
    }
}

pub fn mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

pub fn scaled(c: [f32; 3], s: f32) -> [f32; 3] {
    c.map(|v| v * s)
}

fn unit(v: [f32; 3]) -> [f32; 3] {
    let length = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-6);
    scaled(v, 1.0 / length)
}

pub fn share(byte: u8) -> f32 {
    f32::from(byte) / 255.0
}

/// Sun plus sky light on a surface, evaluated once per vertex at build time.
pub fn lit(albedo: [f32; 3], normal: [f32; 3], sun: f32, sky: f32) -> [u8; 4] {
    let s = unit(SUN_DIR);
    let facing = (normal[0] * s[0] + normal[1] * s[1] + normal[2] * s[2]).max(0.0);
    let dome = (0.38 + 0.22 * normal[1].max(0.0)) * sky;
    let sun_light = [1.20, 1.07, 0.84];
    let sky_light = [0.74, 0.86, 1.10];
    let out: [f32; 3] = std::array::from_fn(|i| {
        albedo[i] * (sun_light[i] * facing * sun + sky_light[i] * dome + 0.10)
    });
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
    [byte(out[0]), byte(out[1]), byte(out[2]), 255]
}

pub fn ground_albedo(probe: Probe) -> [f32; 3] {
    match probe.ground {
        Ground::Meadow => mix([0.28, 0.46, 0.15], [0.66, 0.55, 0.25], share(probe.dry)),
        Ground::Path => [0.55, 0.40, 0.24],
        Ground::Sand => [0.74, 0.65, 0.43],
        Ground::Rock => [0.47, 0.45, 0.42],
    }
}

/// Height of the drawn terrain, which is coarser than the probe grid. Anything
/// standing on the ground uses this so it neither floats nor pokes through.
pub fn surface_height(world: &World, x: f32, z: f32) -> f32 {
    let step = TERRAIN_STEP as f32;
    let (gx, gz) = ((x / step).floor(), (z / step).floor());
    let (u, v) = (x / step - gx, z / step - gz);
    let at = |i: f32, j: f32| {
        world
            .probe(((gx + i) * step) as i32, ((gz + j) * step) as i32)
            .height
    };
    // Same diagonal as the terrain indices.
    if u + v <= 1.0 {
        at(0.0, 0.0) + u * (at(1.0, 0.0) - at(0.0, 0.0)) + v * (at(0.0, 1.0) - at(0.0, 0.0))
    } else {
        at(1.0, 1.0)
            + (1.0 - u) * (at(0.0, 1.0) - at(1.0, 1.0))
            + (1.0 - v) * (at(1.0, 0.0) - at(1.0, 1.0))
    }
}

pub fn terrain(world: &World, cx: usize, cz: usize) -> MeshData {
    let side = CHUNK / TERRAIN_STEP + 1;
    let mut mesh = MeshData::default();
    for j in 0..side {
        for i in 0..side {
            let x = (cx * CHUNK + i * TERRAIN_STEP) as f32;
            let z = (cz * CHUNK + j * TERRAIN_STEP) as f32;
            let probe = world.nearest(x, z);
            let color = lit(
                ground_albedo(probe),
                world.normal(x, z),
                share(probe.sun),
                share(probe.sky),
            );
            mesh.push([x, probe.height, z], color, [0.0, 0.0]);
        }
    }
    for j in 0..side - 1 {
        for i in 0..side - 1 {
            let a = (j * side + i) as u16;
            let (b, c) = (a + side as u16, a + 1);
            mesh.indices.extend_from_slice(&[a, b, c, c, b, b + 1]);
        }
    }
    mesh
}

struct Clump {
    x: f32,
    z: f32,
    dry: f32,
    base: [u8; 4],
    tip: [u8; 4],
}

/// Jittered grid of clump positions on meadow, shared by blades and cards.
fn clumps(
    world: &World,
    ground: Surface,
    cx: usize,
    cz: usize,
    spacing: f32,
    rng: &mut Pcg32,
) -> Vec<Clump> {
    let cells = (CHUNK as f32 / spacing) as usize;
    let step = CHUNK as f32 / cells as f32;
    let mut out = Vec::with_capacity(cells * cells);
    for j in 0..cells {
        for i in 0..cells {
            let x = (cx * CHUNK) as f32 + (i as f32 + rng.range_f32(0.15, 0.85)) * step;
            let z = (cz * CHUNK) as f32 + (j as f32 + rng.range_f32(0.15, 0.85)) * step;
            let probe = world.nearest(x, z);
            if probe.ground != Ground::Meadow {
                continue;
            }
            // Nothing grows on a face steeper than about one in one.
            if (ground(x + 0.6, z) - ground(x - 0.6, z)).abs() > 1.2
                || (ground(x, z + 0.6) - ground(x, z - 0.6)).abs() > 1.2
            {
                continue;
            }
            let dry = share(probe.dry);
            let normal = world.normal(x, z);
            let (sun, sky) = (share(probe.sun), share(probe.sky));
            out.push(Clump {
                x,
                z,
                dry,
                base: lit(scaled(ground_albedo(probe), 0.72), normal, sun, sky),
                tip: lit(
                    mix([0.52, 0.76, 0.22], [0.90, 0.74, 0.34], dry),
                    normal,
                    sun,
                    sky,
                ),
            });
        }
    }
    out
}

/// Solid triangle blades: more vertices, no discarded pixels.
pub fn blades(world: &World, ground: Surface, cx: usize, cz: usize, spacing: f32) -> MeshData {
    let mut rng = Pcg32::new(SEED ^ chunk_index(cx, cz) as u64, 11);
    let mut mesh = MeshData::default();
    for clump in clumps(world, ground, cx, cz, spacing, &mut rng) {
        for _ in 0..BLADES_PER_CLUMP {
            let (sin, cos) = rng.range_f32(0.0, std::f32::consts::TAU).sin_cos();
            let x = clump.x + rng.range_f32(-0.32, 0.32);
            let z = clump.z + rng.range_f32(-0.32, 0.32);
            let y = ground(x, z) - 0.02;
            let tall = rng.range_f32(0.28, 0.62) * (1.0 - 0.35 * clump.dry);
            let half = rng.range_f32(0.035, 0.055);
            let lean = (rng.range_f32(-0.18, 0.18), rng.range_f32(-0.18, 0.18));
            let phase = rng.range_f32(0.0, std::f32::consts::TAU);
            mesh.push(
                [x - cos * half, y, z - sin * half],
                clump.base,
                [0.0, phase],
            );
            mesh.push(
                [x + cos * half, y, z + sin * half],
                clump.base,
                [0.0, phase],
            );
            mesh.push([x + lean.0, y + tall, z + lean.1], clump.tip, [tall, phase]);
        }
    }
    mesh
}

/// Two crossed, trimmed cards per clump: few vertices, but pixels are discarded.
pub fn cards(world: &World, ground: Surface, cx: usize, cz: usize, spacing: f32) -> MeshData {
    let mut rng = Pcg32::new(SEED ^ chunk_index(cx, cz) as u64, 13);
    let mut mesh = MeshData::default();
    for clump in clumps(world, ground, cx, cz, spacing, &mut rng) {
        let turn = rng.range_f32(0.0, std::f32::consts::PI);
        let half = rng.range_f32(0.40, 0.54);
        let tall = rng.range_f32(0.46, 0.72) * (1.0 - 0.35 * clump.dry);
        let phase = rng.range_f32(0.0, std::f32::consts::TAU);
        let y = ground(clump.x, clump.z) - 0.04;
        for angle in [turn, turn + std::f32::consts::FRAC_PI_2] {
            let (sin, cos) = angle.sin_cos();
            // Trapezoid: the top is 70% as wide, matching the texture's empty corners.
            let corner = |side: f32, up: bool| {
                let reach = half * side * if up { 0.7 } else { 1.0 };
                let lift = if up { tall } else { 0.0 };
                [clump.x + cos * reach, y + lift, clump.z + sin * reach]
            };
            for (side, up) in [
                (-1.0, false),
                (1.0, false),
                (1.0, true),
                (-1.0, false),
                (1.0, true),
                (-1.0, true),
            ] {
                let color = if up { clump.tip } else { clump.base };
                mesh.push(
                    corner(side, up),
                    color,
                    [if up { tall } else { 0.0 }, phase],
                );
                let u = 0.5 + side * if up { 0.35 } else { 0.5 };
                mesh.uv.extend_from_slice(&[u, if up { 0.0 } else { 1.0 }]);
            }
        }
    }
    mesh
}

/// RGBA pixels of one grass clump with light painted in: dark foot, bright tips.
pub fn card_texture(size: usize) -> Vec<u8> {
    let mut pixels = vec![0u8; size * size * 4];
    let at = |i: usize| (i as f32 + 0.5) / size as f32;
    for y in 0..size {
        let shade = ((0.45 + 0.55 * (1.0 - at(y))) * 255.0) as u8;
        for x in 0..size {
            pixels[(y * size + x) * 4..][..3].fill(shade);
        }
    }
    let mut rng = Pcg32::new(SEED, 23);
    for _ in 0..24 {
        let foot = rng.range_f32(0.07, 0.93);
        let half = rng.range_f32(0.025, 0.055);
        let tip = (
            (foot + rng.range_f32(-0.2, 0.2)).clamp(0.17, 0.83),
            rng.range_f32(0.02, 0.5),
        );
        let corners = [(foot - half, 1.0), (foot + half, 1.0), tip];
        for y in 0..size {
            for x in 0..size {
                let p = (at(x), at(y));
                let edge = |a: (f32, f32), b: (f32, f32)| {
                    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
                };
                let e = [
                    edge(corners[0], corners[1]),
                    edge(corners[1], corners[2]),
                    edge(corners[2], corners[0]),
                ];
                if e.iter().all(|v| *v >= 0.0) || e.iter().all(|v| *v <= 0.0) {
                    pixels[(y * size + x) * 4 + 3] = 255;
                }
            }
        }
    }
    pixels
}

/// Unit icosahedron with 20 outward-facing triangles, or 80 when subdivided.
pub fn sphere(subdivide: bool) -> Vec<[[f32; 3]; 3]> {
    let t = (1.0 + 5.0f32.sqrt()) / 2.0;
    let v = [
        [-1.0, t, 0.0],
        [1.0, t, 0.0],
        [-1.0, -t, 0.0],
        [1.0, -t, 0.0],
        [0.0, -1.0, t],
        [0.0, 1.0, t],
        [0.0, -1.0, -t],
        [0.0, 1.0, -t],
        [t, 0.0, -1.0],
        [t, 0.0, 1.0],
        [-t, 0.0, -1.0],
        [-t, 0.0, 1.0],
    ]
    .map(unit);
    #[rustfmt::skip]
    let faces: [[usize; 3]; 20] = [
        [0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11],
        [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8],
        [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9],
        [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1],
    ];
    if !subdivide {
        return faces.iter().map(|f| [v[f[0]], v[f[1]], v[f[2]]]).collect();
    }
    let mid = |a: [f32; 3], b: [f32; 3]| unit(mix(a, b, 0.5));
    faces
        .iter()
        .flat_map(|f| {
            let (a, b, c) = (v[f[0]], v[f[1]], v[f[2]]);
            let (ab, bc, ca) = (mid(a, b), mid(b, c), mid(c, a));
            [[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]
        })
        .collect()
}

fn trunk(mesh: &mut MeshData, tree: &Tree, foot: f32) {
    let (low, high, top) = (0.24 * tree.scale, 0.14 * tree.scale, 2.4 * tree.scale);
    for side in 0..5 {
        let angle = |k: usize| k as f32 / 5.0 * std::f32::consts::TAU;
        let ring = |k: usize, radius: f32, y: f32| {
            let (sin, cos) = angle(k).sin_cos();
            [tree.x + cos * radius, foot + y, tree.z + sin * radius]
        };
        let (b0, b1) = (ring(side, low, 0.0), ring(side + 1, low, 0.0));
        let (t0, t1) = (ring(side, high, top), ring(side + 1, high, top));
        let (sin, cos) = ((angle(side) + angle(side + 1)) / 2.0).sin_cos();
        let color = lit([0.44, 0.30, 0.19], [cos, 0.0, sin], share(tree.sun), 0.7);
        for corner in [b0, t0, b1, b1, t0, t1] {
            mesh.push(corner, color, [0.0, 0.0]);
        }
    }
}

/// Blob offsets and radii. Higher detail levels use more of them.
const BLOBS: [(f32, f32, f32, f32); 5] = [
    (0.0, 0.0, 0.0, 1.40),
    (0.85, -0.35, 0.30, 1.05),
    (-0.70, -0.20, -0.60, 1.10),
    (-0.45, -0.45, 0.80, 0.90),
    (0.25, 0.70, -0.20, 0.95),
];

/// Trees at detail 0 (one 20-triangle blob), 1 (three blobs) or 2 (five).
/// Canopy normals come from one dome, so the blobs light as one soft volume.
pub fn trees(world: &World, ground: Surface, cx: usize, cz: usize, detail: usize) -> MeshData {
    let ball = sphere(detail > 0);
    let mut mesh = MeshData::default();
    for t in &world.trees[chunk_index(cx, cz)] {
        tree(&mut mesh, &ball, t, ground(t.x, t.z) - 0.1, detail);
    }
    mesh
}

/// One tree standing at `foot`.
pub fn tree(mesh: &mut MeshData, ball: &[[[f32; 3]; 3]], tree: &Tree, foot: f32, detail: usize) {
    let count = [1, 3, 5][detail.min(2)];
    trunk(mesh, tree, foot);
    let s = tree.scale;
    let mut rng = Pcg32::new(u64::from(tree.seed), 5);
    let (sin, cos) = rng.range_f32(0.0, std::f32::consts::TAU).sin_cos();
    let phase = rng.range_f32(0.0, std::f32::consts::TAU);
    let green = rng.range_f32(0.85, 1.15);
    let top = foot + CANOPY_HEIGHT * s;
    let dome = [tree.x, top - 0.7 * s, tree.z];
    let grow = if detail == 0 { 1.25 } else { 1.0 };
    for &(ox, oy, oz, radius) in &BLOBS[..count] {
        let centre = [
            tree.x + (ox * cos - oz * sin) * s,
            top + oy * s,
            tree.z + (ox * sin + oz * cos) * s,
        ];
        for triangle in ball {
            for v in triangle {
                // A function of the direction, so shared corners stay joined.
                let lumpy = 1.0 + 0.16 * (v[0] * 7.1).sin() * (v[1] * 5.3 + v[2] * 6.7).sin();
                let r = radius * s * lumpy * grow;
                let p: [f32; 3] = std::array::from_fn(|i| centre[i] + v[i] * r);
                let normal = unit(std::array::from_fn(|i| p[i] - dome[i]));
                let depth = ((p[1] - (top - 1.3 * s)) / (2.4 * s)).clamp(0.0, 1.0);
                let albedo = scaled([0.33, 0.56, 0.17], green * (0.55 + 0.45 * depth));
                let color = lit(albedo, normal, share(tree.sun), 0.9);
                let sway = ((p[1] - foot) / (5.0 * s)).clamp(0.0, 1.0) * 0.4;
                mesh.push(p, color, [sway, phase]);
            }
        }
    }
}

/// An axis-aligned box from `low` to `high`, lit per face.
pub fn cuboid(mesh: &mut MeshData, low: [f32; 3], high: [f32; 3], albedo: [f32; 3]) {
    // Each face: its normal axis, its side, and four corners counter-clockwise.
    let corner = |x: bool, y: bool, z: bool| {
        [
            if x { high[0] } else { low[0] },
            if y { high[1] } else { low[1] },
            if z { high[2] } else { low[2] },
        ]
    };
    let (t, f) = (true, false);
    let faces = [
        (
            [1.0, 0.0, 0.0],
            [(t, f, f), (t, t, f), (t, t, t), (t, f, t)],
        ),
        (
            [-1.0, 0.0, 0.0],
            [(f, f, t), (f, t, t), (f, t, f), (f, f, f)],
        ),
        (
            [0.0, 1.0, 0.0],
            [(f, t, f), (f, t, t), (t, t, t), (t, t, f)],
        ),
        (
            [0.0, -1.0, 0.0],
            [(f, f, f), (t, f, f), (t, f, t), (f, f, t)],
        ),
        (
            [0.0, 0.0, 1.0],
            [(t, f, t), (t, t, t), (f, t, t), (f, f, t)],
        ),
        (
            [0.0, 0.0, -1.0],
            [(f, f, f), (f, t, f), (t, t, f), (t, f, f)],
        ),
    ];
    for (normal, quad) in faces {
        let color = lit(albedo, normal, 1.0, 0.9);
        for i in [0, 1, 2, 0, 2, 3] {
            let (x, y, z) = quad[i];
            mesh.push(corner(x, y, z), color, [0.0, 0.0]);
        }
    }
}

/// A boulder or slab: a jittered icosphere squashed to `radius` by `tall`.
#[derive(Clone, Copy, Debug)]
pub struct Rock {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub radius: f32,
    pub tall: f32,
}

pub fn rock(mesh: &mut MeshData, r: &Rock, sun: f32, sky: f32) {
    let seed = r.x * 1.7 + r.z * 0.9;
    for triangle in sphere(true) {
        for v in triangle {
            let lumpy = 1.0 + 0.22 * (v[0] * 4.3 + seed).sin() * (v[2] * 5.1 + v[1] * 3.7).sin();
            let p = [
                r.x + v[0] * r.radius * lumpy,
                r.y + v[1] * r.tall * lumpy,
                r.z + v[2] * r.radius * lumpy,
            ];
            let normal = unit([v[0] / r.radius, v[1] / r.tall, v[2] / r.radius]);
            let color = lit([0.52, 0.50, 0.47], normal, sun, sky);
            mesh.push(p, color, [0.0, 0.0]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::world::tests::world;

    fn consistent(mesh: &MeshData) {
        let n = mesh.vertices();
        assert_eq!(mesh.colors.len(), n * 4);
        assert_eq!(mesh.wind.len(), n * 2);
        assert!(mesh.uv.is_empty() || mesh.uv.len() == n * 2);
        assert!(mesh.indices.iter().all(|&i| usize::from(i) < n));
    }

    #[test]
    fn terrain_faces_up() {
        let mesh = terrain(world(), 3, 3);
        consistent(&mesh);
        let p = |i: u16| &mesh.positions[usize::from(i) * 3..][..3];
        for t in mesh.indices.chunks(3) {
            let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
            let y = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
            assert!(y > 0.0);
        }
    }

    #[test]
    fn surface_height_matches_the_terrain_vertices() {
        let mesh = terrain(world(), 4, 5);
        for p in mesh.positions.chunks(3) {
            let height = surface_height(world(), p[0], p[2]);
            assert!((height - p[1]).abs() < 1e-4, "{height} {}", p[1]);
        }
    }

    #[test]
    fn neighbouring_chunks_share_their_edge() {
        let (left, right) = (terrain(world(), 2, 2), terrain(world(), 3, 2));
        let side = CHUNK / TERRAIN_STEP + 1;
        for row in 0..side {
            let a = &left.positions[(row * side + side - 1) * 3..][..3];
            let b = &right.positions[row * side * 3..][..3];
            assert_eq!(a, b);
        }
    }

    #[test]
    fn denser_spacing_means_more_grass() {
        let (mut thin, mut thick) = (0, 0);
        for c in 0..8 {
            let ground = |x, z| surface_height(world(), x, z);
            thin += blades(world(), &ground, c, c, 1.5).triangles();
            let dense = blades(world(), &ground, c, c, 0.75);
            consistent(&dense);
            thick += dense.triangles();
        }
        assert!(thick > thin * 2, "{thin} {thick}");
    }

    #[test]
    fn cards_stay_inside_their_texture() {
        let mesh = (0..8)
            .map(|c| cards(world(), &|x, z| surface_height(world(), x, z), c, c, 1.05))
            .find(|m| m.vertices() > 0)
            .expect("meadow somewhere on the diagonal");
        consistent(&mesh);
        assert_eq!(mesh.uv.len(), mesh.vertices() * 2);
        assert!(mesh.uv.iter().all(|v| (0.0..=1.0).contains(v)));
    }

    #[test]
    fn card_texture_is_part_solid_and_clear_in_the_top_corners() {
        let size = 64;
        let pixels = card_texture(size);
        let solid = pixels.chunks(4).filter(|p| p[3] > 0).count();
        assert!(
            solid > size * size / 8 && solid < size * size * 3 / 4,
            "{solid}"
        );
        assert_eq!(pixels[3], 0);
        assert_eq!(pixels[(size - 1) * 4 + 3], 0);
    }

    #[test]
    fn canopy_triangles_face_outwards() {
        for [a, b, c] in sphere(true).into_iter().chain(sphere(false)) {
            let e: [f32; 3] = std::array::from_fn(|i| b[i] - a[i]);
            let f: [f32; 3] = std::array::from_fn(|i| c[i] - a[i]);
            let n = [
                e[1] * f[2] - e[2] * f[1],
                e[2] * f[0] - e[0] * f[2],
                e[0] * f[1] - e[1] * f[0],
            ];
            assert!(n[0] * a[0] + n[1] * a[1] + n[2] * a[2] > 0.0);
        }
    }

    #[test]
    fn detail_adds_tree_triangles() {
        let ground = |x, z| surface_height(world(), x, z);
        let total = |detail| {
            (0..8)
                .map(|c| trees(world(), &ground, c, c, detail).triangles())
                .sum::<usize>()
        };
        assert!(total(0) < total(1) && total(1) < total(2));
    }

    #[test]
    fn box_faces_point_outwards() {
        let mut mesh = MeshData::default();
        cuboid(&mut mesh, [-1.0; 3], [1.0; 3], [0.5; 3]);
        for t in mesh.positions.chunks(9) {
            let e: [f32; 3] = std::array::from_fn(|i| t[3 + i] - t[i]);
            let f: [f32; 3] = std::array::from_fn(|i| t[6 + i] - t[i]);
            let n = [
                e[1] * f[2] - e[2] * f[1],
                e[2] * f[0] - e[0] * f[2],
                e[0] * f[1] - e[1] * f[0],
            ];
            assert!(n[0] * t[0] + n[1] * t[1] + n[2] * t[2] > 0.0);
        }
    }

    #[test]
    fn shade_is_darker_than_sun() {
        let up = [0.0, 1.0, 0.0];
        let sunny = lit([0.5; 3], up, 1.0, 1.0);
        let shaded = lit([0.5; 3], up, 0.0, 1.0);
        assert!(sunny[0] > shaded[0] && sunny[1] > shaded[1]);
    }
}
