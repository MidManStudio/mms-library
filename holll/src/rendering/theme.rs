// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/rendering/theme.rs"
// ============================================================================
use sola_raylib::prelude::Color;

use crate::simulation::board::Player;

pub const BACKGROUND: Color = Color::new(18, 20, 30, 255);
pub const BOARD: Color = Color::new(246, 247, 252, 255);
pub const GRID: Color = Color::new(34, 16, 236, 255);
pub const PIECE_O: Color = Color::new(246, 22, 30, 255);
pub const PIECE_X: Color = Color::new(206, 0, 250, 255);
pub const HOME_O: Color = Color::new(246, 22, 30, 26);
pub const HOME_X: Color = Color::new(206, 0, 250, 26);
pub const HOLE: Color = Color::new(68, 236, 0, 255);
pub const HOLE_RIM: Color = Color::new(30, 140, 0, 255);
pub const GATE: Color = Color::new(172, 214, 0, 255);
pub const GATE_CLOSED: Color = Color::new(160, 164, 180, 255);
pub const GATE_OPEN: Color = Color::new(255, 164, 0, 255);
pub const SELECTED: Color = Color::new(255, 164, 0, 255);
pub const SELECTED_CELL: Color = Color::new(255, 190, 40, 90);
pub const STEP: Color = Color::new(34, 16, 236, 120);
pub const CAPTURE: Color = Color::new(255, 130, 0, 255);
pub const RETURN_CELL: Color = Color::new(0, 176, 204, 90);
pub const RETURN_RING: Color = Color::new(0, 140, 170, 255);

pub const TEXT: Color = Color::new(236, 238, 248, 255);
pub const MUTED: Color = Color::new(150, 156, 180, 255);
pub const BUTTON: Color = Color::new(46, 50, 74, 255);
pub const BUTTON_ACTIVE: Color = Color::new(72, 58, 190, 255);
pub const BUTTON_WARN: Color = Color::new(160, 52, 52, 255);
pub const BUTTON_OFF: Color = Color::new(34, 36, 50, 255);
pub const OVERLAY: Color = Color::new(8, 8, 14, 205);

pub fn player(side: Player) -> Color {
    match side {
        Player::O => PIECE_O,
        Player::X => PIECE_X,
    }
}
