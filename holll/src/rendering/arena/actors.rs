// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/rendering/arena/actors.rs"
// ============================================================================

//! The defender, practice enemies and the shield.

use mid_math::f32::Vec3;
use sola_raylib::prelude::*;

use super::v3;
use crate::rendering::theme;
use crate::simulation::arena::{ArenaDuel, EnemyKind};

pub(super) fn draw(d3: &mut impl RaylibDraw3D, duel: &ArenaDuel, clock: f32) {
    for enemy in duel.enemies.iter().filter(|e| e.alive) {
        let base = if enemy.hit_flash > 0.0 {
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
        let bob = (clock * 4.0 + enemy.id as f32).sin() * 0.08;
        let torso = enemy.position + Vec3::new(0.0, 0.95 + bob, 0.0);
        let head = enemy.position + Vec3::new(0.0, 1.85 + bob, 0.0);
        d3.draw_cylinder(v3(torso), 0.42, 0.54, 1.25, 10, base);
        d3.draw_cylinder_wires(v3(torso), 0.43, 0.55, 1.25, 10, Color::new(12, 8, 20, 255));
        d3.draw_sphere(v3(head), 0.34, base);
        let ring = if enemy.is_telegraphing() {
            Color::new(255, 238, 70, 255)
        } else {
            base.alpha(0.7)
        };
        d3.draw_circle_3D(
            v3(enemy.position + Vec3::new(0.0, 0.14, 0.0)),
            0.78,
            Vector3::new(1.0, 0.0, 0.0),
            90.0,
            ring,
        );
        if enemy.is_telegraphing() {
            d3.draw_sphere(
                v3(head + Vec3::new(0.0, 0.65, 0.0)),
                0.22 + (clock * 18.0).sin().abs() * 0.1,
                Color::new(255, 240, 96, 255),
            );
        }
    }
    if duel.shield > 0.0 {
        for lift in [0.2, 1.0, 1.8] {
            d3.draw_circle_3D(
                v3(duel.runner.position() + Vec3::new(0.0, lift, 0.0)),
                1.4,
                Vector3::new(1.0, 0.0, 0.0),
                90.0,
                Color::new(86, 168, 255, 200),
            );
        }
    }
}
