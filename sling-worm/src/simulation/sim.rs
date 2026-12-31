// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/sling-worm.md, section "src/simulation/sim.rs"
// ============================================================================
//! Pure Sling Worm game simulation: slingshot aiming, elastic wall bounces,
//! fruit slicing/clinging, hazards, coins, Rush mode, and blender failure.

use mid_math::Vec2;

use crate::config::{
    ARC_DOTS, BLENDER_TOP_Y, CLING_HOLD_MAX, GRAVITY, MAX_DRAG_DIST, MAX_LAUNCH_SPEED,
    MAX_MIDAIR_LAUNCHES, MIN_DRAG_DIST, RUSH_DURATION, SLICE_SPEED, SLOWMO_MAX,
    SLOWMO_REFILL_RATE, WALL_BOUNCE, WALL_LEFT, WALL_RIGHT, WORLD_H, WORLD_W, WORM_HEAD_RADIUS,
    WORM_PALETTES,
};
use crate::rules;
use crate::physics::WormRig;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GamePhase {
    Title,
    Playing,
    GameOver,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FruitKind {
    Watermelon = 0,
    Orange = 1,
    Kiwi = 2,
    Berry = 3,
    Rotten = 4,
    Explosive = 5,
}

impl FruitKind {
    pub fn id(self) -> i32 {
        self as i32
    }

    pub fn radius(self) -> f32 {
        match self {
            Self::Watermelon => 38.0,
            Self::Orange => 30.0,
            Self::Kiwi => 27.0,
            Self::Berry => 22.0,
            Self::Rotten => 31.0,
            Self::Explosive => 32.0,
        }
    }

    pub fn is_hazard(self) -> bool {
        matches!(self, Self::Rotten | Self::Explosive)
    }
}

#[derive(Clone, Debug)]
pub struct Fruit {
    pub id: u32,
    pub kind: FruitKind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub rot: f32,
    pub wobble: f32,
    pub wobble_vel: f32,
    pub rival_phase: f32,
    pub sliced: bool,
}

#[derive(Clone, Debug)]
pub struct FruitHalf {
    pub kind: FruitKind,
    pub pos: Vec2,
    pub vel: Vec2,
    pub rot: f32,
    pub spin: f32,
    pub radius: f32,
    pub side: f32,
}

#[derive(Clone, Debug)]
pub struct Coin {
    pub pos: Vec2,
    pub vel: Vec2,
    pub bob: f32,
}

#[derive(Clone, Debug)]
pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub radius: f32,
    pub life: f32,
    pub max_life: f32,
    pub color: [u8; 3],
}

#[derive(Clone, Debug)]
pub struct Popup {
    pub pos: Vec2,
    pub text: String,
    pub life: f32,
    pub color: [u8; 3],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WormState {
    FreeFall,
    InFruit(u32),
}

#[derive(Clone, Copy, Debug, Default)]
pub struct PointerInput {
    pub down: bool,
    pub pressed: bool,
    pub released: bool,
    pub pos: Vec2,
}

pub struct GameSim {
    pub phase: GamePhase,
    pub worm_pos: Vec2,
    pub worm_vel: Vec2,
    pub worm_state: WormState,
    pub worm_rig: WormRig,
    pub midair_used: i32,
    pub cling_timer: f32,
    pub cling_boost: f32,
    pub last_fruit_id: Option<u32>,

    pub aiming: bool,
    pub drag_origin: Vec2,
    pub drag_current: Vec2,
    pub slowmo_left: f32,
    pub timescale: f32,

    pub fruits: Vec<Fruit>,
    pub halves: Vec<FruitHalf>,
    pub coins: Vec<Coin>,
    pub particles: Vec<Particle>,
    pub popups: Vec<Popup>,

    pub score: i32,
    pub best_score: i32,
    pub run_coins: u32,
    pub bank_coins: u32,
    pub combo: i32,
    pub rush_meter: f32,
    pub rush_timer: f32,
    pub height_m: f32,
    pub hitstop: f32,
    pub shake: f32,
    pub blender_angle: f32,
    pub elapsed: f32,

    pub palette_index: usize,
    pub unlocked_mask: u32,

