// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/sling-worm.md, section "src/rendering/mod.rs"
// ============================================================================
//! Procedural 2D renderer for Sling Worm over OpenGL ES 2.0 (`sola-raylib`).

use sola_raylib::prelude::*;

use crate::config::{
    BLENDER_TOP_Y, MAX_MIDAIR_LAUNCHES, RUSH_DURATION, WALL_LEFT, WALL_RIGHT, WORLD_H, WORLD_W,
    WORM_PALETTES,
};
use crate::rules;
use crate::simulation::{fruit_color, Fruit, FruitKind, GamePhase, GameSim, WormState};

/// Maps virtual `540x960` coordinates cleanly into any portrait or desktop screen.
#[derive(Clone, Copy, Debug)]
pub struct Viewport {
    pub scale: f32,
    pub off_x: f32,
    pub off_y: f32,
}

impl Viewport {
    pub fn fit(screen_w: f32, screen_h: f32) -> Self {
        let scale = (screen_w / WORLD_W).min(screen_h / WORLD_H).max(0.25);
        let off_x = (screen_w - WORLD_W * scale) * 0.5;
        let off_y = (screen_h - WORLD_H * scale) * 0.5;
        Self { scale, off_x, off_y }
    }

    pub fn to_screen(self, x: f32, y: f32) -> Vector2 {
        Vector2::new(self.off_x + x * self.scale, self.off_y + y * self.scale)
    }

    pub fn to_world(self, sx: f32, sy: f32) -> (f32, f32) {
        ((sx - self.off_x) / self.scale, (sy - self.off_y) / self.scale)
    }
}

pub fn draw(d: &mut RaylibDrawHandle<'_>, vp: Viewport, sim: &GameSim) {
    let rush = sim.is_rush();
    let shake_x = if sim.shake > 0.0 {
        (sim.elapsed * 90.0).sin() * sim.shake * 0.65
    } else {
        0.0
    };
    let shake_y = if sim.shake > 0.0 {
        (sim.elapsed * 112.0).cos() * sim.shake * 0.65
    } else {
        0.0
    };
    let svp = Viewport {
        scale: vp.scale,
        off_x: vp.off_x + shake_x * vp.scale,
        off_y: vp.off_y + shake_y * vp.scale,
    };

    let bg = if rush {
        rgb(255, 240, 198)
    } else if sim.timescale < 0.9 {
        rgb(222, 236, 246)
    } else {
        rgb(250, 243, 228)
    };
    d.clear_background(rgb(36, 31, 29));

    let tl = svp.to_screen(0.0, 0.0);
    d.draw_rectangle(
        tl.x as i32,
        tl.y as i32,
        (WORLD_W * svp.scale) as i32,
        (WORLD_H * svp.scale) as i32,
        bg,
    );

    // Subtle scrolling horizon bands convey vertical climb.
    let band_offset = (sim.height_m * 16.0) % 120.0;
    let band_col = if rush {
        Color::new(255, 212, 92, 55)
    } else {
        Color::new(226, 214, 194, 70)
    };
    for i in 0..9 {
        let y = (i as f32 * 120.0 + band_offset) - 60.0;
        let p = svp.to_screen(WALL_LEFT, y);
        d.draw_rectangle(
            p.x as i32,
            p.y as i32,
            ((WALL_RIGHT - WALL_LEFT) * svp.scale) as i32,
            (22.0 * svp.scale) as i32,
            band_col,
        );
    }

    draw_walls(d, svp);

    for coin in &sim.coins {
        let cy = coin.pos.y + coin.bob.sin() * 4.0;
        let p = svp.to_screen(coin.pos.x, cy);
        let r = 13.0 * svp.scale;
        d.draw_circle_v(p, r, rgb(255, 198, 36));
        d.draw_circle_v(p, r * 0.68, rgb(255, 232, 118));
        d.draw_circle_lines(p.x as i32, p.y as i32, r, rgb(172, 112, 16));
    }

    for fruit in &sim.fruits {
        if !fruit.sliced {
            draw_fruit(d, svp, fruit);
        }
    }

    for half in &sim.halves {
        let p = svp.to_screen(half.pos.x, half.pos.y);
        let col = fruit_color(half.kind);
        let r = half.radius * svp.scale;
        d.draw_circle_v(p, r * 0.72, rgb(col[0], col[1], col[2]));
        d.draw_circle_lines(p.x as i32, p.y as i32, r * 0.72, rgb(52, 42, 38));
        let cut = Vector2::new(p.x + half.side * r * 0.25, p.y);
        d.draw_line_ex(
            Vector2::new(cut.x, p.y - r * 0.68),
            Vector2::new(cut.x, p.y + r * 0.68),
            (3.0 * svp.scale).max(1.5),
            rgb(255, 248, 224),
        );
    }

    if sim.phase == GamePhase::Playing && sim.aiming {
        draw_arc(d, svp, sim);
    }

    draw_worm(d, svp, sim);

    for pt in &sim.particles {
        let alpha = ((pt.life / pt.max_life).clamp(0.0, 1.0) * 255.0) as u8;
        let p = svp.to_screen(pt.pos.x, pt.pos.y);
        d.draw_circle_v(
            p,
            pt.radius * svp.scale * (0.4 + 0.6 * (pt.life / pt.max_life)),
            Color::new(pt.color[0], pt.color[1], pt.color[2], alpha),
        );
    }

    draw_blender(d, svp, sim.blender_angle, rush);

    for pop in &sim.popups {
        let p = svp.to_screen(pop.pos.x - 24.0, pop.pos.y);
        let fs = (22.0 * svp.scale).max(12.0) as i32;
        d.draw_text(&pop.text, p.x as i32 + 1, p.y as i32 + 1, fs, rgb(42, 34, 30));
        d.draw_text(
            &pop.text,
            p.x as i32,
            p.y as i32,
            fs,
            rgb(pop.color[0], pop.color[1], pop.color[2]),
        );
    }

    match sim.phase {
        GamePhase::Title => draw_title_overlay(d, svp, sim),
        GamePhase::Playing => draw_hud(d, svp, sim),
        GamePhase::GameOver => {
            draw_hud(d, svp, sim);
            draw_gameover_overlay(d, svp, sim);
        }
    }
}

