// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/input/arena.rs"
// ============================================================================

//! Touch, mouse and keyboard into one frame of duel input.

mod keys;
mod touch;

use sola_raylib::prelude::*;

use crate::simulation::arena::DuelInput;
use crate::ui::arena::ArenaHudLayout;
use crate::ui::geometry::{Point, Size};

pub use touch::TouchState;

#[derive(Clone, Copy, Debug, Default)]
pub struct ArenaFrameInput {
    pub input: DuelInput,
    pub toggle_pause: bool,
    pub ui_press: Option<Point>,
}

pub fn read_arena_input(
    rl: &RaylibHandle,
    screen: Size,
    playing: bool,
    touches: &mut TouchState,
) -> ArenaFrameInput {
    let mut frame = ArenaFrameInput {
        toggle_pause: rl.is_key_pressed(KeyboardKey::KEY_ESCAPE)
            || rl.is_key_pressed(KeyboardKey::KEY_P),
        ..Default::default()
    };
    let points: Vec<(i32, Point)> = (0..rl.get_touch_point_count())
        .map(|i| {
            let at = rl.get_touch_position(i);
            (rl.get_touch_point_id(i), Point { x: at.x, y: at.y })
        })
        .collect();

    if !playing {
        // Menus take a single fresh press.
        frame.ui_press = touches.fresh(&points).or_else(|| {
            let mouse =
                points.is_empty() && rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);
            mouse.then(|| {
                let at = rl.get_mouse_position();
                Point { x: at.x, y: at.y }
            })
        });
        return frame;
    }

    let hud = ArenaHudLayout::new(screen);
    keys::read(rl, &hud, points.is_empty(), &mut frame);
    touches.read(&hud, &points, &mut frame);
    frame
}