    next_id: u32,
    spawn_timer: f32,
    coin_timer: f32,
    rng: u64,
    pub death_reason: &'static str,
}

impl GameSim {
    pub fn new() -> Self {
        let start = Vec2::new(WORLD_W * 0.5, 520.0);
        let mut sim = Self {
            phase: GamePhase::Title,
            worm_pos: start,
            worm_vel: Vec2::ZERO,
            worm_state: WormState::FreeFall,
            worm_rig: WormRig::new(start),
            midair_used: 0,
            cling_timer: 0.0,
            cling_boost: 1.0,
            last_fruit_id: None,
            aiming: false,
            drag_origin: Vec2::ZERO,
            drag_current: Vec2::ZERO,
            slowmo_left: SLOWMO_MAX,
            timescale: 1.0,
            fruits: Vec::new(),
            halves: Vec::new(),
            coins: Vec::new(),
            particles: Vec::new(),
            popups: Vec::new(),
            score: 0,
            best_score: 0,
            run_coins: 0,
            bank_coins: 0,
            combo: 0,
            rush_meter: 0.0,
            rush_timer: 0.0,
            height_m: 0.0,
            hitstop: 0.0,
            shake: 0.0,
            blender_angle: 0.0,
            elapsed: 0.0,
            palette_index: 0,
            unlocked_mask: 1,
            next_id: 1,
            spawn_timer: 0.4,
            coin_timer: 1.8,
            rng: 0x9E37_79B9_7F4A_7C15,
            death_reason: "",
        };
        sim.seed_starter_fruits();
        sim
    }

    pub fn is_rush(&self) -> bool {
        self.rush_timer > 0.0
    }

    /// Cycles to the next palette, buying it automatically when unlocked with coins.
    pub fn cycle_palette(&mut self) {
        let next = (self.palette_index + 1) % WORM_PALETTES.len();
        let bit = 1u32 << next;
        if (self.unlocked_mask & bit) != 0 {
            self.palette_index = next;
        } else {
            let cost = WORM_PALETTES[next].cost;
            if self.bank_coins >= cost {
                self.bank_coins -= cost;
                self.unlocked_mask |= bit;
                self.palette_index = next;
            } else {
                // Skip locked palettes that cannot be afforded yet so tap always responds.
                self.palette_index = 0;
            }
        }
    }

    /// Starts or restarts a run immediately with a guaranteed starter fruit anchor.
    pub fn start_run(&mut self) {
        let start = Vec2::new(WORLD_W * 0.5, 560.0);
        self.phase = GamePhase::Playing;
        self.worm_pos = start;
        self.worm_vel = Vec2::ZERO;
        self.worm_rig.reset(start);
        self.midair_used = 0;
        self.cling_timer = 0.0;
        self.cling_boost = rules::boost_for_fruit(FruitKind::Orange.id());
        self.last_fruit_id = None;
        self.aiming = false;
        self.slowmo_left = SLOWMO_MAX;
        self.timescale = 1.0;
        self.fruits.clear();
        self.halves.clear();
        self.coins.clear();
        self.particles.clear();
        self.popups.clear();
        self.score = 0;
        self.run_coins = 0;
        self.combo = 0;
        self.rush_meter = 0.0;
        self.rush_timer = 0.0;
        self.height_m = 0.0;
        self.hitstop = 0.0;
        self.shake = 0.0;
        self.spawn_timer = 0.5;
        self.coin_timer = 1.4;
        self.death_reason = "";

        let starter_id = self.push_fruit(FruitKind::Orange, start, Vec2::new(0.0, 26.0));
        self.worm_state = WormState::InFruit(starter_id);
        self.last_fruit_id = Some(starter_id);
        self.push_fruit(FruitKind::Watermelon, Vec2::new(170.0, 360.0), Vec2::new(0.0, 62.0));
        self.push_fruit(FruitKind::Kiwi, Vec2::new(370.0, 240.0), Vec2::new(0.0, 74.0));
        self.push_fruit(FruitKind::Berry, Vec2::new(260.0, 120.0), Vec2::new(0.0, 82.0));
    }

    fn seed_starter_fruits(&mut self) {
        self.fruits.clear();
        self.push_fruit(FruitKind::Watermelon, Vec2::new(160.0, 310.0), Vec2::new(0.0, 48.0));
        self.push_fruit(FruitKind::Orange, Vec2::new(380.0, 220.0), Vec2::new(0.0, 56.0));
        self.push_fruit(FruitKind::Kiwi, Vec2::new(270.0, 110.0), Vec2::new(0.0, 52.0));
    }

