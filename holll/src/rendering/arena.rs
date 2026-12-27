// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/rendering/arena.rs"
// ============================================================================

//! 3D Raylib renderer for a capture-triggered Holll arena duel, plus the
//! hidden 3-pick flipping card draft overlay, minimal landscape HUD, live
//! touch joystick, pause screen, and duel result handoff.
//!
//! Mobile rendering rules follow `tower-of-babylon/docs/phone-rendering.md`:
//! - Android GLES2 draws the 3D scene through a `precision highp float;`
//!   vertex shader so coordinates 10-40 m from the origin never tear on Mali GPUs.
//! - Zero coplanar surfaces: no `draw_grid` on `y = 0`, wireframes inflated by
//!   6 cm, raised floor lane bars offset +5 cm above slabs, and dual-sided cover
//!   cracks offset 5 cm off the surface.
//! - Translucent glass platforms and additive/alpha effects draw after all
//!   opaque geometry.

use sola_raylib::prelude::*;

use super::convert::{point, rect};
use super::{text, theme, widgets};
use crate::app::arena::{ArenaPhase, ArenaState};
use crate::input::arena::TouchLookState;
use crate::simulation::arena::cards::{DraftCard, DraftRound};
use crate::simulation::arena::duel::{ArenaDuel, DuelOutcome, EffectKind, Enemy, EnemyKind};
use crate::simulation::arena::spells::SpellId;
use crate::simulation::arena::{Block, BlockKind, Vec3};
use crate::simulation::board::Player;
use crate::ui::arena::{ArenaHudLayout, DraftLayout, PauseLayout, ResultLayout};
use crate::ui::geometry::{Point, Rect, Size};

/// Copy of raylib's default OpenGL ES 2.0 vertex shader with `highp float`.
/// Fixes 16-bit vertex rounding tearing on Android Mali GPUs.
#[cfg(target_os = "android")]
const HIGHP_VS_ES2: &str = "\
#version 100
precision highp float;
attribute vec3 vertexPosition;
attribute vec2 vertexTexCoord;
attribute vec4 vertexColor;
varying vec2 fragTexCoord;
varying vec4 fragColor;
uniform mat4 mvp;
void main()
{
    fragTexCoord = vertexTexCoord;
    fragColor = vertexColor;
    gl_Position = mvp * vec4(vertexPosition, 1.0);
}
";

/// Companion ES 2.0 fragment shader matching raylib's default blend.
#[cfg(target_os = "android")]
const HIGHP_FS_ES2: &str = "\
#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif
varying vec2 fragTexCoord;
varying vec4 fragColor;
uniform sampler2D texture0;
uniform vec4 colDiffuse;
void main()
{
    vec4 texelColor = texture2D(texture0, fragTexCoord);
    gl_FragColor = texelColor * colDiffuse * fragColor;
}
";

const SKY_BG: Color = Color::new(14, 18, 36, 255);
const GRID_FILL: Color = Color::new(54, 64, 96, 255);
const GRID_TRIM: Color = Color::new(72, 118, 255, 255);
const LANE_MARK_A: Color = Color::new(112, 148, 255, 255);
const LANE_MARK_B: Color = Color::new(240, 178, 68, 255);
const PLAT_FILL: Color = Color::new(40, 48, 78, 255);
const PLAT_TRIM: Color = Color::new(255, 164, 0, 255);
const WALL_FILL: Color = Color::new(48, 58, 92, 255);
const WALL_TRIM: Color = Color::new(84, 198, 255, 255);
const LEDGE_FILL: Color = Color::new(58, 72, 102, 255);
const LEDGE_TRIM: Color = Color::new(112, 236, 68, 255);
const GLASS_FILL: Color = Color::new(165, 235, 255, 140);
const GLASS_TRIM: Color = Color::new(230, 250, 255, 255);

