// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/anim.md, section "src/anim/ik.rs"
// ============================================================================

//! Analytic two-bone IK with the anatomical limits that keep an arm believable.

use mid_math::f32::{Quat, Vec3};

use super::asset::{Rig, Trs};
use super::pose::{nlerp, Pose};

/// Cosine of the smallest inside angle of the elbow (150 degrees of flexion).
const ELBOW_MIN_COS: f32 = 0.866;
/// Largest bend between forearm and fingers, about 75 degrees.
const WRIST_MAX: f32 = 1.31;
/// How far a shoulder may slide toward a far target.
const LEAN_MAX: f32 = 0.3;

/// The shortest rotation taking unit `from` onto unit `to`.
pub fn rotation_between(from: Vec3, to: Vec3) -> Quat {
    let dot = from.dot(to);
    if dot < -0.9999 {
        let side = if from.x.abs() < 0.9 { Vec3::X } else { Vec3::Y };
        let axis = from.cross(side).normalize_or_zero();
        return Quat::from_axis_angle(axis, std::f32::consts::PI);
    }
    let cross = from.cross(to);
    Quat::from_xyzw(cross.x, cross.y, cross.z, 1.0 + dot).normalize()
}

/// Where the middle and end of a chain go so the end reaches `target`, with the
/// middle pushed toward `pole`. Lengths are kept; out of reach targets are
/// reached for as far as the chain allows.
pub fn two_bone(root: Vec3, mid: Vec3, end: Vec3, target: Vec3, pole: Vec3) -> (Vec3, Vec3) {
    let (upper, lower) = (mid.distance(root), end.distance(mid));
    let folded = (upper * upper + lower * lower - 2.0 * upper * lower * ELBOW_MIN_COS).sqrt();
    let toward = target - root;
    let dist = toward.length().clamp(folded, (upper + lower) * 0.999);
    let along = toward.normalize_or_zero();
    let cos =
        ((upper * upper + dist * dist - lower * lower) / (2.0 * upper * dist)).clamp(-1.0, 1.0);
    let sin = (1.0 - cos * cos).sqrt();
    let off = pole - root;
    let mut side = (off - along * off.dot(along)).normalize_or_zero();
    if side.length() < 0.5 {
        side = along.cross(Vec3::X).normalize_or_zero();
    }
    let elbow = root + along * (upper * cos) + side * (upper * sin);
    (elbow, root + along * dist)
}

/// One arm: shoulder end of the upper arm, elbow and wrist.
#[derive(Clone, Copy, Debug)]
pub(super) struct Chain {
    pub upper: usize,
    pub fore: usize,
    pub hand: usize,
}

/// Which way the hand should face: fingers along `finger`, palm along `palm`,
/// given those two directions in the hand joint's own space.
#[derive(Clone, Copy, Debug)]
pub(super) struct HandAim {
    pub finger: Vec3,
    pub palm: Vec3,
    pub finger_local: Vec3,
    pub palm_local: Vec3,
}

impl HandAim {
    fn rotation(&self) -> Quat {
        let finger = self.finger.normalize_or_zero();
        let first = rotation_between(self.finger_local, finger);
        // Then roll about the fingers until the palm faces the right way.
        let flat = |v: Vec3| (v - finger * v.dot(finger)).normalize_or_zero();
        let now = flat(first.rotate(self.palm_local));
        let want = flat(self.palm);
        let angle = now.cross(want).dot(finger).atan2(now.dot(want));
        Quat::from_axis_angle(finger, angle) * first
    }
}

/// Bends `chain` so the wrist reaches `target`, blended in by `weight`.
pub(super) fn reach(
    rig: &Rig,
    pose: &mut Pose,
    chain: Chain,
    target: Vec3,
    pole: Vec3,
    aim: Option<HandAim>,
    weight: f32,
) {
    if weight <= 0.001 {
        return;
    }
    let mut world = pose.world(rig);
    // A target just past reach pulls the shoulder after it, as a body leans.
    let (s, e, w) = (
        world[chain.upper].t,
        world[chain.fore].t,
        world[chain.hand].t,
    );
    let span = e.distance(s) + w.distance(e);
    let gap = target - s;
    let excess = gap.length() - span * 0.96;
    if excess > 0.0 {
        let shift = gap.normalize_or_zero() * (excess.min(LEAN_MAX) * weight.min(1.0));
        let parent = rig.joints[chain.upper]
            .parent
            .map_or(Quat::IDENTITY, |p| world[p].r);
        pose.local[chain.upper].t += parent.conjugate().rotate(shift);
        world = pose.world(rig);
    }
    let (s, e, w) = (world[chain.upper], world[chain.fore], world[chain.hand]);
    let (elbow, wrist) = two_bone(s.t, e.t, w.t, target, pole);
    let unit = |v: Vec3| v.normalize_or_zero();
    let swing = rotation_between(unit(e.t - s.t), unit(elbow - s.t));
    let moved_wrist = elbow + swing.rotate(w.t - e.t);
    let bend = rotation_between(unit(moved_wrist - elbow), unit(wrist - elbow));
    let upper_r = swing * s.r;
    let mut fore_r = bend * swing * e.r;
    let mut hand_r = bend * swing * w.r;
    if let Some(aim) = aim {
        let mut wanted = aim.rotation();
        let forearm = unit(wrist - elbow);
        let fingers = unit(wanted.rotate(aim.finger_local));
        let angle = forearm.dot(fingers).clamp(-1.0, 1.0).acos();
        if angle > WRIST_MAX {
            let axis = unit(forearm.cross(fingers));
            wanted = Quat::from_axis_angle(axis, WRIST_MAX - angle) * wanted;
        }
        // Share the roll with the forearm so the wrist skin does not pinch.
        let delta = wanted * hand_r.conjugate();
        let along = forearm * Vec3::new(delta.x, delta.y, delta.z).dot(forearm);
        let twist = Quat::from_xyzw(along.x, along.y, along.z, delta.w);
        if twist.length() > 1e-4 {
            fore_r = nlerp(Quat::IDENTITY, twist.normalize(), 0.5) * fore_r;
        }
        hand_r = wanted;
    }
    let parent_r = rig.joints[chain.upper]
        .parent
        .map_or(Quat::IDENTITY, |p| world[p].r);
    let local = |parent: Quat, child: Quat| parent.conjugate() * child;
    let set = |pose: &mut Pose, joint: usize, r: Quat| {
        let old: Trs = pose.local[joint];
        pose.local[joint] = Trs {
            t: old.t,
            r: nlerp(old.r, r, weight),
        };
    };
    set(pose, chain.upper, local(parent_r, upper_r));
    set(pose, chain.fore, local(upper_r, fore_r));
    set(pose, chain.hand, local(fore_r, hand_r));
}
