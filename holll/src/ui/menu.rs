// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/ui.md, section "src/ui/menu.rs"
// ============================================================================
use super::geometry::{Point, Rect, Size};

/// What a press on the setup screen asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    Decrease,
    Increase,
    Set(u8),
    All,
    Start,
}

/// Rectangles of the setup screen for one screen size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuLayout {
    pub title: Rect,
    pub subtitle: Rect,
    pub minus: Rect,
    pub value: Rect,
    pub plus: Rect,
    pub presets: [(Rect, MenuAction); 3],
    pub start: Rect,
}

impl MenuLayout {
    pub fn new(screen: Size) -> MenuLayout {
        let width = (screen.width * 0.92).min(screen.height * 1.1).max(1.0);
        let height = (screen.height * 0.92).min(screen.width * 1.4).max(1.0);
        let x = (screen.width - width) / 2.0;
        let y = (screen.height - height) / 2.0;
        // A block placed by shares of the content area.
        let block = |left: f32, top: f32, wide: f32, tall: f32| {
            Rect::new(
                x + width * left,
                y + height * top,
                width * wide,
                height * tall,
            )
        };
        MenuLayout {
            title: block(0.0, 0.0, 1.0, 0.18),
            subtitle: block(0.0, 0.20, 1.0, 0.08),
            minus: block(0.0, 0.31, 0.28, 0.18),
            value: block(0.30, 0.31, 0.40, 0.18),
            plus: block(0.72, 0.31, 0.28, 0.18),
            presets: [
                (block(0.0, 0.54, 0.31, 0.14), MenuAction::Set(5)),
                (block(0.345, 0.54, 0.31, 0.14), MenuAction::Set(10)),
                (block(0.69, 0.54, 0.31, 0.14), MenuAction::All),
            ],
            start: block(0.15, 0.76, 0.70, 0.18),
        }
    }

    pub fn action_at(&self, point: Point) -> Option<MenuAction> {
        let fixed = [
            (self.minus, MenuAction::Decrease),
            (self.plus, MenuAction::Increase),
            (self.start, MenuAction::Start),
        ];
        fixed
            .into_iter()
            .chain(self.presets)
            .find(|(rect, _)| rect.contains(point))
            .map(|(_, action)| action)
    }
}
