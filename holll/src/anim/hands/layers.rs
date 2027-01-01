// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/anim.md, section "src/anim/hands/layers.rs"
// ============================================================================

//! Posing the arms: a clip as the base, then each action on top, with IK
//! wherever a hand has to meet something in the world.

use mid_math::f32::Vec3;

use super::{Hands, HandsInput, PULL_ANIM, PUNCH_TIME};
use crate::anim::ik::{reach, HandAim};
use crate::anim::pose::Pose;

/// Seconds the revolver stays raised after the last shot.
const AIM_HOLD: f32 = 1.1;
/// Right hand position while aiming, view space: just below and right of the crosshair.
const AIM_AT: [f32; 3] = [0.115, -0.125, 0.41];
/// Wrist angle at the top of an ordinary kick (48 degrees).
const WRIST_KICK: f32 = 0.84;
/// How far the hand rises and comes back as the elbow takes up the kick.
const LIFT: f32 = 0.03;
const KICKBACK: f32 = 0.05;

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// View space (x right, y up, z forward) to rig space, where right is -x.
fn mirrored(v: [f32; 3]) -> Vec3 {
    Vec3::new(-v[0], v[1], v[2])
}

/// Tips a view space direction upward by `angle`, as an extending wrist does.
fn tipped(v: [f32; 3], angle: f32) -> [f32; 3] {
    let (sin, cos) = angle.sin_cos();
    [v[0], v[1] * cos + v[2] * sin, -v[1] * sin + v[2] * cos]
}

fn side(arm: usize) -> f32 {
    if arm == 0 {
        -1.0
    } else {
        1.0
    }
}

impl Hands {
    fn clip(&self, name: &str, time: f32) -> Pose {
        Pose::sample(self.rig, self.rig.clip(name).unwrap_or(0), time)
    }

    /// Fingers part way from open to fist.
    fn curled(&self, curl: f32) -> Pose {
        let mut pose = self.open.clone();
        let everything = vec![true; pose.local.len()];
        pose.blend(&self.fist, &everything, curl);
        pose
    }

    /// Moves one arm so its hand is at `at` (rig space), fingers and palm facing
    /// the given rig space directions.
    fn place_hand(
        &self,
        pose: &mut Pose,
        i: usize,
        at: Vec3,
        finger: Vec3,
        palm: Vec3,
        weight: f32,
    ) {
        let arm = &self.arms[i];
        // Elbows sit low and a little outward.
        let pole = self.rig.eye + mirrored([side(i) * 0.45, -0.75, 0.0]);
        let aim = HandAim {
            finger,
            palm,
            finger_local: arm.finger_local,
            palm_local: arm.palm_local,
        };
        reach(self.rig, pose, arm.chain, at, pole, Some(aim), weight);
    }

    fn place_view(
        &self,
        pose: &mut Pose,
        i: usize,
        at: [f32; 3],
        finger: [f32; 3],
        palm: [f32; 3],
        w: f32,
    ) {
        let at = self.rig.eye + mirrored(at);
        self.place_hand(pose, i, at, mirrored(finger), mirrored(palm), w);
    }

    fn place_world(&self, pose: &mut Pose, i: usize, at: Vec3, finger: Vec3, palm: Vec3, w: f32) {
        let local = self.to_world.inverse();
        self.place_hand(
            pose,
            i,
            local.apply(at),
            local.r.rotate(finger),
            local.r.rotate(palm),
            w,
        );
    }

    pub(super) fn pose(&mut self, input: &HandsInput, dt: f32) -> Pose {
        let mut pose = self.clip("relax", self.time);
        // The left arm idles out of step with the right.
        let off_beat = self.clip("relax", self.time + 0.9);
        pose.blend(&off_beat, &self.arms[0].all, 1.0);
        if self.guard.value > 0.001 {
            let fists = self.clip("guard_idle", self.time);
            for arm in &self.arms {
                pose.blend(&fists, &arm.all, self.guard.value);
            }
        }
        self.revolver(&mut pose, dt);
        self.gestures(&mut pose);
        self.punches(&mut pose);
        self.yank(&mut pose, input);
        self.lean_on(&mut pose, input, dt);
        self.grip(&mut pose, input, dt);
        pose
    }

