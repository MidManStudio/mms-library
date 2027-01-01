// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/rendering/arena/controls.rs"
// ============================================================================

//! The touch controls: move stick, Spell 1, Spell 2, Jump, Slide and Dash, with
//! cooldown sweeps.

use sola_raylib::prelude::*;

use super::overlays::rgb;
use crate::input::arena::TouchState;
use crate::rendering::convert::point;
use crate::rendering::text;
use crate::simulation::arena::{ArenaDuel, SpellId, DASH_COOLDOWN, PUNCH_COOLDOWN};
use crate::ui::arena::{ArenaHudLayout, Circle, HudButton};
use crate::ui::geometry::{Point, Size};

/// What one button shows this frame.
struct Face {
    color: Color,
    label: &'static str,
    /// Fraction of the cooldown left.
    cooling: f32,
    ready: bool,
}

fn face(button: HudButton, duel: &ArenaDuel) -> Face {
    let spell = |id: SpellId, left: f32| {
        let spec = id.spec();
        Face {
            color: rgb(spec.color, 255),
            label: spec.short,
            cooling: left / spec.cooldown.max(0.01),
            ready: left <= 0.0 && duel.mana >= spec.mana,
        }
    };
    match button {
        HudButton::Primary => spell(duel.primary, duel.primary_cd),
        HudButton::Secondary if duel.magma_timer > 0.0 => Face {
            color: Color::new(255, 110, 36, 255),
            label: "PUNCH",
            cooling: duel.punch_cd / PUNCH_COOLDOWN,
            ready: true,
        },
        HudButton::Secondary => spell(duel.secondary, duel.secondary_cd),
        HudButton::Jump => Face {
            color: Color::new(150, 232, 150, 255),
            label: "JUMP",
            cooling: 0.0,
            ready: true,
        },
        HudButton::Slide => Face {
            color: Color::new(130, 214, 255, 255),
            label: "SLIDE",
            cooling: 0.0,
            ready: true,
        },
        HudButton::Dash => {
            let left = duel.runner.dash_cooldown();
            Face {
                color: Color::new(255, 204, 96, 255),
                label: "DASH",
                cooling: left / DASH_COOLDOWN,
                ready: left <= 0.0,
            }
        }
    }
}

fn icon(d: &mut RaylibDrawHandle<'_>, button: HudButton, circle: Circle, color: Color) {
    let r = circle.radius;
    let at =
        |x: f32, y: f32| Vector2::new(circle.center.x + x * r, circle.center.y - r * 0.12 + y * r);
    let thick = r * 0.11;
    let mut stroke = |a: (f32, f32), b: (f32, f32)| {
        d.draw_line_ex(at(a.0, a.1), at(b.0, b.1), thick, color);
        d.draw_circle_v(at(b.0, b.1), thick * 0.5, color);
        d.draw_circle_v(at(a.0, a.1), thick * 0.5, color);
    };
    match button {
        HudButton::Jump => {
            stroke((-0.32, 0.0), (0.0, -0.32));
            stroke((0.0, -0.32), (0.32, 0.0));
            stroke((-0.32, 0.28), (0.0, -0.04));
            stroke((0.0, -0.04), (0.32, 0.28));
        }
        HudButton::Slide => {
            stroke((-0.34, -0.28), (0.04, 0.1));
            stroke((0.04, 0.1), (0.4, 0.1));
            stroke((-0.42, 0.28), (0.34, 0.28));
        }
        HudButton::Dash => {
            for x in [-0.22, 0.14] {
                stroke((x - 0.12, -0.28), (x + 0.16, 0.0));
                stroke((x + 0.16, 0.0), (x - 0.12, 0.28));
            }
        }
        HudButton::Primary | HudButton::Secondary => {
            d.draw_circle_v(at(0.0, -0.05), r * 0.3, color);
            d.draw_circle_v(at(-0.07, -0.12), r * 0.11, Color::new(255, 250, 230, 230));
        }
    }
}

pub(super) fn draw(
    d: &mut RaylibDrawHandle<'_>,
    screen: Size,
    duel: &ArenaDuel,
    touch: &TouchState,
) {
    let layout = ArenaHudLayout::new(screen);
    let stick = layout.stick;
    let (center, (x, y)) = touch.stick.unwrap_or((stick.center, (0.0, 0.0)));
    let held = touch.stick.is_some();
    d.draw_circle_v(point(center), stick.radius, Color::new(16, 12, 30, 90));
    d.draw_ring(
        point(center),
        stick.radius * 0.93,
        stick.radius,
        0.0,
        360.0,
        64,
        Color::new(255, 214, 140, if held { 210 } else { 130 }),
    );
    let knob = Point {
        x: center.x + x * stick.radius * 0.6,
        y: center.y + y * stick.radius * 0.6,
    };
    d.draw_circle_v(
        point(knob),
        stick.radius * 0.42,
        Color::new(255, 224, 160, 170),
    );
    let size = (stick.radius * 0.3) as i32;
    text::centered(d, "MOVE", knob, size, Color::new(40, 24, 10, 255));

    for button in HudButton::ALL {
        let circle = layout.button(button);
        let face = face(button, duel);
        let pressed = touch.held.contains(&button);
        let at = point(circle.center);
        let fill = if pressed {
            face.color.alpha(0.55)
        } else {
            Color::new(16, 12, 30, 140)
        };
        d.draw_circle_v(at, circle.radius, fill);
        let color = if face.ready {
            face.color
        } else {
            face.color.alpha(0.35)
        };
        icon(d, button, circle, color);
        if face.cooling > 0.0 {
            let sweep = -90.0 + 360.0 * face.cooling.min(1.0);
            d.draw_circle_sector(
                at,
                circle.radius,
                -90.0,
                sweep,
                48,
                Color::new(0, 0, 0, 130),
            );
        }
        d.draw_ring(
            at,
            circle.radius * 0.9,
            circle.radius,
            0.0,
            360.0,
            64,
            color,
        );
        let size = text::fitted(
            d,
            face.label,
            (circle.radius * 0.3) as i32,
            circle.radius * 1.5,
        );
        let under = Point {
            x: circle.center.x,
            y: circle.center.y + circle.radius * 0.55,
        };
        text::centered(d, face.label, under, size, color);
    }
}
