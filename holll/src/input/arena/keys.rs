// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/input/arena/keys.rs"
// ============================================================================

//! Desktop controls: WASD, mouse look, Space jump, C slide, Shift dash,
//! left button Spell 1, right button or E Spell 2.

use sola_raylib::prelude::*;

use super::ArenaFrameInput;
use crate::ui::arena::ArenaHudLayout;
use crate::ui::geometry::Point;

const MOUSE_SENSITIVITY: f32 = 0.0028;

pub(super) fn read(
    rl: &RaylibHandle,
    hud: &ArenaHudLayout,
    no_touch: bool,
    frame: &mut ArenaFrameInput,
) {
    let axis = |plus: &[KeyboardKey], minus: &[KeyboardKey]| {
        let held = |keys: &[KeyboardKey]| keys.iter().any(|k| rl.is_key_down(*k));
        f32::from(u8::from(held(plus))) - f32::from(u8::from(held(minus)))
    };
    use KeyboardKey as K;
    let input = &mut frame.input;
    input.forward = axis(&[K::KEY_W, K::KEY_UP], &[K::KEY_S, K::KEY_DOWN]);
    input.strafe = axis(&[K::KEY_D, K::KEY_RIGHT], &[K::KEY_A, K::KEY_LEFT]);
    input.jump = rl.is_key_pressed(K::KEY_SPACE);
    input.slide = rl.is_key_down(K::KEY_C) || rl.is_key_down(K::KEY_LEFT_CONTROL);
    input.dash = rl.is_key_pressed(K::KEY_LEFT_SHIFT);
    input.cast_secondary = rl.is_key_pressed(K::KEY_E) || rl.is_key_pressed(K::KEY_Q);
    if !no_touch {
        return;
    }
    let mouse = rl.get_mouse_position();
    let at = Point {
        x: mouse.x,
        y: mouse.y,
    };
    let clicked = rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);
    if !rl.is_cursor_hidden() && clicked && hud.on_top_bar(at) {
        frame.ui_press = Some(at);
        return;
    }
    input.cast_primary = rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT);
    input.cast_secondary |= rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_RIGHT);
    if rl.is_cursor_hidden() {
        let delta = rl.get_mouse_delta();
        input.yaw_delta = -delta.x * MOUSE_SENSITIVITY;
        input.pitch_delta = -delta.y * MOUSE_SENSITIVITY;
    }
}
