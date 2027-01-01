// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/shared/water.rs"
// ============================================================================
//! A flat sheet over every piece of ground below the water level, and the one
//! noise texture that draws it.

use mid_math::ran_gen::Pcg32;

use crate::shared::config::{CHUNK, SEED};
use crate::shared::meshing::{MeshData, Rock, Surface};

/// Cells along one edge of the noise texture.
const CELLS: usize = 6;
/// Water vertex spacing in metres. Fine enough for foam rings round rocks.
const STEP: usize = 1;

/// RGBA pixels that tile both ways: red is the distance to the nearest cell
/// point, green is bright on cell borders, blue is a value per cell.
pub fn noise_texture(size: usize) -> Vec<u8> {
    let mut rng = Pcg32::new(SEED, 31);
    let points: Vec<(f32, f32, u8)> = (0..CELLS * CELLS)
        .map(|_| {
            let (x, z) = (rng.range_f32(0.1, 0.9), rng.range_f32(0.1, 0.9));
            (x, z, (rng.next_u32() >> 24) as u8)
        })
        .collect();
    let mut pixels = Vec::with_capacity(size * size * 4);
    for y in 0..size {
        for x in 0..size {
            let scale = CELLS as f32 / size as f32;
            let (px, py) = (x as f32 * scale, y as f32 * scale);
            let (mut near, mut next, mut value) = (9.0f32, 9.0f32, 0u8);
            for j in -1..=1 {
                for i in -1..=1 {
                    let (cx, cy) = (px.floor() as i32 + i, py.floor() as i32 + j);
                    let wrap = |v: i32| v.rem_euclid(CELLS as i32) as usize;
                    let (ox, oy, id) = points[wrap(cy) * CELLS + wrap(cx)];
                    let d = (cx as f32 + ox - px).hypot(cy as f32 + oy - py);
                    if d < near {
                        (next, near, value) = (near, d, id);
                    } else if d < next {
                        next = d;
                    }
                }
            }
            let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
            pixels.extend_from_slice(&[byte(near), byte(1.0 - (next - near) * 3.0), value, 255]);
        }
    }
    pixels
}

/// Depth and flow at a point: shore and rocks count as shallow, and the flow
/// turns along banks and parts round rocks.
fn sample(ground: Surface, rocks: &[Rock], level: f32, x: f32, z: f32) -> [u8; 4] {
    let mut bed = ground(x, z);
    let mut flow = (0.93f32, 0.37f32);
    let slope = (
        ground(x + 1.0, z) - ground(x - 1.0, z),
        ground(x, z + 1.0) - ground(x, z - 1.0),
    );
    let steep = slope.0.hypot(slope.1);
    if steep > 1e-3 {
        let n = (slope.0 / steep, slope.1 / steep);
        let into = (flow.0 * n.0 + flow.1 * n.1).max(0.0);
        let shallow = (1.0 - (level - bed) / 1.5).clamp(0.0, 1.0);
        flow = (flow.0 - n.0 * into * shallow, flow.1 - n.1 * into * shallow);
    }
    for r in rocks {
        let (dx, dz) = (x - r.x, z - r.z);
        let distance = dx.hypot(dz).max(0.01);
        if distance < r.radius * 3.0 && r.y + r.tall > level {
            let k = 1.0 - distance / (r.radius * 3.0);
            flow = (flow.0 + dx / distance * k, flow.1 + dz / distance * k);
            bed = bed.max(level - (distance - r.radius).max(0.0) * 0.7);
        }
    }
    let length = flow.0.hypot(flow.1).max(1.0);
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0) as u8;
    [
        byte((level - bed) / 2.0),
        byte(flow.0 / length * 0.5 + 0.5),
        byte(flow.1 / length * 0.5 + 0.5),
        255,
    ]
}

/// The water of one chunk. Empty when all of its ground is dry.
pub fn sheet(ground: Surface, rocks: &[Rock], level: f32, cx: usize, cz: usize) -> MeshData {
    let mut mesh = MeshData::default();
    let origin = ((cx * CHUNK) as f32, (cz * CHUNK) as f32);
    for j in (0..CHUNK).step_by(STEP) {
        for i in (0..CHUNK).step_by(STEP) {
            let at = |di: usize, dj: usize| {
                (
                    origin.0 + (i + di * STEP) as f32,
                    origin.1 + (j + dj * STEP) as f32,
                )
            };
            let corners = [at(0, 0), at(0, 1), at(1, 0), at(1, 1)];
            if corners.iter().all(|&(x, z)| ground(x, z) > level + 0.1) {
                continue;
            }
            // Same winding as the terrain: counter-clockwise seen from above.
            for k in [0, 1, 2, 2, 1, 3] {
                let (x, z) = corners[k];
                mesh.push(
                    [x, level, z],
                    sample(ground, rocks, level, x, z),
                    [0.0, 0.0],
                );
                // Local coordinates keep texture precision; eight repeats tile.
                mesh.uv
                    .extend_from_slice(&[(x - origin.0) / 8.0, (z - origin.1) / 8.0]);
            }
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn water_only_where_the_ground_is_low() {
        let low = |_: f32, _: f32| -3.0;
        let high = |_: f32, _: f32| 2.0;
        let full = sheet(&low, &[], 0.0, 1, 1);
        assert_eq!(full.triangles(), CHUNK * CHUNK * 2);
        assert_eq!(full.uv.len(), full.vertices() * 2);
        assert_eq!(sheet(&high, &[], 0.0, 1, 1).vertices(), 0);
    }

    #[test]
    fn rocks_make_the_water_around_them_shallow() {
        let bed = |_: f32, _: f32| -2.0;
        let rocks = [Rock {
            x: 10.0,
            y: 0.0,
            z: 10.0,
            radius: 1.0,
            tall: 0.5,
        }];
        let near = sample(&bed, &rocks, 0.0, 10.5, 10.0)[0];
        let far = sample(&bed, &rocks, 0.0, 20.0, 10.0)[0];
        assert!(near < 40 && far == 255, "{near} {far}");
    }

    #[test]
    fn noise_tiles_across_its_edges() {
        let size = 64;
        let pixels = noise_texture(size);
        let red = |x: usize, y: usize| i32::from(pixels[(y * size + x) * 4]);
        let seam: i32 = (0..size)
            .map(|y| (red(0, y) - red(size - 1, y)).abs())
            .sum();
        assert!(seam / (size as i32) < 40, "{seam}");
    }
}
