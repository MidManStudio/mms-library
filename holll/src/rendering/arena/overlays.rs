// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/holll/arena-view.md, section "src/rendering/arena/overlays.rs"
// ============================================================================

//! The card draft, pause and result screens.

use sola_raylib::prelude::*;

use crate::app::arena::ArenaState;
use crate::rendering::convert::{point, rect};
use crate::rendering::{text, theme, widgets};
use crate::simulation::arena::{DraftCard, DraftRound, DuelOutcome};
use crate::simulation::board::Player;
use crate::ui::arena::{DraftLayout, PauseLayout, ResultLayout};
use crate::ui::geometry::{Point, Rect, Size};

pub(super) fn draw_draft_overlay(d: &mut RaylibDrawHandle<'_>, screen: Size, state: &ArenaState) {
    d.draw_rectangle_rec(
        Rectangle::new(0.0, 0.0, screen.width, screen.height),
        theme::OVERLAY,
    );
    let layout = DraftLayout::new(screen);
    let round = state.draft.round();
    let round_title = if state.draft.is_revealing() {
        "REVEALED! TAP TO CONTINUE"
    } else {
        match round {
            DraftRound::BaseSpell => "PICK 1 OF 3: BASE SPELL (HIDDEN)",
            DraftRound::SecondarySpell => "PICK 2 OF 3: UTILITY MAGIC (HIDDEN)",
            DraftRound::BoostCard => "PICK 3 OF 3: STAT BOOST (HIDDEN)",
            DraftRound::Done => "READY",
        }
    };
    let round_accent = match round {
        DraftRound::BaseSpell => Color::new(255, 176, 72, 255),
        DraftRound::SecondarySpell => Color::new(92, 218, 255, 255),
        DraftRound::BoostCard => Color::new(96, 236, 146, 255),
        DraftRound::Done => theme::GATE_OPEN,
    };

    text::centered(
        d,
        round_title,
        Point {
            x: screen.width / 2.0,
            y: screen.height * 0.065,
        },
        text::fitted(
            d,
            round_title,
            scaled(screen.height, 24),
            screen.width * 0.90,
        ),
        if state.draft.is_revealing() {
            Color::new(255, 236, 124, 255)
        } else {
            theme::TEXT
        },
    );

    let matchup = format!(
        "Capture Duel: {} vs {}",
        side_label(state.target.attacker),
        side_label(state.target.defender)
    );
    text::centered(
        d,
        &matchup,
        Point {
            x: screen.width / 2.0,
            y: screen.height * 0.115,
        },
        scaled(screen.height, 14),
        theme::MUTED,
    );

    let timer_w = (screen.width * 0.48).min(460.0);
    let timer_y = screen.height * 0.145;
    if state.draft.is_revealing() {
        draw_bar(
            d,
            Rect::new(
                (screen.width - timer_w) / 2.0,
                timer_y,
                timer_w,
                scaled(screen.height, 12) as f32,
            ),
            state.draft.flip_progress(),
            round_accent,
            "Card flipped",
        );
    } else {
        let ratio = (state.draft.timer() / 10.0).clamp(0.0, 1.0);
        draw_bar(
            d,
            Rect::new(
                (screen.width - timer_w) / 2.0,
                timer_y,
                timer_w,
                scaled(screen.height, 12) as f32,
            ),
            ratio,
            theme::GATE_OPEN,
            &format!("Auto-pick in {:.1}s", state.draft.timer().max(0.0)),
        );
    }

    // Show picked-card progress strip so the player sees their 3-card loadout.
    let slot_1 = state
        .draft
        .picked_primary()
        .map_or("???", |s| s.spec().short);
    let slot_2 = state
        .draft
        .picked_secondary()
        .map_or("???", |s| s.spec().short);
    let slot_3 = state.draft.picked_boost().map_or("???".to_owned(), |b| {
        format!("+{} {}", b.value, b.stat.short())
    });
    let loadout = format!("1: {slot_1}    |    2: {slot_2}    |    3: {slot_3}");
    text::centered(
        d,
        &loadout,
        Point {
            x: screen.width / 2.0,
            y: screen.height * 0.22,
        },
        text::fitted(d, &loadout, scaled(screen.height, 15), screen.width * 0.88),
        round_accent,
    );

    let revealed = state.draft.revealed();
    let flip = state.draft.flip_progress();

    for (idx, card) in state.draft.choices().into_iter().enumerate() {
        let area = layout.cards[idx];
        let is_picked = revealed == Some(idx);
        let dimmed = revealed.is_some() && !is_picked;

        if is_picked {
            let scale_x = ((flip - 0.5).abs() * 2.0).max(0.05);
            let draw_w = area.width * scale_x;
            let draw_rect = Rect::new(area.center().x - draw_w / 2.0, area.y, draw_w, area.height);
            if flip < 0.5 {
                draw_card_back(d, draw_rect, round_accent, false, scale_x > 0.28);
            } else {
                draw_card_face(d, draw_rect, card, scale_x > 0.35);
            }
        } else {
            draw_card_back(d, area, round_accent, dimmed, true);
        }
    }

    let skip_label = if state.draft.is_revealing() {
        "Skip to Duel"
    } else {
        "Auto-pick all"
    };
    widgets::button(d, layout.skip_btn, skip_label, theme::BUTTON);
}

