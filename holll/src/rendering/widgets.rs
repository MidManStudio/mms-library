// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/rendering/widgets.rs"
// ============================================================================
use sola_raylib::prelude::*;

use super::convert::rect;
use super::{text, theme};
use crate::ui::geometry::Rect;

/// A rounded button with its label centered and shrunk to fit.
pub fn button(d: &mut RaylibDrawHandle<'_>, area: Rect, label: &str, fill: Color) {
    d.draw_rectangle_rounded(rect(area), 0.3, 8, fill);
    let wanted = (area.height * 0.42) as i32;
    let size = text::fitted(d, label, wanted, area.width * 0.9);
    let color = if fill == theme::BUTTON_OFF {
        theme::MUTED
    } else {
        theme::TEXT
    };
    text::centered(d, label, area.center(), size, color);
}
