// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/combat/casting.rs"
// ============================================================================

//! Turning a button press into a spell, or a punch while the hands burn.

use mid_math::f32::Vec3;

use super::{ActiveProjectile, ArenaDuel, SimEvent};
use crate::simulation::arena::spells::{SpellId, SpellSlot, SpellSpec};
use crate::simulation::arena::tuning::{MAGMA_TIME, PUNCH_COOLDOWN, PUNCH_RANGE};

impl ArenaDuel {
    /// Casts `spell` if it is ready and there is mana. A punch counts as no cast.
    pub fn try_cast(&mut self, spell: SpellId, events: &mut Vec<SimEvent>) -> bool {
        if spell == SpellId::MagmaHands && self.magma_timer > 0.0 {
            self.punch(events);
            return false;
        }
        let spec = spell.spec();
        let cooling = match spec.slot {
            SpellSlot::Primary => self.primary_cd,
            SpellSlot::Secondary => self.secondary_cd,
        };
        if cooling > 0.0 || self.mana < spec.mana {
            return false;
        }
        let damage = spec.damage * self.bonuses.derive().damage_mult;
        let origin = self.eye_position();
        let dir = self.look_direction();
        if spell == SpellId::ForcePull {
            // Nothing is spent unless there is something to pull.
            let Some(target) = self.pull_target(origin, dir) else {
                self.secondary_cd = 0.3;
                self.set_banner("NO TARGET", 0.6);
                events.push(SimEvent::PullMissed);
                return false;
            };
            self.spend(&spec);
            self.start_force_pull(target, damage, events);
            return true;
        }
        self.spend(&spec);
        let right = dir.cross(Vec3::Y).normalize_or_zero();
        match spell {
            SpellId::Fireball | SpellId::GlassBall => self.launch(&spec, origin, dir, damage, 0),
            SpellId::WindSlice => self.launch(&spec, origin, dir, damage, 3),
            SpellId::LightAxe => self.launch(&spec, origin, dir, damage, 4),
            SpellId::LightningBird => {
                self.launch(&spec, origin + Vec3::new(0.0, 0.35, 0.0), dir, damage, 0);
            }
            SpellId::TripleLight => {
                for offset in [-0.14f32, 0.0, 0.14] {
                    let spread = (dir + right * offset).normalize_or_zero();
                    self.launch(&spec, origin, spread, damage, 0);
                }
            }
            SpellId::ElectricZap => self.cast_electric_zap(origin, dir, spec.range, damage, events),
            SpellId::AntimatterBeam => {
                self.cast_antimatter_beam(origin, dir, spec.range, damage, events);
            }
            SpellId::RingOfIce => self.cast_ring_of_ice(spec.radius, damage, events),
            SpellId::ForceShield => self.cast_force_shield(spec.duration),
            SpellId::WindGeyser => self.cast_wind_geyser(spec.radius, damage, events),
            SpellId::StoneWall => self.cast_stone_wall(),
            SpellId::GlassPlatform => self.cast_glass_platform(),
            SpellId::BigWaterBall => self.cast_water_orb(origin, dir),
            SpellId::MagmaHands => {
                self.magma_timer = MAGMA_TIME;
                self.secondary_cd = 0.0;
                self.punch_cd = PUNCH_COOLDOWN;
                self.set_banner("MAGMA HANDS", 0.9);
            }
            SpellId::ForcePull => {}
        }
        true
    }

    fn spend(&mut self, spec: &SpellSpec) {
        self.mana -= spec.mana;
        match spec.slot {
            SpellSlot::Primary => self.primary_cd = spec.cooldown,
            SpellSlot::Secondary => self.secondary_cd = spec.cooldown,
        }
    }

    fn launch(&mut self, spec: &SpellSpec, origin: Vec3, dir: Vec3, damage: f32, pierce: u8) {
        self.projectiles.push(ActiveProjectile {
            spell: spec.id,
            from_player: true,
            position: origin + dir * 1.1,
            velocity: dir * spec.speed,
            radius: spec.radius,
            damage,
            ttl: spec.duration,
            age: 0.0,
            returning: false,
            shard: false,
            color: spec.color,
            pierce_left: pierce,
        });
    }

    /// A magma fist: hits foes and cover just ahead, alternating arms.
    fn punch(&mut self, events: &mut Vec<SimEvent>) {
        if self.punch_cd > 0.0 {
            return;
        }
        self.punch_cd = PUNCH_COOLDOWN;
        let left = self.next_punch_left;
        self.next_punch_left = !left;
        events.push(SimEvent::Punch { left });

        let damage = SpellId::MagmaHands.spec().damage * self.bonuses.derive().damage_mult;
        let eye = self.eye_position();
        let dir = self.look_direction();
        let flat = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
        for idx in 0..self.enemies.len() {
            let enemy = self.enemies[idx];
            if !enemy.alive {
                continue;
            }
            let gap = enemy.center() - eye;
            let ahead = Vec3::new(gap.x, 0.0, gap.z).normalize_or_zero().dot(flat);
            if gap.length() <= PUNCH_RANGE && ahead > 0.6 {
                self.damage_enemy(idx, damage, flat * 9.0 + Vec3::new(0.0, 4.0, 0.0), events);
            }
        }
        if let Some((block, _)) = self.arena.raycast(eye, dir, PUNCH_RANGE) {
            self.damage_arena_cover(block, damage, events);
        }
    }
}
