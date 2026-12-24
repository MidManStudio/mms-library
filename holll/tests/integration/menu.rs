// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/ui.md, section "tests/integration/menu.rs"
// ============================================================================
use holll::simulation::board::PIECES_PER_PLAYER;
use holll::simulation::rules::{Gates, DEFAULT_QUIET_LIMIT};
use holll::ui::geometry::{Point, Size};
use holll::ui::menu::{MenuAction, MenuLayout};
use holll::ui::setup::{RuleSet, Setup};

#[test]
fn every_control_maps_to_its_action() {
    for (width, height) in [(1100.0, 720.0), (720.0, 1600.0), (480.0, 320.0)] {
        let menu = MenuLayout::new(Size { width, height });
        assert_eq!(
            menu.action_at(menu.minus.center()),
            Some(MenuAction::Decrease)
        );
        assert_eq!(
            menu.action_at(menu.plus.center()),
            Some(MenuAction::Increase)
        );
        assert_eq!(menu.action_at(menu.start.center()), Some(MenuAction::Start));
        assert_eq!(
            menu.action_at(menu.rules.center()),
            Some(MenuAction::NextRules)
        );
        assert_eq!(
            menu.action_at(menu.limit.center()),
            Some(MenuAction::NextLimit)
        );
        for (area, action) in menu.presets {
            assert_eq!(menu.action_at(area.center()), Some(action));
        }
        assert_eq!(menu.action_at(menu.value.center()), None);
        assert_eq!(menu.action_at(Point { x: 0.0, y: 0.0 }), None);
    }
}

#[test]
fn the_target_stays_between_one_and_eighteen() {
    let mut setup = Setup::default();
    assert_eq!(setup.target(), 10);
    for _ in 0..40 {
        setup.apply(MenuAction::Decrease);
    }
    assert_eq!(setup.target(), 1);
    for _ in 0..40 {
        setup.apply(MenuAction::Increase);
    }
    assert_eq!(setup.target(), PIECES_PER_PLAYER);
    setup.apply(MenuAction::Set(5));
    assert_eq!(setup.config().target(), 5);
    setup.apply(MenuAction::All);
    assert_eq!(setup.config().target(), PIECES_PER_PLAYER);
    setup.apply(MenuAction::Set(200));
    assert_eq!(setup.target(), PIECES_PER_PLAYER);
    setup.apply(MenuAction::Start);
    assert_eq!(setup.target(), PIECES_PER_PLAYER);
}

#[test]
fn the_rules_button_walks_through_every_rule_set() {
    let mut setup = Setup::default();
    let expected = [
        (RuleSet::FarGates, Gates::Far, true),
        (RuleSet::TurningGate, Gates::Turning { every: 1 }, false),
        (RuleSet::RandomGate, Gates::Random, false),
        (RuleSet::Classic, Gates::Any, false),
        (RuleSet::FarGates, Gates::Far, true),
    ];
    for (rules, gates, double_reply) in expected {
        assert_eq!(setup.rules(), rules);
        assert_eq!(setup.config().gates(), gates);
        assert_eq!(setup.config().double_reply(), double_reply);
        assert_eq!(setup.config().target(), 10);
        setup.apply(MenuAction::NextRules);
    }
}

#[test]
fn the_stall_limit_button_cycles() {
    let mut setup = Setup::default();
    for limit in [
        Some(DEFAULT_QUIET_LIMIT),
        Some(60),
        None,
        Some(DEFAULT_QUIET_LIMIT),
    ] {
        assert_eq!(setup.quiet_limit(), limit);
        assert_eq!(setup.config().quiet_limit(), limit);
        setup.apply(MenuAction::NextLimit);
    }
}
