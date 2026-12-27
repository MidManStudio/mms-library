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
            title: block(0.0, 0.0, 1.0, 0.15),
            subtitle: block(0.0, 0.16, 1.0, 0.06),
            minus: block(0.0, 0.24, 0.28, 0.14),
            value: block(0.30, 0.24, 0.40, 0.14),
            plus: block(0.72, 0.24, 0.28, 0.14),
            presets: [
                (block(0.0, 0.41, 0.31, 0.11), MenuAction::Set(5)),
                (block(0.345, 0.41, 0.31, 0.11), MenuAction::Set(10)),
                (block(0.69, 0.41, 0.31, 0.11), MenuAction::All),
            ],
            rules: block(0.0, 0.57, 0.485, 0.11),
            limit: block(0.515, 0.57, 0.485, 0.11),
            summary: block(0.0, 0.70, 1.0, 0.05),
            start: block(0.0, 0.79, 0.485, 0.17),
            online: block(0.515, 0.79, 0.485, 0.17),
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
        ];
        fixed
            .into_iter()
            .chain(self.presets)
            .find(|(rect, _)| rect.contains(point))
            .map(|(_, action)| action)
    }
}
