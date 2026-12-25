//! Drawing on a canvas, for the scenes that are shapes rather than gradients.

use crate::Canvas;
use fontdue::{Font, FontSettings};
use std::sync::OnceLock;

pub(crate) type Rgb = [f32; 3];

/// A fully saturated colour; `hue` goes once round the wheel from 0 to 1.
pub fn rainbow(hue: f32) -> Rgb {
    let channel = |offset: f32| {
        let t = (hue + offset).rem_euclid(1.0) * 6.0;
        ((t - 3.0).abs() - 1.0).clamp(0.0, 1.0)
    };
    [channel(0.0), channel(2.0 / 3.0), channel(1.0 / 3.0)]
}

impl Canvas {
    /// Lays a colour over one pixel. Pixels outside the canvas are ignored.
    pub(crate) fn blend(&mut self, x: i32, y: i32, colour: Rgb, alpha: f32) {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return;
        }
        let at = (y as u32 * self.width + x as u32) as usize * 4;
        let alpha = alpha.clamp(0.0, 1.0);
        for (byte, value) in self.pixels[at..at + 3].iter_mut().zip(colour) {
            let old = f32::from(*byte);
            *byte = (old + (value.clamp(0.0, 1.0) * 255.0 - old) * alpha) as u8;
        }
    }

    pub(crate) fn clear(&mut self, colour: Rgb) {
        let [r, g, b] = colour.map(|v| (v.clamp(0.0, 1.0) * 255.0) as u8);
        for pixel in self.pixels.as_chunks_mut::<4>().0 {
            *pixel = [r, g, b, 255];
        }
    }

    /// Fades what is there towards black, leaving trails behind moving things.
    pub(crate) fn darken(&mut self, keep: f32) {
        let keep = (keep.clamp(0.0, 1.0) * 256.0) as u32;
        for pixel in self.pixels.as_chunks_mut::<4>().0 {
            for value in &mut pixel[..3] {
                *value = ((u32::from(*value) * keep) >> 8) as u8;
            }
        }
    }

    /// A filled rectangle.
    pub(crate) fn rect(&mut self, x: f32, y: f32, width: f32, height: f32, colour: Rgb, alpha: f32) {
        let across = (x.max(0.0) as i32)..((x + width).min(self.width as f32) as i32);
        for py in (y.max(0.0) as i32)..((y + height).min(self.height as f32) as i32) {
            for px in across.clone() {
                self.blend(px, py, colour, alpha);
            }
        }
    }

    /// A round dot with a soft edge.
    pub(crate) fn dot(&mut self, x: f32, y: f32, radius: f32, colour: Rgb, alpha: f32) {
        let reach = radius.ceil() as i32 + 1;
        let (cx, cy) = (x.round() as i32, y.round() as i32);
        // Only the part on the canvas, however large the circle is.
        let across = |middle: i32, size: u32| middle.saturating_sub(reach).max(0)..=middle.saturating_add(reach).min(size as i32 - 1);
        for py in across(cy, self.height) {
            for px in across(cx, self.width) {
                let distance = (px as f32 - x).hypot(py as f32 - y);
                self.blend(px, py, colour, (radius + 0.5 - distance).clamp(0.0, 1.0) * alpha);
            }
        }
    }

    /// A light that fades out from its centre.
    pub(crate) fn glow(&mut self, x: f32, y: f32, radius: f32, colour: Rgb, strength: f32) {
        let reach = radius.ceil() as i32;
        let (cx, cy) = (x.round() as i32, y.round() as i32);
        // Only the part on the canvas, however large the circle is.
        let across = |middle: i32, size: u32| middle.saturating_sub(reach).max(0)..=middle.saturating_add(reach).min(size as i32 - 1);
        for py in across(cy, self.height) {
            for px in across(cx, self.width) {
                let near = 1.0 - (px as f32 - x).hypot(py as f32 - y) / radius;
                if near > 0.0 {
                    self.blend(px, py, colour, near * near * strength);
                }
            }
        }
    }

    pub(crate) fn line(&mut self, from: (f32, f32), to: (f32, f32), radius: f32, colour: Rgb, alpha: f32) {
        // Only the part that can reach the canvas, which may be far less.
        let margin = radius + 2.0;
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let (mut enter, mut leave) = (0.0f32, 1.0f32);
        for (step, start, size) in [(dx, from.0, self.width as f32), (dy, from.1, self.height as f32)] {
            if step == 0.0 {
                if start < -margin || start > size + margin {
                    return;
                }
                continue;
            }
            let (a, b) = ((-margin - start) / step, (size + margin - start) / step);
            (enter, leave) = (enter.max(a.min(b)), leave.min(a.max(b)));
        }
        if enter > leave {
            return;
        }
        let at = |t: f32| (from.0 + dx * t, from.1 + dy * t);
        let (from, to) = (at(enter), at(leave));
        let steps = (to.0 - from.0).hypot(to.1 - from.1).ceil().max(1.0) as i32;
        for step in 0..=steps {
            let t = step as f32 / steps as f32;
            let (x, y) = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            self.dot(x, y, radius, colour, alpha);
        }
    }

    /// Draws a mask, such as text, with its top left corner at (x, y).
    pub(crate) fn stamp(&mut self, mask: &Mask, x: i32, y: i32, colour: Rgb) {
        for (row, line) in mask.alpha.chunks(mask.width.max(1)).enumerate() {
            for (column, &alpha) in line.iter().enumerate() {
                if alpha > 0 {
                    self.blend(x + column as i32, y + row as i32, colour, f32::from(alpha) / 255.0);
                }
            }
        }
    }
}

