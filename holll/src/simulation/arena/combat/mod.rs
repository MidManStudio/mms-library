// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/combat/mod.rs"
// ============================================================================

//! One duel: the runner, spells, projectiles, the defender, and who won.

mod beams;
mod casting;
mod damage;
mod enemies;
mod force;
mod projectiles;
mod types;
mod utility;

use mid_math::f32::Vec3;

pub use types::{
    ActiveBeam, ActiveEffect, ActiveProjectile, DuelInput, DuelOutcome, EffectKind, Enemy,
    EnemyKind, ForcePullState, SimEvent,
};

use super::cards::{StatBonuses, StatCard};
use super::movement::{MoveInput, Runner};
use super::spells::{SpellId, SpellSlot};
use super::tuning::{MANA_REGEN_PER_SEC, MAX_PITCH, TICK};
use super::world::Arena;
use crate::simulation::board::Player;

const PLAYER_START_YAW: f32 = 0.0;
const ENEMY_HEIGHT: f32 = 1.9;
const ENEMY_RADIUS: f32 = 0.65;
const WAVE_RESPAWN_DELAY: f32 = 2.5;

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
    /// Seconds Magma Hands stays lit; while above zero the second button punches.
    pub magma_timer: f32,
    pub punch_cd: f32,
    next_punch_left: bool,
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
    /// Presses seen on frames that ran no tick, so none are lost.
    pending: DuelInput,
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
            magma_timer: 0.0,
            punch_cd: 0.0,
            next_punch_left: false,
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
            pending: DuelInput::default(),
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
        let (primary, secondary, bonuses) = (self.primary, self.secondary, self.bonuses);
        let (seed, capture_mode) = (self.seed, self.capture_mode);
        let (attacker, defender) = (self.attacker, self.defender);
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

    /// Runs as many fixed ticks as `dt` covers. Look applies at once; presses
    /// wait for the next tick instead of being dropped on a short frame.
    pub fn step_frame(&mut self, input: DuelInput, dt: f32) -> Vec<SimEvent> {
        self.turn(input.yaw_delta, input.pitch_delta);
        self.pending.jump |= input.jump;
        self.pending.slide |= input.slide;
        self.pending.dash |= input.dash;
        self.pending.cast_primary |= input.cast_primary;
        self.pending.cast_secondary |= input.cast_secondary;
        self.accumulator += dt.clamp(0.0, 0.05);
        let mut events = Vec::new();
        while self.accumulator >= TICK {
            let tick = DuelInput {
                forward: input.forward,
                strafe: input.strafe,
                yaw_delta: 0.0,
                pitch_delta: 0.0,
                slide: input.slide || self.pending.slide,
                ..self.pending
            };
            self.pending = DuelInput::default();
            events.extend(self.step_tick(tick, TICK));
            self.accumulator -= TICK;
        }
        events
    }

    fn turn(&mut self, yaw: f32, pitch: f32) {
        self.yaw += yaw;
        self.pitch = (self.pitch + pitch).clamp(-MAX_PITCH, MAX_PITCH);
    }

    pub fn step_tick(&mut self, input: DuelInput, dt: f32) -> Vec<SimEvent> {
        let mut events = Vec::new();
        if self.outcome != DuelOutcome::Ongoing {
            return events;
        }
        self.turn(input.yaw_delta, input.pitch_delta);
        self.tick_timers(dt);
        self.arena.tick(dt);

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
            dash: input.dash,
        };
        let mods = self.bonuses.derive().runner_modifiers();
        for event in self
            .runner
            .step_with_modifiers(move_input, &self.arena, dt, mods)
        {
            events.push(SimEvent::Move(event));
        }

        if self.runner.fallen() {
            self.fall(&mut events);
        }
        self.update_projectiles(dt, &mut events);
        self.update_beams_and_effects(dt);
        self.update_enemies(dt);
        self.check_wave(dt, &mut events);
        events
    }

    fn tick_timers(&mut self, dt: f32) {
        for timer in [
            &mut self.primary_cd,
            &mut self.secondary_cd,
            &mut self.punch_cd,
            &mut self.hit_marker,
            &mut self.player_flash,
            &mut self.banner_timer,
        ] {
            *timer = (*timer - dt).max(0.0);
        }
        self.mana = (self.mana + MANA_REGEN_PER_SEC * dt).min(self.max_mana);
        if self.shield_timer > 0.0 {
            self.shield_timer = (self.shield_timer - dt).max(0.0);
            if self.shield_timer <= 0.0 {
                self.shield = 0.0;
            }
        }
        if self.magma_timer > 0.0 {
            self.magma_timer = (self.magma_timer - dt).max(0.0);
            if self.magma_timer <= 0.0 {
                // The cooldown starts once the magma goes out.
                self.secondary_cd = SpellId::MagmaHands.spec().cooldown;
            }
        }
    }

    fn fall(&mut self, events: &mut Vec<SimEvent>) {
        if !self.capture_mode {
            self.respawn_player();
            events.push(SimEvent::PlayerRespawned);
            return;
        }
        self.damage_player(35.0, events);
        if self.outcome == DuelOutcome::Ongoing {
            self.runner.reset(self.arena.spawns[0]);
            self.yaw = PLAYER_START_YAW;
            self.pitch = 0.0;
            self.force_pull = None;
            self.set_banner("ABYSS FALL -35 HP", 1.2);
        }
    }

    fn check_wave(&mut self, dt: f32, events: &mut Vec<SimEvent>) {
        if self.enemies.iter().any(|enemy| enemy.alive) || self.outcome != DuelOutcome::Ongoing {
            return;
        }
        if self.capture_mode {
            self.outcome = DuelOutcome::AttackerWon;
            self.set_banner("CAPTURE WON!", 2.0);
            events.push(SimEvent::WaveCleared);
            return;
        }
        self.wave_timer += dt;
        if self.wave_timer >= WAVE_RESPAWN_DELAY {
            self.wave += 1;
            self.wave_timer = 0.0;
            self.spawn_wave();
            self.set_banner("NEW WAVE", 1.6);
            events.push(SimEvent::WaveCleared);
        }
    }

    fn set_banner(&mut self, text: &'static str, seconds: f32) {
        self.banner = text;
        self.banner_timer = seconds;
    }
}
