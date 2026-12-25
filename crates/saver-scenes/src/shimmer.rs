use crate::{hash, look, Canvas, Scene};
use ascii_core::{AsciiSettings, ColorMode, Effect, RampPreset};

/// Dim drifting clouds with points that brighten and fade.
#[derive(Default)]
pub struct Shimmer;

impl Scene for Shimmer {
    fn settings(&self) -> AsciiSettings {
        look(Effect::Shimmer, RampPreset::Dots, ColorMode::TrueColor)
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let (width, height) = (canvas.width as f32, canvas.height as f32);
        canvas.paint(|x, y| {
            let cloud = ((x * 5.0 + time * 0.11).sin() + (y * 4.0 - time * 0.07).sin()) * 0.25 + 0.5;
            let (column, row) = ((x * width) as i32, (y * height) as i32);
            let phase = hash(column, row);
            let spark = if hash(row, column + 977) > 0.96 {
                (time * 0.8 + phase * std::f32::consts::TAU).sin().max(0.0)
            } else {
                0.0
            };
            let value = cloud * 0.3 + spark;
            [value * 0.75, value * 0.8, value + cloud * 0.1]
        });
    }
}