    /// Computes launch velocity from the current slingshot pull vector.
    pub fn launch_velocity_for_drag(&self) -> Vec2 {
        let pull = self.drag_origin - self.drag_current;
        let len = pull.length();
        if len < MIN_DRAG_DIST {
            return Vec2::ZERO;
        }
        let clamped = len.min(MAX_DRAG_DIST);
        let dir = pull / len;
        let power = clamped / MAX_DRAG_DIST;
        let mult = match self.worm_state {
            WormState::InFruit(_) => self.cling_boost,
            WormState::FreeFall => rules::midair_power(self.midair_used),
        };
        dir * (MAX_LAUNCH_SPEED * power * mult)
    }

    /// Predicts dotted ballistic trajectory points including elastic side-wall bounces.
    pub fn predict_arc(&self) -> Vec<Vec2> {
        let mut pts = Vec::with_capacity(ARC_DOTS);
        let mut vel = self.launch_velocity_for_drag();
        if vel.length_sq() < 1600.0 {
            return pts;
        }
        let mut pos = self.worm_pos;
        let step_dt = 0.045;
        for _ in 0..ARC_DOTS {
            vel.y += GRAVITY * step_dt;
            pos += vel * step_dt;
            if pos.x - WORM_HEAD_RADIUS < WALL_LEFT {
                pos.x = WALL_LEFT + WORM_HEAD_RADIUS;
                vel.x = vel.x.abs() * WALL_BOUNCE;
            } else if pos.x + WORM_HEAD_RADIUS > WALL_RIGHT {
                pos.x = WALL_RIGHT - WORM_HEAD_RADIUS;
                vel.x = -vel.x.abs() * WALL_BOUNCE;
            }
            if pos.y > BLENDER_TOP_Y {
                break;
            }
            pts.push(pos);
        }
        pts
    }

    /// Advances one fixed simulation tick (`FIXED_DT`).
    pub fn step(&mut self, real_dt: f32, ptr: PointerInput) {
        self.elapsed += real_dt;
        self.blender_angle += real_dt * if self.is_rush() { 26.0 } else { 15.0 };
        self.shake = (self.shake - real_dt * 28.0).max(0.0);

        match self.phase {
            GamePhase::Title => {
                let bob = (self.elapsed * 2.5).sin() * 14.0;
                let idle = Vec2::new(WORLD_W * 0.5 + (self.elapsed * 1.1).sin() * 26.0, 500.0 + bob);
                self.worm_pos = idle;
                self.worm_rig.step(idle, Vec2::new(0.0, -40.0), real_dt);
                self.step_ambient_fruits(real_dt);
                return;
            }
            GamePhase::GameOver => {
                self.step_particles(real_dt);
                self.step_halves(real_dt);
                self.step_popups(real_dt);
                return;
            }
            GamePhase::Playing => {}
        }

        if self.hitstop > 0.0 {
            self.hitstop = (self.hitstop - real_dt).max(0.0);
            self.step_particles(real_dt * 0.45);
            return;
        }

        // Update slingshot drag state and slow-motion budget.
        let can_midair = matches!(self.worm_state, WormState::InFruit(_))
            || self.midair_used < MAX_MIDAIR_LAUNCHES;
        if ptr.pressed && can_midair {
            self.aiming = true;
            self.drag_origin = ptr.pos;
            self.drag_current = ptr.pos;
        }
        if self.aiming && ptr.down {
            self.drag_current = ptr.pos;
            self.slowmo_left = (self.slowmo_left - real_dt).max(0.0);
        } else {
            self.slowmo_left = (self.slowmo_left + real_dt * SLOWMO_REFILL_RATE).min(SLOWMO_MAX);
        }
        if self.aiming && ptr.released {
            let launch = self.launch_velocity_for_drag();
            if launch.length_sq() > 1600.0 {
                self.worm_vel = launch;
                if let WormState::InFruit(fid) = self.worm_state {
                    self.slice_fruit(fid, launch * 0.35);
                    self.midair_used = 0;
                } else {
                    self.midair_used += 1;
                }
                self.worm_state = WormState::FreeFall;
                self.cling_timer = 0.0;
                self.worm_rig.bump_squash(0.38);
            }
            self.aiming = false;
        }

        self.timescale = rules::timescale_for_aim(self.aiming && ptr.down, self.slowmo_left);
        let sim_dt = real_dt * self.timescale;

        if self.rush_timer > 0.0 {
            self.rush_timer = (self.rush_timer - sim_dt).max(0.0);
        }

        self.step_worm(sim_dt);
        self.step_fruits(sim_dt);
        self.step_coins(sim_dt);
        self.step_halves(sim_dt);
        self.step_particles(sim_dt);
        self.step_popups(real_dt);
        self.spawn_loop(sim_dt);
    }

