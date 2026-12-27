// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "tests/integration/arena.rs"
// ============================================================================

use holll::app::arena::ArenaPhase;
use holll::app::state::AppState;
use holll::simulation::arena::cards::{
    DraftCard, DraftRound, DraftState, StatBonuses, StatCard, StatKind, BOOST_TIERS,
    DRAFT_SECONDS, FLIP_SECONDS, REVEAL_HOLD_SECONDS,
};
use holll::simulation::arena::duel::{ArenaDuel, DuelInput, DuelOutcome, SimEvent};
use holll::simulation::arena::spells::{
    SpellId, SpellSlot, ALL_SPELLS, PRIMARY_SPELLS, SECONDARY_SPELLS,
};
use holll::simulation::arena::tuning::{KILL_HEIGHT, RUN_SPEED, TICK};
use holll::simulation::arena::{
    Aabb, Arena, Block, BlockKind, MoveEvent, MoveInput, Runner, Vec3,
};
use holll::simulation::board::{Coord, Player};
use holll::simulation::rules::{coin_flip, Phase};
use holll::ui::arena::{ArenaHudLayout, DraftLayout, ResultLayout};
use holll::ui::geometry::Size;
use holll::ui::layout::Layout;
use holll::ui::menu::MenuLayout;

use crate::support::at;

fn flat_arena() -> Arena {
    Arena::from_blocks(
        vec![Block::slab(BlockKind::Grid, 0.0, 0.0, 0.0, 60.0, 60.0, 1.0)],
        [Vec3::new(0.0, 0.0, -10.0), Vec3::new(0.0, 0.0, 10.0)],
    )
}

fn step_many(
    runner: &mut Runner,
    arena: &Arena,
    input: MoveInput,
    ticks: usize,
) -> Vec<MoveEvent> {
    let mut all = Vec::new();
    for _ in 0..ticks {
        all.extend(runner.step(input, arena, TICK));
    }
    all
}

fn seed_for(first: Player) -> u64 {
    (0..).find(|&s| coin_flip(s) == first).expect("seed")
}

fn move_piece(app: &mut AppState, screen: Size, from: Coord, to: Coord) {
    let layout = Layout::new(screen);
    app.press(layout.cell_center(from), 0);
    app.press(layout.cell_center(to), 0);
}

fn bring_o_and_x_into_capture_range(app: &mut AppState, screen: Size) -> (Coord, Coord) {
    let start_seed = seed_for(Player::O);
    let menu = MenuLayout::new(screen);
    app.press(menu.start.center(), start_seed);
    // O moves (2,0) inward toward the middle; X responds on its double opening
    // turn moving (8,10) inward. Repeat until they meet off the outer ring.
    let o_path = [(2, 0), (2, 1), (2, 2), (2, 3), (2, 4), (2, 5)];
    let x_path = [(2, 10), (2, 9), (2, 8), (2, 7), (2, 6)];
    move_piece(app, screen, at(o_path[0].0, o_path[0].1), at(o_path[1].0, o_path[1].1));
    // X's opening double turn: two steps toward O.
    move_piece(app, screen, at(x_path[0].0, x_path[0].1), at(x_path[1].0, x_path[1].1));
    move_piece(app, screen, at(x_path[1].0, x_path[1].1), at(x_path[2].0, x_path[2].1));
    // O steps down.
    move_piece(app, screen, at(o_path[1].0, o_path[1].1), at(o_path[2].0, o_path[2].1));
    // X steps up.
    move_piece(app, screen, at(x_path[2].0, x_path[2].1), at(x_path[3].0, x_path[3].1));
    // O steps down.
    move_piece(app, screen, at(o_path[2].0, o_path[2].1), at(o_path[3].0, o_path[3].1));
    // X steps up.
    move_piece(app, screen, at(x_path[3].0, x_path[3].1), at(x_path[4].0, x_path[4].1));
    // O steps down.
    move_piece(app, screen, at(o_path[3].0, o_path[3].1), at(o_path[4].0, o_path[4].1));
    // X steps up to (2,5), adjacent to O at (2,4). Both are off the outer ring.
    move_piece(app, screen, at(x_path[4].0, x_path[4].1), at(2, 5));
    (at(2, 4), at(2, 5))
}

#[test]
fn generated_arena_is_mirrored_and_has_breakable_covers() {
    let arena = Arena::generate(42);
    assert!(arena.blocks.len() > 20);
    let cover_count = arena
        .blocks
        .iter()
        .filter(|b| b.kind == BlockKind::Cover && b.is_breakable())
        .count();
    assert!(cover_count >= 6);
    assert!(arena.is_clear(&Aabb::new(
        Vec3::new(-0.35, 0.0, -32.35),
        Vec3::new(0.35, 1.8, -31.65),
    )));
    for pair in arena.blocks[1..].chunks_exact(2) {
        let a = pair[0].bounds;
        let b = pair[1].bounds;
        assert!((a.min.x + b.max.x).abs() < 1e-4);
        assert!((a.min.z + b.max.z).abs() < 1e-4);
        assert!((a.min.y - b.min.y).abs() < 1e-4);
        assert_eq!(pair[0].kind, pair[1].kind);
    }
}

