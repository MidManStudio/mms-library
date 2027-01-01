// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/combat/force.rs"
// ============================================================================

//! Force Pull: aim assist for foes and ledges, then the yank.

use mid_math::f32::Vec3;

use super::{ArenaDuel, ForcePullState, SimEvent};
use crate::simulation::arena::tuning::{FORCE_PULL_CONE_COS, FORCE_PULL_RANGE, PULL_TIME};

/// What Force Pull found under the crosshair.
#[derive(Clone, Copy, Debug)]
pub(super) struct PullTarget {
    enemy: Option<usize>,
    point: Vec3,
}

impl ArenaDuel {
    /// A foe near the crosshair, else a platform top near it, else whatever
    /// solid thing the crosshair is on.
    pub(super) fn pull_target(&self, origin: Vec3, dir: Vec3) -> Option<PullTarget> {
        let score = |point: Vec3| {
            let gap = point - origin;
            let dist = gap.length();
            let cos = gap.normalize_or_zero().dot(dir);
            (dist <= FORCE_PULL_RANGE && cos >= FORCE_PULL_CONE_COS).then_some((cos, dist))
        };
        let foe = self
            .enemies
            .iter()
            .enumerate()
            .filter(|(_, enemy)| enemy.alive)
            .filter_map(|(idx, enemy)| score(enemy.center()).map(|s| (s.0, idx, enemy.center())))
            .max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, idx, point)) = foe {
            return Some(PullTarget {
                enemy: Some(idx),
                point,
            });
        }
        let feet = self.runner.position();
        let ledge = self
            .arena
            .blocks
            .iter()
            .filter(|block| block.is_solid())
            .filter_map(|block| {
                let (min, max) = (block.bounds.min, block.bounds.max);
                // Where the aim crosses the height of the top, kept just inside it.
                let along = if dir.y.abs() > 0.05 {
                    ((max.y - origin.y) / dir.y).max(0.0)
                } else {
                    (block.bounds.center() - origin).dot(dir).max(0.0)
                };
                let aim = origin + dir * along.min(FORCE_PULL_RANGE);
                let inset = |low: f32, high: f32, v: f32| {
                    let pad = ((high - low) * 0.5).min(0.3);
                    v.clamp(low + pad, high - pad)
                };
                let point = Vec3::new(
                    inset(min.x, max.x, aim.x),
                    max.y,
                    inset(min.z, max.z, aim.z),
                );
                score(point)
                    .filter(|(_, dist)| *dist > 3.5 && point.distance(feet) > 3.5)
                    .map(|(cos, _)| (cos, point))
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((_, point)) = ledge {
            return Some(PullTarget { enemy: None, point });
        }
        self.arena
            .raycast(origin, dir, FORCE_PULL_RANGE)
            .map(|(_, dist)| PullTarget {
                enemy: None,
                point: origin + dir * dist,
            })
    }

    pub(super) fn start_force_pull(
        &mut self,
        target: PullTarget,
        damage: f32,
        events: &mut Vec<SimEvent>,
    ) {
        events.push(SimEvent::PullStarted);
        if let Some(idx) = target.enemy {
            let id = self.enemies[idx].id;
            let toward = (self.eye_position() - target.point).normalize_or_zero();
            self.damage_enemy(
                idx,
                damage,
                toward * 16.0 + Vec3::new(0.0, 5.0, 0.0),
                events,
            );
            self.force_pull = Some(ForcePullState {
                target_point: target.point,
                enemy_id: Some(id),
                pulling_player: false,
                ttl: 0.45,
            });
            self.set_banner("FORCE PULL", 0.9);
        } else {
            // Head for just above the point, so the feet clear the edge.
            self.runner
                .start_pull(target.point + Vec3::new(0.0, 1.2, 0.0));
            self.force_pull = Some(ForcePullState {
                target_point: target.point,
                enemy_id: None,
                pulling_player: true,
                ttl: PULL_TIME,
            });
            self.set_banner("GRAPPLE PULL", 0.9);
        }
    }

    pub(super) fn update_force_pull(&mut self, dt: f32) {
        let Some(mut pull) = self.force_pull else {
            return;
        };
        pull.ttl -= dt;
        let finished = pull.pulling_player && self.runner.pulling().is_none();
        self.force_pull = (pull.ttl > 0.0 && !finished).then_some(pull);
    }
}