fn draw_walls(d: &mut RaylibDrawHandle<'_>, vp: Viewport) {
    let lw = (WALL_LEFT * vp.scale) as i32;
    let l = vp.to_screen(0.0, 0.0);
    let r = vp.to_screen(WALL_RIGHT, 0.0);
    let h = (WORLD_H * vp.scale) as i32;
    let wall_col = rgb(228, 134, 96);
    let trim_col = rgb(146, 68, 42);
    d.draw_rectangle(l.x as i32, l.y as i32, lw, h, wall_col);
    d.draw_rectangle(r.x as i32, r.y as i32, lw, h, wall_col);
    d.draw_rectangle(l.x as i32 + lw - 3, l.y as i32, 3, h, trim_col);
    d.draw_rectangle(r.x as i32, r.y as i32, 3, h, trim_col);
}

fn draw_fruit(d: &mut RaylibDrawHandle<'_>, vp: Viewport, f: &Fruit) {
    let p = vp.to_screen(f.pos.x, f.pos.y);
    let sx = 1.0 + f.wobble * 0.14;
    let r = f.radius * vp.scale * sx.clamp(0.75, 1.25);
    let c = fruit_color(f.kind);
    d.draw_circle_v(p, r, rgb(c[0], c[1], c[2]));

    match f.kind {
        FruitKind::Watermelon => {
            d.draw_circle_lines(p.x as i32, p.y as i32, r, rgb(52, 138, 62));
            d.draw_circle_v(Vector2::new(p.x - r * 0.25, p.y - r * 0.18), r * 0.11, rgb(42, 32, 32));
            d.draw_circle_v(Vector2::new(p.x + r * 0.22, p.y + r * 0.15), r * 0.11, rgb(42, 32, 32));
        }
        FruitKind::Kiwi => {
            d.draw_circle_v(p, r * 0.34, rgb(232, 248, 198));
            d.draw_circle_lines(p.x as i32, p.y as i32, r, rgb(104, 78, 42));
        }
        FruitKind::Rotten => {
            let wiggle = f.rival_phase.sin() * r * 0.22;
            d.draw_circle_v(Vector2::new(p.x + wiggle, p.y - r * 0.15), r * 0.36, rgb(156, 224, 78));
            d.draw_circle_v(Vector2::new(p.x + wiggle + r * 0.12, p.y - r * 0.22), r * 0.1, rgb(32, 22, 28));
            d.draw_circle_lines(p.x as i32, p.y as i32, r, rgb(64, 34, 72));
        }
        FruitKind::Explosive => {
            let pulse = (f.rival_phase * 2.4).sin() * 0.5 + 0.5;
            d.draw_circle_v(
                Vector2::new(p.x, p.y - r * 0.85),
                r * (0.22 + pulse * 0.16),
                rgb(255, 192, 42),
            );
            d.draw_circle_lines(p.x as i32, p.y as i32, r, rgb(255, 72, 52));
        }
        _ => {
            d.draw_circle_lines(p.x as i32, p.y as i32, r, rgb(118, 64, 24));
        }
    }

    // Specular highlight dot for squishy toy feel.
    d.draw_circle_v(
        Vector2::new(p.x - r * 0.32, p.y - r * 0.34),
        r * 0.20,
        Color::new(255, 255, 255, 125),
    );
}

