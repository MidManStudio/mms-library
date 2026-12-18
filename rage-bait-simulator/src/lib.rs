// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/rage-bait-simulator.md, section "lib.rs"
// ============================================================================
mod touch_controls;

use sola_raylib::prelude::*;
use touch_controls::{TouchControls, TouchPoint};

const STARTING_SCREEN_WIDTH: i32 = 1280;
const STARTING_SCREEN_HEIGHT: i32 = 720;

pub fn run() {
    let (mut rl, thread) = init()
        .size(STARTING_SCREEN_WIDTH, STARTING_SCREEN_HEIGHT)
        .title("Rage Bait Simulator")
        .build();
    rl.set_target_fps(60);

    let mut player = Vector3::new(0.0, 0.65, 0.0);
    let mut camera_yaw = 0.75_f32;
    let mut camera_pitch = 0.72_f32;
    let mut touch_controls = TouchControls::default();

    while !rl.window_should_close() {
        let frame_time = rl.get_frame_time().clamp(0.0, 0.1);
        let screen_width = rl.get_screen_width() as f32;
        let screen_height = rl.get_screen_height() as f32;
        let touches = collect_touches(&rl);
        let controls = touch_controls.update(&touches, screen_width, screen_height, frame_time);

        camera_yaw -= controls.look_delta.0 * 0.004;
        camera_pitch = (camera_pitch + controls.look_delta.1 * 0.003).clamp(0.25, 1.35);

        let mut move_x = controls.move_axis.0;
        let mut move_y = controls.move_axis.1;
        if rl.is_key_down(KeyboardKey::KEY_A) {
            move_x -= 1.0;
        }
        if rl.is_key_down(KeyboardKey::KEY_D) {
            move_x += 1.0;
        }
        if rl.is_key_down(KeyboardKey::KEY_W) {
            move_y -= 1.0;
        }
        if rl.is_key_down(KeyboardKey::KEY_S) {
            move_y += 1.0;
        }

        let move_length = (move_x * move_x + move_y * move_y).sqrt().max(1.0);
        move_x /= move_length;
        move_y /= move_length;
        let sin_yaw = camera_yaw.sin();
        let cos_yaw = camera_yaw.cos();
        let speed = 5.0 * frame_time;
        player.x += (move_x * cos_yaw - move_y * sin_yaw) * speed;
        player.z += (move_x * sin_yaw + move_y * cos_yaw) * speed;

        let camera_distance = 15.0;
        let horizontal_distance = camera_distance * camera_pitch.cos();
        let camera = Camera3D::perspective(
            Vector3::new(
                player.x + horizontal_distance * camera_yaw.sin(),
                player.y + camera_distance * camera_pitch.sin(),
                player.z + horizontal_distance * camera_yaw.cos(),
            ),
            player,
            Vector3::new(0.0, 1.0, 0.0),
            45.0,
        );

        let mut drawing = rl.begin_drawing(&thread);
        drawing.clear_background(Color::new(225, 175, 100, 255));
        drawing.draw_mode3D(camera, |mut world, _| {
            world.draw_plane(
                Vector3::new(0.0, 0.0, 0.0),
                Vector2::new(80.0, 80.0),
                Color::new(194, 139, 73, 255),
            );
            world.draw_grid(40, 2.0);
            world.draw_sphere(
                Vector3::new(0.0, 0.65, 0.0),
                2.2,
                Color::new(173, 125, 68, 255),
            );
            world.draw_cube(
                Vector3::new(0.0, 1.2, 0.0),
                0.75,
                1.6,
                0.75,
                Color::new(76, 105, 118, 255),
            );
            world.draw_cube(
                Vector3::new(player.x, player.y, player.z),
                0.8,
                1.3,
                0.8,
                Color::new(60, 75, 110, 255),
            );
            world.draw_cube(
                Vector3::new(7.0, 1.0, 4.0),
                2.0,
                2.0,
                2.0,
                Color::new(99, 62, 48, 255),
            );
        });
        draw_touch_hud(&mut drawing, screen_width, screen_height, controls);
        drawing.draw_text(
            "RAGE BAIT SIMULATOR - ANDROID INPUT SPIKE",
            24,
            20,
            24,
            Color::DARKBROWN,
        );
        drawing.draw_text(
            "Left: move in any direction    Right: look    Button: interact",
            24,
            52,
            18,
            Color::DARKBROWN,
        );
        if controls.action_pressed {
            drawing.draw_text("THE TURRET PROMISES SALVATION", 24, 82, 18, Color::MAROON);
        }
    }
}

#[cfg(target_os = "android")]
unsafe extern "C" {
    fn rage_bait_native_activity_on_create(
        activity: *mut std::ffi::c_void,
        saved_state: *mut std::ffi::c_void,
        saved_state_size: usize,
    );
}

#[cfg(target_os = "android")]
#[no_mangle]
pub unsafe extern "C" fn ANativeActivity_onCreate(
    activity: *mut std::ffi::c_void,
    saved_state: *mut std::ffi::c_void,
    saved_state_size: usize,
) {
    rage_bait_native_activity_on_create(activity, saved_state, saved_state_size);
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn main(
    _argc: std::ffi::c_int,
    _argv: *mut *mut std::ffi::c_char,
) -> std::ffi::c_int {
    run();
    0
}

fn collect_touches(rl: &RaylibHandle) -> Vec<TouchPoint> {
    (0..rl.get_touch_point_count())
        .map(|index| {
            let position = rl.get_touch_position(index);
            TouchPoint {
                id: rl.get_touch_point_id(index),
                x: position.x,
                y: position.y,
            }
        })
        .collect()
}

fn draw_touch_hud(
    drawing: &mut RaylibDrawHandle<'_>,
    screen_width: f32,
    screen_height: f32,
    controls: touch_controls::ControlFrame,
) {
    let scale = (screen_height / 720.0).clamp(0.65, 1.8);
    let radius = 72.0 * scale;
    let origin = controls
        .stick_origin
        .unwrap_or((105.0 * scale, screen_height - 125.0 * scale));
    let knob = controls.stick_knob.unwrap_or((origin.0, origin.1));
    drawing.draw_circle_v(
        Vector2::new(origin.0, origin.1),
        radius,
        Color::new(50, 38, 27, 105),
    );
    drawing.draw_circle_lines(
        origin.0 as i32,
        origin.1 as i32,
        radius,
        Color::new(250, 231, 195, 190),
    );
    drawing.draw_circle_v(
        Vector2::new(knob.0, knob.1),
        27.0 * scale,
        Color::new(250, 231, 195, 210),
    );

    let action_center = Vector2::new(screen_width - 108.0 * scale, screen_height - 116.0 * scale);
    drawing.draw_circle_v(action_center, 54.0 * scale, Color::new(108, 48, 40, 205));
    drawing.draw_circle_lines(
        action_center.x as i32,
        action_center.y as i32,
        54.0 * scale,
        Color::new(255, 224, 184, 230),
    );
    drawing.draw_text(
        "USE",
        (action_center.x - 19.0 * scale) as i32,
        (action_center.y - 9.0 * scale) as i32,
        (18.0 * scale) as i32,
        Color::RAYWHITE,
    );
}
