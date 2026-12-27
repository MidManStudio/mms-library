// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/aabb.rs"
// ============================================================================

use super::vec3::Vec3;

/// Slack so that resting against a face does not count as overlapping it.
const EPSILON: f32 = 0.001;

/// A box aligned with the axes, stored as its two corners.
#[derive(Clone, Copy, Debug, PartialEq)]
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

    pub fn contains_point(&self, point: Vec3) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
            && point.z >= self.min.z
            && point.z <= self.max.z
    }

    /// Distance to the nearest hit along a unit ray, up to `max_dist`.
    pub fn ray_intersect(&self, origin: Vec3, dir: Vec3, max_dist: f32) -> Option<f32> {
        let orig = origin.to_array();
        let d = dir.to_array();
        let bmin = self.min.to_array();
        let bmax = self.max.to_array();
        let mut t_min = 0.0f32;
        let mut t_max = max_dist;
        for axis in 0..3 {
            if d[axis].abs() < 1e-6 {
                if orig[axis] < bmin[axis] || orig[axis] > bmax[axis] {
                    return None;
                }
            } else {
                let inv = 1.0 / d[axis];
                let mut t1 = (bmin[axis] - orig[axis]) * inv;
                let mut t2 = (bmax[axis] - orig[axis]) * inv;
                if t1 > t2 {
                    std::mem::swap(&mut t1, &mut t2);
                }
                t_min = t_min.max(t1);
                t_max = t_max.min(t2);
                if t_min > t_max {
                    return None;
                }
            }
        }
        (t_min <= max_dist && t_max >= 0.0).then_some(t_min)
    }
}
