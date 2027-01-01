// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/world/features.rs"
// ============================================================================

//! Things in the arena that are not boxes.

use mid_math::f32::Vec3;

/// What the feet are on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Surface {
    #[default]
    Stone,
    Ice,
}

/// A flat floating ring of ice. Only its top and underside are solid.
#[derive(Clone, Copy, Debug)]
pub struct IceRing {
    pub center: Vec3,
    pub inner: f32,
    pub outer: f32,
    pub thick: f32,
}

impl IceRing {
    /// Whether a body centered over `x`, `z` with half width `slack` is over the ring.
    pub fn covers(&self, x: f32, z: f32, slack: f32) -> bool {
        let dist = (x - self.center.x).hypot(z - self.center.z);
        dist >= self.inner - slack && dist <= self.outer + slack
    }
}

/// Ice left on the floor by the Ring of Ice spell.
#[derive(Clone, Copy, Debug)]
pub struct IcePatch {
    pub center: Vec3,
    pub radius: f32,
    pub ttl: f32,
}

impl IcePatch {
    pub fn covers(&self, feet: Vec3) -> bool {
        (feet.x - self.center.x).hypot(feet.z - self.center.z) <= self.radius
            && (feet.y - self.center.y).abs() < 0.6
    }
}

/// A still ball of water that floats anyone inside it upward.
#[derive(Clone, Copy, Debug)]
pub struct WaterOrb {
    pub center: Vec3,
    pub radius: f32,
    pub ttl: f32,
}

impl WaterOrb {
    pub fn contains(&self, point: Vec3) -> bool {
        point.distance(self.center) <= self.radius
    }
}

/// A distant slab that is only drawn, to give the abyss its depth.
#[derive(Clone, Copy, Debug)]
pub struct Scenery {
    pub center: Vec3,
    pub size: Vec3,
}
