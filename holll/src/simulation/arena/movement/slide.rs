// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/movement/slide.rs"
// ============================================================================

//! Sliding, which ice makes faster and longer.

use super::collide::body;
use super::input::{MoveEvent, MoveInput};
use super::Runner;
use crate::simulation::arena::tuning::{
    ICE_SLIDE_BOOST, ICE_SLIDE_DRAG, ICE_SLIDE_MAX_SPEED, ICE_SLIDE_MIN_SPEED, ICE_SLIDE_TIME,
    SLIDE_BOOST, SLIDE_DRAG, SLIDE_MAX_SPEED, SLIDE_MIN_SPEED, SLIDE_TAP_TIME, SLIDE_TIME,
    STAND_HEIGHT,
};
use crate::simulation::arena::world::{Arena, Surface};

impl Runner {
    pub(super) fn update_slide(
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
        let ice = self.surface == Surface::Ice;
        let speed = self.speed();
        if !self.sliding {
            let min = if ice {
                ICE_SLIDE_MIN_SPEED
            } else {
                SLIDE_MIN_SPEED
            };
            if input.slide && self.slide_released && self.grounded && speed >= min * speed_mult {
                let (boost, max) = if ice {
                    (ICE_SLIDE_BOOST, ICE_SLIDE_MAX_SPEED)
                } else {
                    (SLIDE_BOOST, SLIDE_MAX_SPEED)
                };
                self.sliding = true;
                self.ice_slide = ice;
                self.slide_released = false;
                self.slide_time = 0.0;
                self.set_speed(
                    (speed + boost * speed_mult).clamp(speed, max.max(speed) * speed_mult),
                );
                events.push(MoveEvent::Slid);
            }
            return;
        }
        self.slide_time += dt;
        if ice && !self.ice_slide {
            // Running onto ice mid-slide gives it a fresh, stronger push.
            self.slide_time = 0.0;
            let push = (ICE_SLIDE_BOOST - SLIDE_BOOST) * speed_mult;
            self.set_speed(
                (speed + push)
                    .min(ICE_SLIDE_MAX_SPEED * speed_mult)
                    .max(speed),
            );
            events.push(MoveEvent::Slid);
        }
        self.ice_slide = ice;
        let (drag, limit) = if ice {
            (ICE_SLIDE_DRAG, ICE_SLIDE_TIME)
        } else {
            (SLIDE_DRAG, SLIDE_TIME)
        };
        let speed = self.speed();
        self.set_speed((speed - drag * dt).max(0.0));
        let held = input.slide || self.slide_time < SLIDE_TAP_TIME;
        let done = !held || self.slide_time > limit || !self.grounded;
        if done && arena.is_clear(&body(self.position, STAND_HEIGHT)) {
            self.sliding = false;
        }
    }
}
