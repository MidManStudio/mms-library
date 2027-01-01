// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/combat/projectiles.rs"
// ============================================================================

//! Spell bolts in flight, yours and theirs.

use mid_math::f32::Vec3;

use super::{ActiveEffect, ActiveProjectile, ArenaDuel, EffectKind, SimEvent};
use crate::simulation::arena::spells::SpellId;
use crate::simulation::arena::world::Aabb;

impl ArenaDuel {
    pub(super) fn update_projectiles(&mut self, dt: f32, events: &mut Vec<SimEvent>) {
        let mut spawned = Vec::new();
        let mut keep = Vec::with_capacity(self.projectiles.len());
        let player_eye = self.eye_position();

        for mut proj in std::mem::take(&mut self.projectiles) {
            proj.ttl -= dt;
            proj.age += dt;
            if proj.ttl <= 0.0 {
                continue;
            }
            if proj.spell == SpellId::LightAxe && proj.from_player && proj.age > 0.42 {
                proj.returning = true;
            }
            if proj.returning {
                let back = (player_eye - proj.position).normalize_or_zero();
                proj.velocity = back * 34.0;
                if proj.position.distance(player_eye) < 1.2 {
                    continue;
                }
            }
            if proj.spell == SpellId::LightningBird && proj.from_player {
                if let Some(target_idx) = self.nearest_enemy_except(proj.position, 28.0, 0) {
                    let target = self.enemies[target_idx].center();
                    let desired = (target - proj.position).normalize_or_zero() * 26.0;
                    proj.velocity = proj.velocity * 0.88 + desired * 0.12;
                }
            }
            proj.position += proj.velocity * dt;

            let hit_block = self
                .arena
                .blocks
                .iter()
                .enumerate()
                .find(|(_, block)| {
                    block.is_solid()
                        && block.bounds.overlaps(&Aabb::new(
                            proj.position - Vec3::new(proj.radius, proj.radius, proj.radius),
                            proj.position + Vec3::new(proj.radius, proj.radius, proj.radius),
                        ))
                })
                .map(|(idx, _)| idx);

            if let Some(block_idx) = hit_block {
                if proj.from_player {
                    let _ = self.damage_arena_cover(block_idx, proj.damage, events);
                    if proj.spell == SpellId::Fireball {
                        self.effects.push(ActiveEffect {
                            kind: EffectKind::Explosion,
                            position: proj.position,
                            radius: 3.4,
                            ttl: 0.42,
                            max_ttl: 0.42,
                            color: proj.color,
                        });
                        self.splash_enemies(proj.position, 3.4, proj.damage * 0.6, events);
                    } else if proj.spell == SpellId::GlassBall && !proj.shard {
                        spawn_glass_shards(&proj, &mut spawned);
                        self.effects.push(ActiveEffect {
                            kind: EffectKind::GlassShatter,
                            position: proj.position,
                            radius: 2.0,
                            ttl: 0.35,
                            max_ttl: 0.35,
                            color: proj.color,
                        });
                    }
                    if proj.spell == SpellId::LightAxe && !proj.returning {
                        proj.returning = true;
                        keep.push(proj);
                    }
                }
                continue;
            }

            if proj.from_player {
                let mut consumed = false;
                for idx in 0..self.enemies.len() {
                    if !self.enemies[idx].alive {
                        continue;
                    }
                    if self.enemies[idx].center().distance(proj.position) <= proj.radius + 0.85 {
                        let push = proj.velocity.normalize_or_zero()
                            * if proj.spell == SpellId::BigWaterBall {
                                18.0
                            } else {
                                6.0
                            };
                        self.damage_enemy(idx, proj.damage, push, events);
                        if proj.spell == SpellId::Fireball {
                            self.effects.push(ActiveEffect {
                                kind: EffectKind::Explosion,
                                position: proj.position,
                                radius: 3.4,
                                ttl: 0.42,
                                max_ttl: 0.42,
                                color: proj.color,
                            });
                            self.splash_enemies(proj.position, 3.4, proj.damage * 0.55, events);
                        } else if proj.spell == SpellId::GlassBall && !proj.shard {
                            spawn_glass_shards(&proj, &mut spawned);
                            self.effects.push(ActiveEffect {
                                kind: EffectKind::GlassShatter,
                                position: proj.position,
                                radius: 2.0,
                                ttl: 0.35,
                                max_ttl: 0.35,
                                color: proj.color,
                            });
                        }
                        if proj.pierce_left > 0 {
                            proj.pierce_left -= 1;
                        } else {
                            consumed = true;
                            break;
                        }
                    }
                }
                if !consumed {
                    keep.push(proj);
                }
            } else if proj.position.distance(player_eye) <= proj.radius + 0.7 {
                self.damage_player(proj.damage, events);
            } else {
                keep.push(proj);
            }
        }
        keep.extend(spawned);
        self.projectiles = keep;
    }
}

fn spawn_glass_shards(origin: &ActiveProjectile, out: &mut Vec<ActiveProjectile>) {
    let base = origin.velocity.normalize_or_zero();
    let dirs = [
        Vec3::new(1.0, 0.2, 0.0),
        Vec3::new(-1.0, 0.2, 0.0),
        Vec3::new(0.0, 0.35, 1.0),
        Vec3::new(0.0, 0.35, -1.0),
        Vec3::new(0.7, -0.1, 0.7),
        Vec3::new(-0.7, -0.1, -0.7),
    ];
    for d in dirs {
        let dir = (d + base * 0.35).normalize_or_zero();
        out.push(ActiveProjectile {
            spell: SpellId::GlassBall,
            from_player: true,
            position: origin.position,
            velocity: dir * 24.0,
            radius: 0.16,
            damage: origin.damage * 0.45,
            ttl: 0.65,
            age: 0.0,
            returning: false,
            shard: true,
            color: origin.color,
            pierce_left: 0,
        });
    }
}
