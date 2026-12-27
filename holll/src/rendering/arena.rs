// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/rendering/arena.rs"
// ============================================================================

//! 3D Raylib renderer for the Holll arena practice mode, plus minimal HUD,
//! touch controls, card draft overlay, spellbook modal, and pause screen.

use sola_raylib::prelude::*;

use super::convert::{point, rect};
use super::{text, theme, widgets};
use crate::app::arena::{ArenaPhase, ArenaState};
use crate::simulation::arena::cards::{DraftCard, DraftRound, ALL_STATS};
use crate::simulation::arena::duel::{ArenaDuel, EffectKind, Enemy, EnemyKind};
use crate::simulation::arena::level::{Block, BlockKind};
use crate::simulation::arena::spells::SpellId;
use crate::simulation::arena::Vec3;
use crate::ui::arena::{stat_heading, ArenaHudLayout, DraftLayout, PauseLayout, SpellbookLayout};
use crate::ui::geometry::{Point, Rect, Size};

const SKY_BG: Color = Color::new(14, 18, 36, 255);
const GRID_FILL: Color = Color::new(220, 226, 245, 255);
const GRID_TRIM: Color = Color::new(34, 16, 236, 255);
const PLAT_FILL: Color = Color::new(40, 48, 78, 255);
const PLAT_TRIM: Color = Color::new(255, 164, 0, 255);
const WALL_FILL: Color = Color::new(50, 58, 92, 255);
const WALL_TRIM: Color = Color::new(84, 198, 255, 255);
const LEDGE_FILL: Color = Color::new(58, 66, 98, 255);
const LEDGE_TRIM: Color = Color::new(112, 236, 68, 255);
const GLASS_FILL: Color = Color::new(165, 235, 255, 145);
const GLASS_TRIM: Color = Color::new(230, 250, 255, 255);

pub fn draw(d: &mut RaylibDrawHandle<'_>, screen: Size, state: &ArenaState, time: f64) {
    d.clear_background(SKY_BG);
    let duel = &state.duel;
    let camera = build_camera(duel);
    let look_dir = duel.look_direction();

    {
        let mut d3d = d.begin_mode3D(camera);
        draw_backdrop(&mut d3d, time as f32);
        draw_blocks(&mut d3d, &duel.arena.blocks);
        draw_enemies(&mut d3d, &duel.enemies, time as f32);
        draw_projectiles_and_fx(&mut d3d, duel, time as f32);
    }

    draw_enemy_bars(d, screen, camera, duel.eye_position(), look_dir, &duel.enemies);
    draw_hud(d, screen, duel);

    if duel.player_flash > 0.0 {
        let alpha = (duel.player_flash * 260.0).min(110.0) as u8;
        d.draw_rectangle_rec(
            Rectangle::new(0.0, 0.0, screen.width, screen.height),
            Color::new(240, 40, 50, alpha),
        );
    }

    match state.phase {
        ArenaPhase::Draft => draw_draft_overlay(d, screen, state),
        ArenaPhase::Playing => draw_touch_controls(d, screen, duel),
        ArenaPhase::Spellbook => draw_spellbook_overlay(d, screen, duel),
        ArenaPhase::Paused => draw_pause_overlay(d, screen),
    }
}

fn build_camera(duel: &ArenaDuel) -> Camera3D {
    let eye = duel.eye_position();
    let target = eye + duel.look_direction() * 10.0;
    Camera3D::perspective(v3(eye), v3(target), Vector3::new(0.0, 1.0, 0.0), 74.0)
}

fn draw_backdrop<D: RaylibDraw3D>(d3d: &mut D, time: f32) {
    let pulse = (time * 1.4).sin() * 0.4;
    // Concentric abyss rings beneath the floating arena.
    for (radius, y, color) in [
        (24.0 + pulse, -14.0, Color::new(50, 32, 128, 120)),
        (38.0 - pulse, -16.5, Color::new(34, 16, 200, 95)),
        (54.0, -18.5, Color::new(112, 20, 160, 80)),
    ] {
        d3d.draw_circle_3D(
            Vector3::new(0.0, y, 0.0),
            radius,
            Vector3::new(1.0, 0.0, 0.0),
            90.0,
            color,
        );
    }
    d3d.draw_grid(20, 5.0);

    // Four distant gate landmark arches (N, E, S, W).
    for (x, z, wide, deep, color) in [
        (0.0, -40.0, 9.0, 1.2, theme::GATE_OPEN),
        (0.0, 40.0, 9.0, 1.2, theme::GATE_OPEN),
        (-28.0, 0.0, 1.2, 9.0, theme::GATE),
        (28.0, 0.0, 1.2, 9.0, theme::GATE),
    ] {
        d3d.draw_cube_wires_v(
            Vector3::new(x, 5.0, z),
            Vector3::new(wide, 10.0, deep),
            color,
        );
    }
}

