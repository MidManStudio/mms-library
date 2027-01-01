// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/anim.md, section "src/anim/pose.rs"
// ============================================================================

//! A posed skeleton: sampling clips, mixing them, and walking down the chain.

use mid_math::f32::Quat;

use super::asset::{Rig, Trs};

/// One local transform per joint.
#[derive(Clone, Debug)]
pub struct Pose {
    pub local: Vec<Trs>,
}

fn mix(a: Trs, b: Trs, weight: f32) -> Trs {
    Trs {
        t: a.t.lerp(b.t, weight),
        r: nlerp(a.r, b.r, weight),
    }
}

/// Normalized lerp along the shorter arc.
pub(super) fn nlerp(a: Quat, b: Quat, weight: f32) -> Quat {
    let b = if a.dot(b) < 0.0 { -b } else { b };
    (a * (1.0 - weight) + b * weight).normalize()
}

impl Pose {
    pub fn rest(rig: &Rig) -> Pose {
        Pose {
            local: rig.joints.iter().map(|joint| joint.rest).collect(),
        }
    }

    /// The clip at `time` seconds. Loops wrap; other clips hold their ends.
    pub fn sample(rig: &Rig, clip: usize, time: f32) -> Pose {
        let Some(clip) = rig.clips.get(clip) else {
            return Pose::rest(rig);
        };
        let count = rig.joints.len();
        let at = time.max(0.0) * clip.fps;
        let (from, to, weight) = if clip.looping {
            let at = at % clip.frames as f32;
            let from = at as usize % clip.frames;
            (from, (from + 1) % clip.frames, at.fract())
        } else {
            let at = at.min((clip.frames - 1) as f32);
            let from = at as usize;
            (from, (from + 1).min(clip.frames - 1), at.fract())
        };
        let row = |frame: usize| &clip.keys[frame * count..(frame + 1) * count];
        Pose {
            local: row(from)
                .iter()
                .zip(row(to))
                .map(|(a, b)| mix(*a, *b, weight))
                .collect(),
        }
    }

    /// Moves the masked joints toward `other` by `weight`.
    pub fn blend(&mut self, other: &Pose, mask: &[bool], weight: f32) {
        if weight <= 0.0 {
            return;
        }
        let weight = weight.min(1.0);
        for (i, local) in self.local.iter_mut().enumerate() {
            if mask.get(i).copied().unwrap_or(false) {
                *local = mix(*local, other.local[i], weight);
            }
        }
    }

    /// Every joint in rig space.
    pub fn world(&self, rig: &Rig) -> Vec<Trs> {
        let mut world: Vec<Trs> = Vec::with_capacity(self.local.len());
        for (joint, local) in rig.joints.iter().zip(&self.local) {
            let placed = match joint.parent {
                Some(parent) => world[parent].then(*local),
                None => *local,
            };
            world.push(placed);
        }
        world
    }
}
