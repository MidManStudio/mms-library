// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/rendering/arena/viewmodel.rs"
// ============================================================================

//! The first-person hands, drawn last with a cleared depth buffer so they never
//! sink into walls.

use mid_math::f32::Vec3;
use sola_raylib::prelude::*;

use super::gpu::{self, ArenaGfx};
use super::overlays::rgb;
use super::{sun_direction, v3};
use crate::app::arena::ArenaState;

pub(super) fn draw(d3: &mut impl RaylibDraw3D, gfx: &mut ArenaGfx, state: &ArenaState) {
    let hands = &state.hands;
    let duel = &state.duel;
    gpu::clear_depth(d3);
    gfx.arms.update(hands.positions(), hands.normals());
    if let Some(lit) = gfx.hands.as_mut() {
        lit.set("eye", v3(state.view.eye));
        lit.set("sunDir", v3(sun_direction()));
        // The magma flickers out over its last second.
        let magma = duel.magma_timer.min(1.0);
        lit.set("magma", magma);
        lit.set("time", state.clock);
    }
    gpu::draw_mesh(
        d3,
        &gfx.arms,
        &gfx.arms_material,
        gpu::rigid(hands.to_world()),
    );

    let flash = hands.flash();
    if flash > 0.0 {
        let color = rgb(duel.primary.spec().color, 255);
        let tip = v3(hands.fingertip());
        d3.draw_sphere(tip, 0.012 + 0.02 * flash, Color::new(255, 246, 220, 255));
        d3.draw_sphere(tip, 0.03 + 0.03 * flash, color.alpha(0.45 * flash));
    }
    if duel.magma_timer > 0.0 {
        // Embers lifting off both fists.
        for left in [true, false] {
            let palm = hands.palm(left);
            for i in 0..5u8 {
                let phase = (state.clock * 1.6 + f32::from(i) * 0.21).fract();
                let drift = (f32::from(i) * 2.4 + state.clock).sin() * 0.03;
                let at = palm + Vec3::new(drift, phase * 0.14, drift * 0.5);
                d3.draw_sphere(v3(at), 0.006 * (1.0 - phase), Color::new(255, 150, 40, 255));
            }
        }
    }
}
