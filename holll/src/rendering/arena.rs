// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/rendering/arena.rs"
// ============================================================================

//! Draws the arena duel: sky, world, actors, effects and hands in 3D, then the
//! HUD and whichever screen the duel is on.

mod actors;
mod controls;
mod effects;
mod gpu;
mod hud;
mod overlays;
mod shaders;
mod sky;
mod viewmodel;
mod world;

use mid_math::f32::Vec3;
use sola_raylib::prelude::*;

use crate::app::arena::{ArenaPhase, ArenaState};
use crate::input::arena::TouchState;
use crate::ui::geometry::Size;

pub use gpu::ArenaGfx;

/// Toward the black sun: ahead, past the enemy side, and well up.
fn sun_direction() -> Vec3 {
    Vec3::new(0.0, 0.3, 0.954).normalize_or_zero()
}

fn v3(v: Vec3) -> Vector3 {
    Vector3::new(v.x, v.y, v.z)
}

/// Sky, world and hands. `size` is in drawing units, `pixels` in framebuffer ones.
fn scene<D: RaylibDraw + RaylibMode3DExt + RaylibShaderModeExt>(
    d: &mut D,
    gfx: &mut ArenaGfx,
    state: &ArenaState,
    size: Size,
    pixels: Vector2,
) {
    d.clear_background(Color::new(12, 7, 20, 255));
    let view = state.view;
    sky::draw(d, gfx, size, pixels, &view, state.clock);
    let mut d3 = d.begin_mode3D(camera(state));
    let duel = &state.duel;
    world::draw_solid(&mut d3, gfx, duel, view.eye, state.clock);
    actors::draw(&mut d3, duel, state.clock);
    effects::draw(&mut d3, duel, &state.hands, state.clock);
    world::draw_clear(&mut d3, gfx, duel, view.eye, state.clock);
    if state.phase != ArenaPhase::Draft {
        viewmodel::draw(&mut d3, gfx, state);
    }
}

fn camera(state: &ArenaState) -> Camera3D {
    let view = state.view;
    Camera3D::perspective(
        v3(view.eye),
        v3(view.eye + view.forward()),
        v3(view.up()),
        view.fovy,
    )
}

/// Draws the scene offscreen on tall screens. Call before `begin_drawing`.
pub fn render_offscreen(
    rl: &mut RaylibHandle,
    thread: &RaylibThread,
    state: &ArenaState,
    gfx: &mut ArenaGfx,
) {
    gfx.prepare(rl, thread);
    let Some(mut target) = gfx.scene.take() else {
        return;
    };
    let size = Size {
        width: target.texture.width as f32,
        height: target.texture.height as f32,
    };
    {
        let mut d = rl.begin_texture_mode(thread, &mut target);
        scene(
            &mut d,
            gfx,
            state,
            size,
            Vector2::new(size.width, size.height),
        );
    }
    gfx.scene = Some(target);
}

pub fn draw(
    d: &mut RaylibDrawHandle<'_>,
    screen: Size,
    state: &ArenaState,
    gfx: &mut ArenaGfx,
    touch: &TouchState,
) {
    let camera = camera(state);
    if let Some(target) = &gfx.scene {
        gpu::blit(d, target, screen);
    } else {
        // Framebuffer pixels differ from screen units on high density displays.
        let pixels = Vector2::new(d.get_render_width() as f32, d.get_render_height() as f32);
        scene(d, gfx, state, screen, pixels);
    }
    if state.phase != ArenaPhase::Draft {
        hud::draw(d, screen, state, camera);
    }
    match state.phase {
        ArenaPhase::Draft => overlays::draw_draft_overlay(d, screen, state),
        ArenaPhase::Playing => controls::draw(d, screen, &state.duel, touch),
        ArenaPhase::Paused => overlays::draw_pause_overlay(d, screen),
        ArenaPhase::Result => overlays::draw_result_overlay(d, screen, state),
    }
}