/// Loads the high-precision GLES2 shader on Android. Desktop GL already uses
/// full 32-bit floats and ignores `mediump`, so it safely returns `None`.
#[cfg(target_os = "android")]
pub fn load_highp_shader(rl: &mut RaylibHandle, thread: &RaylibThread) -> Option<Shader> {
    rl.load_shader_from_memory(thread, Some(HIGHP_VS_ES2), Some(HIGHP_FS_ES2))
        .ok()
        .filter(Shader::is_shader_valid)
}

#[cfg(not(target_os = "android"))]
pub fn load_highp_shader(_rl: &mut RaylibHandle, _thread: &RaylibThread) -> Option<Shader> {
    None
}

pub fn draw(
    d: &mut RaylibDrawHandle<'_>,
    screen: Size,
    state: &ArenaState,
    time: f64,
    shader: Option<&mut Shader>,
    touch: &TouchLookState,
) {
    d.clear_background(SKY_BG);
    let duel = &state.duel;
    let camera = build_camera(duel);
    let look_dir = duel.look_direction();

    if let Some(highp) = shader {
        let mut shader_mode = d.begin_shader_mode(highp);
        let mut d3d = shader_mode.begin_mode3D(camera);
        draw_arena_3d(&mut d3d, duel, time as f32);
    } else {
        let mut d3d = d.begin_mode3D(camera);
        draw_arena_3d(&mut d3d, duel, time as f32);
    }

    draw_enemy_bars(
        d,
        screen,
        camera,
        duel.eye_position(),
        look_dir,
        &duel.enemies,
    );
    draw_hud(d, screen, duel, touch);

    if duel.player_flash > 0.0 {
        let alpha = (duel.player_flash * 260.0).min(110.0) as u8;
        d.draw_rectangle_rec(
            Rectangle::new(0.0, 0.0, screen.width, screen.height),
            Color::new(240, 40, 50, alpha),
        );
    }

    match state.phase {
        ArenaPhase::Draft => draw_draft_overlay(d, screen, state),
        ArenaPhase::Playing => draw_touch_controls(d, screen, duel, touch),
        ArenaPhase::Paused => draw_pause_overlay(d, screen),
        ArenaPhase::Result => draw_result_overlay(d, screen, state),
    }
}

fn draw_arena_3d<D: RaylibDraw3D>(d3d: &mut D, duel: &ArenaDuel, time: f32) {
    draw_backdrop(d3d, time);
    // Opaque blocks first so depth buffer rejects occluded fragments cleanly.
    draw_opaque_blocks(d3d, &duel.arena.blocks);
    draw_enemies(d3d, duel, time);
    draw_opaque_projectiles(d3d, duel, time);
    // Translucent glass platforms and FX last.
    draw_translucent_blocks(d3d, &duel.arena.blocks);
    draw_beams_and_fx(d3d, duel);
}

fn build_camera(duel: &ArenaDuel) -> Camera3D {
    let eye = duel.eye_position();
    let target = eye + duel.look_direction() * 10.0;
    Camera3D::perspective(v3(eye), v3(target), Vector3::new(0.0, 1.0, 0.0), 70.0)
}

fn draw_backdrop<D: RaylibDraw3D>(d3d: &mut D, time: f32) {
    let pulse = (time * 1.4).sin() * 0.4;
    for (radius, y, color) in [
        (24.0 + pulse, -14.0, Color::new(56, 36, 138, 135)),
        (38.0 - pulse, -16.5, Color::new(38, 22, 200, 105)),
        (54.0, -18.5, Color::new(112, 24, 160, 88)),
    ] {
        d3d.draw_circle_3D(
            Vector3::new(0.0, y, 0.0),
            radius,
            Vector3::new(1.0, 0.0, 0.0),
            90.0,
            color,
        );
    }

    // Abyss reference pillars well below the floor instead of a y=0 draw_grid
    // (which z-fights with every Grid slab top surface).
    for (x, z, wide, deep, color) in [
        (0.0, -41.0, 9.0, 1.2, theme::GATE_OPEN),
        (0.0, 41.0, 9.0, 1.2, theme::GATE_OPEN),
        (-29.0, 0.0, 1.2, 9.0, theme::GATE),
        (29.0, 0.0, 1.2, 9.0, theme::GATE),
    ] {
        d3d.draw_cube_v(
            Vector3::new(x, 5.0, z),
            Vector3::new(wide, 10.0, deep),
            Color::new(color.r, color.g, color.b, 60),
        );
        d3d.draw_cube_wires_v(
            Vector3::new(x, 5.0, z),
            Vector3::new(wide + 0.08, 10.08, deep + 0.08),
            color,
        );
    }
}

