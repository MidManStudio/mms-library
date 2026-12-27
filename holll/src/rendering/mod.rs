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
use crate::input::arena::TouchLookState;
use crate::simulation::rules::Phase;
use crate::ui::layout::Layout;

pub use arena::load_highp_shader;

pub fn draw(
    d: &mut RaylibDrawHandle<'_>,
    state: &AppState,
    time: f64,
    arena_shader: Option<&mut Shader>,
    touch: &TouchLookState,
) {
    if let Some(arena_state) = state.arena() {
        arena::draw(d, state.size(), arena_state, time, arena_shader, touch);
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
