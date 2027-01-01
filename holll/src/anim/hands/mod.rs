// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/anim.md, section "src/anim/hands/mod.rs"
// ============================================================================

//! The first-person hands: what they are doing, how they sway, and the skinned
//! mesh that results, placed in the world.

mod layers;

use mid_math::f32::{Quat, Vec3};

use super::asset::{Rig, Trs};
use super::gesture::GestureKind;
use super::ik::Chain;
use super::pose::Pose;
use super::recoil::Recoil;
use super::spring::Spring;
use crate::simulation::arena::spells::SpellId;

/// The ledge both hands hold while vaulting.
#[derive(Clone, Copy, Debug)]
pub struct LedgeGrip {
    /// Point on the top edge ahead of the body.
    pub point: Vec3,
    /// Flat normal of the face, toward the player.
    pub normal: Vec3,
    pub progress: f32,
}

/// A wall the player is sliding down.
#[derive(Clone, Copy, Debug)]
pub struct WallTouch {
    pub point: Vec3,
    pub normal: Vec3,
}

/// Everything the hands react to in one frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct HandsInput {
    pub dt: f32,
    pub eye: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
    pub velocity: Vec3,
    pub grounded: bool,
    pub sliding: bool,
    pub swimming: bool,
    pub grip: Option<LedgeGrip>,
    pub wall: Option<WallTouch>,
    /// What Force Pull is pulling on.
    pub pull: Option<Vec3>,
    /// Fists up: the shield is raised or the magma is lit.
    pub guard: bool,
}

/// A one-off moment the hands play.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cue {
    /// A revolver shot; heavy ones kick harder.
    Shot {
        heavy: bool,
    },
    Gesture(GestureKind),
    Punch {
        left: bool,
    },
    Pull,
    Jumped,
    Landed,
    Dashed,
}

impl Cue {
    /// How each spell is thrown.
    pub fn for_spell(spell: SpellId) -> Option<Cue> {
        use GestureKind as G;
        Some(match spell {
            SpellId::Fireball
            | SpellId::GlassBall
            | SpellId::ElectricZap
            | SpellId::TripleLight => Cue::Shot { heavy: false },
            SpellId::AntimatterBeam => Cue::Shot { heavy: true },
            SpellId::WindSlice => Cue::Gesture(G::Slash),
            SpellId::LightAxe => Cue::Gesture(G::Throw),
            SpellId::LightningBird => Cue::Gesture(G::Loft),
            SpellId::RingOfIce | SpellId::WindGeyser => Cue::Gesture(G::Slam),
            SpellId::StoneWall => Cue::Gesture(G::Raise),
            SpellId::GlassPlatform => Cue::Gesture(G::Place),
            SpellId::BigWaterBall => Cue::Gesture(G::Orb),
            // The guard pose and the pull have their own handling.
            SpellId::ForceShield | SpellId::ForcePull | SpellId::MagmaHands => return None,
        })
    }
}

/// One arm's chain, masks and running actions.
#[derive(Clone, Debug)]
struct Arm {
    chain: Chain,
    all: Vec<bool>,
    fingers: Vec<bool>,
    finger_local: Vec3,
    palm_local: Vec3,
    tip: usize,
    gesture: Option<(GestureKind, f32)>,
    punch: Option<f32>,
    grip: Spring,
    /// Last ledge spot held, so the hand can let go smoothly.
    grip_at: Vec3,
    grip_fingers: Vec3,
    wall: Spring,
    wall_at: Vec3,
    wall_normal: Vec3,
}

/// The animated hands. Rendering reads the skinned mesh and the placement.
#[derive(Clone, Debug)]
pub struct Hands {
    rig: &'static Rig,
    time: f32,
    arms: [Arm; 2],
    open: Pose,
    fist: Pose,
    recoil: Recoil,
    aim: Spring,
    /// The left hand bracing under the gun hand.
    brace: Spring,
    guard: Spring,
    pull: Option<(f32, Vec3)>,
    lag: [Spring; 2],
    last_look: Option<(f32, f32)>,
    bob: Spring,
    stride: f32,
    dip: Spring,
    surge: Spring,
    slide: Spring,
    positions: Vec<[f32; 3]>,
    normals: Vec<[f32; 3]>,
    to_world: Trs,
    palms: [Vec3; 2],
    fingertip: Vec3,
}

