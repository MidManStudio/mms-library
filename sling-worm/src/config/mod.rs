// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/sling-worm.md, section "src/config/mod.rs"
// ============================================================================
//! Virtual portrait arena dimensions, physics tuning, and skin palettes.

/// Virtual arena size in logical world units (9:16 portrait).
pub const WORLD_W: f32 = 540.0;
pub const WORLD_H: f32 = 960.0;

/// Window launch size on Android and desktop preview.
pub const ANDROID_SIZE: (i32, i32) = (720, 1280);
pub const DESKTOP_SIZE: (i32, i32) = (450, 800);

/// Horizontal arena wall insets inside the virtual canvas.
pub const WALL_LEFT: f32 = 24.0;
pub const WALL_RIGHT: f32 = WORLD_W - 24.0;

/// Height of the spinning fruit blender zone measured from the bottom edge.
pub const BLENDER_TOP_Y: f32 = WORLD_H - 96.0;

/// Fixed simulation tick rate.
pub const FIXED_DT: f32 = 1.0 / 60.0;

/// Downward gravity in virtual world units per second squared (screen +Y is down).
pub const GRAVITY: f32 = 980.0;

/// Restitution on elastic side-wall bounces.
pub const WALL_BOUNCE: f32 = 0.86;

/// Slingshot drag bounds and maximum impulse speed.
pub const MIN_DRAG_DIST: f32 = 14.0;
pub const MAX_DRAG_DIST: f32 = 150.0;
pub const MAX_LAUNCH_SPEED: f32 = 980.0;

/// Minimum head speed that cleanly slices straight through a fruit instead of clinging.
pub const SLICE_SPEED: f32 = 430.0;

/// Slow-motion stamina budget in real seconds while holding aim.
pub const SLOWMO_MAX: f32 = 1.6;
pub const SLOWMO_REFILL_RATE: f32 = 1.25;

/// Worm geometry parameters.
pub const WORM_HEAD_RADIUS: f32 = 18.0;
pub const WORM_SEGMENTS: usize = 9;
pub const WORM_SEGMENT_LEN: f32 = 14.0;
pub const WORM_UNITS_PER_METER: f32 = 100.0;

/// Maximum consecutive mid-air launches allowed before touching a fruit resets them.
pub const MAX_MIDAIR_LAUNCHES: i32 = 3;

/// Duration of Rush frenzy mode in seconds.
pub const RUSH_DURATION: f32 = 6.5;

/// Cling auto-release timeout inside a fruit in seconds.
pub const CLING_HOLD_MAX: f32 = 2.4;

/// Number of dotted preview points calculated for the slingshot trajectory arc.
pub const ARC_DOTS: usize = 18;

/// Built-in worm color palettes unlockable with coins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WormPalette {
    pub name: &'static str,
    pub cost: u32,
    pub body: [u8; 3],
    pub belly: [u8; 3],
    pub outline: [u8; 3],
}

pub const WORM_PALETTES: &[WormPalette] = &[
    WormPalette {
        name: "Peach",
        cost: 0,
        body: [255, 138, 128],
        belly: [255, 204, 188],
        outline: [110, 42, 42],
    },
    WormPalette {
        name: "Lime",
        cost: 25,
        body: [122, 224, 92],
        belly: [204, 247, 168],
        outline: [36, 94, 42],
    },
    WormPalette {
        name: "Berry",
        cost: 60,
        body: [176, 120, 255],
        belly: [228, 204, 255],
        outline: [68, 38, 118],
    },
    WormPalette {
        name: "Mango",
        cost: 120,
        body: [255, 188, 52],
        belly: [255, 236, 160],
        outline: [122, 72, 16],
    },
];
