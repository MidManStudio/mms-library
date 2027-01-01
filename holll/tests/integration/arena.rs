// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "tests/integration/arena.rs"
// ============================================================================

use holll::app::arena::ArenaPhase;
use holll::app::state::AppState;
use holll::simulation::arena::{
    Aabb, Arena, ArenaDuel, Block, BlockKind, DraftCard, DraftRound, DraftState, DuelInput,
    DuelOutcome, IcePatch, MoveEvent, MoveInput, Runner, SimEvent, SpellId, SpellSlot, StatBonuses,
    StatCard, StatKind, Surface, WaterOrb, ALL_SPELLS, BOOST_TIERS, DRAFT_SECONDS, FLIP_SECONDS,
    KILL_HEIGHT, MAX_PITCH, PRIMARY_SPELLS, REVEAL_HOLD_SECONDS, RUN_SPEED, SECONDARY_SPELLS, TICK,
};
use holll::simulation::board::{Coord, Player};
use holll::simulation::rules::{coin_flip, Phase};
use holll::ui::arena::{ArenaHudLayout, DraftLayout, HudButton, ResultLayout};
use holll::ui::geometry::Size;
use holll::ui::layout::Layout;
use holll::ui::menu::MenuLayout;
use mid_math::f32::Vec3;

use crate::support::at;

/// A floor 60 by 60 with anything extra on it.
fn floor_with(extra: Vec<Block>) -> Arena {
    let mut blocks = vec![Block::slab(BlockKind::Grid, 0.0, 0.0, 0.0, 60.0, 60.0, 1.0)];
    blocks.extend(extra);
    Arena::from_blocks(
        blocks,
        [Vec3::new(0.0, 0.0, -10.0), Vec3::new(0.0, 0.0, 10.0)],
    )
}

fn flat_arena() -> Arena {
    floor_with(Vec::new())
}

fn step_many(runner: &mut Runner, arena: &Arena, input: MoveInput, ticks: usize) -> Vec<MoveEvent> {
    let mut all = Vec::new();
    for _ in 0..ticks {
        all.extend(runner.step(input, arena, TICK));
    }
    all
}

fn forward() -> MoveInput {
    MoveInput {
        forward: 1.0,
        ..MoveInput::default()
    }
}

fn press_jump() -> MoveInput {
    MoveInput {
        jump: true,
        ..MoveInput::default()
    }
}

/// A runner settled on the floor at `at`.
fn standing(arena: &Arena, at: Vec3) -> Runner {
    let mut runner = Runner::new(at);
    step_many(&mut runner, arena, MoveInput::default(), 5);
    runner
}

