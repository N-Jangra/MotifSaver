//! Skies, figures and characters added later.

use crate::art::{cloud, mix, Backdrop};
use crate::draw::{mono_font, rainbow, text, Mask, Rgb};
use crate::{hash, pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;
use std::f32::consts::{FRAC_PI_2, TAU};

macro_rules! scene {
    ($(#[$doc:meta])* $name:ident, $draw:ident) => {
        $(#[$doc])*
        pub struct $name;

        impl Scene for $name {
            fn settings(&self) -> AsciiSettings {
                pixel_look()
            }

            fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
                canvas.fit_rows(width, height, 540);
            }

            fn draw(&mut self, time: f32, canvas: &mut Canvas) {
                $draw(time, canvas);
            }
        }
    };
}

/// The sun and its planets, lit from the middle.
#[derive(Default)]
pub struct Planets {
    backdrop: Backdrop,
    names: Vec<Mask>,
}

/// Rain over a town, with lightning.
#[derive(Default)]
pub struct Storm {
    backdrop: Backdrop,
}

impl Scene for Planets {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        let names = ["Mercury", "Venus", "Earth", "Mars", "Jupiter", "Saturn", "Uranus", "Neptune"];
        self.names = crate::draw::font()
            .map(|f| names.map(|n| text(f, n, 14.0)).into_iter().collect())
            .unwrap_or_default();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let (w, h) = size(canvas);
        self.backdrop.lay(canvas, 1, |canvas| {
            canvas.paint(|x, y| {
                let band = (cloud(x * 7.0, y * 6.0) - 0.35).max(0.0) * (1.0 - (y - 0.8 + x * 0.6).abs() * 2.2).max(0.0);
                [0.01 + band * 0.5, 0.01 + band * 0.25, 0.05 + band * 0.75]
            });
            for i in 0..600 {
                let colour = mix([0.7, 0.8, 1.0], [1.0, 0.85, 0.7], hash(i, 4));
                canvas.dot(hash(i, 1) * w, hash(i, 2) * h, 0.3 + hash(i, 5) * 0.9, colour, 0.25 + 0.6 * hash(i, 3));
            }
        });
        planets(time, canvas, &self.names);
    }
}

impl Scene for Storm {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        self.backdrop.lay(canvas, 1, |canvas| {
            canvas.paint(|x, y| {
                let thick = cloud(x * 8.0, y * 7.0) * (1.0 - y * 1.3).max(0.0);
                let sky = mix([0.05, 0.05, 0.17], [0.2, 0.17, 0.38], y * 1.2);
                mix(sky, [0.36, 0.37, 0.56], thick * 1.2 - 0.15)
            });
        });
        storm(time, canvas);
    }
}
scene!(Cubes, cubes);
scene!(/** A tree that grows, sways and grows again. */ Tree, tree);
scene!(Network, network);
scene!(Rings, rings);

fn size(canvas: &Canvas) -> (f32, f32) {
    (canvas.width as f32, canvas.height as f32)
}

