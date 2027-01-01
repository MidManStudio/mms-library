// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/combat/types.rs"
// ============================================================================

//! What goes into a duel step and what lives in the arena during one.

use mid_math::f32::Vec3;

use super::super::spells::SpellId;
use super::super::world::Aabb;
use crate::simulation::arena::movement::MoveEvent;

use super::{ENEMY_HEIGHT, ENEMY_RADIUS};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DuelInput {
    pub forward: f32,
    pub strafe: f32,
    pub yaw_delta: f32,
    pub pitch_delta: f32,
    pub jump: bool,
    pub slide: bool,
    pub dash: bool,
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
    /// A Magma Hands punch, and which arm threw it.
    Punch {
        left: bool,
    },
    PullStarted,
    /// Force Pull found nothing under the crosshair.
    PullMissed,
    CoverCracked,
    CoverShattered,
    EnemyHit(u32),
    EnemyDefeated(u32),
    PlayerDamaged,
    PlayerRespawned,
    WaveCleared,
}
