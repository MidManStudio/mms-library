// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/runner.rs"
// ============================================================================

use super::aabb::Aabb;
use super::level::{Arena, Block};
use super::tuning::{
    AIR_ACCEL, COYOTE_TIME, EYE_HEIGHT_SLIDE, EYE_HEIGHT_STAND, GRAVITY, GROUND_ACCEL,
    GROUND_BLEED, HALF_WIDTH, JUMP_BUFFER, JUMP_SPEED, KILL_HEIGHT, LONG_JUMP_BOOST, MAX_SPEED,
    RUN_SPEED, SLIDE_BOOST, SLIDE_DRAG, SLIDE_HEIGHT, SLIDE_MAX_SPEED, SLIDE_MIN_SPEED, SLIDE_TIME,
    STAND_HEIGHT, VAULT_MAX, VAULT_MIN, WALL_JUMP_OUT, WALL_JUMP_UP, WALL_MEMORY, WALL_SLIDE_SPEED,
};
use super::vec3::Vec3;

/// Longest distance moved between two collision checks.
const SUBSTEP: f32 = 0.2;

/// Multipliers applied by stat boost cards.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RunnerModifiers {
    pub speed_mult: f32,
    pub jump_mult: f32,
}

impl Default for RunnerModifiers {
    fn default() -> Self {
        RunnerModifiers {
            speed_mult: 1.0,
            jump_mult: 1.0,
        }
    }
}

/// One tick of what the player wants.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MoveInput {
    /// -1 back to 1 forward.
    pub forward: f32,
    /// -1 left to 1 right.
    pub strafe: f32,
    /// Where the player looks, in radians. 0 looks along +z.
    pub yaw: f32,
    /// Jump was pressed on this tick.
    pub jump: bool,
    /// Slide is held down.
    pub slide: bool,
}

/// Something worth a sound or a camera kick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveEvent {
    Jumped,
    LongJumped,
    WallJumped,
    Vaulted,
    Slid,
    Landed,
}

/// A player body. `position` is at the feet.
#[derive(Clone, Copy, Debug)]
pub struct Runner {
    position: [f32; 3],
    velocity: [f32; 3],
    grounded: bool,
    sliding: bool,
    slide_time: f32,
    slide_released: bool,
    /// Direction away from the wall last touched, on the ground plane.
    wall: [f32; 2],
    wall_time: f32,
    used_wall: [f32; 2],
    coyote: f32,
    jump_buffer: f32,
    vaulting: bool,
}

impl Runner {
    pub fn new(position: Vec3) -> Runner {
        Runner {
            position: position.to_array(),
            velocity: [0.0; 3],
            grounded: false,
            sliding: false,
            slide_time: 0.0,
            slide_released: true,
            wall: [0.0; 2],
            wall_time: 0.0,
            used_wall: [0.0; 2],
            coyote: 0.0,
            jump_buffer: 0.0,
            vaulting: false,
        }
    }

    pub fn reset(&mut self, position: Vec3) {
        *self = Runner::new(position);
    }

    pub fn position(&self) -> Vec3 {
        Vec3::from_array(self.position)
    }

    pub fn eye_position(&self) -> Vec3 {
        let eye_y = if self.sliding {
            EYE_HEIGHT_SLIDE
        } else {
            EYE_HEIGHT_STAND
        };
        Vec3::new(self.position[0], self.position[1] + eye_y, self.position[2])
    }

    pub fn velocity(&self) -> Vec3 {
        Vec3::from_array(self.velocity)
    }

    pub fn add_impulse(&mut self, impulse: Vec3) {
        self.velocity[0] += impulse.x;
        self.velocity[1] += impulse.y;
        self.velocity[2] += impulse.z;
        if impulse.y > 0.5 {
            self.grounded = false;
        }
    }

    /// Speed along the ground plane.
    pub fn speed(&self) -> f32 {
        self.velocity[0].hypot(self.velocity[2])
    }

