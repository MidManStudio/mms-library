// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/input/arena.rs"
// ============================================================================

//! Reads desktop keyboard/mouse and multi-touch controls for the 3D arena.

use sola_raylib::prelude::*;

use crate::simulation::arena::duel::DuelInput;
use crate::ui::arena::ArenaHudLayout;
use crate::ui::geometry::{Point, Size};

const MOUSE_SENSITIVITY: f32 = 0.0028;
const TOUCH_LOOK_SENSITIVITY: f32 = 0.0065;

/// Remembers the previous touch drag position inside the right-hand look zone.
#[derive(Clone, Copy, Debug, Default)]
pub struct TouchLookState {
    last_look: Option<Point>,
    last_touch_count: u32,
}

impl TouchLookState {
    pub fn reset(&mut self) {
        self.last_look = None;
        self.last_touch_count = 0;
    }
}

/// One frame of arena controls plus any UI click/tap or shortcut toggles.
#[derive(Clone, Copy, Debug, Default)]
pub struct ArenaFrameInput {
    pub input: DuelInput,
    pub ui_press: Option<Point>,
    pub toggle_spellbook: bool,
    pub toggle_pause: bool,
    pub reset: bool,
}

pub fn read_arena_input(
    rl: &RaylibHandle,
    screen: Size,
    playing: bool,
    look_state: &mut TouchLookState,
) -> ArenaFrameInput {
    let mut frame = ArenaFrameInput {
        toggle_spellbook: rl.is_key_pressed(KeyboardKey::KEY_B),
        toggle_pause: rl.is_key_pressed(KeyboardKey::KEY_P)
            || rl.is_key_pressed(KeyboardKey::KEY_TAB),
        reset: playing && rl.is_key_pressed(KeyboardKey::KEY_R),
        ..ArenaFrameInput::default()
    };

    let touch_count = rl.get_touch_point_count();
    let new_touch = touch_count > look_state.last_touch_count;
    look_state.last_touch_count = touch_count;

    if !playing {
        look_state.last_look = None;
        if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
            let at = rl.get_mouse_position();
            frame.ui_press = Some(Point { x: at.x, y: at.y });
        }
        return frame;
    }

    let hud = ArenaHudLayout::new(screen);

    // Desktop keyboard movement and casts.
    if rl.is_key_down(KeyboardKey::KEY_W) || rl.is_key_down(KeyboardKey::KEY_UP) {
        frame.input.forward += 1.0;
    }
    if rl.is_key_down(KeyboardKey::KEY_S) || rl.is_key_down(KeyboardKey::KEY_DOWN) {
        frame.input.forward -= 1.0;
    }
    if rl.is_key_down(KeyboardKey::KEY_D) || rl.is_key_down(KeyboardKey::KEY_RIGHT) {
        frame.input.strafe += 1.0;
    }
    if rl.is_key_down(KeyboardKey::KEY_A) || rl.is_key_down(KeyboardKey::KEY_LEFT) {
        frame.input.strafe -= 1.0;
    }
    frame.input.jump = rl.is_key_pressed(KeyboardKey::KEY_SPACE);
    frame.input.slide = rl.is_key_down(KeyboardKey::KEY_LEFT_SHIFT)
        || rl.is_key_down(KeyboardKey::KEY_C)
        || rl.is_key_down(KeyboardKey::KEY_LEFT_CONTROL);
    frame.input.cast_primary = rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT)
        || rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT);
    frame.input.cast_secondary = rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_RIGHT)
        || rl.is_key_pressed(KeyboardKey::KEY_E)
        || rl.is_key_pressed(KeyboardKey::KEY_Q);

    // Desktop mouse look when pointer is locked.
    if touch_count == 0 && rl.is_cursor_hidden() {
        let delta = rl.get_mouse_delta();
        frame.input.yaw_delta -= delta.x * MOUSE_SENSITIVITY;
        frame.input.pitch_delta = -delta.y * MOUSE_SENSITIVITY;
    }

    // Multi-touch controls for mobile.
    let mut active_look: Option<Point> = None;
    for i in 0..touch_count {
        let pos = rl.get_touch_position(i);
        let at = Point { x: pos.x, y: pos.y };

        if hud.move_pad.contains(at) {
            let center = hud.move_pad_center();
            let radius = hud.move_pad_radius().max(1.0);
            frame.input.strafe = ((at.x - center.x) / radius).clamp(-1.0, 1.0);
            frame.input.forward = ((center.y - at.y) / radius).clamp(-1.0, 1.0);
        } else if hud.primary_btn.contains(at) {
            frame.input.cast_primary = true;
        } else if hud.secondary_btn.contains(at) {
            frame.input.cast_secondary = true;
        } else if hud.jump_btn.contains(at) {
            frame.input.jump = true;
        } else if hud.slide_btn.contains(at) {
            frame.input.slide = true;
        } else if new_touch
            && (hud.spells_btn.contains(at)
                || hud.reset_btn.contains(at)
                || hud.pause_btn.contains(at)
                || hud.menu_btn.contains(at))
        {
            frame.ui_press = Some(at);
        } else if hud.look_zone.contains(at) && !hud.is_on_touch_button(at) {
            active_look = Some(at);
        }
    }

    if let (Some(prev), Some(curr)) = (look_state.last_look, active_look) {
        let dx = curr.x - prev.x;
        let dy = curr.y - prev.y;
        if dx.hypot(dy) < 120.0 {
            frame.input.yaw_delta -= dx * TOUCH_LOOK_SENSITIVITY;
            frame.input.pitch_delta = -dy * TOUCH_LOOK_SENSITIVITY;
        }
    }
    look_state.last_look = active_look;

    // On desktop with an unlocked cursor, allow clicking top-bar HUD buttons.
    if touch_count == 0
        && !rl.is_cursor_hidden()
        && rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT)
    {
        let pos = rl.get_mouse_position();
        let at = Point { x: pos.x, y: pos.y };
        if hud.spells_btn.contains(at)
            || hud.reset_btn.contains(at)
            || hud.pause_btn.contains(at)
            || hud.menu_btn.contains(at)
        {
            frame.ui_press = Some(at);
            frame.input.cast_primary = false;
        }
    }

    frame
}