fn planets(time: f32, canvas: &mut Canvas, names: &[Mask]) {
    let (w, h) = size(canvas);
    let (x, y) = (w / 2.0, h / 2.0);
    canvas.glow(x, y, h * 0.26, [1.0, 0.45, 0.05], 0.75);
    canvas.glow(x, y, h * 0.11, [1.0, 0.85, 0.35], 1.0);
    canvas.sphere_with(x, y, h * 0.052, (0.0, 0.0), |dx, dy| {
        mix([1.3, 0.75, 0.15], [1.35, 1.2, 0.6], cloud(dx * 4.0 + time * 0.3, dy * 4.0))
    });
    let looks: [(Rgb, Rgb, f32); 8] = [
        ([0.75, 0.7, 0.65], [0.45, 0.42, 0.4], 0.011),
        ([1.0, 0.82, 0.45], [0.85, 0.55, 0.2], 0.018),
        ([0.15, 0.45, 1.0], [0.2, 0.7, 0.3], 0.02),
        ([0.95, 0.42, 0.2], [0.6, 0.22, 0.1], 0.015),
        ([0.93, 0.8, 0.62], [0.68, 0.42, 0.28], 0.044),
        ([0.98, 0.87, 0.55], [0.78, 0.62, 0.35], 0.036),
        ([0.6, 0.93, 0.95], [0.4, 0.75, 0.85], 0.027),
        ([0.32, 0.45, 1.0], [0.18, 0.25, 0.7], 0.026),
    ];
    let reach = |i: usize| h * (0.115 + 0.112 * i as f32);
    let place = |angle: f32, far: f32| (x + angle.cos() * far, y + angle.sin() * far * 0.42);
    for i in 0..8 {
        for k in 0..220 {
            let (px, py) = place(k as f32 / 220.0 * TAU, reach(i));
            canvas.dot(px, py, 0.5, [0.45, 0.55, 0.9], 0.5);
        }
    }
    // Rubble between Mars and Jupiter.
    for i in 0..260 {
        let (px, py) = place(hash(i, 40) * TAU + time * 0.05, (reach(3) + reach(4)) / 2.0 + (hash(i, 41) - 0.5) * h * 0.045);
        canvas.dot(px, py, 0.4 + hash(i, 42), [0.6, 0.52, 0.45], 0.8);
    }
    for (i, (main, other, radius)) in looks.into_iter().enumerate() {
        let angle = hash(i as i32, 5) * TAU + time * 0.9 / (1.0 + i as f32).powf(1.3);
        let (px, py) = place(angle, reach(i));
        let radius = h * radius;
        for tail in 1..14 {
            let (tx, ty) = place(angle - tail as f32 * 0.022, reach(i));
            canvas.dot(tx, ty, radius * 0.28 * (1.0 - tail as f32 / 14.0), main, 0.35);
        }
        let light = (x - px, y - py);
        let ring = |canvas: &mut Canvas, from: i32| {
            for k in from..from + 60 {
                let a = k as f32 / 120.0 * TAU;
                for (far, shade) in [(1.65, [0.9, 0.78, 0.55]), (1.9, [0.65, 0.55, 0.42]), (2.1, [0.85, 0.75, 0.6])] {
                    canvas.dot(px + a.cos() * radius * far, py + a.sin() * radius * far * 0.34, 1.6, shade, 0.9);
                }
            }
        };
        if i == 5 {
            ring(canvas, 60);
        }
        canvas.glow(px, py, radius * 1.9, main, 0.3);
        canvas.sphere_with(px, py, radius, light, |dx, dy| match i {
            4 | 5 => mix(main, other, ((dy * 11.0 + cloud(dx * 3.0, dy * 8.0) * 3.0).sin() + 1.0) / 2.0),
            _ => mix(main, other, (cloud(dx * 3.0 + i as f32 * 7.0, dy * 3.0) - 0.42) * 6.0),
        });
        if i == 5 {
            ring(canvas, 0);
        }
        if let Some(name) = names.get(i) {
            let below = py + radius + 5.0;
            canvas.stamp(name, (px - name.width as f32 / 2.0) as i32, below as i32, [0.72, 0.78, 0.95]);
        }
    }
}

