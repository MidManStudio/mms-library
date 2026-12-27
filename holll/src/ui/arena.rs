// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/ui/arena.rs"
// ============================================================================

//! Raylib-free layout rectangles for the 3D arena HUD, touch controls, card
//! draft overlay, spellbook drawer, and pause screen.

use super::geometry::{Point, Rect, Size};
use crate::simulation::arena::cards::{StatCard, StatKind, ALL_STATS, BOOST_TIERS};
use crate::simulation::arena::spells::{SpellId, PRIMARY_SPELLS, SECONDARY_SPELLS};

/// Touch control zones and top bar buttons during active 3D play.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArenaHudLayout {
    pub screen: Size,
    pub move_pad: Rect,
    pub look_zone: Rect,
    pub primary_btn: Rect,
    pub secondary_btn: Rect,
    pub jump_btn: Rect,
    pub slide_btn: Rect,
    pub spells_btn: Rect,
    pub reset_btn: Rect,
    pub pause_btn: Rect,
    pub menu_btn: Rect,
}

impl ArenaHudLayout {
    pub fn new(screen: Size) -> ArenaHudLayout {
        let w = screen.width.max(320.0);
        let h = screen.height.max(240.0);
        let pad = (w.min(h) * 0.03).max(8.0);
        let top_h = (h * 0.068).clamp(32.0, 48.0);
        let top_w = (w * 0.13).clamp(64.0, 108.0);

        let menu_btn = Rect::new(w - pad - top_w, pad, top_w, top_h);
        let pause_btn = Rect::new(menu_btn.x - pad * 0.5 - top_w, pad, top_w, top_h);
        let reset_btn = Rect::new(pause_btn.x - pad * 0.5 - top_w, pad, top_w, top_h);
        let spells_btn = Rect::new(reset_btn.x - pad * 0.5 - top_w, pad, top_w, top_h);

        let pad_size = (w.min(h) * 0.28).clamp(112.0, 185.0);
        let move_pad = Rect::new(pad, h - pad - pad_size, pad_size, pad_size);

        let btn = (w.min(h) * 0.125).clamp(54.0, 88.0);
        let gap = (pad * 0.7).max(6.0);
        let primary_btn = Rect::new(
            w - pad - btn * 1.15,
            h - pad - btn * 1.15,
            btn * 1.15,
            btn * 1.15,
        );
        let secondary_btn = Rect::new(primary_btn.x - gap - btn, h - pad - btn, btn, btn);
        let jump_btn = Rect::new(
            primary_btn.x,
            primary_btn.y - gap - btn * 0.9,
            btn * 1.15,
            btn * 0.9,
        );
        let slide_btn = Rect::new(
            secondary_btn.x,
            secondary_btn.y - gap - btn * 0.8,
            btn,
            btn * 0.8,
        );

        let look_zone = Rect::new(w * 0.36, top_h + pad * 2.0, w * 0.64, h - top_h - pad * 2.0);

        ArenaHudLayout {
            screen,
            move_pad,
            look_zone,
            primary_btn,
            secondary_btn,
            jump_btn,
            slide_btn,
            spells_btn,
            reset_btn,
            pause_btn,
            menu_btn,
        }
    }

    pub fn move_pad_center(&self) -> Point {
        self.move_pad.center()
    }

    pub fn move_pad_radius(&self) -> f32 {
        self.move_pad.width * 0.44
    }

    pub fn is_on_touch_button(&self, point: Point) -> bool {
        self.primary_btn.contains(point)
            || self.secondary_btn.contains(point)
            || self.jump_btn.contains(point)
            || self.slide_btn.contains(point)
            || self.spells_btn.contains(point)
            || self.reset_btn.contains(point)
            || self.pause_btn.contains(point)
            || self.menu_btn.contains(point)
    }
}

/// Three-card pre-duel draft overlay layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DraftLayout {
    pub cards: [Rect; 3],
    pub skip_btn: Rect,
}

impl DraftLayout {
    pub fn new(screen: Size) -> DraftLayout {
        let w = screen.width.max(320.0);
        let h = screen.height.max(240.0);
        let panel_w = (w * 0.9).min(880.0);
        let panel_x = (w - panel_w) / 2.0;
        let gap = (panel_w * 0.03).clamp(10.0, 24.0);
        let card_w = (panel_w - gap * 2.0) / 3.0;
        let card_h = (h * 0.48).clamp(160.0, 300.0);
        let card_y = h * 0.28;
        let cards = [
            Rect::new(panel_x, card_y, card_w, card_h),
            Rect::new(panel_x + card_w + gap, card_y, card_w, card_h),
            Rect::new(panel_x + (card_w + gap) * 2.0, card_y, card_w, card_h),
        ];
        let skip_w = (panel_w * 0.28).clamp(120.0, 220.0);
        let skip_h = 44.0;
        let skip_btn = Rect::new((w - skip_w) / 2.0, card_y + card_h + 22.0, skip_w, skip_h);
        DraftLayout { cards, skip_btn }
    }

