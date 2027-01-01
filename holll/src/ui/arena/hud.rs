// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/ui/arena/hud.rs"
// ============================================================================

//! The in-duel controls, placed as in the owner's sketch: the move stick low on
//! the left; Spell 1, Spell 2, Jump, Slide and Dash clustered low on the right,
//! all well clear of the screen edges.

use crate::ui::geometry::{Point, Rect, Size};

/// A round control.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Circle {
    pub center: Point,
    pub radius: f32,
}

impl Circle {
    /// True within `slack` times the radius.
    pub fn contains(&self, at: Point, slack: f32) -> bool {
        (at.x - self.center.x).hypot(at.y - self.center.y) <= self.radius * slack
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HudButton {
    Primary,
    Secondary,
    Jump,
    Slide,
    Dash,
}

impl HudButton {
    pub const ALL: [HudButton; 5] = [
        HudButton::Primary,
        HudButton::Secondary,
        HudButton::Jump,
        HudButton::Slide,
        HudButton::Dash,
    ];
}

/// Offsets from the Jump button in units of screen height, measured from the sketch.
const OFFSETS: [(HudButton, f32, f32, f32); 5] = [
    (HudButton::Primary, -0.387, 0.004, 0.118),
    (HudButton::Secondary, -0.211, -0.168, 0.118),
    (HudButton::Jump, 0.0, 0.0, 0.108),
    (HudButton::Slide, -0.289, 0.258, 0.108),
    (HudButton::Dash, 0.0, 0.246, 0.108),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArenaHudLayout {
    pub screen: Size,
    /// The unit every control is sized in: the screen height, or less on a
    /// narrow window.
    pub unit: f32,
    /// Gap kept between controls and the screen edges.
    pub margin: f32,
    /// Where the move stick rests.
    pub stick: Circle,
    buttons: [Circle; 5],
    pub pause_btn: Rect,
    pub cancel_btn: Rect,
    pub health: Rect,
    pub mana: Rect,
}

impl ArenaHudLayout {
    pub fn new(screen: Size) -> ArenaHudLayout {
        let w = screen.width.max(320.0);
        let h = screen.height.max(240.0);
        let unit = h.min(w / 1.6);
        let margin = unit * 0.09;
        let jump = Point {
            x: w - margin - unit * 0.108,
            y: h - margin - unit * (0.108 + 0.246),
        };
        let buttons = OFFSETS.map(|(_, dx, dy, r)| Circle {
            center: Point {
                x: jump.x + dx * unit,
                y: jump.y + dy * unit,
            },
            radius: r * unit,
        });
        let stick = Circle {
            center: Point {
                x: unit * 0.34,
                y: h - unit * 0.30,
            },
            radius: unit * 0.17,
        };
        let top = margin * 0.6;
        let (bar_w, bar_h) = (unit * 0.2, unit * 0.1);
        let cancel_btn = Rect::new(w - margin - bar_w, top, bar_w, bar_h);
        let pause_btn = Rect::new(cancel_btn.x - margin * 0.4 - bar_w, top, bar_w, bar_h);
        let health = Rect::new(margin, top, unit * 0.62, unit * 0.05);
        let mana = Rect::new(
            margin,
            health.bottom() + unit * 0.018,
            health.width,
            unit * 0.034,
        );
        ArenaHudLayout {
            screen,
            unit,
            margin,
            stick,
            buttons,
            pause_btn,
            cancel_btn,
            health,
            mana,
        }
    }

    pub fn button(&self, button: HudButton) -> Circle {
        let index = OFFSETS.iter().position(|o| o.0 == button).unwrap_or(0);
        self.buttons[index]
    }

    /// The button under `at`, the closest one if two are near.
    pub fn button_at(&self, at: Point) -> Option<HudButton> {
        HudButton::ALL
            .into_iter()
            .filter(|b| self.button(*b).contains(at, 1.12))
            .min_by(|a, b| {
                let far = |b: HudButton| {
                    let c = self.button(b).center;
                    (at.x - c.x).hypot(at.y - c.y)
                };
                far(*a).total_cmp(&far(*b))
            })
    }

    pub fn on_top_bar(&self, at: Point) -> bool {
        self.pause_btn.contains(at) || self.cancel_btn.contains(at)
    }

    /// Where a move stick goes for a thumb landing at `at`: the resting spot if
    /// close to it, else under the thumb, kept on screen. `None` outside the
    /// left part of the screen.
    pub fn stick_for(&self, at: Point) -> Option<Point> {
        if self.stick.contains(at, 1.3) {
            return Some(self.stick.center);
        }
        if at.x > self.screen.width * 0.45 || at.y < self.screen.height * 0.2 {
            return None;
        }
        let pad = self.stick.radius * 0.7;
        Some(Point {
            x: at.x.clamp(pad, self.screen.width * 0.45),
            y: at.y.min(self.screen.height - pad),
        })
    }
}
