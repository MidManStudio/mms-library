// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/movement/mod.rs"
// ============================================================================

//! The player's body in the arena: run, slide, jump, vault, wall bounce,
//! dash, swim and pull, stepped at a fixed rate.

mod burst;
mod collide;
mod input;
mod jump;
mod ledge;
mod slide;
mod steer;
mod vault;

use mid_math::f32::Vec3;

pub use burst::Pull;
pub use input::{facing, MoveEvent, MoveInput, RunnerModifiers};
pub use ledge::{find_ledge, Ledge};
pub use vault::Vault;

use crate::simulation::arena::tuning::{
    COYOTE_TIME, EYE_HEIGHT_SLIDE, EYE_HEIGHT_STAND, GRAVITY, JUMP_BUFFER, KILL_HEIGHT,
    SLIDE_HEIGHT, STAND_HEIGHT, WALL_SLIDE_SPEED,
};
use crate::simulation::arena::world::{Aabb, Arena, Surface};

#[derive(Clone, Copy, Debug)]
pub struct Runner {
    position: Vec3,
    velocity: Vec3,
    yaw: f32,
    grounded: bool,
    surface: Surface,
    sliding: bool,
    ice_slide: bool,
    slide_time: f32,
    slide_released: bool,
    wall: Vec3,
    wall_point: Vec3,
    wall_time: f32,
    wall_pushing: bool,
    used_wall: Vec3,
    coyote: f32,
    jump_buffer: f32,
    vault: Option<Vault>,
    dash_time: f32,
    dash_cooldown: f32,
    dash_exit: f32,
    air_dash_used: bool,
    pull: Option<Pull>,
    in_water: bool,
}

impl Runner {
    pub fn new(position: Vec3) -> Runner {
        Runner {
            position,
            velocity: Vec3::ZERO,
            yaw: 0.0,
            grounded: false,
            surface: Surface::Stone,
            sliding: false,
            ice_slide: false,
            slide_time: 0.0,
            slide_released: true,
            wall: Vec3::ZERO,
            wall_point: Vec3::ZERO,
            wall_time: 0.0,
            wall_pushing: false,
            used_wall: Vec3::ZERO,
            coyote: 0.0,
            jump_buffer: 0.0,
            vault: None,
            dash_time: 0.0,
            dash_cooldown: 0.0,
            dash_exit: 0.0,
            air_dash_used: false,
            pull: None,
            in_water: false,
        }
    }

    pub fn reset(&mut self, position: Vec3) {
        *self = Runner::new(position);
    }

    /// Where the feet are.
    pub fn position(&self) -> Vec3 {
        self.position
    }

    pub fn eye_position(&self) -> Vec3 {
        let eye = if self.sliding {
            EYE_HEIGHT_SLIDE
        } else {
            EYE_HEIGHT_STAND
        };
        self.position + Vec3::new(0.0, eye, 0.0)
    }

    pub fn velocity(&self) -> Vec3 {
        self.velocity
    }

    pub fn add_impulse(&mut self, impulse: Vec3) {
        self.velocity += impulse;
        if impulse.y > 0.5 {
            self.grounded = false;
        }
    }

    /// Speed over the floor, ignoring rising or falling.
    pub fn speed(&self) -> f32 {
        self.velocity.x.hypot(self.velocity.z)
    }

    pub fn grounded(&self) -> bool {
        self.grounded
    }

    pub fn surface(&self) -> Surface {
        self.surface
    }

    pub fn sliding(&self) -> bool {
        self.sliding
    }

    pub fn dashing(&self) -> bool {
        self.dash_time > 0.0
    }

    pub fn in_water(&self) -> bool {
        self.in_water
    }

    pub fn pulling(&self) -> Option<Pull> {
        self.pull
    }

    pub fn vault(&self) -> Option<&Vault> {
        self.vault.as_ref()
    }

    /// Seconds until the next dash is ready.
    pub fn dash_cooldown(&self) -> f32 {
        self.dash_cooldown
    }

