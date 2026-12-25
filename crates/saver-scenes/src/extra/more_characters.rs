//! Creatures made of characters, lit from the upper left like the donut.
//!
//! Each is built from rounded blobs in a world where the screen is two units
//! high, with y downwards and z towards the viewer. The blobs are sampled into
//! a grid of character cells, and the nearest one wins each cell.

use crate::anim::{letter, size};
use crate::art::{mix, Backdrop};
use crate::draw::Rgb;
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

const RAMP: &[u8] = b".:-~=+*o#%$@";

/// Time kept small enough to stay smooth.
fn clock(time: f32) -> f32 {
    if time.is_finite() {
        time.rem_euclid(3600.0)
    } else {
        0.0
    }
}

#[derive(Clone, Copy)]
struct Cell {
    z: f32,
    c: char,
    ink: Rgb,
    fill: Rgb,
}

struct Art {
    cols: i32,
    rows: i32,
    step: f32,
    unit: f32,
    middle: (f32, f32),
    cells: Vec<Cell>,
}

impl Art {
    fn new(canvas: &Canvas) -> Self {
        let (w, h) = size(canvas);
        let unit = (h / 2.0).min(w / 2.5);
        let step = (unit / 32.0).max(3.0);
        let (cols, rows) = ((w / step).ceil() as i32, (h / step).ceil() as i32);
        let empty = Cell { z: f32::MIN, c: ' ', ink: [0.0; 3], fill: [0.0; 3] };
        Self { cols, rows, step, unit, middle: (w / 2.0, h / 2.0), cells: vec![empty; (cols * rows) as usize] }
    }

    /// Calls `each` for every cell within `reach` of (x, y), with its place in the world.
    fn around(&mut self, x: f32, y: f32, reach: f32, mut each: impl FnMut(&mut Cell, f32, f32)) {
        let (step, unit, middle) = (self.step, self.unit, self.middle);
        let span = |at: f32, mid: f32, count: i32| {
            let low = ((mid + (at - reach) * unit) / step - 0.5).ceil() as i32;
            let high = ((mid + (at + reach) * unit) / step - 0.5).floor() as i32;
            low.max(0)..=high.min(count - 1)
        };
        for j in span(y, middle.1, self.rows) {
            let wy = ((j as f32 + 0.5) * step - middle.1) / unit;
            for i in span(x, middle.0, self.cols) {
                let wx = ((i as f32 + 0.5) * step - middle.0) / unit;
                each(&mut self.cells[(j * self.cols + i) as usize], wx, wy);
            }
        }
    }

    /// A rounded blob, tipped by `tip`. `paint` colours it by the place on it, each axis from -1 to 1.
    #[allow(clippy::too_many_arguments)]
    fn blob(&mut self, x: f32, y: f32, z: f32, rx: f32, ry: f32, tip: f32, paint: impl Fn(f32, f32) -> Rgb) {
        let (s, c) = tip.sin_cos();
        self.around(x, y, rx.max(ry), |cell, wx, wy| {
            let (dx, dy) = (wx - x, wy - y);
            let (u, v) = ((dx * c + dy * s) / rx, (dy * c - dx * s) / ry);
            let out = u * u + v * v;
            if out > 1.0 {
                return;
            }
            let front = (1.0 - out).sqrt();
            let depth = z + front * rx.min(ry);
            if depth <= cell.z {
                return;
            }
            // The way the surface faces, turned back to the screen.
            let (nx, ny, nz) = (u / rx * c - v / ry * s, u / rx * s + v / ry * c, front / rx.min(ry));
            let long = (nx * nx + ny * ny + nz * nz).sqrt().max(1e-6);
            let lit = ((-0.5 * nx - 0.6 * ny + 0.62 * nz) / long).clamp(0.0, 1.0);
            let base = paint(u, v);
            let shine = lit.powi(12) * 0.3;
            *cell = Cell {
                z: depth,
                c: RAMP[((0.12 + 0.88 * lit) * (RAMP.len() - 1) as f32) as usize] as char,
                ink: base.map(|k| (k * (0.55 + 0.6 * lit) + shine).min(1.0)),
                fill: base.map(|k| k * (0.14 + 0.3 * lit)),
            };
        });
    }

    fn ball(&mut self, x: f32, y: f32, z: f32, r: f32, colour: Rgb) {
        self.blob(x, y, z, r, r, 0.0, |_, _| colour);
    }

    /// A flat patch of one character, unshaded.
    #[allow(clippy::too_many_arguments)]
    fn patch(&mut self, x: f32, y: f32, z: f32, rx: f32, ry: f32, c: char, ink: Rgb, fill: Rgb) {
        self.around(x, y, rx.max(ry), |cell, wx, wy| {
            if ((wx - x) / rx).powi(2) + ((wy - y) / ry).powi(2) <= 1.0 && z > cell.z {
                *cell = Cell { z, c, ink, fill };
            }
        });
    }

