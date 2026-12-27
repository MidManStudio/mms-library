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
    NextRules,
    NextLimit,
    Start,
    Online,
    Arena,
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
    pub rules: Rect,
    pub limit: Rect,
    /// One line describing the chosen rules.
    pub summary: Rect,
    pub start: Rect,
    pub online: Rect,
    pub arena: Rect,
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
            title: block(0.0, 0.0, 1.0, 0.13),
            subtitle: block(0.0, 0.14, 1.0, 0.05),
            minus: block(0.0, 0.21, 0.28, 0.13),
            value: block(0.30, 0.21, 0.40, 0.13),
            plus: block(0.72, 0.21, 0.28, 0.13),
            presets: [
                (block(0.0, 0.36, 0.31, 0.10), MenuAction::Set(5)),
                (block(0.345, 0.36, 0.31, 0.10), MenuAction::Set(10)),
                (block(0.69, 0.36, 0.31, 0.10), MenuAction::All),
            ],
            rules: block(0.0, 0.49, 0.485, 0.10),
            limit: block(0.515, 0.49, 0.485, 0.10),
            summary: block(0.0, 0.61, 1.0, 0.05),
            start: block(0.0, 0.68, 0.485, 0.14),
            online: block(0.515, 0.68, 0.485, 0.14),
            arena: block(0.0, 0.84, 1.0, 0.14),
        }
    }

    pub fn action_at(&self, point: Point) -> Option<MenuAction> {
        let fixed = [
            (self.minus, MenuAction::Decrease),
            (self.plus, MenuAction::Increase),
            (self.rules, MenuAction::NextRules),
            (self.limit, MenuAction::NextLimit),
            (self.start, MenuAction::Start),
            (self.online, MenuAction::Online),
            (self.arena, MenuAction::Arena),
        ];
        fixed
            .into_iter()
            .chain(self.presets)
            .find(|(rect, _)| rect.contains(point))
            .map(|(_, action)| action)
    }
}
