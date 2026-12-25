use crate::{look, Canvas, Scene};
use ascii_core::{AsciiSettings, ColorMode, Effect, RampPreset};

/// Radar rings under a sweeping bright line.
#[derive(Default)]
pub struct Scan {
    aspect: f32,
}

impl Scene for Scan {
    fn settings(&self) -> AsciiSettings {
        look(Effect::Scan, RampPreset::Numbers, ColorMode::AmberCrt)
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit(width, height);
        self.aspect = canvas.width as f32 / canvas.height as f32;
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let aspect = self.aspect;
        canvas.paint(|x, y| {
            let distance = ((x - 0.5) * aspect).hypot(y - 0.5);
            let ring = (distance * 28.0 - time * 1.2).sin().max(0.0).powi(3);
            let value = 0.18 + 0.55 * ring;
            [value, value * 0.75, value * 0.3]
        });
    }
}
