// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/sling-worm.md, section "src/rules/mod.rs"
// ============================================================================
//! Gameplay balance rules backed by compiled Ubel Stratum (`ubel/sling_rules.ubl`)
//! when `UBEL_BIN` is provided, with a matching scalar fallback for plain builds.

#[cfg(ubel_rules_linked)]
#[allow(unsafe_code)]
mod imp {
    extern "C" {
        fn ubel_sw_boost_for_fruit(kind: i32) -> f32;
        fn ubel_sw_midair_power(charges_used: i32) -> f32;
        fn ubel_sw_combo_score(combo: i32, rush_active: bool, is_slice: bool) -> i32;
        fn ubel_sw_rush_gain(is_slice: bool, is_coin: bool) -> f32;
        fn ubel_sw_timescale_for_aim(aim_held: bool, slowmo_left: f32) -> f32;
        fn ubel_sw_spawn_interval(height_m: f32, rush_active: bool) -> f32;
    }

    pub fn boost_for_fruit(kind: i32) -> f32 {
        // SAFETY: pure scalar functions generated from @tier(low) Ubel Stratum code.
        unsafe { ubel_sw_boost_for_fruit(kind) }
    }

    pub fn midair_power(charges_used: i32) -> f32 {
        // SAFETY: pure scalar function generated from @tier(low) Ubel Stratum code.
        unsafe { ubel_sw_midair_power(charges_used) }
    }

    pub fn combo_score(combo: i32, rush_active: bool, is_slice: bool) -> i32 {
        // SAFETY: pure scalar function generated from @tier(low) Ubel Stratum code.
        unsafe { ubel_sw_combo_score(combo, rush_active, is_slice) }
    }

    pub fn rush_gain(is_slice: bool, is_coin: bool) -> f32 {
        // SAFETY: pure scalar function generated from @tier(low) Ubel Stratum code.
        unsafe { ubel_sw_rush_gain(is_slice, is_coin) }
    }

    pub fn timescale_for_aim(aim_held: bool, slowmo_left: f32) -> f32 {
        // SAFETY: pure scalar function generated from @tier(low) Ubel Stratum code.
        unsafe { ubel_sw_timescale_for_aim(aim_held, slowmo_left) }
    }

    pub fn spawn_interval(height_m: f32, rush_active: bool) -> f32 {
        // SAFETY: pure scalar function generated from @tier(low) Ubel Stratum code.
        unsafe { ubel_sw_spawn_interval(height_m, rush_active) }
    }
}

#[cfg(not(ubel_rules_linked))]
mod imp {
    pub fn boost_for_fruit(kind: i32) -> f32 {
        match kind {
            0 => 1.32,
            1 => 1.18,
            2 => 1.24,
            3 => 1.08,
            _ => 1.0,
        }
    }

    pub fn midair_power(charges_used: i32) -> f32 {
        if charges_used <= 0 {
            0.78
        } else if charges_used == 1 {
            0.54
        } else if charges_used == 2 {
            0.30
        } else {
            0.0
        }
    }

    pub fn combo_score(combo: i32, rush_active: bool, is_slice: bool) -> i32 {
        let base = if is_slice { 25 } else { 10 };
        let mult = combo.clamp(1, 12);
        let total = base * mult;
        if rush_active {
            total * 2
        } else {
            total
        }
    }

    pub fn rush_gain(is_slice: bool, is_coin: bool) -> f32 {
        if is_slice {
            0.16
        } else if is_coin {
            0.07
        } else {
            0.06
        }
    }

    pub fn timescale_for_aim(aim_held: bool, slowmo_left: f32) -> f32 {
        if aim_held && slowmo_left > 0.0 {
            0.25
        } else {
            1.0
        }
    }

    pub fn spawn_interval(height_m: f32, rush_active: bool) -> f32 {
        let step = (height_m * 0.0022).min(0.58);
        let mut interval = 1.08 - step;
        if rush_active {
            interval *= 0.68;
        }
        interval.max(0.34)
    }
}

pub use imp::{
    boost_for_fruit, combo_score, midair_power, rush_gain, spawn_interval, timescale_for_aim,
};

/// Returns true when this binary linked the real compiled Ubel Stratum rules object.
pub const fn using_ubel_backend() -> bool {
    cfg!(ubel_rules_linked)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn midair_power_decays_to_exhausted() {
        let p0 = midair_power(0);
        let p1 = midair_power(1);
        let p2 = midair_power(2);
        let p3 = midair_power(3);
        assert!(p0 > p1 && p1 > p2 && p2 > 0.0);
        assert_eq!(p3, 0.0);
    }

    #[test]
    fn combo_score_scales_with_slice_and_rush() {
        let cling = combo_score(2, false, false);
        let slice = combo_score(2, false, true);
        let rush = combo_score(2, true, true);
        assert_eq!(cling, 20);
        assert_eq!(slice, 50);
        assert_eq!(rush, 100);
    }

    #[test]
    fn spawn_interval_respects_floor() {
        assert!((spawn_interval(0.0, false) - 1.08).abs() < 1e-4);
        assert!(spawn_interval(500.0, true) >= 0.34);
    }
}
