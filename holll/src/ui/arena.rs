// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/ui/arena.rs"
// ============================================================================

//! Raylib-free layout rectangles for the 3D arena duel HUD, touch controls,
//! 3-pick card draft overlay, pause screen, and duel result overlay.
//! Tuned for landscape phone screens (e.g. 1600x720 / 800x360) and desktop.

use super::geometry::{Point, Rect, Size};

/// Touch control zones and top bar buttons during active 3D duel play.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArenaHudLayout {
    pub screen: Size,
    pub move_pad: Rect,
    pub look_zone: Rect,
    pub primary_btn: Rect,
    pub secondary_btn: Rect,
    pub jump_btn: Rect,
    pub slide_btn: Rect,
    pub pause_btn: Rect,
    pub cancel_btn: Rect,
}

impl ArenaHudLayout {
    pub fn new(screen: Size) -> ArenaHudLayout {
        let w = screen.width.max(320.0);
        let h = screen.height.max(240.0);
        let short = w.min(h);
        let pad = (short * 0.032).clamp(10.0, 22.0);
        let top_h = (h * 0.082).clamp(32.0, 48.0);
        let top_w = (w * 0.14).clamp(84.0, 126.0);
        let cancel_btn = Rect::new(w - pad - top_w, pad, top_w, top_h);
        let pause_btn = Rect::new(cancel_btn.x - pad * 0.5 - top_w, pad, top_w, top_h);

        let pad_size = (short * 0.34).clamp(112.0, 210.0);
        let move_pad = Rect::new(pad, h - pad - pad_size, pad_size, pad_size);

        let btn = (short * 0.15).clamp(54.0, 96.0);
        let gap = (pad * 0.65).clamp(6.0, 14.0);
        let primary_btn = Rect::new(
            w - pad - btn * 1.15,
            h - pad - btn * 1.15,
            btn * 1.15,
            btn * 1.15,
        );
        let secondary_btn = Rect::new(primary_btn.x - gap - btn, h - pad - btn, btn, btn);
        let jump_btn = Rect::new(
            primary_btn.x,
            primary_btn.y - gap - btn * 0.88,
            btn * 1.15,
            btn * 0.88,
        );
        let slide_btn = Rect::new(
            secondary_btn.x,
            secondary_btn.y - gap - btn * 0.78,
            btn,
            btn * 0.78,
        );
        let look_zone = Rect::new(w * 0.34, top_h + pad * 1.5, w * 0.66, h - top_h - pad * 1.5);

        ArenaHudLayout {
            screen,
            move_pad,
            look_zone,
            primary_btn,
            secondary_btn,
            jump_btn,
            slide_btn,
            pause_btn,
            cancel_btn,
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
            || self.pause_btn.contains(point)
            || self.cancel_btn.contains(point)
    }
}

/// Three-card pre-duel hidden draft overlay layout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DraftLayout {
    pub cards: [Rect; 3],
    pub skip_btn: Rect,
}

impl DraftLayout {
    pub fn new(screen: Size) -> DraftLayout {
        let w = screen.width.max(320.0);
        let h = screen.height.max(240.0);
        let top_bar = (h * 0.27).clamp(88.0, 190.0);
        let skip_h = (h * 0.095).clamp(32.0, 44.0);
        let bottom_gap = (h * 0.032).clamp(8.0, 18.0);
        let available_h = (h - top_bar - skip_h - bottom_gap * 2.2).max(110.0);
        let card_h = available_h.min(310.0);

        let panel_w = (w * 0.86).min(860.0);
        let gap = (panel_w * 0.035).clamp(10.0, 26.0);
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
        let skip_w = (used_w * 0.44).clamp(156.0, 250.0);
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
        let bw = (w * 0.38).clamp(180.0, 290.0);
        let bh = (h * 0.11).clamp(40.0, 50.0);
        let gap = 14.0;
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
        let bw = (w * 0.40).clamp(190.0, 300.0);
        let bh = (h * 0.12).clamp(42.0, 52.0);
        ResultLayout {
            continue_btn: Rect::new((w - bw) / 2.0, h * 0.58, bw, bh),
        }
    }
}