/// Where something is after `distance`, turning back at 0 and at `room`.
pub(crate) fn fold(distance: f32, room: f32) -> f32 {
    let room = room.max(1.0);
    room - (distance.rem_euclid(room * 2.0) - room).abs()
}

/// A shape to stamp: how much of each pixel it covers.
#[derive(Default)]
pub(crate) struct Mask {
    pub width: usize,
    pub height: usize,
    pub alpha: Vec<u8>,
}

/// The font `fontconfig` gives for `style`, or else the file at `otherwise`.
fn load(style: &str, otherwise: &str) -> Option<Font> {
    let found = std::process::Command::new("fc-match")
        .args(["-f", "%{file}", style])
        .output()
        .ok()
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned());
    found
        .into_iter()
        .chain([otherwise.into()])
        .find_map(|path| Font::from_bytes(std::fs::read(path).ok()?, FontSettings::default()).ok())
}

// Looked up once: scores change often, and each look starts a program.
/// The system's text font, if one can be found.
pub(crate) fn font() -> Option<&'static Font> {
    static FONT: OnceLock<Option<Font>> = OnceLock::new();
    FONT.get_or_init(|| load("sans:bold", "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf")).as_ref()
}

/// A font whose characters are all the same width.
pub(crate) fn mono_font() -> Option<&'static Font> {
    static FONT: OnceLock<Option<Font>> = OnceLock::new();
    FONT.get_or_init(|| load("monospace:bold", "/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf")).as_ref()
}

/// One line of text, `size` pixels high.
pub(crate) fn text(font: &Font, line: &str, size: f32) -> Mask {
    let glyphs: Vec<_> = line.chars().map(|c| font.rasterize(c, size)).collect();
    let width = glyphs.iter().map(|g| g.0.advance_width).sum::<f32>().ceil() as usize + 2;
    let height = (size * 1.3).ceil() as usize;
    let mut mask = Mask { width, height, alpha: vec![0; width * height] };
    let baseline = size as i32;
    let mut pen = 1.0;
    for (metrics, bitmap) in glyphs {
        let left = pen as i32 + metrics.xmin;
        let top = baseline - metrics.height as i32 - metrics.ymin;
        for (i, &alpha) in bitmap.iter().enumerate() {
            let x = left + (i % metrics.width.max(1)) as i32;
            let y = top + (i / metrics.width.max(1)) as i32;
            if x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height {
                let at = y as usize * width + x as usize;
                mask.alpha[at] = mask.alpha[at].max(alpha);
            }
        }
        pen += metrics.advance_width;
    }
    mask
}