fn storm(time: f32, canvas: &mut Canvas) {
    const EVERY: f32 = 3.0;
    let (w, h) = size(canvas);
    let time_in = time + 2.6;
    let strike = (time_in / EVERY) as i32;
    let since = time_in - strike as f32 * EVERY;
    let flash = (1.0 - since * 2.2).max(0.0) * (0.55 + 0.45 * (since * 40.0).sin().abs());
    let from = w * (0.15 + 0.7 * hash(strike, 1));
    if flash > 0.0 {
        canvas.rect(0.0, 0.0, w, h, [0.6, 0.6, 0.95], flash * 0.3);
        canvas.glow(from, h * 0.08, h * 0.8, [0.85, 0.82, 1.0], flash * 0.9);
    }
    if since < 0.45 {
        let fade = 1.0 - since * 2.0;
        let mut at = (from, h * 0.06);
        let mut step = 0;
        while at.1 < h * 0.74 {
            step += 1;
            let next = (at.0 + (hash(strike, step) - 0.5) * w * 0.09, at.1 + h * 0.065);
            canvas.line(at, next, 7.0, [0.55, 0.45, 1.0], fade * 0.35);
            canvas.line(at, next, 2.4, [1.0; 3], fade);
            canvas.glow(next.0, next.1, 30.0, [0.65, 0.55, 1.0], fade * 0.6);
            if hash(step, strike) < 0.3 {
                let side = (next.0 + (hash(strike, step + 50) - 0.5) * w * 0.16, next.1 + h * 0.11);
                canvas.line(next, side, 1.2, [0.85, 0.85, 1.0], fade * 0.8);
            }
            at = next;
        }
    }
    // Moving cloud in front of the sky.
    for i in 0..45 {
        let x = (hash(i, 7) * w * 1.3 + time * (10.0 + hash(i, 6) * 16.0)).rem_euclid(w * 1.3) - w * 0.15;
        let y = h * 0.02 + hash(i, 8) * h * 0.12;
        let shade = mix([0.14, 0.14, 0.27], [0.75, 0.72, 0.95], flash * 0.7);
        canvas.glow(x, y, h * 0.16, shade, 0.75);
    }
    // The town, its windows, and the wet street.
    let street = h * 0.86;
    let mut x = 0.0;
    let mut i = 0;
    while x < w {
        i += 1;
        let wide = 34.0 + hash(i, 20) * 60.0;
        let top = street - h * (0.08 + 0.24 * hash(i, 21));
        let wall = mix([0.035, 0.035, 0.09], [0.2, 0.19, 0.34], flash);
        canvas.rect(x, top, wide - 3.0, street - top, wall, 1.0);
        for row in 0..((street - top) / 16.0) as i32 {
            for column in 0..((wide - 12.0) / 13.0) as i32 {
                if hash(i * 100 + row, column) > 0.68 {
                    let (wx, wy) = (x + 6.0 + column as f32 * 13.0, top + 7.0 + row as f32 * 16.0);
                    canvas.rect(wx, wy, 6.0, 8.0, [1.0, 0.8, 0.4], 0.9);
                    canvas.rect(wx, street * 2.0 - wy + 6.0, 6.0, 14.0, [1.0, 0.75, 0.35], 0.2);
                }
            }
        }
        x += wide;
    }
    canvas.rect(0.0, street, w, 2.0, [0.55, 0.6, 0.9], 0.6);
    for i in 0..420 {
        let near = hash(i, 10);
        let y = (hash(i, 9) * h + time * h * (1.0 + near)).rem_euclid(h);
        let x = (hash(i, 11) * w - y * 0.18).rem_euclid(w);
        canvas.line((x, y), (x - 3.0 - near * 4.0, y + 14.0 + near * 20.0), 0.3 + near * 0.6, [0.72, 0.82, 1.0], 0.25 + near * 0.45);
    }
    for i in 0..30 {
        let age = (time * 1.7 + hash(i, 30)).fract();
        let (x, y) = (hash(i, 31) * w, street + 8.0 + hash(i, 32) * (h - street - 10.0));
        canvas.ellipse(x, y, age * 18.0, age * 4.0, [0.6, 0.7, 1.0], (1.0 - age) * 0.3);
    }
}

fn cubes(time: f32, canvas: &mut Canvas) {
    let (w, h) = size(canvas);
    canvas.clear([0.02, 0.02, 0.05]);
    const SIDE: f32 = 34.0;
    let (half, quarter) = (SIDE, SIDE / 2.0);
    for row in 0..(h / quarter / 1.6) as i32 + 6 {
        for column in 0..(w / half / 2.0) as i32 + 2 {
            let x = column as f32 * half * 2.0 + if row % 2 == 0 { 0.0 } else { half };
            let far = (x - w / 2.0).hypot(row as f32 * quarter * 1.6 - h / 2.0);
            let lift = (far * 0.018 - time * 2.4).sin() * 18.0;
            let y = row as f32 * quarter * 1.6 - lift;
            let colour = rainbow(far / h * 0.35 + time * 0.03);
            // The top, then the two sides, each in its own shade.
            for k in 0..=half as i32 {
                let k = k as f32;
                let edge = quarter * (1.0 - (k / half));
                for (sign, shade) in [(-1.0, 0.55), (1.0, 0.35)] {
                    let px = x + sign * k;
                    canvas.rect(px, y - edge, 1.2, edge * 2.0, colour, 0.95);
                    canvas.rect(px, y + edge, 1.2, SIDE, colour.map(|c| c * shade), 1.0);
                }
            }
        }
    }
}

