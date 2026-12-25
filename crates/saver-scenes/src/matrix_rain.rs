use crate::{hash, look, Canvas, Scene};
use ascii_core::{AsciiSettings, ColorMode, Effect, RampPreset};

/// Drops falling down every column, painted with one pixel per character so
/// that heads and tails stay sharp.
#[derive(Default)]
pub struct MatrixRain;

impl Scene for MatrixRain {
    fn settings(&self) -> AsciiSettings {
        look(Effect::None, RampPreset::Katakana, ColorMode::MatrixGreen)
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        let settings = self.settings();
        let cell_width = settings.cell_width_px;
        let cell_height = cell_width * settings.cell_aspect;
        canvas.set_size(
            (width as f32 / cell_width).ceil() as u32,
            (height as f32 / cell_height).ceil() as u32,
        );
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let (width, height) = (canvas.width as f32, canvas.height as f32);
        canvas.paint(|x, y| {
            let (column, row) = ((x * width).round() as i32, (y * height).round() as i32);
            let mut light: f32 = 0.0;
            // Two drops to a column, each with its own pace and length.
            for drop in 0..2 {
                let speed = 6.0 + 12.0 * hash(column, drop + 11);
                let length = height * (0.2 + 0.4 * hash(column, drop + 23));
                let travel = height + length;
                let head = (time * speed + hash(column, drop + 37) * travel) % travel;
                let behind = head - row as f32;
                if (0.0..1.0).contains(&behind) {
                    light = 1.0;
                } else if behind >= 1.0 && behind < length {
                    light = light.max(0.75 * (1.0 - behind / length).powf(1.6));
                }
            }
            // The characters in a tail keep changing.
            let step = (time * 6.0 + hash(column, row) * 9.0) as i32;
            let flicker = 0.7 + 0.3 * hash(column + step * 131, row);
            let value = if light >= 1.0 { 1.0 } else { light * flicker };
            [value; 3]
        });
    }
}