#[test]
fn aabb_overlap_slack_and_ray_intersection() {
    let a = Aabb::new(Vec3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 1.0));
    let touching = Aabb::new(Vec3::new(1.0, 0.0, 0.0), Vec3::new(2.0, 1.0, 1.0));
    let overlapping = Aabb::new(Vec3::new(0.5, 0.0, 0.0), Vec3::new(1.5, 1.0, 1.0));
    assert!(!a.overlaps(&touching));
    assert!(a.overlaps(&overlapping));
    let hit = a.ray_intersect(Vec3::new(-2.0, 0.5, 0.5), Vec3::new(1.0, 0.0, 0.0), 10.0);
    assert!(hit.is_some_and(|dist| (dist - 2.0).abs() < 1e-3));
    let miss = a.ray_intersect(Vec3::new(-2.0, 3.0, 0.5), Vec3::new(1.0, 0.0, 0.0), 10.0);
    assert!(miss.is_none());
}

#[test]
fn runner_runs_slides_and_long_jumps() {
    let arena = flat_arena();
    let mut runner = Runner::new(Vec3::new(0.0, 0.0, 0.0));
    let run = MoveInput {
        forward: 1.0,
        ..MoveInput::default()
    };
    step_many(&mut runner, &arena, run, 25);
    assert!(runner.grounded());
    assert!(runner.speed() >= RUN_SPEED - 0.1);

    let slide_events = step_many(
        &mut runner,
        &arena,
        MoveInput {
            forward: 1.0,
            slide: true,
            ..MoveInput::default()
        },
        3,
    );
    assert!(slide_events.contains(&MoveEvent::Slid));
    assert!(runner.sliding());

    let jump_events = runner.step(
        MoveInput {
            forward: 1.0,
            slide: true,
            jump: true,
            ..MoveInput::default()
        },
        &arena,
        TICK,
    );
    assert!(jump_events.contains(&MoveEvent::LongJumped));
    assert!(runner.velocity().y > 0.0);
}

#[test]
fn runner_vaults_low_ledge_and_falls_into_abyss() {
    let arena = Arena::from_blocks(
        vec![
            Block::slab(BlockKind::Grid, 0.0, 0.0, 0.0, 20.0, 20.0, 1.0),
            Block::slab(BlockKind::Ledge, 0.0, 1.0, 3.0, 6.0, 0.6, 1.0),
        ],
        [Vec3::ZERO, Vec3::ZERO],
    );
    let mut runner = Runner::new(Vec3::new(0.0, 0.0, 0.0));
    let events = step_many(
        &mut runner,
        &arena,
        MoveInput {
            forward: 1.0,
            ..MoveInput::default()
        },
        45,
    );
    assert!(events.contains(&MoveEvent::Vaulted));

    let fallen = Runner::new(Vec3::new(0.0, KILL_HEIGHT - 1.0, 0.0));
    assert!(fallen.fallen());
}

#[test]
fn breakable_cover_progresses_through_stages_and_shatters() {
    let mut arena = Arena::from_blocks(
        vec![Block::cover(0.0, 2.0, 0.0, 2.0, 0.8, 2.0, 60.0)],
        [Vec3::ZERO, Vec3::ZERO],
    );
    assert_eq!(arena.blocks[0].cover_stage(), 0);
    assert!(!arena.damage_cover(0, 25.0));
    assert_eq!(arena.blocks[0].cover_stage(), 1);
    assert!(!arena.damage_cover(0, 20.0));
    assert_eq!(arena.blocks[0].cover_stage(), 2);
    assert!(arena.damage_cover(0, 20.0));
    assert_eq!(arena.blocks[0].cover_stage(), 3);
    assert!(!arena.blocks[0].is_solid());
}

#[test]
fn all_sixteen_spells_are_defined_with_valid_specs() {
    assert_eq!(ALL_SPELLS.len(), 16);
    assert_eq!(PRIMARY_SPELLS.len(), 7);
    assert_eq!(SECONDARY_SPELLS.len(), 9);
    for spell in ALL_SPELLS {
        let spec = spell.spec();
        assert_eq!(spec.id, spell);
        assert!(!spec.name.is_empty());
        assert!(!spec.short.is_empty());
        assert!(spec.mana > 0.0);
        assert!(spec.cooldown > 0.0);
        assert_eq!(
            matches!(
                spell,
                SpellId::Fireball
                    | SpellId::ElectricZap
                    | SpellId::WindSlice
                    | SpellId::LightAxe
                    | SpellId::AntimatterBeam
                    | SpellId::GlassBall
                    | SpellId::TripleLight
            ),
            spec.slot == SpellSlot::Primary
        );
    }
}