    pub fn card_at(&self, point: Point) -> Option<usize> {
        self.cards.iter().position(|rect| rect.contains(point))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpellbookAction {
    Equip(SpellId),
    ApplyBoost(StatCard),
    ClearBoosts,
    Close,
}

/// Interactive grid layout for swapping all 16 spells and stacking stat boosts.
#[derive(Clone, Debug)]
pub struct SpellbookLayout {
    pub panel: Rect,
    pub close_btn: Rect,
    pub clear_btn: Rect,
    pub primary: Vec<(Rect, SpellId)>,
    pub secondary: Vec<(Rect, SpellId)>,
    pub boosts: Vec<(Rect, StatCard)>,
}

impl SpellbookLayout {
    pub fn new(screen: Size) -> SpellbookLayout {
        let w = screen.width.max(320.0);
        let h = screen.height.max(240.0);
        let pw = (w * 0.94).min(960.0);
        let ph = (h * 0.90).min(640.0);
        let px = (w - pw) / 2.0;
        let py = (h - ph) / 2.0;
        let panel = Rect::new(px, py, pw, ph);
        let pad = 16.0;
        let close_btn = Rect::new(px + pw - pad - 88.0, py + 12.0, 88.0, 34.0);
        let clear_btn = Rect::new(close_btn.x - 120.0, py + 12.0, 110.0, 34.0);

        let inner_w = pw - pad * 2.0;
        let gap = 6.0;

        let p_y = py + 76.0;
        let p_h = ((ph - 120.0) * 0.22).clamp(38.0, 62.0);
        let p_cols = 4;
        let p_cw = (inner_w - gap * (p_cols as f32 - 1.0)) / p_cols as f32;
        let mut primary = Vec::with_capacity(PRIMARY_SPELLS.len());
        for (i, spell) in PRIMARY_SPELLS.into_iter().enumerate() {
            let col = (i % p_cols) as f32;
            let row = (i / p_cols) as f32;
            primary.push((
                Rect::new(
                    px + pad + col * (p_cw + gap),
                    p_y + row * (p_h * 0.56 + gap),
                    p_cw,
                    p_h * 0.56,
                ),
                spell,
            ));
        }

        let s_y = p_y + p_h * 1.18 + 26.0;
        let s_cols = 5;
        let s_cw = (inner_w - gap * (s_cols as f32 - 1.0)) / s_cols as f32;
        let s_rh = (p_h * 0.54).clamp(28.0, 40.0);
        let mut secondary = Vec::with_capacity(SECONDARY_SPELLS.len());
        for (i, spell) in SECONDARY_SPELLS.into_iter().enumerate() {
            let col = (i % s_cols) as f32;
            let row = (i / s_cols) as f32;
            secondary.push((
                Rect::new(
                    px + pad + col * (s_cw + gap),
                    s_y + row * (s_rh + gap),
                    s_cw,
                    s_rh,
                ),
                spell,
            ));
        }

        let b_y = s_y + s_rh * 2.0 + gap + 32.0;
        let label_w = 78.0;
        let tier_w = (inner_w - label_w - gap * (BOOST_TIERS.len() as f32 - 1.0))
            / BOOST_TIERS.len() as f32;
        let b_rh = ((py + ph - pad - b_y - gap * 4.0) / 5.0).clamp(22.0, 38.0);
        let mut boosts = Vec::with_capacity(ALL_STATS.len() * BOOST_TIERS.len());
        for (r, stat) in ALL_STATS.into_iter().enumerate() {
            for (c, value) in BOOST_TIERS.into_iter().enumerate() {
                let x = px + pad + label_w + c as f32 * (tier_w + gap);
                let y = b_y + r as f32 * (b_rh + gap);
                boosts.push((Rect::new(x, y, tier_w, b_rh), StatCard::new(stat, value)));
            }
        }

        SpellbookLayout {
            panel,
            close_btn,
            clear_btn,
            primary,
            secondary,
            boosts,
        }
    }

    pub fn stat_label_rect(&self, row: usize) -> Rect {
        let first = self.boosts[row * BOOST_TIERS.len()].0;
        Rect::new(self.panel.x + 16.0, first.y, 72.0, first.height)
    }

    pub fn action_at(&self, point: Point) -> Option<SpellbookAction> {
        if self.close_btn.contains(point) {
            return Some(SpellbookAction::Close);
        }
        if self.clear_btn.contains(point) {
            return Some(SpellbookAction::ClearBoosts);
        }
        for &(rect, spell) in &self.primary {
            if rect.contains(point) {
                return Some(SpellbookAction::Equip(spell));
            }
        }
        for &(rect, spell) in &self.secondary {
            if rect.contains(point) {
                return Some(SpellbookAction::Equip(spell));
            }
        }
        for &(rect, card) in &self.boosts {
            if rect.contains(point) {
                return Some(SpellbookAction::ApplyBoost(card));
            }
        }
        None
    }
}

/// Pause overlay button layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PauseLayout {
    pub resume_btn: Rect,
    pub spells_btn: Rect,
    pub reset_btn: Rect,
    pub exit_btn: Rect,
}

impl PauseLayout {
    pub fn new(screen: Size) -> PauseLayout {
        let w = screen.width.max(320.0);
        let h = screen.height.max(240.0);
        let bw = (w * 0.42).clamp(180.0, 290.0);
        let bh = 46.0;
        let gap = 12.0;
        let total_h = bh * 4.0 + gap * 3.0;
        let x = (w - bw) / 2.0;
        let y = (h - total_h) / 2.0 + 18.0;
        PauseLayout {
            resume_btn: Rect::new(x, y, bw, bh),
            spells_btn: Rect::new(x, y + (bh + gap), bw, bh),
            reset_btn: Rect::new(x, y + (bh + gap) * 2.0, bw, bh),
            exit_btn: Rect::new(x, y + (bh + gap) * 3.0, bw, bh),
        }
    }
}

/// Helper used by rendering and tests to display stat kind metadata.
pub fn stat_heading(stat: StatKind) -> &'static str {
    stat.short()
}
