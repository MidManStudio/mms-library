// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/anim.md, section "src/anim/spring.rs"
// ============================================================================

//! A critically damped spring, exact for any step size (after Daniel Holden's
//! "Spring-It-On").

/// A value easing toward a goal without overshooting.
#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    pub value: f32,
    pub velocity: f32,
}

impl Spring {
    /// Halves the remaining gap roughly every `halflife` seconds.
    pub fn update(&mut self, goal: f32, halflife: f32, dt: f32) -> f32 {
        let y = 2.0 * std::f32::consts::LN_2 / halflife.max(1e-4);
        let j0 = self.value - goal;
        let j1 = self.velocity + j0 * y;
        let decay = (-y * dt).exp();
        self.value = decay * (j0 + j1 * dt) + goal;
        self.velocity = decay * (self.velocity - j1 * y * dt);
        self.value
    }
}