    fn step_ambient_fruits(&mut self, dt: f32) {
        let mut splashes = Vec::new();
        for f in &mut self.fruits {
            f.pos += f.vel * dt;
            f.rot += 0.7 * dt;
            if f.pos.y > BLENDER_TOP_Y {
                splashes.push((f.pos.x, fruit_color(f.kind)));
                f.pos.y = -40.0;
            }
        }
        for (x, color) in splashes {
            self.spawn_burst(Vec2::new(x, BLENDER_TOP_Y), color, 8);
        }
    }

    fn step_worm(&mut self, dt: f32) {
        match self.worm_state {
            WormState::InFruit(fid) => {
                if let Some(fruit) = self.fruits.iter_mut().find(|f| f.id == fid && !f.sliced) {
                    self.worm_pos = fruit.pos;
                    self.worm_vel = fruit.vel;
                    self.cling_timer += dt;
                    fruit.wobble_vel += (self.elapsed * 18.0).sin() * 2.5 * dt;
                    if self.cling_timer >= CLING_HOLD_MAX {
                        self.worm_state = WormState::FreeFall;
                        self.worm_vel = Vec2::new(0.0, -320.0);
                        self.cling_timer = 0.0;
                    }
                } else {
                    self.worm_state = WormState::FreeFall;
                    self.cling_timer = 0.0;
                }
            }
            WormState::FreeFall => {
                self.worm_vel.y += GRAVITY * dt;
                self.worm_pos += self.worm_vel * dt;

                // Elastic side-wall bounce matching the dotted arc predictor.
                if self.worm_pos.x - WORM_HEAD_RADIUS < WALL_LEFT {
                    self.worm_pos.x = WALL_LEFT + WORM_HEAD_RADIUS;
                    self.worm_vel.x = self.worm_vel.x.abs() * WALL_BOUNCE;
                    self.worm_rig.bump_squash(-0.28);
                    self.shake = self.shake.max(2.5);
                } else if self.worm_pos.x + WORM_HEAD_RADIUS > WALL_RIGHT {
                    self.worm_pos.x = WALL_RIGHT - WORM_HEAD_RADIUS;
                    self.worm_vel.x = -self.worm_vel.x.abs() * WALL_BOUNCE;
                    self.worm_rig.bump_squash(-0.28);
                    self.shake = self.shake.max(2.5);
                }

                // Soft ceiling bounce keeps the worm inside the visible portrait frame.
                if self.worm_pos.y < 76.0 {
                    self.worm_pos.y = 76.0;
                    self.worm_vel.y = self.worm_vel.y.abs() * 0.45;
                }

                if self.worm_vel.y < -10.0 {
                    self.height_m += (-self.worm_vel.y * dt) / 48.0;
                }
            }
        }

        self.worm_rig.step(self.worm_pos, self.worm_vel, dt);

        if self.worm_pos.y + WORM_HEAD_RADIUS >= BLENDER_TOP_Y {
            self.trigger_game_over("Juiced by the blender!");
        }
    }

