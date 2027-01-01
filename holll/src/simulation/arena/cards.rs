// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/simulation/arena/cards.rs"
// ============================================================================

//! Stat boost cards (`+5`, `+10`, `+25`, `+50`, `+100`) and the three-round
//! pre-duel hidden card draft with horizontal flip reveal.

use super::movement::RunnerModifiers;
use super::spells::{SpellId, PRIMARY_SPELLS, SECONDARY_SPELLS};
use super::tuning::{BASE_HEALTH, BASE_MANA};

pub const BOOST_TIERS: [u16; 5] = [5, 10, 25, 50, 100];
pub const DRAFT_SECONDS: f32 = 10.0;
pub const FLIP_SECONDS: f32 = 0.34;
pub const REVEAL_HOLD_SECONDS: f32 = 1.15;

pub const ALL_STATS: [StatKind; 5] = [
    StatKind::Health,
    StatKind::Speed,
    StatKind::Damage,
    StatKind::Jump,
    StatKind::Mana,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatKind {
    Health,
    Speed,
    Damage,
    Jump,
    Mana,
}

impl StatKind {
    pub const fn label(self) -> &'static str {
        match self {
            StatKind::Health => "Health",
            StatKind::Speed => "Speed",
            StatKind::Damage => "Damage",
            StatKind::Jump => "Jump",
            StatKind::Mana => "Mana",
        }
    }

    pub const fn short(self) -> &'static str {
        match self {
            StatKind::Health => "HP",
            StatKind::Speed => "SPD",
            StatKind::Damage => "DMG",
            StatKind::Jump => "JMP",
            StatKind::Mana => "MP",
        }
    }

    pub const fn color(self) -> [u8; 3] {
        match self {
            StatKind::Health => [76, 236, 120],
            StatKind::Speed => [80, 212, 255],
            StatKind::Damage => [255, 106, 68],
            StatKind::Jump => [246, 218, 72],
            StatKind::Mana => [186, 104, 255],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatCard {
    pub stat: StatKind,
    pub value: u16,
}

impl StatCard {
    pub const fn new(stat: StatKind, value: u16) -> StatCard {
        StatCard { stat, value }
    }

    pub const fn is_valid_tier(value: u16) -> bool {
        matches!(value, 5 | 10 | 25 | 50 | 100)
    }
}

/// Accumulated stat card bonuses held by a player for the current duel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StatBonuses {
    pub health: u32,
    pub speed: u32,
    pub damage: u32,
    pub jump: u32,
    pub mana: u32,
}

impl StatBonuses {
    pub fn apply(&mut self, card: StatCard) {
        let amount = u32::from(card.value);
        match card.stat {
            StatKind::Health => self.health = self.health.saturating_add(amount),
            StatKind::Speed => self.speed = self.speed.saturating_add(amount),
            StatKind::Damage => self.damage = self.damage.saturating_add(amount),
            StatKind::Jump => self.jump = self.jump.saturating_add(amount),
            StatKind::Mana => self.mana = self.mana.saturating_add(amount),
        }
    }

    pub fn value(&self, stat: StatKind) -> u32 {
        match stat {
            StatKind::Health => self.health,
            StatKind::Speed => self.speed,
            StatKind::Damage => self.damage,
            StatKind::Jump => self.jump,
            StatKind::Mana => self.mana,
        }
    }

    /// Computes effective combat and movement values from stacked cards.
    pub fn derive(&self) -> DerivedStats {
        DerivedStats {
            max_health: BASE_HEALTH + self.health as f32 * 1.5,
            max_mana: BASE_MANA + self.mana as f32 * 1.2,
            speed_mult: (1.0 + self.speed as f32 * 0.008).min(2.0),
            jump_mult: (1.0 + self.jump as f32 * 0.007).min(1.85),
            damage_mult: (1.0 + self.damage as f32 * 0.015).min(3.0),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DerivedStats {
    pub max_health: f32,
    pub max_mana: f32,
    pub speed_mult: f32,
    pub jump_mult: f32,
    pub damage_mult: f32,
}

impl DerivedStats {
    pub fn runner_modifiers(&self) -> RunnerModifiers {
        RunnerModifiers {
            speed_mult: self.speed_mult,
            jump_mult: self.jump_mult,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftRound {
    BaseSpell,
    SecondarySpell,
    BoostCard,
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraftCard {
    Spell(SpellId),
    Boost(StatCard),
}

/// Three-round pre-duel hidden card draft: base spell, secondary magic, boost.
#[derive(Clone, Debug)]
pub struct DraftState {
    seed: u64,
    round: DraftRound,
    choices: [DraftCard; 3],
    timer: f32,
    revealed: Option<usize>,
    flip_progress: f32,
    reveal_hold: f32,
    picked_primary: Option<SpellId>,
    picked_secondary: Option<SpellId>,
    pub primary: SpellId,
    pub secondary: SpellId,
    pub boost: Option<StatCard>,
}

impl DraftState {
    pub fn new(seed: u64) -> DraftState {
        let mut rng = seed.wrapping_add(0xD6E8_FEB8_6659_FD93);
        let choices = deal_primary(&mut rng);
        DraftState {
            seed: rng,
            round: DraftRound::BaseSpell,
            choices,
            timer: DRAFT_SECONDS,
            revealed: None,
            flip_progress: 0.0,
            reveal_hold: 0.0,
            picked_primary: None,
            picked_secondary: None,
            primary: SpellId::Fireball,
            secondary: SpellId::RingOfIce,
            boost: None,
        }
    }

    pub fn round(&self) -> DraftRound {
        self.round
    }

    pub fn choices(&self) -> [DraftCard; 3] {
        self.choices
    }

    pub fn timer(&self) -> f32 {
        self.timer
    }

    pub fn is_done(&self) -> bool {
        self.round == DraftRound::Done
    }

    /// Index (`0..=2`) of the card currently flipping or revealed, if any.
    pub fn revealed(&self) -> Option<usize> {
        self.revealed
    }

    /// Flip animation progress in `0.0..=1.0` (`0.5` is edge-on).
    pub fn flip_progress(&self) -> f32 {
        self.flip_progress
    }

    pub fn is_revealing(&self) -> bool {
        self.revealed.is_some()
    }

    pub fn picked_primary(&self) -> Option<SpellId> {
        self.picked_primary
    }

    pub fn picked_secondary(&self) -> Option<SpellId> {
        self.picked_secondary
    }

    pub fn picked_boost(&self) -> Option<StatCard> {
        self.boost
    }

    /// Advances the countdown timer or reveal flip animation.
    /// Returns true when a card is auto-picked or the round advances.
    pub fn tick(&mut self, dt: f32) -> bool {
        if self.round == DraftRound::Done {
            return false;
        }
        let step = dt.max(0.0);
        if self.revealed.is_some() {
            self.flip_progress = (self.flip_progress + step / FLIP_SECONDS).min(1.0);
            self.reveal_hold -= step;
            if self.reveal_hold <= 0.0 {
                self.advance();
                return true;
            }
            return false;
        }
        self.timer -= step;
        if self.timer <= 0.0 {
            let pick_idx = (next_u64(&mut self.seed) as usize) % 3;
            self.pick(pick_idx)
        } else {
            false
        }
    }

    /// Picks one of the three face-down cards (`0..=2`) and starts flipping it.
    /// If a card is already revealed, tapping advances straight to the next round.
    pub fn pick(&mut self, index: usize) -> bool {
        if self.round == DraftRound::Done {
            return false;
        }
        if self.revealed.is_some() {
            self.advance();
            return true;
        }
        if index >= 3 {
            return false;
        }
        let card = self.choices[index];
        match (self.round, card) {
            (DraftRound::BaseSpell, DraftCard::Spell(spell)) => {
                self.primary = spell;
                self.picked_primary = Some(spell);
            }
            (DraftRound::SecondarySpell, DraftCard::Spell(spell)) => {
                self.secondary = spell;
                self.picked_secondary = Some(spell);
            }
            (DraftRound::BoostCard, DraftCard::Boost(stat)) => {
                self.boost = Some(stat);
            }
            _ => return false,
        }
        self.revealed = Some(index);
        self.flip_progress = 0.0;
        self.reveal_hold = REVEAL_HOLD_SECONDS;
        self.timer = 0.0;
        true
    }

    /// Moves from a revealed card to the next hidden draft round (or Done).
    pub fn advance(&mut self) {
        if self.revealed.is_none() || self.round == DraftRound::Done {
            return;
        }
        self.revealed = None;
        self.flip_progress = 0.0;
        self.reveal_hold = 0.0;
        match self.round {
            DraftRound::BaseSpell => {
                self.round = DraftRound::SecondarySpell;
                self.choices = deal_secondary(&mut self.seed);
                self.timer = DRAFT_SECONDS;
            }
            DraftRound::SecondarySpell => {
                self.round = DraftRound::BoostCard;
                self.choices = deal_boosts(&mut self.seed);
                self.timer = DRAFT_SECONDS;
            }
            DraftRound::BoostCard => {
                self.round = DraftRound::Done;
                self.timer = 0.0;
            }
            DraftRound::Done => {}
        }
    }

    /// Completes any remaining draft rounds immediately without flip holds.
    pub fn finish_immediately(&mut self) {
        while self.round != DraftRound::Done {
            if self.revealed.is_some() {
                self.advance();
            } else {
                let idx = (next_u64(&mut self.seed) as usize) % 3;
                if self.pick(idx) {
                    self.advance();
                } else {
                    break;
                }
            }
        }
        self.timer = 0.0;
    }
}

fn next_u64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn deal_primary(rng: &mut u64) -> [DraftCard; 3] {
    let mut pool = PRIMARY_SPELLS;
    shuffle(&mut pool, rng);
    [
        DraftCard::Spell(pool[0]),
        DraftCard::Spell(pool[1]),
        DraftCard::Spell(pool[2]),
    ]
}

fn deal_secondary(rng: &mut u64) -> [DraftCard; 3] {
    let mut pool = SECONDARY_SPELLS;
    shuffle(&mut pool, rng);
    [
        DraftCard::Spell(pool[0]),
        DraftCard::Spell(pool[1]),
        DraftCard::Spell(pool[2]),
    ]
}

fn deal_boosts(rng: &mut u64) -> [DraftCard; 3] {
    let mut stats = ALL_STATS;
    shuffle(&mut stats, rng);
    let tier_at = |r: &mut u64| BOOST_TIERS[(next_u64(r) as usize) % BOOST_TIERS.len()];
    [
        DraftCard::Boost(StatCard::new(stats[0], tier_at(rng))),
        DraftCard::Boost(StatCard::new(stats[1], tier_at(rng))),
        DraftCard::Boost(StatCard::new(stats[2], tier_at(rng))),
    ]
}

fn shuffle<T: Copy>(items: &mut [T], rng: &mut u64) {
    for i in (1..items.len()).rev() {
        let j = (next_u64(rng) as usize) % (i + 1);
        items.swap(i, j);
    }
}
