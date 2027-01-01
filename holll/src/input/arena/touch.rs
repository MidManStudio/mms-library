// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/input/arena/touch.rs"
// ============================================================================

//! Fingers keep the job they started with: the stick, a button, or looking.
//! A finger on a button also turns the view if it drags, so a player can aim
//! while firing or jumping.

use super::ArenaFrameInput;
use crate::ui::arena::{ArenaHudLayout, HudButton};
use crate::ui::geometry::Point;

/// Radians turned for a drag as long as the screen is tall.
const LOOK_PER_SCREEN: f32 = 4.8;
const DEADZONE: f32 = 0.12;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Role {
    Stick {
        center: Point,
    },
    Button(HudButton),
    Look,
    /// Pressed the top bar; does nothing else until lifted.
    Spent,
}

#[derive(Clone, Copy, Debug)]
struct Finger {
    id: i32,
    role: Role,
    last: Point,
}

/// Fingers on the screen, and what the HUD should show for them.
#[derive(Clone, Debug, Default)]
pub struct TouchState {
    fingers: Vec<Finger>,
    seen: Vec<i32>,
    /// Stick center and deflection while a thumb is on it.
    pub stick: Option<(Point, (f32, f32))>,
    /// Which buttons are under a finger.
    pub held: Vec<HudButton>,
}

fn deflection(center: Point, at: Point, radius: f32) -> (f32, f32) {
    let (mut x, mut y) = ((at.x - center.x) / radius, (at.y - center.y) / radius);
    let length = x.hypot(y);
    if length < DEADZONE {
        return (0.0, 0.0);
    }
    if length > 1.0 {
        x /= length;
        y /= length;
    }
    (x, y)
}

impl TouchState {
    pub fn reset(&mut self) {
        *self = TouchState::default();
    }

    /// The first finger that was not down last frame, for menus.
    pub(super) fn fresh(&mut self, points: &[(i32, Point)]) -> Option<Point> {
        let fresh = points
            .iter()
            .find(|(id, _)| !self.seen.contains(id))
            .map(|p| p.1);
        self.fingers.clear();
        self.stick = None;
        self.held.clear();
        self.seen = points.iter().map(|p| p.0).collect();
        fresh
    }

    pub(super) fn read(
        &mut self,
        hud: &ArenaHudLayout,
        points: &[(i32, Point)],
        frame: &mut ArenaFrameInput,
    ) {
        self.fingers
            .retain(|f| points.iter().any(|(id, _)| *id == f.id));
        self.stick = None;
        self.held.clear();
        let per_pixel = LOOK_PER_SCREEN / hud.screen.height.max(240.0);
        for &(id, at) in points {
            let known = self.fingers.iter().position(|f| f.id == id);
            let fresh = known.is_none() && !self.seen.contains(&id);
            let index = match known {
                Some(index) => index,
                None if fresh => {
                    let taken = |stick_only: bool| {
                        self.fingers.iter().any(|f| match f.role {
                            Role::Stick { .. } => stick_only,
                            Role::Look => !stick_only,
                            _ => false,
                        })
                    };
                    let role = if hud.on_top_bar(at) {
                        frame.ui_press = Some(at);
                        Role::Spent
                    } else if let Some(button) = hud.button_at(at) {
                        self.press(button, frame);
                        Role::Button(button)
                    } else if let Some(center) = hud.stick_for(at).filter(|_| !taken(true)) {
                        Role::Stick { center }
                    } else if !taken(false) {
                        Role::Look
                    } else {
                        Role::Spent
                    };
                    self.fingers.push(Finger { id, role, last: at });
                    self.fingers.len() - 1
                }
                // A finger already down when the duel started is ignored.
                None => continue,
            };
            let finger = self.fingers[index];
            match finger.role {
                Role::Stick { center } => {
                    let (x, y) = deflection(center, at, hud.stick.radius);
                    frame.input.strafe = x;
                    frame.input.forward = -y;
                    self.stick = Some((center, (x, y)));
                }
                Role::Button(button) => {
                    self.held.push(button);
                    match button {
                        HudButton::Primary => frame.input.cast_primary = true,
                        HudButton::Slide => frame.input.slide = true,
                        _ => {}
                    }
                }
                Role::Look | Role::Spent => {}
            }
            if matches!(finger.role, Role::Look | Role::Button(_)) {
                let (dx, dy) = (at.x - finger.last.x, at.y - finger.last.y);
                // A jump this large is a lifted and replaced finger, not a drag.
                if dx.hypot(dy) < hud.screen.height * 0.25 {
                    frame.input.yaw_delta -= dx * per_pixel;
                    frame.input.pitch_delta -= dy * per_pixel;
                }
            }
            self.fingers[index].last = at;
        }
        self.seen = points.iter().map(|p| p.0).collect();
    }

    /// Taps act once, on the way down.
    fn press(&self, button: HudButton, frame: &mut ArenaFrameInput) {
        match button {
            HudButton::Secondary => frame.input.cast_secondary = true,
            HudButton::Jump => frame.input.jump = true,
            HudButton::Dash => frame.input.dash = true,
            HudButton::Primary | HudButton::Slide => {}
        }
    }
}
