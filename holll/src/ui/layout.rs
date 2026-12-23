// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/ui.md, section "src/ui/layout.rs"
// ============================================================================
use super::geometry::{Point, Rect, Size};
use crate::simulation::board::{Coord, SIZE};

const MARGIN_SHARE: f32 = 0.03;
/// Largest share of the long screen side the board may take.
const BOARD_SHARE: f32 = 0.68;

/// Where the board and the in-match controls sit for one screen size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    board: Rect,
    hud: Rect,
    cell: f32,
    margin: f32,
}

impl Layout {
    /// Wide screens put the panel beside the board, tall screens put it below.
    pub fn new(screen: Size) -> Layout {
        let width = screen.width.max(1.0);
        let height = screen.height.max(1.0);
        let margin = width.min(height) * MARGIN_SHARE;
        let (board, hud) = if width >= height {
            let side = (height - 2.0 * margin).min(width * BOARD_SHARE);
            let board = Rect::new(margin, (height - side) / 2.0, side, side);
            let left = board.right() + margin;
            let hud = Rect::new(left, margin, width - left - margin, height - 2.0 * margin);
            (board, hud)
        } else {
            let side = (width - 2.0 * margin).min(height * BOARD_SHARE);
            let board = Rect::new((width - side) / 2.0, margin, side, side);
            let top = board.bottom() + margin;
            let hud = Rect::new(margin, top, width - 2.0 * margin, height - top - margin);
            (board, hud)
        };
        Layout {
            board,
            hud,
            cell: board.width / f32::from(SIZE),
            margin,
        }
    }

    pub fn board(&self) -> Rect {
        self.board
    }

    pub fn hud(&self) -> Rect {
        self.hud
    }

    pub fn cell_size(&self) -> f32 {
        self.cell
    }

    pub fn cell_rect(&self, at: Coord) -> Rect {
        Rect::new(
            self.board.x + f32::from(at.col()) * self.cell,
            self.board.y + f32::from(at.row()) * self.cell,
            self.cell,
            self.cell,
        )
    }

    pub fn cell_center(&self, at: Coord) -> Point {
        self.cell_rect(at).center()
    }

    /// The cell under `point`, the hole included. `None` off the board.
    pub fn cell_at(&self, point: Point) -> Option<Coord> {
        if !self.board.contains(point) {
            return None;
        }
        let col = ((point.x - self.board.x) / self.cell) as u8;
        let row = ((point.y - self.board.y) / self.cell) as u8;
        Coord::new(row.min(SIZE - 1), col.min(SIZE - 1))
    }

    pub fn menu_button(&self) -> Rect {
        let width = (self.hud.width - self.margin) / 2.0;
        let height = (self.cell * 1.2).min(self.hud.height * 0.3);
        Rect::new(self.hud.x, self.hud.bottom() - height, width, height)
    }

    pub fn pass_button(&self) -> Rect {
        let menu = self.menu_button();
        Rect::new(menu.right() + self.margin, menu.y, menu.width, menu.height)
    }

    /// Panel space above the buttons, for turn, score and messages.
    pub fn status(&self) -> Rect {
        let height = self.menu_button().y - self.margin - self.hud.y;
        Rect::new(self.hud.x, self.hud.y, self.hud.width, height.max(0.0))
    }

    /// Left button on the end-of-match overlay.
    pub fn rematch_button(&self) -> Rect {
        let overlay = self.overlay_button_at(0.0);
        Rect::new(
            overlay.x - overlay.width - self.margin / 2.0,
            overlay.y,
            overlay.width,
            overlay.height,
        )
    }

    /// Right button on the end-of-match overlay.
    pub fn overlay_menu_button(&self) -> Rect {
        self.overlay_button_at(self.margin / 2.0)
    }

    fn overlay_button_at(&self, offset: f32) -> Rect {
        let center = self.board.center();
        Rect::new(
            center.x + offset,
            center.y + self.cell,
            self.board.width * 0.38,
            self.cell * 1.4,
        )
    }
}
