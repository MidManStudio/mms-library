// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/shared/player.rs"
// ============================================================================
//! The walker: movement, the three camera views and the low-poly body.

use std::f32::consts::{FRAC_PI_2, PI};

use mid_math::Vec3;

use crate::shared::config::{CIRCUIT_RADIUS, WORLD_SIZE};
use crate::shared::input::Controls;
use crate::shared::meshing::{self, MeshData};
use crate::shared::settings::ViewMode;

const WALK: f32 = 4.0;
const RUN: f32 = 8.5;
const GRAVITY: f32 = 16.0;
const JUMP: f32 = 6.0;
/// The tallest rise walked up without jumping.
const CLIMB: f32 = 1.2;
const RADIUS: f32 = 0.35;

/// What the walker needs to know about the scene.
pub struct Env<'a> {
    pub surface: &'a dyn Fn(f32, f32) -> f32,
    pub push: &'a dyn Fn(&mut [f32; 2], f32),
    pub water: f32,
}

#[derive(Default)]
pub struct Player {
    /// Position of the feet.
    pub pos: [f32; 3],
    /// Camera heading and tilt.
    pub yaw: f32,
    pub pitch: f32,
    /// Way the body faces.
    facing: f32,
    rise: f32,
    /// Distance walked, which drives the step animation.
    stride: f32,
    moving: f32,
    running: bool,
    grounded: bool,
}

impl Player {
    pub fn new(env: &Env) -> Self {
        // The first dry spot walking outwards from the centre.
        let centre = WORLD_SIZE as f32 / 2.0;
        let x = (0..100)
            .map(|i| centre + i as f32)
            .find(|&x| (env.surface)(x, centre) > env.water + 0.5)
            .unwrap_or(centre);
        Self {
            pos: [x, (env.surface)(x, centre), centre],
            pitch: -0.18,
            grounded: true,
            ..Self::default()
        }
    }

    pub fn update(&mut self, env: &Env, view: ViewMode, c: &Controls, time: f32, dt: f32) {
        let edge = WORLD_SIZE as f32 - 2.0;
        if view == ViewMode::Circuit {
            let angle = time * 0.055;
            let centre = WORLD_SIZE as f32 / 2.0;
            let x = centre + CIRCUIT_RADIUS * angle.cos();
            let z = centre + CIRCUIT_RADIUS * angle.sin();
            self.pos = [x, (env.surface)(x, z).max(env.water), z];
            (self.yaw, self.facing, self.pitch) = (angle + FRAC_PI_2, angle + FRAC_PI_2, -0.14);
            (self.moving, self.running) = (0.8, false);
            self.stride += 3.0 * dt;
            return;
        }
        self.yaw += c.look.0 * 0.006;
        self.pitch = (self.pitch - c.look.1 * 0.004).clamp(-1.1, 0.8);

        let strength = c.side.hypot(c.forward).min(1.0);
        let wading = self.pos[1] < env.water - 0.25;
        self.running = c.run;
        let speed = if c.run { RUN } else { WALK } * if wading { 0.55 } else { 1.0 };
        if strength > 0.05 {
            let (sin, cos) = self.yaw.sin_cos();
            // Right of the heading is (-sin, cos).
            let dir = (
                cos * c.forward - sin * c.side,
                sin * c.forward + cos * c.side,
            );
            let step = speed * dt;
            // One axis at a time, so a cliff is slid along rather than stuck to.
            let x = self.pos[0] + dir.0 * step;
            if (env.surface)(x, self.pos[2]) - self.pos[1] < CLIMB {
                self.pos[0] = x;
            }
            let z = self.pos[2] + dir.1 * step;
            if (env.surface)(self.pos[0], z) - self.pos[1] < CLIMB {
                self.pos[2] = z;
            }
            let want = dir.1.atan2(dir.0);
            let turn = (want - self.facing + PI).rem_euclid(2.0 * PI) - PI;
            self.facing += turn * (dt * 12.0).min(1.0);
            self.stride += step * strength;
        }
        let mut flat = [self.pos[0], self.pos[2]];
        (env.push)(&mut flat, RADIUS);
        self.pos[0] = flat[0].clamp(2.0, edge);
        self.pos[2] = flat[1].clamp(2.0, edge);
        self.moving += (strength - self.moving) * (dt * 8.0).min(1.0);

        // Deep water is swum: the body floats with its head out.
        let ground = (env.surface)(self.pos[0], self.pos[2]).max(env.water - 1.15);
        if c.jump && self.grounded {
            self.rise = JUMP;
            self.grounded = false;
        }
        self.rise -= GRAVITY * dt;
        let y = self.pos[1] + self.rise * dt;
        let gap = y - ground;
        // Stick to slopes going down; fall only off real drops.
        if gap <= 0.0 || (self.grounded && self.rise <= 0.0 && gap < 0.45) {
            // Steps up are climbed quickly rather than snapped.
            self.pos[1] = if ground - self.pos[1] > 0.15 {
                ground.min(self.pos[1] + 9.0 * dt)
            } else {
                ground
            };
            self.rise = 0.0;
            self.grounded = true;
        } else {
            self.pos[1] = y;
            self.grounded = false;
        }
    }