fn draw_opaque_blocks<D: RaylibDraw3D>(d3d: &mut D, blocks: &[Block]) {
    for block in blocks {
        if !block.is_solid() || block.kind == BlockKind::GlassPlatform {
            continue;
        }
        let center = block.bounds.center();
        let size = block.bounds.size();
        let (fill, trim) = match block.kind {
            BlockKind::Grid => (GRID_FILL, GRID_TRIM),
            BlockKind::Platform => (PLAT_FILL, PLAT_TRIM),
            BlockKind::Wall => (WALL_FILL, WALL_TRIM),
            BlockKind::Ledge => (LEDGE_FILL, LEDGE_TRIM),
            BlockKind::GlassPlatform => continue,
            BlockKind::Cover => match block.cover_stage() {
                0 => (
                    Color::new(196, 174, 128, 255),
                    Color::new(255, 210, 130, 255),
                ),
                1 => (
                    Color::new(198, 132, 74, 255),
                    Color::new(255, 165, 68, 255),
                ),
                _ => (Color::new(204, 66, 52, 255), Color::new(255, 118, 92, 255)),
            },
        };
        d3d.draw_cube_v(v3(center), v3(size), fill);
        // Inflate wireframe by 6 cm so edges never z-fight with solid faces.
        d3d.draw_cube_wires_v(
            v3(center),
            Vector3::new(size.x + 0.06, size.y + 0.06, size.z + 0.06),
            trim,
        );

        // Raised non-overlapping runway stripes on Grid/Platform slabs so
        // walking speed reads immediately in first person.
        if matches!(block.kind, BlockKind::Grid | BlockKind::Platform) && size.z >= 3.5 {
            let stripe_y = block.bounds.max.y + 0.05;
            let stripe_w = (size.x * 0.62).max(1.2);
            let mut z = block.bounds.min.z + 1.4;
            let mut toggle = false;
            while z < block.bounds.max.z - 0.8 {
                let mark = if toggle { LANE_MARK_A } else { LANE_MARK_B };
                d3d.draw_cube_v(
                    Vector3::new(center.x, stripe_y, z),
                    Vector3::new(stripe_w, 0.04, 0.24),
                    mark,
                );
                toggle = !toggle;
                z += 2.6;
            }
        }

        if block.kind == BlockKind::Cover && block.cover_stage() >= 1 {
            draw_cover_cracks(d3d, block, size);
        }
    }
}

fn draw_translucent_blocks<D: RaylibDraw3D>(d3d: &mut D, blocks: &[Block]) {
    for block in blocks {
        if !block.is_solid() || block.kind != BlockKind::GlassPlatform {
            continue;
        }
        let center = block.bounds.center();
        let size = block.bounds.size();
        d3d.draw_cube_v(v3(center), v3(size), GLASS_FILL);
        d3d.draw_cube_wires_v(
            v3(center),
            Vector3::new(size.x + 0.06, size.y + 0.06, size.z + 0.06),
            GLASS_TRIM,
        );
    }
}

