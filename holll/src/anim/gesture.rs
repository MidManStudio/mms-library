// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/anim.md, section "src/anim/gesture.rs"
// ============================================================================

//! Spell gestures as keyed hand targets. Positions are in view space in metres:
//! x to the right, y up, z forward from the eye. Keys are written for the
//! right hand and mirrored for the left.

/// The motion a spell is cast with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GestureKind {
    /// Both palms driven down: Ring of Ice, Wind Geyser.
    Slam,
    /// Both hands lifted: Stone Wall.
    Raise,
    /// The left hand laying something down: Glass Platform.
    Place,
    /// A cutting sweep: Wind Slice.
    Slash,
    /// An overarm throw: Light Axe.
    Throw,
    /// The left hand sending something up and away: Lightning Bird.
    Loft,
    /// Hands shaping a ball, then pushing it out: Water Ball.
    Orb,
}

/// Seconds a gesture takes to fade in and out.
const FADE_IN: f32 = 0.07;
const FADE_OUT: f32 = 0.16;

#[derive(Clone, Copy)]
struct Key {
    t: f32,
    pos: [f32; 3],
    finger: [f32; 3],
    palm: [f32; 3],
    /// 0 flat hand, 1 fist.
    curl: f32,
}

const fn key(t: f32, pos: [f32; 3], finger: [f32; 3], palm: [f32; 3], curl: f32) -> Key {
    Key {
        t,
        pos,
        finger,
        palm,
        curl,
    }
}

const SLAM: [Key; 3] = [
    key(
        0.0,
        [0.24, -0.08, 0.38],
        [0.0, 0.5, 1.0],
        [0.0, -1.0, 0.3],
        0.2,
    ),
    key(
        0.13,
        [0.2, -0.25, 0.47],
        [0.0, -0.1, 1.0],
        [0.0, -1.0, -0.1],
        0.0,
    ),
    key(
        0.36,
        [0.2, -0.24, 0.46],
        [0.0, 0.0, 1.0],
        [0.0, -1.0, 0.0],
        0.0,
    ),
];
const RAISE: [Key; 3] = [
    key(
        0.0,
        [0.25, -0.4, 0.36],
        [0.0, 0.0, 1.0],
        [0.0, 1.0, 0.0],
        0.3,
    ),
    key(
        0.2,
        [0.22, -0.05, 0.47],
        [0.0, 1.0, 0.3],
        [0.0, 0.3, 1.0],
        0.1,
    ),
    key(
        0.42,
        [0.22, -0.03, 0.47],
        [0.0, 1.0, 0.2],
        [0.0, 0.2, 1.0],
        0.1,
    ),
];
const PLACE: [Key; 3] = [
    key(
        0.0,
        [0.16, -0.18, 0.34],
        [-0.2, 0.3, 1.0],
        [-0.3, -0.9, 0.2],
        0.2,
    ),
    key(
        0.15,
        [0.08, -0.27, 0.54],
        [-0.1, -0.1, 1.0],
        [0.0, -1.0, 0.0],
        0.0,
    ),
    key(
        0.32,
        [0.1, -0.28, 0.52],
        [-0.1, -0.1, 1.0],
        [0.0, -1.0, 0.0],
        0.0,
    ),
];
const SLASH: [Key; 3] = [
    key(
        0.0,
        [0.34, 0.02, 0.34],
        [-0.2, 0.8, 0.6],
        [-1.0, -0.1, 0.2],
        0.0,
    ),
    key(
        0.13,
        [0.02, -0.14, 0.47],
        [-0.9, 0.2, 0.5],
        [-0.1, -1.0, 0.1],
        0.0,
    ),
    key(
        0.24,
        [-0.14, -0.22, 0.4],
        [-1.0, -0.2, 0.3],
        [0.0, -1.0, 0.0],
        0.1,
    ),
];
const THROW: [Key; 3] = [
    key(
        0.0,
        [0.3, 0.06, 0.18],
        [0.0, 1.0, -0.2],
        [-0.4, 0.1, 1.0],
        0.7,
    ),
    key(
        0.16,
        [0.08, -0.06, 0.53],
        [0.0, 0.3, 1.0],
        [-0.3, -0.8, 0.4],
        0.0,
    ),
    key(
        0.3,
        [0.02, -0.18, 0.5],
        [0.0, -0.2, 1.0],
        [-0.2, -1.0, 0.0],
        0.1,
    ),
];
const LOFT: [Key; 3] = [
    key(
        0.0,
        [0.2, -0.24, 0.34],
        [0.0, 0.2, 1.0],
        [0.0, 1.0, 0.0],
        0.5,
    ),
    key(
        0.17,
        [0.14, 0.0, 0.52],
        [0.0, 0.8, 0.6],
        [0.0, 0.6, 0.8],
        0.0,
    ),
    key(
        0.34,
        [0.14, 0.01, 0.5],
        [0.0, 0.8, 0.6],
        [0.0, 0.6, 0.8],
        0.0,
    ),
];
const ORB: [Key; 4] = [
    key(
        0.0,
        [0.22, -0.22, 0.38],
        [0.0, 0.2, 1.0],
        [-1.0, 0.0, 0.0],
        0.4,
    ),
    key(
        0.18,
        [0.13, -0.16, 0.42],
        [-0.1, 0.4, 0.9],
        [-1.0, 0.1, 0.0],
        0.3,
    ),
    key(
        0.34,
        [0.13, -0.11, 0.55],
        [0.0, 1.0, 0.4],
        [-0.2, 0.1, 1.0],
        0.0,
    ),
    key(
        0.46,
        [0.14, -0.12, 0.54],
        [0.0, 1.0, 0.4],
        [-0.2, 0.1, 1.0],
        0.0,
    ),
];

