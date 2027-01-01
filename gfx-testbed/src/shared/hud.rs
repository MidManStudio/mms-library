// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/shared/hud.rs"
// ============================================================================
//! Buttons and on-screen numbers. The phone is the only profiler available, so
//! everything worth measuring is printed here.

use sola_raylib::prelude::*;

use crate::shared::gpu::Drawn;
use crate::shared::input::{jump_button, run_button, Touches, STICK_RADIUS};
use crate::shared::settings::{button_rect, Settings, ViewMode};

const FRAMES: usize = 90;
const TEXT: i32 = 22;

/// Frame times of the last `FRAMES` frames, in milliseconds.
pub struct FrameStats {
    times: [f32; FRAMES],
    count: usize,
    /// Time spent on the CPU before handing the frame to the driver.
    pub cpu_ms: f32,
}

impl Default for FrameStats {
    fn default() -> Self {
        Self {
            times: [0.0; FRAMES],
            count: 0,
            cpu_ms: 0.0,
        }
    }
}

impl FrameStats {
    pub fn push(&mut self, ms: f32) {
        self.times[self.count % FRAMES] = ms;
        self.count += 1;
    }

    fn kept(&self) -> &[f32] {
        &self.times[..self.count.min(FRAMES)]
    }

    pub fn average(&self) -> f32 {
        self.kept().iter().sum::<f32>() / self.kept().len().max(1) as f32
    }

    pub fn worst(&self) -> f32 {
        self.kept().iter().copied().fold(0.0, f32::max)
    }
}

pub struct Info<'a> {
    pub drawn: Drawn,
    pub build_ms: f32,
    pub bake_ms: f32,
    pub size: (i32, i32),
    pub gpu: &'a str,
}

/// The joystick, jump and run controls.
fn thumbs(d: &mut RaylibDrawHandle<'_>, touches: &Touches, size: (i32, i32)) {
    let flat = (size.0 as f32, size.1 as f32);
    let ring = Color::new(255, 255, 255, 110);
    let fill = Color::new(10, 14, 22, 110);
    let (origin, thumb) = touches
        .stick()
        .unwrap_or(((190.0, flat.1 - 170.0), (190.0, flat.1 - 170.0)));
    d.draw_circle(origin.0 as i32, origin.1 as i32, STICK_RADIUS, fill);
    d.draw_circle_lines(origin.0 as i32, origin.1 as i32, STICK_RADIUS, ring);
    let (dx, dy) = (thumb.0 - origin.0, thumb.1 - origin.1);
    let reach = (STICK_RADIUS / dx.hypot(dy).max(1.0)).min(1.0);
    d.draw_circle(
        (origin.0 + dx * reach) as i32,
        (origin.1 + dy * reach) as i32,
        36.0,
        ring,
    );
    for (button, label, held) in [
        (jump_button(flat), "JUMP", false),
        (run_button(flat), "RUN", touches.running()),
    ] {
        let (x, y, r) = button;
        d.draw_circle(x as i32, y as i32, r, if held { ring } else { fill });
        d.draw_circle_lines(x as i32, y as i32, r, ring);
        d.draw_text(label, x as i32 - 30, y as i32 - 11, TEXT, Color::WHITE);
    }
}

pub fn draw(
    d: &mut RaylibDrawHandle<'_>,
    settings: &Settings,
    frames: &FrameStats,
    info: &Info<'_>,
    touches: &Touches,
) {
    let panel = Color::new(10, 14, 22, 150);
    for button in 0..settings.button_count() {
        let (x, y, w, h) = button_rect(button);
        d.draw_rectangle(x, y, w, h, panel);
        d.draw_text(&settings.label(button), x + 12, y + 27, TEXT, Color::WHITE);
    }
    let average = frames.average();
    let lines = [
        format!(
            "FPS {:.0}   frame {:.1} ms (worst {:.1})   cpu {:.1} ms",
            1000.0 / average.max(0.001),
            average,
            frames.worst(),
            frames.cpu_ms
        ),
        format!(
            "triangles {}k   draws {}   grass chunks {}   build {:.1} ms",
            info.drawn.triangles / 1000,
            info.drawn.calls,
            info.drawn.grass_chunks,
            info.build_ms
        ),
        format!(
            "{}x{}   bake {:.0} ms   {}",
            info.size.0, info.size.1, info.bake_ms, info.gpu
        ),
    ];
    let top = 100;
    let step = TEXT + 4;
    d.draw_rectangle(12, top, 700, lines.len() as i32 * step + 10, panel);
    for (i, line) in lines.iter().enumerate() {
        d.draw_text(line, 20, top + 7 + i as i32 * step, TEXT - 2, Color::WHITE);
    }
    if settings.view != ViewMode::Circuit {
        thumbs(d, touches, info.size);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_stats_keep_a_window() {
        let mut stats = FrameStats::default();
        assert_eq!(stats.average(), 0.0);
        stats.push(100.0);
        for _ in 0..FRAMES {
            stats.push(10.0);
        }
        assert_eq!(stats.worst(), 10.0);
        assert!((stats.average() - 10.0).abs() < 1e-3);
    }
}
