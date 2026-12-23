// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/rendering/pieces.rs"
// ============================================================================
use sola_raylib::prelude::*;

use super::convert::point;
use super::theme;
use crate::simulation::board::Player;
use crate::ui::geometry::Point;

/// O is a disc and X is a cross, sized to the cell.
pub fn draw(d: &mut RaylibDrawHandle<'_>, at: Point, cell: f32, player: Player) {
    match player {
        Player::O => d.draw_circle_v(point(at), cell * 0.34, theme::PIECE_O),
        Player::X => {
            let arm = cell * 0.25;
            let thick = cell * 0.14;
            for slope in [1.0, -1.0] {
                let start = Point {
                    x: at.x - arm,
                    y: at.y - arm * slope,
                };
                let end = Point {
                    x: at.x + arm,
                    y: at.y + arm * slope,
                };
                d.draw_line_ex(point(start), point(end), thick, theme::PIECE_X);
                for tip in [start, end] {
                    d.draw_circle_v(point(tip), thick / 2.0, theme::PIECE_X);
                }
            }
        }
    }
}
