//! Subjects for the ASCII animations.

use crate::Canvas;
use std::f32::consts::TAU;

pub(crate) fn heart(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    let beat = 1.0 + 0.07 * (time * 4.0).sin().max(0.0).powi(4);
    canvas.glow(192.0, 104.0, 130.0, [0.6, 0.05, 0.2], 0.25);
    for ring in (1..=10).rev() {
        let k = ring as f32 / 10.0 * beat;
        let outline: Vec<(f32, f32)> = (0..120)
            .map(|i| {
                let t = i as f32 / 120.0 * TAU;
                let x = 16.0 * t.sin().powi(3);
                let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
                (192.0 + x * 5.6 * k, 100.0 - y * 5.6 * k)
            })
            .collect();
        let shade = 1.0 - ring as f32 / 14.0;
        canvas.polygon(&outline, [1.0, 0.15 + shade * 0.5, 0.35 + shade * 0.4], 1.0);
    }
}