    fn step_fruits(&mut self, dt: f32) {
        let worm_pos = self.worm_pos;
        let worm_speed = self.worm_vel.length();
        let worm_vel = self.worm_vel;
        let worm_free = matches!(self.worm_state, WormState::FreeFall);
        let is_rush = self.is_rush();
        let last_fruit_id = self.last_fruit_id;
        let mut to_slice: Vec<(u32, Vec2)> = Vec::new();
        let mut cling_target: Option<(u32, f32)> = None;
        let mut hazard_hit: Option<&'static str> = None;

        for f in &mut self.fruits {
            if f.sliced {
                continue;
            }
            f.pos += f.vel * dt;
            f.rot += (0.55 + f.vel.x * 0.004) * dt;
            f.rival_phase += dt * 4.5;
            // Cheap spring-damper wobble keeps placeholder fruit art squishy.
            let acc = -f.wobble * 90.0 - f.wobble_vel * 9.0;
            f.wobble_vel += acc * dt;
            f.wobble += f.wobble_vel * dt;

            if f.pos.x - f.radius < WALL_LEFT {
                f.pos.x = WALL_LEFT + f.radius;
                f.vel.x = f.vel.x.abs() * 0.78;
                f.wobble_vel += 3.5;
            } else if f.pos.x + f.radius > WALL_RIGHT {
                f.pos.x = WALL_RIGHT - f.radius;
                f.vel.x = -f.vel.x.abs() * 0.78;
                f.wobble_vel += 3.5;
            }

            if worm_free && Some(f.id) != last_fruit_id {
                let d = worm_pos.distance(f.pos);
                if d < f.radius + WORM_HEAD_RADIUS * 0.82 {
                    if f.kind.is_hazard() {
                        if is_rush {
                            to_slice.push((f.id, worm_vel * 0.4));
                        } else {
                            hazard_hit = Some(match f.kind {
                                FruitKind::Explosive => "Boom! Explosive fruit!",
                                _ => "Chomped by a rival worm!",
                            });
                        }
                    } else if worm_speed >= SLICE_SPEED || is_rush {
                        to_slice.push((f.id, worm_vel * 0.35));
                    } else {
                        cling_target = Some((f.id, rules::boost_for_fruit(f.kind.id())));
                        f.wobble_vel += 5.0;
                    }
                }
            }
        }

        // Fruit-to-fruit collisions occasionally split soft fruits for lively cascades.
        let len = self.fruits.len();
        for i in 0..len {
            for j in (i + 1)..len {
                if self.fruits[i].sliced || self.fruits[j].sliced {
                    continue;
                }
                let diff = self.fruits[j].pos - self.fruits[i].pos;
                let min_d = self.fruits[i].radius + self.fruits[j].radius;
                let dist_sq = diff.length_sq();
                if dist_sq > 0.01 && dist_sq < min_d * min_d {
                    let dist = dist_sq.sqrt();
                    let n = diff / dist;
                    let push = (min_d - dist) * 0.5;
                    self.fruits[i].pos -= n * push;
                    self.fruits[j].pos += n * push;
                    let rel_speed = (self.fruits[j].vel - self.fruits[i].vel).length();
                    self.fruits[i].wobble_vel += 2.2;
                    self.fruits[j].wobble_vel += 2.2;
                    if rel_speed > 135.0 && !self.fruits[i].kind.is_hazard() {
                        to_slice.push((self.fruits[i].id, Vec2::new(-80.0, 20.0)));
                    }
                }
            }
        }

        if let Some(reason) = hazard_hit {
            self.shake = 12.0;
            self.spawn_burst(worm_pos, [255, 110, 48], 24);
            self.trigger_game_over(reason);
            return;
        }

        for (fid, impulse) in to_slice {
            self.slice_fruit(fid, impulse);
        }

        if let Some((fid, boost)) = cling_target {
            self.worm_state = WormState::InFruit(fid);
            self.last_fruit_id = Some(fid);
            self.cling_timer = 0.0;
            self.cling_boost = boost;
            self.midair_used = 0;
            self.combo += 1;
            let pts = rules::combo_score(self.combo, self.is_rush(), false);
            self.add_score(pts, worm_pos, [255, 240, 140]);
            self.gain_rush(rules::rush_gain(false, false));
            self.worm_rig.bump_squash(-0.24);
        }

        // Remove fruits blended at the bottom with a juice splash.
        let mut splashed = Vec::new();
        self.fruits.retain(|f| {
            if f.sliced {
                return false;
            }
            if f.pos.y - f.radius > BLENDER_TOP_Y + 12.0 {
                splashed.push((Vec2::new(f.pos.x, BLENDER_TOP_Y), fruit_color(f.kind)));
                return false;
            }
            true
        });
        for (pos, col) in splashed {
            self.spawn_burst(pos, col, 10);
        }
    }

