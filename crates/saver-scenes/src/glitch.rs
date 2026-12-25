use crate::{hash, look, Canvas, Scene};
use ascii_core::{AsciiSettings, ColorMode, Effect, RampPreset};

/// Blocks of colour in rows that jump sideways.
#[derive(Default)]
pub struct Glitch;

impl Scene for Glitch {
    fn settings(&self) -> AsciiSettings {
        look(Effect::Glitch, RampPreset::Symbols, ColorMode::TrueColor)
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let tick = (time * 3.0) as i32;
        canvas.paint(|x, y| {
            let row = (y * 14.0) as i32;
            // A few rows are torn away from their place for one tick.
            let torn = hash(row, tick) > 0.8;
            let shift = if torn { hash(row, tick + 1) - 0.5 } else { 0.0 };
            let block = ((x + shift) * 9.0).floor() as i32;
            let kind = hash(block, row + (tick / 8) * 31);
            if kind < 0.55 {
                [0.03, 0.03, 0.05]
            } else if kind < 0.7 {
                [0.9, 0.1, 0.55]
            } else if kind < 0.85 {
                [0.1, 0.85, 0.9]
            } else {
                [0.45, 0.45, 0.5]
            }
        });
    }
}
