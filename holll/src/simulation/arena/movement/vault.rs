// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/movement/vault.rs"
// ============================================================================

//! The scripted motion that carries a runner over or onto a ledge.

use mid_math::f32::Vec3;

use super::input::MoveEvent;
use super::ledge::Ledge;
use super::Runner;
use crate::simulation::arena::tuning::{RUN_SPEED, VAULT_BASE_TIME, VAULT_TIME_PER_METRE};

/// A vault or mantle in progress.
#[derive(Clone, Copy, Debug)]
pub struct Vault {
    pub ledge: Ledge,
    from: Vec3,
    time: f32,
    duration: f32,
    entry_speed: f32,
}

impl Vault {
    /// How far through the motion it is, 0 to 1.
    pub fn progress(&self) -> f32 {
        (self.time / self.duration).clamp(0.0, 1.0)
    }

    /// Feet position at progress `u`: up first, then across.
    fn sample(&self, u: f32) -> Vec3 {
        let land = self.ledge.landing;
        let peak = self.ledge.point.y + if self.ledge.over { 0.15 } else { 0.0 };
        let rise = (u / 0.55).min(1.0);
        let rise = 1.0 - (1.0 - rise) * (1.0 - rise);
        let across = ((u - 0.25) / 0.75).clamp(0.0, 1.0);
        let across = across * across * (3.0 - 2.0 * across);
        let y = if u > 0.55 {
            peak + (land.y - peak) * ((u - 0.55) / 0.45)
        } else {
            self.from.y + (peak - self.from.y) * rise
        };
        Vec3::new(
            self.from.x + (land.x - self.from.x) * across,
            y,
            self.from.z + (land.z - self.from.z) * across,
        )
    }
}

impl Runner {
    pub(super) fn start_vault(&mut self, ledge: Ledge, events: &mut Vec<MoveEvent>) {
        let rise = ledge.point.y - self.position.y;
        self.vault = Some(Vault {
            ledge,
            from: self.position,
            time: 0.0,
            duration: VAULT_BASE_TIME + VAULT_TIME_PER_METRE * rise,
            entry_speed: self.speed(),
        });
        self.grounded = false;
        self.sliding = false;
        self.dash_time = 0.0;
        self.pull = None;
        self.wall_time = 0.0;
        events.push(if ledge.over {
            MoveEvent::Vaulted
        } else {
            MoveEvent::Mantled
        });
    }

    pub(super) fn advance_vault(&mut self, dt: f32) {
        let Some(mut vault) = self.vault else {
            return;
        };
        vault.time += dt;
        let next = vault.sample(vault.progress());
        self.velocity = (next - self.position) * (1.0 / dt);
        self.position = next;
        if vault.time < vault.duration {
            self.vault = Some(vault);
            return;
        }
        let forward = -vault.ledge.normal;
        self.velocity = if vault.ledge.over {
            forward * vault.entry_speed.max(7.5)
        } else {
            forward * vault.entry_speed.min(RUN_SPEED * 0.8)
        };
        self.grounded = !vault.ledge.over;
        self.air_dash_used = false;
        self.used_wall = Vec3::ZERO;
        self.vault = None;
    }
}