fn draw_cover_cracks<D: RaylibDraw3D>(d3d: &mut D, block: &Block, size: Vec3) {
    let crack_color = Color::new(28, 12, 12, 255);
    let y0 = block.bounds.min.y + 0.16;
    let y1 = block.bounds.max.y - 0.16;
    if size.x >= size.z {
        let x0 = block.bounds.min.x + 0.16;
        let x1 = block.bounds.max.x - 0.16;
        for edge in [block.bounds.min.z - 0.05, block.bounds.max.z + 0.05] {
            d3d.draw_line_3D(
                Vector3::new(x0, y0, edge),
                Vector3::new(x1, y1, edge),
                crack_color,
            );
            if block.cover_stage() >= 2 {
                d3d.draw_line_3D(
                    Vector3::new(x0, y1, edge),
                    Vector3::new(x1, y0, edge),
                    crack_color,
                );
            }
        }
    } else {
        let z0 = block.bounds.min.z + 0.16;
        let z1 = block.bounds.max.z - 0.16;
        for edge in [block.bounds.min.x - 0.05, block.bounds.max.x + 0.05] {
            d3d.draw_line_3D(
                Vector3::new(edge, y0, z0),
                Vector3::new(edge, y1, z1),
                crack_color,
            );
            if block.cover_stage() >= 2 {
                d3d.draw_line_3D(
                    Vector3::new(edge, y1, z0),
                    Vector3::new(edge, y0, z1),
                    crack_color,
                );
            }
        }
    }
}