    pub fn grounded(&self) -> bool {
        self.grounded
    }

    pub fn sliding(&self) -> bool {
        self.sliding
    }

    pub fn is_wall_sliding(&self) -> bool {
        self.wall_time > 0.0 && !self.grounded && self.velocity[1] < 0.0
    }

    /// Away from the wall being touched, if any.
    pub fn wall(&self) -> Option<Vec3> {
        (self.wall_time > 0.0 && !self.grounded)
            .then(|| Vec3::new(self.wall[0], 0.0, self.wall[1]))
    }

    pub fn fallen(&self) -> bool {
        self.position[1] < KILL_HEIGHT
    }

    pub fn height(&self) -> f32 {
        if self.sliding {
            SLIDE_HEIGHT
        } else {
            STAND_HEIGHT
        }
    }

    pub fn bounds(&self) -> Aabb {
        body(self.position, self.height())
    }

    /// Advances by `dt` seconds with default modifiers.
    pub fn step(&mut self, input: MoveInput, arena: &Arena, dt: f32) -> Vec<MoveEvent> {
        self.step_with_modifiers(input, arena, dt, RunnerModifiers::default())
    }

    /// Advances by `dt` seconds with stat boost modifiers applied.
    pub fn step_with_modifiers(
        &mut self,
        input: MoveInput,
        arena: &Arena,
        dt: f32,
        mods: RunnerModifiers,
    ) -> Vec<MoveEvent> {
        let mut events = Vec::new();
        let was_grounded = self.grounded;
        let speed_mult = mods.speed_mult.max(0.5);
        let jump_mult = mods.jump_mult.max(0.5);

        self.wall_time = (self.wall_time - dt).max(0.0);
        self.coyote = (self.coyote - dt).max(0.0);
        self.jump_buffer = if input.jump {
            JUMP_BUFFER
        } else {
            (self.jump_buffer - dt).max(0.0)
        };

        let wish = wish_direction(input);
        self.update_slide(input, arena, dt, speed_mult, &mut events);
        if !self.sliding {
            self.steer(wish, dt, speed_mult);
        }
        self.try_jump(speed_mult, jump_mult, &mut events);

        if !self.grounded {
            self.velocity[1] -= GRAVITY * dt;
            if self.wall_time > 0.0 {
                self.velocity[1] = self.velocity[1].max(-WALL_SLIDE_SPEED);
            }
        }

        self.travel(wish, arena, dt, &mut events);

        if was_grounded && !self.grounded && self.velocity[1] <= 0.0 {
            self.coyote = COYOTE_TIME;
        }
        if self.grounded {
            self.used_wall = [0.0; 2];
            self.vaulting = false;
            if !was_grounded {
                events.push(MoveEvent::Landed);
            }
        } else if self.velocity[1] <= 0.0 {
            self.vaulting = false;
        }

        events
    }

    fn update_slide(
        &mut self,
        input: MoveInput,
        arena: &Arena,
        dt: f32,
        speed_mult: f32,
        events: &mut Vec<MoveEvent>,
    ) {
        if !input.slide {
            self.slide_released = true;
        }
        let speed = self.speed();
        if !self.sliding {
            if input.slide
                && self.slide_released
                && self.grounded
                && speed >= SLIDE_MIN_SPEED * speed_mult
            {
                self.sliding = true;
                self.slide_released = false;
                self.slide_time = 0.0;
                let max_slide = SLIDE_MAX_SPEED * speed_mult;
                let boosted = (speed + SLIDE_BOOST * speed_mult).clamp(speed, max_slide);
                self.set_speed(boosted);
                events.push(MoveEvent::Slid);
            }
            return;
        }
        self.slide_time += dt;
        self.set_speed((speed - SLIDE_DRAG * dt).max(0.0));
        let done = !input.slide || self.slide_time > SLIDE_TIME || !self.grounded;
        // Stay low when there is no room to stand up.
        if done && arena.is_clear(&body(self.position, STAND_HEIGHT)) {
            self.sliding = false;
        }
    }

