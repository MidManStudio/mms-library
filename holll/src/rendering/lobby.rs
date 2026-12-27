// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/rendering/lobby.rs"
// ============================================================================
use sola_raylib::prelude::*;

use super::convert::rect;
use super::{text, theme, widgets};
use crate::app::online::Online;
use crate::app::state::AppState;
use crate::ui::geometry::{Point, Rect};
use crate::ui::lobby::{LobbyLayout, Stage};

/// Host, join and waiting screens.
pub fn draw(d: &mut RaylibDrawHandle<'_>, state: &AppState, online: &Online) {
    let layout = LobbyLayout::new(state.size(), online.stage());
    let (title, message) = match online.stage() {
        Stage::Choose => ("Two phones", "Put both on the same Wi-Fi or hotspot."),
        Stage::Hosting => ("Hosting", "Waiting. On the other phone, tap Join a game."),
        Stage::Searching { .. } => ("Join", "Tap a host, or type its address."),
        Stage::Connecting => ("Join", "Connecting..."),
        Stage::Lost(reason) => ("Not connected", reason.as_str()),
    };
    let size = text::fitted(
        d,
        title,
        (layout.title.height * 0.8) as i32,
        layout.title.width,
    );
    text::centered(d, title, layout.title.center(), size, theme::HOLE);
    let small = (layout.message.height * 0.24).max(14.0) as i32;
    lines(d, message, layout.message, small, theme::TEXT);

    if *online.stage() == Stage::Hosting {
        let addresses = state.addresses();
        let text_block = if addresses.is_empty() {
            "No network address found. Join Wi-Fi or turn on a hotspot.".to_owned()
        } else {
            format!("This phone's address: {}", addresses.join("   "))
        };
        let below = Rect {
            y: layout.message.bottom() + layout.message.height,
            ..layout.message
        };
        lines(d, &text_block, below, small, theme::GATE_OPEN);
    }
    if let (Some(field), Stage::Searching { typed, .. }) = (layout.field, online.stage()) {
        d.draw_rectangle_lines_ex(rect(field), 2.0, theme::MUTED);
        let (shown, color) = if typed.is_empty() {
            ("host address", theme::MUTED)
        } else {
            (typed.as_str(), theme::TEXT)
        };
        text::centered(d, shown, field.center(), (field.height * 0.5) as i32, color);
    }
    for button in &layout.buttons {
        let fill = if button.primary {
            theme::BUTTON_ACTIVE
        } else {
            theme::BUTTON
        };
        widgets::button(d, button.area, &button.label, fill);
    }
}

fn lines(d: &mut RaylibDrawHandle<'_>, message: &str, area: Rect, size: i32, color: Color) {
    let mut y = area.y + size as f32;
    for line in text::wrapped(d, message, size, area.width) {
        let at = Point {
            x: area.center().x,
            y,
        };
        text::centered(d, &line, at, size, color);
        y += size as f32 * 1.4;
    }
}