fn draw_arc(d: &mut RaylibDrawHandle<'_>, vp: Viewport, sim: &GameSim) {
    let pts = sim.predict_arc();
    let weak = matches!(sim.worm_state, WormState::FreeFall) && sim.midair_used > 0;
    for (i, pt) in pts.iter().enumerate() {
        let fade = 1.0 - i as f32 / pts.len().max(1) as f32;
        let p = vp.to_screen(pt.x, pt.y);
        let col = if weak {
            Color::new(255, 174, 88, (fade * 210.0) as u8)
        } else {
            Color::new(62, 168, 255, (fade * 240.0) as u8)
        };
        d.draw_circle_v(p, (5.5 * fade + 2.5) * vp.scale, col);
    }
}

fn draw_worm(d: &mut RaylibDrawHandle<'_>, vp: Viewport, sim: &GameSim) {
    let pal = WORM_PALETTES[sim.palette_index];
    let nodes = sim.worm_rig.nodes();
    let body = rgb(pal.body[0], pal.body[1], pal.body[2]);
    let belly = rgb(pal.belly[0], pal.belly[1], pal.belly[2]);
    let outline = rgb(pal.outline[0], pal.outline[1], pal.outline[2]);

    // Draw connecting capsule bridges tail-to-head for a smooth soft-body silhouette.
    for i in (1..nodes.len()).rev() {
        let a = vp.to_screen(nodes[i - 1].x, nodes[i - 1].y);
        let b = vp.to_screen(nodes[i].x, nodes[i].y);
        let r = sim.worm_rig.node_radius(i) * vp.scale;
        d.draw_line_ex(a, b, r * 2.0 + 4.0 * vp.scale, outline);
    }
    for i in (1..nodes.len()).rev() {
        let a = vp.to_screen(nodes[i - 1].x, nodes[i - 1].y);
        let b = vp.to_screen(nodes[i].x, nodes[i].y);
        let r = sim.worm_rig.node_radius(i) * vp.scale;
        d.draw_line_ex(a, b, r * 2.0, body);
        d.draw_circle_v(b, r, body);
        d.draw_circle_v(b, r * 0.56, belly);
    }

    // Head + expressive eyes.
    let head = vp.to_screen(nodes[0].x, nodes[0].y);
    let hr = sim.worm_rig.node_radius(0) * vp.scale;
    d.draw_circle_v(head, hr + 2.5 * vp.scale, outline);
    d.draw_circle_v(head, hr, body);
    d.draw_circle_v(Vector2::new(head.x - hr * 0.25, head.y - hr * 0.30), hr * 0.28, Color::new(255, 255, 255, 110));

    let eye_off_y = -hr * 0.16;
    let eye_sep = hr * 0.38;
    let er = hr * 0.27;
    for side in [-1.0f32, 1.0] {
        let ec = Vector2::new(head.x + side * eye_sep, head.y + eye_off_y);
        d.draw_circle_v(ec, er, Color::WHITE);
        d.draw_circle_v(Vector2::new(ec.x, ec.y - er * 0.1), er * 0.52, rgb(28, 22, 24));
    }
}

