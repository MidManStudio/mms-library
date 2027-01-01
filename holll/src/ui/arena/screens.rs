// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/ui/arena/screens.rs"
// ============================================================================

//! Where the card draft, pause and result screens put their buttons.

use crate::ui::geometry::{Point, Rect, Size};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DraftLayout {
    pub cards: [Rect; 3],
    pub skip_btn: Rect,
}

impl DraftLayout {
    pub fn new(screen: Size) -> DraftLayout {
        let w = screen.width.max(320.0);
        let h = screen.height.max(240.0);
        let top_bar = (h * 0.27).max(88.0);
        let skip_h = (h * 0.11).max(32.0);
        let bottom_gap = (h * 0.032).max(8.0);
        let available_h = (h - top_bar - skip_h - bottom_gap * 2.2).max(110.0);
        let card_h = available_h.min(h * 0.56);

        let panel_w = (w * 0.86).min(h * 1.7);
        let gap = (panel_w * 0.035).max(10.0);
        let max_card_w = (panel_w - gap * 2.0) / 3.0;
        let card_w = max_card_w.min(card_h * 0.82);
        let used_w = card_w * 3.0 + gap * 2.0;
        let panel_x = (w - used_w) / 2.0;
        let card_y = top_bar + (available_h - card_h) * 0.35;

        let cards = [
            Rect::new(panel_x, card_y, card_w, card_h),
            Rect::new(panel_x + card_w + gap, card_y, card_w, card_h),
            Rect::new(panel_x + (card_w + gap) * 2.0, card_y, card_w, card_h),
        ];
        let skip_w = (used_w * 0.44).max(156.0);
        let skip_btn = Rect::new(
            (w - skip_w) / 2.0,
            card_y + card_h + bottom_gap,
            skip_w,
            skip_h,
        );
        DraftLayout { cards, skip_btn }
    }

    pub fn card_at(&self, point: Point) -> Option<usize> {
        self.cards.iter().position(|rect| rect.contains(point))
    }
}

/// Pause overlay button layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PauseLayout {
    pub resume_btn: Rect,
    pub cancel_btn: Rect,
}

impl PauseLayout {
    pub fn new(screen: Size) -> PauseLayout {
        let w = screen.width.max(320.0);
        let h = screen.height.max(240.0);
        let bw = (h * 0.62).clamp(180.0, w * 0.6);
        let bh = (h * 0.13).max(40.0);
        let gap = h * 0.03;
        let total_h = bh * 2.0 + gap;
        let x = (w - bw) / 2.0;
        let y = (h - total_h) / 2.0 + 18.0;
        PauseLayout {
            resume_btn: Rect::new(x, y, bw, bh),
            cancel_btn: Rect::new(x, y + bh + gap, bw, bh),
        }
    }
}

/// End-of-duel result overlay button layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResultLayout {
    pub continue_btn: Rect,
}

impl ResultLayout {
    pub fn new(screen: Size) -> ResultLayout {
        let w = screen.width.max(320.0);
        let h = screen.height.max(240.0);
        let bw = (h * 0.66).clamp(190.0, w * 0.6);
        let bh = (h * 0.14).max(42.0);
        ResultLayout {
            continue_btn: Rect::new((w - bw) / 2.0, h * 0.58, bw, bh),
        }
    }
}
