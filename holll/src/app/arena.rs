// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena.md, section "src/app/arena.rs"
// ============================================================================

//! State machine for a board-triggered capture duel: hidden 3-pick card
//! draft with flip reveal, 3D arena play, pause, and result handoff back to
//! the board.

use crate::anim::{Cue, Hands, HandsInput, LedgeGrip, ViewPose, ViewRig, WallTouch};
use crate::simulation::arena::{
    ArenaDuel, DraftState, DuelInput, DuelOutcome, MoveEvent, SimEvent, SpellId,
};
use crate::simulation::board::{Coord, Player};
use crate::ui::arena::{ArenaHudLayout, DraftLayout, PauseLayout, ResultLayout};
use crate::ui::geometry::{Point, Size};

/// The board capture that triggered the duel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaptureTarget {
    pub from: Coord,
    pub to: Coord,
    pub attacker: Player,
    pub defender: Player,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArenaPhase {
    Draft,
    Playing,
    Paused,
    Result,
}

/// What the app should do after handling an arena UI press.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArenaAction {
    Stay,
    Cancel,
    Finish {
        target: CaptureTarget,
        outcome: DuelOutcome,
    },
}

#[derive(Clone, Debug)]
pub struct ArenaState {
    pub target: CaptureTarget,
    pub phase: ArenaPhase,
    pub draft: DraftState,
    pub duel: ArenaDuel,
    pub hands: Hands,
    pub view: ViewPose,
    view_rig: ViewRig,
    /// Seconds the duel screen has run, for shader motion.
    pub clock: f32,
}

impl ArenaState {
    pub fn for_capture(seed: u64, target: CaptureTarget) -> ArenaState {
        let draft = DraftState::new(seed);
        let duel = ArenaDuel::for_capture(
            seed,
            target.attacker,
            target.defender,
            SpellId::Fireball,
            SpellId::RingOfIce,
            None,
        );
        let spawn_eye = duel.eye_position();
        ArenaState {
            target,
            phase: ArenaPhase::Draft,
            draft,
            duel,
            hands: Hands::new(),
            view: ViewPose {
                eye: spawn_eye,
                ..ViewPose::default()
            },
            view_rig: ViewRig::default(),
            clock: 0.0,
        }
    }

    pub fn is_playing(&self) -> bool {
        self.phase == ArenaPhase::Playing
    }

    pub fn outcome(&self) -> DuelOutcome {
        self.duel.outcome
    }

    pub fn tick(&mut self, input: DuelInput, dt: f32) {
        match self.phase {
            ArenaPhase::Draft => {
                let _ = self.draft.tick(dt);
                if self.draft.is_done() {
                    self.start_duel_from_draft();
                }
            }
            ArenaPhase::Playing => {
                let events = self.duel.step_frame(input, dt);
                self.animate(&events, dt);
                if self.duel.outcome != DuelOutcome::Ongoing {
                    self.phase = ArenaPhase::Result;
                }
            }
            ArenaPhase::Paused | ArenaPhase::Result => {}
        }
    }

    /// Feeds what happened into the hands and camera.
    fn animate(&mut self, events: &[SimEvent], dt: f32) {
        self.clock += dt;
        for event in events {
            let cue = match *event {
                SimEvent::SpellCast(spell) => Cue::for_spell(spell),
                SimEvent::Punch { left } => Some(Cue::Punch { left }),
                SimEvent::PullStarted => Some(Cue::Pull),
                SimEvent::Move(
                    MoveEvent::Jumped | MoveEvent::LongJumped | MoveEvent::WallJumped,
                ) => Some(Cue::Jumped),
                SimEvent::Move(MoveEvent::Landed) => Some(Cue::Landed),
                SimEvent::Move(MoveEvent::Dashed) => Some(Cue::Dashed),
                _ => None,
            };
            if let Some(cue) = cue {
                self.hands.cue(cue);
            }
        }
        self.view = self.view_rig.update(&self.duel, dt);
        self.hands.update(&hands_input(&self.duel, self.view, dt));
    }

    pub fn toggle_pause(&mut self) {
        self.phase = match self.phase {
            ArenaPhase::Playing => ArenaPhase::Paused,
            ArenaPhase::Paused => ArenaPhase::Playing,
            other => other,
        };
    }

    /// Completes any remaining draft rounds immediately and enters the duel.
    pub fn auto_pick_remaining(&mut self) {
        self.draft.finish_immediately();
        self.start_duel_from_draft();
    }

    /// Handles a tap/click on arena overlays or top-bar buttons.
    pub fn press_ui(&mut self, screen: Size, at: Point) -> ArenaAction {
        match self.phase {
            ArenaPhase::Draft => {
                let layout = DraftLayout::new(screen);
                if layout.skip_btn.contains(at) {
                    self.auto_pick_remaining();
                } else if self.draft.is_revealing() {
                    self.draft.advance();
                    if self.draft.is_done() {
                        self.start_duel_from_draft();
                    }
                } else if let Some(idx) = layout.card_at(at) {
                    self.draft.pick(idx);
                    if self.draft.is_done() {
                        self.start_duel_from_draft();
                    }
                }
                ArenaAction::Stay
            }
            ArenaPhase::Playing => {
                let layout = ArenaHudLayout::new(screen);
                if layout.cancel_btn.contains(at) {
                    return ArenaAction::Cancel;
                }
                if layout.pause_btn.contains(at) {
                    self.phase = ArenaPhase::Paused;
                }
                ArenaAction::Stay
            }
            ArenaPhase::Paused => {
                let layout = PauseLayout::new(screen);
                if layout.resume_btn.contains(at) {
                    self.phase = ArenaPhase::Playing;
                    ArenaAction::Stay
                } else if layout.cancel_btn.contains(at) {
                    ArenaAction::Cancel
                } else {
                    ArenaAction::Stay
                }
            }
            ArenaPhase::Result => {
                let layout = ResultLayout::new(screen);
                if layout.continue_btn.contains(at) {
                    ArenaAction::Finish {
                        target: self.target,
                        outcome: self.duel.outcome,
                    }
                } else {
                    ArenaAction::Stay
                }
            }
        }
    }

    fn start_duel_from_draft(&mut self) {
        self.duel.set_spell(self.draft.primary);
        self.duel.set_spell(self.draft.secondary);
        if let Some(card) = self.draft.boost {
            self.duel.clear_boosts();
            self.duel.apply_boost(card);
        }
        self.phase = ArenaPhase::Playing;
        // Settle the camera and hands before the first drawn frame.
        self.animate(&[], 1.0 / 60.0);
    }
}

fn hands_input(duel: &ArenaDuel, view: ViewPose, dt: f32) -> HandsInput {
    let runner = &duel.runner;
    HandsInput {
        dt,
        eye: view.eye,
        yaw: view.yaw,
        pitch: view.pitch,
        roll: view.roll,
        velocity: runner.velocity(),
        grounded: runner.grounded(),
        sliding: runner.sliding(),
        swimming: runner.in_water(),
        grip: runner.vault().map(|vault| LedgeGrip {
            point: vault.ledge.point,
            normal: vault.ledge.normal,
            progress: vault.progress(),
        }),
        wall: runner
            .is_wall_sliding()
            .then(|| runner.wall_point().zip(runner.wall()))
            .flatten()
            .map(|(point, normal)| WallTouch { point, normal }),
        pull: duel.force_pull.map(|pull| pull.target_point),
        guard: duel.magma_timer > 0.0 || duel.shield_timer > 0.0,
    }
}
