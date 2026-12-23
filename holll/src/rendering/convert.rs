// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/rendering/convert.rs"
// ============================================================================
use sola_raylib::prelude::{Rectangle, Vector2};

use crate::ui::geometry::{Point, Rect};

pub fn rect(r: Rect) -> Rectangle {
    Rectangle::new(r.x, r.y, r.width, r.height)
}

pub fn point(p: Point) -> Vector2 {
    Vector2::new(p.x, p.y)
}