    /// Running on the ground is snappy. In the air, speed already gained is kept.
    fn steer(&mut self, wish: [f32; 2], dt: f32, speed_mult: f32) {
        let run_speed = RUN_SPEED * speed_mult;
        let ground_accel = GROUND_ACCEL * speed_mult;
        let air_accel = AIR_ACCEL * speed_mult;
        let mut flat = [self.velocity[0], self.velocity[2]];
        let speed = self.speed();
        if self.grounded && speed > run_speed + 0.1 {
            let slower = (speed - GROUND_BLEED * dt).max(run_speed);
            flat = [flat[0] * slower / speed, flat[1] * slower / speed];
        } else if self.grounded {
            let target = [wish[0] * run_speed, wish[1] * run_speed];
            let gap = [target[0] - flat[0], target[1] - flat[1]];
            let length = gap[0].hypot(gap[1]);
            let step = ground_accel * dt;
            flat = if length <= step {
                target
            } else {
                [
                    flat[0] + gap[0] / length * step,
                    flat[1] + gap[1] / length * step,
                ]
            };
        } else {
            let length = wish[0].hypot(wish[1]);
            if length > 0.0 {
                let toward = [wish[0] / length, wish[1] / length];
                let along = flat[0] * toward[0] + flat[1] * toward[1];
                let add = (run_speed * length - along).clamp(0.0, air_accel * dt);
                flat = [flat[0] + toward[0] * add, flat[1] + toward[1] * add];
            }
        }
        self.velocity[0] = flat[0];
        self.velocity[2] = flat[1];
    }

    fn try_jump(&mut self, speed_mult: f32, jump_mult: f32, events: &mut Vec<MoveEvent>) {
        if self.jump_buffer <= 0.0 {
            return;
        }
        if self.grounded || self.coyote > 0.0 {
            self.velocity[1] = JUMP_SPEED * jump_mult;
            if self.sliding {
                let cap = MAX_SPEED * speed_mult;
                let faster = (self.speed() + LONG_JUMP_BOOST * speed_mult).min(cap);
                self.set_speed(faster);
                self.sliding = false;
                events.push(MoveEvent::LongJumped);
            } else {
                events.push(MoveEvent::Jumped);
            }
            self.grounded = false;
            self.coyote = 0.0;
        } else if self.wall_time > 0.0 && self.wall != self.used_wall {
            let away = self.wall;
            let into = (self.velocity[0] * away[0] + self.velocity[2] * away[1]).min(0.0);
            // Keep the speed along the wall and replace the part into it.
            self.velocity[0] += away[0] * (WALL_JUMP_OUT * speed_mult - into);
            self.velocity[2] += away[1] * (WALL_JUMP_OUT * speed_mult - into);
            self.velocity[1] = WALL_JUMP_UP * jump_mult;
            self.used_wall = away;
            self.wall_time = 0.0;
            self.vaulting = false;
            events.push(MoveEvent::WallJumped);
        } else {
            return;
        }
        self.jump_buffer = 0.0;
    }

    fn set_speed(&mut self, wanted: f32) {
        let speed = self.speed();
        if speed > 0.0 {
            self.velocity[0] *= wanted / speed;
            self.velocity[2] *= wanted / speed;
        }
    }

    fn travel(&mut self, wish: [f32; 2], arena: &Arena, dt: f32, events: &mut Vec<MoveEvent>) {
        let longest = self
            .velocity
            .iter()
            .fold(0.0f32, |max, v| max.max(v.abs()))
            * dt;
        let pieces = (longest / SUBSTEP).ceil().max(1.0);
        let part = dt / pieces;
        for _ in 0..pieces as u32 {
            for axis in [0, 2] {
                self.move_flat(axis, self.velocity[axis] * part, wish, arena, events);
            }
            self.move_up_down(self.velocity[1] * part, arena);
        }
        // Still standing on something?
        if self.grounded {
            let mut below = self.position;
            below[1] -= 0.05;
            self.grounded = !arena.is_clear(&body(below, self.height()));
        }
    }