fn draw_blocks<D: RaylibDraw3D>(d3d: &mut D, blocks: &[Block]) {
    for block in blocks {
        if !block.is_solid() {
            continue;
        }
        let center = block.bounds.center();
        let size = block.bounds.size();
        let (fill, trim) = match block.kind {
            BlockKind::Grid => (GRID_FILL, GRID_TRIM),
            BlockKind::Platform => (PLAT_FILL, PLAT_TRIM),
            BlockKind::Wall => (WALL_FILL, WALL_TRIM),
            BlockKind::Ledge => (LEDGE_FILL, LEDGE_TRIM),
            BlockKind::GlassPlatform => (GLASS_FILL, GLASS_TRIM),
            BlockKind::Cover => match block.cover_stage() {
                0 => (Color::new(196, 174, 128, 255), Color::new(255, 210, 130, 255)),
                1 => (Color::new(198, 132, 74, 255), Color::new(255, 165, 68, 255)),
                _ => (Color::new(204, 66, 52, 255), Color::new(255, 118, 92, 255)),
            },
        };
        d3d.draw_cube_v(v3(center), v3(size), fill);
        d3d.draw_cube_wires_v(v3(center), v3(size), trim);

        // Draw crack cross lines on damaged breakable cover blocks.
        if block.kind == BlockKind::Cover && block.cover_stage() >= 1 {
            let z_face = if size.x >= size.z {
                block.bounds.max.z + 0.04
            } else {
                block.bounds.max.x + 0.04
            };
            let crack_color = Color::new(28, 12, 12, 255);
            if size.x >= size.z {
                let x0 = block.bounds.min.x + 0.15;
                let x1 = block.bounds.max.x - 0.15;
                let y0 = block.bounds.min.y + 0.15;
                let y1 = block.bounds.max.y - 0.15;
                d3d.draw_line_3D(
                    Vector3::new(x0, y0, z_face),
                    Vector3::new(x1, y1, z_face),
                    crack_color,
                );
                if block.cover_stage() >= 2 {
                    d3d.draw_line_3D(
                        Vector3::new(x0, y1, z_face),
                        Vector3::new(x1, y0, z_face),
                        crack_color,
                    );
                }
            } else {
                let z0 = block.bounds.min.z + 0.15;
                let z1 = block.bounds.max.z - 0.15;
                let y0 = block.bounds.min.y + 0.15;
                let y1 = block.bounds.max.y - 0.15;
                d3d.draw_line_3D(
                    Vector3::new(z_face, y0, z0),
                    Vector3::new(z_face, y1, z1),
                    crack_color,
                );
                if block.cover_stage() >= 2 {
                    d3d.draw_line_3D(
                        Vector3::new(z_face, y1, z0),
                        Vector3::new(z_face, y0, z1),
                        crack_color,
                    );
                }
            }
        }
    }
}

fn draw_enemies<D: RaylibDraw3D>(d3d: &mut D, enemies: &[Enemy], time: f32) {
    for enemy in enemies {
        if !enemy.alive {
            continue;
        }
        let base_color = if enemy.hit_flash > 0.0 {
            Color::WHITE
        } else if enemy.chill_timer > 0.0 {
            Color::new(112, 224, 255, 255)
        } else {
            match enemy.kind {
                EnemyKind::Striker => Color::new(246, 56, 70, 255),
                EnemyKind::Sentinel => Color::new(196, 52, 245, 255),
                EnemyKind::Flanker => Color::new(255, 168, 38, 255),
            }
        };
        let bob = (time * 4.0 + enemy.id as f32).sin() * 0.08;
        let torso = enemy.position + Vec3::new(0.0, 0.95 + bob, 0.0);
        let head = enemy.position + Vec3::new(0.0, 1.85 + bob, 0.0);
        d3d.draw_cylinder(v3(torso), 0.42, 0.54, 1.25, 10, base_color);
        d3d.draw_sphere(v3(head), 0.34, base_color);
        d3d.draw_circle_3D(
            v3(enemy.position + Vec3::new(0.0, 0.1, 0.0)),
            0.78,
            Vector3::new(1.0, 0.0, 0.0),
            90.0,
            if enemy.is_telegraphing() {
                Color::new(255, 238, 70, 255)
            } else {
                Color::new(base_color.r, base_color.g, base_color.b, 140)
            },
        );
        if enemy.is_telegraphing() {
            d3d.draw_sphere(
                v3(head + Vec3::new(0.0, 0.65, 0.0)),
                0.22 + (time * 18.0).sin().abs() * 0.1,
                Color::new(255, 240, 96, 255),
            );
        }
    }
}

