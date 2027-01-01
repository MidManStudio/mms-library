// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/app.md, section "src/rendering/mod.rs"
// ============================================================================

//! Draws the app state. Nothing here changes it.

mod arena;
mod board;
mod convert;
mod hud;
mod lobby;
mod menu;
mod overlay;
mod pieces;
mod text;
mod theme;
mod widgets;

use sola_raylib::prelude::*;

use crate::app::state::AppState;
use crate::input::arena::TouchState;
use crate::simulation::rules::Phase;
use crate::ui::layout::Layout;

pub use arena::ArenaGfx;

/// Work that must happen before the frame is begun.
pub fn prepare(
    rl: &mut RaylibHandle,
    thread: &RaylibThread,
    state: &AppState,
    arena_gfx: &mut ArenaGfx,
) {
    if let Some(arena_state) = state.arena() {
        arena::render_offscreen(rl, thread, arena_state, arena_gfx);
    }
}

pub fn draw(
    d: &mut RaylibDrawHandle<'_>,
    state: &AppState,
    time: f64,
    arena_gfx: &mut ArenaGfx,
    touch: &TouchState,
) {
    if let Some(arena_state) = state.arena() {
        arena::draw(d, state.size(), arena_state, arena_gfx, touch);
        return;
    }
    d.clear_background(theme::BACKGROUND);
    let Some(session) = state.session() else {
        match state.online() {
            Some(online) => lobby::draw(d, state, online),
            None => menu::draw(d, state),
        }
        return;
    };
    let layout = Layout::new(state.size());
    board::draw(d, &layout, session.controller(), time);
    hud::draw(d, &layout, session);
    if let Phase::Over { winner } = session.controller().game().phase() {
        overlay::draw(d, &layout, session, winner);
    }
}
