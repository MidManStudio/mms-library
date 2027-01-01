// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/scenes/mod.rs"
// ============================================================================
//! One sub-folder per graphics experiment. A scene only describes its ground;
//! `shared::field` draws it.

mod blocks;
mod meadow;

use std::rc::Rc;

use crate::shared::field::Land;
use crate::shared::settings::{Scene, Shape};
use crate::shared::world::World;

pub fn build(scene: Scene, shape: Shape, world: &Rc<World>) -> Box<dyn Land> {
    match scene {
        Scene::Meadow => Box::new(meadow::Meadow::new(Rc::clone(world))),
        Scene::Blocks => Box::new(blocks::Blocks::new(Rc::clone(world), shape)),
    }
}