fn draw_projectiles_and_fx<D: RaylibDraw3D>(d3d: &mut D, duel: &ArenaDuel, time: f32) {
    for proj in &duel.projectiles {
        let color = rgb(proj.color, 255);
        match proj.spell {
            SpellId::LightAxe => {
                let spin = time * 12.0;
                d3d.draw_cube_v(
                    v3(proj.position),
                    Vector3::new(0.9, 0.18 + spin.sin().abs() * 0.4, 0.35),
                    color,
                );
            }
            SpellId::WindSlice => {
                d3d.draw_cube_v(v3(proj.position), Vector3::new(1.8, 0.16, 0.55), color);
            }
            SpellId::LightningBird => {
                d3d.draw_sphere(v3(proj.position), proj.radius * 0.75, color);
                d3d.draw_cube_v(
                    v3(proj.position),
                    Vector3::new(1.9, 0.14, 0.5),
                    Color::new(210, 248, 255, 255),
                );
            }
            _ => {
                d3d.draw_sphere(v3(proj.position), proj.radius, color);
            }
        }
    }

    for beam in &duel.beams {
        let alpha = ((beam.ttl / beam.max_ttl).clamp(0.0, 1.0) * 255.0) as u8;
        let color = rgb(beam.color, alpha);
        d3d.draw_cylinder_ex(
            v3(beam.start),
            v3(beam.end),
            beam.radius,
            beam.radius,
            8,
            color,
        );
    }

    for effect in &duel.effects {
        let progress = 1.0 - (effect.ttl / effect.max_ttl).clamp(0.0, 1.0);
        let alpha = ((1.0 - progress) * 220.0) as u8;
        let color = rgb(effect.color, alpha);
        match effect.kind {
            EffectKind::RingOfIce => {
                d3d.draw_circle_3D(
                    v3(effect.position),
                    effect.radius * (0.25 + progress * 0.85),
                    Vector3::new(1.0, 0.0, 0.0),
                    90.0,
                    color,
                );
            }
            EffectKind::WindGeyser => {
                d3d.draw_cylinder(
                    v3(effect.position + Vec3::new(0.0, 3.0, 0.0)),
                    effect.radius * 0.75,
                    effect.radius * 0.35,
                    6.0,
                    12,
                    color,
                );
            }
            EffectKind::MagmaHands => {
                let rise = (1.0 - (progress - 0.35).abs() * 2.0).max(0.0) * 2.8;
                d3d.draw_cube_v(
                    v3(effect.position + Vec3::new(-1.1, rise * 0.5, 0.0)),
                    Vector3::new(1.1, 1.8 + rise, 1.1),
                    color,
                );
                d3d.draw_cube_v(
                    v3(effect.position + Vec3::new(1.1, rise * 0.5, 0.0)),
                    Vector3::new(1.1, 1.8 + rise, 1.1),
                    color,
                );
            }
            EffectKind::Explosion | EffectKind::GlassShatter => {
                d3d.draw_sphere(
                    v3(effect.position),
                    effect.radius * (0.3 + progress * 0.7),
                    color,
                );
            }
        }
    }

    if let Some(pull) = duel.force_pull {
        let start = duel.eye_position() + Vec3::new(0.0, -0.35, 0.0);
        d3d.draw_line_3D(v3(start), v3(pull.target_point), Color::new(178, 132, 255, 255));
    }

    if duel.shield > 0.0 {
        d3d.draw_circle_3D(
            v3(duel.runner.position() + Vec3::new(0.0, 1.0, 0.0)),
            1.6,
            Vector3::new(1.0, 0.0, 0.0),
            90.0,
            Color::new(86, 168, 255, 180),
        );
    }
}

