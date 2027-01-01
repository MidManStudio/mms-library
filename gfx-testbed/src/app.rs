// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/app.rs"
// ============================================================================
//! Window, scene switching and the main loop.

use std::rc::Rc;
use std::time::Instant;

use sola_raylib::ffi;
use sola_raylib::prelude::*;

use crate::scenes;
use crate::shared::config::{ANDROID_SIZE, DESKTOP_SIZE, SKY, WIND};
use crate::shared::field::{push_out, Field, FAR, FOV, NEAR};
use crate::shared::gpu::{GpuMesh, Kit, View};
use crate::shared::hud::{self, FrameStats, Info};
use crate::shared::input::{Controls, Touches};
use crate::shared::player::{body, Env, Player};
use crate::shared::settings::{Settings, ViewMode};
use crate::shared::world::World;

/// The requested screen size and the window buffer behind it. On Android the
/// buffer takes the window's shape, which differs when a notch takes space.
#[derive(Clone, Copy)]
struct Display {
    screen: (i32, i32),
    buffer: (i32, i32),
}

#[cfg(target_os = "android")]
#[allow(unsafe_code)]
fn buffer_size(screen: (i32, i32)) -> (i32, i32) {
    extern "C" {
        fn ANativeWindow_getWidth(window: *mut std::ffi::c_void) -> i32;
        fn ANativeWindow_getHeight(window: *mut std::ffi::c_void) -> i32;
    }
    // SAFETY: the window exists once raylib has initialised.
    unsafe {
        let window = ffi::GetWindowHandle();
        let size = (
            ANativeWindow_getWidth(window),
            ANativeWindow_getHeight(window),
        );
        if size.0 >= screen.0 && size.1 >= screen.1 {
            size
        } else {
            screen
        }
    }
}

#[cfg(not(target_os = "android"))]
fn buffer_size(screen: (i32, i32)) -> (i32, i32) {
    screen
}

impl Display {
    /// Where a point reported by raylib really is on the drawn screen. Raylib
    /// assumes a letterbox, and the viewport here fills the buffer instead.
    fn point(&self, x: f32, y: f32) -> (f32, f32) {
        let axis = |v: f32, screen: i32, buffer: i32| {
            (v + (buffer - screen) as f32 / 2.0) * screen as f32 / buffer as f32
        };
        (
            axis(x, self.screen.0, self.buffer.0),
            axis(y, self.screen.1, self.buffer.1),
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
    // GL_RENDERER and GL_VERSION. Vendors append long build strings.
    let version: String = text(0x1F02).chars().take(14).collect();
    format!("{} | {version}", text(0x1F01))
}

#[cfg(not(target_os = "android"))]
fn gpu_name() -> String {
    "desktop".to_owned()
}

/// Desktop only: `GFX_SHOT=name.png` saves a frame and exits, after pressing the
/// buttons listed in `GFX_PRESS`, for example `0,6,6`.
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

/// Fingers on the screen, or the mouse on desktop.
fn points(rl: &RaylibHandle, display: &Display) -> Vec<(i32, f32, f32)> {
    #[allow(clippy::unnecessary_cast)]
    let mut points: Vec<(i32, f32, f32)> = (0..rl.get_touch_point_count())
        .map(|i| {
            let at = rl.get_touch_position(i);
            let (x, y) = display.point(at.x, at.y);
            (rl.get_touch_point_id(i) as i32, x, y)
        })
        .collect();
    if cfg!(not(target_os = "android"))
        && points.is_empty()
        && rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT)
    {
        let at = rl.get_mouse_position();
        points.push((0, at.x, at.y));
    }
    points
}

/// WASD, shift and space, for desktop runs.
fn keyboard(rl: &RaylibHandle, controls: &mut Controls) {
    let axis = |plus, minus| {
        f32::from(u8::from(rl.is_key_down(plus))) - f32::from(u8::from(rl.is_key_down(minus)))
    };
    controls.forward += axis(KeyboardKey::KEY_W, KeyboardKey::KEY_S);
    controls.side += axis(KeyboardKey::KEY_D, KeyboardKey::KEY_A);
    controls.run |= rl.is_key_down(KeyboardKey::KEY_LEFT_SHIFT);
    controls.jump |= rl.is_key_pressed(KeyboardKey::KEY_SPACE);
}

/// Opens the window and runs until it is closed.
#[allow(unsafe_code)]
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
    let screen = (rl.get_screen_width(), rl.get_screen_height());
    let display = Display {
        screen,
        buffer: buffer_size(screen),
    };
    let sky = Color::new(SKY[0], SKY[1], SKY[2], 255);