    /// One character in the cell at (x, y), keeping what is behind it.
    fn mark(&mut self, x: f32, y: f32, z: f32, c: char, ink: Rgb) {
        let i = ((self.middle.0 + x * self.unit) / self.step).floor() as i32;
        let j = ((self.middle.1 + y * self.unit) / self.step).floor() as i32;
        if i >= 0 && j >= 0 && i < self.cols && j < self.rows {
            let cell = &mut self.cells[(j * self.cols + i) as usize];
            if z > cell.z {
                (cell.z, cell.c, cell.ink) = (z, c, ink);
            }
        }
    }

    /// A thin line of characters that lean the way it does.
    fn stroke(&mut self, from: (f32, f32), to: (f32, f32), z: f32, ink: Rgb) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let c = if dy.abs() < dx.abs() * 0.4 {
            '-'
        } else if dx.abs() < dy.abs() * 0.4 {
            '|'
        } else if dx * dy > 0.0 {
            '\\'
        } else {
            '/'
        };
        let steps = (dx.abs().max(dy.abs()) * self.unit / self.step).ceil().clamp(1.0, 400.0) as i32;
        for k in 0..=steps {
            let t = k as f32 / steps as f32;
            self.mark(from.0 + dx * t, from.1 + dy * t, z, c, ink);
        }
    }

    fn show(self, canvas: &mut Canvas) {
        let step = self.step;
        for (at, cell) in self.cells.iter().enumerate().filter(|(_, cell)| cell.c != ' ') {
            let (i, j) = ((at as i32 % self.cols) as f32, (at as i32 / self.cols) as f32);
            if cell.fill != [0.0; 3] {
                canvas.rect((i * step).floor(), (j * step).floor(), step + 1.0, step + 1.0, cell.fill, 0.92);
            }
            letter(canvas, cell.c, (step * 1.45).round() as u32, (i + 0.5) * step, (j + 0.5) * step, cell.ink);
        }
    }
}

/// How open the eyes are: they blink now and then.
fn blink(t: f32, every: f32) -> f32 {
    let into = t.rem_euclid(every);
    if into < 0.3 {
        (into / 0.15 - 1.0).abs().max(0.08)
    } else {
        1.0
    }
}

/// Small lights scattered behind a creature, twinkling.
fn stars(art: &mut Art, t: f32, lowest: f32) {
    let wide = art.middle.0 / art.unit;
    for i in 0..(wide * 45.0) as i32 {
        let x = (hash(i, 11) * 2.0 - 1.0) * wide;
        let y = -1.0 + hash(i, 12) * (lowest + 1.0);
        let glint = 0.5 + 0.5 * (t * (0.7 + hash(i, 13)) + i as f32).sin();
        let c = if glint > 0.85 { '*' } else if hash(i, 14) > 0.5 { '.' } else { '\'' };
        art.mark(x, y, -9.0, c, [0.75, 0.8, 1.0].map(|v| v * (0.25 + 0.6 * glint)));
    }
}

