// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/combat/beams.rs"
// ============================================================================

//! Instant spells that draw a beam: Electric Zap and the Antimatter Beam.

use mid_math::f32::Vec3;

use super::{ActiveBeam, ArenaDuel, SimEvent};
use crate::simulation::arena::spells::SpellId;

impl ArenaDuel {
    pub(super) fn cast_electric_zap(
        &mut self,
        origin: Vec3,
        dir: Vec3,
        range: f32,
        damage: f32,
        events: &mut Vec<SimEvent>,
    ) {
        let color = SpellId::ElectricZap.color();
        let mut end = origin + dir * range;
        if let Some((block_idx, dist)) = self.arena.raycast(origin, dir, range) {
            end = origin + dir * dist;
            if self.damage_arena_cover(block_idx, damage * 0.5, events) {
                self.set_banner("COVER SHATTERED", 1.1);
            }
        }
        let hit_enemy = self.raycast_enemy(origin, dir, range);
        if let Some((enemy_idx, dist)) = hit_enemy {
            if dist <= origin.distance(end) {
                end = self.enemies[enemy_idx].center();
                let hit_id = self.enemies[enemy_idx].id;
                self.damage_enemy(enemy_idx, damage, dir * 4.0, events);
                // Chain to one nearby enemy.
                if let Some(chain_idx) = self.nearest_enemy_except(end, 11.0, hit_id) {
                    let chain_end = self.enemies[chain_idx].center();
                    self.beams.push(ActiveBeam {
                        start: end,
                        end: chain_end,
                        radius: 0.08,
                        color,
                        ttl: 0.2,
                        max_ttl: 0.2,
                    });
                    self.damage_enemy(chain_idx, damage * 0.65, Vec3::ZERO, events);
                }
            }
        }
        self.beams.push(ActiveBeam {
            start: origin + dir * 0.7,
            end,
            radius: 0.1,
            color,
            ttl: 0.18,
            max_ttl: 0.18,
        });
    }

    pub(super) fn cast_antimatter_beam(
        &mut self,
        origin: Vec3,
        dir: Vec3,
        range: f32,
        damage: f32,
        events: &mut Vec<SimEvent>,
    ) {
        let color = SpellId::AntimatterBeam.color();
        let end = origin + dir * range;
        self.beams.push(ActiveBeam {
            start: origin + dir * 0.8,
            end,
            radius: 0.24,
            color,
            ttl: 0.26,
            max_ttl: 0.26,
        });
        for idx in 0..self.arena.blocks.len() {
            let block = self.arena.blocks[idx];
            if block.is_solid()
                && block.is_breakable()
                && block.bounds.ray_intersect(origin, dir, range).is_some()
            {
                let _ = self.damage_arena_cover(idx, damage * 0.9, events);
            }
        }
        for idx in 0..self.enemies.len() {
            if self.enemies[idx].alive
                && self.enemies[idx]
                    .bounds()
                    .ray_intersect(origin, dir, range)
                    .is_some()
            {
                self.damage_enemy(idx, damage, dir * 10.0, events);
            }
        }
    }

    pub(super) fn update_beams_and_effects(&mut self, dt: f32) {
        for beam in &mut self.beams {
            beam.ttl -= dt;
        }
        self.beams.retain(|b| b.ttl > 0.0);
        for effect in &mut self.effects {
            effect.ttl -= dt;
        }
        self.effects.retain(|e| e.ttl > 0.0);
    }
}
