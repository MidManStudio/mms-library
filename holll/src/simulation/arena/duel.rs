// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/duel.rs"
// ============================================================================

//! Raylib-free 3D arena practice and duel simulation: player movement, all 16
//! spells, breakable covers, force-pull grapple/tether, and three enemy
//! archetypes with attack telegraphs.

use super::aabb::Aabb;
use super::cards::{StatBonuses, StatCard};
use super::level::{Arena, Block, BlockKind};
use super::runner::{MoveEvent, MoveInput, Runner};
use super::spells::{SpellId, SpellSlot};
use super::tuning::{
    ENEMY_ATTACK_CAP, FORCE_PULL_RANGE, FORCE_PULL_SPEED, FORCE_SHIELD_ABSORB, GLASS_PLATFORM_HP,
    GLASS_PLATFORM_TTL, MANA_REGEN_PER_SEC, MAX_PITCH, STONE_WALL_HP, STONE_WALL_TTL, TICK,
};
use super::vec3::Vec3;
use crate::simulation::board::Player;

const PLAYER_START_YAW: f32 = 0.0;
const ENEMY_HEIGHT: f32 = 1.9;
const ENEMY_RADIUS: f32 = 0.65;
const WAVE_RESPAWN_DELAY: f32 = 2.5;

/// Input consumed by one tick of the arena simulation.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DuelInput {
    pub forward: f32,
    pub strafe: f32,
    pub yaw_delta: f32,
    pub pitch_delta: f32,
    pub jump: bool,
    pub slide: bool,
    pub cast_primary: bool,
    pub cast_secondary: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnemyKind {
    Striker,
    Sentinel,
    Flanker,
}

impl EnemyKind {
    pub const fn max_hp(self) -> f32 {
        match self {
            EnemyKind::Striker => 90.0,
            EnemyKind::Sentinel => 135.0,
            EnemyKind::Flanker => 75.0,
        }
    }

    pub const fn speed(self) -> f32 {
        match self {
            EnemyKind::Striker => 6.2,
            EnemyKind::Sentinel => 3.0,
            EnemyKind::Flanker => 8.4,
        }
    }