    fn forward(&self) -> [f32; 3] {
        let flat = self.pitch.cos();
        [
            self.yaw.cos() * flat,
            self.pitch.sin(),
            self.yaw.sin() * flat,
        ]
    }

    /// Eye and look-at point for a view.
    pub fn camera(&self, env: &Env, view: ViewMode) -> (Vec3, Vec3) {
        let f = self.forward();
        let [x, y, z] = self.pos;
        match view {
            ViewMode::First => {
                let bob = (self.stride * PI * 2.0 / 1.5).sin() * 0.045 * self.moving;
                let eye = [x, y + 1.65 + bob, z];
                (
                    Vec3::new(eye[0], eye[1], eye[2]),
                    Vec3::new(eye[0] + f[0], eye[1] + f[1], eye[2] + f[2]),
                )
            }
            ViewMode::Third => {
                let head = [x, y + 1.45, z];
                let want = [x - f[0] * 4.8, y + 2.0 - f[1] * 4.8, z - f[2] * 4.8];
                let eye = spring_arm(env, head, want);
                (
                    Vec3::new(eye[0], eye[1], eye[2]),
                    Vec3::new(head[0], head[1], head[2]),
                )
            }
            ViewMode::Circuit => {
                let eye = Vec3::new(x, y + 2.8, z);
                (eye, Vec3::new(x + f[0], y + 2.8 + f[1], z + f[2]))
            }
        }
    }

    /// Feet and the radius grass parts within.
    pub fn pusher(&self, view: ViewMode) -> [f32; 4] {
        let radius = match view {
            ViewMode::Circuit => 0.01,
            _ if self.running => 1.5,
            _ => 1.0,
        };
        [self.pos[0], self.pos[1], self.pos[2], radius]
    }

    /// Body part and its transform: indices into `body()`.
    pub fn pose(&self) -> [(usize, [f32; 16]); 6] {
        let swing = if self.grounded {
            (self.stride * PI / 0.75).sin() * 0.75 * self.moving.min(1.0)
        } else {
            0.55
        };
        let (sin, cos) = self.facing.sin_cos();
        let at = |part: usize, up: f32, side: f32, angle: f32| {
            let pivot = [
                self.pos[0] - sin * side,
                self.pos[1] + up,
                self.pos[2] + cos * side,
            ];
            (part, transform(pivot, self.facing, angle))
        };
        [
            at(0, 0.80, 0.0, 0.0),
            at(1, 1.46, 0.0, 0.0),
            at(2, 0.82, -0.13, swing),
            at(2, 0.82, 0.13, -swing),
            at(3, 1.40, -0.32, -swing * 0.8),
            at(3, 1.40, 0.32, swing * 0.8),
        ]
    }
}

/// The point closest to `want`, on the line from the head, that the ground and
/// water leave clear, so the camera never looks from inside a wall.
fn spring_arm(env: &Env, head: [f32; 3], want: [f32; 3]) -> [f32; 3] {
    let clear = |p: [f32; 3]| {
        // A small footprint keeps the near plane out of cube walls.
        [(-0.3, 0.0), (0.3, 0.0), (0.0, -0.3), (0.0, 0.3)]
            .iter()
            .all(|&(dx, dz)| p[1] > (env.surface)(p[0] + dx, p[2] + dz).max(env.water) + 0.25)
    };
    let mut eye = head;
    for step in 1..=24 {
        let t = step as f32 / 24.0;
        let p: [f32; 3] = std::array::from_fn(|i| head[i] + (want[i] - head[i]) * t);
        if clear(p) {
            eye = p;
        } else if t > 0.3 {
            break;
        }
    }
    // Blocked right behind the head: look over it from just above.
    if (eye[1] - head[1]).abs() < 0.01 && (eye[0] - head[0]).abs() < 0.01 {
        eye[1] += 1.2;
    }
    eye
}

/// Column-major: swing about the body's side axis, then turn to `yaw` so that
/// the model's +x faces the way of travel, then move to `at`.
fn transform(at: [f32; 3], yaw: f32, swing: f32) -> [f32; 16] {
    let (sy, cy) = yaw.sin_cos();
    let (ss, cs) = swing.sin_cos();
    [
        cs * cy,
        ss,
        cs * sy,
        0.0,
        -ss * cy,
        cs,
        -ss * sy,
        0.0,
        -sy,
        0.0,
        cy,
        0.0,
        at[0],
        at[1],
        at[2],
        1.0,
    ]
}

