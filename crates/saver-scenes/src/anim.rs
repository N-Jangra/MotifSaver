//! A scene that is one function of the time, and helpers for writing them.

use crate::art::{mix, Backdrop};
use crate::draw::{font, mono_font, text, Mask, Rgb};
use crate::{pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;
use std::cell::RefCell;
use std::collections::HashMap;

pub(crate) type Draw = fn(f32, &mut Canvas, &mut Backdrop);

pub(crate) struct Anim {
    draw: Draw,
    rows: u32,
    backdrop: Backdrop,
}

impl Anim {
    pub(crate) fn fine(draw: Draw) -> Box<dyn Scene> {
        Box::new(Self { draw, rows: 540, backdrop: Backdrop::default() })
    }

    /// Half the detail, for pictures worked out pixel by pixel.
    pub(crate) fn coarse(draw: Draw) -> Box<dyn Scene> {
        Box::new(Self { draw, rows: 270, backdrop: Backdrop::default() })
    }
}

impl Scene for Anim {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, self.rows);
        self.backdrop = Backdrop::default();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        (self.draw)(time, canvas, &mut self.backdrop);
    }
}

pub(crate) fn size(canvas: &Canvas) -> (f32, f32) {
    (canvas.width as f32, canvas.height as f32)
}

/// A background that fades from the top colour to the bottom one.
pub(crate) fn sky(canvas: &mut Canvas, back: &mut Backdrop, top: Rgb, bottom: Rgb) {
    back.lay(canvas, 1, |canvas| canvas.paint(|_, y| mix(top, bottom, y)));
}

/// Far more than any one scene uses at once.
const MOST_GLYPHS: usize = 4096;

thread_local! {
    static GLYPHS: RefCell<HashMap<(char, u32, bool), Mask>> = RefCell::default();
}

fn glyph(canvas: &mut Canvas, c: char, size: u32, mono: bool, x: f32, y: f32, colour: Rgb) -> f32 {
    GLYPHS.with_borrow_mut(|glyphs| {
        // Sizes that pulse would otherwise add characters for hours on end.
        if glyphs.len() >= MOST_GLYPHS && !glyphs.contains_key(&(c, size, mono)) {
            glyphs.clear();
        }
        let mask = glyphs.entry((c, size, mono)).or_insert_with(|| {
            let font = if mono { mono_font() } else { font() };
            font.map(|f| text(f, &c.to_string(), size as f32)).unwrap_or_default()
        });
        canvas.stamp(mask, x as i32, y as i32, colour);
        mask.width as f32 - 2.0
    })
}

/// One character with its middle at (x, y).
pub(crate) fn letter(canvas: &mut Canvas, c: char, size: u32, x: f32, y: f32, colour: Rgb) {
    let half = size as f32 * 0.32;
    glyph(canvas, c, size, true, x - half, y - size as f32 * 0.6, colour);
}

/// A line of even-width characters from its left edge.
pub(crate) fn mono(canvas: &mut Canvas, line: &str, size: u32, x: f32, y: f32, colour: Rgb) {
    let advance = size as f32 * 0.62;
    for (i, c) in line.chars().enumerate() {
        if c != ' ' {
            glyph(canvas, c, size, true, x + i as f32 * advance, y, colour);
        }
    }
}

/// A line of words centred on x.
pub(crate) fn caption(canvas: &mut Canvas, line: &str, size: u32, x: f32, y: f32, colour: Rgb) {
    let advance = size as f32 * 0.62;
    mono(canvas, line, size, x - line.chars().count() as f32 * advance / 2.0, y, colour);
}

/// A limb with a joint in the middle, bent to one side by `bend`.
pub(crate) fn limb(canvas: &mut Canvas, from: (f32, f32), to: (f32, f32), bend: f32, wide: f32, colour: Rgb) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let long = dx.hypot(dy).max(0.001);
    let joint = ((from.0 + to.0) / 2.0 + dy / long * bend, (from.1 + to.1) / 2.0 - dx / long * bend);
    canvas.line(from, joint, wide, colour, 1.0);
    canvas.line(joint, to, wide * 0.85, colour, 1.0);
}

/// A small cloud of overlapping puffs.
pub(crate) fn cloudlet(canvas: &mut Canvas, x: f32, y: f32, big: f32, colour: Rgb) {
    for k in 0..5 {
        let k = k as f32 - 2.0;
        canvas.ellipse(x + k * big * 0.6, y - (1.0 - k.abs() / 2.5) * big * 0.45, big * 0.8, big * 0.5, colour, 0.7);
    }
}

/// Eases from 0 to 1 as `x` goes from 0 to 1.
pub(crate) fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub(crate) fn lerp(a: (f32, f32), b: (f32, f32), t: f32) -> (f32, f32) {
    (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
}

/// A value passing smoothly through `keys` of (when, what), held at both ends.
pub(crate) fn keys<const N: usize>(t: f32, keys: &[(f32, [f32; N])]) -> [f32; N] {
    let next = keys.iter().position(|k| k.0 > t).unwrap_or(keys.len());
    if next == 0 {
        return keys[0].1;
    }
    if next == keys.len() {
        return keys[next - 1].1;
    }
    let (from, to) = (keys[next - 1], keys[next]);
    let part = smooth((t - from.0) / (to.0 - from.0));
    std::array::from_fn(|i| from.1[i] + (to.1[i] - from.1[i]) * part)
}

/// Where the joint of two bones goes, and where the second one ends. With
/// `side` 1 a limb hanging down bends towards the right, with -1 the left.
pub(crate) fn joint(from: (f32, f32), to: (f32, f32), first: f32, second: f32, side: f32) -> ((f32, f32), (f32, f32)) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let long = dx.hypot(dy).max(0.001);
    let (ux, uy) = (dx / long, dy / long);
    let reach = long.clamp((first - second).abs() + 0.01, first + second - 0.01);
    let along = (first * first - second * second + reach * reach) / (2.0 * reach);
    let out = (first * first - along * along).max(0.0).sqrt() * side;
    let middle = (from.0 + ux * along + uy * out, from.1 + uy * along - ux * out);
    (middle, (from.0 + ux * reach, from.1 + uy * reach))
}