    pub const fn damage(self) -> f32 {
        match self {
            EnemyKind::Striker => 10.0,
            EnemyKind::Sentinel => 14.0,
            EnemyKind::Flanker => 8.0,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Enemy {
    pub id: u32,
    pub kind: EnemyKind,
    pub position: Vec3,
    pub velocity: Vec3,
    pub hp: f32,
    pub max_hp: f32,
    pub chill_timer: f32,
    pub windup: f32,
    pub attack_cooldown: f32,
    pub hit_flash: f32,
    pub strafe_sign: f32,
    pub alive: bool,
    pub anchor: Vec3,
}

impl Enemy {
    pub fn bounds(&self) -> Aabb {
        Aabb::new(
            Vec3::new(
                self.position.x - ENEMY_RADIUS,
                self.position.y,
                self.position.z - ENEMY_RADIUS,
            ),
            Vec3::new(
                self.position.x + ENEMY_RADIUS,
                self.position.y + ENEMY_HEIGHT,
                self.position.z + ENEMY_RADIUS,
            ),
        )
    }

    pub fn center(&self) -> Vec3 {
        Vec3::new(
            self.position.x,
            self.position.y + ENEMY_HEIGHT * 0.55,
            self.position.z,
        )
    }

    pub fn is_telegraphing(&self) -> bool {
        self.alive && self.windup > 0.0
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ActiveProjectile {
    pub spell: SpellId,
    pub from_player: bool,
    pub position: Vec3,
    pub velocity: Vec3,
    pub radius: f32,
    pub damage: f32,
    pub ttl: f32,
    pub age: f32,
    pub returning: bool,
    pub shard: bool,
    pub color: [u8; 3],
    pub pierce_left: u8,
}

#[derive(Clone, Copy, Debug)]
pub struct ActiveBeam {
    pub start: Vec3,
    pub end: Vec3,
    pub radius: f32,
    pub color: [u8; 3],
    pub ttl: f32,
    pub max_ttl: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EffectKind {
    RingOfIce,
    WindGeyser,
    MagmaHands,
    Explosion,
    GlassShatter,
}

#[derive(Clone, Copy, Debug)]
pub struct ActiveEffect {
    pub kind: EffectKind,
    pub position: Vec3,
    pub radius: f32,
    pub ttl: f32,
    pub max_ttl: f32,
    pub color: [u8; 3],
}

#[derive(Clone, Copy, Debug)]
pub struct ForcePullState {
    pub target_point: Vec3,
    pub enemy_id: Option<u32>,
    pub pulling_player: bool,
    pub ttl: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DuelOutcome {
    Ongoing,
    AttackerWon,
    DefenderWon,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimEvent {
    Move(MoveEvent),
    SpellCast(SpellId),
    CoverCracked,
    CoverShattered,
    EnemyHit(u32),
    EnemyDefeated(u32),
    PlayerDamaged,
    PlayerRespawned,
    WaveCleared,
}

/// Complete arena simulation state for one practice or duel session.
#[derive(Clone, Debug)]
pub struct ArenaDuel {
    pub arena: Arena,
    pub runner: Runner,
    pub yaw: f32,
    pub pitch: f32,
    pub primary: SpellId,
    pub secondary: SpellId,
    pub bonuses: StatBonuses,
    pub health: f32,
    pub max_health: f32,
    pub mana: f32,
    pub max_mana: f32,
    pub shield: f32,
    pub shield_timer: f32,
    pub primary_cd: f32,
    pub secondary_cd: f32,
    pub projectiles: Vec<ActiveProjectile>,
    pub beams: Vec<ActiveBeam>,
    pub effects: Vec<ActiveEffect>,
    pub enemies: Vec<Enemy>,
    pub force_pull: Option<ForcePullState>,
    pub wave: u32,
    pub kills: u32,
    pub covers_broken: u32,
    pub accumulator: f32,
    pub hit_marker: f32,
    pub player_flash: f32,
    pub banner: &'static str,
    pub banner_timer: f32,
    pub capture_mode: bool,
    pub attacker: Player,
    pub defender: Player,
    pub outcome: DuelOutcome,
    wave_timer: f32,
    seed: u64,
    next_enemy_id: u32,
}

impl ArenaDuel {
    pub fn new(
        seed: u64,
        primary: SpellId,
        secondary: SpellId,
        initial_boost: Option<StatCard>,
    ) -> ArenaDuel {
        let arena = Arena::generate(seed);
        let spawn = arena.spawns[0];
        let mut bonuses = StatBonuses::default();
        if let Some(card) = initial_boost {
            bonuses.apply(card);
        }
        let derived = bonuses.derive();
        let mut duel = ArenaDuel {
            arena,
            runner: Runner::new(spawn),
            yaw: PLAYER_START_YAW,
            pitch: 0.0,
            primary,
            secondary,
            bonuses,
            health: derived.max_health,
            max_health: derived.max_health,
            mana: derived.max_mana,
            max_mana: derived.max_mana,
            shield: 0.0,
            shield_timer: 0.0,
            primary_cd: 0.0,
            secondary_cd: 0.0,
            projectiles: Vec::new(),
            beams: Vec::new(),
            effects: Vec::new(),
            enemies: Vec::new(),
            force_pull: None,
            wave: 1,
            kills: 0,
            covers_broken: 0,
            accumulator: 0.0,
            hit_marker: 0.0,
            player_flash: 0.0,
            banner: "",
            banner_timer: 0.0,
            capture_mode: false,
            attacker: Player::O,
            defender: Player::X,
            outcome: DuelOutcome::Ongoing,
            wave_timer: 0.0,
            seed,
            next_enemy_id: 1,
        };
        duel.spawn_wave();
        duel
    }

    /// Creates a 1v1 arena duel triggered by a capture attempt on the board.
    pub fn for_capture(
        seed: u64,
        attacker: Player,
        defender: Player,
        primary: SpellId,
        secondary: SpellId,
        initial_boost: Option<StatCard>,
    ) -> ArenaDuel {
        let mut duel = ArenaDuel::new(seed, primary, secondary, initial_boost);
        duel.capture_mode = true;
        duel.attacker = attacker;
        duel.defender = defender;
        duel.outcome = DuelOutcome::Ongoing;
        duel.spawn_defender();
        duel
    }

    pub fn look_direction(&self) -> Vec3 {
        let (sin_y, cos_y) = self.yaw.sin_cos();
        let (sin_p, cos_p) = self.pitch.sin_cos();
        Vec3::new(sin_y * cos_p, sin_p, cos_y * cos_p).normalize_or_zero()
    }

    pub fn eye_position(&self) -> Vec3 {
        self.runner.eye_position()
    }

    pub fn set_spell(&mut self, spell: SpellId) {
        match spell.slot() {
            SpellSlot::Primary => self.primary = spell,
            SpellSlot::Secondary => self.secondary = spell,
        }
    }

    pub fn apply_boost(&mut self, card: StatCard) {
        let prev = self.bonuses.derive();
        self.bonuses.apply(card);
        let next = self.bonuses.derive();
        self.max_health = next.max_health;
        self.max_mana = next.max_mana;
        self.health = (self.health + (next.max_health - prev.max_health)).min(self.max_health);
        self.mana = (self.mana + (next.max_mana - prev.max_mana)).min(self.max_mana);
    }

    pub fn clear_boosts(&mut self) {
        self.bonuses = StatBonuses::default();
        let next = self.bonuses.derive();
        self.max_health = next.max_health;
        self.max_mana = next.max_mana;
        self.health = self.health.min(self.max_health);
        self.mana = self.mana.min(self.max_mana);
    }

    pub fn reset(&mut self) {
        let primary = self.primary;
        let secondary = self.secondary;
        let bonuses = self.bonuses;
        let seed = self.seed;
        let capture_mode = self.capture_mode;
        let attacker = self.attacker;
        let defender = self.defender;
        *self = if capture_mode {
            ArenaDuel::for_capture(seed, attacker, defender, primary, secondary, None)
        } else {
            ArenaDuel::new(seed, primary, secondary, None)
        };
        self.bonuses = bonuses;
        let derived = bonuses.derive();
        self.max_health = derived.max_health;
        self.max_mana = derived.max_mana;
        self.health = derived.max_health;
        self.mana = derived.max_mana;
    }

    pub fn step_frame(&mut self, input: DuelInput, dt: f32) -> Vec<SimEvent> {
        self.yaw += input.yaw_delta;
        self.pitch = (self.pitch + input.pitch_delta).clamp(-MAX_PITCH, MAX_PITCH);
        let clamped_dt = dt.clamp(0.0, 0.05);
        self.accumulator += clamped_dt;
        let mut events = Vec::new();
        let mut jump_pending = input.jump;
        let mut primary_pending = input.cast_primary;
        let mut secondary_pending = input.cast_secondary;
        while self.accumulator >= TICK {
            let tick_input = DuelInput {
                jump: jump_pending,
                cast_primary: primary_pending,
                cast_secondary: secondary_pending,
                yaw_delta: 0.0,
                pitch_delta: 0.0,
                ..input
            };
            events.extend(self.step_tick(tick_input, TICK));
            self.accumulator -= TICK;
            jump_pending = false;
            primary_pending = false;
            secondary_pending = false;
        }
        events
    }

    pub fn step_tick(&mut self, input: DuelInput, dt: f32) -> Vec<SimEvent> {
        let mut events = Vec::new();
        if self.outcome != DuelOutcome::Ongoing {
            return events;
        }
        self.yaw += input.yaw_delta;
        self.pitch = (self.pitch + input.pitch_delta).clamp(-MAX_PITCH, MAX_PITCH);

        self.primary_cd = (self.primary_cd - dt).max(0.0);
        self.secondary_cd = (self.secondary_cd - dt).max(0.0);
        self.mana = (self.mana + MANA_REGEN_PER_SEC * dt).min(self.max_mana);
        self.hit_marker = (self.hit_marker - dt).max(0.0);
        self.player_flash = (self.player_flash - dt).max(0.0);
        self.banner_timer = (self.banner_timer - dt).max(0.0);
        if self.shield_timer > 0.0 {
            self.shield_timer = (self.shield_timer - dt).max(0.0);
            if self.shield_timer <= 0.0 {
                self.shield = 0.0;
            }
        }

        self.arena.tick_blocks(dt);

        if input.cast_primary && self.try_cast(self.primary, &mut events) {
            events.push(SimEvent::SpellCast(self.primary));
        }
        if input.cast_secondary && self.try_cast(self.secondary, &mut events) {
            events.push(SimEvent::SpellCast(self.secondary));
        }

        self.update_force_pull(dt);

        let move_input = MoveInput {
            forward: input.forward,
            strafe: input.strafe,
            yaw: self.yaw,
            jump: input.jump,
            slide: input.slide,
        };
        let mods = self.bonuses.derive().runner_modifiers();
        for ev in self.runner.step_with_modifiers(move_input, &self.arena, dt, mods) {
            events.push(SimEvent::Move(ev));
        }

        if self.runner.fallen() {
            if self.capture_mode {
                self.damage_player(35.0, &mut events);
                if self.outcome == DuelOutcome::Ongoing {
                    self.runner.reset(self.arena.spawns[0]);
                    self.yaw = PLAYER_START_YAW;
                    self.pitch = 0.0;
                    self.set_banner("ABYSS FALL -35 HP", 1.2);
                }
            } else {
                self.respawn_player();
                events.push(SimEvent::PlayerRespawned);
            }
        }

        self.update_projectiles(dt, &mut events);
        self.update_beams_and_effects(dt);
        self.update_enemies(dt);

        let alive_count = self.enemies.iter().filter(|e| e.alive).count();
        if alive_count == 0 {
            if self.capture_mode {
                self.outcome = DuelOutcome::AttackerWon;
                self.set_banner("CAPTURE WON!", 2.0);
                events.push(SimEvent::WaveCleared);
            } else {
                self.wave_timer += dt;
                if self.wave_timer >= WAVE_RESPAWN_DELAY {
                    self.wave += 1;
                    self.wave_timer = 0.0;
                    self.spawn_wave();
                    self.set_banner("NEW WAVE", 1.6);
                    events.push(SimEvent::WaveCleared);
                }
            }
        }

        events
    }

    pub fn try_cast(&mut self, spell: SpellId, events: &mut Vec<SimEvent>) -> bool {
        let spec = spell.spec();
        let cd = match spec.slot {
            SpellSlot::Primary => self.primary_cd,
            SpellSlot::Secondary => self.secondary_cd,
        };
        if cd > 0.0 || self.mana < spec.mana {
            return false;
        }
        self.mana -= spec.mana;
        match spec.slot {
            SpellSlot::Primary => self.primary_cd = spec.cooldown,
            SpellSlot::Secondary => self.secondary_cd = spec.cooldown,
        }
        let dmg_mult = self.bonuses.derive().damage_mult;
        let damage = spec.damage * dmg_mult;
        let origin = self.eye_position();
        let dir = self.look_direction();
        let right = dir.cross(Vec3::new(0.0, 1.0, 0.0)).normalize_or_zero();

        match spell {
            SpellId::Fireball | SpellId::WindSlice | SpellId::GlassBall | SpellId::BigWaterBall => {
                self.projectiles.push(ActiveProjectile {
                    spell,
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
                    pierce_left: if spell == SpellId::WindSlice { 3 } else { 0 },
                });
            }
            SpellId::LightAxe => {
                self.projectiles.push(ActiveProjectile {
                    spell,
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
                    pierce_left: 4,
                });
            }
            SpellId::TripleLight => {
                for offset in [-0.14f32, 0.0, 0.14] {
                    let spread_dir = (dir + right * offset).normalize_or_zero();
                    self.projectiles.push(ActiveProjectile {
                        spell,
                        from_player: true,
                        position: origin + spread_dir * 1.1,
                        velocity: spread_dir * spec.speed,
                        radius: spec.radius,
                        damage,
                        ttl: spec.duration,
                        age: 0.0,
                        returning: false,
                        shard: false,
                        color: spec.color,
                        pierce_left: 0,
                    });
                }
            }
            SpellId::LightningBird => {
                self.projectiles.push(ActiveProjectile {
                    spell,
                    from_player: true,
                    position: origin + dir * 1.2 + Vec3::new(0.0, 0.35, 0.0),
                    velocity: dir * spec.speed,
                    radius: spec.radius,
                    damage,
                    ttl: spec.duration,
                    age: 0.0,
                    returning: false,
                    shard: false,
                    color: spec.color,
                    pierce_left: 0,
                });
            }
            SpellId::ElectricZap => self.cast_electric_zap(origin, dir, spec.range, damage, events),
            SpellId::AntimatterBeam => {
                self.cast_antimatter_beam(origin, dir, spec.range, damage, events);
            }
            SpellId::RingOfIce => self.cast_ring_of_ice(spec.radius, damage, events),
            SpellId::ForceShield => {
                self.shield = FORCE_SHIELD_ABSORB;
                self.shield_timer = spec.duration;
                self.set_banner("SHIELD UP", 1.2);
            }
            SpellId::ForcePull => self.cast_force_pull(origin, dir, damage, events),
            SpellId::WindGeyser => self.cast_wind_geyser(spec.radius, damage, events),
            SpellId::StoneWall => self.cast_stone_wall(),
            SpellId::GlassPlatform => self.cast_glass_platform(),
            SpellId::MagmaHands => self.cast_magma_hands(dir, spec.radius, damage, events),
        }
        true
    }

    fn cast_electric_zap(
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

    fn cast_antimatter_beam(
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

    fn cast_ring_of_ice(&mut self, radius: f32, damage: f32, events: &mut Vec<SimEvent>) {
        let pos = self.runner.position() + Vec3::new(0.0, 0.35, 0.0);
        self.effects.push(ActiveEffect {
            kind: EffectKind::RingOfIce,
            position: pos,
            radius,
            ttl: 0.9,
            max_ttl: 0.9,
            color: SpellId::RingOfIce.color(),
        });
        for idx in 0..self.enemies.len() {
            if !self.enemies[idx].alive {
                continue;
            }
            let delta = self.enemies[idx].position - self.runner.position();
            let dist = delta.length();
            if dist <= radius {
                let away = Vec3::new(delta.x, 0.0, delta.z).normalize_or_zero();
                self.enemies[idx].chill_timer = 3.2;
                self.damage_enemy(idx, damage, away * 12.0 + Vec3::new(0.0, 4.0, 0.0), events);
            }
        }
    }

    fn cast_wind_geyser(&mut self, radius: f32, damage: f32, events: &mut Vec<SimEvent>) {
        let pos = self.runner.position();
        self.runner.add_impulse(Vec3::new(0.0, 15.5, 0.0));
        self.effects.push(ActiveEffect {
            kind: EffectKind::WindGeyser,
            position: pos,
            radius,
            ttl: 0.75,
            max_ttl: 0.75,
            color: SpellId::WindGeyser.color(),
        });
        for idx in 0..self.enemies.len() {
            if !self.enemies[idx].alive {
                continue;
            }
            let dist = self.enemies[idx].position.distance(pos);
            if dist <= radius {
                self.damage_enemy(idx, damage, Vec3::new(0.0, 14.0, 0.0), events);
            }
        }
    }

    fn cast_stone_wall(&mut self) {
        let (sin, cos) = self.yaw.sin_cos();
        let fwd = Vec3::new(sin, 0.0, cos);
        let center = self.runner.position() + fwd * 4.5;
        let half_w = if fwd.x.abs() > fwd.z.abs() { 0.45 } else { 2.4 };
        let half_d = if fwd.x.abs() > fwd.z.abs() { 2.4 } else { 0.45 };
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

    fn cast_glass_platform(&mut self) {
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

    fn cast_magma_hands(
        &mut self,
        dir: Vec3,
        radius: f32,
        damage: f32,
        events: &mut Vec<SimEvent>,
    ) {
        let flat = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
        let spot = self.runner.position() + flat * 9.0;
        self.effects.push(ActiveEffect {
            kind: EffectKind::MagmaHands,
            position: spot,
            radius,
            ttl: 1.25,
            max_ttl: 1.25,
            color: SpellId::MagmaHands.color(),
        });
        for idx in 0..self.arena.blocks.len() {
            let block = self.arena.blocks[idx];
            if block.is_solid()
                && block.is_breakable()
                && block.bounds.center().distance(spot) <= radius + 1.5
            {
                let _ = self.damage_arena_cover(idx, damage * 0.8, events);
            }
        }
        for idx in 0..self.enemies.len() {
            if self.enemies[idx].alive && self.enemies[idx].position.distance(spot) <= radius + 1.0
            {
                self.damage_enemy(idx, damage, Vec3::new(0.0, 9.0, 0.0), events);
            }
        }
    }

    fn cast_force_pull(
        &mut self,
        origin: Vec3,
        dir: Vec3,
        damage: f32,
        events: &mut Vec<SimEvent>,
    ) {
        if let Some((enemy_idx, dist)) = self.raycast_enemy(origin, dir, FORCE_PULL_RANGE) {
            let target = self.enemies[enemy_idx].center();
            let enemy_id = self.enemies[enemy_idx].id;
            let toward_player = (origin - target).normalize_or_zero();
            self.damage_enemy(
                enemy_idx,
                damage,
                toward_player * 14.0 + Vec3::new(0.0, 4.5, 0.0),
                events,
            );
            self.force_pull = Some(ForcePullState {
                target_point: origin + dir * dist,
                enemy_id: Some(enemy_id),
                pulling_player: false,
                ttl: 0.4,
            });
            self.set_banner("FORCE PULL", 0.9);
            return;
        }
        if let Some((_, dist)) = self.arena.raycast(origin, dir, FORCE_PULL_RANGE) {
            let target_point = origin + dir * dist;
            self.force_pull = Some(ForcePullState {
                target_point,
                enemy_id: None,
                pulling_player: true,
                ttl: 0.45,
            });
            self.set_banner("GRAPPLE PULL", 0.9);
        }
    }

    fn update_force_pull(&mut self, dt: f32) {
        let Some(mut pull) = self.force_pull else {
            return;
        };
        pull.ttl -= dt;
        if pull.pulling_player {
            let delta = pull.target_point - self.runner.position();
            if delta.length() > 2.2 {
                let dir = delta.normalize_or_zero();
                self.runner.add_impulse(dir * (FORCE_PULL_SPEED * dt * 3.0));
            }
        }
        self.force_pull = (pull.ttl > 0.0).then_some(pull);
    }

    fn update_projectiles(&mut self, dt: f32, events: &mut Vec<SimEvent>) {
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

    fn update_beams_and_effects(&mut self, dt: f32) {
        for beam in &mut self.beams {
            beam.ttl -= dt;
        }
        self.beams.retain(|b| b.ttl > 0.0);
        for effect in &mut self.effects {
            effect.ttl -= dt;
        }
        self.effects.retain(|e| e.ttl > 0.0);
    }

    fn update_enemies(&mut self, dt: f32) {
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

            // Keep enemies anchored onto their home ledge plane or above the abyss.
            if enemy.position.y < enemy.anchor.y {
                enemy.position.y = enemy.anchor.y;
                enemy.velocity.y = 0.0;
            }
            let drift_x = enemy.position.x - enemy.anchor.x;
            let drift_z = enemy.position.z - enemy.anchor.z;
            if drift_x.abs() > 8.5 {
                enemy.velocity.x = -drift_x.signum() * move_speed;
                enemy.strafe_sign *= -1.0;
            }
            if drift_z.abs() > 8.5 {
                enemy.velocity.z = -drift_z.signum() * move_speed;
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
                        velocity: aim * 19.0,
                        radius: 0.34,
                        damage: enemy.kind.damage(),
                        ttl: 3.0,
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
                && dist < 44.0
                && active_attackers < ENEMY_ATTACK_CAP
            {
                enemy.windup = 0.65;
                active_attackers += 1;
            }

            self.enemies[idx] = enemy;
        }

        self.projectiles.extend(shots);
    }

    fn spawn_defender(&mut self) {
        self.enemies.clear();
        let pos = Vec3::new(0.0, 0.0, 0.0);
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

    fn spawn_wave(&mut self) {
        self.enemies.clear();
        let layouts = [
            (EnemyKind::Striker, Vec3::new(-4.0, 0.0, 0.0)),
            (EnemyKind::Sentinel, Vec3::new(0.0, 0.0, 2.5)),
            (EnemyKind::Flanker, Vec3::new(4.2, 0.0, -1.0)),
        ];
        let bonus_hp = (self.wave.saturating_sub(1)) as f32 * 20.0;
        for (idx, (kind, pos)) in layouts.into_iter().enumerate() {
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

    fn damage_arena_cover(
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

    fn damage_enemy(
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

    fn splash_enemies(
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

    fn damage_player(&mut self, damage: f32, events: &mut Vec<SimEvent>) {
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

    fn respawn_player(&mut self) {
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

    fn raycast_enemy(&self, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<(usize, f32)> {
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

    fn nearest_enemy_except(&self, from: Vec3, max_dist: f32, exclude_id: u32) -> Option<usize> {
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

    fn set_banner(&mut self, text: &'static str, seconds: f32) {
        self.banner = text;
        self.banner_timer = seconds;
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
