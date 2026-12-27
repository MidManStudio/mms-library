// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/app/mod.rs"
// ============================================================================
//! Window, main loop, and platform entry points.

#[cfg(target_os = "android")]
mod android;
pub mod online;
pub mod state;

use std::time::{SystemTime, UNIX_EPOCH};

use sola_raylib::prelude::*;

use crate::input::pointer::pressed_at;
use crate::net::Service;
use crate::rendering;
use crate::ui::geometry::Size;
use state::AppState;

#[cfg(not(target_os = "android"))]
const START_SIZE: (i32, i32) = (1100, 720);
/// Zero means the display size, so Raylib neither letterboxes nor scales.
#[cfg(target_os = "android")]
const START_SIZE: (i32, i32) = (0, 0);

/// Opens the window and runs until it is closed.
pub fn run() {
    let (mut rl, thread) = init()
        .size(START_SIZE.0, START_SIZE.1)
        .title("Holll")
        .resizable()
        .build();
    rl.set_target_fps(60);

    let mut state = AppState::with_network(screen_size(&rl), Box::new(Service::new()));
    while !rl.window_should_close() {
        state.resize(screen_size(&rl));
        if let Some(at) = pressed_at(&rl) {
            state.press(at, clock_seed());
        }
        state.update(clock_seed());
        let time = rl.get_time();
        let mut drawing = rl.begin_drawing(&thread);
        rendering::draw(&mut drawing, &state, time);
    }
}

fn screen_size(rl: &RaylibHandle) -> Size {
    Size {
        width: rl.get_screen_width() as f32,
        height: rl.get_screen_height() as f32,
    }
}

/// The moment of the press is the randomness behind the coin flip.
fn clock_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos() as u64)
}
