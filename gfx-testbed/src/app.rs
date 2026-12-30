// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/app.rs"
// ============================================================================
//! Window, camera, input and the main loop.

use std::f32::consts::FRAC_PI_2;
use std::time::Instant;

use mid_math::Vec3;
use sola_raylib::prelude::*;

use crate::config::{ANDROID_SIZE, CIRCUIT_RADIUS, DESKTOP_SIZE, SKY, WORLD_SIZE};
use crate::hud::{self, FrameStats, Info};
use crate::render::Renderer;
use crate::settings::{button_at, Settings};
use crate::world::World;

/// The camera, either flying a fixed circuit or driven by touch.
struct Rig {
    x: f32,
    y: f32,
    z: f32,
    yaw: f32,
    pitch: f32,
    last_drag: Option<(f32, f32)>,
    drag_blocked: bool,
}

impl Rig {
    fn new(world: &World) -> Self {
        let centre = WORLD_SIZE as f32 / 2.0;
        Self {
            x: centre,
            y: world.height(centre, centre) + 2.6,
            z: centre,
            yaw: 0.0,
            pitch: -0.14,
            last_drag: None,
            drag_blocked: false,
        }
    }

    /// Taps press buttons. A drag looks around and two fingers walk.
    fn input(&mut self, rl: &RaylibHandle, settings: &mut Settings) -> bool {
        let touches = rl.get_touch_point_count();
        let down = touches > 0 || rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT);
        let at = if touches > 0 {
            rl.get_touch_position(0)
        } else {
            rl.get_mouse_position()
        };
        if rl.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT) {
            if let Some(button) = button_at(at.x, at.y) {
                settings.press(button);
                self.drag_blocked = true;
            }
        }
        if !down {
            self.drag_blocked = false;
            self.last_drag = None;
        } else if touches >= 2 {
            self.last_drag = None;
        } else if !self.drag_blocked && !settings.auto_camera {
            if let Some((x, y)) = self.last_drag {
                self.yaw += (at.x - x) * 0.005;
                self.pitch = (self.pitch - (at.y - y) * 0.004).clamp(-1.0, 0.7);
            }
            self.last_drag = Some((at.x, at.y));
        }
        !settings.auto_camera && (touches >= 2 || rl.is_key_down(KeyboardKey::KEY_W))
    }

    fn update(&mut self, world: &World, auto: bool, walking: bool, time: f32, dt: f32) {
        let eye_height = if auto {
            // The same circuit every run, so numbers can be compared.
            let angle = time * 0.055;
            let centre = WORLD_SIZE as f32 / 2.0;
            self.x = centre + CIRCUIT_RADIUS * angle.cos();
            self.z = centre + CIRCUIT_RADIUS * angle.sin();
            self.yaw = angle + FRAC_PI_2;
            self.pitch = -0.14;
            2.8
        } else {
            if walking {
                let edge = WORLD_SIZE as f32 - 2.0;
                self.x = (self.x + self.yaw.cos() * 7.0 * dt).clamp(2.0, edge);
                self.z = (self.z + self.yaw.sin() * 7.0 * dt).clamp(2.0, edge);
            }
            1.7
        };
        let target = world.height(self.x, self.z) + eye_height;
        self.y += (target - self.y) * (dt * 3.0).min(1.0);
    }

    fn eye(&self) -> Vec3 {
        Vec3::new(self.x, self.y, self.z)
    }

    fn target(&self) -> Vec3 {
        let flat = self.pitch.cos();
        Vec3::new(
            self.x + self.yaw.cos() * flat,
            self.y + self.pitch.sin(),
            self.z + self.yaw.sin() * flat,
        )
    }
}

/// The GPU and driver names, which only the Android build links directly.
#[cfg(target_os = "android")]
#[allow(unsafe_code)]
fn gpu_name() -> String {
    extern "C" {
        fn glGetString(name: u32) -> *const std::ffi::c_char;
    }
    let text = |name| {
        // SAFETY: called with a current context; GL owns the static string.
        unsafe {
            let raw = glGetString(name);
            if raw.is_null() {
                return String::new();
            }
            std::ffi::CStr::from_ptr(raw).to_string_lossy().into_owned()
        }
    };
    // GL_RENDERER and GL_VERSION.
    format!("{} | {}", text(0x1F01), text(0x1F02))
}

#[cfg(not(target_os = "android"))]
fn gpu_name() -> String {
    "desktop".to_owned()
}

/// Desktop only: `GFX_SHOT=name.png` saves a frame and exits, after pressing the
/// buttons listed in `GFX_PRESS`, for example `0,1,1`.
fn capture_request(settings: &mut Settings) -> Option<String> {
    if cfg!(target_os = "android") {
        return None;
    }
    let presses = std::env::var("GFX_PRESS").unwrap_or_default();
    for button in presses.split(',').filter_map(|p| p.trim().parse().ok()) {
        settings.press(button);
    }
    std::env::var("GFX_SHOT").ok()
}

/// Opens the window and runs until it is closed.
pub fn run() {
    let size = if cfg!(target_os = "android") {
        ANDROID_SIZE
    } else {
        DESKTOP_SIZE
    };
    let (mut rl, thread) = sola_raylib::init()
        .size(size.0, size.1)
        .title("Gfx Testbed")
        .msaa_4x()
        .build();
    let sky = Color::new(SKY[0], SKY[1], SKY[2], 255);

    let started = Instant::now();
    let world = World::generate();
    let bake_ms = started.elapsed().as_secs_f32() * 1000.0;

    // Declared after `rl`, so it is dropped while the GL context still exists.
    let mut renderer = match Renderer::new(&mut rl, &thread, &world) {
        Ok(renderer) => renderer,
        Err(why) => {
            // Shown on screen because a phone has no console.
            while !rl.window_should_close() {
                let mut d = rl.begin_drawing(&thread);
                d.clear_background(Color::BLACK);
                d.draw_text(why, 40, 40, 30, Color::WHITE);
            }
            return;
        }
    };

    let gpu = gpu_name();
    let mut settings = Settings::default();
    let shot = capture_request(&mut settings);
    let mut rig = Rig::new(&world);
    let mut frames = FrameStats::default();
    let mut count = 0u32;

    while !rl.window_should_close() {
        let dt = rl.get_frame_time().min(0.1);
        if count > 0 {
            frames.push(rl.get_frame_time() * 1000.0);
        }
        let time = rl.get_time() as f32;
        let walking = rig.input(&rl, &mut settings);
        rig.update(&world, settings.auto_camera, walking, time, dt);

        let cpu = Instant::now();
        renderer.stream(&world, rig.eye(), &settings);
        let screen = (rl.get_screen_width(), rl.get_screen_height());
        {
            let mut d = rl.begin_drawing(&thread);
            d.clear_background(sky);
            let drawn = renderer.draw(
                &mut d,
                rig.eye(),
                rig.target(),
                screen.0 as f32 / screen.1 as f32,
                time,
                &settings,
            );
            let info = Info {
                drawn,
                build_ms: renderer.last_build_ms,
                bake_ms,
                size: screen,
                gpu: &gpu,
            };
            hud::draw(&mut d, &settings, &frames, &info);
            frames.cpu_ms = cpu.elapsed().as_secs_f32() * 1000.0;
        }

        count += 1;
        if let Some(name) = shot.as_deref().filter(|_| count == 120) {
            rl.take_screenshot(&thread, name);
            break;
        }
    }
}
