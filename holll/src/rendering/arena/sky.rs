// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/rendering/arena/sky.rs"
// ============================================================================

//! The sky behind everything: one full screen pass of the sun shader.

use mid_math::f32::Vec3;
use sola_raylib::prelude::*;

use super::gpu::ArenaGfx;
use super::{sun_direction, v3};
use crate::anim::ViewPose;
use crate::ui::geometry::Size;

pub(super) fn draw<D: RaylibDraw + RaylibShaderModeExt>(
    d: &mut D,
    gfx: &mut ArenaGfx,
    screen: Size,
    pixels: Vector2,
    view: &ViewPose,
    clock: f32,
) {
    let Some(sky) = gfx.sky.as_mut() else {
        return;
    };
    let tan = (view.fovy.to_radians() * 0.5).tan();
    let aspect = screen.width / screen.height.max(1.0);
    sky.set("resolution", pixels);
    sky.set("camForward", v3(view.forward()));
    // Screen right is -x of the view rotation.
    sky.set("camRight", v3(view.rotation().rotate(-Vec3::X)));
    sky.set("camUp", v3(view.up()));
    sky.set("halfExtent", Vector2::new(tan * aspect, tan));
    sky.set("sunDir", v3(sun_direction()));
    sky.set("time", clock);
    let mut mode = d.begin_shader_mode(&mut sky.shader);
    mode.draw_rectangle(
        0,
        0,
        screen.width as i32,
        screen.height as i32,
        Color::WHITE,
    );
}