fn draw_blender(d: &mut RaylibDrawHandle<'_>, vp: Viewport, angle: f32, rush: bool) {
    let base = vp.to_screen(WALL_LEFT, BLENDER_TOP_Y);
    let bw = ((WALL_RIGHT - WALL_LEFT) * vp.scale) as i32;
    let bh = ((WORLD_H - BLENDER_TOP_Y) * vp.scale) as i32;

    // Frothy juice wave surface.
    let froth = if rush {
        rgb(255, 214, 72)
    } else {
        rgb(238, 72, 96)
    };
    d.draw_rectangle(base.x as i32, base.y as i32, bw, (24.0 * vp.scale) as i32, froth);
    d.draw_rectangle(
        base.x as i32,
        base.y as i32 + (20.0 * vp.scale) as i32,
        bw,
        bh,
        rgb(76, 74, 86),
    );

    // Spinning metallic blades drawn as crossed bars to avoid winding culling on GLES2.
    for i in 0..4 {
        let cx = WALL_LEFT + 72.0 + i as f32 * 116.0;
        let p = vp.to_screen(cx, BLENDER_TOP_Y + 42.0);
        let rad = 34.0 * vp.scale;
        let a = angle + i as f32 * 0.7;
        let p1 = Vector2::new(p.x + a.cos() * rad, p.y + a.sin() * rad * 0.45);
        let p2 = Vector2::new(p.x - a.cos() * rad, p.y - a.sin() * rad * 0.45);
        let b = a + std::f32::consts::FRAC_PI_2;
        let p3 = Vector2::new(p.x + b.cos() * rad * 0.72, p.y + b.sin() * rad * 0.34);
        let p4 = Vector2::new(p.x - b.cos() * rad * 0.72, p.y - b.sin() * rad * 0.34);
        d.draw_line_ex(p1, p2, (7.0 * vp.scale).max(2.5), rgb(212, 222, 232));
        d.draw_line_ex(p3, p4, (5.5 * vp.scale).max(2.0), rgb(186, 198, 212));
        d.draw_circle_v(p, 8.0 * vp.scale, rgb(255, 112, 86));
    }
}

fn draw_hud(d: &mut RaylibDrawHandle<'_>, vp: Viewport, sim: &GameSim) {
    let s = vp.scale;
    let top = vp.to_screen(WALL_LEFT + 14.0, 16.0);
    d.draw_text(&format!("{}", sim.score), top.x as i32, top.y as i32, (38.0 * s) as i32, rgb(52, 42, 38));

    let coin_pos = vp.to_screen(WALL_RIGHT - 104.0, 22.0);
    d.draw_text(
        &format!("{}c", sim.bank_coins),
        coin_pos.x as i32,
        coin_pos.y as i32,
        (24.0 * s) as i32,
        rgb(198, 128, 14),
    );

    // Rush meter bar.
    let bar_p = vp.to_screen(WORLD_W * 0.5 - 92.0, 26.0);
    let bar_w = (184.0 * s) as i32;
    let bar_h = (14.0 * s) as i32;
    d.draw_rectangle(bar_p.x as i32, bar_p.y as i32, bar_w, bar_h, rgb(224, 212, 192));
    let fill = if sim.is_rush() {
        (sim.rush_timer / RUSH_DURATION).clamp(0.0, 1.0)
    } else {
        sim.rush_meter
    };
    let fill_col = if sim.is_rush() { rgb(255, 188, 28) } else { rgb(238, 92, 72) };
    d.draw_rectangle(bar_p.x as i32, bar_p.y as i32, (bar_w as f32 * fill) as i32, bar_h, fill_col);

    // Mid-air launch pips underneath the meter.
    let remaining = (MAX_MIDAIR_LAUNCHES - sim.midair_used).max(0);
    for i in 0..MAX_MIDAIR_LAUNCHES {
        let dp = vp.to_screen(WORLD_W * 0.5 - 24.0 + i as f32 * 24.0, 54.0);
        let col = if i < remaining || matches!(sim.worm_state, WormState::InFruit(_)) {
            rgb(62, 168, 255)
        } else {
            rgb(196, 188, 178)
        };
        d.draw_circle_v(dp, 6.0 * s, col);
    }

    if sim.combo >= 2 {
        let cp = vp.to_screen(WALL_LEFT + 16.0, 62.0);
        d.draw_text(
            &format!("x{}", sim.combo),
            cp.x as i32,
            cp.y as i32,
            (24.0 * s) as i32,
            rgb(218, 72, 62),
        );
    }
}

