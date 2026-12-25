use crate::art::{cloud, mix, Backdrop};
use crate::draw::rainbow;
use crate::{hash, pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;

/// Stars rushing towards the viewer.
#[derive(Default)]
pub struct Starfield {
    backdrop: Backdrop,
}

impl Scene for Starfield {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        self.backdrop.lay(canvas, 1, |canvas| {
            canvas.paint(|x, y| {
                let fade = (1.0 - ((x - 0.5) * 1.3).hypot(y - 0.5) * 1.5).max(0.0);
                let violet = (cloud(x * 6.0, y * 5.0) - 0.42).max(0.0) * 1.9;
                let teal = (cloud(x * 5.0 + 20.0, y * 6.0 + 5.0) - 0.48).max(0.0) * 1.9;
                [
                    0.01 + violet * 0.45 + fade * 0.03,
                    0.01 + teal * 0.4,
                    0.05 + violet * 0.65 + teal * 0.45 + fade * 0.08,
                ]
            });
        });
        let (w, h) = (canvas.width as f32, canvas.height as f32);
        let tints = [[0.65, 0.8, 1.0], [1.0, 1.0, 1.0], [1.0, 0.86, 0.6], [1.0, 0.65, 0.6], [0.6, 1.0, 0.95]];
        for star in 0..900 {
            // Depth runs from 1 (far) to 0 (passing the viewer), over and over.
            let depth = 1.0 - (hash(star, 1) + time * 0.09).fract();
            let lap = (hash(star, 1) + time * 0.09) as i32;
            let (x, y) = (hash(star, 2 + lap * 3) - 0.5, hash(star, 3 + lap * 3) - 0.5);
            let place = |z: f32| (w / 2.0 + x / z * w * 0.12, h / 2.0 + y / z * w * 0.12);
            let near = 1.0 - depth;
            let z = depth.max(0.02);
            let colour = tints[star as usize % tints.len()];
            if near > 0.55 {
                canvas.line(place(z + 0.04), place(z + 0.012), near * near, colour, near * 0.4);
            }
            canvas.line(place(z + 0.012), place(z), near * 1.6, colour, (near * 1.3).min(1.0));
            if near > 0.72 {
                let (px, py) = place(z);
                canvas.glow(px, py, 6.0 + near * 9.0, colour, (near - 0.72) * 2.5);
            }
        }
        canvas.glow(w / 2.0, h / 2.0, h * 0.2, mix([0.4, 0.5, 1.0], [0.8, 0.5, 1.0], (time * 0.3).sin() * 0.5 + 0.5), 0.45);
    }
}

/// Flakes drifting down in three layers.
#[derive(Default)]
pub struct Snow;

impl Scene for Snow {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let (w, h) = (canvas.width as f32, canvas.height as f32);
        canvas.paint(|_, y| [0.01 + y * 0.05, 0.02 + y * 0.08, 0.08 + y * 0.14]);
        for flake in 0..450 {
            let near = hash(flake, 1);
            let fall = 0.03 + 0.09 * near;
            let y = (hash(flake, 2) + time * fall).fract() * (h + 20.0) - 10.0;
            let sway = (time * (0.4 + hash(flake, 3)) + hash(flake, 4) * 6.0).sin() * 14.0 * near;
            let x = (hash(flake, 5) * w + sway + time * 6.0).rem_euclid(w);
            canvas.dot(x, y, 0.6 + 2.6 * near * near, [0.93, 0.96, 1.0], 0.35 + 0.6 * near);
        }
    }
}

/// Drops sliding down a window with city lights blurred behind it.
#[derive(Default)]
pub struct Rain {
    behind: Vec<u8>,
}

