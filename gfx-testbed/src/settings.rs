// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/settings.rs"
// ============================================================================
//! What the on-screen buttons change, and where those buttons are.

use crate::config::{CLUMP_SPACING, GRASS_RANGE};

pub const BUTTON_COUNT: usize = 5;
const BUTTON_W: i32 = 230;
const BUTTON_H: i32 = 76;
const GAP: i32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrassStyle {
    Off,
    Blades,
    Cards,
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub grass: GrassStyle,
    pub density: usize,
    pub range: usize,
    pub wind: bool,
    pub auto_camera: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            grass: GrassStyle::Blades,
            density: 1,
            range: 1,
            wind: true,
            auto_camera: true,
        }
    }
}

impl Settings {
    pub fn press(&mut self, button: usize) {
        match button {
            0 => {
                self.grass = match self.grass {
                    GrassStyle::Blades => GrassStyle::Cards,
                    GrassStyle::Cards => GrassStyle::Off,
                    GrassStyle::Off => GrassStyle::Blades,
                }
            }
            1 => self.density = (self.density + 1) % CLUMP_SPACING.len(),
            2 => self.range = (self.range + 1) % GRASS_RANGE.len(),
            3 => self.wind = !self.wind,
            4 => self.auto_camera = !self.auto_camera,
            _ => {}
        }
    }

    pub fn label(&self, button: usize) -> String {
        match button {
            0 => format!("GRASS: {:?}", self.grass),
            1 => format!("DENSITY: {}", self.density + 1),
            2 => format!("RANGE: {:.0} m", GRASS_RANGE[self.range]),
            3 => format!("WIND: {}", if self.wind { "on" } else { "off" }),
            _ => format!("CAM: {}", if self.auto_camera { "auto" } else { "touch" }),
        }
    }
}

/// Left, top, width and height of a button in screen pixels.
pub fn button_rect(button: usize) -> (i32, i32, i32, i32) {
    (
        12 + button as i32 * (BUTTON_W + GAP),
        12,
        BUTTON_W,
        BUTTON_H,
    )
}

pub fn button_at(x: f32, y: f32) -> Option<usize> {
    (0..BUTTON_COUNT).find(|&i| {
        let (left, top, w, h) = button_rect(i);
        x >= left as f32 && x < (left + w) as f32 && y >= top as f32 && y < (top + h) as f32
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_hit_only_inside_their_rectangles() {
        assert_eq!(button_at(20.0, 20.0), Some(0));
        assert_eq!(button_at(260.0, 40.0), Some(1));
        assert_eq!(button_at(245.0, 40.0), None);
        assert_eq!(button_at(20.0, 300.0), None);
    }

    #[test]
    fn grass_cycles_through_all_three_styles() {
        let mut settings = Settings::default();
        let mut seen = vec![settings.grass];
        for _ in 0..2 {
            settings.press(0);
            seen.push(settings.grass);
        }
        settings.press(0);
        assert_eq!(seen.len(), 3);
        assert!(!seen[1..].contains(&seen[0]));
        assert_eq!(settings.grass, seen[0]);
    }
}
