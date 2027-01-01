// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/combat/utility.rs"
// ============================================================================

//! Spells that change the arena or the caster rather than firing something.

use mid_math::f32::Vec3;

use super::{ActiveEffect, ArenaDuel, EffectKind, SimEvent};
use crate::simulation::arena::spells::SpellId;
use crate::simulation::arena::tuning::{
    FORCE_SHIELD_ABSORB, GLASS_PLATFORM_HP, GLASS_PLATFORM_TTL, ICE_PATCH_TIME, STONE_WALL_HP,
    STONE_WALL_TTL, WATER_ORB_RADIUS, WATER_ORB_TIME,
};
use crate::simulation::arena::world::{Aabb, Block, BlockKind, IcePatch, WaterOrb};

impl ArenaDuel {
    fn effect(&mut self, kind: EffectKind, position: Vec3, radius: f32, ttl: f32, spell: SpellId) {
        self.effects.push(ActiveEffect {
            kind,
            position,
            radius,
            ttl,
            max_ttl: ttl,
            color: spell.color(),
        });
    }

    /// Chills and throws back foes, and leaves a sheet of ice to slide on.
    pub(super) fn cast_ring_of_ice(
        &mut self,
        radius: f32,
        damage: f32,
        events: &mut Vec<SimEvent>,
    ) {
        let feet = self.runner.position();
        let spot = feet + Vec3::new(0.0, 0.35, 0.0);
        self.effect(EffectKind::RingOfIce, spot, radius, 0.9, SpellId::RingOfIce);
        self.arena.patches.push(IcePatch {
            center: feet,
            radius,
            ttl: ICE_PATCH_TIME,
        });
        for idx in 0..self.enemies.len() {
            if !self.enemies[idx].alive {
                continue;
            }
            let delta = self.enemies[idx].position - feet;
            if delta.length() <= radius {
                let away = Vec3::new(delta.x, 0.0, delta.z).normalize_or_zero();
                self.enemies[idx].chill_timer = 3.2;
                self.damage_enemy(idx, damage, away * 12.0 + Vec3::new(0.0, 4.0, 0.0), events);
            }
        }
    }

    pub(super) fn cast_force_shield(&mut self, seconds: f32) {
        self.shield = FORCE_SHIELD_ABSORB;
        self.shield_timer = seconds;
        self.set_banner("SHIELD UP", 1.2);
    }

    pub(super) fn cast_wind_geyser(
        &mut self,
        radius: f32,
        damage: f32,
        events: &mut Vec<SimEvent>,
    ) {
        let pos = self.runner.position();
        self.runner.add_impulse(Vec3::new(0.0, 15.5, 0.0));
        self.effect(
            EffectKind::WindGeyser,
            pos,
            radius,
            0.75,
            SpellId::WindGeyser,
        );
        for idx in 0..self.enemies.len() {
            if self.enemies[idx].alive && self.enemies[idx].position.distance(pos) <= radius {
                self.damage_enemy(idx, damage, Vec3::new(0.0, 14.0, 0.0), events);
            }
        }
    }

    /// A still ball of water ahead, or where the player aims down at the floor.
    pub(super) fn cast_water_orb(&mut self, origin: Vec3, dir: Vec3) {
        let feet = self.runner.position();
        let flat = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
        let mut center = feet + flat * 6.0 + Vec3::new(0.0, 1.6, 0.0);
        if self.pitch < -0.3 {
            if let Some((_, dist)) = self.arena.raycast(origin, dir, 14.0) {
                center = origin + dir * dist + Vec3::new(0.0, 1.7, 0.0);
            }
        }
        // Only one orb at a time.
        self.arena.orbs.clear();
        self.arena.orbs.push(WaterOrb {
            center,
            radius: WATER_ORB_RADIUS,
            ttl: WATER_ORB_TIME,
        });
        self.set_banner("WATER BALL", 0.9);
    }

    pub(super) fn cast_stone_wall(&mut self) {
        let (sin, cos) = self.yaw.sin_cos();
        let fwd = Vec3::new(sin, 0.0, cos);
        let center = self.runner.position() + fwd * 4.5;
        let (half_w, half_d) = if fwd.x.abs() > fwd.z.abs() {
            (0.45, 2.4)
        } else {
            (2.4, 0.45)
        };
        let bounds = Aabb::new(
            Vec3::new(center.x - half_w, center.y, center.z - half_d),
            Vec3::new(center.x + half_w, center.y + 2.8, center.z + half_d),
        );
        self.arena.add_temporary_block(Block::temporary(
            BlockKind::Cover,
            bounds,
            STONE_WALL_HP,
            STONE_WALL_TTL,
        ));
        self.set_banner("STONE WALL", 0.9);
    }

    pub(super) fn cast_glass_platform(&mut self) {
        let (sin, cos) = self.yaw.sin_cos();
        let fwd = Vec3::new(sin, 0.0, cos);
        let pos = self.runner.position() + fwd * 3.0;
        let top = self.runner.position().y - 0.1;
        let bounds = Aabb::new(
            Vec3::new(pos.x - 2.3, top - 0.35, pos.z - 2.3),
            Vec3::new(pos.x + 2.3, top, pos.z + 2.3),
        );
        self.arena.add_temporary_block(Block::temporary(
            BlockKind::GlassPlatform,
            bounds,
            GLASS_PLATFORM_HP,
            GLASS_PLATFORM_TTL,
        ));
        self.set_banner("GLASS PLATFORM", 0.9);
    }
}