#[test]
fn stat_boost_tiers_stack_and_derive_bonuses() {
    assert_eq!(BOOST_TIERS, [5, 10, 25, 50, 100]);
    let mut bonuses = StatBonuses::default();
    let base = bonuses.derive();
    for value in BOOST_TIERS {
        assert!(StatCard::is_valid_tier(value));
        bonuses.apply(StatCard::new(StatKind::Health, value));
    }
    bonuses.apply(StatCard::new(StatKind::Speed, 50));
    bonuses.apply(StatCard::new(StatKind::Damage, 100));
    bonuses.apply(StatCard::new(StatKind::Jump, 25));
    bonuses.apply(StatCard::new(StatKind::Mana, 10));
    let boosted = bonuses.derive();
    assert_eq!(bonuses.health, 190);
    assert!(boosted.max_health > base.max_health);
    assert!(boosted.speed_mult > base.speed_mult);
    assert!(boosted.damage_mult > base.damage_mult);
    assert!(boosted.jump_mult > base.jump_mult);
    assert!(boosted.max_mana > base.max_mana);
}

#[test]
fn three_round_hidden_draft_flips_and_advances_on_timeout() {
    let mut draft = DraftState::new(12345);
    assert_eq!(draft.round(), DraftRound::BaseSpell);
    assert!(draft.revealed().is_none());
    assert!(matches!(draft.choices()[0], DraftCard::Spell(_)));

    // Timeout auto-picks a hidden card and flips it open first.
    assert!(draft.tick(DRAFT_SECONDS + 0.1));
    assert!(draft.is_revealing());
    assert_eq!(draft.round(), DraftRound::BaseSpell);

    // Flip animation progresses smoothly, then hold finishes and advances.
    let _ = draft.tick(FLIP_SECONDS + 0.01);
    assert!((draft.flip_progress() - 1.0).abs() < 1e-4);
    assert!(draft.tick(REVEAL_HOLD_SECONDS + 0.1));
    assert_eq!(draft.round(), DraftRound::SecondarySpell);
    assert!(draft.revealed().is_none());
    assert!(matches!(draft.choices()[1], DraftCard::Spell(_)));

    // Tapping a card flips it; tapping again advances immediately.
    assert!(draft.pick(1));
    assert_eq!(draft.revealed(), Some(1));
    assert!(draft.is_revealing());
    assert!(draft.pick(1));
    assert_eq!(draft.round(), DraftRound::BoostCard);
    assert!(matches!(draft.choices()[2], DraftCard::Boost(_)));

    assert!(draft.pick(2));
    assert_eq!(draft.revealed(), Some(2));
    draft.advance();
    assert!(draft.is_done());
    assert!(draft.boost.is_some());
}

#[test]
fn arena_duel_casts_utility_and_offensive_spells() {
    let mut duel = ArenaDuel::new(7, SpellId::Fireball, SpellId::StoneWall, None);
    let base_blocks = duel.arena.blocks.len();
    let mut events = Vec::new();
    assert!(duel.try_cast(SpellId::StoneWall, &mut events));
    assert_eq!(duel.arena.blocks.len(), base_blocks + 1);

    duel.secondary = SpellId::GlassPlatform;
    duel.secondary_cd = 0.0;
    duel.mana = duel.max_mana;
    assert!(duel.try_cast(SpellId::GlassPlatform, &mut events));
    assert!(duel
        .arena
        .blocks
        .iter()
        .any(|b| b.kind == BlockKind::GlassPlatform));

    duel.secondary = SpellId::ForceShield;
    duel.secondary_cd = 0.0;
    duel.mana = duel.max_mana;
    assert!(duel.try_cast(SpellId::ForceShield, &mut events));
    assert!(duel.shield > 0.0);

    let cast_events = duel.step_tick(
        DuelInput {
            cast_primary: true,
            ..DuelInput::default()
        },
        TICK,
    );
    assert!(cast_events.contains(&SimEvent::SpellCast(SpellId::Fireball)));
    assert!(!duel.projectiles.is_empty());
}

