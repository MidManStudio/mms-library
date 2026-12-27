// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/rendering/board.rs"
// ============================================================================
use sola_raylib::prelude::*;

use super::convert::{point, rect};
use super::{pieces, theme};
use crate::simulation::board::{Coord, Player, GATES, HOLE, SIZE};
use crate::simulation::rules::{Game, Gates, Phase};
use crate::ui::controller::{Controller, Highlights};
use crate::ui::geometry::Point;
use crate::ui::layout::Layout;

pub fn draw(d: &mut RaylibDrawHandle<'_>, layout: &Layout, controller: &Controller, time: f64) {
    let marks = controller.highlights();
    let cell = layout.cell_size();

    draw_surface(d, layout);
    draw_cell_marks(d, layout, &marks);
    draw_hole(d, layout);
    draw_gates(d, layout, controller.game());
    for at in Coord::all() {
        if let Some(player) = controller.game().board().get(at) {
            pieces::draw(d, layout.cell_center(at), cell, player);
        }
    }
    draw_move_marks(d, layout, &marks, time);
    draw_way_in(d, layout, controller.game(), time);
}

/// A pulsing frame on each gate that leads in right now, with an arrow pointing
/// through it into the hole.
fn draw_way_in(d: &mut RaylibDrawHandle<'_>, layout: &Layout, game: &Game, time: f64) {
    if matches!(game.phase(), Phase::Over { .. }) {
        return;
    }
    let cell = layout.cell_size();
    let center = layout.cell_center(HOLE);
    let color = if game.open_gate().is_some() {
        theme::GATE_OPEN
    } else {
        theme::player(game.current())
    };
    let pulse = ((time * 5.0).sin() as f32 + 1.0) / 2.0;
    for gate in game.entry_gates() {
        let at = layout.cell_center(gate);
        // One cell long, from the gate toward the hole.
        let (dx, dy) = ((center.x - at.x) / cell, (center.y - at.y) / cell);
        d.draw_rectangle_lines_ex(
            rect(layout.cell_rect(gate)),
            cell * (0.07 + 0.05 * pulse),
            color,
        );
        let back = cell * (0.62 + 0.18 * pulse);
        let tip = Point {
            x: at.x - dx * back,
            y: at.y - dy * back,
        };
        for side in [-1.0, 1.0] {
            let wing = Point {
                x: tip.x - dx * cell * 0.36 - dy * cell * 0.36 * side,
                y: tip.y - dy * cell * 0.36 + dx * cell * 0.36 * side,
            };
            d.draw_line_ex(point(wing), point(tip), cell * 0.18, color);
        }
        d.draw_circle_v(point(tip), cell * 0.09, color);
    }
}

fn draw_surface(d: &mut RaylibDrawHandle<'_>, layout: &Layout) {
    let board = layout.board();
    let cell = layout.cell_size();
    d.draw_rectangle_rec(rect(board), theme::BOARD);
    for at in Coord::all() {
        for (side, tint) in [(Player::O, theme::HOME_O), (Player::X, theme::HOME_X)] {
            if at.is_home(side) {
                d.draw_rectangle_rec(rect(layout.cell_rect(at)), tint);
            }
        }
    }
    let thick = (cell * 0.05).max(1.0);
    for line in 0..=SIZE {
        let offset = f32::from(line) * cell;
        let top = Point {
            x: board.x + offset,
            y: board.y,
        };
        let bottom = Point {
            y: board.bottom(),
            ..top
        };
        let left = Point {
            x: board.x,
            y: board.y + offset,
        };
        let right = Point {
            x: board.right(),
            ..left
        };
        d.draw_line_ex(point(top), point(bottom), thick, theme::GRID);
        d.draw_line_ex(point(left), point(right), thick, theme::GRID);
    }
}

fn draw_cell_marks(d: &mut RaylibDrawHandle<'_>, layout: &Layout, marks: &Highlights) {
    if let Some(at) = marks.selected {
        d.draw_rectangle_rec(rect(layout.cell_rect(at)), theme::SELECTED_CELL);
    }
    for &at in &marks.returns {
        d.draw_rectangle_rec(rect(layout.cell_rect(at)), theme::RETURN_CELL);
    }
}

fn draw_hole(d: &mut RaylibDrawHandle<'_>, layout: &Layout) {
    let cell = layout.cell_size();
    let center = layout.cell_center(HOLE);
    d.draw_circle_v(point(center), cell * 0.60, theme::HOLE_RIM);
    d.draw_circle_v(point(center), cell * 0.52, theme::HOLE);
}

/// The marks around the hole that show which gates can be used.
fn draw_gates(d: &mut RaylibDrawHandle<'_>, layout: &Layout, game: &Game) {
    let cell = layout.cell_size();
    let center = layout.cell_center(HOLE);
    for gate in GATES {
        let outer = layout.cell_center(gate);
        let dot = Point {
            x: center.x + (outer.x - center.x) * 0.74,
            y: center.y + (outer.y - center.y) * 0.74,
        };
        if game.open_gate().is_some() {
            if game.open_gate() == Some(gate) {
                d.draw_rectangle_lines_ex(
                    rect(layout.cell_rect(gate)),
                    cell * 0.10,
                    theme::GATE_OPEN,
                );
                d.draw_line_ex(point(center), point(dot), cell * 0.22, theme::GATE_OPEN);
                d.draw_circle_v(point(dot), cell * 0.17, theme::GATE_OPEN);
            } else if game.next_gate() == Some(gate) {
                ring(d, dot, cell * 0.17, cell * 0.06, theme::GATE_OPEN);
            } else {
                d.draw_circle_v(point(dot), cell * 0.09, theme::GATE_CLOSED);
            }
        } else if game.config().gates() == Gates::Far {
            let side = if gate.is_far_gate(Player::O) {
                Player::O
            } else {
                Player::X
            };
            d.draw_circle_v(point(dot), cell * 0.15, theme::player(side));
        } else {
            d.draw_circle_v(point(dot), cell * 0.11, theme::GATE);
        }
    }
}

fn draw_move_marks(d: &mut RaylibDrawHandle<'_>, layout: &Layout, marks: &Highlights, time: f64) {
    let cell = layout.cell_size();
    for &at in &marks.steps {
        d.draw_circle_v(point(layout.cell_center(at)), cell * 0.14, theme::STEP);
    }
    for &at in &marks.captures {
        ring(
            d,
            layout.cell_center(at),
            cell * 0.40,
            cell * 0.09,
            theme::CAPTURE,
        );
    }
    for &at in &marks.returns {
        ring(
            d,
            layout.cell_center(at),
            cell * 0.28,
            cell * 0.07,
            theme::RETURN_RING,
        );
    }
    if let Some(at) = marks.selected {
        ring(
            d,
            layout.cell_center(at),
            cell * 0.42,
            cell * 0.09,
            theme::SELECTED,
        );
    }
    if marks.enter {
        let pulse = ((time * 6.0).sin() as f32 + 1.0) / 2.0;
        let radius = cell * (0.62 + 0.14 * pulse);
        ring(
            d,
            layout.cell_center(HOLE),
            radius,
            cell * 0.10,
            theme::SELECTED,
        );
    }
}

fn ring(d: &mut RaylibDrawHandle<'_>, at: Point, radius: f32, thick: f32, color: Color) {
    d.draw_ring(point(at), radius - thick, radius, 0.0, 360.0, 48, color);
}