/// Torso, head with hat, leg and arm, each with its joint at the origin.
pub fn body() -> [MeshData; 4] {
    let part = |boxes: &[([f32; 3], [f32; 3], [f32; 3])]| {
        let mut mesh = MeshData::default();
        for &(low, high, albedo) in boxes {
            meshing::cuboid(&mut mesh, low, high, albedo);
        }
        mesh
    };
    let tunic = [0.70, 0.20, 0.14];
    let straw = [0.86, 0.68, 0.30];
    [
        part(&[
            ([-0.15, 0.08, -0.24], [0.15, 0.66, 0.24], tunic),
            ([-0.16, 0.0, -0.25], [0.16, 0.09, 0.25], [0.20, 0.13, 0.08]),
        ]),
        part(&[
            ([-0.15, 0.0, -0.15], [0.15, 0.30, 0.15], [0.82, 0.60, 0.44]),
            ([-0.27, 0.27, -0.27], [0.27, 0.32, 0.27], straw),
            ([-0.15, 0.32, -0.15], [0.15, 0.44, 0.15], straw),
        ]),
        part(&[
            ([-0.11, -0.66, -0.10], [0.11, 0.0, 0.10], [0.22, 0.21, 0.28]),
            (
                [-0.11, -0.82, -0.11],
                [0.17, -0.66, 0.11],
                [0.25, 0.16, 0.09],
            ),
        ]),
        part(&[
            ([-0.08, -0.42, -0.08], [0.08, 0.02, 0.08], tunic),
            (
                [-0.07, -0.62, -0.07],
                [0.07, -0.42, 0.07],
                [0.82, 0.60, 0.44],
            ),
        ]),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn walk(surface: &dyn Fn(f32, f32) -> f32, c: Controls, seconds: f32) -> Player {
        let env = Env {
            surface,
            push: &|_, _| {},
            water: -10.0,
        };
        let mut player = Player::new(&env);
        for _ in 0..(seconds * 60.0) as usize {
            player.update(&env, ViewMode::Third, &c, 0.0, 1.0 / 60.0);
        }
        player
    }

    fn ahead() -> Controls {
        Controls {
            forward: 1.0,
            ..Controls::default()
        }
    }

    #[test]
    fn walking_follows_the_heading() {
        let player = walk(&|_, _| 0.0, ahead(), 1.0);
        assert!(
            (player.pos[0] - (128.0 + WALK)).abs() < 0.2,
            "{:?}",
            player.pos
        );
        assert!((player.pos[2] - 128.0).abs() < 0.01);
    }

    #[test]
    fn cliffs_block_and_steps_are_climbed() {
        let cliff = walk(&|x, _| if x > 130.0 { 3.0 } else { 0.0 }, ahead(), 2.0);
        assert!(cliff.pos[0] <= 130.0 && cliff.pos[1] == 0.0);
        let step = walk(&|x, _| if x > 130.0 { 1.0 } else { 0.0 }, ahead(), 2.0);
        assert!(step.pos[0] > 133.0 && (step.pos[1] - 1.0).abs() < 1e-3);
    }

    #[test]
    fn a_jump_rises_and_lands() {
        let env = Env {
            surface: &|_, _| 0.0,
            push: &|_, _| {},
            water: -10.0,
        };
        let mut player = Player::new(&env);
        let jump = Controls {
            jump: true,
            ..Controls::default()
        };
        player.update(&env, ViewMode::Third, &jump, 0.0, 1.0 / 60.0);
        let mut top = 0.0f32;
        for _ in 0..90 {
            player.update(&env, ViewMode::Third, &Controls::default(), 0.0, 1.0 / 60.0);
            top = top.max(player.pos[1]);
        }
        assert!(
            top > 0.8 && player.pos[1] == 0.0 && player.grounded,
            "{top}"
        );
    }

    #[test]
    fn the_camera_stops_short_of_a_wall() {
        let env = Env {
            surface: &|x, _| if x < 126.0 { 5.0 } else { 0.0 },
            push: &|_, _| {},
            water: -10.0,
        };
        let eye = spring_arm(&env, [128.0, 1.45, 128.0], [123.2, 3.0, 128.0]);
        assert!(eye[0] > 126.2 && eye[0] < 128.0, "{eye:?}");
    }

    #[test]
    fn the_body_faces_the_way_of_travel() {
        // Facing +z, the model's +x axis must point along +z.
        let m = transform([0.0; 3], FRAC_PI_2, 0.0);
        assert!(m[0].abs() < 1e-6 && (m[2] - 1.0).abs() < 1e-6);
        // A positive swing moves a hanging foot forwards.
        let m = transform([0.0; 3], 0.0, 0.5);
        assert!(m[4] * -0.8 > 0.0);
    }
}
