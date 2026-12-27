// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/app/arena.rs"
// ============================================================================

//! Top-level state machine for the 3D arena practice mode: Draft, Playing,
//! Spellbook, and Paused.

use crate::simulation::arena::cards::DraftState;
use crate::simulation::arena::duel::{ArenaDuel, DuelInput};
use crate::simulation::arena::spells::SpellId;
use crate::ui::arena::{
    ArenaHudLayout, DraftLayout, PauseLayout, SpellbookAction, SpellbookLayout,
};
use crate::ui::geometry::{Point, Size};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArenaPhase {
    Draft,
    Playing,
    Spellbook,
    Paused,
}

#[derive(Clone, Debug)]
pub struct ArenaState {
    pub phase: ArenaPhase,
    pub draft: DraftState,
    pub duel: ArenaDuel,
}

impl ArenaState {
    pub fn new(seed: u64) -> ArenaState {
        let draft = DraftState::new(seed);
        let duel = ArenaDuel::new(seed, SpellId::Fireball, SpellId::RingOfIce, None);
        ArenaState {
            phase: ArenaPhase::Draft,
            draft,
            duel,
        }
    }

    pub fn is_playing(&self) -> bool {
        self.phase == ArenaPhase::Playing
    }

    pub fn tick(&mut self, input: DuelInput, dt: f32) {
        match self.phase {
            ArenaPhase::Draft => {
                let _ = self.draft.tick(dt);
                if self.draft.is_done() {
                    self.start_duel_from_draft();
                }
            }
            ArenaPhase::Playing => {
                let _ = self.duel.step_frame(input, dt);
            }
            ArenaPhase::Spellbook | ArenaPhase::Paused => {}
        }
    }

    pub fn toggle_spellbook(&mut self) {
        self.phase = match self.phase {
            ArenaPhase::Playing => ArenaPhase::Spellbook,
            ArenaPhase::Spellbook => ArenaPhase::Playing,
            other => other,
        };
    }

    pub fn toggle_pause(&mut self) {
        self.phase = match self.phase {
            ArenaPhase::Playing => ArenaPhase::Paused,
            ArenaPhase::Paused | ArenaPhase::Spellbook => ArenaPhase::Playing,
            ArenaPhase::Draft => ArenaPhase::Draft,
        };
    }

    pub fn skip_draft(&mut self) {
        if self.phase == ArenaPhase::Draft {
            self.draft.finish_immediately();
            self.start_duel_from_draft();
        }
    }

    pub fn reset_duel(&mut self) {
        self.duel.reset();
        self.phase = ArenaPhase::Playing;
    }

    /// Handles a tap/click on arena UI overlays or top-bar buttons.
    /// Returns `true` when the user asks to leave back to the main menu.
    pub fn press_ui(&mut self, screen: Size, at: Point) -> bool {
        match self.phase {
            ArenaPhase::Draft => {
                let layout = DraftLayout::new(screen);
                if layout.skip_btn.contains(at) {
                    self.skip_draft();
                } else if let Some(idx) = layout.card_at(at) {
                    self.draft.pick(idx);
                    if self.draft.is_done() {
                        self.start_duel_from_draft();
                    }
                }
                false
            }
            ArenaPhase::Playing => {
                let layout = ArenaHudLayout::new(screen);
                if layout.menu_btn.contains(at) {
                    return true;
                }
                if layout.pause_btn.contains(at) {
                    self.phase = ArenaPhase::Paused;
                } else if layout.reset_btn.contains(at) {
                    self.duel.reset();
                } else if layout.spells_btn.contains(at) {
                    self.phase = ArenaPhase::Spellbook;
                }
                false
            }
            ArenaPhase::Spellbook => {
                let layout = SpellbookLayout::new(screen);
                match layout.action_at(at) {
                    Some(SpellbookAction::Close) => self.phase = ArenaPhase::Playing,
                    Some(SpellbookAction::ClearBoosts) => self.duel.clear_boosts(),
                    Some(SpellbookAction::Equip(spell)) => self.duel.set_spell(spell),
                    Some(SpellbookAction::ApplyBoost(card)) => self.duel.apply_boost(card),
                    None => {}
                }
                false
            }
            ArenaPhase::Paused => {
                let layout = PauseLayout::new(screen);
                if layout.resume_btn.contains(at) {
                    self.phase = ArenaPhase::Playing;
                } else if layout.spells_btn.contains(at) {
                    self.phase = ArenaPhase::Spellbook;
                } else if layout.reset_btn.contains(at) {
                    self.reset_duel();
                } else if layout.exit_btn.contains(at) {
                    return true;
                }
                false
            }
        }
    }

    fn start_duel_from_draft(&mut self) {
        self.duel.set_spell(self.draft.primary);
        self.duel.set_spell(self.draft.secondary);
        if let Some(card) = self.draft.boost {
            self.duel.clear_boosts();
            self.duel.apply_boost(card);
        }
        self.phase = ArenaPhase::Playing;
    }
}