fn tree(time: f32, canvas: &mut Canvas) {
    const LIFE: f32 = 18.0;
    let (w, h) = size(canvas);
    let kind = (time / LIFE) as i32;
    let age = time % LIFE;
    let grown = (2.5 + age * 1.1).min(9.0);
    // Leaves turn and fall towards the end of each tree's life.
    let autumn = ((age - 9.0) / 4.0).clamp(0.0, 1.0);
    canvas.paint(|_, y| [0.16 + 0.5 * y * y, 0.2 + 0.4 * y, 0.45 + 0.3 * y]);
    canvas.glow(w * 0.82, h * 0.18, h * 0.22, [1.0, 0.9, 0.6], 0.9);
    canvas.dot(w * 0.82, h * 0.18, h * 0.06, [1.0, 0.96, 0.8], 1.0);
    canvas.ellipse(w / 2.0, h * 1.04, w * 0.7, h * 0.14, [0.2, 0.45, 0.18], 1.0);
    for i in 0..220 {
        let x = hash(i, 30) * w;
        let lean = (time * 2.0 - x * 0.01).sin() * 6.0;
        canvas.line((x, h), (x + lean, h * (0.9 + 0.07 * hash(i, 31))), 0.8, [0.16, 0.36, 0.1], 1.0);
    }
    let gust = (time * 0.8).sin() * 0.6 + (time * 2.3).sin() * 0.4;
    let mut branches = vec![(w / 2.0, h * 0.95, -FRAC_PI_2, h * 0.23, 0, 1)];
    let mut tips = Vec::new();
    while let Some((x, y, angle, long, depth, id)) = branches.pop() {
        let part = (grown - depth as f32).clamp(0.0, 1.0);
        if part <= 0.0 {
            continue;
        }
        let sway = (gust + (time * 1.7 + id as f32).sin() * 0.3) * 0.014 * depth as f32;
        let end = (x + (angle + sway).cos() * long * part, y + (angle + sway).sin() * long * part);
        canvas.line((x, y), end, (9.0 - depth as f32 * 1.2).max(0.7), [0.34, 0.2, 0.12], 1.0);
        if depth >= 7 {
            tips.push((end, part, id));
        } else {
            for (side, child) in [(-1.0, id * 2), (1.0, id * 2 + 1)] {
                let turn = angle + side * (0.28 + 0.34 * hash(child, kind));
                branches.push((end.0, end.1, turn, long * (0.68 + 0.14 * hash(kind, child)), depth + 1, child));
            }
        }
    }
    let spring = if kind % 2 == 0 { 0.3 } else { 0.9 };
    for (end, part, id) in tips {
        let colour = rainbow(spring + 0.07 * hash(id, kind) - (spring - 0.04) * autumn);
        let falls = autumn > hash(id, kind + 7);
        let dropped = if falls { (age - 9.0 - hash(id, kind + 7) * 4.0).max(0.0) } else { 0.0 };
        let x = end.0 + (dropped * 3.0 + id as f32).sin() * 22.0 * dropped.min(1.0) + dropped * 14.0;
        let y = (end.1 + dropped * h * 0.14).min(h * (0.92 + 0.06 * hash(id, 3)));
        canvas.dot(x, y, 7.0 * part, colour, 0.92);
        canvas.dot(x - 2.0, y - 2.0, 3.0 * part, colour.map(|c| c * 0.5 + 0.5), 0.6);
    }
}

fn network(time: f32, canvas: &mut Canvas) {
    let (w, h) = size(canvas);
    canvas.clear([0.01, 0.02, 0.06]);
    let points: Vec<(f32, f32)> = (0..80)
        .map(|i| {
            let x = hash(i, 1) * w + time * (hash(i, 2) - 0.5) * 50.0;
            let y = hash(i, 3) * h + time * (hash(i, 4) - 0.5) * 40.0;
            (x.rem_euclid(w), y.rem_euclid(h))
        })
        .collect();
    let near = h * 0.24;
    for (i, &a) in points.iter().enumerate() {
        for &b in &points[i + 1..] {
            let apart = (a.0 - b.0).hypot(a.1 - b.1);
            if apart < near {
                canvas.line(a, b, 0.5, [0.3, 0.7, 1.0], 1.0 - apart / near);
            }
        }
        canvas.glow(a.0, a.1, 11.0, rainbow(0.55 + 0.1 * hash(i as i32, 5)), 0.9);
        canvas.dot(a.0, a.1, 2.5, [1.0; 3], 1.0);
    }
}

