//! Real letters and digits, moving.

use crate::art::mix;
use crate::draw::{fold, font, rainbow, text, Mask};
use crate::{hash, pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;

/// The masks of these characters, `size` pixels high.
fn masks(characters: &str, size: f32) -> Vec<Mask> {
    let Some(font) = font() else { return Vec::new() };
    characters.chars().map(|c| text(font, &c.to_string(), size)).collect()
}

macro_rules! glyphs {
    ($(#[$doc:meta])* $name:ident, $characters:expr, $size:expr, $draw:ident) => {
        $(#[$doc])*
        #[derive(Default)]
        pub struct $name {
            masks: Vec<Mask>,
        }

        impl Scene for $name {
            fn settings(&self) -> AsciiSettings {
                pixel_look()
            }

            fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
                canvas.fit_rows(width, height, 540);
                self.masks = masks($characters, $size);
            }

            fn draw(&mut self, time: f32, canvas: &mut Canvas) {
                canvas.clear([0.0; 3]);
                if !self.masks.is_empty() {
                    $draw(time, canvas, &self.masks);
                }
            }
        }
    };
}

glyphs!(Binary, "01", 22.0, binary);
glyphs!(/** A memory dump scrolling past. */ Hex, "0123456789ABCDEF", 20.0, hex);
glyphs!(Letters, "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789@#$%&?!", 64.0, letters);

fn binary(time: f32, canvas: &mut Canvas, masks: &[Mask]) {
    let rows = canvas.height as i32 / 22 + 1;
    for column in 0..canvas.width as i32 / 18 + 1 {
        let speed = 5.0 + hash(column, 1) * 14.0;
        let length = 6 + (hash(column, 2) * 18.0) as i32;
        let head = (time * speed + hash(column, 3) * 80.0) as i32 % (rows + length);
        for k in 0..length {
            let row = head - k;
            if row < 0 || row >= rows {
                continue;
            }
            let digit = usize::from(hash(column * 97 + row, (time * 3.0) as i32 / 2) > 0.5);
            let fade = 1.0 - k as f32 / length as f32;
            let colour = if k == 0 { [0.85, 1.0, 0.95] } else { [0.1 * fade, fade * 0.9, fade] };
            canvas.stamp(&masks[digit], column * 18, row * 22 - 4, colour);
        }
    }
}

fn hex(time: f32, canvas: &mut Canvas, masks: &[Mask]) {
    let scrolled = time * 2.5;
    let slide = (scrolled.fract() * 26.0) as i32;
    for row in 0..canvas.height as i32 / 26 + 2 {
        let line = row + scrolled as i32;
        let y = row * 26 - slide;
        let mut digit = |x: i32, value: usize, colour: [f32; 3]| canvas.stamp(&masks[value], x, y, colour);
        for place in 0..6 {
            digit(14 + place * 13, ((line * 16) >> (20 - place * 4)) as usize & 15, [0.35, 0.45, 0.65]);
        }
        for pair in 0..16 {
            let x = 120 + pair * 36 + pair / 8 * 20;
            let value = (hash(line, pair) * 255.0) as usize;
            let lit = hash(pair, line + (time * 2.0) as i32) > 0.97;
            let colour = if lit { [1.0, 0.85, 0.3] } else { [0.45, 0.85, 0.6] };
            digit(x, value >> 4, colour);
            digit(x + 13, value & 15, colour);
        }
    }
}

fn letters(time: f32, canvas: &mut Canvas, masks: &[Mask]) {
    let (w, h) = (canvas.width as f32, canvas.height as f32);
    canvas.paint(|x, y| mix([0.14, 0.06, 0.3], [0.01, 0.05, 0.16], (x - 0.5).hypot(y - 0.5) * 1.3 + y * 0.3));
    // Soft lamps drifting behind.
    for i in 0..9 {
        let x = fold(hash(i, 11) * 2000.0 + time * 14.0, w);
        let y = fold(hash(i, 12) * 2000.0 + time * 9.0, h);
        canvas.glow(x, y, h * 0.2, rainbow(i as f32 / 9.0 + time * 0.02), 0.26);
    }
    for i in 0..34 {
        let mask = &masks[(hash(i, (time / 6.0 + hash(i, 9)) as i32) * masks.len() as f32) as usize % masks.len()];
        let room = |used: usize, space: u32| space as f32 - used as f32;
        let x = fold(hash(i, 1) * 2000.0 + time * (20.0 + hash(i, 2) * 70.0), room(mask.width, canvas.width));
        let y = fold(hash(i, 3) * 2000.0 + time * (15.0 + hash(i, 4) * 60.0), room(mask.height, canvas.height));
        let colour = mix(rainbow(hash(i, 5) + time * 0.04), [1.0; 3], 0.18);
        let (cx, cy) = (x + mask.width as f32 / 2.0, y + mask.height as f32 / 2.0);
        canvas.glow(cx, cy, 55.0, colour, 0.35);
        // Stacked copies give the letter some thickness.
        for deep in (1..=7).rev() {
            canvas.stamp(mask, x as i32 + deep, y as i32 + deep, colour.map(|c| c * 0.38));
        }
        canvas.stamp(mask, x as i32 - 1, y as i32 - 1, [1.0; 3]);
        canvas.stamp(mask, x as i32, y as i32, colour);
    }
}