    /// The finger gun: aim, fire, kick, settle, lower.
    fn revolver(&mut self, pose: &mut Pose, dt: f32) {
        let right = &self.arms[1];
        let busy = right.gesture.is_some() || right.punch.is_some() || right.grip.value > 0.3;
        let goal = if self.recoil.since() < AIM_HOLD && !busy {
            1.0
        } else {
            0.0
        };
        let halflife = if goal > 0.0 { 0.03 } else { 0.08 };
        let weight = self.aim.update(goal, halflife, dt);
        let left = &self.arms[0];
        let free = left.gesture.is_none() && left.punch.is_none() && self.pull.is_none();
        let brace = self.brace.update(if free { goal } else { 0.0 }, 0.05, dt);
        if weight < 0.01 && brace < 0.01 {
            return;
        }
        let fire = self.rig.clip("finger_gun_fire").unwrap_or(0);
        let gun = if self.recoil.since() < self.rig.clips[fire].duration() {
            Pose::sample(self.rig, fire, self.recoil.since())
        } else {
            self.clip("finger_gun_idle", self.time)
        };
        pose.blend(&gun, &self.arms[1].all, weight);
        // Wrist first, then elbow, then shoulder.
        let (wrist, elbow, shoulder) = (
            self.recoil.value(0.0),
            self.recoil.value(0.033),
            self.recoil.value(0.066),
        );
        let at = [
            AIM_AT[0],
            AIM_AT[1] + LIFT * elbow + 0.008 * shoulder,
            AIM_AT[2] - KICKBACK * elbow,
        ];
        let finger = tipped([-0.28, 0.2, 1.0], WRIST_KICK * wrist);
        let palm = tipped([-0.92, -0.38, -0.2], WRIST_KICK * wrist);
        self.place_view(pose, 1, at, finger, palm, weight);
        // The left hand braces under the gun hand, as in the reference video.
        if brace > 0.01 {
            let under = [at[0] - 0.06, at[1] - 0.13 + 0.01 * elbow, at[2] - 0.05];
            pose.blend(&self.curled(0.6), &self.arms[0].fingers, brace);
            self.place_view(
                pose,
                0,
                under,
                [0.9, 0.25, 0.35],
                [0.1, 1.0, -0.1],
                brace * 0.85,
            );
        }
    }

    fn gestures(&self, pose: &mut Pose) {
        for (i, arm) in self.arms.iter().enumerate() {
            let Some((kind, t)) = arm.gesture else {
                continue;
            };
            let key = kind.sample(t, i == 0);
            pose.blend(&self.curled(key.curl), &arm.fingers, key.weight);
            self.place_view(pose, i, key.pos, key.finger, key.palm, key.weight);
        }
    }

    fn punches(&self, pose: &mut Pose) {
        for (i, arm) in self.arms.iter().enumerate() {
            let Some(t) = arm.punch else {
                continue;
            };
            let clip = if i == 0 { "jab.L" } else { "jab.R" };
            let swing = self.clip(clip, 0.12 + t * 1.9);
            let weight = (t / 0.07).min((PUNCH_TIME - t) / 0.1).clamp(0.0, 1.0);
            pose.blend(&swing, &arm.all, weight);
            // Drive the fist at the crosshair when the blow lands.
            let drive = smooth(1.0 - (t - 0.14).abs() / 0.13);
            let at = [side(i) * 0.08, -0.14, 0.55];
            self.place_view(pose, i, at, [0.0, 0.0, 1.0], [0.0, -1.0, 0.0], drive * 0.9);
        }
    }