fn rings(time: f32, canvas: &mut Canvas) {
    let (w, h) = size(canvas);
    canvas.clear([0.0; 3]);
    for ring in 1..=12 {
        let radius = h * 0.038 * ring as f32;
        let turn = time * (0.25 + 0.07 * ring as f32) * if ring % 2 == 0 { -1.0 } else { 1.0 };
        let colour = rainbow(ring as f32 * 0.07 + time * 0.03);
        // Three arcs on each ring, with gaps between.
        let steps = (radius * 2.0) as i32;
        for k in 0..steps {
            let along = k as f32 / steps as f32;
            if (along * 3.0).fract() < 0.68 {
                let (sin, cos) = (along * TAU + turn).sin_cos();
                canvas.dot(w / 2.0 + cos * radius, h / 2.0 + sin * radius, h * 0.008, colour, 1.0);
            }
        }
    }
}

/// Characters drawn once and then moved about.
fn masks(characters: impl Iterator<Item = char>, size: f32) -> Vec<Mask> {
    let Some(font) = mono_font() else { return Vec::new() };
    characters.map(|c| text(font, &c.to_string(), size)).collect()
}

/// Characters spiralling into the middle.
#[derive(Default)]
pub struct Vortex {
    /// Small, middling and large, so that near ones look near.
    masks: Vec<Vec<Mask>>,
    backdrop: Backdrop,
}

impl Scene for Vortex {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.masks = [16.0, 26.0, 40.0].map(|size| masks("@#$%&*+=?!<>{}[]01".chars(), size)).into();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let (w, h) = size(canvas);
        if self.masks.iter().any(Vec::is_empty) || self.masks.is_empty() {
            canvas.clear([0.05, 0.0, 0.1]);
            return;
        }
        self.backdrop.lay(canvas, 1, |canvas| {
            canvas.paint(|x, y| {
                let far = ((x - 0.5) * 1.78).hypot(y - 0.5);
                let haze = cloud(x * 6.0, y * 4.0);
                mix([0.22, 0.05, 0.38], [0.0, 0.01, 0.06], far * 1.2 + 0.4 - haze * 0.7)
            });
        });
        let reach = w.hypot(h) / 2.0;
        canvas.glow(w / 2.0, h / 2.0, h * 0.34, [0.55, 0.25, 1.0], 0.8);
        canvas.glow(w / 2.0, h / 2.0, h * 0.1, [1.0, 0.95, 1.0], 0.95);
        for i in 0..330 {
            let out = (hash(i, 1) - time * 0.07).rem_euclid(1.0);
            let angle = (i % 5) as f32 * TAU / 5.0 + out * 9.0 + time * 0.5 + hash(i, 2) * 0.35;
            let step = usize::from(out > 0.3) + usize::from(out > 0.65);
            let set = &self.masks[step];
            let mask = &set[i as usize % set.len()];
            let at = |angle: f32, out: f32| {
                (w / 2.0 + angle.cos() * out * reach, h / 2.0 + angle.sin() * out * reach)
            };
            let colour = mix(rainbow(0.55 + out * 0.5 + time * 0.04), [1.0; 3], (0.35 - out).max(0.0) * 2.0);
            let (x, y) = at(angle, out);
            canvas.line(at(angle - 0.12, out + 0.012), (x, y), 1.0, colour, 0.28);
            let fade = (out * 6.0).min(1.0);
            let (x, y) = (x - mask.width as f32 / 2.0, y - mask.height as f32 / 2.0);
            canvas.stamp(mask, x as i32, y as i32, colour.map(|c| c * fade));
        }
    }
}