fn low_wall() -> Block {
    Block::slab(BlockKind::Ledge, 0.0, 1.0, 3.0, 6.0, 0.6, 1.0)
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
    move_piece(
        app,
        screen,
        at(o_path[0].0, o_path[0].1),
        at(o_path[1].0, o_path[1].1),
    );
    // X's opening double turn: two steps toward O.
    move_piece(
        app,
        screen,
        at(x_path[0].0, x_path[0].1),
        at(x_path[1].0, x_path[1].1),
    );
    move_piece(
        app,
        screen,
        at(x_path[1].0, x_path[1].1),
        at(x_path[2].0, x_path[2].1),
    );
    // O steps down.
    move_piece(
        app,
        screen,
        at(o_path[1].0, o_path[1].1),
        at(o_path[2].0, o_path[2].1),
    );
    // X steps up.
    move_piece(
        app,
        screen,
        at(x_path[2].0, x_path[2].1),
        at(x_path[3].0, x_path[3].1),
    );
    // O steps down.
    move_piece(
        app,
        screen,
        at(o_path[2].0, o_path[2].1),
        at(o_path[3].0, o_path[3].1),
    );
    // X steps up.
    move_piece(
        app,
        screen,
        at(x_path[3].0, x_path[3].1),
        at(x_path[4].0, x_path[4].1),
    );
    // O steps down.
    move_piece(
        app,
        screen,
        at(o_path[3].0, o_path[3].1),
        at(o_path[4].0, o_path[4].1),
    );
    // X steps up to (2,5), adjacent to O at (2,4). Both are off the outer ring.
    move_piece(app, screen, at(x_path[4].0, x_path[4].1), at(2, 5));
    (at(2, 4), at(2, 5))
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
fn generated_arena_is_mirrored_and_has_breakable_covers() {
    let arena = Arena::generate(42);
    assert!(arena.blocks.len() > 40);
    let cover_count = arena
        .blocks
        .iter()
        .filter(|b| b.kind == BlockKind::Cover && b.is_breakable())
        .count();
    assert!(cover_count >= 6);
    for spawn in arena.spawns {
        assert!(arena.is_clear(&Aabb::new(
            spawn + Vec3::new(-0.35, 0.01, -0.35),
            spawn + Vec3::new(0.35, 1.8, 0.35),
        )));
    }
    for pair in arena.blocks.chunks_exact(2) {
        let a = pair[0].bounds;
        let b = pair[1].bounds;
        assert!((a.min.x + b.max.x).abs() < 1e-4);
        assert!((a.min.z + b.max.z).abs() < 1e-4);
        assert!((a.min.y - b.min.y).abs() < 1e-4);
        assert_eq!(pair[0].kind, pair[1].kind);
    }
}

#[test]
fn runner_runs_slides_and_long_jumps() {
    let arena = flat_arena();
    let mut runner = Runner::new(Vec3::ZERO);
    step_many(&mut runner, &arena, forward(), 25);
    assert!(runner.grounded());
    assert!(runner.speed() >= RUN_SPEED - 0.1);

    let slide = MoveInput {
        slide: true,
        ..forward()
    };
    let slide_events = step_many(&mut runner, &arena, slide, 3);
    assert!(slide_events.contains(&MoveEvent::Slid));
    assert!(runner.sliding());

    let jump = MoveInput {
        jump: true,
        ..slide
    };
    assert!(runner
        .step(jump, &arena, TICK)
        .contains(&MoveEvent::LongJumped));
    assert!(runner.velocity().y > 0.0);
}

#[test]
fn jumping_at_a_short_wall_vaults_it_instead_of_bouncing() {
    let arena = floor_with(vec![low_wall()]);
    // Standing still, touching the wall and looking at it.
    let mut runner = standing(&arena, Vec3::new(0.0, 0.0, 2.35));
    let events = runner.step(press_jump(), &arena, TICK);
    assert!(events.contains(&MoveEvent::Vaulted), "{events:?}");
    step_many(&mut runner, &arena, MoveInput::default(), 60);
    assert!(
        runner.position().z > 3.3,
        "went over, z {}",
        runner.position().z
    );
    assert!(runner.grounded());
}

#[test]
fn repeated_jump_presses_at_a_short_wall_never_bounce_back() {
    let arena = floor_with(vec![low_wall()]);
    let mut runner = Runner::new(Vec3::ZERO);
    let push = MoveInput {
        jump: true,
        ..forward()
    };
    let events = step_many(&mut runner, &arena, push, 90);
    assert!(!events.contains(&MoveEvent::WallJumped), "{events:?}");
    assert!(runner.position().z > 3.3);
}

#[test]
fn a_thin_wall_over_the_void_is_climbed_not_vaulted() {
    let edge = Block::slab(BlockKind::Ledge, 0.0, 1.0, 29.6, 6.0, 0.6, 1.0);
    let arena = floor_with(vec![edge]);
    let mut runner = standing(&arena, Vec3::new(0.0, 0.0, 28.9));
    assert!(runner
        .step(press_jump(), &arena, TICK)
        .contains(&MoveEvent::Mantled));
    step_many(&mut runner, &arena, MoveInput::default(), 40);
    assert!(runner.grounded() && !runner.fallen());
    assert!((runner.position().y - 1.0).abs() < 0.05);
}

#[test]
fn tall_walls_still_give_a_wall_jump() {
    let tall = Block::slab(BlockKind::Wall, 0.0, 6.0, 3.0, 6.0, 0.6, 6.0);
    let arena = floor_with(vec![tall]);
    let mut runner = standing(&arena, Vec3::new(0.0, 0.0, 2.35));
    assert!(runner
        .step(press_jump(), &arena, TICK)
        .contains(&MoveEvent::Jumped));
    step_many(&mut runner, &arena, forward(), 6);
    let bounce = MoveInput {
        jump: true,
        ..forward()
    };
    assert!(runner
        .step(bounce, &arena, TICK)
        .contains(&MoveEvent::WallJumped));
    assert!(runner.velocity().z < 0.0);
}

#[test]
fn dash_bursts_once_per_cooldown_and_once_in_the_air() {
    let arena = flat_arena();
    let mut runner = standing(&arena, Vec3::ZERO);
    let dash = MoveInput {
        dash: true,
        ..forward()
    };
    assert!(runner.step(dash, &arena, TICK).contains(&MoveEvent::Dashed));
    step_many(&mut runner, &arena, forward(), 9);
    assert!(runner.position().z > 3.5);
    assert!(!runner.step(dash, &arena, TICK).contains(&MoveEvent::Dashed));

    step_many(&mut runner, &arena, MoveInput::default(), 90);
    runner.step(press_jump(), &arena, TICK);
    assert!(runner.step(dash, &arena, TICK).contains(&MoveEvent::Dashed));
    // Once the air dash ends, throw the runner high and wait out the cooldown.
    step_many(&mut runner, &arena, MoveInput::default(), 12);
    runner.add_impulse(Vec3::new(0.0, 30.0, 0.0));
    step_many(&mut runner, &arena, MoveInput::default(), 70);
    assert!(!runner.grounded());
    assert!(!runner.step(dash, &arena, TICK).contains(&MoveEvent::Dashed));
}

#[test]
fn sliding_on_ice_goes_faster_and_longer() {
    let slide_distance = |arena: &Arena| {
        let mut runner = Runner::new(Vec3::new(0.0, 0.0, -28.0));
        step_many(&mut runner, arena, forward(), 25);
        let start = runner.position().z;
        let slide = MoveInput {
            slide: true,
            ..forward()
        };
        step_many(&mut runner, arena, slide, 100);
        (runner.position().z - start, runner.sliding())
    };
    let mut icy = flat_arena();
    icy.patches.push(IcePatch {
        center: Vec3::ZERO,
        radius: 100.0,
        ttl: 100.0,
    });
    assert_eq!(icy.surface_at(Vec3::ZERO), Surface::Ice);
    let (stone, stone_still) = slide_distance(&flat_arena());
    let (ice, ice_still) = slide_distance(&icy);
    assert!(ice > stone + 6.0, "ice {ice} stone {stone}");
    assert!(ice_still && !stone_still);
}

#[test]
fn water_floats_a_runner_up() {
    let mut arena = flat_arena();
    arena.orbs.push(WaterOrb {
        center: Vec3::new(0.0, 1.5, 0.0),
        radius: 2.9,
        ttl: 10.0,
    });
    let mut runner = Runner::new(Vec3::ZERO);
    let events = step_many(&mut runner, &arena, MoveInput::default(), 30);
    assert!(events.contains(&MoveEvent::Splashed));
    assert!(runner.position().y > 1.0, "y {}", runner.position().y);
}

#[test]
fn a_pull_drags_the_runner_to_its_target() {
    let arena = flat_arena();
    let mut runner = standing(&arena, Vec3::ZERO);
    runner.start_pull(Vec3::new(0.0, 6.0, 12.0));
    step_many(&mut runner, &arena, MoveInput::default(), 30);
    assert!(runner.position().z > 6.0 && runner.position().y > 2.5);
}

#[test]
fn the_ice_ring_holds_you_up_but_its_middle_does_not() {
    let arena = Arena::generate(3);
    let mut on_ring = Runner::new(Vec3::new(9.0, 3.0, 0.0));
    step_many(&mut on_ring, &arena, MoveInput::default(), 60);
    assert!(on_ring.grounded());
    assert!((on_ring.position().y - 0.8).abs() < 1e-3);
    assert_eq!(on_ring.surface(), Surface::Ice);
    let mut through = Runner::new(Vec3::new(0.0, 3.0, 0.0));
    step_many(&mut through, &arena, MoveInput::default(), 120);
    assert!(through.position().y < -10.0);
    assert!(!Runner::new(Vec3::new(0.0, KILL_HEIGHT + 1.0, 0.0)).fallen());
}

fn second(duel: &mut ArenaDuel) -> Vec<SimEvent> {
    duel.step_tick(
        DuelInput {
            cast_secondary: true,
            ..DuelInput::default()
        },
        TICK,
    )
}

fn idle(duel: &mut ArenaDuel, ticks: usize) {
    for _ in 0..ticks {
        duel.step_tick(DuelInput::default(), TICK);
    }
}

#[test]
fn magma_hands_turn_the_second_button_into_alternating_punches() {
    let mut duel = ArenaDuel::new(5, SpellId::Fireball, SpellId::MagmaHands, None);
    assert!(second(&mut duel).contains(&SimEvent::SpellCast(SpellId::MagmaHands)));
    assert!(duel.magma_timer > 0.0);
    idle(&mut duel, 30);
    let first = second(&mut duel);
    assert!(
        first.contains(&SimEvent::Punch { left: false }),
        "{first:?}"
    );
    idle(&mut duel, 30);
    assert!(second(&mut duel).contains(&SimEvent::Punch { left: true }));
}

#[test]
fn water_ball_is_one_still_orb() {
    let mut duel = ArenaDuel::new(5, SpellId::Fireball, SpellId::BigWaterBall, None);
    second(&mut duel);
    assert_eq!(duel.arena.orbs.len(), 1);
    assert!(duel.projectiles.is_empty());
    let center = duel.arena.orbs[0].center;
    idle(&mut duel, 60);
    assert_eq!(duel.arena.orbs[0].center, center);
}

#[test]
fn ring_of_ice_leaves_ice_underfoot() {
    let mut duel = ArenaDuel::new(5, SpellId::Fireball, SpellId::RingOfIce, None);
    idle(&mut duel, 5);
    second(&mut duel);
    assert_eq!(duel.arena.patches.len(), 1);
    assert_eq!(duel.arena.surface_at(duel.runner.position()), Surface::Ice);
}

#[test]
fn force_pull_works_in_the_air_and_costs_nothing_on_a_miss() {
    let mut duel = ArenaDuel::new(5, SpellId::Fireball, SpellId::ForcePull, None);
    duel.enemies.clear();
    idle(&mut duel, 5);
    duel.pitch = MAX_PITCH;
    let mana = duel.mana;
    assert!(second(&mut duel).contains(&SimEvent::PullMissed));
    assert!((duel.mana - mana).abs() < 1.0);

    duel.pitch = -0.04;
    duel.step_tick(
        DuelInput {
            jump: true,
            ..DuelInput::default()
        },
        TICK,
    );
    idle(&mut duel, 20);
    assert!(!duel.runner.grounded());
    assert!(second(&mut duel).contains(&SimEvent::SpellCast(SpellId::ForcePull)));
    assert!(duel.runner.pulling().is_some());
    let before = duel.runner.position().z;
    idle(&mut duel, 30);
    assert!(duel.runner.position().z > before + 6.0);
}

#[test]
fn a_press_on_a_short_frame_is_not_lost() {
    let mut duel = ArenaDuel::new(5, SpellId::Fireball, SpellId::RingOfIce, None);
    idle(&mut duel, 10);
    let press = DuelInput {
        jump: true,
        ..DuelInput::default()
    };
    assert!(duel.step_frame(press, TICK * 0.4).is_empty());
    let events = duel.step_frame(DuelInput::default(), TICK * 0.7);
    assert!(
        events.contains(&SimEvent::Move(MoveEvent::Jumped)),
        "{events:?}"
    );
}

#[test]
fn arena_layouts_fit_landscape_phone_viewports() {
    for (width, height) in [
        (800.0, 360.0),
        (1600.0, 720.0),
        (2408.0, 1080.0),
        (1100.0, 720.0),
    ] {
        let screen = Size { width, height };
        let draft = DraftLayout::new(screen);
        for card in draft.cards {
            assert!(card.x >= 0.0 && card.right() <= screen.width);
            assert!(card.y >= 0.0 && card.bottom() < draft.skip_btn.y);
        }
        assert!(draft.skip_btn.bottom() <= screen.height);

        let hud = ArenaHudLayout::new(screen);
        let clear = hud.margin * 0.8;
        let mut circles: Vec<_> = HudButton::ALL.iter().map(|b| hud.button(*b)).collect();
        circles.push(hud.stick);
        for (i, a) in circles.iter().enumerate() {
            assert!(a.center.x - a.radius >= clear, "{width}x{height} left {i}");
            assert!(
                a.center.x + a.radius <= width - clear,
                "{width}x{height} right {i}"
            );
            assert!(
                a.center.y + a.radius <= height - clear,
                "{width}x{height} bottom {i}"
            );
            assert!(
                a.center.y - a.radius >= hud.pause_btn.bottom(),
                "{width}x{height} top {i}"
            );
            for b in &circles[i + 1..] {
                let apart = (a.center.x - b.center.x).hypot(a.center.y - b.center.y);
                assert!(
                    apart >= a.radius + b.radius,
                    "{width}x{height} overlap at {i}"
                );
            }
        }
        // Big enough for a thumb on the smallest screen.
        assert!(hud.button(HudButton::Jump).radius >= height * 0.1);
        assert!(hud.pause_btn.x >= 0.0 && hud.cancel_btn.right() <= screen.width);
    }
}
