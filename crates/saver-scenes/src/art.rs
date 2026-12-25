//! Shared finishing: lit balls, soft clouds, and backgrounds painted once.

use crate::draw::Rgb;
use crate::{hash, Canvas};

pub(crate) fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t)
}

/// Smooth random values from 0 to 1.
pub(crate) fn noise(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let ease = |t: f32| t * t * (3.0 - 2.0 * t);
    let (fx, fy) = (ease(x - x.floor()), ease(y - y.floor()));
    let row = |dy: i32| hash(ix, iy + dy) * (1.0 - fx) + hash(ix + 1, iy + dy) * fx;
    row(0) * (1.0 - fy) + row(1) * fy
}

/// Noise with finer noise laid over it, as clouds and flames have.
pub(crate) fn cloud(x: f32, y: f32) -> f32 {
    (noise(x, y) * 4.0 + noise(x * 2.1, y * 2.1) * 2.0 + noise(x * 4.3, y * 4.3)) / 7.0
}

/// A background that takes too long to paint afresh for every frame.
#[derive(Default)]
pub(crate) struct Backdrop {
    key: i64,
    pixels: Vec<u8>,
}

impl Backdrop {
    /// Puts the background on the canvas, painting it first if `key` or the
    /// canvas has changed.
    pub(crate) fn lay(&mut self, canvas: &mut Canvas, key: i64, paint: impl FnOnce(&mut Canvas)) {
        if self.key == key && self.pixels.len() == canvas.pixels.len() {
            canvas.pixels.copy_from_slice(&self.pixels);
        } else {
            paint(canvas);
            self.key = key;
            self.pixels.clone_from(&canvas.pixels);
        }
    }
}

impl Canvas {
    /// A ball lit from the direction `light`, with a shine on it.
    pub(crate) fn sphere(&mut self, x: f32, y: f32, radius: f32, colour: Rgb, light: (f32, f32)) {
        self.sphere_with(x, y, radius, light, |_, _| colour);
    }

    /// The same, coloured by where on the face each point is, from -1 to 1.
    pub(crate) fn sphere_with(&mut self, x: f32, y: f32, radius: f32, light: (f32, f32), colour: impl Fn(f32, f32) -> Rgb) {
        let long = light.0.hypot(light.1).max(0.001);
        // Towards the light, and a little towards the viewer.
        let (lx, ly, lz) = (light.0 / long * 0.66, light.1 / long * 0.66, 0.75);
        let reach = radius.ceil() as i32 + 1;
        let (cx, cy) = (x.round() as i32, y.round() as i32);
        for py in cy - reach..=cy + reach {
            for px in cx - reach..=cx + reach {
                let (dx, dy) = ((px as f32 - x) / radius, (py as f32 - y) / radius);
                let out = dx.hypot(dy);
                let cover = ((1.0 - out) * radius + 0.5).clamp(0.0, 1.0);
                if cover <= 0.0 {
                    continue;
                }
                let dz = (1.0 - out * out).max(0.0).sqrt();
                let lit = (dx * lx + dy * ly + dz * lz).max(0.0);
                let shine = lit.powi(24) * 0.75;
                let base = colour(dx, dy);
                self.blend(px, py, base.map(|c| c * (0.22 + 0.86 * lit) + shine), cover);
            }
        }
    }

    /// A soft dark patch under something.
    pub(crate) fn shadow(&mut self, x: f32, y: f32, wide: f32, tall: f32, strength: f32) {
        for py in (y - tall) as i32..=(y + tall) as i32 {
            for px in (x - wide) as i32..=(x + wide) as i32 {
                let out = ((px as f32 - x) / wide).hypot((py as f32 - y) / tall);
                self.blend(px, py, [0.0; 3], (1.0 - out) * strength * 2.0);
            }
        }
    }

    /// A filled ellipse.
    pub(crate) fn ellipse(&mut self, x: f32, y: f32, wide: f32, tall: f32, colour: Rgb, alpha: f32) {
        for py in (y - tall) as i32..=(y + tall) as i32 {
            let half = wide * (1.0 - ((py as f32 - y) / tall).powi(2)).max(0.0).sqrt();
            self.rect(x - half, py as f32, half * 2.0, 1.0, colour, alpha);
        }
    }

    /// Darkens the corners, which draws the eye inwards.
    pub(crate) fn vignette(&mut self, strength: f32) {
        let (w, h) = (self.width, self.height);
        for (i, pixel) in self.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x = (i as u32 % w) as f32 / w as f32 - 0.5;
            let y = (i as u32 / w) as f32 / h as f32 - 0.5;
            let keep = 1.0 - (x * x + y * y) * 2.0 * strength;
            for value in &mut pixel[..3] {
                *value = (f32::from(*value) * keep.clamp(0.0, 1.0)) as u8;
            }
        }
    }
}

impl Canvas {
    /// A filled shape with straight sides.
    pub(crate) fn polygon(&mut self, corners: &[(f32, f32)], colour: Rgb, alpha: f32) {
        let top = corners.iter().map(|c| c.1).fold(f32::MAX, f32::min).max(0.0);
        let bottom = corners.iter().map(|c| c.1).fold(f32::MIN, f32::max).min(self.height as f32);
        let mut crossings = Vec::with_capacity(corners.len());
        for row in top as i32..bottom.ceil() as i32 {
            let y = row as f32 + 0.5;
            crossings.clear();
            for (i, &a) in corners.iter().enumerate() {
                let b = corners[(i + 1) % corners.len()];
                if (a.1 <= y) != (b.1 <= y) {
                    crossings.push(a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0));
                }
            }
            crossings.sort_by(f32::total_cmp);
            for &[from, to] in crossings.as_chunks::<2>().0 {
                self.rect(from.round(), row as f32, to.round() - from.round(), 1.0, colour, alpha);
            }
        }
    }
}

impl Canvas {
    /// Faint dust drifting upwards and twinkling, behind clocks and figures.
    pub(crate) fn dust(&mut self, time: f32) {
        let (w, h) = (self.width as f32, self.height as f32);
        for i in 0..70 {
            let near = hash(i, 3);
            let x = hash(i, 1) * w + (time * 0.2 + i as f32).sin() * 12.0;
            let y = (hash(i, 2) * h - time * (3.0 + near * 9.0)).rem_euclid(h);
            let twinkle = 0.55 + 0.45 * (time * (0.6 + near) + i as f32 * 2.0).sin();
            self.dot(x, y, 0.6 + near * 1.3, [0.55, 0.65, 0.95], twinkle * (0.15 + near * 0.35));
        }
    }

    /// A bar with round ends, shaded from one colour to the other.
    pub(crate) fn pill(&mut self, x: f32, y: f32, wide: f32, tall: f32, from: Rgb, to: Rgb) {
        let r = tall / 2.0;
        if wide <= 0.0 {
            return;
        }
        let span = (wide - tall).max(0.0);
        let steps = (span / 3.0).ceil().max(1.0) as i32;
        self.dot(x + r, y + r, r, from, 1.0);
        for i in 0..steps {
            let t = i as f32 / steps as f32;
            self.rect(x + r + t * span, y, span / steps as f32 + 1.0, tall, mix(from, to, t), 1.0);
        }
        self.dot(x + r + span, y + r, r, to, 1.0);
    }
}