const PROGRAM: &str = "fn main() {
    let mut night = Night::new();
    while night.is_quiet() {
        let star = night.pick_a_star();
        star.shine(0.8);
        if star.falls() {
            wish(\"a bug free morning\");
        }
        sleep(Duration::from_secs(1));
    }
    println!(\"good morning\");
}";

/// What colour a word of the program is.
fn ink(word: &str) -> Rgb {
    match word {
        "fn" | "let" | "mut" | "while" | "if" => [0.78, 0.57, 0.98],
        "Night" | "Duration" | "new" | "from_secs" => [1.0, 0.8, 0.4],
        "pick_a_star" | "shine" | "falls" | "is_quiet" | "wish" | "sleep" | "main" | "println" => [0.4, 0.72, 1.0],
        _ if word.starts_with(|c: char| c.is_ascii_digit()) => [1.0, 0.58, 0.4],
        _ if word.chars().all(|c| c.is_alphanumeric() || c == '_') => [0.9, 0.93, 1.0],
        _ => [0.54, 0.86, 0.95],
    }
}

/// The colour of every character of the program.
fn inks() -> Vec<Rgb> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut colours = Vec::new();
    let mut quoted = false;
    let mut rest = PROGRAM;
    while let Some(first) = rest.chars().next() {
        let long = if word(first) { rest.find(|c| !word(c)).unwrap_or(rest.len()) } else { 1 };
        let (piece, after) = rest.split_at(long);
        let text = quoted || first == '"';
        quoted ^= first == '"';
        colours.extend(std::iter::repeat_n(if text { [0.65, 0.9, 0.55] } else { ink(piece) }, long));
        rest = after;
    }
    colours
}

/// A short program typing itself, over and over.
#[derive(Default)]
pub struct Typing {
    /// Every printable character, from the space on.
    masks: Vec<Mask>,
    numbers: Vec<Mask>,
    inks: Vec<Rgb>,
    backdrop: Backdrop,
}

const LINE: f32 = 31.0;
const ADVANCE: f32 = 16.0;

impl Scene for Typing {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.masks = masks((32..127u8).map(char::from), 25.0);
        self.numbers = mono_font()
            .map(|f| (1..=20).map(|n| text(f, &format!("{n:>2}"), 20.0)).collect())
            .unwrap_or_default();
        self.inks = inks();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let (w, h) = size(canvas);
        let wide = 800f32.min(w * 0.96);
        let (left, top) = ((w - wide) / 2.0, h * 0.05);
        let tall = h * 0.9;
        self.backdrop.lay(canvas, 1, |canvas| {
            canvas.paint(|x, y| mix([0.33, 0.14, 0.52], [0.04, 0.3, 0.45], (x + y) / 2.0));
            canvas.shadow(w / 2.0, h / 2.0 + 18.0, wide * 0.62, tall * 0.62, 0.6);
            canvas.rect(left, top, wide, tall, [0.075, 0.085, 0.14], 1.0);
            canvas.rect(left, top, wide, 34.0, [0.14, 0.15, 0.23], 1.0);
            for (i, colour) in [[1.0, 0.37, 0.34], [1.0, 0.74, 0.18], [0.16, 0.79, 0.25]].into_iter().enumerate() {
                canvas.dot(left + 22.0 + i as f32 * 24.0, top + 17.0, 7.0, colour, 1.0);
            }
            canvas.rect(left, top + tall - 24.0, wide, 24.0, [0.4, 0.3, 0.85], 1.0);
        });
        if self.masks.is_empty() {
            return;
        }
        let typed = (time * 16.0) as usize % (PROGRAM.len() + 90);
        let start = left + 70.0;
        let (mut column, mut row) = (0, 0);
        let y = |row: i32| top + 48.0 + row as f32 * LINE;
        for (character, &colour) in PROGRAM.chars().take(typed).zip(&self.inks) {
            if character == '\n' {
                (column, row) = (0, row + 1);
                continue;
            }
            let at = (character as usize).saturating_sub(32).min(self.masks.len() - 1);
            // Every character gets the same room, as in an editor.
            let x = start + column as f32 * ADVANCE;
            canvas.stamp(&self.masks[at], x as i32, y(row) as i32, colour);
            column += 1;
        }
        canvas.rect(left + 4.0, y(row), wide - 8.0, LINE, [1.0; 3], 0.06);
        for (i, number) in self.numbers.iter().take(row as usize + 1).enumerate() {
            canvas.stamp(number, (left + 20.0) as i32, y(i as i32) as i32 + 4, [0.4, 0.45, 0.65]);
        }
        if (time * 2.0) as i32 % 2 == 0 {
            canvas.rect(start + column as f32 * ADVANCE + 2.0, y(row) + 3.0, 3.0, 26.0, [1.0, 0.8, 0.3], 1.0);
        }
    }
}
