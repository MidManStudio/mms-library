// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/rendering/arena/world.rs"
// ============================================================================

//! Platforms, far scenery, the ice ring, spell ice and water.

use mid_math::f32::Vec3;
use sola_raylib::prelude::*;

use super::gpu::{self, ArenaGfx};
use super::{sun_direction, v3};
use crate::simulation::arena::{ArenaDuel, Block, BlockKind};

/// Stone color; the alpha picks a material in the world shader.
fn stone(block: &Block) -> Color {
    match block.kind {
        BlockKind::Grid => Color::new(104, 92, 132, 204),
        BlockKind::Platform => Color::new(116, 102, 142, 255),
        BlockKind::Wall => Color::new(92, 80, 124, 255),
        BlockKind::Ledge => Color::new(168, 122, 82, 255),
        BlockKind::Cover => match block.cover_stage() {
            0 => Color::new(146, 114, 80, 255),
            1 => Color::new(118, 90, 64, 255),
            _ => Color::new(96, 68, 50, 255),
        },
        BlockKind::GlassPlatform => Color::new(150, 222, 255, 96),
    }
}

fn size_of(block: &Block) -> Vec3 {
    block.bounds.max - block.bounds.min
}

pub(super) fn draw_solid<D: RaylibDraw3D + RaylibShaderModeExt>(
    d3: &mut D,
    gfx: &mut ArenaGfx,
    duel: &ArenaDuel,
    eye: Vec3,
    clock: f32,
) {
    let solid = || {
        duel.arena
            .blocks
            .iter()
            .filter(|b| b.is_solid() && b.kind != BlockKind::GlassPlatform)
    };
    let cubes = |d: &mut dyn FnMut(Vec3, Vec3, Color)| {
        for slab in &duel.arena.scenery {
            d(slab.center, slab.size, Color::new(64, 52, 90, 255));
        }
        for block in solid() {
            d(block.bounds.center(), size_of(block), stone(block));
        }
    };
    if let Some(world) = gfx.world.as_mut() {
        world.set("eye", v3(eye));
        world.set("sunDir", v3(sun_direction()));
        world.set("time", clock);
        let mut mode = d3.begin_shader_mode(&mut world.shader);
        cubes(&mut |at, size, color| mode.draw_cube_v(v3(at), v3(size), color));
    } else {
        cubes(&mut |at, size, color| d3.draw_cube_v(v3(at), v3(size), color.alpha(1.0)));
    }

    for ring in &duel.arena.rings {
        let at = gpu::matrix(Vec3::X, Vec3::Y, Vec3::Z, ring.center);
        gpu::draw_mesh(d3, &gfx.ring, &gfx.stone_material, at);
    }
    for patch in &duel.arena.patches {
        // Grows out quickly from the caster's feet.
        let age = 1.0 - patch.ttl / crate::simulation::arena::ICE_PATCH_TIME;
        let r = patch.radius * (age * 14.0).min(1.0);
        let at = patch.center + Vec3::new(0.0, 0.03, 0.0);
        let shape = gpu::matrix(Vec3::X * r, Vec3::Y, Vec3::Z * r, at);
        gpu::draw_mesh(d3, &gfx.disc, &gfx.stone_material, shape);
    }

    // Warm edges, like the pen lines of the sketch.
    for block in solid() {
        if block.bounds.center().distance(eye) > 80.0 {
            continue;
        }
        let edge = if block.kind == BlockKind::Grid {
            Color::new(240, 190, 100, 255)
        } else {
            Color::new(196, 144, 104, 255)
        };
        let size = size_of(block) + Vec3::new(0.02, 0.02, 0.02);
        d3.draw_cube_wires_v(v3(block.bounds.center()), v3(size), edge);
        if block.cover_stage() > 0 {
            cracks(d3, block);
        }
    }
}

/// Dark fractures across the faces of damaged cover.
fn cracks(d3: &mut impl RaylibDraw3D, block: &Block) {
    let (min, max) = (block.bounds.min, block.bounds.max);
    let dark = Color::new(24, 14, 12, 255);
    let span = max - min;
    let marks = usize::from(block.cover_stage()) * 2;
    for i in 0..marks {
        let t = (i as f32 + 0.5) / marks as f32;
        for z in [min.z - 0.015, max.z + 0.015] {
            let a = Vec3::new(min.x + span.x * t, max.y, z);
            let b = Vec3::new(min.x + span.x * (1.0 - t * 0.6), min.y + span.y * 0.35, z);
            d3.draw_line_3D(v3(a), v3(b), dark);
        }
    }
}

/// See-through things, drawn after everything solid.
pub(super) fn draw_clear(
    d3: &mut impl RaylibDraw3D,
    gfx: &mut ArenaGfx,
    duel: &ArenaDuel,
    eye: Vec3,
    clock: f32,
) {
    for block in &duel.arena.blocks {
        if block.is_solid() && block.kind == BlockKind::GlassPlatform {
            let (at, size) = (block.bounds.center(), size_of(block));
            d3.draw_cube_v(v3(at), v3(size), stone(block));
            d3.draw_cube_wires_v(v3(at), v3(size), Color::new(230, 250, 255, 255));
        }
    }
    let Some(water) = gfx.water.as_mut() else {
        for orb in &duel.arena.orbs {
            d3.draw_sphere(v3(orb.center), orb.radius, Color::new(56, 178, 255, 80));
        }
        return;
    };
    water.set("eye", v3(eye));
    water.set("time", clock);
    for orb in &duel.arena.orbs {
        // Swells in, and shrinks away in its last half second.
        let r = orb.radius * (orb.ttl / 0.5).clamp(0.0, 1.0);
        let shape = gpu::matrix(Vec3::X * r, Vec3::Y * r, Vec3::Z * r, orb.center);
        gpu::draw_mesh(d3, &gfx.sphere, &gfx.water_material, shape);
    }
}
