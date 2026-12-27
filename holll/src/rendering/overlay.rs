// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/rendering/overlay.rs"
// ============================================================================
use sola_raylib::prelude::*;

use super::convert::rect;
use super::{text, theme, widgets};
use crate::app::state::Session;
use crate::simulation::board::Player;
use crate::ui::geometry::Point;
use crate::ui::layout::Layout;

/// The end-of-match panel over the board.
pub fn draw(
    d: &mut RaylibDrawHandle<'_>,
    layout: &Layout,
    session: &Session,
    winner: Option<Player>,
) {
    let game = session.controller().game();
    let board = layout.board();
    let cell = layout.cell_size();
    d.draw_rectangle_rec(rect(board), theme::OVERLAY);

    let center = board.center();
    let (headline, color) = match winner {
        Some(winner) => (format!("{} wins!", winner.symbol()), theme::player(winner)),
        None => ("Draw".to_owned(), theme::TEXT),
    };
    let above = Point {
        y: center.y - cell * 1.6,
        ..center
    };
    text::centered(d, &headline, above, (cell * 1.5) as i32, color);

    let score = format!(
        "O {}   X {}",
        game.scored(Player::O),
        game.scored(Player::X)
    );
    let middle = Point {
        y: center.y - cell * 0.1,
        ..center
    };
    text::centered(d, &score, middle, (cell * 0.7) as i32, theme::TEXT);

    let again = if session.asked_again() {
        "Asked host"
    } else {
        "Rematch"
    };
    widgets::button(d, layout.rematch_button(), again, theme::BUTTON_ACTIVE);
    widgets::button(d, layout.overlay_menu_button(), "Menu", theme::BUTTON);
}