fn draw_card_back(
    d: &mut RaylibDrawHandle<'_>,
    area: Rect,
    accent: Color,
    dimmed: bool,
    show_text: bool,
) {
    let body = if dimmed {
        Color::new(22, 25, 42, 220)
    } else {
        Color::new(30, 36, 66, 250)
    };
    let border = if dimmed {
        Color::new(accent.r / 2, accent.g / 2, accent.b / 2, 170)
    } else {
        accent
    };
    d.draw_rectangle_rounded(rect(area), 0.12, 8, body);
    d.draw_rectangle_rounded_lines_ex(rect(area), 0.12, 8, 3.0, border);

    let inset = (area.width.min(area.height) * 0.11).clamp(6.0, 14.0);
    if area.width > inset * 2.5 {
        let inner = Rect::new(
            area.x + inset,
            area.y + inset,
            area.width - inset * 2.0,
            area.height - inset * 2.0,
        );
        d.draw_rectangle_rounded_lines_ex(
            rect(inner),
            0.1,
            6,
            1.5,
            Color::new(border.r, border.g, border.b, if dimmed { 70 } else { 145 }),
        );
    }

    if show_text {
        let center = area.center();
        let emblem_r = (area.width.min(area.height) * 0.2).clamp(14.0, 34.0);
        d.draw_circle_lines_v(
            point(Point {
                x: center.x,
                y: center.y - emblem_r * 0.2,
            }),
            emblem_r,
            Color::new(border.r, border.g, border.b, if dimmed { 80 } else { 185 }),
        );
        text::centered(
            d,
            "?",
            Point {
                x: center.x,
                y: center.y - emblem_r * 0.2,
            },
            text::fitted(d, "?", (emblem_r * 1.4) as i32, area.width * 0.7),
            if dimmed {
                Color::new(150, 158, 185, 160)
            } else {
                Color::WHITE
            },
        );
        let hint = if dimmed { "HIDDEN" } else { "TAP TO FLIP" };
        text::centered(
            d,
            hint,
            Point {
                x: center.x,
                y: area.y + area.height * 0.79,
            },
            text::fitted(d, hint, scaled(area.height * 1.8, 13), area.width * 0.8),
            if dimmed {
                Color::new(120, 128, 155, 140)
            } else {
                border
            },
        );
    }
}

fn draw_card_face(d: &mut RaylibDrawHandle<'_>, area: Rect, card: DraftCard, show_text: bool) {
    let (accent, title, subtitle) = match card {
        DraftCard::Spell(spell) => {
            let spec = spell.spec();
            (rgb(spec.color, 255), spec.name.to_owned(), spec.summary)
        }
        DraftCard::Boost(stat) => (
            rgb(stat.stat.color(), 255),
            format!("+{} {}", stat.value, stat.stat.label()),
            "Boosts your stats for this capture duel.",
        ),
    };
    d.draw_rectangle_rounded(rect(area), 0.12, 8, Color::new(38, 44, 72, 255));
    d.draw_rectangle_rounded_lines_ex(rect(area), 0.12, 8, 3.5, accent);
    if !show_text {
        return;
    }
    text::centered(
        d,
        &title,
        Point {
            x: area.center().x,
            y: area.y + area.height * 0.30,
        },
        text::fitted(d, &title, scaled(area.height * 1.8, 20), area.width * 0.86),
        accent,
    );
    let lines = text::wrapped(
        d,
        subtitle,
        scaled(area.height * 1.8, 13),
        area.width * 0.84,
    );
    for (li, line) in lines.iter().enumerate() {
        text::centered(
            d,
            line,
            Point {
                x: area.center().x,
                y: area.y + area.height * 0.54 + li as f32 * scaled(area.height * 1.8, 18) as f32,
            },
            scaled(area.height * 1.8, 13),
            theme::TEXT,
        );
    }
}