    fn move_flat(
        &mut self,
        axis: usize,
        distance: f32,
        wish: [f32; 2],
        arena: &Arena,
        events: &mut Vec<MoveEvent>,
    ) {
        if distance == 0.0 {
            return;
        }
        self.position[axis] += distance;
        let bounds = self.bounds();
        let Some(hit) = first_hit(arena, &bounds) else {
            return;
        };
        let (min, max) = (hit.bounds.min.to_array(), hit.bounds.max.to_array());
        self.position[axis] = if distance > 0.0 {
            min[axis] - HALF_WIDTH
        } else {
            max[axis] + HALF_WIDTH
        };
        let mut away = [0.0f32; 2];
        away[axis / 2] = -distance.signum();
        if self.vaulting {
            return;
        }
        if self.try_vault(axis, distance, max[1], wish, arena) {
            events.push(MoveEvent::Vaulted);
            return;
        }
        self.velocity[axis] = 0.0;
        self.wall = away;
        self.wall_time = WALL_MEMORY;
    }

    /// Pops over a low ledge the player is running into, keeping their speed.
    fn try_vault(
        &mut self,
        axis: usize,
        distance: f32,
        top: f32,
        wish: [f32; 2],
        arena: &Arena,
    ) -> bool {
        let rise = top - self.position[1];
        let pushing = wish[axis / 2] * distance > 0.0;
        if !(VAULT_MIN..=VAULT_MAX).contains(&rise) || !pushing {
            return false;
        }
        let mut landing = self.position;
        landing[1] = top + 0.02;
        landing[axis] += distance.signum() * HALF_WIDTH;
        if !arena.is_clear(&body(landing, self.height())) {
            return false;
        }
        let needed = (2.0 * GRAVITY * (rise + 0.2)).sqrt();
        self.velocity[1] = self.velocity[1].max(needed);
        self.grounded = false;
        self.vaulting = true;
        true
    }

    fn move_up_down(&mut self, distance: f32, arena: &Arena) {
        if distance == 0.0 {
            return;
        }
        self.position[1] += distance;
        let Some(hit) = first_hit(arena, &self.bounds()) else {
            self.grounded = false;
            return;
        };
        if distance < 0.0 {
            self.position[1] = hit.bounds.max.to_array()[1];
            self.grounded = true;
        } else {
            self.position[1] = hit.bounds.min.to_array()[1] - self.height();
        }
        self.velocity[1] = 0.0;
    }
}

fn body(feet: [f32; 3], height: f32) -> Aabb {
    Aabb::new(
        Vec3::new(feet[0] - HALF_WIDTH, feet[1], feet[2] - HALF_WIDTH),
        Vec3::new(
            feet[0] + HALF_WIDTH,
            feet[1] + height,
            feet[2] + HALF_WIDTH,
        ),
    )
}

fn first_hit<'a>(arena: &'a Arena, space: &Aabb) -> Option<&'a Block> {
    arena
        .blocks
        .iter()
        .find(|block| block.is_solid() && block.bounds.overlaps(space))
}

/// The wanted direction on the ground plane, no longer than 1.
fn wish_direction(input: MoveInput) -> [f32; 2] {
    let (sin, cos) = input.yaw.sin_cos();
    // Right of a player looking along +z is -x.
    let wish = [
        sin * input.forward - cos * input.strafe,
        cos * input.forward + sin * input.strafe,
    ];
    let length = wish[0].hypot(wish[1]);
    if length > 1.0 {
        [wish[0] / length, wish[1] / length]
    } else {
        wish
    }
}
