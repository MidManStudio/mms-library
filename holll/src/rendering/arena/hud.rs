// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/rendering/arena/hud.rs"
// ============================================================================

//! Health, mana, crosshair, enemy bars, banner, screen tints and the top bar.

use mid_math::f32::Vec3;
use sola_raylib::prelude::*;

use super::overlays::rgb;
use super::v3;
use crate::app::arena::ArenaState;
use crate::rendering::convert::rect;
use crate::rendering::{text, theme, widgets};
use crate::ui::arena::ArenaHudLayout;
use crate::ui::geometry::{Point, Rect, Size};

fn tint(d: &mut RaylibDrawHandle<'_>, screen: Size, color: Color) {
    d.draw_rectangle(0, 0, screen.width as i32, screen.height as i32, color);
}

fn bar(d: &mut RaylibDrawHandle<'_>, area: Rect, ratio: f32, fill: Color) {
    d.draw_rectangle_rounded(rect(area), 0.6, 6, Color::new(8, 6, 14, 190));
    let width = area.width * ratio.clamp(0.0, 1.0);
    if width > 1.0 {
        let inner = Rect::new(area.x, area.y, width, area.height);
        d.draw_rectangle_rounded(rect(inner), 0.6, 6, fill);
    }
}

pub(super) fn draw(
    d: &mut RaylibDrawHandle<'_>,
    screen: Size,
    state: &ArenaState,
    camera: Camera3D,
) {
    let duel = &state.duel;
    let layout = ArenaHudLayout::new(screen);
    let unit = layout.unit;

    if duel.runner.in_water() {
        tint(d, screen, Color::new(30, 120, 220, 70));
    }
    if duel.player_flash > 0.0 {
        let alpha = (duel.player_flash * 260.0).min(110.0) as u8;
        tint(d, screen, Color::new(240, 40, 50, alpha));
    }

    enemy_bars(d, screen, state, camera, unit);

    let center = Point {
        x: screen.width / 2.0,
        y: screen.height / 2.0,
    };
    let at = |x: f32, y: f32| Vector2::new(center.x + x, center.y + y);
    let dot = (unit * 0.006).max(2.0);
    d.draw_circle_v(at(0.0, 0.0), dot, Color::new(255, 240, 200, 235));
    d.draw_ring(
        at(0.0, 0.0),
        dot * 3.0,
        dot * 3.6,
        0.0,
        360.0,
        32,
        Color::new(255, 220, 140, 110),
    );
    if duel.hit_marker > 0.0 {
        let (near, far) = (dot * 3.0, dot * 7.0);
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            d.draw_line_ex(
                at(x * near, y * near),
                at(x * far, y * far),
                dot,
                Color::WHITE,
            );
        }
    }

    let health = duel.health / duel.max_health.max(1.0);
    bar(d, layout.health, health, Color::new(226, 66, 78, 255));
    if duel.shield > 0.0 {
        let shield = Rect::new(
            layout.health.x,
            layout.health.y,
            layout.health.width * (duel.shield / 65.0).min(1.0),
            layout.health.height * 0.35,
        );
        d.draw_rectangle_rec(rect(shield), Color::new(120, 210, 255, 255));
    }
    bar(
        d,
        layout.mana,
        duel.mana / duel.max_mana.max(1.0),
        Color::new(84, 140, 255, 255),
    );
    let size = (unit * 0.036) as i32;
    let label = format!("{:.0} HP   {:.0} MP", duel.health.ceil(), duel.mana.floor());
    d.draw_text(
        &label,
        layout.mana.x as i32,
        (layout.mana.bottom() + unit * 0.012) as i32,
        size,
        theme::TEXT,
    );

    widgets::button(d, layout.pause_btn, "PAUSE", Color::new(30, 26, 52, 200));
    widgets::button(d, layout.cancel_btn, "QUIT", Color::new(70, 28, 36, 200));

    if duel.banner_timer > 0.0 {
        let at = Point {
            x: screen.width / 2.0,
            y: screen.height * 0.24,
        };
        let size = text::fitted(d, duel.banner, (unit * 0.06) as i32, screen.width * 0.8);
        text::centered(d, duel.banner, at, size, Color::new(255, 214, 110, 255));
    }
}

fn enemy_bars(
    d: &mut RaylibDrawHandle<'_>,
    screen: Size,
    state: &ArenaState,
    camera: Camera3D,
    unit: f32,
) {
    let forward = state.view.forward();
    for enemy in state.duel.enemies.iter().filter(|e| e.alive) {
        let head = enemy.position + Vec3::new(0.0, 2.55, 0.0);
        if (head - state.view.eye).dot(forward) <= 0.25 {
            continue;
        }
        let at = d.get_world_to_screen(v3(head), camera);
        if at.x < 0.0 || at.x > screen.width || at.y < 0.0 || at.y > screen.height {
            continue;
        }
        let (w, h) = (unit * 0.11, unit * 0.014);
        let area = Rect::new(at.x - w / 2.0, at.y, w, h);
        let fill = if enemy.is_telegraphing() {
            Color::new(255, 224, 64, 255)
        } else {
            rgb([246, 68, 86], 255)
        };
        bar(d, area, enemy.hp / enemy.max_hp.max(1.0), fill);
    }
}
