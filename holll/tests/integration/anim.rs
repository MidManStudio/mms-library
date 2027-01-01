// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/anim.md, section "tests/integration/anim.rs"
// ============================================================================

//! Automatic checks on the hands: the asset loads, IK holds lengths, planted
//! hands stay planted, nothing snaps and the idle loop has no seam.

use holll::anim::{two_bone, Cue, GestureKind, Hands, HandsInput, LedgeGrip, Pose, Rig};
use mid_math::f32::Vec3;

const FRAME: f32 = 1.0 / 60.0;

fn standing() -> HandsInput {
    HandsInput {
        dt: FRAME,
        eye: Vec3::new(0.0, 1.58, 0.0),
        grounded: true,
        ..HandsInput::default()
    }
}

fn settled() -> Hands {
    let mut hands = Hands::new();
    for _ in 0..60 {
        hands.update(&standing());
    }
    hands
}

#[test]
fn the_bundled_arms_rig_loads() {
    let rig = Rig::bundled();
    assert_eq!(rig.vertices.len(), 758);
    assert!(rig.joints.len() > 40);
    assert!(rig
        .indices
        .iter()
        .all(|i| usize::from(*i) < rig.vertices.len()));
    for name in [
        "relax",
        "guard_idle",
        "finger_gun_idle",
        "finger_gun_fire",
        "push.R",
        "push.L",
        "grab.R",
        "grab.L",
        "jab.R",
        "jab.L",
    ] {
        assert!(rig.clip(name).is_some(), "missing clip {name}");
    }
    assert!(Rig::parse(b"HARM").is_none());
}

#[test]
fn two_bone_ik_reaches_without_stretching() {
    let (root, mid, end) = (
        Vec3::ZERO,
        Vec3::new(0.3, 0.0, 0.0),
        Vec3::new(0.54, 0.0, 0.0),
    );
    let pole = Vec3::new(0.0, -1.0, 0.0);
    let target = Vec3::new(0.2, 0.25, 0.1);
    let (elbow, wrist) = two_bone(root, mid, end, target, pole);
    assert!(wrist.distance(target) < 1e-3);
    assert!((elbow.distance(root) - 0.3).abs() < 1e-3);
    assert!((wrist.distance(elbow) - 0.24).abs() < 1e-3);
    assert!(elbow.y < wrist.y, "the elbow bends toward the pole");
    let (_, far) = two_bone(root, mid, end, Vec3::new(5.0, 0.0, 0.0), pole);
    assert!(far.length() <= 0.54);
}

#[test]
fn the_idle_loop_has_no_seam() {
    let rig = Rig::bundled();
    let clip = rig.clip("relax").expect("relax");
    let length = rig.clips[clip].duration();
    let moved = |a: f32, b: f32| {
        let (a, b) = (
            Pose::sample(rig, clip, a).world(rig),
            Pose::sample(rig, clip, b).world(rig),
        );
        a.iter()
            .zip(&b)
            .map(|(x, y)| x.t.distance(y.t))
            .fold(0.0, f32::max)
    };
    assert!(moved(0.0, length) < 1e-3);
    assert!(moved(length - FRAME, length + FRAME) < 0.02);
}

#[test]
fn hands_take_a_ledge_and_stay_on_it_while_the_body_rises() {
    let mut hands = settled();
    let ledge = LedgeGrip {
        point: Vec3::new(0.0, 1.1, 0.4),
        normal: Vec3::new(0.0, 0.0, -1.0),
        progress: 0.3,
    };
    // The camera holds the eye just above an edge while climbing it.
    let mut input = HandsInput {
        eye: Vec3::new(0.0, 1.6, 0.0),
        grip: Some(ledge),
        grounded: false,
        ..standing()
    };
    for _ in 0..15 {
        hands.update(&input);
    }
    let held = [hands.palm(true), hands.palm(false)];
    assert!(
        held[0].distance(Vec3::new(0.19, 1.1, 0.46)) < 0.12,
        "{:?}",
        held[0]
    );
    assert!(
        held[1].distance(Vec3::new(-0.19, 1.1, 0.46)) < 0.12,
        "{:?}",
        held[1]
    );
    for _ in 0..8 {
        input.eye.y += 0.01;
        hands.update(&input);
        assert!(hands.palm(true).distance(held[0]) < 0.04, "left hand slid");
        assert!(
            hands.palm(false).distance(held[1]) < 0.04,
            "right hand slid"
        );
    }
}

#[test]
fn a_shot_kicks_the_gun_hand_up_then_it_settles_and_lowers() {
    let mut hands = settled();
    hands.cue(Cue::Shot { heavy: false });
    let mut heights = Vec::new();
    for _ in 0..150 {
        hands.update(&standing());
        heights.push(hands.fingertip().y);
    }
    let (peak, aimed, lowered) = (heights[5], heights[40], heights[149]);
    assert!(peak > aimed + 0.03, "kick {peak} aim {aimed}");
    assert!(aimed > lowered + 0.05, "aim {aimed} rest {lowered}");
}

#[test]
fn nothing_snaps_under_rapid_fire_punches_and_gestures() {
    let mut hands = settled();
    let mut last = hands.positions().to_vec();
    let mut worst: f32 = 0.0;
    for frame in 0..240 {
        match frame {
            0 | 12 | 24 | 36 | 48 => hands.cue(Cue::Shot { heavy: frame == 48 }),
            70 => hands.cue(Cue::Gesture(GestureKind::Slam)),
            110 => hands.cue(Cue::Punch { left: false }),
            130 => hands.cue(Cue::Punch { left: true }),
            160 => hands.cue(Cue::Gesture(GestureKind::Orb)),
            200 => hands.cue(Cue::Pull),
            _ => {}
        }
        hands.update(&HandsInput {
            pull: (frame >= 200).then(|| Vec3::new(2.0, 5.0, 20.0)),
            ..standing()
        });
        for (a, b) in last.iter().zip(hands.positions()) {
            let step = (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>().sqrt();
            worst = worst.max(step);
        }
        last.clear();
        last.extend_from_slice(hands.positions());
    }
    // A vertex never jumps more than a quick hand moves in one frame.
    assert!(worst < 0.2, "worst step {worst}");
}