pub(crate) fn octopus(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let t = clock(time);
    back.lay(canvas, 1, |canvas| canvas.paint(|_, y| mix([0.02, 0.16, 0.27], [0.0, 0.02, 0.07], y)));
    let mut art = Art::new(canvas);
    let wide = art.middle.0 / art.unit;
    const SKIN: Rgb = [0.98, 0.4, 0.36];
    const PALE: Rgb = [1.0, 0.76, 0.66];
    let bob = (t * 1.1).sin() * 0.05;
    let sway = (t * 0.6).sin() * 0.06;
    // Sand, weed and bubbles.
    for i in 0..(wide * 30.0) as i32 + 1 {
        let x = -wide + i as f32 / 30.0 * 2.0;
        art.mark(x, 0.95 + 0.02 * (x * 7.0).sin(), -5.0, '~', [0.6, 0.5, 0.3]);
        art.mark(x + 0.03, 0.99, -5.0, ':', [0.45, 0.36, 0.22]);
    }
    for (i, side) in [-0.93f32, -0.8, 0.82, 0.95].into_iter().enumerate() {
        for k in 0..14 {
            let up = k as f32 / 14.0;
            let x = side * wide + (t * 1.3 + up * 4.0 + i as f32).sin() * 0.06 * up;
            art.mark(x, 0.93 - up * (0.55 + 0.2 * hash(i as i32, 2)), -4.0, if k % 2 == 0 { '(' } else { ')' }, [0.2, 0.75, 0.45]);
        }
    }
    for i in 0..22 {
        let rise = (hash(i, 4) + t * (0.04 + 0.05 * hash(i, 5))).fract();
        let x = (hash(i, 6) * 2.0 - 1.0) * wide + (t * 2.0 + i as f32).sin() * 0.03;
        let c = ['.', 'o', 'O'][(hash(i, 7) * 2.99) as usize];
        art.mark(x, 1.0 - rise * 2.1, -3.0, c, [0.55, 0.85, 1.0]);
    }
    // Eight arms, the outer ones behind, each waving from the root out.
    for arm in 0..8 {
        let side = if arm < 4 { -1.0 } else { 1.0 };
        let place = (arm % 4) as f32;
        let (mut x, mut y) = (sway + side * (0.07 + place * 0.085), bob + 0.14 - place * 0.035);
        let mut heading = PI / 2.0 - side * (0.12 + place * 0.33);
        let z = -0.05 - place * 0.11;
        let links = 40;
        for k in 0..links {
            let along = k as f32 / links as f32;
            let wave = (t * 2.0 - along * 6.0 + arm as f32 * 1.7).sin();
            // The tips curl upwards and outwards.
            heading += wave * 0.07 - side * along * (0.15 - place * 0.012);
            x += heading.cos() * 0.025;
            y += heading.sin() * 0.025;
            let r = 0.098 * (1.0 - along) + 0.022;
            art.ball(x, y.min(0.93), z, r, mix(SKIN, [0.75, 0.2, 0.5], place / 4.0 + along * 0.2));
            if k % 4 == 2 && k < 30 {
                art.mark(x - side * r * 0.35, (y + r * 0.35).min(0.93), z + r + 0.001, 'o', PALE);
            }
        }
    }
    // The head.
    let puff = 1.0 + 0.025 * (t * 2.2).sin();
    art.blob(sway * 1.2, bob - 0.34, 0.0, 0.46 * puff, 0.54 / puff, sway, |u, v| {
        let spot = ((u * 7.0).sin() * (v * 6.0 + 1.0).sin() > 0.72) && v < -0.15;
        if spot { [1.0, 0.62, 0.42] } else { SKIN }
    });
    let open = blink(t + 1.0, 4.7);
    let look = ((t * 0.7).sin() * 0.035, (t * 0.43).sin() * 0.02);
    for side in [-1.0f32, 1.0] {
        let (x, y) = (sway + side * 0.19, bob - 0.14);
        art.patch(x, y, 0.8, 0.14, 0.15 * open, '@', [1.0, 1.0, 0.95], [0.85, 0.85, 0.8]);
        art.patch(x + look.0, y + look.1, 0.81, 0.075, 0.095 * open, '#', [0.1, 0.06, 0.2], [0.04, 0.02, 0.1]);
        art.mark(x + look.0 - 0.025, y + look.1 - 0.035, 0.82, '*', [1.0; 3]);
        art.patch(sway + side * 0.32, bob + 0.04, 0.8, 0.065, 0.035, '"', [1.0, 0.65, 0.65], [0.8, 0.25, 0.35]);
    }
    for k in -4..=4i32 {
        let x = k as f32 * 0.02;
        art.mark(sway + x, bob + 0.08 - x * x * 5.0, 0.82, if k.abs() == 4 { '\'' } else { '_' }, [0.3, 0.03, 0.08]);
    }
    art.show(canvas);
}

