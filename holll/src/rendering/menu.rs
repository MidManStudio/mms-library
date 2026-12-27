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

/// The setup screen: pick the target, then flip the coin or enter the 3D arena.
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

    let setup = state.setup();
    let rules = format!("Rules: {}", setup.rules().name());
    widgets::button(d, layout.rules, &rules, theme::BUTTON);
    let limit = match setup.quiet_limit() {
        Some(moves) => format!("Stall limit: {moves}"),
        None => "Stall limit: off".to_owned(),
    };
    widgets::button(d, layout.limit, &limit, theme::BUTTON);
    heading(d, layout.summary, setup.rules().summary(), theme::MUTED);

    widgets::button(d, layout.start, "Play on one phone", theme::BUTTON_ACTIVE);
    widgets::button(d, layout.online, "Play on two phones", theme::BUTTON_ACTIVE);
    widgets::button(
        d,
        layout.arena,
        "3D Arena Practice (16 Spells & Boosts)",
        theme::BUTTON,
    );
}

fn heading(d: &mut RaylibDrawHandle<'_>, area: Rect, label: &str, color: Color) {
    let size = text::fitted(d, label, (area.height * 0.8) as i32, area.width);
    text::centered(d, label, area.center(), size, color);
}
