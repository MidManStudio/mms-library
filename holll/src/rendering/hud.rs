// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/rendering/hud.rs"
// ============================================================================
use sola_raylib::prelude::*;

use super::{pieces, text, theme, widgets};
use crate::app::state::Session;
use crate::simulation::board::Player;
use crate::simulation::rules::{Game, Phase};
use crate::ui::geometry::Point;
use crate::ui::layout::Layout;
use crate::ui::notice::gate_name;

pub fn draw(d: &mut RaylibDrawHandle<'_>, layout: &Layout, session: &Session) {
    let controller = session.controller();
    let game = controller.game();
    let area = layout.status();
    let line = (layout.cell_size() * 0.62).min(area.height / 9.0);
    let size = (line * 0.8) as i32;
    let mut y = area.y;

    let (side, headline) = match game.phase() {
        Phase::Move => (game.current(), "to move"),
        Phase::Return => (game.current(), "places a piece"),
        Phase::Over {
            winner: Some(winner),
        } => (winner, "wins"),
        Phase::Over { winner: None } => (game.current(), "Draw"),
    };
    let icon = Point {
        x: area.x + line * 0.7,
        y: y + line * 0.7,
    };
    pieces::draw(d, icon, line * 1.4, side);
    let title = if game.phase() == (Phase::Over { winner: None }) {
        headline.to_owned()
    } else {
        format!("{} {headline}", side.symbol())
    };
    let title_size = text::fitted(d, &title, (line * 1.1) as i32, area.width - line * 1.8);
    d.draw_text(
        &title,
        (area.x + line * 1.6) as i32,
        (y + line * 0.2) as i32,
        title_size,
        theme::TEXT,
    );
    y += line * 2.0;

    for player in [Player::O, Player::X] {
        let score = format!(
            "{}   {} / {}",
            player.symbol(),
            game.scored(player),
            game.config().target()
        );
        d.draw_text(&score, area.x as i32, y as i32, size, theme::player(player));
        y += line * 1.2;
    }

    let history = format!(
        "Move {}. {} won the coin flip.",
        game.turn() + 1,
        session.first().symbol()
    );
    for wrapped in text::wrapped(d, &history, size * 3 / 4, area.width) {
        d.draw_text(
            &wrapped,
            area.x as i32,
            y as i32,
            size * 3 / 4,
            theme::MUTED,
        );
        y += line;
    }

    let marks = controller.highlights();
    if let Some(side) = session.side() {
        let you = format!("You are {}.", side.symbol());
        d.draw_text(&you, area.x as i32, y as i32, size, theme::player(side));
        y += line * 1.2;
    }
    let hint = if matches!(game.phase(), Phase::Over { .. }) {
        ""
    } else if !session.my_turn() {
        "Waiting for the other player."
    } else if controller.can_pass() {
        "No moves. Tap Pass."
    } else if game.phase() == Phase::Return {
        "Tap a marked cell for your captured piece."
    } else if marks.enter {
        "Tap the hole to score."
    } else if marks.selected.is_some() {
        "Tap a marked cell to move."
    } else {
        "Tap one of your pieces."
    };
    for (message, color) in [
        (status_line(game), theme::GATE_OPEN),
        (controller.notice().text(), theme::TEXT),
        (hint.to_owned(), theme::MUTED),
    ] {
        for wrapped in text::wrapped(d, &message, size, area.width) {
            if y + line <= area.bottom() {
                d.draw_text(&wrapped, area.x as i32, y as i32, size, color);
                y += line;
            }
        }
    }

    draw_buttons(d, layout, session);
}

/// Gate, two-move turn and draw countdown, whichever apply.
fn status_line(game: &Game) -> String {
    let mut parts = Vec::new();
    if matches!(game.phase(), Phase::Over { .. }) {
        return String::new();
    }
    if let Some(open) = game.open_gate() {
        parts.push(format!("Open gate: {}.", gate_name(open)));
    }
    if let Some(next) = game.next_gate() {
        parts.push(format!("Next: {}.", gate_name(next)));
    }
    if let Some(left) = game.double_turn() {
        parts.push(format!("Moves this turn: {left}."));
    }
    if let Some(left) = game.moves_until_called().filter(|&left| left <= 20) {
        parts.push(format!("Called in {left} moves without a score."));
    }
    parts.join(" ")
}

fn draw_buttons(d: &mut RaylibDrawHandle<'_>, layout: &Layout, session: &Session) {
    let (label, fill) = if session.leave_armed() {
        ("Tap again to leave", theme::BUTTON_WARN)
    } else {
        ("Menu", theme::BUTTON)
    };
    widgets::button(d, layout.menu_button(), label, fill);
    let pass_fill = if session.my_turn() && session.controller().can_pass() {
        theme::BUTTON_ACTIVE
    } else {
        theme::BUTTON_OFF
    };
    widgets::button(d, layout.pass_button(), "Pass", pass_fill);
}