impl Arm {
    fn new(rig: &Rig, side: char) -> Arm {
        let find = |name: &str| rig.joint(&format!("{name}.{side}")).unwrap_or(0);
        let suffix = format!(".{side}");
        let all: Vec<bool> = rig
            .joints
            .iter()
            .map(|j| j.name.ends_with(&suffix))
            .collect();
        let fingers = rig
            .joints
            .iter()
            .zip(&all)
            .map(|(j, mine)| *mine && (j.name.starts_with("f_") || j.name.starts_with("thumb")))
            .collect();
        let bind = |joint: usize| rig.joints[joint].inverse_bind.inverse();
        let hand = bind(find("hand"));
        let local = |v: Vec3| hand.r.conjugate().rotate(v).normalize_or_zero();
        let finger = bind(find("f_middle.01")).t - hand.t;
        let across = bind(find("f_pinky.01")).t - bind(find("f_index.01")).t;
        // The cross product faces out of the palm on the right hand and out of
        // the back on the left.
        let palm = finger.cross(across) * if side == 'R' { 1.0 } else { -1.0 };
        Arm {
            chain: Chain {
                upper: find("upper_arm"),
                fore: find("forearm"),
                hand: find("hand"),
            },
            all,
            fingers,
            finger_local: local(finger),
            palm_local: local(palm),
            tip: find("f_index.03"),
            gesture: None,
            punch: None,
            grip: Spring::default(),
            grip_at: Vec3::ZERO,
            grip_fingers: Vec3::Z,
            wall: Spring::default(),
            wall_at: Vec3::ZERO,
            wall_normal: Vec3::X,
        }
    }
}

/// Seconds a punch animation lasts.
const PUNCH_TIME: f32 = 0.34;
/// Seconds the Force Pull reach and yank last.
const PULL_ANIM: f32 = 0.62;

impl Default for Hands {
    fn default() -> Self {
        Self::new()
    }
}

impl Hands {
    pub fn new() -> Hands {
        let rig = Rig::bundled();
        let arms = [Arm::new(rig, 'L'), Arm::new(rig, 'R')];
        let clip = |name: &str| rig.clip(name).unwrap_or(0);
        let mut open = Pose::sample(rig, clip("push.R"), 0.35);
        open.blend(&Pose::sample(rig, clip("push.L"), 0.35), &arms[0].all, 1.0);
        let fist = Pose::sample(rig, clip("guard_idle"), 0.0);
        let mut hands = Hands {
            rig,
            time: 0.0,
            arms,
            open,
            fist,
            recoil: Recoil::default(),
            aim: Spring::default(),
            brace: Spring::default(),
            guard: Spring::default(),
            pull: None,
            lag: [Spring::default(); 2],
            last_look: None,
            bob: Spring::default(),
            stride: 0.0,
            dip: Spring::default(),
            surge: Spring::default(),
            slide: Spring::default(),
            positions: Vec::new(),
            normals: Vec::new(),
            to_world: Trs::IDENTITY,
            palms: [Vec3::ZERO; 2],
            fingertip: Vec3::ZERO,
        };
        hands.update(&HandsInput::default());
        hands
    }