fn draw_enemies<D: RaylibDraw3D>(d3d: &mut D, duel: &ArenaDuel, time: f32) {
    for enemy in &duel.enemies {
        if !enemy.alive {
            continue;
        }
        let base_color = if enemy.hit_flash > 0.0 {
            Color::WHITE
        } else if enemy.chill_timer > 0.0 {
            Color::new(112, 224, 255, 255)
        } else if duel.capture_mode {
            theme::player(duel.defender)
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
        // Lift ring 14 cm above the floor to prevent any depth fighting.
        d3d.draw_circle_3D(
            v3(enemy.position + Vec3::new(0.0, 0.14, 0.0)),
            0.78,
            Vector3::new(1.0, 0.0, 0.0),
            90.0,
            if enemy.is_telegraphing() {
                Color::new(255, 238, 70, 255)
            } else {
                Color::new(base_color.r, base_color.g, base_color.b, 175)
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

fn draw_opaque_projectiles<D: RaylibDraw3D>(d3d: &mut D, duel: &ArenaDuel, time: f32) {
    for proj in &duel.projectiles {
        let color = rgb(proj.color, 255);
        match proj.spell {
            SpellId::LightAxe => {
                let spin = time * 12.0;
                d3d.draw_cube_v(
                    v3(proj.position),
                    Vector3::new(0.9, 0.2 + spin.sin().abs() * 0.4, 0.35),
                    color,
                );
            }
            SpellId::WindSlice => {
                d3d.draw_cube_v(v3(proj.position), Vector3::new(1.8, 0.2, 0.55), color);
            }
            SpellId::LightningBird => {
                d3d.draw_sphere(v3(proj.position), proj.radius * 0.75, color);
                d3d.draw_cube_v(
                    v3(proj.position),
                    Vector3::new(1.9, 0.18, 0.5),
                    Color::new(210, 248, 255, 255),
                );
            }
            _ => {
                d3d.draw_sphere(v3(proj.position), proj.radius, color);
            }
        }
    }
}

fn draw_beams_and_fx<D: RaylibDraw3D>(d3d: &mut D, duel: &ArenaDuel) {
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
                    v3(effect.position + Vec3::new(0.0, 0.14, 0.0)),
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
        d3d.draw_line_3D(
            v3(start),
            v3(pull.target_point),
            Color::new(178, 132, 255, 255),
        );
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

fn draw_hud(d: &mut RaylibDrawHandle<'_>, screen: Size, duel: &ArenaDuel, touch: &TouchLookState) {
    let hud = ArenaHudLayout::new(screen);
    let pad = 12.0;
    let bar_w = (screen.width * 0.22).clamp(148.0, 200.0);
    draw_bar(
        d,
        Rect::new(pad, pad, bar_w, 14.0),
        duel.health / duel.max_health.max(1.0),
        Color::new(66, 232, 118, 255),
        &format!("HP {}/{}", duel.health.round(), duel.max_health.round()),
    );
    draw_bar(
        d,
        Rect::new(pad, pad + 18.0, bar_w, 14.0),
        duel.mana / duel.max_mana.max(1.0),
        Color::new(178, 102, 255, 255),
        &format!("MP {}/{}", duel.mana.round(), duel.max_mana.round()),
    );
    let mut stats_y = pad + 36.0;
    if duel.shield > 0.0 {
        draw_bar(
            d,
            Rect::new(pad, stats_y, bar_w, 11.0),
            duel.shield / 65.0,
            Color::new(84, 168, 255, 255),
            &format!("SHLD {}", duel.shield.round()),
        );
        stats_y += 16.0;
    }
    let duel_label = format!(
        "{} vs {}  |  SPD {:.1}",
        side_label(duel.attacker),
        side_label(duel.defender),
        duel.runner.speed()
    );
    let speed_color = if duel.runner.speed() > 0.5 || touch.move_active {
        Color::new(124, 240, 168, 255)
    } else {
        theme::TEXT
    };
    d.draw_text(&duel_label, pad as i32, stats_y as i32, 14, speed_color);

    widgets::button(d, hud.pause_btn, "Pause", theme::BUTTON);
    widgets::button(d, hud.cancel_btn, "Cancel", theme::BUTTON_WARN);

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
            22,
            Color::new(255, 232, 118, 255),
        );
    }

    let slot_w = (screen.width * 0.14).clamp(104.0, 136.0);
    let slot_h = 30.0;
    let slot_y = screen.height - slot_h - 10.0;
    let left_slot = Rect::new(cx - slot_w - 5.0, slot_y, slot_w, slot_h);
    let right_slot = Rect::new(cx + 5.0, slot_y, slot_w, slot_h);
    widgets::button(
        d,
        left_slot,
        duel.primary.short(),
        if duel.primary_cd > 0.0 {
            theme::BUTTON_OFF
        } else {
            rgb(duel.primary.color(), 210)
        },
    );
    widgets::button(
        d,
        right_slot,
        duel.secondary.short(),
        if duel.secondary_cd > 0.0 {
            theme::BUTTON_OFF
        } else {
            rgb(duel.secondary.color(), 210)
        },
    );
}

fn draw_touch_controls(
    d: &mut RaylibDrawHandle<'_>,
    screen: Size,
    duel: &ArenaDuel,
    touch: &TouchLookState,
) {
    let hud = ArenaHudLayout::new(screen);
    let center = hud.move_pad_center();
    let radius = hud.move_pad_radius();
    let ring_color = if touch.move_active {
        Color::new(124, 240, 186, 235)
    } else {
        Color::new(165, 190, 245, 175)
    };
    let fill_color = if touch.move_active {
        Color::new(34, 52, 78, 130)
    } else {
        Color::new(24, 32, 56, 98)
    };
    d.draw_circle_v(point(center), radius, fill_color);
    d.draw_circle_lines_v(point(center), radius, ring_color);
    d.draw_circle_lines_v(
        point(center),
        radius * 0.65,
        Color::new(165, 190, 245, 70),
    );

    // Subtle directional chevrons so the pad clearly reads as movement.
    let arrow_off = radius * 0.78;
    let arrow_color = Color::new(210, 224, 255, 170);
    text::centered(
        d,
        "^",
        Point {
            x: center.x,
            y: center.y - arrow_off,
        },
        14,
        arrow_color,
    );
    text::centered(
        d,
        "v",
        Point {
            x: center.x,
            y: center.y + arrow_off,
        },
        14,
        arrow_color,
    );
    text::centered(
        d,
        "<",
        Point {
            x: center.x - arrow_off,
            y: center.y,
        },
        14,
        arrow_color,
    );
    text::centered(
        d,
        ">",
        Point {
            x: center.x + arrow_off,
            y: center.y,
        },
        14,
        arrow_color,
    );

    // Live movable thumb knob.
    let knob_center = Point {
        x: center.x + touch.move_knob.0 * radius * 0.62,
        y: center.y + touch.move_knob.1 * radius * 0.62,
    };
    let knob_color = if touch.move_active {
        Color::new(124, 240, 186, 220)
    } else {
        Color::new(205, 220, 255, 145)
    };
    d.draw_circle_v(point(knob_center), radius * 0.34, knob_color);
    d.draw_circle_lines_v(
        point(knob_center),
        radius * 0.34,
        Color::new(255, 255, 255, 200),
    );

    widgets::button(
        d,
        hud.primary_btn,
        duel.primary.short(),
        rgb(duel.primary.color(), 190),
    );
    widgets::button(
        d,
        hud.secondary_btn,
        duel.secondary.short(),
        rgb(duel.secondary.color(), 190),
    );
    widgets::button(d, hud.jump_btn, "JUMP", Color::new(66, 178, 120, 175));
    widgets::button(d, hud.slide_btn, "SLIDE", Color::new(78, 118, 210, 175));
}

fn draw_draft_overlay(d: &mut RaylibDrawHandle<'_>, screen: Size, state: &ArenaState) {
    d.draw_rectangle_rec(
        Rectangle::new(0.0, 0.0, screen.width, screen.height),
        theme::OVERLAY,
    );
    let layout = DraftLayout::new(screen);
    let round = state.draft.round();
    let round_title = if state.draft.is_revealing() {
        "REVEALED! TAP TO CONTINUE"
    } else {
        match round {
            DraftRound::BaseSpell => "PICK 1 OF 3: BASE SPELL (HIDDEN)",
            DraftRound::SecondarySpell => "PICK 2 OF 3: UTILITY MAGIC (HIDDEN)",
            DraftRound::BoostCard => "PICK 3 OF 3: STAT BOOST (HIDDEN)",
            DraftRound::Done => "READY",
        }
    };
    let round_accent = match round {
        DraftRound::BaseSpell => Color::new(255, 176, 72, 255),
        DraftRound::SecondarySpell => Color::new(92, 218, 255, 255),
        DraftRound::BoostCard => Color::new(96, 236, 146, 255),
        DraftRound::Done => theme::GATE_OPEN,
    };

    text::centered(
        d,
        round_title,
        Point {
            x: screen.width / 2.0,
            y: screen.height * 0.065,
        },
        text::fitted(d, round_title, 24, screen.width * 0.90),
        if state.draft.is_revealing() {
            Color::new(255, 236, 124, 255)
        } else {
            theme::TEXT
        },
    );

    let matchup = format!(
        "Capture Duel: {} vs {}",
        side_label(state.target.attacker),
        side_label(state.target.defender)
    );
    text::centered(
        d,
        &matchup,
        Point {
            x: screen.width / 2.0,
            y: screen.height * 0.115,
        },
        14,
        theme::MUTED,
    );

    let timer_w = (screen.width * 0.48).min(460.0);
    let timer_y = screen.height * 0.145;
    if state.draft.is_revealing() {
        draw_bar(
            d,
            Rect::new((screen.width - timer_w) / 2.0, timer_y, timer_w, 12.0),
            state.draft.flip_progress(),
            round_accent,
            "Card flipped",
        );
    } else {
        let ratio = (state.draft.timer() / 10.0).clamp(0.0, 1.0);
        draw_bar(
            d,
            Rect::new((screen.width - timer_w) / 2.0, timer_y, timer_w, 12.0),
            ratio,
            theme::GATE_OPEN,
            &format!("Auto-pick in {:.1}s", state.draft.timer().max(0.0)),
        );
    }

    // Show picked-card progress strip so the player sees their 3-card loadout.
    let slot_1 = state
        .draft
        .picked_primary()
        .map_or("???", |s| s.spec().short);
    let slot_2 = state
        .draft
        .picked_secondary()
        .map_or("???", |s| s.spec().short);
    let slot_3 = state
        .draft
        .picked_boost()
        .map_or("???".to_owned(), |b| format!("+{} {}", b.value, b.stat.short()));
    let loadout = format!("1: {slot_1}    |    2: {slot_2}    |    3: {slot_3}");
    text::centered(
        d,
        &loadout,
        Point {
            x: screen.width / 2.0,
            y: screen.height * 0.22,
        },
        text::fitted(d, &loadout, 15, screen.width * 0.88),
        round_accent,
    );

    let revealed = state.draft.revealed();
    let flip = state.draft.flip_progress();

    for (idx, card) in state.draft.choices().into_iter().enumerate() {
        let area = layout.cards[idx];
        let is_picked = revealed == Some(idx);
        let dimmed = revealed.is_some() && !is_picked;

        if is_picked {
            let scale_x = ((flip - 0.5).abs() * 2.0).max(0.05);
            let draw_w = area.width * scale_x;
            let draw_rect = Rect::new(area.center().x - draw_w / 2.0, area.y, draw_w, area.height);
            if flip < 0.5 {
                draw_card_back(d, draw_rect, round_accent, false, scale_x > 0.28);
            } else {
                draw_card_face(d, draw_rect, card, scale_x > 0.35);
            }
        } else {
            draw_card_back(d, area, round_accent, dimmed, true);
        }
    }

    let skip_label = if state.draft.is_revealing() {
        "Skip to Duel"
    } else {
        "Auto-pick all"
    };
    widgets::button(d, layout.skip_btn, skip_label, theme::BUTTON);
}

fn draw_card_back(
    d: &mut RaylibDrawHandle<'_>,
    area: Rect,
    accent: Color,
    dimmed: bool,
    show_text: bool,
) {
    let body = if dimmed {
        Color::new(22, 25, 42, 220)
    } else {
        Color::new(30, 36, 66, 250)
    };
    let border = if dimmed {
        Color::new(accent.r / 2, accent.g / 2, accent.b / 2, 170)
    } else {
        accent
    };
    d.draw_rectangle_rounded(rect(area), 0.12, 8, body);
    d.draw_rectangle_rounded_lines_ex(rect(area), 0.12, 8, 3.0, border);

    let inset = (area.width.min(area.height) * 0.11).clamp(6.0, 14.0);
    if area.width > inset * 2.5 {
        let inner = Rect::new(
            area.x + inset,
            area.y + inset,
            area.width - inset * 2.0,
            area.height - inset * 2.0,
        );
        d.draw_rectangle_rounded_lines_ex(
            rect(inner),
            0.1,
            6,
            1.5,
            Color::new(border.r, border.g, border.b, if dimmed { 70 } else { 145 }),
        );
    }

    if show_text {
        let center = area.center();
        let emblem_r = (area.width.min(area.height) * 0.2).clamp(14.0, 34.0);
        d.draw_circle_lines_v(
            point(Point {
                x: center.x,
                y: center.y - emblem_r * 0.2,
            }),
            emblem_r,
            Color::new(border.r, border.g, border.b, if dimmed { 80 } else { 185 }),
        );
        text::centered(
            d,
            "?",
            Point {
                x: center.x,
                y: center.y - emblem_r * 0.2,
            },
            text::fitted(d, "?", (emblem_r * 1.4) as i32, area.width * 0.7),
            if dimmed {
                Color::new(150, 158, 185, 160)
            } else {
                Color::WHITE
            },
        );
        let hint = if dimmed { "HIDDEN" } else { "TAP TO FLIP" };
        text::centered(
            d,
            hint,
            Point {
                x: center.x,
                y: area.y + area.height * 0.79,
            },
            text::fitted(d, hint, 13, area.width * 0.8),
            if dimmed {
                Color::new(120, 128, 155, 140)
            } else {
                border
            },
        );
    }
}

fn draw_card_face(d: &mut RaylibDrawHandle<'_>, area: Rect, card: DraftCard, show_text: bool) {
    let (accent, title, subtitle) = match card {
        DraftCard::Spell(spell) => {
            let spec = spell.spec();
            (rgb(spec.color, 255), spec.name.to_owned(), spec.summary)
        }
        DraftCard::Boost(stat) => (
            rgb(stat.stat.color(), 255),
            format!("+{} {}", stat.value, stat.stat.label()),
            "Boosts your stats for this capture duel.",
        ),
    };
    d.draw_rectangle_rounded(rect(area), 0.12, 8, Color::new(38, 44, 72, 255));
    d.draw_rectangle_rounded_lines_ex(rect(area), 0.12, 8, 3.5, accent);
    if !show_text {
        return;
    }
    text::centered(
        d,
        &title,
        Point {
            x: area.center().x,
            y: area.y + area.height * 0.30,
        },
        text::fitted(d, &title, 20, area.width * 0.86),
        accent,
    );
    let lines = text::wrapped(d, subtitle, 13, area.width * 0.84);
    for (li, line) in lines.iter().enumerate() {
        text::centered(
            d,
            line,
            Point {
                x: area.center().x,
                y: area.y + area.height * 0.54 + li as f32 * 18.0,
            },
            13,
            theme::TEXT,
        );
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
        "DUEL PAUSED",
        Point {
            x: screen.width / 2.0,
            y: layout.resume_btn.y - 34.0,
        },
        26,
        theme::TEXT,
    );
    widgets::button(d, layout.resume_btn, "Resume Duel", theme::BUTTON_ACTIVE);
    widgets::button(d, layout.cancel_btn, "Cancel Capture", theme::BUTTON_WARN);
}

fn draw_result_overlay(d: &mut RaylibDrawHandle<'_>, screen: Size, state: &ArenaState) {
    d.draw_rectangle_rec(
        Rectangle::new(0.0, 0.0, screen.width, screen.height),
        theme::OVERLAY,
    );
    let layout = ResultLayout::new(screen);
    let (title, detail, accent) = match state.outcome() {
        DuelOutcome::AttackerWon => (
            "CAPTURE WON!",
            format!(
                "{} takes the piece. {} will return it to its edge.",
                side_label(state.target.attacker),
                side_label(state.target.defender)
            ),
            theme::HOLE,
        ),
        DuelOutcome::DefenderWon => (
            "DEFENDER HELD!",
            format!(
                "{} held the cell. {} goes back to its start edge.",
                side_label(state.target.defender),
                side_label(state.target.attacker)
            ),
            theme::GATE_OPEN,
        ),
        DuelOutcome::Ongoing => ("DUEL COMPLETE", String::new(), theme::TEXT),
    };
    text::centered(
        d,
        title,
        Point {
            x: screen.width / 2.0,
            y: screen.height * 0.36,
        },
        32,
        accent,
    );
    text::centered(
        d,
        &detail,
        Point {
            x: screen.width / 2.0,
            y: screen.height * 0.46,
        },
        text::fitted(d, &detail, 17, screen.width * 0.88),
        theme::TEXT,
    );
    widgets::button(d, layout.continue_btn, "Return to Board", theme::BUTTON_ACTIVE);
}

fn draw_bar(d: &mut RaylibDrawHandle<'_>, area: Rect, ratio: f32, fill: Color, label: &str) {
    let clamped = ratio.clamp(0.0, 1.0);
    d.draw_rectangle_rec(rect(area), Color::new(14, 16, 28, 220));
    d.draw_rectangle_rec(
        Rectangle::new(area.x, area.y, area.width * clamped, area.height),
        fill,
    );
    text::centered(d, label, area.center(), 11, Color::WHITE);
}

fn side_label(player: Player) -> &'static str {
    match player {
        Player::O => "O",
        Player::X => "X",
    }
}

fn v3(vec: Vec3) -> Vector3 {
    Vector3::new(vec.x, vec.y, vec.z)
}

fn rgb(color: [u8; 3], alpha: u8) -> Color {
    Color::new(color[0], color[1], color[2], alpha)
}