/// Where one hand should be at a moment of a gesture.
#[derive(Clone, Copy, Debug)]
pub(super) struct HandKey {
    pub pos: [f32; 3],
    pub finger: [f32; 3],
    pub palm: [f32; 3],
    pub curl: f32,
    /// How strongly the gesture holds the arm, 0 to 1.
    pub weight: f32,
}

impl GestureKind {
    fn keys(self) -> &'static [Key] {
        match self {
            GestureKind::Slam => &SLAM,
            GestureKind::Raise => &RAISE,
            GestureKind::Place => &PLACE,
            GestureKind::Slash => &SLASH,
            GestureKind::Throw => &THROW,
            GestureKind::Loft => &LOFT,
            GestureKind::Orb => &ORB,
        }
    }

    /// Which arms take part, left then right.
    pub(super) fn arms(self) -> [bool; 2] {
        match self {
            GestureKind::Slam | GestureKind::Raise | GestureKind::Orb => [true, true],
            GestureKind::Place | GestureKind::Loft => [true, false],
            GestureKind::Slash | GestureKind::Throw => [false, true],
        }
    }

    pub fn duration(self) -> f32 {
        self.keys().last().map_or(0.0, |k| k.t) + FADE_OUT
    }

    /// The hand at `t` seconds in; `mirror` is true for the left hand.
    pub(super) fn sample(self, t: f32, mirror: bool) -> HandKey {
        let keys = self.keys();
        let next = keys.iter().position(|k| k.t > t).unwrap_or(keys.len());
        let a = keys[next.saturating_sub(1)];
        let b = keys[next.min(keys.len() - 1)];
        let span = (b.t - a.t).max(1e-4);
        let f = ((t - a.t) / span).clamp(0.0, 1.0);
        let f = f * f * (3.0 - 2.0 * f);
        let mix = |x: [f32; 3], y: [f32; 3]| {
            let mut out = [0.0; 3];
            for i in 0..3 {
                out[i] = x[i] + (y[i] - x[i]) * f;
            }
            if mirror {
                out[0] = -out[0];
            }
            out
        };
        let fade_in = (t / FADE_IN).clamp(0.0, 1.0);
        let fade_out = ((self.duration() - t) / FADE_OUT).clamp(0.0, 1.0);
        HandKey {
            pos: mix(a.pos, b.pos),
            finger: mix(a.finger, b.finger),
            palm: mix(a.palm, b.palm),
            curl: a.curl + (b.curl - a.curl) * f,
            weight: fade_in.min(fade_out),
        }
    }
}