#[test]
fn capture_attempt_triggers_three_pick_draft_then_duel_win_captures_piece() {
    let screen = Size {
        width: 1100.0,
        height: 720.0,
    };
    let mut app = AppState::new(screen);
    let (from, to) = bring_o_and_x_into_capture_range(&mut app, screen);

    // O attempts to capture X: arena must open on the 3-pick card draft first.
    move_piece(&mut app, screen, from, to);
    assert_eq!(app.arena().map(|a| a.phase), Some(ArenaPhase::Draft));
    // Capture has NOT been applied on the board yet.
    let board = app.session().expect("session").controller().game().board();
    assert_eq!(board.get(from), Some(Player::O));
    assert_eq!(board.get(to), Some(Player::X));

    // Pick all 3 hidden cards: first tap flips to reveal, second tap advances.
    let draft_layout = DraftLayout::new(screen);
    app.press(draft_layout.cards[0].center(), 0);
    assert!(app.arena().is_some_and(|a| a.draft.is_revealing()));
    assert_eq!(app.arena().map(|a| a.phase), Some(ArenaPhase::Draft));
    app.press(draft_layout.cards[0].center(), 0);
    assert_eq!(app.arena().map(|a| a.phase), Some(ArenaPhase::Draft));
    app.press(draft_layout.cards[1].center(), 0);
    assert!(app.arena().is_some_and(|a| a.draft.is_revealing()));
    app.press(draft_layout.cards[1].center(), 0);
    assert_eq!(app.arena().map(|a| a.phase), Some(ArenaPhase::Draft));
    app.press(draft_layout.cards[2].center(), 0);
    assert!(app.arena().is_some_and(|a| a.draft.is_revealing()));
    app.press(draft_layout.cards[2].center(), 0);
    assert_eq!(app.arena().map(|a| a.phase), Some(ArenaPhase::Playing));

    // Defeat the defending piece to win the duel.
    let hud = ArenaHudLayout::new(screen);
    assert!(hud.cancel_btn.width > 0.0);
    if let Some(arena) = app.arena_mut() {
        arena.duel.enemies[0].alive = false;
        arena.tick(DuelInput::default(), TICK);
    }
    assert_eq!(app.arena().map(|a| a.phase), Some(ArenaPhase::Result));
    assert_eq!(
        app.arena().map(|a| a.outcome()),
        Some(DuelOutcome::AttackerWon)
    );

    // Returning to the board applies the capture and puts defender X in Return.
    let result_layout = ResultLayout::new(screen);
    app.press(result_layout.continue_btn.center(), 0);
    assert!(app.arena().is_none());
    let game = app.session().expect("session").controller().game();
    assert_eq!(game.phase(), Phase::Return);
    assert_eq!(game.current(), Player::X);
    assert_eq!(game.board().get(to), Some(Player::O));
    assert_eq!(game.board().get(from), None);
}

#[test]
fn losing_capture_duel_returns_attacker_to_start_edge() {
    let screen = Size {
        width: 1100.0,
        height: 720.0,
    };
    let mut app = AppState::new(screen);
    let (from, to) = bring_o_and_x_into_capture_range(&mut app, screen);

    move_piece(&mut app, screen, from, to);
    let draft_layout = DraftLayout::new(screen);
    app.press(draft_layout.skip_btn.center(), 0);
    assert_eq!(app.arena().map(|a| a.phase), Some(ArenaPhase::Playing));

    if let Some(arena) = app.arena_mut() {
        arena.duel.outcome = DuelOutcome::DefenderWon;
        arena.phase = ArenaPhase::Result;
    }
    let result_layout = ResultLayout::new(screen);
    app.press(result_layout.continue_btn.center(), 0);
    assert!(app.arena().is_none());
    let game = app.session().expect("session").controller().game();
    assert_eq!(game.phase(), Phase::Move);
    assert_eq!(game.current(), Player::X);
    assert_eq!(game.board().get(from), None);
    assert_eq!(game.board().get(to), Some(Player::X));
}

#[test]
fn arena_layouts_fit_landscape_phone_viewports() {
    for screen in [
        Size {
            width: 800.0,
            height: 360.0,
        },
        Size {
            width: 1600.0,
            height: 720.0,
        },
        Size {
            width: 1100.0,
            height: 720.0,
        },
    ] {
        let draft = DraftLayout::new(screen);
        for card in draft.cards {
            assert!(card.x >= 0.0 && card.right() <= screen.width);
            assert!(card.y >= 0.0 && card.bottom() < draft.skip_btn.y);
        }
        assert!(draft.skip_btn.bottom() <= screen.height);

        let hud = ArenaHudLayout::new(screen);
        assert!(hud.move_pad.x >= 0.0 && hud.move_pad.bottom() <= screen.height);
        assert!(
            hud.primary_btn.right() <= screen.width && hud.primary_btn.bottom() <= screen.height
        );
        assert!(hud.pause_btn.y >= 0.0 && hud.cancel_btn.right() <= screen.width);
    }
}
