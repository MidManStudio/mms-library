// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/ui.md, section "tests/integration/layout.rs"
// ============================================================================
use holll::simulation::board::{Coord, HOLE};
use holll::ui::geometry::{Point, Rect, Size};
use holll::ui::layout::Layout;

const SCREENS: [(f32, f32); 5] = [
    (1100.0, 720.0),
    (1600.0, 720.0),
    (720.0, 1600.0),
    (800.0, 800.0),
    (480.0, 320.0),
];

fn layouts() -> impl Iterator<Item = (Size, Layout)> {
    SCREENS.into_iter().map(|(width, height)| {
        let size = Size { width, height };
        (size, Layout::new(size))
    })
}

fn inside(inner: Rect, outer: Rect) -> bool {
    const SLACK: f32 = 0.01;
    inner.x >= outer.x - SLACK
        && inner.y >= outer.y - SLACK
        && inner.right() <= outer.right() + SLACK
        && inner.bottom() <= outer.bottom() + SLACK
}

fn overlap(a: Rect, b: Rect) -> bool {
    a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
}

#[test]
fn every_cell_is_hit_at_its_center() {
    for (_, layout) in layouts() {
        for cell in Coord::all() {
            assert_eq!(layout.cell_at(layout.cell_center(cell)), Some(cell));
        }
        assert_eq!(layout.cell_at(layout.board().center()), Some(HOLE));
    }
}

#[test]
fn points_off_the_board_hit_no_cell() {
    for (_, layout) in layouts() {
        let board = layout.board();
        let outside = Point {
            x: board.right() + 1.0,
            y: board.center().y,
        };
        assert_eq!(layout.cell_at(outside), None);
        assert_eq!(layout.cell_at(Point { x: -1.0, y: -1.0 }), None);
    }
}

#[test]
fn the_board_is_square_and_the_panel_does_not_cover_it() {
    for (size, layout) in layouts() {
        let screen = Rect::new(0.0, 0.0, size.width, size.height);
        let board = layout.board();
        assert!((board.width - board.height).abs() < 0.01);
        assert!(inside(board, screen), "{size:?}");
        assert!(inside(layout.hud(), screen), "{size:?}");
        assert!(!overlap(board, layout.hud()), "{size:?}");
        assert!(layout.cell_size() > 0.0);
    }
}

#[test]
fn panel_buttons_stay_in_the_panel_and_apart() {
    for (size, layout) in layouts() {
        let (menu, pass) = (layout.menu_button(), layout.pass_button());
        assert!(inside(menu, layout.hud()), "{size:?}");
        assert!(inside(pass, layout.hud()), "{size:?}");
        assert!(!overlap(menu, pass), "{size:?}");
        assert!(!overlap(layout.status(), menu), "{size:?}");
    }
}

#[test]
fn overlay_buttons_sit_on_the_board_and_apart() {
    for (size, layout) in layouts() {
        let (again, menu) = (layout.rematch_button(), layout.overlay_menu_button());
        assert!(inside(again, layout.board()), "{size:?}");
        assert!(inside(menu, layout.board()), "{size:?}");
        assert!(!overlap(again, menu), "{size:?}");
    }
}
