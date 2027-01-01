// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/combat/enemies.rs"
// ============================================================================

//! The defender and practice waves: chase, strafe, wind up and fire.

use mid_math::f32::Vec3;

use super::{ActiveProjectile, ArenaDuel, Enemy, EnemyKind, ENEMY_RADIUS};
use crate::simulation::arena::spells::SpellId;
use crate::simulation::arena::tuning::{ENEMY_ATTACK_CAP, ENEMY_SIGHT};

impl ArenaDuel {
    pub(super) fn update_enemies(&mut self, dt: f32) {
        let player_pos = self.runner.position();
        let mut active_attackers = self.enemies.iter().filter(|e| e.is_telegraphing()).count();
        let mut shots = Vec::new();

        for idx in 0..self.enemies.len() {
            let mut enemy = self.enemies[idx];
            if !enemy.alive {
                continue;
            }
            enemy.hit_flash = (enemy.hit_flash - dt).max(0.0);
            enemy.attack_cooldown = (enemy.attack_cooldown - dt).max(0.0);
            let slow = if enemy.chill_timer > 0.0 {
                enemy.chill_timer = (enemy.chill_timer - dt).max(0.0);
                0.45
            } else {
                1.0
            };

            let to_player = player_pos - enemy.position;
            let flat = Vec3::new(to_player.x, 0.0, to_player.z);
            let dist = flat.length();
            let dir = flat.normalize_or_zero();
            let right = Vec3::new(-dir.z, 0.0, dir.x);
            let move_speed = enemy.kind.speed() * slow;

            let desired = match enemy.kind {
                EnemyKind::Striker => {
                    if dist > 8.0 {
                        dir * move_speed
                    } else {
                        right * (move_speed * 0.65 * enemy.strafe_sign)
                    }
                }
                EnemyKind::Sentinel => right * (move_speed * 0.45 * enemy.strafe_sign),
                EnemyKind::Flanker => {
                    let orbit = right * (move_speed * 0.9 * enemy.strafe_sign);
                    if dist > 11.0 {
                        dir * (move_speed * 0.65) + orbit * 0.6
                    } else {
                        orbit
                    }
                }
            };

            enemy.velocity.x = enemy.velocity.x * 0.85 + desired.x * 0.15;
            enemy.velocity.z = enemy.velocity.z * 0.85 + desired.z * 0.15;
            enemy.velocity.y -= 20.0 * dt;
            enemy.position += enemy.velocity * dt;

            // Knock-ups fall back to the home platform.
            if enemy.position.y < enemy.anchor.y {
                enemy.position.y = enemy.anchor.y;
                enemy.velocity.y = 0.0;
            }
            // Never walk off the home platform into the abyss.
            let home = self.arena.homes[1];
            let (low_x, high_x) = (home.min.x + ENEMY_RADIUS, home.max.x - ENEMY_RADIUS);
            if enemy.position.x < low_x || enemy.position.x > high_x {
                enemy.position.x = enemy.position.x.clamp(low_x, high_x);
                enemy.velocity.x = -enemy.velocity.x;
                enemy.strafe_sign *= -1.0;
            }
            let (low_z, high_z) = (home.min.z + ENEMY_RADIUS, home.max.z - ENEMY_RADIUS);
            if enemy.position.z < low_z || enemy.position.z > high_z {
                enemy.position.z = enemy.position.z.clamp(low_z, high_z);
                enemy.velocity.z = -enemy.velocity.z;
            }

            if enemy.windup > 0.0 {
                enemy.windup -= dt;
                if enemy.windup <= 0.0 {
                    let aim = (player_pos + Vec3::new(0.0, 1.1, 0.0) - enemy.center())
                        .normalize_or_zero();
                    shots.push(ActiveProjectile {
                        spell: SpellId::Fireball,
                        from_player: false,
                        position: enemy.center() + aim * 0.9,
                        velocity: aim * 26.0,
                        radius: 0.34,
                        damage: enemy.kind.damage(),
                        ttl: 4.0,
                        age: 0.0,
                        returning: false,
                        shard: false,
                        color: [255, 72, 110],
                        pierce_left: 0,
                    });
                    enemy.attack_cooldown = match enemy.kind {
                        EnemyKind::Striker => 2.1,
                        EnemyKind::Sentinel => 2.8,
                        EnemyKind::Flanker => 1.8,
                    };
                }
            } else if enemy.attack_cooldown <= 0.0
                && dist < ENEMY_SIGHT
                && active_attackers < ENEMY_ATTACK_CAP
            {
                enemy.windup = 0.65;
                active_attackers += 1;
            }

            self.enemies[idx] = enemy;
        }

        self.projectiles.extend(shots);
    }

    pub(super) fn spawn_defender(&mut self) {
        self.enemies.clear();
        let pos = self.home_spot(Vec3::ZERO);
        let id = self.next_enemy_id;
        self.next_enemy_id += 1;
        let max_hp = 120.0;
        self.enemies.push(Enemy {
            id,
            kind: EnemyKind::Striker,
            position: pos,
            velocity: Vec3::ZERO,
            hp: max_hp,
            max_hp,
            chill_timer: 0.0,
            windup: 0.0,
            attack_cooldown: 1.2,
            hit_flash: 0.0,
            strafe_sign: 1.0,
            alive: true,
            anchor: pos,
        });
    }

    pub(super) fn spawn_wave(&mut self) {
        self.enemies.clear();
        let layouts = [
            (EnemyKind::Striker, Vec3::new(-4.0, 0.0, 0.0)),
            (EnemyKind::Sentinel, Vec3::new(0.0, 0.0, 2.5)),
            (EnemyKind::Flanker, Vec3::new(4.2, 0.0, -1.0)),
        ];
        let bonus_hp = (self.wave.saturating_sub(1)) as f32 * 20.0;
        for (idx, (kind, offset)) in layouts.into_iter().enumerate() {
            let pos = self.home_spot(offset);
            let max_hp = kind.max_hp() + bonus_hp;
            let id = self.next_enemy_id;
            self.next_enemy_id += 1;
            self.enemies.push(Enemy {
                id,
                kind,
                position: pos,
                velocity: Vec3::ZERO,
                hp: max_hp,
                max_hp,
                chill_timer: 0.0,
                windup: 0.0,
                attack_cooldown: 1.4 + idx as f32 * 0.6,
                hit_flash: 0.0,
                strafe_sign: if idx % 2 == 0 { 1.0 } else { -1.0 },
                alive: true,
                anchor: pos,
            });
        }
    }

    /// A point on top of the defender's home platform, `offset` from its middle.
    fn home_spot(&self, offset: Vec3) -> Vec3 {
        let home = self.arena.homes[1];
        let mid = home.center();
        Vec3::new(mid.x + offset.x, home.max.y.min(100.0), mid.z + offset.z)
    }
}
