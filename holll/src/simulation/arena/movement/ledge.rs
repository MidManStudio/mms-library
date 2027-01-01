// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/movement/ledge.rs"
// ============================================================================

//! Finding an edge that can be vaulted or climbed.

use mid_math::f32::Vec3;

use super::collide::body;
use crate::simulation::arena::tuning::{HALF_WIDTH, STAND_HEIGHT, STEP_HEIGHT, VAULT_THIN};
use crate::simulation::arena::world::{Arena, Block};

/// An edge in front of a runner.
#[derive(Clone, Copy, Debug)]
pub struct Ledge {
    /// Point on the top edge, straight ahead of the body.
    pub point: Vec3,
    /// Flat unit normal of the face, pointing back at the runner.
    pub normal: Vec3,
    /// Where the feet end up.
    pub landing: Vec3,
    /// True when the obstacle is thin enough to go over instead of onto.
    pub over: bool,
}

fn axis_of(v: Vec3, axis: usize) -> f32 {
    if axis == 0 {
        v.x
    } else {
        v.z
    }
}

fn with_axis(mut v: Vec3, axis: usize, value: f32) -> Vec3 {
    if axis == 0 {
        v.x = value;
    } else {
        v.z = value;
    }
    v
}

/// Distance along `dir` at which the body would touch `block`, and the axis of
/// the face it touches.
fn touch(feet: Vec3, dir: Vec3, block: &Block) -> Option<(f32, usize)> {
    let mut near = f32::NEG_INFINITY;
    let mut far = f32::INFINITY;
    let mut face = 0;
    for axis in [0, 2] {
        let low = axis_of(block.bounds.min, axis) - HALF_WIDTH;
        let high = axis_of(block.bounds.max, axis) + HALF_WIDTH;
        let start = axis_of(feet, axis);
        let step = axis_of(dir, axis);
        if step.abs() < 1e-5 {
            if start <= low || start >= high {
                return None;
            }
            continue;
        }
        let (mut enter, mut leave) = ((low - start) / step, (high - start) / step);
        if enter > leave {
            std::mem::swap(&mut enter, &mut leave);
        }
        if enter > near {
            near = enter;
            face = axis;
        }
        far = far.min(leave);
    }
    // A body pressed against the face starts a hair inside it.
    (far > 0.0 && near <= far && near > -0.1).then_some((near.max(0.0), face))
}

/// The nearest edge within `reach` along the flat unit `dir`, no more than
/// `max_rise` above the feet, with room to get there.
pub fn find_ledge(
    arena: &Arena,
    feet: Vec3,
    dir: Vec3,
    reach: f32,
    max_rise: f32,
) -> Option<Ledge> {
    let mut best: Option<(f32, usize, &Block)> = None;
    for block in arena.blocks.iter().filter(|b| b.is_solid()) {
        let rise = block.bounds.max.y - feet.y;
        if rise <= STEP_HEIGHT || rise > max_rise || block.bounds.min.y > feet.y + STAND_HEIGHT {
            continue;
        }
        let Some((dist, axis)) = touch(feet, dir, block) else {
            continue;
        };
        // Only faces the runner is more or less looking at.
        if dist <= reach && axis_of(dir, axis).abs() > 0.55 && best.is_none_or(|b| dist < b.0) {
            best = Some((dist, axis, block));
        }
    }
    let (dist, axis, block) = best?;
    let sign = axis_of(dir, axis).signum();
    let top = block.bounds.max.y;
    let (low, high) = (
        axis_of(block.bounds.min, axis),
        axis_of(block.bounds.max, axis),
    );
    let (face, back) = if sign > 0.0 { (low, high) } else { (high, low) };
    let side = 2 - axis;
    let contact = feet + dir * dist;
    let lateral = axis_of(contact, side).clamp(
        axis_of(block.bounds.min, side) + 0.1,
        axis_of(block.bounds.max, side) - 0.1,
    );
    let mut point = with_axis(with_axis(Vec3::ZERO, axis, face), side, lateral);
    point.y = top;
    let normal = with_axis(Vec3::ZERO, axis, -sign);
    // Going over only makes sense with something to land on past it.
    let mut beyond = with_axis(point, axis, back + sign * (HALF_WIDTH + 0.6));
    beyond.y = top + 0.05;
    let floored = arena.raycast(beyond, -Vec3::Y, 5.0).is_some();
    let over = high - low <= VAULT_THIN && floored;
    let mut landing = point;
    if over {
        landing = with_axis(landing, axis, back + sign * (HALF_WIDTH + 0.15));
        landing.y = top + 0.05;
    } else {
        // Onto the middle of a thin wall, or just past the edge of a deep one.
        let inward = (HALF_WIDTH + 0.25).min((high - low) * 0.5);
        landing = with_axis(landing, axis, face + sign * inward);
    }
    let above_start = Vec3::new(feet.x, top + 0.02, feet.z);
    let clear = arena.is_clear(&body(landing, STAND_HEIGHT))
        && arena.is_clear(&body(above_start, STAND_HEIGHT));
    clear.then_some(Ledge {
        point,
        normal,
        landing,
        over,
    })
}
