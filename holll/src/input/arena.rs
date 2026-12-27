// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/input/arena.rs"
// ============================================================================

//! Keyboard, mouse, and persistent multi-touch input adapter for the 3D
//! arena duel and overlays.
//!
//! Touch IDs are tracked across frames so sliding a thumb past the outer edge
//! of the joystick keeps moving smoothly, and desktop mouse events are gated
//! off whenever real touches are active so Android touch-to-mouse emulation
//! never hijacks firing.

use sola_raylib::prelude::*;

use crate::simulation::arena::duel::DuelInput;
use crate::ui::arena::ArenaHudLayout;
use crate::ui::geometry::{Point, Size};

const MOUSE_SENSITIVITY: f32 = 0.0028;
const TOUCH_LOOK_SENSITIVITY: f32 = 0.0052;
const JOYSTICK_DEADZONE: f32 = 0.08;

/// Persistent multi-touch tracking and live joystick knob state.
#[derive(Clone, Copy, Debug, Default)]
pub struct TouchLookState {
    move_touch_id: Option<i32>,
    look_touch_id: Option<i32>,
    last_look: Option<Point>,
    seen_touch_ids: [i32; 8],
    seen_touch_len: usize,
    pub move_knob: (f32, f32),
    pub move_active: bool,
}

impl TouchLookState {
    pub fn reset(&mut self) {
        self.move_touch_id = None;
        self.look_touch_id = None;
        self.last_look = None;
        self.seen_touch_len = 0;
        self.move_knob = (0.0, 0.0);
        self.move_active = false;
    }

    fn is_seen(&self, id: i32) -> bool {
        self.seen_touch_ids[..self.seen_touch_len].contains(&id)
    }
}