fn draw_enemy_bars(
    d: &mut RaylibDrawHandle<'_>,
    screen: Size,
    camera: Camera3D,
    cam_pos: Vec3,
    look_dir: Vec3,
    enemies: &[Enemy],
) {
    for enemy in enemies {
        if !enemy.alive {
            continue;
        }
        let head = enemy.position + Vec3::new(0.0, 2.55, 0.0);
        if (head - cam_pos).dot(look_dir) <= 0.25 {
            continue;
        }
        let projected = d.get_world_to_screen(v3(head), camera);
        if projected.x < -60.0
            || projected.x > screen.width + 60.0
            || projected.y < -40.0
            || projected.y > screen.height + 40.0
        {
            continue;
        }
        let bar_w = 56.0;
        let bar_h = 7.0;
        let ratio = (enemy.hp / enemy.max_hp).clamp(0.0, 1.0);
        let bg = Rectangle::new(projected.x - bar_w / 2.0, projected.y, bar_w, bar_h);
        d.draw_rectangle_rec(bg, Color::new(10, 12, 20, 210));
        d.draw_rectangle_rec(
            Rectangle::new(bg.x, bg.y, bar_w * ratio, bar_h),
            if enemy.is_telegraphing() {
                Color::new(255, 224, 64, 255)
            } else {
                Color::new(246, 68, 86, 255)
            },
        );
    }
}

fn draw_hud(d: &mut RaylibDrawHandle<'_>, screen: Size, duel: &ArenaDuel) {
    let hud = ArenaHudLayout::new(screen);
    let pad = 12.0;

    // Top-left compact vitals: HP, Shield, Mana, Wave/KO.
    draw_bar(
        d,
        Rect::new(pad, pad, 176.0, 14.0),
        duel.health / duel.max_health.max(1.0),
        Color::new(66, 232, 118, 255),
        &format!("HP {}/{}", duel.health.round(), duel.max_health.round()),
    );
    draw_bar(
        d,
        Rect::new(pad, pad + 18.0, 176.0, 14.0),
        duel.mana / duel.max_mana.max(1.0),
        Color::new(178, 102, 255, 255),
        &format!("MP {}/{}", duel.mana.round(), duel.max_mana.round()),
    );
    if duel.shield > 0.0 {
        draw_bar(
            d,
            Rect::new(pad, pad + 36.0, 176.0, 11.0),
            duel.shield / 65.0,
            Color::new(84, 168, 255, 255),
            &format!("SHLD {}", duel.shield.round()),
        );
    }
    let stats_y = if duel.shield > 0.0 { pad + 52.0 } else { pad + 36.0 };
    d.draw_text(
        &format!(
            "W{}  KO {}  BRK {}",
            duel.wave, duel.kills, duel.covers_broken
        ),
        pad as i32,
        stats_y as i32,
        15,
        theme::TEXT,
    );

    // Top-right action buttons.
    widgets::button(d, hud.spells_btn, "Spells [B]", theme::BUTTON);
    widgets::button(d, hud.reset_btn, "Reset [R]", theme::BUTTON);
    widgets::button(d, hud.pause_btn, "Pause [P]", theme::BUTTON);
    widgets::button(d, hud.menu_btn, "Menu", theme::BUTTON_WARN);

    // Center crosshair and hit marker.
    let cx = screen.width / 2.0;
    let cy = screen.height / 2.0;
    let cross_color = if duel.hit_marker > 0.0 {
        Color::new(255, 210, 68, 255)
    } else {
        Color::new(240, 244, 255, 220)
    };
    let arm = if duel.hit_marker > 0.0 { 11.0 } else { 7.0 };
    d.draw_line_ex(
        Vector2::new(cx - arm, cy),
        Vector2::new(cx - 2.0, cy),
        2.0,
        cross_color,
    );
    d.draw_line_ex(
        Vector2::new(cx + 2.0, cy),
        Vector2::new(cx + arm, cy),
        2.0,
        cross_color,
    );
    d.draw_line_ex(
        Vector2::new(cx, cy - arm),
        Vector2::new(cx, cy - 2.0),
        2.0,
        cross_color,
    );
    d.draw_line_ex(
        Vector2::new(cx, cy + 2.0),
        Vector2::new(cx, cy + arm),
        2.0,
        cross_color,
    );

    if duel.banner_timer > 0.0 && !duel.banner.is_empty() {
        text::centered(
            d,
            duel.banner,
            Point {
                x: cx,
                y: screen.height * 0.22,
            },
            24,
            Color::new(255, 232, 118, 255),
        );
    }

    // Bottom-center equipped spell indicators.
    let slot_w = 132.0;
    let slot_h = 34.0;
    let slot_y = screen.height - slot_h - 14.0;
    let left_slot = Rect::new(cx - slot_w - 6.0, slot_y, slot_w, slot_h);
    let right_slot = Rect::new(cx + 6.0, slot_y, slot_w, slot_h);
    widgets::button(
        d,
        left_slot,
        &format!("LMB {}", duel.primary.short()),
        if duel.primary_cd > 0.0 {
            theme::BUTTON_OFF
        } else {
            rgb(duel.primary.color(), 210)
        },
    );
    widgets::button(
        d,
        right_slot,
        &format!("RMB {}", duel.secondary.short()),
        if duel.secondary_cd > 0.0 {
            theme::BUTTON_OFF
        } else {
            rgb(duel.secondary.color(), 210)
        },
    );
}