    /// Force Pull: the left hand reaches at the target, clenches and yanks back.
    fn yank(&mut self, pose: &mut Pose, input: &HandsInput) {
        let Some((t, mut target)) = self.pull else {
            return;
        };
        if let Some(seen) = input.pull {
            target = seen;
            self.pull = Some((t, target));
        }
        let toward = self
            .to_world
            .inverse()
            .r
            .rotate((target - input.eye).normalize_or_zero());
        let extended = self.rig.eye + mirrored([-0.1, -0.12, 0.08]) + toward * 0.44;
        let drawn = self.rig.eye + mirrored([-0.2, -0.2, 0.24]);
        let at = extended.lerp(drawn, smooth((t - 0.22) / 0.22));
        let weight = (t / 0.07).min((PULL_ANIM - t) / 0.16).clamp(0.0, 1.0);
        let curl = smooth((t - 0.14) / 0.07);
        pose.blend(&self.curled(curl), &self.arms[0].fingers, weight);
        self.place_hand(pose, 0, at, toward, mirrored([0.4, -0.9, 0.0]), weight);
    }

    /// The hand nearest a wall being slid down rests on it.
    fn lean_on(&mut self, pose: &mut Pose, input: &HandsInput, dt: f32) {
        let right = Vec3::new(-input.yaw.cos(), 0.0, input.yaw.sin());
        let ahead = Vec3::new(input.yaw.sin(), 0.0, input.yaw.cos());
        let touching = input
            .wall
            .map(|wall| usize::from((-wall.normal).dot(right) >= 0.0));
        for i in 0..2 {
            let goal = match input.wall {
                Some(wall) if touching == Some(i) => {
                    let spot = wall.point + right * (side(i) * 0.16) + ahead * 0.3;
                    let spot = Vec3::new(spot.x, input.eye.y - 0.18, spot.z);
                    // Keep the hand on the wall's face.
                    let off = (spot - wall.point).dot(wall.normal);
                    self.arms[i].wall_at = spot - wall.normal * (off - 0.04);
                    self.arms[i].wall_normal = wall.normal;
                    1.0
                }
                _ => 0.0,
            };
            let weight = self.arms[i].wall.update(goal, 0.05, dt);
            if weight > 0.01 {
                let arm = &self.arms[i];
                let (at, palm) = (arm.wall_at, -arm.wall_normal);
                pose.blend(&self.curled(0.1), &arm.fingers, weight);
                self.place_world(pose, i, at, Vec3::Y * 0.8 + ahead * 0.4, palm, weight);
            }
        }
    }

    /// Both hands take the edge being vaulted and stay on it as the body rises.
    fn grip(&mut self, pose: &mut Pose, input: &HandsInput, dt: f32) {
        let right = Vec3::new(-input.yaw.cos(), 0.0, input.yaw.sin());
        for i in 0..2 {
            let mut goal = 0.0;
            if let Some(ledge) = input.grip {
                let along = (right - ledge.normal * right.dot(ledge.normal)).normalize_or_zero();
                let spot = ledge.point + along * (side(i) * 0.19) - ledge.normal * 0.04;
                self.arms[i].grip_at = spot + Vec3::new(0.0, 0.035, 0.0);
                self.arms[i].grip_fingers = -ledge.normal + Vec3::new(0.0, -0.2, 0.0);
                if ledge.progress < 0.75 {
                    goal = 1.0;
                }
            }
            // Let go rather than stretch after an edge left behind.
            let shoulder = input.eye - Vec3::new(0.0, 0.2, 0.0);
            if self.arms[i].grip_at.distance(shoulder) > 1.25 {
                goal = 0.0;
            }
            let halflife = if goal > 0.0 { 0.02 } else { 0.07 };
            let weight = self.arms[i].grip.update(goal, halflife, dt);
            if weight > 0.01 {
                let arm = &self.arms[i];
                let (at, finger) = (arm.grip_at, arm.grip_fingers);
                pose.blend(&self.curled(0.4), &arm.fingers, weight);
                self.place_world(pose, i, at, finger, -Vec3::Y, weight);
            }
        }
    }
}