pub(crate) fn owl(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let t = clock(time);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.03, 0.04, 0.16], [0.09, 0.05, 0.2], y));
        let (w, h) = size(canvas);
        canvas.glow(w / 2.0, h * 0.36, h * 0.62, [0.45, 0.45, 0.65], 0.55);
    });
    let mut art = Art::new(canvas);
    stars(&mut art, t, 0.5);
    let wide = art.middle.0 / art.unit;
    // The moon, behind.
    art.patch(0.0, -0.3, -8.0, 0.66, 0.66, ':', [0.62, 0.62, 0.5], [0.2, 0.2, 0.2]);
    for (x, y, r) in [(-0.45f32, -0.55, 0.12), (0.47, -0.42, 0.09), (0.38, -0.66, 0.06), (-0.5, -0.12, 0.07)] {
        art.patch(x, y, -7.0, r, r, '.', [0.45, 0.45, 0.4], [0.13, 0.13, 0.15]);
    }
    const BARK: Rgb = [0.55, 0.34, 0.2];
    const BROWN: Rgb = [0.66, 0.42, 0.22];
    const CREAM: Rgb = [1.0, 0.86, 0.62];
    let branch = |x: f32| 0.72 + 0.04 * (x * 3.0).sin() + x * 0.03;
    let mut x = -wide - 0.1;
    while x < wide + 0.1 {
        art.ball(x, branch(x) + 0.03, -0.1, 0.075 - x * 0.012 / wide.max(1.0), BARK);
        x += 0.03;
    }
    for i in 0..14 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let x = side * (0.55 + (i / 2) as f32 * 0.14);
        let flutter = (t * 1.5 + i as f32).sin() * 0.15;
        art.blob(x + 0.04, branch(x) - 0.05 + 0.16 * (i % 3 / 2) as f32, 0.0, 0.11, 0.045, side * -0.6 + flutter, |_, v| {
            if v.abs() < 0.15 { [0.55, 0.85, 0.4] } else { [0.2, 0.55, 0.3] }
        });
    }
    let breathe = 1.0 + 0.018 * (t * 1.8).sin();
    // Body, with rows of pale feathers down the front.
    art.blob(0.0, 0.22, 0.0, 0.42 * breathe, 0.5, 0.0, |u, v| {
        let chest = u * u * 1.9 + (v - 0.15).powi(2) * 1.2 < 0.75;
        let row = (v * 7.0 + (u * 5.0 * PI).sin().abs() * 0.7).rem_euclid(1.0) < 0.28;
        match (chest, row) {
            (true, false) => CREAM,
            (true, true) => [0.75, 0.5, 0.28],
            (false, _) => BROWN,
        }
    });
    let lift = (t * 0.9).sin().max(0.0).powi(8) * 0.35;
    for side in [-1.0f32, 1.0] {
        art.blob(side * (0.37 + lift * 0.1), 0.27, 0.22, 0.14, 0.42, -side * (0.14 + lift), |u, v| {
            let bars = v > 0.1 && (v * 8.0 + u.abs() * 2.0).rem_euclid(1.0) < 0.35;
            if bars { [0.85, 0.62, 0.36] } else { [0.45, 0.27, 0.16] }
        });
        for k in -1..=1 {
            let x = side * 0.15 + k as f32 * 0.05;
            art.blob(x, branch(x) - 0.02, 0.38, 0.028, 0.065, -k as f32 * 0.3, |_, v| if v > 0.5 { [0.35, 0.25, 0.2] } else { [1.0, 0.7, 0.2] });
        }
    }
    // The head turns a little from side to side.
    let turn = (t * 0.55).sin() * (t * 0.23).cos();
    let (hx, hy, tip) = (turn * 0.05, -0.33 + 0.01 * (t * 1.8).sin(), turn * 0.12);
    let (s, c) = tip.sin_cos();
    let on = |x: f32, y: f32| (hx + x * c - y * s, hy + x * s + y * c);
    for side in [-1.0f32, 1.0] {
        for k in 0..12 {
            let along = k as f32 / 12.0;
            let (x, y) = on(side * (0.24 + along * 0.16), -0.2 - along * 0.2);
            art.ball(x, y, 0.1, 0.085 * (1.0 - along) + 0.012, BROWN);
        }
    }
    art.blob(hx, hy, 0.15, 0.42, 0.34, tip, |u, v| {
        let fleck = v < -0.45 && (u * 22.0).sin() * (v * 19.0).sin() > 0.5;
        if fleck { CREAM } else { BROWN }
    });
    let open = blink(t, 5.3);
    for side in [-1.0f32, 1.0] {
        let (x, y) = on(side * 0.17, 0.0);
        art.patch(x, y, 0.7, 0.19, 0.19, '=', [1.0, 0.9, 0.68], [0.6, 0.45, 0.28]);
        let (x, y) = on(side * 0.165 + turn * 0.02, 0.0);
        art.patch(x, y, 0.71, 0.125, 0.125, '-', [0.4, 0.2, 0.1], [0.45, 0.25, 0.12]);
        art.patch(x, y, 0.72, 0.12, 0.12 * open, '@', [1.0, 0.8, 0.15], [0.85, 0.55, 0.02]);
        art.patch(x + turn * 0.03, y, 0.73, 0.062, 0.068 * open, '#', [0.12, 0.08, 0.05], [0.02, 0.01, 0.0]);
        art.mark(x - 0.025, y - 0.035, 0.74, '*', [1.0; 3]);
        if open < 0.4 {
            art.stroke((x - 0.11, y), (x + 0.11, y), 0.75, [0.3, 0.15, 0.05]);
        }
    }
    let (x, y) = on(turn * 0.03, 0.14);
    art.blob(x, y, 0.75, 0.05, 0.095, tip, |_, _| [1.0, 0.65, 0.15]);
    art.show(canvas);
}