    fn slice_fruit(&mut self, id: u32, impulse: Vec2) {
        let Some(pos_idx) = self.fruits.iter().position(|f| f.id == id && !f.sliced) else {
            return;
        };
        let f = &mut self.fruits[pos_idx];
        f.sliced = true;
        let kind = f.kind;
        let pos = f.pos;
        let radius = f.radius;
        let base_vel = f.vel;

        self.halves.push(FruitHalf {
            kind,
            pos: pos + Vec2::new(-8.0, 0.0),
            vel: base_vel + Vec2::new(-110.0, -90.0) + impulse * 0.25,
            rot: f.rot,
            spin: -4.2,
            radius,
            side: -1.0,
        });
        self.halves.push(FruitHalf {
            kind,
            pos: pos + Vec2::new(8.0, 0.0),
            vel: base_vel + Vec2::new(110.0, -90.0) + impulse * 0.25,
            rot: f.rot,
            spin: 4.2,
            radius,
            side: 1.0,
        });

        self.spawn_burst(pos, fruit_color(kind), 16);
        self.midair_used = 0;
        self.combo += 1;
        let pts = rules::combo_score(self.combo, self.is_rush(), true);
        self.add_score(pts, pos, [255, 255, 255]);
        self.gain_rush(rules::rush_gain(true, false));
        self.hitstop = 0.032;
        self.shake = self.shake.max(4.5);
    }

    fn step_coins(&mut self, dt: f32) {
        let worm_pos = self.worm_pos;
        let mut collected = 0u32;
        self.coins.retain_mut(|c| {
            c.pos += c.vel * dt;
            c.bob += dt * 6.0;
            if c.pos.distance(worm_pos) < WORM_HEAD_RADIUS + 18.0 {
                collected += 1;
                return false;
            }
            c.pos.y < BLENDER_TOP_Y + 8.0
        });
        if collected > 0 {
            self.run_coins += collected;
            self.bank_coins += collected;
            self.gain_rush(rules::rush_gain(false, true) * collected as f32);
            self.popups.push(Popup {
                pos: worm_pos + Vec2::new(0.0, -24.0),
                text: format!("+{collected}c"),
                life: 0.75,
                color: [255, 214, 72],
            });
        }
    }

    fn step_halves(&mut self, dt: f32) {
        for h in &mut self.halves {
            h.vel.y += GRAVITY * 0.72 * dt;
            h.pos += h.vel * dt;
            h.rot += h.spin * dt;
        }
        self.halves.retain(|h| h.pos.y < WORLD_H + 60.0);
    }

