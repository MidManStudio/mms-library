// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/anim.md, section "src/anim/recoil.rs"
// ============================================================================

//! The revolver kick: the wrist snaps up in about a tenth of a second and
//! settles back, timed from the reference video.

/// Seconds from trigger to the top of the kick.
pub const ATTACK: f32 = 0.09;

/// One hand's recoil. The value runs 0 at rest, about 1 at the top of a kick.
#[derive(Clone, Copy, Debug)]
pub struct Recoil {
    since: f32,
    from: f32,
    peak: f32,
}

impl Default for Recoil {
    fn default() -> Self {
        Recoil {
            since: 10.0,
            from: 0.0,
            peak: 0.0,
        }
    }
}

impl Recoil {
    /// Kicks again from wherever the last kick has got to, so nothing snaps.
    pub fn fire(&mut self, strength: f32) {
        self.from = self.value(0.0);
        self.peak = strength;
        self.since = 0.0;
    }

    pub fn update(&mut self, dt: f32) {
        self.since += dt;
    }

    /// The kick `delay` seconds ago. Elbow and shoulder pass a delay so they
    /// follow the wrist instead of moving with it.
    pub fn value(&self, delay: f32) -> f32 {
        let t = (self.since - delay).max(0.0);
        if t < ATTACK {
            let rise = (t / ATTACK * std::f32::consts::FRAC_PI_2).sin();
            self.from + (self.peak - self.from) * rise
        } else {
            let s = t - ATTACK;
            self.peak * (-s / 0.065).exp() * (s * 17.0).cos()
        }
    }

    /// Seconds since the last shot.
    pub fn since(&self) -> f32 {
        self.since
    }
}