    pub fn is_wall_sliding(&self) -> bool {
        self.wall_time > 0.0 && self.wall_pushing && !self.grounded && self.velocity.y < 0.0
    }

    /// The normal of a wall close enough to jump from.
    pub fn wall(&self) -> Option<Vec3> {
        (self.wall_time > 0.0 && !self.grounded).then_some(self.wall)
    }

    /// A point on that wall at chest height, for a hand to rest on.
    pub fn wall_point(&self) -> Option<Vec3> {
        self.wall().map(|_| self.wall_point)
    }

    pub fn fallen(&self) -> bool {
        self.position.y < KILL_HEIGHT
    }

    pub fn height(&self) -> f32 {
        if self.sliding {
            SLIDE_HEIGHT
        } else {
            STAND_HEIGHT
        }
    }

    pub fn bounds(&self) -> Aabb {
        collide::body(self.position, self.height())
    }

    fn set_speed(&mut self, wanted: f32) {
        let speed = self.speed();
        if speed > 0.0 {
            self.velocity.x *= wanted / speed;
            self.velocity.z *= wanted / speed;
        }
    }

    pub fn step(&mut self, input: MoveInput, arena: &Arena, dt: f32) -> Vec<MoveEvent> {
        self.step_with_modifiers(input, arena, dt, RunnerModifiers::default())
    }

    pub fn step_with_modifiers(
        &mut self,
        input: MoveInput,
        arena: &Arena,
        dt: f32,
        mods: RunnerModifiers,
    ) -> Vec<MoveEvent> {
        let mut events = Vec::new();
        let speed_mult = mods.speed_mult.max(0.5);
        let jump_mult = mods.jump_mult.max(0.5);
        self.yaw = input.yaw;
        self.wall_time = (self.wall_time - dt).max(0.0);
        self.coyote = (self.coyote - dt).max(0.0);
        self.dash_cooldown = (self.dash_cooldown - dt).max(0.0);
        self.jump_buffer = if input.jump {
            JUMP_BUFFER
        } else {
            (self.jump_buffer - dt).max(0.0)
        };
        if self.vault.is_some() {
            // The motion is scripted; the stick waits until it ends.
            self.advance_vault(dt);
            return events;
        }

        let wish = input::wish_direction(input);
        let was_grounded = self.grounded;
        if self.grounded {
            self.surface = arena.surface_at(self.position);
        }
        let wet = arena.in_water(self.position + Vec3::new(0.0, 0.9, 0.0));
        if wet && !self.in_water {
            events.push(MoveEvent::Splashed);
        }
        self.in_water = wet;
        self.wall_pushing = self.wall_time > 0.0 && wish.dot(self.wall) < -0.3;

        self.start_dash(input, wish, &mut events);
        if self.dash_time > 0.0 {
            self.dash_step(dt);
        } else {
            if wet {
                self.swim(wish, dt);
            } else {
                self.update_slide(input, arena, dt, speed_mult, &mut events);
                if !self.sliding && self.pull.is_none() {
                    self.steer(wish, dt, speed_mult);
                }
            }
            self.apply_pull(dt);
            self.try_jump(wish, arena, speed_mult, jump_mult, &mut events);
            if self.vault.is_some() {
                return events;
            }
            if !self.grounded && !wet {
                let pull = if self.pull.is_some() { 0.25 } else { 1.0 };
                self.velocity.y -= GRAVITY * pull * dt;
                if self.wall_time > 0.0 && self.wall_pushing {
                    self.velocity.y = self.velocity.y.max(-WALL_SLIDE_SPEED);
                }
            }
        }

        self.travel(arena, dt);
        self.auto_mantle(wish, arena, dt, &mut events);

        if was_grounded && !self.grounded && self.velocity.y <= 0.0 {
            self.coyote = COYOTE_TIME;
        }
        if self.grounded {
            self.used_wall = Vec3::ZERO;
            self.air_dash_used = false;
            if !was_grounded {
                self.surface = arena.surface_at(self.position);
                events.push(MoveEvent::Landed);
            }
        }
        events
    }
}