pub(crate) fn cat(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let t = clock(time);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.04, 0.05, 0.18], [0.22, 0.1, 0.24], y));
    });
    let mut art = Art::new(canvas);
    stars(&mut art, t, 0.3);
    let wide = art.middle.0 / art.unit;
    // Roofs far off, with lit windows.
    for i in 0..(wide * 8.0) as i32 + 1 {
        let x = -wide + i as f32 * 0.25;
        let top = 0.3 + hash(i, 21) * 0.35;
        let mut y = top;
        art.stroke((x - 0.11, top), (x + 0.11, top), -6.0, [0.45, 0.35, 0.65]);
        while y < 0.75 {
            y += 0.07;
            for k in -1..=1 {
                let lit = hash(i * 7 + k, (y * 40.0) as i32) > 0.7;
                let ink = if lit { [1.0, 0.8, 0.35] } else { [0.25, 0.2, 0.42] };
                art.mark(x + k as f32 * 0.065, y, -6.0, if lit { '#' } else { ':' }, ink);
            }
        }
    }
    // The wall it sits on.
    let mut y = 0.76;
    let mut row = 0;
    while y < 1.05 {
        let mut x = -wide;
        while x < wide {
            let joint = ((x + (row % 2) as f32 * 0.15 + 9.0) / 0.3).fract() < 0.1;
            art.mark(x, y, -2.0, if row == 0 { '=' } else if joint { '|' } else { '_' }, [0.7, 0.36, 0.3]);
            x += art.step / art.unit;
        }
        row += 1;
        y += art.step / art.unit * if row == 1 { 1.0 } else { 2.0 };
    }
    const GINGER: Rgb = [1.0, 0.6, 0.2];
    const STRIPE: Rgb = [0.72, 0.32, 0.08];
    const CREAM: Rgb = [1.0, 0.91, 0.76];
    // The tail hangs beside the cat and sweeps.
    let (mut x, mut y, mut heading) = (0.26f32, 0.66f32, 0.1f32);
    for k in 0..48 {
        let along = k as f32 / 48.0;
        heading += -0.085 * (1.0 - along) * if k > 6 { 1.0 } else { 0.0 } + (t * 1.7 - along * 3.0).sin() * 0.07 * along;
        x += heading.cos() * 0.027;
        y += heading.sin() * 0.027;
        let colour = if k > 40 { CREAM } else if (k / 5) % 2 == 0 { GINGER } else { STRIPE };
        art.ball(x, y, -0.25, 0.075 - along * 0.025, colour);
    }
    let breathe = 1.0 + 0.02 * (t * 2.0).sin();
    art.blob(0.0, 0.38, 0.0, 0.37 * breathe, 0.42, 0.0, |u, v| {
        if u * u * 3.0 + (v + 0.2).powi(2) * 1.3 < 0.6 {
            CREAM
        } else if u.abs() > 0.5 && (v * 5.0 + u * u * 2.0).rem_euclid(1.0) < 0.35 {
            STRIPE
        } else {
            GINGER
        }
    });
    for side in [-1.0f32, 1.0] {
        art.blob(side * 0.27, 0.58, 0.15, 0.17, 0.2, 0.0, |u, v| if (v * 4.0 - u * side).rem_euclid(1.0) < 0.3 && v < 0.2 { STRIPE } else { GINGER });
        art.blob(side * 0.11, 0.55, 0.3, 0.085, 0.2, 0.0, |_, v| if v > 0.45 { CREAM } else { GINGER });
        art.blob(side * 0.12, 0.72, 0.38, 0.1, 0.06, 0.0, |u, v| if v > 0.0 && (u * 3.0 * PI).cos().abs() < 0.3 { STRIPE } else { CREAM });
    }
    let tilt = (t * 0.6).sin() * 0.09;
    let (s, c) = tilt.sin_cos();
    let on = |x: f32, y: f32| (x * c - (y - 0.1) * s, -0.14 + x * s + (y - 0.1) * c);
    let twitch = (t * 0.8).sin().max(0.0).powi(30) * (t * 25.0).sin() * 0.03;
    for side in [-1.0f32, 1.0] {
        let flick = if side > 0.0 { twitch } else { 0.0 };
        for k in 0..16 {
            let along = k as f32 / 16.0;
            let (x, y) = on(side * (0.2 + along * 0.1) + flick * along, -0.14 - along * 0.3);
            art.ball(x, y, -0.02, 0.13 * (1.0 - along) + 0.012, GINGER);
            if along > 0.2 && along < 0.75 {
                art.patch(x, y + 0.015, 0.2, 0.055 * (1.0 - along) + 0.008, 0.035, '%', [1.0, 0.6, 0.62], [0.65, 0.25, 0.3]);
            }
        }
    }
    let (hx, hy) = on(0.0, 0.0);
    art.blob(hx, hy, 0.15, 0.39, 0.32, tilt, |u, v| {
        let brow = v < -0.35 && ((u * 4.5 * PI).cos() > 0.55) && u.abs() < 0.5;
        let cheek = u.abs() > 0.62 && (v * 6.0).rem_euclid(1.0) < 0.35 && v > -0.2 && v < 0.45;
        if brow || cheek { STRIPE } else { GINGER }
    });
    let (mx, my) = on(0.0, 0.14);
    art.blob(mx, my, 0.42, 0.18, 0.11, tilt, |_, _| CREAM);
    let open = blink(t + 2.0, 4.1);
    let glance = (t * 0.5).sin() * 0.025;
    for side in [-1.0f32, 1.0] {
        let (x, y) = on(side * 0.155, -0.02);
        if open > 0.3 {
            art.patch(x, y, 0.8, 0.095, 0.085 * open, '@', [0.65, 1.0, 0.4], [0.35, 0.65, 0.12]);
            art.patch(x + glance, y, 0.81, 0.028, 0.072 * open, '#', [0.08, 0.1, 0.02], [0.02, 0.03, 0.0]);
            art.mark(x - 0.03, y - 0.03, 0.82, '*', [1.0; 3]);
        } else {
            art.stroke((x - 0.09, y), (x + 0.09, y), 0.82, [0.25, 0.1, 0.02]);
        }
        for k in -1..=1 {
            let spread = k as f32 + 0.25 * (t * 3.0).sin() * 0.3;
            let from = on(side * 0.15, 0.14 + k as f32 * 0.025);
            let to = on(side * 0.55, 0.14 + spread * 0.09);
            art.stroke(from, to, 0.6, [1.0, 0.97, 0.9]);
        }
    }
    let (x, y) = on(0.0, 0.09);
    art.patch(x, y, 0.85, 0.05, 0.032, 'w', [1.0, 0.55, 0.6], [0.8, 0.3, 0.38]);
    for (dx, dy, mouth) in [(0.0f32, 0.14, '|'), (-0.035, 0.175, '\''), (0.035, 0.175, '\''), (-0.018, 0.19, '-'), (0.018, 0.19, '-')] {
        let (x, y) = on(dx, dy);
        art.mark(x, y, 0.86, mouth, [0.45, 0.18, 0.1]);
    }
    art.show(canvas);
}

