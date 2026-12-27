// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/aabb.rs"
// ============================================================================
use mid_math::f32::Vec3;

/// Slack so that resting against a face does not count as overlapping it.
const EPSILON: f32 = 0.001;

/// A box aligned with the axes, stored as its two corners.
#[derive(Clone, Copy, Debug)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn new(min: Vec3, max: Vec3) -> Aabb {
        Aabb { min, max }
    }

    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn size(&self) -> Vec3 {
        self.max - self.min
    }

    pub fn overlaps(&self, other: &Aabb) -> bool {
        let (a_min, a_max) = (self.min.to_array(), self.max.to_array());
        let (b_min, b_max) = (other.min.to_array(), other.max.to_array());
        (0..3).all(|axis| {
            a_min[axis] < b_max[axis] - EPSILON && a_max[axis] > b_min[axis] + EPSILON
        })
    }
}