    let started = Instant::now();
    let world = Rc::new(World::generate());
    let bake_ms = started.elapsed().as_secs_f32() * 1000.0;

    // GPU owners are declared after `rl`, so they are dropped first.
    let mut kit = match Kit::new(&mut rl, &thread) {
        Ok(kit) => kit,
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
    let parts: Vec<GpuMesh> = body().iter().filter_map(GpuMesh::upload).collect();

    let gpu = gpu_name();
    let mut settings = Settings::default();
    let shot = capture_request(&mut settings);
    let mut land = scenes::build(settings.scene, settings.shape, &world);
    let mut field = Field::new(land.as_ref(), &world, &kit.atlas, settings.tree_detail());
    let mut built = (settings.scene, settings.shape);
    let mut player = {
        let surface = |x, z| land.surface(x, z);
        Player::new(&Env {
            surface: &surface,
            push: &|_, _| {},
            water: land.water_level(),
        })
    };
    // Desktop captures can start anywhere: `GFX_AT=x,z,yaw`.
    if let Ok(at) = std::env::var("GFX_AT") {
        let mut at = at.split(',').filter_map(|v| v.parse::<f32>().ok());
        if let (Some(x), Some(z), Some(yaw)) = (at.next(), at.next(), at.next()) {
            player.pos = [x, land.surface(x, z), z];
            player.yaw = yaw;
        }
    }
    let mut touches = Touches::default();
    let mut frames = FrameStats::default();
    let mut count = 0u32;

    while !rl.window_should_close() {
        let dt = rl.get_frame_time().min(0.05);
        if count > 0 {
            frames.push(rl.get_frame_time() * 1000.0);
        }
        let time = rl.get_time() as f32;
        let flat = (screen.0 as f32, screen.1 as f32);
        let mut controls = touches.read(&points(&rl, &display), flat, &settings);
        keyboard(&rl, &mut controls);
        if let Some(button) = controls.tap {
            settings.press(button);
        }

        let cpu = Instant::now();
        if (settings.scene, settings.shape) != built {
            built = (settings.scene, settings.shape);
            land = scenes::build(settings.scene, settings.shape, &world);
            field = Field::new(land.as_ref(), &world, &kit.atlas, settings.tree_detail());
        }
        let surface = |x, z| land.surface(x, z);
        let push = |p: &mut [f32; 2], r| push_out(land.as_ref(), &world, p, r);
        let env = Env {
            surface: &surface,
            push: &push,
            water: land.water_level(),
        };
        player.update(&env, settings.view, &controls, time, dt);
        let (eye, target) = player.camera(&env, settings.view);
        field.update(land.as_ref(), &world, eye, &settings);
        let view = View {
            eye,
            target,
            aspect: flat.0 / flat.1,
            time,
            wind: WIND,
            pusher: player.pusher(settings.view),
        };
        {
            let mut d = rl.begin_drawing(&thread);
            // SAFETY: plain GL state on the render thread.
            unsafe {
                ffi::rlViewport(0, 0, display.buffer.0, display.buffer.1);
                ffi::rlSetClipPlanes(f64::from(NEAR), f64::from(FAR));
            }
            d.clear_background(sky);
            kit.begin_frame(&view);
            let drawn = {
                let camera = Camera3D::perspective(
                    Vector3::new(eye.x, eye.y, eye.z),
                    Vector3::new(target.x, target.y, target.z),
                    Vector3::new(0.0, 1.0, 0.0),
                    FOV,
                );
                let mut mode = d.begin_mode3D(camera);
                let mut drawn = field.draw(&mut kit, &view, &settings);
                if settings.view == ViewMode::Third {
                    for (part, pose) in player.pose() {
                        kit.actor.draw(&parts[part], &pose, &mut drawn);
                    }
                    let [x, _, z, _] = view.pusher;
                    mode.draw_cylinder(
                        Vector3::new(x, surface(x, z) + 0.02, z),
                        0.42,
                        0.42,
                        0.01,
                        14,
                        Color::new(0, 0, 0, 80),
                    );
                }
                drawn
            };
            let info = Info {
                drawn,
                build_ms: field.build_ms,
                bake_ms,
                size: screen,
                gpu: &gpu,
            };
            hud::draw(&mut d, &settings, &frames, &info, &touches);
            frames.cpu_ms = cpu.elapsed().as_secs_f32() * 1000.0;
        }

        count += 1;
        if let Some(name) = shot.as_deref().filter(|_| count == 150) {
            rl.take_screenshot(&thread, name);
            break;
        }
    }
}
