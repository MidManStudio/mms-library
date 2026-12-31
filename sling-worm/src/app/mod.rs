// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/sling-worm.md, section "src/app/mod.rs"
// ============================================================================
//! Window setup, touch/mouse pointer polling, and fixed-step game loop.

use mid_math::Vec2;
use sola_raylib::prelude::*;

use crate::config::{ANDROID_SIZE, DESKTOP_SIZE, FIXED_DT};
use crate::rendering::{self as render, Viewport};
use crate::simulation::{GamePhase, GameSim, PointerInput};

/// Opens the window and runs Sling Worm until closed.
pub fn run() {
    let size = if cfg!(target_os = "android") {
        ANDROID_SIZE
    } else {
        DESKTOP_SIZE
    };
    let (mut rl, thread) = sola_raylib::init()
        .size(size.0, size.1)
        .title("Sling Worm")
        .msaa_4x()
        .build();

    let mut sim = GameSim::new();
    let mut prev_down = false;
    let mut accumulator = 0.0f32;

    while !rl.window_should_close() {
        let dt = rl.get_frame_time().clamp(0.0, 0.08);
        let screen_w = rl.get_screen_width() as f32;
        let screen_h = rl.get_screen_height() as f32;
        let vp = Viewport::fit(screen_w, screen_h);

        let touches = rl.get_touch_point_count();
        let down = touches > 0 || rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT);
        let raw_pos = if touches > 0 {
            rl.get_touch_position(0)
        } else {
            rl.get_mouse_position()
        };
        let (wx, wy) = vp.to_world(raw_pos.x, raw_pos.y);
        let ptr = PointerInput {
            down,
            pressed: down && !prev_down,
            released: !down && prev_down,
            pos: Vec2::new(wx, wy),
        };
        prev_down = down;

        if ptr.pressed {
            match sim.phase {
                GamePhase::Title => {
                    if wy >= 660.0 && wy <= 734.0 && wx >= 150.0 && wx <= 390.0 {
                        sim.start_run();
                    } else if wy >= 756.0 && wy <= 804.0 && wx >= 150.0 && wx <= 390.0 {
                        sim.cycle_palette();
                    }
                }
                GamePhase::GameOver => {
                    if wy >= 492.0 && wy <= 558.0 && wx >= 150.0 && wx <= 390.0 {
                        sim.start_run();
                    }
                }
                GamePhase::Playing => {}
            }
        }

        accumulator += dt;
        let mut sub_ptr = ptr;
        while accumulator >= FIXED_DT {
            sim.step(FIXED_DT, sub_ptr);
            sub_ptr.pressed = false;
            sub_ptr.released = false;
            accumulator -= FIXED_DT;
        }

        let mut d = rl.begin_drawing(&thread);
        render::draw(&mut d, vp, &sim);
    }
}