    fn step_particles(&mut self, dt: f32) {
        for p in &mut self.particles {
            p.vel.y += GRAVITY * 0.45 * dt;
            p.pos += p.vel * dt;
            p.life -= dt;
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    fn step_popups(&mut self, dt: f32) {
        for pop in &mut self.popups {
            pop.pos.y -= 52.0 * dt;
            pop.life -= dt;
        }
        self.popups.retain(|pop| pop.life > 0.0);
    }

    fn spawn_loop(&mut self, dt: f32) {
        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 {
            self.spawn_timer = rules::spawn_interval(self.height_m, self.is_rush());
            let kind = self.roll_fruit_kind();
            let r = kind.radius();
            let x = WALL_LEFT + r + self.rand01() * (WALL_RIGHT - WALL_LEFT - 2.0 * r);
            let vx = (self.rand01() - 0.5) * 90.0;
            let vy = 70.0 + self.rand01() * 58.0 + (self.height_m * 0.35).min(80.0);
            self.push_fruit(kind, Vec2::new(x, -r - 12.0), Vec2::new(vx, vy));
        }

        self.coin_timer -= dt;
        if self.coin_timer <= 0.0 {
            self.coin_timer = 2.6 + self.rand01() * 2.2;
            let x = WALL_LEFT + 52.0 + self.rand01() * (WALL_RIGHT - WALL_LEFT - 104.0);
            let count = 2 + (self.next_rand() % 3) as usize;
            for i in 0..count {
                self.coins.push(Coin {
                    pos: Vec2::new(x, -28.0 - i as f32 * 38.0),
                    vel: Vec2::new(0.0, 96.0),
                    bob: i as f32 * 0.8,
                });
            }
        }
    }

    fn roll_fruit_kind(&mut self) -> FruitKind {
        let roll = self.rand01();
        let hazard_chance = (0.10 + self.height_m * 0.0008).min(0.24);
        if roll < hazard_chance * 0.5 && self.fruits.len() > 2 {
            FruitKind::Explosive
        } else if roll < hazard_chance && self.fruits.len() > 2 {
            FruitKind::Rotten
        } else if roll < 0.42 {
            FruitKind::Watermelon
        } else if roll < 0.65 {
            FruitKind::Orange
        } else if roll < 0.85 {
            FruitKind::Kiwi
        } else {
            FruitKind::Berry
        }
    }

    fn push_fruit(&mut self, kind: FruitKind, pos: Vec2, vel: Vec2) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        let rot = self.rand01() * 6.28;
        let rival_phase = self.rand01() * 6.28;
        self.fruits.push(Fruit {
            id,
            kind,
            pos,
            vel,
            radius: kind.radius(),
            rot,
            wobble: 0.0,
            wobble_vel: 0.0,
            rival_phase,
            sliced: false,
        });
        id
    }

    fn add_score(&mut self, pts: i32, pos: Vec2, color: [u8; 3]) {
        self.score += pts;
        if self.score > self.best_score {
            self.best_score = self.score;
        }
        self.popups.push(Popup {
            pos: pos + Vec2::new(0.0, -28.0),
            text: format!("+{pts}"),
            life: 0.8,
            color,
        });
    }

    fn gain_rush(&mut self, amount: f32) {
        if self.is_rush() {
            return;
        }
        self.rush_meter = (self.rush_meter + amount).min(1.0);
        if self.rush_meter >= 1.0 {
            self.rush_meter = 0.0;
            self.rush_timer = RUSH_DURATION;
            self.shake = self.shake.max(8.0);
            self.popups.push(Popup {
                pos: Vec2::new(WORLD_W * 0.5, 220.0),
                text: "RUSH!".to_owned(),
                life: 1.2,
                color: [255, 218, 68],
            });
        }
    }

    fn spawn_burst(&mut self, pos: Vec2, color: [u8; 3], count: usize) {
        for _ in 0..count {
            let ang = self.rand01() * std::f32::consts::TAU;
            let spd = 90.0 + self.rand01() * 260.0;
            let max_life = 0.35 + self.rand01() * 0.45;
            let radius = 4.0 + self.rand01() * 6.0;
            self.particles.push(Particle {
                pos,
                vel: Vec2::new(ang.cos() * spd, ang.sin() * spd - 60.0),
                radius,
                life: max_life,
                max_life,
                color,
            });
        }
    }

    fn trigger_game_over(&mut self, reason: &'static str) {
        self.phase = GamePhase::GameOver;
        self.death_reason = reason;
        self.aiming = false;
        self.timescale = 1.0;
        self.combo = 0;
        self.spawn_burst(self.worm_pos, WORM_PALETTES[self.palette_index].body, 22);
    }

    fn next_rand(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }

    fn rand01(&mut self) -> f32 {
        ((self.next_rand() >> 40) as f32) / ((1u64 << 24) as f32)
    }
}

impl Default for GameSim {
    fn default() -> Self {
        Self::new()
    }
}

pub fn fruit_color(kind: FruitKind) -> [u8; 3] {
    match kind {
        FruitKind::Watermelon => [236, 68, 92],
        FruitKind::Orange => [255, 148, 38],
        FruitKind::Kiwi => [118, 204, 62],
        FruitKind::Berry => [146, 68, 214],
        FruitKind::Rotten => [102, 74, 108],
        FruitKind::Explosive => [62, 62, 72],
    }
}

#[cfg(test)]
mod tests {
    use super::{GamePhase, GameSim, PointerInput};
    use crate::config::{BLENDER_TOP_Y, FIXED_DT, WALL_LEFT, WALL_RIGHT};
    use mid_math::Vec2;

    #[test]
    fn trajectory_arc_bounces_inside_side_walls() {
        let mut sim = GameSim::new();
        sim.start_run();
        sim.worm_pos = Vec2::new(WALL_LEFT + 32.0, 500.0);
        sim.drag_origin = Vec2::new(270.0, 500.0);
        sim.drag_current = Vec2::new(410.0, 580.0);
        let pts = sim.predict_arc();
        assert!(!pts.is_empty());
        for p in pts {
            assert!(p.x >= WALL_LEFT && p.x <= WALL_RIGHT);
            assert!(p.y <= BLENDER_TOP_Y);
        }
    }

    #[test]
    fn falling_into_blender_ends_run() {
        let mut sim = GameSim::new();
        sim.start_run();
        sim.worm_state = super::WormState::FreeFall;
        sim.worm_pos = Vec2::new(270.0, BLENDER_TOP_Y - 12.0);
        sim.worm_vel = Vec2::new(0.0, 400.0);
        sim.step(FIXED_DT, PointerInput::default());
        assert_eq!(sim.phase, GamePhase::GameOver);
    }
}
