// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/anim.md, section "src/anim/mod.rs"
// ============================================================================

//! Procedural first-person hands, with no raylib: forward kinematics from the
//! arms clips, two-bone IK wherever a hand must meet something, and springs for
//! weight. Rendering only uploads the skinned result.

mod asset;
mod gesture;
mod hands;
mod ik;
mod pose;
mod recoil;
mod spring;
mod view;

pub use asset::{Rig, Trs, TEXTURE_PNG};
pub use gesture::GestureKind;
pub use hands::{Cue, Hands, HandsInput, LedgeGrip, WallTouch};
pub use ik::{rotation_between, two_bone};
pub use pose::Pose;
pub use recoil::Recoil;
pub use spring::Spring;
pub use view::{ViewPose, ViewRig, BASE_FOV};