pub(super) fn draw_pause_overlay(d: &mut RaylibDrawHandle<'_>, screen: Size) {
    d.draw_rectangle_rec(
        Rectangle::new(0.0, 0.0, screen.width, screen.height),
        theme::OVERLAY,
    );
    let layout = PauseLayout::new(screen);
    text::centered(
        d,
        "DUEL PAUSED",
        Point {
            x: screen.width / 2.0,
            y: layout.resume_btn.y - scaled(screen.height, 34) as f32,
        },
        scaled(screen.height, 26),
        theme::TEXT,
    );
    widgets::button(d, layout.resume_btn, "Resume Duel", theme::BUTTON_ACTIVE);
    widgets::button(d, layout.cancel_btn, "Cancel Capture", theme::BUTTON_WARN);
}

pub(super) fn draw_result_overlay(d: &mut RaylibDrawHandle<'_>, screen: Size, state: &ArenaState) {
    d.draw_rectangle_rec(
        Rectangle::new(0.0, 0.0, screen.width, screen.height),
        theme::OVERLAY,
    );
    let layout = ResultLayout::new(screen);
    let (title, detail, accent) = match state.outcome() {
        DuelOutcome::AttackerWon => (
            "CAPTURE WON!",
            format!(
                "{} takes the piece. {} will return it to its edge.",
                side_label(state.target.attacker),
                side_label(state.target.defender)
            ),
            theme::HOLE,
        ),
        DuelOutcome::DefenderWon => (
            "DEFENDER HELD!",
            format!(
                "{} held the cell. {} goes back to its start edge.",
                side_label(state.target.defender),
                side_label(state.target.attacker)
            ),
            theme::GATE_OPEN,
        ),
        DuelOutcome::Ongoing => ("DUEL COMPLETE", String::new(), theme::TEXT),
    };
    text::centered(
        d,
        title,
        Point {
            x: screen.width / 2.0,
            y: screen.height * 0.36,
        },
        scaled(screen.height, 32),
        accent,
    );
    text::centered(
        d,
        &detail,
        Point {
            x: screen.width / 2.0,
            y: screen.height * 0.46,
        },
        text::fitted(d, &detail, scaled(screen.height, 17), screen.width * 0.88),
        theme::TEXT,
    );
    widgets::button(
        d,
        layout.continue_btn,
        "Return to Board",
        theme::BUTTON_ACTIVE,
    );
}

pub(super) fn draw_bar(
    d: &mut RaylibDrawHandle<'_>,
    area: Rect,
    ratio: f32,
    fill: Color,
    label: &str,
) {
    let clamped = ratio.clamp(0.0, 1.0);
    d.draw_rectangle_rec(rect(area), Color::new(14, 16, 28, 220));
    d.draw_rectangle_rec(
        Rectangle::new(area.x, area.y, area.width * clamped, area.height),
        fill,
    );
    text::centered(
        d,
        label,
        area.center(),
        (area.height * 0.9) as i32,
        Color::WHITE,
    );
}

/// A font size that keeps its share of a taller screen.
fn scaled(height: f32, base: i32) -> i32 {
    ((height / 540.0).max(1.0) * base as f32) as i32
}

fn side_label(player: Player) -> &'static str {
    match player {
        Player::O => "O",
        Player::X => "X",
    }
}

pub(super) fn rgb(color: [u8; 3], alpha: u8) -> Color {
    Color::new(color[0], color[1], color[2], alpha)
}