fn draw_touch_controls(d: &mut RaylibDrawHandle<'_>, screen: Size, duel: &ArenaDuel) {
    let hud = ArenaHudLayout::new(screen);
    let center = hud.move_pad_center();
    let radius = hud.move_pad_radius();
    d.draw_circle_v(point(center), radius, Color::new(28, 34, 58, 92));
    d.draw_circle_lines_v(point(center), radius, Color::new(160, 180, 235, 160));
    d.draw_circle_v(point(center), radius * 0.34, Color::new(200, 214, 255, 120));

    widgets::button(d, hud.primary_btn, duel.primary.short(), rgb(duel.primary.color(), 185));
    widgets::button(
        d,
        hud.secondary_btn,
        duel.secondary.short(),
        rgb(duel.secondary.color(), 185),
    );
    widgets::button(d, hud.jump_btn, "JUMP", Color::new(66, 178, 120, 165));
    widgets::button(d, hud.slide_btn, "SLIDE", Color::new(78, 118, 210, 165));
}

fn draw_draft_overlay(d: &mut RaylibDrawHandle<'_>, screen: Size, state: &ArenaState) {
    d.draw_rectangle_rec(
        Rectangle::new(0.0, 0.0, screen.width, screen.height),
        theme::OVERLAY,
    );
    let layout = DraftLayout::new(screen);
    let round_title = match state.draft.round() {
        DraftRound::BaseSpell => "ROUND 1/3: PICK BASE SPELL",
        DraftRound::SecondarySpell => "ROUND 2/3: PICK UTILITY MAGIC",
        DraftRound::BoostCard => "ROUND 3/3: PICK STAT BOOST",
        DraftRound::Done => "READY",
    };
    text::centered(
        d,
        round_title,
        Point {
            x: screen.width / 2.0,
            y: screen.height * 0.12,
        },
        28,
        theme::TEXT,
    );
    let timer_w = (screen.width * 0.5).min(480.0);
    let ratio = (state.draft.timer() / 10.0).clamp(0.0, 1.0);
    draw_bar(
        d,
        Rect::new((screen.width - timer_w) / 2.0, screen.height * 0.18, timer_w, 14.0),
        ratio,
        theme::GATE_OPEN,
        &format!("Auto-pick in {:.1}s", state.draft.timer().max(0.0)),
    );

    for (idx, card) in state.draft.choices().into_iter().enumerate() {
        let area = layout.cards[idx];
        let (accent, title, subtitle) = match card {
            DraftCard::Spell(spell) => {
                let spec = spell.spec();
                (rgb(spec.color, 255), spec.name.to_owned(), spec.summary)
            }
            DraftCard::Boost(stat) => (
                rgb(stat.stat.color(), 255),
                format!("+{} {}", stat.value, stat.stat.label()),
                "Stacks with your arena loadout.",
            ),
        };
        d.draw_rectangle_rounded(rect(area), 0.12, 8, Color::new(34, 38, 62, 245));
        d.draw_rectangle_rounded_lines_ex(rect(area), 0.12, 8, 3.0, accent);
        text::centered(
            d,
            &title,
            Point {
                x: area.center().x,
                y: area.y + area.height * 0.34,
            },
            text::fitted(d, &title, 22, area.width * 0.88),
            accent,
        );
        let lines = text::wrapped(d, subtitle, 15, area.width * 0.84);
        for (li, line) in lines.iter().enumerate() {
            text::centered(
                d,
                line,
                Point {
                    x: area.center().x,
                    y: area.y + area.height * 0.56 + li as f32 * 20.0,
                },
                15,
                theme::MUTED,
            );
        }
    }

    widgets::button(d, layout.skip_btn, "Skip Draft", theme::BUTTON);
}

