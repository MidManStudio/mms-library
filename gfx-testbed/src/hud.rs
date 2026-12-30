// ============================================================================
// NOTICE: Full documentation, design decisions, and fix history for this file
// live in docs/gfx-testbed.md, section "src/hud.rs"
// ============================================================================
//! Buttons and on-screen numbers. The phone is the only profiler available, so
//! everything worth measuring is printed here.

use sola_raylib::prelude::*;

use crate::render::Drawn;
use crate::settings::{button_rect, Settings, BUTTON_COUNT};

const FRAMES: usize = 90;
const TEXT: i32 = 24;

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

pub fn draw(
    d: &mut RaylibDrawHandle<'_>,
    settings: &Settings,
    frames: &FrameStats,
    info: &Info<'_>,
) {
    let panel = Color::new(10, 14, 22, 165);
    for button in 0..BUTTON_COUNT {
        let (x, y, w, h) = button_rect(button);
        d.draw_rectangle(x, y, w, h, panel);
        d.draw_text(&settings.label(button), x + 14, y + 26, TEXT, Color::WHITE);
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
            "triangles {}k   draw calls {}   grass chunks {}   last build {:.1} ms",
            info.drawn.triangles / 1000,
            info.drawn.calls,
            info.drawn.grass_chunks,
            info.build_ms
        ),
        format!(
            "{}x{}   world bake {:.0} ms   {}",
            info.size.0, info.size.1, info.bake_ms, info.gpu
        ),
    ];
    let top = info.size.1 - 12 - lines.len() as i32 * (TEXT + 6);
    d.draw_rectangle(
        12,
        top - 8,
        860,
        lines.len() as i32 * (TEXT + 6) + 12,
        panel,
    );
    for (i, line) in lines.iter().enumerate() {
        d.draw_text(line, 22, top + i as i32 * (TEXT + 6), TEXT, Color::WHITE);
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
