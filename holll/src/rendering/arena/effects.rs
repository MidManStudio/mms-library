// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/rendering/arena/effects.rs"
// ============================================================================

//! Spell bolts, beams, bursts and the pull line. Things from the player's own
//! hand start at the hand and ease onto their true path.

use mid_math::f32::Vec3;
use sola_raylib::prelude::*;

use super::overlays::rgb;
use super::v3;
use crate::anim::Hands;
use crate::simulation::arena::{ActiveProjectile, ArenaDuel, EffectKind, SpellId};

/// Where a bolt is drawn: near the fingertip at first, then on its own path.
fn shown(proj: &ActiveProjectile, duel: &ArenaDuel, hands: &Hands) -> Vec3 {
    if !proj.from_player || proj.shard {
        return proj.position;
    }
    let muzzle = duel.eye_position() + duel.look_direction() * 1.1;
    let offset = hands.fingertip() - muzzle;
    proj.position + offset * (-proj.age / 0.08).exp()
}

pub(super) fn draw(d3: &mut impl RaylibDraw3D, duel: &ArenaDuel, hands: &Hands, clock: f32) {
    for proj in &duel.projectiles {
        let color = rgb(proj.color, 255);
        let at = shown(proj, duel, hands);
        let back = proj.velocity.normalize_or_zero();
        match proj.spell {
            SpellId::LightAxe => {
                let spin = (clock * 12.0).sin().abs();
                d3.draw_cube_v(v3(at), Vector3::new(0.9, 0.2 + spin * 0.4, 0.35), color);
            }
            SpellId::WindSlice => {
                d3.draw_cube_v(v3(at), Vector3::new(1.8, 0.2, 0.55), color);
            }
            _ => {
                // Small at the muzzle, full size once clear of the hand.
                let radius = proj.radius.min(0.04 + proj.age * 1.1);
                d3.draw_sphere(v3(at), radius, color);
                d3.draw_sphere(v3(at), radius * 0.5, Color::new(255, 244, 210, 255));
                // A short fading trail.
                for (i, fade) in [0.6, 0.4, 0.22].into_iter().enumerate() {
                    let tail = at - back * radius * 1.6 * (i as f32 + 1.0);
                    d3.draw_sphere(v3(tail), radius * (0.8 - i as f32 * 0.2), color.alpha(fade));
                }
            }
        }
    }

    for beam in &duel.beams {
        let alpha = ((beam.ttl / beam.max_ttl).clamp(0.0, 1.0) * 255.0) as u8;
        let color = rgb(beam.color, alpha);
        let start = hands.fingertip();
        d3.draw_cylinder_ex(
            v3(start),
            v3(beam.end),
            beam.radius * 0.35,
            beam.radius,
            8,
            color,
        );
    }

    for effect in &duel.effects {
        let progress = 1.0 - (effect.ttl / effect.max_ttl).clamp(0.0, 1.0);
        let color = rgb(effect.color, ((1.0 - progress) * 220.0) as u8);
        match effect.kind {
            EffectKind::RingOfIce => {
                for wave in [0.0, 0.18] {
                    d3.draw_circle_3D(
                        v3(effect.position + Vec3::new(0.0, wave, 0.0)),
                        effect.radius * (0.2 + progress * 0.9),
                        Vector3::new(1.0, 0.0, 0.0),
                        90.0,
                        color,
                    );
                }
            }
            EffectKind::WindGeyser => {
                d3.draw_cylinder(
                    v3(effect.position + Vec3::new(0.0, 3.0, 0.0)),
                    effect.radius * 0.6,
                    effect.radius * 0.3,
                    6.0,
                    12,
                    color.alpha(0.3 * (1.0 - progress)),
                );
            }
            EffectKind::Explosion | EffectKind::GlassShatter => {
                d3.draw_sphere(
                    v3(effect.position),
                    effect.radius * (0.3 + progress * 0.7),
                    color,
                );
            }
        }
    }

    if let Some(pull) = duel.force_pull {
        let start = hands.palm(true);
        for wobble in [-0.03, 0.0, 0.03] {
            let mid = start.lerp(pull.target_point, 0.5)
                + Vec3::new(wobble, (clock * 30.0 + wobble * 90.0).sin() * 0.12, 0.0);
            d3.draw_line_3D(v3(start), v3(mid), Color::new(190, 150, 255, 255));
            d3.draw_line_3D(
                v3(mid),
                v3(pull.target_point),
                Color::new(150, 110, 255, 255),
            );
        }
        d3.draw_sphere(v3(pull.target_point), 0.18, Color::new(214, 190, 255, 220));
    }
}
