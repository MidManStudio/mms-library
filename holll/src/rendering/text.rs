// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/rendering/text.rs"
// ============================================================================
use sola_raylib::prelude::*;

use crate::ui::geometry::Point;

/// The largest size, up to `size`, at which `text` fits in `width`.
pub fn fitted(d: &RaylibDrawHandle<'_>, text: &str, size: i32, width: f32) -> i32 {
    let mut fit = size.max(10);
    while fit > 10 && d.measure_text(text, fit) as f32 > width {
        fit -= 1;
    }
    fit
}

pub fn centered(d: &mut RaylibDrawHandle<'_>, text: &str, at: Point, size: i32, color: Color) {
    let width = d.measure_text(text, size);
    let x = at.x - width as f32 / 2.0;
    let y = at.y - size as f32 / 2.0;
    d.draw_text(text, x as i32, y as i32, size, color);
}

/// Splits `text` into lines no wider than `width`, breaking between words.
pub fn wrapped(d: &RaylibDrawHandle<'_>, text: &str, size: i32, width: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let joined = lines.last().map(|line| format!("{line} {word}"));
        match (joined, lines.last_mut()) {
            (Some(joined), Some(last)) if d.measure_text(&joined, size) as f32 <= width => {
                *last = joined;
            }
            _ => lines.push(word.to_owned()),
        }
    }
    lines
}