/// One frame of input targeting either active duel play or an overlay press.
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
    touch_state: &mut TouchLookState,
) -> ArenaFrameInput {
    let mut frame = ArenaFrameInput::default();
    let touch_count = rl.get_touch_point_count();

    let mut current_ids = [0i32; 8];
    let mut current_len = 0usize;
    let mut first_new_touch: Option<Point> = None;

    for i in 0..touch_count {
        let id = rl.get_touch_point_id(i);
        let pos = rl.get_touch_position(i);
        let at = Point { x: pos.x, y: pos.y };
        if current_len < current_ids.len() {
            current_ids[current_len] = id;
            current_len += 1;
        }
        if !touch_state.is_seen(id) && first_new_touch.is_none() {
            first_new_touch = Some(at);
        }
    }

    touch_state.move_knob = (0.0, 0.0);
    touch_state.move_active = false;

    if !playing {
        touch_state.move_touch_id = None;
        touch_state.look_touch_id = None;
        touch_state.last_look = None;
        if let Some(at) = first_new_touch {
            frame.ui_press = Some(at);
        } else if touch_count == 0 && rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
            let pos = rl.get_mouse_position();
            frame.ui_press = Some(Point { x: pos.x, y: pos.y });
        }
        touch_state.seen_touch_ids = current_ids;
        touch_state.seen_touch_len = current_len;
        if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) || rl.is_key_pressed(KeyboardKey::KEY_P) {
            frame.toggle_pause = true;
        }
        return frame;
    }

    let hud = ArenaHudLayout::new(screen);

    if rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) || rl.is_key_pressed(KeyboardKey::KEY_P) {
        frame.toggle_pause = true;
    }

    // Keyboard movement (desktop).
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

    // Desktop mouse aiming and casting ONLY when no touch points are active.
    // On Android, Raylib mirrors touch #0 onto MOUSE_BUTTON_LEFT, so reading
    // mouse buttons unconditionally would fire spells whenever you drag the
    // movement joystick.
    if touch_count == 0 {
        let unlocked_left_down =
            !rl.is_cursor_hidden() && rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT);
        let mouse_pos = rl.get_mouse_position();
        let mouse_at = Point {
            x: mouse_pos.x,
            y: mouse_pos.y,
        };
        let on_top_bar = hud.pause_btn.contains(mouse_at) || hud.cancel_btn.contains(mouse_at);
        let on_move_pad = unlocked_left_down && inside_move_grab(&hud, mouse_at);

        if on_move_pad {
            let (sx, sy) = stick_vector(&hud, mouse_at);
            frame.input.strafe = sx;
            frame.input.forward = -sy;
            touch_state.move_knob = (sx, sy);
            touch_state.move_active = true;
        } else if !rl.is_cursor_hidden()
            && rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT)
            && on_top_bar
        {
            frame.ui_press = Some(mouse_at);
        } else {
            frame.input.cast_primary = rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT)
                || rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT);
        }

        frame.input.cast_secondary = rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_RIGHT)
            || rl.is_key_pressed(KeyboardKey::KEY_E)
            || rl.is_key_pressed(KeyboardKey::KEY_Q);

        if rl.is_cursor_hidden() {
            let delta = rl.get_mouse_delta();
            frame.input.yaw_delta -= delta.x * MOUSE_SENSITIVITY;
            frame.input.pitch_delta = -delta.y * MOUSE_SENSITIVITY;
        }
    } else {
        frame.input.cast_secondary =
            rl.is_key_pressed(KeyboardKey::KEY_E) || rl.is_key_pressed(KeyboardKey::KEY_Q);
    }

    // Persistent multi-touch controls for mobile.
    let mut move_found = false;
    let mut look_pos: Option<Point> = None;

    for i in 0..touch_count {
        let id = rl.get_touch_point_id(i);
        let pos = rl.get_touch_position(i);
        let at = Point { x: pos.x, y: pos.y };
        let is_new = !touch_state.is_seen(id);

        if is_new && (hud.pause_btn.contains(at) || hud.cancel_btn.contains(at)) {
            frame.ui_press = Some(at);
            continue;
        }

        // Keep tracking the active joystick thumb even outside the pad edge.
        if touch_state.move_touch_id == Some(id) {
            let (sx, sy) = stick_vector(&hud, at);
            frame.input.strafe = sx;
            frame.input.forward = -sy;
            touch_state.move_knob = (sx, sy);
            touch_state.move_active = true;
            move_found = true;
            continue;
        }

        // Grab joystick on a fresh touch inside a generous radius around the pad.
        if is_new && touch_state.move_touch_id.is_none() && inside_move_grab(&hud, at) {
            touch_state.move_touch_id = Some(id);
            let (sx, sy) = stick_vector(&hud, at);
            frame.input.strafe = sx;
            frame.input.forward = -sy;
            touch_state.move_knob = (sx, sy);
            touch_state.move_active = true;
            move_found = true;
            continue;
        }

        if hud.primary_btn.contains(at) {
            frame.input.cast_primary = true;
            continue;
        }
        if hud.secondary_btn.contains(at) {
            frame.input.cast_secondary = true;
            continue;
        }
        if hud.jump_btn.contains(at) {
            frame.input.jump = true;
            continue;
        }
        if hud.slide_btn.contains(at) {
            frame.input.slide = true;
            continue;
        }

        if touch_state.look_touch_id == Some(id) {
            look_pos = Some(at);
            continue;
        }
        if touch_state.look_touch_id.is_none()
            && hud.look_zone.contains(at)
            && !hud.is_on_touch_button(at)
        {
            touch_state.look_touch_id = Some(id);
            touch_state.last_look = Some(at);
            look_pos = Some(at);
        }
    }

    if !move_found {
        touch_state.move_touch_id = None;
    }

    if let Some(curr) = look_pos {
        if let Some(prev) = touch_state.last_look {
            let dx = curr.x - prev.x;
            let dy = curr.y - prev.y;
            if dx.hypot(dy) < 160.0 {
                frame.input.yaw_delta -= dx * TOUCH_LOOK_SENSITIVITY;
                frame.input.pitch_delta = -dy * TOUCH_LOOK_SENSITIVITY;
            }
        }
        touch_state.last_look = Some(curr);
    } else {
        touch_state.look_touch_id = None;
        touch_state.last_look = None;
    }

    touch_state.seen_touch_ids = current_ids;
    touch_state.seen_touch_len = current_len;
    frame
}

fn inside_move_grab(hud: &ArenaHudLayout, at: Point) -> bool {
    let center = hud.move_pad_center();
    let grab_radius = hud.move_pad_radius() * 1.28;
    let dx = at.x - center.x;
    let dy = at.y - center.y;
    dx.hypot(dy) <= grab_radius
}

fn stick_vector(hud: &ArenaHudLayout, at: Point) -> (f32, f32) {
    let center = hud.move_pad_center();
    let radius = hud.move_pad_radius().max(1.0);
    let mut dx = (at.x - center.x) / radius;
    let mut dy = (at.y - center.y) / radius;
    let mag = dx.hypot(dy);
    if mag < JOYSTICK_DEADZONE {
        return (0.0, 0.0);
    }
    if mag > 1.0 {
        dx /= mag;
        dy /= mag;
    }
    (dx, dy)
}