fn draw_title_overlay(d: &mut RaylibDrawHandle<'_>, vp: Viewport, sim: &GameSim) {
    let s = vp.scale;
    let title = vp.to_screen(92.0, 150.0);
    d.draw_text("SLING WORM", title.x as i32 + 2, title.y as i32 + 3, (56.0 * s) as i32, rgb(76, 48, 38));
    d.draw_text("SLING WORM", title.x as i32, title.y as i32, (56.0 * s) as i32, rgb(255, 114, 96));

    let tag = vp.to_screen(128.0, 218.0);
    let backend = if rules::using_ubel_backend() {
        "ubel_stratum + jiggle_core"
    } else {
        "fallback rules + jiggle_core"
    };
    d.draw_text(backend, tag.x as i32, tag.y as i32, (18.0 * s) as i32, rgb(98, 86, 76));

    // Tap Play button.
    let btn = vp.to_screen(150.0, 660.0);
    d.draw_rectangle(btn.x as i32, btn.y as i32, (240.0 * s) as i32, (74.0 * s) as i32, rgb(72, 198, 96));
    let pt = vp.to_screen(224.0, 680.0);
    d.draw_text("PLAY", pt.x as i32, pt.y as i32, (36.0 * s) as i32, Color::WHITE);

    // Worm palette cycle button.
    let skin = vp.to_screen(150.0, 756.0);
    let pal = WORM_PALETTES[sim.palette_index];
    d.draw_rectangle(skin.x as i32, skin.y as i32, (240.0 * s) as i32, (48.0 * s) as i32, rgb(pal.body[0], pal.body[1], pal.body[2]));
    let st = vp.to_screen(178.0, 769.0);
    d.draw_text(
        &format!("Skin: {}", pal.name),
        st.x as i32,
        st.y as i32,
        (22.0 * s) as i32,
        rgb(48, 32, 28),
    );
}

fn draw_gameover_overlay(d: &mut RaylibDrawHandle<'_>, vp: Viewport, sim: &GameSim) {
    let s = vp.scale;
    let panel = vp.to_screen(72.0, 290.0);
    d.draw_rectangle(
        panel.x as i32,
        panel.y as i32,
        (396.0 * s) as i32,
        (300.0 * s) as i32,
        Color::new(42, 34, 32, 232),
    );
    let h = vp.to_screen(156.0, 326.0);
    d.draw_text("BLENDED!", h.x as i32, h.y as i32, (42.0 * s) as i32, rgb(255, 118, 96));
    let r = vp.to_screen(118.0, 386.0);
    d.draw_text(sim.death_reason, r.x as i32, r.y as i32, (20.0 * s) as i32, rgb(242, 232, 220));
    let sc = vp.to_screen(128.0, 430.0);
    d.draw_text(
        &format!("Score: {}   Best: {}", sim.score, sim.best_score),
        sc.x as i32,
        sc.y as i32,
        (24.0 * s) as i32,
        rgb(255, 220, 102),
    );
    let btn = vp.to_screen(150.0, 492.0);
    d.draw_rectangle(btn.x as i32, btn.y as i32, (240.0 * s) as i32, (66.0 * s) as i32, rgb(72, 198, 96));
    let bt = vp.to_screen(202.0, 510.0);
    d.draw_text("PLAY AGAIN", bt.x as i32, bt.y as i32, (26.0 * s) as i32, Color::WHITE);
}

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::new(r, g, b, 255)
}