impl Scene for Rain {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        canvas.paint(|_, y| [0.03, 0.05 + 0.04 * y, 0.09 + 0.06 * y]);
        let (w, h) = (canvas.width as f32, canvas.height as f32);
        for light in 0..45 {
            let colour = [[1.0, 0.65, 0.25], [0.3, 0.7, 1.0], [1.0, 0.3, 0.45]]
                [(hash(light, 9) * 2.99) as usize];
            let (x, y) = (hash(light, 1) * w, h * (0.35 + 0.65 * hash(light, 2)));
            canvas.glow(x, y, 25.0 + 70.0 * hash(light, 3), colour, 0.55);
        }
        self.behind = canvas.pixels.clone();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        if self.behind.len() == canvas.pixels.len() {
            canvas.pixels.copy_from_slice(&self.behind);
        }
        let (w, h) = (canvas.width as f32, canvas.height as f32);
        // Small drops that stay where they landed, then dry.
        for drop in 0..600 {
            let age = (time * 0.07 + hash(drop, 7)).fract();
            let lap = (time * 0.07 + hash(drop, 7)) as i32;
            let (x, y) = (hash(drop, 8 + lap * 5) * w, hash(drop, 9 + lap * 5) * h);
            canvas.dot(x, y, 1.0 + hash(drop, 10), [0.6, 0.75, 0.9], 0.45 * (1.0 - age));
        }
        // Large drops that run down, stopping and starting, leaving a trail.
        for drop in 0..45 {
            let speed = 0.05 + 0.12 * hash(drop, 1);
            let wobble = (time * 2.0 + hash(drop, 2) * 6.0).sin();
            let travel = time * speed + wobble * 0.012 + hash(drop, 3);
            let x = hash(drop, 4 + travel as i32 * 7) * w;
            let y = travel.fract() * h * 1.2 - 0.1 * h;
            let size = 3.0 + 4.0 * hash(drop, 5);
            canvas.line((x, y - h * 0.18), (x, y), size * 0.3, [0.55, 0.7, 0.85], 0.07);
            canvas.dot(x, y, size, [0.02, 0.04, 0.08], 0.65);
            canvas.dot(x, y + size * 0.35, size * 0.55, [0.75, 0.86, 1.0], 0.75);
        }
    }
}

/// Soft lights wandering in the dark.
#[derive(Default)]
pub struct Fireflies;

impl Scene for Fireflies {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 360);
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let (w, h) = (canvas.width as f32, canvas.height as f32);
        canvas.paint(|_, y| [0.0, 0.015 + 0.02 * y, 0.03 + 0.02 * y]);
        for fly in 0..60 {
            let wander = |seed: i32| {
                let rate = 0.05 + 0.12 * hash(fly, seed);
                (time * rate + hash(fly, seed + 1) * 6.3).sin() * 0.5
                    + (time * rate * 2.3 + hash(fly, seed + 2) * 6.3).sin() * 0.12
            };
            let (x, y) = (w * (0.5 + wander(1) * 0.95), h * (0.5 + wander(4) * 0.9));
            let pulse = 0.5 + 0.5 * (time * (0.6 + hash(fly, 8)) + hash(fly, 9) * 6.3).sin();
            let colour = rainbow(0.17 + 0.06 * hash(fly, 10));
            canvas.glow(x, y, 16.0, colour, 0.5 * pulse);
            canvas.dot(x, y, 1.3, [1.0, 1.0, 0.75], 0.3 + 0.7 * pulse);
        }
    }
}

/// Curtains of colour swaying in the sky.
#[derive(Default)]
pub struct Aurora;

impl Scene for Aurora {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 270);
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let (w, h) = (canvas.width as f32, canvas.height as f32);
        canvas.paint(|x, y| {
            let mut colour = [0.0, 0.01 + 0.02 * y, 0.05];
            let star = hash((x * w) as i32, (y * h) as i32);
            if star > 0.997 {
                colour = [(star - 0.997) * 250.0; 3];
            }
            for band in 0..3 {
                let k = band as f32;
                // Where the lower edge of this curtain hangs.
                let edge = 0.45 + 0.14 * k
                    + 0.10 * (x * (4.0 + k * 2.0) + time * (0.11 + 0.05 * k) + k * 2.0).sin()
                    + 0.05 * (x * 11.0 - time * 0.23 + k).sin();
                let above = edge - y;
                let fall = if above > 0.0 { (-above * 5.0).exp() } else { (above * 40.0).exp() };
                let folds = 0.6 + 0.4 * (x * 60.0 + (x * 13.0 + time * 0.3).sin() * 4.0 + k).sin();
                let tint = [[0.1, 0.9, 0.5], [0.1, 0.6, 0.8], [0.55, 0.25, 0.8]][band];
                for (c, t) in colour.iter_mut().zip(tint) {
                    *c += t * fall * folds * 0.6;
                }
            }
            colour
        });
    }
}