pub(crate) fn dragon(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let t = clock(time);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.14, 0.03, 0.18], [0.02, 0.05, 0.14], y));
    });
    let mut art = Art::new(canvas);
    stars(&mut art, t, 1.0);
    let wide = art.middle.0 / art.unit;
    // Clouds drifting past, behind and in front of the lower edge.
    for i in 0..7 {
        let span = wide * 2.0 + 1.2;
        let x = (hash(i, 31) * span + t * (0.04 + 0.05 * hash(i, 32))).rem_euclid(span) - span / 2.0;
        let y = if i < 4 { -0.8 + hash(i, 33) * 1.5 } else { 0.86 + hash(i, 33) * 0.12 };
        for k in -3..=3 {
            let k = k as f32;
            let r = 0.11 - k.abs() * 0.022;
            art.patch(x + k * 0.09, y - r * 0.35, -7.0, r, r * 0.65, '~', [0.6, 0.5, 0.75], [0.16, 0.11, 0.24]);
        }
    }
    // The dragon flies a looping path and its body follows where the head has been.
    let reach = (wide - 0.3).min(1.25);
    let path = |at: f32| {
        (
            (at * 0.8).sin() * reach,
            (at * 1.6).sin() * 0.34 + (at * 0.47).sin() * 0.2 + (at * 6.0).sin() * 0.055,
            (at * 0.8).cos() * 0.5,
        )
    };
    const JADE: Rgb = [0.15, 0.85, 0.6];
    const GOLD: Rgb = [1.0, 0.8, 0.28];
    const FLAME: Rgb = [1.0, 0.36, 0.18];
    let now = t * 0.9;
    // Walk back along the path in even steps of length.
    let mut trail = vec![path(now)];
    let (mut at, mut travelled) = (now, 0.0);
    let mut last = path(at);
    while trail.len() < 110 && at > now - 12.0 {
        at -= 0.006;
        let p = path(at);
        travelled += (p.0 - last.0).hypot(p.1 - last.1);
        last = p;
        if travelled >= 0.028 {
            travelled -= 0.028;
            trail.push(p);
        }
    }
    for k in (1..trail.len()).rev() {
        let along = k as f32 / trail.len() as f32;
        let (x, y, z) = trail[k];
        let (ax, ay) = (trail[k - 1].0 - x, trail[k - 1].1 - y);
        let long = ax.hypot(ay).max(1e-5);
        // Square to the body, pointing up the screen.
        let (mut nx, mut ny) = (ay / long, -ax / long);
        if ny > 0.0 {
            (nx, ny) = (-nx, -ny);
        }
        let r = 0.125 * (1.0 - along).powf(0.55) * (0.8 + 0.2 * (along * 9.0).min(1.0)) + 0.012;
        let scale = if (k / 3) % 2 == 0 { JADE } else { [0.08, 0.62, 0.55] };
        art.ball(x, y, z, r, scale);
        art.ball(x - nx * r * 0.55, y - ny * r * 0.55, z + r * 0.45, r * 0.55, if k % 3 == 0 { [0.85, 0.55, 0.2] } else { GOLD });
        if k % 4 == 0 {
            for s in 0..4 {
                let out = r * 0.9 + s as f32 * 0.022;
                art.ball(x + nx * out - ax / long * s as f32 * 0.012, y + ny * out - ay / long * s as f32 * 0.012, z, 0.034 - s as f32 * 0.006, FLAME);
            }
        }
        // Two pairs of paddling legs.
        if k == 20 || k == 62 {
            for (side, depth) in [(-1.0f32, -0.15), (1.0, 0.2)] {
                let swing = (t * 4.0 + k as f32 + side).sin() * 0.06;
                let knee = (x - nx * 0.15 + swing, y - ny * 0.15 + 0.03);
                let foot = (knee.0 + ax / long * 0.09 - swing, knee.1 + 0.09);
                for s in 0..=10 {
                    let f = s as f32 / 10.0;
                    art.ball(x + (knee.0 - x) * f, y + (knee.1 - y) * f, z + depth, 0.05 - f * 0.015, JADE);
                    art.ball(knee.0 + (foot.0 - knee.0) * f, knee.1 + (foot.1 - knee.1) * f, z + depth, 0.033, JADE);
                }
                for claw in -1..=1 {
                    art.ball(foot.0 + claw as f32 * 0.035, foot.1 + 0.035, z + depth, 0.022, GOLD);
                }
            }
        }
        if k == trail.len() - 1 {
            for s in -2..=2 {
                for f in 0..6 {
                    let out = f as f32 * 0.025;
                    art.ball(x - ax / long * out + nx * s as f32 * out * 0.4, y - ay / long * out + ny * s as f32 * out * 0.4, z, 0.022, FLAME);
                }
            }
        }
    }
    // The head, facing the way it flies.
    let (x, y, z) = trail[0];
    let (bx, by, _) = path(now - 0.08);
    let long = (x - bx).hypot(y - by).max(1e-5);
    let (fx, fy) = ((x - bx) / long, (y - by) / long);
    let flip = if fx < 0.0 { -1.0 } else { 1.0 };
    let (ux, uy) = (fy * flip, -fx * flip);
    const BIG: f32 = 1.45;
    const HEAD: Rgb = [0.5, 1.0, 0.45];
    let on = |f: f32, u: f32| (x + (fx * f + ux * u) * BIG, y + (fy * f + uy * u) * BIG);
    let angle = fy.atan2(fx);
    // Always in front of its own coils, so the face can be read.
    let z = z + 1.2;
    // Mane, horns and whiskers.
    for i in 0..5 {
        for s in 0..9 {
            let f = s as f32 / 9.0;
            let (px, py) = on(-0.03 - f * 0.22, -0.1 + i as f32 * 0.06 + (t * 7.0 + i as f32 + f * 4.0).sin() * 0.03 * f);
            art.ball(px, py, z - 0.12, 0.07 * (1.0 - f) + 0.012, FLAME);
        }
    }
    for side in [0.0f32, 1.0] {
        for s in 0..12 {
            let f = s as f32 / 12.0;
            let (px, py) = on(-0.02 - f * 0.2 - side * 0.07, 0.11 + f * 0.17 - f * f * 0.05);
            art.ball(px, py, z - 0.05 + side * 0.1, 0.035 * (1.0 - f) + 0.012, GOLD);
        }
    }
    let chomp = 0.03 + 0.035 * (t * 2.3).sin().max(0.0);
    let (px, py) = on(0.0, 0.01);
    art.blob(px, py, z, 0.17 * BIG, 0.135 * BIG, angle, |_, _| HEAD);
    let (px, py) = on(0.17, -0.005);
    art.blob(px, py, z + 0.04, 0.14 * BIG, 0.072 * BIG, angle, |_, _| HEAD);
    let (px, py) = on(0.13, -0.075 - chomp);
    art.blob(px, py, z + 0.02, 0.12 * BIG, 0.042 * BIG, angle + flip * chomp * 3.0, |_, _| GOLD);
    for k in 0..4 {
        let (px, py) = on(0.14 + k as f32 * 0.043, -0.06);
        art.mark(px, py, z + 0.4, 'V', [1.0; 3]);
    }
    let (px, py) = on(0.29, 0.045);
    art.ball(px, py, z + 0.1, 0.045, [0.3, 0.95, 0.6]);
    art.mark(px, py, z + 0.4, 'o', [0.05, 0.2, 0.1]);
    let (ex, ey) = on(0.045, 0.065);
    let open = blink(t, 3.9);
    art.patch(ex, ey, z + 0.45, 0.07, 0.07 * open, '@', [1.0, 0.95, 0.4], [0.9, 0.7, 0.05]);
    art.patch(ex + fx * 0.015, ey + fy * 0.015, z + 0.46, 0.032, 0.044 * open, '#', [0.1, 0.02, 0.02], [0.05, 0.0, 0.0]);
    for side in [-1.0f32, 1.0] {
        let mut from = on(0.27, 0.0);
        for s in 1..=14 {
            let f = s as f32 / 14.0;
            let to = on(0.27 - f * 0.28, side * f * 0.17 - 0.06 * f + (t * 5.0 - f * 6.0 + side).sin() * 0.04 * f);
            art.stroke(from, to, z + 0.3, [1.0, 0.92, 0.65]);
            from = to;
        }
    }
    art.show(canvas);
}

