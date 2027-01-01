// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/shared/input.rs"
// ============================================================================
//! Turns touch points into what the walker wants to do. The left thumb is a
//! joystick that appears where it lands, the right thumb looks around.

use crate::shared::settings::Settings;

/// Joystick travel for full walking speed, in screen pixels.
pub const STICK_RADIUS: f32 = 90.0;
/// Pushing the stick this many radii out runs.
const RUN_AT: f32 = 1.7;

#[derive(Clone, Copy, Debug, Default)]
pub struct Controls {
    pub forward: f32,
    pub side: f32,
    /// Finger movement since the last frame, in pixels.
    pub look: (f32, f32),
    pub run: bool,
    pub jump: bool,
    /// A top button that was just touched.
    pub tap: Option<usize>,
}

/// Centre and radius of the jump button.
pub fn jump_button(size: (f32, f32)) -> (f32, f32, f32) {
    (size.0 - 130.0, size.1 - 130.0, 72.0)
}

/// Centre and radius of the run button.
pub fn run_button(size: (f32, f32)) -> (f32, f32, f32) {
    (size.0 - 300.0, size.1 - 90.0, 56.0)
}

fn inside(button: (f32, f32, f32), x: f32, y: f32) -> bool {
    (x - button.0).hypot(y - button.1) <= button.2 * 1.2
}

type Point = (f32, f32);

/// The finger on the joystick: its id, where it landed and where it is.
#[derive(Clone, Copy)]
struct Stick {
    id: i32,
    origin: Point,
    now: Point,
}

#[derive(Default)]
pub struct Touches {
    stick: Option<Stick>,
    /// Finger id and where it was last frame.
    look: Option<(i32, (f32, f32))>,
    run: Option<i32>,
    seen: Vec<i32>,
}

impl Touches {
    /// The joystick's origin and thumb position while it is held.
    pub fn stick(&self) -> Option<(Point, Point)> {
        self.stick.map(|s| (s.origin, s.now))
    }

    pub fn running(&self) -> bool {
        self.run.is_some()
    }

    /// `points` is every finger on the screen as id, x, y.
    pub fn read(
        &mut self,
        points: &[(i32, f32, f32)],
        size: (f32, f32),
        settings: &Settings,
    ) -> Controls {
        let mut controls = Controls::default();
        let held = |id: i32| points.iter().any(|p| p.0 == id);
        self.stick = self.stick.filter(|s| held(s.id));
        self.look = self.look.filter(|l| held(l.0));
        self.run = self.run.filter(|&id| held(id));
        for &(id, x, y) in points {
            if !self.seen.contains(&id) {
                if let Some(button) = settings.button_at(x, y) {
                    controls.tap = Some(button);
                } else if inside(jump_button(size), x, y) {
                    controls.jump = true;
                } else if inside(run_button(size), x, y) {
                    self.run = Some(id);
                } else if x < size.0 * 0.45 && y > size.1 * 0.25 && self.stick.is_none() {
                    self.stick = Some(Stick {
                        id,
                        origin: (x, y),
                        now: (x, y),
                    });
                } else if self.look.is_none() {
                    self.look = Some((id, (x, y)));
                }
                continue;
            }
            if let Some(stick) = self.stick.as_mut().filter(|s| s.id == id) {
                stick.now = (x, y);
            }
            if let Some(look) = self.look.as_mut().filter(|l| l.0 == id) {
                controls.look = (x - look.1 .0, y - look.1 .1);
                look.1 = (x, y);
            }
        }
        self.seen.clear();
        self.seen.extend(points.iter().map(|p| p.0));

        controls.run = self.run.is_some();
        if let Some(Stick { origin, now, .. }) = self.stick {
            let (dx, dy) = (now.0 - origin.0, now.1 - origin.1);
            let length = dx.hypot(dy);
            if length > 8.0 {
                let strength = (length / STICK_RADIUS).min(1.0) / length;
                controls.side = dx * strength;
                controls.forward = -dy * strength;
                controls.run |= length > STICK_RADIUS * RUN_AT;
            }
        }
        controls
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZE: (f32, f32) = (1606.0, 720.0);

    #[test]
    fn both_thumbs_work_at_once() {
        let (mut touches, settings) = (Touches::default(), Settings::default());
        touches.read(&[(1, 200.0, 500.0), (2, 1000.0, 400.0)], SIZE, &settings);
        let c = touches.read(&[(1, 200.0, 410.0), (2, 1030.0, 390.0)], SIZE, &settings);
        assert!((c.forward - 1.0).abs() < 1e-4 && c.side.abs() < 1e-4);
        assert_eq!(c.look, (30.0, -10.0));
        assert!(!c.run);
        // Lifting the stick thumb stops movement and leaves the look finger.
        let c = touches.read(&[(2, 1040.0, 390.0)], SIZE, &settings);
        assert_eq!((c.forward, c.look.0), (0.0, 10.0));
    }

    #[test]
    fn buttons_fire_once_per_touch() {
        let (mut touches, settings) = (Touches::default(), Settings::default());
        let jump = jump_button(SIZE);
        let first = touches.read(&[(5, jump.0, jump.1), (6, 30.0, 30.0)], SIZE, &settings);
        assert!(first.jump);
        assert_eq!(first.tap, Some(0));
        let again = touches.read(&[(5, jump.0, jump.1), (6, 30.0, 30.0)], SIZE, &settings);
        assert!(!again.jump && again.tap.is_none());
    }

    #[test]
    fn a_long_push_runs() {
        let (mut touches, settings) = (Touches::default(), Settings::default());
        touches.read(&[(1, 300.0, 500.0)], SIZE, &settings);
        assert!(touches.read(&[(1, 300.0, 320.0)], SIZE, &settings).run);
    }
}
