// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/input/pointer.rs"
// ============================================================================
use sola_raylib::prelude::*;

use crate::ui::geometry::Point;

/// Where the screen was pressed this frame. Raylib reports a new touch as a
/// left click, so one check covers a mouse and a finger.
pub fn pressed_at(rl: &RaylibHandle) -> Option<Point> {
    if !rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
        return None;
    }
    let at = rl.get_mouse_position();
    Some(Point { x: at.x, y: at.y })
}