pub(crate) fn ghost(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let t = clock(time);
    back.lay(canvas, 1, |canvas| canvas.paint(|_, y| mix([0.05, 0.02, 0.13], [0.02, 0.07, 0.12], y)));
    let mut art = Art::new(canvas);
    stars(&mut art, t, 0.45);
    let wide = art.middle.0 / art.unit;
    let drift = (t * 0.45).sin() * (wide - 0.85).clamp(0.0, 0.3);
    let lift = (t * 1.3).sin() * 0.07 - 0.08;
    // Ground, grass and leaning gravestones.
    let mut x = -wide;
    let mut i = 0;
    while x < wide {
        let ground = 0.86 + 0.03 * (x * 3.0).sin();
        art.mark(x, ground, -3.0, if hash(i, 41) > 0.5 { '"' } else { ',' }, [0.25, 0.6, 0.35]);
        art.mark(x, ground + 0.07, -3.0, '.', [0.2, 0.35, 0.25]);
        x += art.step / art.unit;
        i += 1;
    }
    for (side, tall, tip) in [(-0.9f32, 0.19, -0.1), (-0.66, 0.12, 0.08), (0.72, 0.15, -0.06), (0.93, 0.21, 0.1)] {
        let x = side * wide;
        art.blob(x, 0.84 - tall * 0.6, -2.0, 0.13, tall, tip, |_, _| [0.42, 0.46, 0.58]);
        art.mark(x, 0.82 - tall, -1.0, '+', [0.9, 0.92, 1.0]);
        art.stroke((x - 0.05, 0.86 - tall * 0.6), (x + 0.05, 0.86 - tall * 0.6), -1.0, [0.18, 0.2, 0.3]);
    }
    // A small shadow under it, then the sheet: a round head over a skirt whose hem ripples.
    art.patch(drift, 0.87, -2.5, 0.34 + lift * 0.5, 0.035, '_', [0.1, 0.2, 0.2], [0.01, 0.03, 0.05]);
    const SHEET: Rgb = [0.82, 0.9, 1.0];
    let top = lift - 0.58;
    let mut y = top + 0.36;
    while y < lift + 0.55 {
        let down = (y - top - 0.36) / 0.6;
        let half = 0.36 + down * down * 0.12;
        let trail = (t * 2.0 - down * 2.5).sin() * 0.05 * down;
        art.blob(drift + trail, y, -0.1, half, 0.09, 0.0, |u, _| {
            let fold = (u * 3.0 * PI + t * 1.2 + down).sin() * 0.5 + 0.5;
            mix(SHEET, [0.5, 0.56, 0.9], fold * down.min(1.0))
        });
        y += 0.028;
    }
    for k in 0..5 {
        let x = -0.36 + k as f32 * 0.18;
        let wave = (t * 3.0 + k as f32 * 1.4).sin();
        art.blob(drift + x + wave * 0.025, lift + 0.56 + wave * 0.035, -0.08, 0.095, 0.14, -x * 0.4, |_, _| [0.55, 0.62, 0.95]);
    }
    art.blob(drift, top + 0.36, 0.0, 0.37, 0.38, 0.0, |_, _| SHEET);
    let open = blink(t, 3.7);
    let glance = (t * 0.45).cos() * 0.035;
    for side in [-1.0f32, 1.0] {
        let x = drift + side * 0.135 + glance;
        art.patch(x, top + 0.31, 0.8, 0.07, 0.11 * open, '#', [0.16, 0.1, 0.34], [0.05, 0.03, 0.14]);
        art.mark(x - 0.02, top + 0.26, 0.81, '*', [1.0; 3]);
        art.patch(x + side * 0.08, top + 0.47, 0.8, 0.065, 0.032, '/', [1.0, 0.55, 0.7], [0.75, 0.4, 0.6]);
    }
    let gape = 0.04 + 0.025 * (t * 1.3).cos().max(0.0);
    art.patch(drift + glance, top + 0.5, 0.82, 0.055, gape, '@', [0.3, 0.1, 0.3], [0.12, 0.02, 0.14]);
    // One arm waves, the other holds a lantern.
    let wave = (t * 3.2).sin() * 0.25;
    art.blob(drift - 0.45, lift - 0.02 - wave * 0.12, -0.05, 0.19, 0.085, 0.55 + wave, |_, _| SHEET);
    art.blob(drift + 0.44, lift + 0.1, 0.45, 0.17, 0.08, -0.25, |_, _| SHEET);
    let swing = (t * 1.9).sin() * 0.18;
    let hand = (drift + 0.56, lift + 0.08);
    let lamp = (hand.0 + swing.sin() * 0.24, hand.1 + swing.cos() * 0.24);
    art.stroke(hand, lamp, 0.7, [0.8, 0.65, 0.4]);
    let flicker = 0.85 + 0.15 * (t * 11.0).sin() * (t * 7.0).cos();
    art.blob(lamp.0, lamp.1 + 0.09, 0.6, 0.11, 0.13, -swing, |u, v| {
        if v.abs() > 0.72 || u.abs() > 0.82 || u.abs() < 0.09 {
            [0.55, 0.35, 0.18]
        } else {
            [1.0, 0.75 * flicker, 0.2]
        }
    });
    for i in 0..26 {
        let age = (hash(i, 51) + t * 0.12).fract();
        let angle = hash(i, 52) * TAU + t * 0.3;
        let r = 0.16 + age * 0.3;
        art.mark(lamp.0 + angle.cos() * r, lamp.1 + 0.09 + angle.sin() * r - age * 0.2, -0.5, if age < 0.4 { '*' } else { '.' }, [1.0, 0.7, 0.25].map(|v| v * (1.0 - age)));
    }
    art.show(canvas);
    let unit = (canvas.height as f32 / 2.0).min(canvas.width as f32 / 2.5);
    let (px, py) = (canvas.width as f32 / 2.0 + lamp.0 * unit, canvas.height as f32 / 2.0 + (lamp.1 + 0.09) * unit);
    canvas.glow(px, py, unit * 0.45, [1.0, 0.65, 0.2], 0.3 * flicker);
}
