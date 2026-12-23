// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/simulation.md, section "src/simulation/rules/coin.rs"
// ============================================================================
use crate::simulation::board::Player;

/// Who starts. The same seed always gives the same side.
pub fn coin_flip(seed: u64) -> Player {
    // SplitMix64, so that nearby clock seeds still give unrelated results.
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    if z & 1 == 0 {
        Player::O
    } else {
        Player::X
    }
}