/// A tapering length of a body with round ends.
pub(crate) fn bone(canvas: &mut Canvas, from: (f32, f32), to: (f32, f32), start: f32, end: f32, colour: Rgb) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let long = dx.hypot(dy).max(0.001);
    let (nx, ny) = (-dy / long, dx / long);
    canvas.polygon(
        &[
            (from.0 + nx * start, from.1 + ny * start),
            (to.0 + nx * end, to.1 + ny * end),
            (to.0 - nx * end, to.1 - ny * end),
            (from.0 - nx * start, from.1 - ny * start),
        ],
        colour,
        1.0,
    );
    canvas.dot(from.0, from.1, start - 0.3, colour, 1.0);
    canvas.dot(to.0, to.1, end - 0.3, colour, 1.0);
}

pub(crate) const SKIN: Rgb = [0.95, 0.76, 0.58];

/// A person seen from the side, posed by where the hips, shoulders, feet and
/// hands are. `face` is 1 looking right and -1 looking left.
pub(crate) struct Athlete {
    pub tall: f32,
    pub face: f32,
    pub hip: (f32, f32),
    pub neck: (f32, f32),
    /// The far one first.
    pub feet: [(f32, f32); 2],
    pub hands: [(f32, f32); 2],
    pub shirt: Rgb,
    pub shorts: Rgb,
}

impl Athlete {
    fn shoulder(&self) -> (f32, f32) {
        lerp(self.neck, self.hip, 0.08)
    }

    pub(crate) fn leg(&self, canvas: &mut Canvas, which: usize) {
        let (t, face) = (self.tall, self.face);
        let tone = if which == 0 { 0.62 } else { 1.0 };
        let skin = SKIN.map(|c| c * tone);
        let (knee, ankle) = joint(self.hip, self.feet[which], t * 0.23, t * 0.23, face);
        bone(canvas, knee, ankle, t * 0.033, t * 0.022, skin);
        bone(canvas, self.hip, knee, t * 0.052, t * 0.035, skin);
        bone(canvas, self.hip, lerp(self.hip, knee, 0.65), t * 0.057, t * 0.045, self.shorts.map(|c| c * tone));
        // The shoe lies across the shin, toe forward.
        let (dx, dy) = (ankle.0 - knee.0, ankle.1 - knee.1);
        let long = dx.hypot(dy).max(0.001);
        let toe = (ankle.0 + dy / long * face * t * 0.09, ankle.1 - dx / long * face * t * 0.09);
        bone(canvas, ankle, toe, t * 0.029, t * 0.02, [0.95, 0.95, 0.98].map(|c| c * tone));
    }

    pub(crate) fn arm(&self, canvas: &mut Canvas, which: usize) {
        let (t, face) = (self.tall, self.face);
        let tone = if which == 0 { 0.62 } else { 1.0 };
        let shoulder = self.shoulder();
        let (elbow, hand) = joint(shoulder, self.hands[which], t * 0.16, t * 0.15, -face);
        bone(canvas, shoulder, elbow, t * 0.033, t * 0.025, self.shirt.map(|c| c * tone * 0.85));
        bone(canvas, elbow, hand, t * 0.025, t * 0.017, SKIN.map(|c| c * tone));
        canvas.dot(hand.0, hand.1, t * 0.027, SKIN.map(|c| c * tone), 1.0);
    }

    pub(crate) fn body(&self, canvas: &mut Canvas) {
        let t = self.tall;
        bone(canvas, self.hip, self.neck, t * 0.062, t * 0.082, self.shirt);
        let (dx, dy) = (self.neck.0 - self.hip.0, self.neck.1 - self.hip.1);
        let long = dx.hypot(dy).max(0.001);
        let head = (self.neck.0 + dx / long * t * 0.11 + self.face * t * 0.015, self.neck.1 + dy / long * t * 0.11);
        bone(canvas, self.neck, head, t * 0.03, t * 0.03, SKIN);
        canvas.sphere(head.0, head.1, t * 0.085, SKIN, (-1.0, -1.0));
        canvas.ellipse(head.0 - self.face * t * 0.015, head.1 - t * 0.055, t * 0.085, t * 0.043, [0.2, 0.1, 0.05], 1.0);
        canvas.dot(head.0 + self.face * t * 0.05, head.1 - t * 0.008, t * 0.012, [0.05; 3], 1.0);
    }

    pub(crate) fn draw(&self, canvas: &mut Canvas) {
        self.leg(canvas, 0);
        self.arm(canvas, 0);
        self.body(canvas);
        self.leg(canvas, 1);
        self.arm(canvas, 1);
    }
}