fn draw_spellbook_overlay(d: &mut RaylibDrawHandle<'_>, screen: Size, duel: &ArenaDuel) {
    d.draw_rectangle_rec(
        Rectangle::new(0.0, 0.0, screen.width, screen.height),
        theme::OVERLAY,
    );
    let layout = SpellbookLayout::new(screen);
    d.draw_rectangle_rounded(rect(layout.panel), 0.05, 8, Color::new(24, 28, 46, 250));
    d.draw_rectangle_lines_ex(rect(layout.panel), 2.0, theme::BUTTON_ACTIVE);

    d.draw_text(
        "SPELLBOOK & BOOST CARDS",
        (layout.panel.x + 16.0) as i32,
        (layout.panel.y + 18.0) as i32,
        20,
        theme::TEXT,
    );
    widgets::button(d, layout.clear_btn, "Clear Boosts", theme::BUTTON_WARN);
    widgets::button(d, layout.close_btn, "Close", theme::BUTTON_ACTIVE);

    d.draw_text(
        "Primary Attacks (7)",
        (layout.panel.x + 16.0) as i32,
        (layout.panel.y + 54.0) as i32,
        15,
        theme::MUTED,
    );
    for &(area, spell) in &layout.primary {
        let fill = if duel.primary == spell {
            rgb(spell.color(), 255)
        } else {
            theme::BUTTON
        };
        widgets::button(d, area, spell.short(), fill);
    }

    if let Some(&(first_sec, _)) = layout.secondary.first() {
        d.draw_text(
            "Utility & Defense Magics (9)",
            (layout.panel.x + 16.0) as i32,
            (first_sec.y - 20.0) as i32,
            15,
            theme::MUTED,
        );
    }
    for &(area, spell) in &layout.secondary {
        let fill = if duel.secondary == spell {
            rgb(spell.color(), 255)
        } else {
            theme::BUTTON
        };
        widgets::button(d, area, spell.short(), fill);
    }

    for (row, stat) in ALL_STATS.into_iter().enumerate() {
        let label_rect = layout.stat_label_rect(row);
        d.draw_text(
            &format!("{} +{}", stat_heading(stat), duel.bonuses.value(stat)),
            label_rect.x as i32,
            (label_rect.y + 4.0) as i32,
            14,
            rgb(stat.color(), 255),
        );
    }
    for &(area, card) in &layout.boosts {
        widgets::button(d, area, &format!("+{}", card.value), theme::BUTTON);
    }
}

fn draw_pause_overlay(d: &mut RaylibDrawHandle<'_>, screen: Size) {
    d.draw_rectangle_rec(
        Rectangle::new(0.0, 0.0, screen.width, screen.height),
        theme::OVERLAY,
    );
    let layout = PauseLayout::new(screen);
    text::centered(
        d,
        "ARENA PAUSED",
        Point {
            x: screen.width / 2.0,
            y: layout.resume_btn.y - 38.0,
        },
        28,
        theme::TEXT,
    );
    widgets::button(d, layout.resume_btn, "Resume", theme::BUTTON_ACTIVE);
    widgets::button(d, layout.spells_btn, "Spellbook & Boosts", theme::BUTTON);
    widgets::button(d, layout.reset_btn, "Reset Arena", theme::BUTTON);
    widgets::button(d, layout.exit_btn, "Back to Menu", theme::BUTTON_WARN);
}

fn draw_bar(d: &mut RaylibDrawHandle<'_>, area: Rect, ratio: f32, fill: Color, label: &str) {
    let clamped = ratio.clamp(0.0, 1.0);
    d.draw_rectangle_rec(rect(area), Color::new(14, 16, 28, 220));
    d.draw_rectangle_rec(
        Rectangle::new(area.x, area.y, area.width * clamped, area.height),
        fill,
    );
    text::centered(d, label, area.center(), 12, Color::WHITE);
}

fn v3(vec: Vec3) -> Vector3 {
    Vector3::new(vec.x, vec.y, vec.z)
}

fn rgb(color: [u8; 3], alpha: u8) -> Color {
    Color::new(color[0], color[1], color[2], alpha)
}
