// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll.md, section "board_tests.rs"
// ============================================================================
use holll::{Board, Coord, ParseError, Player, GATES, HOLE, PIECES_PER_PLAYER, SIZE};

const START: &str = "\
OOOOO.OOOOX
O.........X
O.........X
O.........X
O.........X
.....#.....
O.........X
O.........X
O.........X
O.........X
OXXXX.XXXXX";

fn at(row: u8, col: u8) -> Coord {
    Coord::new(row, col).expect("in bounds")
}

#[test]
fn start_position_matches_the_drawn_board() {
    assert_eq!(Board::start().to_string(), START);
}

#[test]
fn each_side_starts_with_eighteen_pieces() {
    let board = Board::start();
    assert_eq!(board.count(Player::O), usize::from(PIECES_PER_PLAYER));
    assert_eq!(board.count(Player::X), usize::from(PIECES_PER_PLAYER));
}

#[test]
fn start_edges_do_not_overlap_and_skip_the_hole_lanes() {
    for cell in Coord::all() {
        assert!(!(cell.is_home(Player::O) && cell.is_home(Player::X)));
    }
    assert!(!HOLE.is_home(Player::O) && !HOLE.is_home(Player::X));
    for middle in [at(0, 5), at(5, 0), at(5, 10), at(10, 5)] {
        assert!(!middle.is_home(Player::O) && !middle.is_home(Player::X));
    }
}

#[test]
fn setup_is_symmetric_under_half_turn_rotation() {
    let last = SIZE - 1;
    for cell in Coord::all() {
        let turned = at(last - cell.row(), last - cell.col());
        assert_eq!(cell.is_home(Player::O), turned.is_home(Player::X));
        assert_eq!(cell.is_home(Player::X), turned.is_home(Player::O));
    }
}

#[test]
fn gates_touch_the_hole_straight_on() {
    for gate in GATES {
        assert!(gate.is_gate());
        assert!(gate.is_adjacent(HOLE));
        assert!(gate.row() == HOLE.row() || gate.col() == HOLE.col());
    }
    assert!(!at(4, 4).is_gate());
}

#[test]
fn neighbors_respect_the_edges() {
    assert_eq!(at(0, 0).neighbors().count(), 3);
    assert_eq!(at(0, 4).neighbors().count(), 5);
    assert_eq!(at(4, 5).neighbors().count(), 8);
    assert_eq!(Coord::new(SIZE, 0), None);
}

#[test]
fn the_hole_cannot_be_filled() {
    let mut board = Board::empty();
    assert!(!board.set(HOLE, Some(Player::O)));
    assert_eq!(board.get(HOLE), None);
    assert!(board.set(at(3, 3), Some(Player::X)));
}

#[test]
fn text_form_round_trips() {
    let board = Board::parse(START).expect("valid board");
    assert_eq!(board, Board::start());
    assert_eq!(board.to_string(), START);
}

#[test]
fn parse_rejects_bad_input() {
    assert_eq!(Board::parse("OO"), Err(ParseError::WrongRowCount(1)));

    let short = START.replacen("OOOOO.OOOOX", "OOOOO.OOOO", 1);
    assert!(matches!(
        Board::parse(&short),
        Err(ParseError::WrongRowLength { row: 0, len: 10 })
    ));

    let filled_hole = START.replacen(".....#.....", ".....O.....", 1);
    assert_eq!(
        Board::parse(&filled_hole),
        Err(ParseError::BadChar {
            at: HOLE,
            found: 'O'
        })
    );

    let stray_hole_mark = START.replacen("O.........X", "O....#....X", 1);
    assert!(matches!(
        Board::parse(&stray_hole_mark),
        Err(ParseError::BadChar { found: '#', .. })
    ));
}
