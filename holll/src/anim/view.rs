// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/anim.md, section "src/anim/view.rs"
// ============================================================================

//! The camera of the arena: eye height easing into slides, a lean on walls, a
//! dip over ledges and a wider view at speed. Hands and camera share it, so a
//! hand on a ledge stays on the ledge.

use mid_math::f32::{Quat, Vec3};

use super::spring::Spring;
use crate::simulation::arena::{ArenaDuel, EYE_HEIGHT_SLIDE, EYE_HEIGHT_STAND, RUN_SPEED};

pub const BASE_FOV: f32 = 72.0;
/// Height of the eye above an edge while climbing it.
const VAULT_EYE: f32 = 0.5;

/// Where the camera is and how it is held this frame.
#[derive(Clone, Copy, Debug)]
pub struct ViewPose {
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    /// Vertical field of view in degrees.
    pub fovy: f32,
}

impl ViewPose {
    pub fn rotation(&self) -> Quat {
        Quat::from_axis_angle(Vec3::Y, self.yaw)
            * Quat::from_axis_angle(Vec3::X, -self.pitch)
            * Quat::from_axis_angle(Vec3::Z, self.roll)
    }

    pub fn forward(&self) -> Vec3 {
        self.rotation().rotate(Vec3::Z)
    }

    pub fn up(&self) -> Vec3 {
        self.rotation().rotate(Vec3::Y)
    }
}

impl Default for ViewPose {
    fn default() -> Self {
        ViewPose {
            eye: Vec3::new(0.0, EYE_HEIGHT_STAND, 0.0),
            yaw: 0.0,
            pitch: 0.0,
            roll: 0.0,
            fovy: BASE_FOV,
        }
    }
}

/// The camera's own motion, carried between frames.
#[derive(Clone, Copy, Debug)]
pub struct ViewRig {
    height: Spring,
    roll: Spring,
    widen: Spring,
}

impl Default for ViewRig {
    fn default() -> Self {
        ViewRig {
            height: Spring {
                value: EYE_HEIGHT_STAND,
                velocity: 0.0,
            },
            roll: Spring::default(),
            widen: Spring::default(),
        }
    }
}

impl ViewRig {
    pub fn update(&mut self, duel: &ArenaDuel, dt: f32) -> ViewPose {
        let runner = &duel.runner;
        let goal = if runner.sliding() {
            EYE_HEIGHT_SLIDE
        } else {
            EYE_HEIGHT_STAND
        };
        let height = self.height.update(goal, 0.04, dt);
        let mut lean = 0.0;
        if runner.is_wall_sliding() {
            if let Some(normal) = runner.wall() {
                let right = Vec3::new(-duel.yaw.cos(), 0.0, duel.yaw.sin());
                lean = if (-normal).dot(right) >= 0.0 {
                    -0.08
                } else {
                    0.08
                };
            }
        } else if runner.sliding() {
            lean = -0.035;
        }
        let roll = self.roll.update(lean, 0.07, dt);
        let extra = ((runner.speed() - RUN_SPEED) * 0.8).clamp(0.0, 12.0)
            + if runner.dashing() { 8.0 } else { 0.0 };
        let widen = self.widen.update(extra, 0.08, dt);
        let mut eye = runner.position() + Vec3::new(0.0, height, 0.0);
        let mut nod = 0.0;
        if let Some(vault) = runner.vault() {
            // Climbing over, the head stays just above the edge and looks down
            // at it, so the hands planted there stay in sight.
            let hold = ((vault.progress() * std::f32::consts::PI).sin() * 1.8).min(1.0);
            eye.y += (vault.ledge.point.y + VAULT_EYE - eye.y) * hold;
            nod = 0.42 * hold;
        }
        ViewPose {
            eye,
            yaw: duel.yaw,
            pitch: duel.pitch - nod,
            roll,
            fovy: BASE_FOV + widen,
        }
    }
}
