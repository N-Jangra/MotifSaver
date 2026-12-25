use crate::{look, Canvas, Scene};
use ascii_core::{AsciiSettings, ColorMode, Effect, RampPreset};

/// Slowly turning bands of colour; the effect ripples outwards over them.
#[derive(Default)]
pub struct Wave;

impl Scene for Wave {
    fn settings(&self) -> AsciiSettings {
        look(Effect::Wave, RampPreset::Standard, ColorMode::TrueColor)
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        canvas.paint(|x, y| {
            let band = (x * 4.0 + y * 2.5 + time * 0.25).sin() * 0.5 + 0.5;
            let tint = (x * 2.0 - y * 3.0 - time * 0.17).sin() * 0.5 + 0.5;
            let value = 0.35 + 0.6 * band;
            [value * tint * 0.6, value * 0.55, value]
        });
    }
}