    pub fn rig(&self) -> &'static Rig {
        self.rig
    }

    /// Skinned vertex positions, in rig space.
    pub fn positions(&self) -> &[[f32; 3]] {
        &self.positions
    }

    pub fn normals(&self) -> &[[f32; 3]] {
        &self.normals
    }

    /// Where the rig sits in the world this frame.
    pub fn to_world(&self) -> Trs {
        self.to_world
    }

    /// World position of the left and right palms.
    pub fn palm(&self, left: bool) -> Vec3 {
        self.palms[usize::from(!left)]
    }

    /// World position of the right index fingertip, the muzzle of the revolver.
    pub fn fingertip(&self) -> Vec3 {
        self.fingertip
    }

    /// Muzzle flash strength after a shot, 1 fading to 0.
    pub fn flash(&self) -> f32 {
        (1.0 - self.recoil.since() / 0.08).clamp(0.0, 1.0)
    }

    pub fn cue(&mut self, cue: Cue) {
        match cue {
            Cue::Shot { heavy } => {
                self.recoil.fire(if heavy { 1.35 } else { 1.0 });
                self.arms[1].gesture = None;
            }
            Cue::Gesture(kind) => {
                for (arm, takes_part) in self.arms.iter_mut().zip(kind.arms()) {
                    if takes_part {
                        arm.gesture = Some((kind, 0.0));
                    }
                }
            }
            Cue::Punch { left } => self.arms[usize::from(!left)].punch = Some(0.0),
            Cue::Pull => self.pull = Some((0.0, self.to_world.apply(self.rig.eye))),
            Cue::Jumped => self.dip.velocity += 0.45,
            Cue::Landed => self.dip.velocity -= 0.6,
            Cue::Dashed => self.surge.velocity -= 1.8,
        }
    }

    pub fn update(&mut self, input: &HandsInput) {
        let dt = input.dt.clamp(0.0, 0.05);
        self.advance(dt);
        self.sway(input, dt);
        self.to_world = self.place(input);
        let pose = self.pose(input, dt);
        self.skin(&pose);
    }

    fn advance(&mut self, dt: f32) {
        self.time += dt;
        self.recoil.update(dt);
        for arm in &mut self.arms {
            arm.gesture = arm
                .gesture
                .map(|(kind, t)| (kind, t + dt))
                .filter(|(kind, t)| *t < kind.duration());
            arm.punch = arm.punch.map(|t| t + dt).filter(|t| *t < PUNCH_TIME);
        }
        self.pull = self
            .pull
            .map(|(t, at)| (t + dt, at))
            .filter(|(t, _)| *t < PULL_ANIM);
    }

    fn sway(&mut self, input: &HandsInput, dt: f32) {
        // Hands trail a turning camera a little.
        let (yaw, pitch) = self.last_look.unwrap_or((input.yaw, input.pitch));
        self.last_look = Some((input.yaw, input.pitch));
        let turn = [input.yaw - yaw, input.pitch - pitch];
        for (spring, delta) in self.lag.iter_mut().zip(turn) {
            spring.value = (spring.value + delta * 0.12).clamp(-0.05, 0.05);
            spring.update(0.0, 0.06, dt);
        }
        let speed = input.velocity.x.hypot(input.velocity.z);
        let running = input.grounded && !input.sliding && speed > 2.0;
        self.bob.update(if running { 1.0 } else { 0.0 }, 0.1, dt);
        // About 2.8 steps a second at a run.
        self.stride += dt * std::f32::consts::TAU * 1.4 * (speed / 10.0).clamp(0.5, 1.4);
        self.dip.update(0.0, 0.09, dt);
        self.surge.update(0.0, 0.07, dt);
        self.slide
            .update(if input.sliding { 1.0 } else { 0.0 }, 0.08, dt);
        self.guard
            .update(if input.guard { 1.0 } else { 0.0 }, 0.07, dt);
    }

    /// The rig to world transform: the camera, plus the weight of the hands.
    fn place(&self, input: &HandsInput) -> Trs {
        let look = Quat::from_axis_angle(Vec3::Y, input.yaw)
            * Quat::from_axis_angle(Vec3::X, -input.pitch)
            * Quat::from_axis_angle(Vec3::Z, input.roll + 0.09 * self.slide.value);
        let breathe = (self.time * 1.7).sin() * 0.004;
        let swim = if input.swimming {
            (self.time * 2.3).sin() * 0.018
        } else {
            0.0
        };
        // View space offset, then mirrored into rig space where right is -x.
        let x = self.lag[0].value + self.stride.sin() * 0.012 * self.bob.value;
        let y = self.lag[1].value
            + (self.stride * 2.0).sin() * 0.01 * self.bob.value
            + self.dip.value
            + breathe
            + swim
            - 0.03 * self.slide.value
            + 0.04;
        let offset = Vec3::new(-x, y, self.surge.value + 0.02);
        Trs {
            t: input.eye + look.rotate(offset - self.rig.eye),
            r: look,
        }
    }

    fn skin(&mut self, pose: &Pose) {
        let world = pose.world(self.rig);
        let matrices: Vec<[Vec3; 4]> = world
            .iter()
            .zip(&self.rig.joints)
            .map(|(placed, joint)| {
                let m = placed.then(joint.inverse_bind);
                [
                    m.r.rotate(Vec3::X),
                    m.r.rotate(Vec3::Y),
                    m.r.rotate(Vec3::Z),
                    m.t,
                ]
            })
            .collect();
        self.positions.clear();
        self.normals.clear();
        for vertex in &self.rig.vertices {
            let (p, n) = (vertex.position, vertex.normal);
            let mut position = Vec3::ZERO;
            let mut normal = Vec3::ZERO;
            for (joint, weight) in vertex.joints.iter().zip(vertex.weights) {
                if weight <= 0.0 {
                    continue;
                }
                let [x, y, z, t] = matrices[*joint as usize];
                position += (x * p.x + y * p.y + z * p.z + t) * weight;
                normal += (x * n.x + y * n.y + z * n.z) * weight;
            }
            let normal = normal.normalize_or_zero();
            self.positions.push([position.x, position.y, position.z]);
            self.normals.push([normal.x, normal.y, normal.z]);
        }
        for (i, arm) in self.arms.iter().enumerate() {
            let hand = world[arm.chain.hand];
            let palm = hand.apply(arm.finger_local * 0.07 + arm.palm_local * 0.03);
            self.palms[i] = self.to_world.apply(palm);
        }
        let tip = world[self.arms[1].tip];
        self.fingertip = self
            .to_world
            .apply(tip.apply(self.arms[1].finger_local * 0.025));
    }
}
