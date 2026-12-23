// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/rendering/menu.rs"
// ============================================================================
use sola_raylib::prelude::*;

use super::{text, theme, widgets};
use crate::app::state::AppState;
use crate::simulation::board::PIECES_PER_PLAYER;
use crate::ui::geometry::Rect;
use crate::ui::menu::{MenuAction, MenuLayout};

/// The setup screen: pick the target, then flip the coin.
pub fn draw(d: &mut RaylibDrawHandle<'_>, state: &AppState) {
    let layout = MenuLayout::new(state.size());
    let target = state.setup().target();

    heading(d, layout.title, "HOLLL", theme::HOLE);
    heading(d, layout.subtitle, "Pieces to sink to win", theme::MUTED);

    widgets::button(d, layout.minus, "-", theme::BUTTON);
    widgets::button(d, layout.plus, "+", theme::BUTTON);
    let value = if target == PIECES_PER_PLAYER {
        "All 18".to_owned()
    } else {
        target.to_string()
    };
    heading(d, layout.value, &value, theme::TEXT);

    for (area, action) in layout.presets {
        let (label, wanted) = match action {
            MenuAction::Set(preset) => (preset.to_string(), preset),
            _ => ("All".to_owned(), PIECES_PER_PLAYER),
        };
        let fill = if wanted == target {
            theme::BUTTON_ACTIVE
        } else {
            theme::BUTTON
        };
        widgets::button(d, area, &label, fill);
    }

    widgets::button(d, layout.start, "Flip coin and start", theme::BUTTON_ACTIVE);
}

fn heading(d: &mut RaylibDrawHandle<'_>, area: Rect, label: &str, color: Color) {
    let size = text::fitted(d, label, (area.height * 0.8) as i32, area.width);
    text::centered(d, label, area.center(), size, color);
}
