// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/app/mod.rs"
// ============================================================================

//! Window setup, input loop, networking tick, and rendering dispatch.

#[cfg(target_os = "android")]
mod android;
pub mod arena;
pub mod online;
pub mod state;

use std::time::{SystemTime, UNIX_EPOCH};

use sola_raylib::prelude::*;

use crate::input::arena::{read_arena_input, TouchLookState};
use crate::input::pointer::pressed_at;
use crate::net::Service;
use crate::rendering;
use crate::ui::geometry::Size;
use arena::ArenaAction;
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

    let mut arena_shader = rendering::load_highp_shader(&mut rl, &thread);
    let mut state = AppState::with_network(screen_size(&rl), Box::new(Service::new()));
    let mut look_state = TouchLookState::default();

    while !rl.window_should_close() {
        let size = screen_size(&rl);
        state.resize(size);
        let dt = rl.get_frame_time().clamp(0.0, 0.05);
        let playing_arena = state.arena().is_some_and(arena::ArenaState::is_playing);
        sync_cursor(&mut rl, playing_arena);

        let mut arena_action = ArenaAction::Stay;
        if state.arena().is_some() {
            let frame = read_arena_input(&rl, size, playing_arena, &mut look_state);
            if let Some(arena) = state.arena_mut() {
                if frame.toggle_pause {
                    arena.toggle_pause();
                }
                if let Some(at) = frame.ui_press {
                    arena_action = arena.press_ui(size, at);
                } else {
                    arena.tick(frame.input, dt);
                }
            }
        } else {
            look_state.reset();
            if let Some(at) = pressed_at(&rl) {
                state.press(at, clock_seed());
            }
        }

        if arena_action != ArenaAction::Stay {
            state.apply_arena_action(arena_action);
            sync_cursor(&mut rl, false);
        }

        state.update(clock_seed());
        let time = rl.get_time();
        let mut drawing = rl.begin_drawing(&thread);
        rendering::draw(
            &mut drawing,
            &state,
            time,
            arena_shader.as_mut(),
            &look_state,
        );
    }
}

#[cfg(not(target_os = "android"))]
fn sync_cursor(rl: &mut RaylibHandle, lock: bool) {
    if lock && !rl.is_cursor_hidden() {
        rl.disable_cursor();
    } else if !lock && rl.is_cursor_hidden() {
        rl.enable_cursor();
    }
}

#[cfg(target_os = "android")]
fn sync_cursor(_rl: &mut RaylibHandle, _lock: bool) {}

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
