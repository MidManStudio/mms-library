// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/shared/settings.rs"
// ============================================================================
//! What the on-screen buttons change, and where those buttons are.

use crate::shared::config::{CLUMP_SPACING, GRASS_RANGE};

const BUTTON_W: i32 = 200;
const BUTTON_H: i32 = 76;
const GAP: i32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scene {
    Meadow,
    Blocks,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quality {
    Low,
    Mid,
    High,
    Ultra,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Third,
    First,
    /// A fixed circuit, the same on every run, for comparing numbers.
    Circuit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GrassStyle {
    Blades,
    Cards,
    Off,
}

/// How the blocks scene turns its cube columns into ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Smooth,
    Terraces,
    Cubes,
}

#[derive(Clone, Copy, Debug)]
pub struct Settings {
    pub scene: Scene,
    pub quality: Quality,
    /// Set once density or range is changed away from the preset.
    pub custom: bool,
    pub view: ViewMode,
    pub grass: GrassStyle,
    pub density: usize,
    pub range: usize,
    pub shape: Shape,
}

impl Default for Settings {
    fn default() -> Self {
        let mut settings = Self {
            scene: Scene::Meadow,
            quality: Quality::Mid,
            custom: false,
            view: ViewMode::Third,
            grass: GrassStyle::Cards,
            density: 0,
            range: 0,
            shape: Shape::Smooth,
        };
        settings.apply(Quality::High);
        settings
    }
}

impl Settings {
    fn apply(&mut self, quality: Quality) {
        self.quality = quality;
        self.custom = false;
        (self.density, self.range) = match quality {
            Quality::Low => (0, 0),
            Quality::Mid => (1, 1),
            Quality::High => (2, 1),
            Quality::Ultra => (3, 2),
        };
    }

    pub fn tree_detail(&self) -> usize {
        match self.quality {
            Quality::Low => 0,
            Quality::Mid => 1,
            Quality::High | Quality::Ultra => 2,
        }
    }

    /// Distance beyond which a chunk's trees are drawn as cards.
    pub fn tree_distance(&self) -> f32 {
        match self.quality {
            Quality::Low => 24.0,
            Quality::Mid => 48.0,
            Quality::High => 80.0,
            Quality::Ultra => 170.0,
        }
    }

    pub fn water_detail(&self) -> f32 {
        match self.quality {
            Quality::Low => 0.0,
            Quality::Mid | Quality::High => 1.0,
            Quality::Ultra => 2.0,
        }
    }

    /// The shape button only exists in the blocks scene.
    pub fn button_count(&self) -> usize {
        if self.scene == Scene::Blocks {
            7
        } else {
            6
        }
    }

    pub fn press(&mut self, button: usize) {
        match button {
            0 => {
                self.scene = match self.scene {
                    Scene::Meadow => Scene::Blocks,
                    Scene::Blocks => Scene::Meadow,
                }
            }
            1 => self.apply(match self.quality {
                Quality::Low => Quality::Mid,
                Quality::Mid => Quality::High,
                Quality::High => Quality::Ultra,
                Quality::Ultra => Quality::Low,
            }),
            2 => {
                self.view = match self.view {
                    ViewMode::Third => ViewMode::First,
                    ViewMode::First => ViewMode::Circuit,
                    ViewMode::Circuit => ViewMode::Third,
                }
            }
            3 => {
                self.grass = match self.grass {
                    GrassStyle::Cards => GrassStyle::Blades,
                    GrassStyle::Blades => GrassStyle::Off,
                    GrassStyle::Off => GrassStyle::Cards,
                }
            }
            4 => {
                self.density = (self.density + 1) % CLUMP_SPACING.len();
                self.custom = true;
            }
            5 => {
                self.range = (self.range + 1) % GRASS_RANGE.len();
                self.custom = true;
            }
            6 => {
                self.shape = match self.shape {
                    Shape::Smooth => Shape::Terraces,
                    Shape::Terraces => Shape::Cubes,
                    Shape::Cubes => Shape::Smooth,
                }
            }
            _ => {}
        }
    }

    pub fn label(&self, button: usize) -> String {
        match button {
            0 => format!("{:?}", self.scene),
            1 if self.custom => "GFX: custom".to_owned(),
            1 => format!("GFX: {:?}", self.quality),
            2 => format!("VIEW: {:?}", self.view),
            3 => format!("GRASS: {:?}", self.grass),
            4 => format!("DENSITY: {}", self.density + 1),
            5 => format!("RANGE: {:.0}m", GRASS_RANGE[self.range]),
            _ => format!("{:?}", self.shape),
        }
    }

    pub fn button_at(&self, x: f32, y: f32) -> Option<usize> {
        (0..self.button_count()).find(|&i| {
            let (left, top, w, h) = button_rect(i);
            x >= left as f32 && x < (left + w) as f32 && y >= top as f32 && y < (top + h) as f32
        })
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn buttons_hit_only_inside_their_rectangles() {
        let settings = Settings::default();
        assert_eq!(settings.button_at(20.0, 20.0), Some(0));
        assert_eq!(settings.button_at(230.0, 40.0), Some(1));
        assert_eq!(settings.button_at(215.0, 40.0), None);
        assert_eq!(settings.button_at(1280.0, 40.0), None);
    }

    #[test]
    fn a_preset_is_replaced_by_manual_changes() {
        let mut settings = Settings::default();
        settings.press(1);
        assert_eq!((settings.quality, settings.density), (Quality::Ultra, 3));
        settings.press(4);
        assert!(settings.custom);
        assert_eq!(settings.label(1), "GFX: custom");
        settings.press(1);
        assert_eq!((settings.quality, settings.custom), (Quality::Low, false));
    }
}
