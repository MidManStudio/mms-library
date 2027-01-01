// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/combat/damage.rs"
// ============================================================================

//! Hurting covers, enemies and the player, and finding who was hit.

use mid_math::f32::Vec3;

use super::{ActiveEffect, ArenaDuel, DuelOutcome, EffectKind, SimEvent, PLAYER_START_YAW};

impl ArenaDuel {
    pub(super) fn damage_arena_cover(
        &mut self,
        index: usize,
        damage: f32,
        events: &mut Vec<SimEvent>,
    ) -> bool {
        let was_breakable = self
            .arena
            .blocks
            .get(index)
            .is_some_and(|b| b.is_solid() && b.is_breakable());
        if !was_breakable {
            return false;
        }
        let shattered = self.arena.damage_cover(index, damage);
        if shattered {
            self.covers_broken += 1;
            events.push(SimEvent::CoverShattered);
            if let Some(block) = self.arena.blocks.get(index) {
                self.effects.push(ActiveEffect {
                    kind: EffectKind::GlassShatter,
                    position: block.bounds.center(),
                    radius: 2.0,
                    ttl: 0.35,
                    max_ttl: 0.35,
                    color: [220, 190, 130],
                });
            }
        } else {
            events.push(SimEvent::CoverCracked);
        }
        shattered
    }

    pub(super) fn damage_enemy(
        &mut self,
        index: usize,
        damage: f32,
        knockback: Vec3,
        events: &mut Vec<SimEvent>,
    ) {
        let Some(enemy) = self.enemies.get_mut(index) else {
            return;
        };
        if !enemy.alive {
            return;
        }
        enemy.hp = (enemy.hp - damage).max(0.0);
        enemy.velocity += knockback;
        enemy.hit_flash = 0.16;
        self.hit_marker = 0.14;
        events.push(SimEvent::EnemyHit(enemy.id));
        if enemy.hp <= 0.0 {
            enemy.alive = false;
            self.kills += 1;
            events.push(SimEvent::EnemyDefeated(enemy.id));
            self.set_banner("KO!", 0.9);
        }
    }

    pub(super) fn splash_enemies(
        &mut self,
        center: Vec3,
        radius: f32,
        damage: f32,
        events: &mut Vec<SimEvent>,
    ) {
        for idx in 0..self.enemies.len() {
            if self.enemies[idx].alive && self.enemies[idx].center().distance(center) <= radius {
                let away = (self.enemies[idx].center() - center).normalize_or_zero();
                self.damage_enemy(idx, damage, away * 7.0, events);
            }
        }
    }

    pub(super) fn damage_player(&mut self, damage: f32, events: &mut Vec<SimEvent>) {
        let mut remaining = damage;
        if self.shield > 0.0 {
            let absorbed = self.shield.min(remaining);
            self.shield -= absorbed;
            remaining -= absorbed;
        }
        if remaining > 0.0 {
            self.health = (self.health - remaining).max(0.0);
            self.player_flash = 0.25;
            events.push(SimEvent::PlayerDamaged);
            if self.health <= 0.0 {
                if self.capture_mode {
                    self.outcome = DuelOutcome::DefenderWon;
                    self.set_banner("DEFENDER HELD!", 2.0);
                } else {
                    self.respawn_player();
                    events.push(SimEvent::PlayerRespawned);
                }
            }
        }
    }

    pub(super) fn respawn_player(&mut self) {
        self.runner.reset(self.arena.spawns[0]);
        self.yaw = PLAYER_START_YAW;
        self.pitch = 0.0;
        self.health = self.max_health;
        self.mana = self.max_mana;
        self.shield = 0.0;
        self.shield_timer = 0.0;
        self.force_pull = None;
        self.set_banner("RESPAWNED", 1.1);
    }

    pub(super) fn raycast_enemy(
        &self,
        origin: Vec3,
        dir: Vec3,
        max_dist: f32,
    ) -> Option<(usize, f32)> {
        let mut best: Option<(usize, f32)> = None;
        for (idx, enemy) in self.enemies.iter().enumerate() {
            if !enemy.alive {
                continue;
            }
            if let Some(dist) = enemy.bounds().ray_intersect(origin, dir, max_dist) {
                if best.is_none_or(|(_, best_dist)| dist < best_dist) {
                    best = Some((idx, dist));
                }
            }
        }
        best
    }

    pub(super) fn nearest_enemy_except(
        &self,
        from: Vec3,
        max_dist: f32,
        exclude_id: u32,
    ) -> Option<usize> {
        let mut best: Option<(usize, f32)> = None;
        for (idx, enemy) in self.enemies.iter().enumerate() {
            if !enemy.alive || enemy.id == exclude_id {
                continue;
            }
            let dist = enemy.center().distance(from);
            if dist <= max_dist && best.is_none_or(|(_, best_dist)| dist < best_dist) {
                best = Some((idx, dist));
            }
        }
        best.map(|(idx, _)| idx)
    }
}
