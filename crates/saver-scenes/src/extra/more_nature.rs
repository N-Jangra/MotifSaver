//! Ten more outdoor scenes, built up in layers.

use crate::anim::size;
use crate::art::{cloud, mix, noise, Backdrop};
use crate::draw::Rgb;
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

type Point = (f32, f32);

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A filled shape with softened edges.
fn fill(canvas: &mut Canvas, corners: &[Point], colour: Rgb, alpha: f32) {
    let top = corners.iter().map(|c| c.1).fold(f32::MAX, f32::min).max(0.0);
    let bottom = corners.iter().map(|c| c.1).fold(f32::MIN, f32::max).min(canvas.height as f32);
    let mut crossings = Vec::with_capacity(8);
    for row in top as i32..bottom.ceil() as i32 {
        crossings.clear();
        let y = row as f32 + 0.5;
        for (i, &a) in corners.iter().enumerate() {
            let b = corners[(i + 1) % corners.len()];
            if (a.1 <= y) != (b.1 <= y) {
                crossings.push(a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0));
            }
        }
        crossings.sort_by(f32::total_cmp);
        for &[from, to] in crossings.as_chunks::<2>().0 {
            let (from, to) = (from.max(-1.0), to.min(canvas.width as f32 + 1.0));
            for px in from.floor() as i32..to.ceil() as i32 {
                let cover = (to.min(px as f32 + 1.0) - from.max(px as f32)).clamp(0.0, 1.0);
                canvas.blend(px, row, colour, alpha * cover);
            }
        }
    }
}

/// A stroke along the points, its half width going from `thick` to `thin`.
fn taper(canvas: &mut Canvas, points: &[Point], thick: f32, thin: f32, colour: Rgb, alpha: f32) {
    let last = points.len() - 1;
    let mut left = Vec::with_capacity(points.len() * 2);
    let mut right = Vec::with_capacity(points.len());
    for (i, &p) in points.iter().enumerate() {
        let (a, b) = (points[i.saturating_sub(1)], points[(i + 1).min(last)]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = dx.hypot(dy).max(0.001);
        let wide = thick + (thin - thick) * i as f32 / last.max(1) as f32;
        left.push((p.0 - dy / long * wide, p.1 + dx / long * wide));
        right.push((p.0 + dy / long * wide, p.1 - dx / long * wide));
    }
    left.extend(right.into_iter().rev());
    fill(canvas, &left, colour, alpha);
}

fn curve(a: Point, bend: Point, b: Point) -> [Point; 13] {
    std::array::from_fn(|i| {
        let t = i as f32 / 12.0;
        let u = 1.0 - t;
        (u * u * a.0 + 2.0 * u * t * bend.0 + t * t * b.0, u * u * a.1 + 2.0 * u * t * bend.1 + t * t * b.1)
    })
}

/// A pointed leaf from `from`, `long` pixels towards `angle`.
fn blade(canvas: &mut Canvas, from: Point, angle: f32, long: f32, wide: f32, colour: Rgb, alpha: f32) {
    let (s, c) = angle.sin_cos();
    let at = |u: f32, v: f32| (from.0 + c * u * long - s * v * wide, from.1 + s * u * long + c * v * wide);
    fill(canvas, &[at(0.0, 0.0), at(0.2, 0.8), at(0.45, 1.0), at(0.75, 0.6), at(1.0, 0.0), at(0.75, -0.6), at(0.45, -1.0), at(0.2, -0.8)], colour, alpha);
}

/// An ellipse with soft edges, turned by `angle`.
fn oval(canvas: &mut Canvas, x: f32, y: f32, wide: f32, tall: f32, angle: f32, colour: Rgb, alpha: f32) {
    let (s, c) = angle.sin_cos();
    let points: [Point; 28] = std::array::from_fn(|i| {
        let (v, u) = (i as f32 / 28.0 * TAU).sin_cos();
        (x + u * wide * c - v * tall * s, y + u * wide * s + v * tall * c)
    });
    fill(canvas, &points, colour, alpha);
}

/// A thin elliptical line, as a ripple makes.
fn ripple(canvas: &mut Canvas, x: f32, y: f32, wide: f32, flat: f32, colour: Rgb, alpha: f32) {
    let steps = ((wide * 3.5) as i32).clamp(12, 240);
    for i in 0..steps {
        let a = i as f32 / steps as f32 * TAU;
        canvas.dot(x + a.cos() * wide, y + a.sin() * wide * flat, 0.5, colour, alpha);
    }
}

/// A sky through three colours, down to `foot` of the height.
fn heavens(canvas: &mut Canvas, top: Rgb, middle: Rgb, low: Rgb, foot: f32) {
    canvas.paint(|_, y| {
        let t = y / foot;
        if t < 0.55 { mix(top, middle, t / 0.55) } else { mix(middle, low, (t - 0.55) / 0.45) }
    });
}

/// A range of hills: ragged along the top, paler towards its foot.
#[allow(clippy::too_many_arguments)]
fn ridge(canvas: &mut Canvas, base: f32, rise: f32, grain: f32, shift: f32, seed: f32, top: Rgb, foot: Rgb, bottom: f32) {
    let (w, h) = size(canvas);
    for px in 0..w as i32 {
        let x = (px as f32 + shift) / (h * grain);
        let y = base - rise * (cloud(x + seed, seed) * 1.7 - 0.35) - noise(x * 17.0, seed) * rise * 0.05;
        let first = y.floor() as i32;
        for py in first.max(0)..(bottom.min(h)) as i32 {
            let cover = (py as f32 + 1.0 - y).clamp(0.0, 1.0);
            canvas.blend(px, py, mix(top, foot, (py as f32 - y) / (rise * 1.1)), cover);
        }
    }
}

/// A drifting bank of mist centred on the row `y`.
fn mist(canvas: &mut Canvas, y: f32, tall: f32, shift: f32, colour: Rgb, strength: f32) {
    let (w, h) = size(canvas);
    for px in 0..w as i32 {
        let x = (px as f32 + shift) / h;
        let thick = cloud(x * 3.0, y / h * 9.0);
        let middle = y + (noise(x * 2.0, 4.0) - 0.5) * tall;
        for py in (middle - tall).max(0.0) as i32..(middle + tall).min(h) as i32 {
            let near = 1.0 - ((py as f32 - middle) / tall).abs();
            canvas.blend(px, py, colour, smooth(near) * thick * strength);
        }
    }
}

/// Turns everything below `level` into rippled water mirroring what is above.
fn mirror(canvas: &mut Canvas, level: usize, time: f32, tint: Rgb, clear: f32) {
    let (width, height) = (canvas.width as usize, canvas.height as usize);
    let tint = tint.map(|v| v * 255.0);
    for y in level..height {
        let depth = (y - level) as f32 / (height - level).max(1) as f32;
        let k = y as f32 / height as f32 * 540.0;
        let sway = (k * 0.19 - time * 1.7).sin() * (0.6 + depth * 4.0) + (k * 0.47 + time * 1.1).sin() * depth * 3.0;
        let lift = ((k * 0.11 + time * 0.9).sin() * depth * 5.0) as isize;
        let from = (level as isize - 1 - (y - level) as isize + lift).clamp(0, level as isize - 1) as usize;
        let keep = clear * (1.0 - depth * 0.55);
        for x in 0..width {
            let at = x as f32 + sway + (x as f32 * 0.045 + k * 0.31 + time).sin() * depth * 2.0;
            let at = at.clamp(0.0, (width - 1) as f32);
            let (first, part) = (at as usize, at.fract());
            let second = (first + 1).min(width - 1);
            for c in 0..3 {
                let a = f32::from(canvas.pixels[(from * width + first) * 4 + c]);
                let b = f32::from(canvas.pixels[(from * width + second) * 4 + c]);
                let value = a + (b - a) * part;
                canvas.pixels[(y * width + x) * 4 + c] = (tint[c] + (value - tint[c]) * keep) as u8;
            }
        }
    }
}

fn stars(canvas: &mut Canvas, time: f32, many: i32, depth: f32) {
    let (w, h) = size(canvas);
    for i in 0..many {
        let twinkle = 0.6 + 0.35 * (time * (0.6 + hash(i, 3)) + i as f32).sin();
        let radius = 0.25 + hash(i, 4).powi(4) * 1.2;
        canvas.dot(hash(i, 1) * w, hash(i, 2) * h * depth, radius, [0.88, 0.92, 1.0], twinkle);
    }
}

/// Where a koi is at `t`: a wandering loop about the pond.
fn swim(i: i32, t: f32, w: f32, h: f32) -> Point {
    let way = if i % 2 == 0 { 1.0 } else { -1.0 };
    let a = t * way * (0.17 + 0.05 * hash(i, 11)) + i as f32 * 2.4;
    let reach = 0.22 + 0.17 * hash(i, 12);
    (
        w * (0.5 + 0.2 * (hash(i, 13) - 0.5)) + a.cos() * w * reach + (a * 2.3 + i as f32).sin() * h * 0.07,
        h * (0.5 + 0.2 * (hash(i, 14) - 0.5)) + a.sin() * h * (reach + 0.02) + (a * 3.1).cos() * h * 0.05,
    )
}

pub(crate) fn koi_pond(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|x, y| {
            let deep = (x - 0.5).hypot(y - 0.5) * 1.4;
            let murk = cloud(x * w / h * 5.0, y * 5.0) - 0.5;
            mix([0.02, 0.17, 0.2], [0.07, 0.3, 0.26], deep + murk * 0.8)
        });
        for i in 0..150 {
            let (x, y) = (hash(i, 1) * w, hash(i, 2) * h);
            if ((x / w - 0.5).hypot(y / h - 0.5)) < 0.33 {
                continue;
            }
            let big = h * (0.008 + 0.026 * hash(i, 3));
            let tone = mix([0.12, 0.24, 0.21], [0.3, 0.33, 0.25], hash(i, 4));
            oval(canvas, x, y, big * 1.3, big, hash(i, 5) * 3.0, tone, 0.45);
        }
        canvas.vignette(0.5);
    });
    let fish = |canvas: &mut Canvas, i: i32, shadow: bool| {
        let long = h * (0.17 + 0.07 * hash(i, 15));
        // The body follows the path the head has taken.
        let (a, b) = (swim(i, time, w, h), swim(i, time - 0.4, w, h));
        let speed = ((a.0 - b.0).hypot(a.1 - b.1) / 0.4).max(h * 0.02);
        let mut spine: [Point; 14] = std::array::from_fn(|k| swim(i, time - k as f32 / 13.0 * long / speed, w, h));
        let bare = spine;
        for k in 1..14 {
            let (p, q) = (bare[k - 1], bare[k]);
            let (dx, dy) = (q.0 - p.0, q.1 - p.1);
            let d = dx.hypot(dy).max(0.001);
            let wag = (time * 4.2 - k as f32 * 0.55 + i as f32).sin() * (k as f32 / 13.0).powi(2) * long * 0.085;
            spine[k] = (q.0 - dy / d * wag, q.1 + dx / d * wag);
        }
        if shadow {
            for p in &mut spine {
                *p = (p.0 + h * 0.035, p.1 + h * 0.05);
            }
        }
        let heading = (spine[0].1 - spine[2].1).atan2(spine[0].0 - spine[2].0);
        let tail = (spine[13].1 - spine[11].1).atan2(spine[13].0 - spine[11].0);
        let kinds: [(Rgb, Rgb); 4] = [
            ([0.96, 0.94, 0.9], [0.93, 0.3, 0.08]),
            ([0.98, 0.55, 0.1], [0.99, 0.78, 0.3]),
            ([0.95, 0.93, 0.88], [0.08, 0.08, 0.1]),
            ([0.9, 0.22, 0.08], [0.98, 0.93, 0.85]),
        ];
        let (skin, patch) = kinds[i.rem_euclid(4) as usize];
        let (skin, patch, fin, alpha) = if shadow {
            ([0.0; 3], [0.0; 3], [0.0; 3], 0.22)
        } else {
            (skin, patch, mix(skin, [0.8, 0.9, 0.9], 0.2), 1.0)
        };
        let fade = if shadow { alpha } else { 0.7 };
        for side in [-1.0, 1.0] {
            let paddle = 0.25 * (time * 2.6 + i as f32).sin();
            blade(canvas, spine[3], heading + side * (2.15 + paddle), long * 0.24, long * 0.055, fin, fade);
            blade(canvas, spine[8], heading + side * 2.55, long * 0.12, long * 0.028, fin, fade);
            blade(canvas, spine[12], tail + side * 0.42, long * 0.3, long * 0.05, fin, fade);
        }
        // Half widths from nose to tail.
        const WIDE: [f32; 14] = [0.035, 0.078, 0.098, 0.108, 0.11, 0.107, 0.098, 0.086, 0.072, 0.057, 0.043, 0.031, 0.022, 0.016];
        let outline = |canvas: &mut Canvas, scale: f32, from: usize, to: usize, colour: Rgb, alpha: f32| {
            let mut left = vec![];
            let mut right = vec![];
            for k in from..=to {
                let (p, q) = (spine[k.saturating_sub(1)], spine[(k + 1).min(13)]);
                let (dx, dy) = (q.0 - p.0, q.1 - p.1);
                let d = dx.hypot(dy).max(0.001);
                let wide = WIDE[k] * long * scale;
                left.push((spine[k].0 - dy / d * wide, spine[k].1 + dx / d * wide));
                right.push((spine[k].0 + dy / d * wide, spine[k].1 - dx / d * wide));
            }
            left.extend(right.into_iter().rev());
            fill(canvas, &left, colour, alpha);
        };
        oval(canvas, spine[0].0, spine[0].1, long * 0.05, long * 0.045, heading, skin, alpha);
        outline(canvas, 1.0, 0, 13, skin, alpha);
        if shadow {
            return;
        }
        for spot in 0..3 {
            let k = 1 + spot * 4 + (hash(i, 20 + spot) * 2.0) as i32;
            let p = spine[k as usize];
            let big = long * (0.05 + 0.035 * hash(i, 30 + spot));
            oval(canvas, p.0, p.1, big * 1.3, big * 0.85, heading + hash(i, 40 + spot) - 0.5, patch, 0.95);
        }
        outline(canvas, 0.3, 1, 10, [1.0; 3], 0.16);
        for side in [-1.0f32, 1.0] {
            let (x, y) = (spine[1].0 - heading.sin() * side * long * 0.045, spine[1].1 + heading.cos() * side * long * 0.045);
            canvas.dot(x, y, long * 0.013, [0.03; 3], 1.0);
        }
    };
    for i in 0..7 {
        fish(canvas, i, true);
    }
    for i in 0..7 {
        fish(canvas, i, false);
    }
    // Rings where drops and insects touch the surface.
    for n in 0..4 {
        let turn = time / 4.5 + n as f32 * 0.29;
        let (age, cycle) = (turn.rem_euclid(1.0), turn.floor() as i32);
        let (x, y) = (w * (0.15 + 0.7 * hash(cycle, n + 50)), h * (0.15 + 0.7 * hash(cycle, n + 60)));
        for ring in 0..3 {
            let a = age - ring as f32 * 0.1;
            if a > 0.0 {
                ripple(canvas, x, y, a * h * 0.17, 0.92, [0.75, 0.95, 0.95], (1.0 - age).powi(2) * 0.55);
            }
        }
    }
    for (i, &(px, py, big)) in [(0.08, 0.14, 0.11), (0.17, 0.27, 0.065), (0.93, 0.78, 0.13), (0.84, 0.92, 0.08), (0.9, 0.12, 0.07), (0.07, 0.88, 0.09)].iter().enumerate() {
        let k = i as f32;
        let (x, y) = (w * px + (time * 0.23 + k).sin() * h * 0.012, h * py + (time * 0.19 + k * 2.0).cos() * h * 0.01);
        let big = h * big;
        let turn = k * 1.7 + (time * 0.12 + k).sin() * 0.15;
        let pad = |dx: f32, dy: f32, scale: f32| -> Vec<Point> {
            let mut points = vec![(x + dx, y + dy)];
            points.extend((0..=36).map(|n| {
                let a = turn + 0.22 + n as f32 / 36.0 * (TAU - 0.44);
                (x + dx + a.cos() * big * scale, y + dy + a.sin() * big * scale)
            }));
            points
        };
        fill(canvas, &pad(h * 0.02, h * 0.03, 1.0), [0.0; 3], 0.3);
        fill(canvas, &pad(0.0, 0.0, 1.0), [0.14, 0.42, 0.2], 1.0);
        fill(canvas, &pad(0.0, 0.0, 0.9), [0.2, 0.52, 0.24], 1.0);
        for v in 0..8 {
            let a = turn + 0.6 + v as f32 * 0.72;
            canvas.line((x, y), (x + a.cos() * big * 0.8, y + a.sin() * big * 0.8), 0.6, [0.42, 0.68, 0.32], 0.6);
        }
        if i == 0 || i == 2 {
            for (ring, long, colour) in [(9, 0.62, [0.95, 0.6, 0.72]), (7, 0.46, [1.0, 0.78, 0.85]), (5, 0.28, [1.0, 0.93, 0.95])] {
                for p in 0..ring {
                    let a = p as f32 / ring as f32 * TAU + long * 7.0;
                    blade(canvas, (x, y), a, big * long, big * long * 0.24, colour, 1.0);
                }
            }
            canvas.sphere(x, y, big * 0.09, [1.0, 0.78, 0.2], (-1.0, -1.0));
        }
    }
}

pub(crate) fn moonlit_lake(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    let level = (h * 0.62) as usize;
    let shore = level as f32;
    back.lay(canvas, 1, |canvas| {
        heavens(canvas, [0.015, 0.03, 0.11], [0.07, 0.13, 0.3], [0.3, 0.38, 0.55], 0.62);
        let (mx, my) = (w * 0.68, h * 0.2);
        canvas.glow(mx, my, h * 0.42, [0.55, 0.65, 0.9], 0.45);
        canvas.glow(mx, my, h * 0.13, [0.9, 0.93, 1.0], 0.5);
        canvas.dot(mx, my, h * 0.062, [0.97, 0.96, 0.9], 1.0);
        for (dx, dy, r) in [(-0.35, -0.2, 0.22), (0.25, 0.3, 0.28), (0.3, -0.38, 0.13), (-0.2, 0.42, 0.11)] {
            canvas.dot(mx + dx * h * 0.062, my + dy * h * 0.062, r * h * 0.062, [0.76, 0.78, 0.8], 0.55);
        }
        ridge(canvas, h * 0.56, h * 0.25, 0.42, 0.0, 3.0, [0.16, 0.23, 0.42], [0.32, 0.41, 0.6], shore);
        ridge(canvas, h * 0.6, h * 0.15, 0.3, 70.0, 11.0, [0.07, 0.12, 0.24], [0.17, 0.25, 0.41], shore);
        for i in 0..170 {
            let x = hash(i, 5) * w;
            // Taller towards the sides, leaving the middle open.
            let side = (x / w - 0.5).abs() * 2.0;
            let tall = h * (0.018 + 0.1 * side * side) * (0.55 + 0.6 * hash(i, 6));
            for tier in 0..4 {
                let t = tier as f32 / 4.0;
                let half = tall * 0.24 * (1.0 - t * 0.7);
                let y = shore - tall * t;
                fill(canvas, &[(x - half, y), (x, y - tall * 0.42), (x + half, y)], [0.025, 0.055, 0.11], 1.0);
            }
        }
    });
    stars(canvas, time, 190, 0.34);
    mist(canvas, shore - h * 0.035, h * 0.05, time * h * 0.012, [0.55, 0.65, 0.82], 0.55);
    mirror(canvas, level, time, [0.02, 0.06, 0.15], 0.82);
    // The moon's path on the water.
    for i in 0..170 {
        let depth = hash(i, 21);
        let flash = (time * (1.2 + hash(i, 22)) + i as f32 * 1.7).sin().max(0.0).powi(3);
        let x = w * 0.68 + (hash(i, 23) - 0.5) * h * (0.06 + depth * 0.34) + (time * 0.6 + i as f32).sin() * h * 0.008;
        let y = shore + depth * (h - shore) + 2.0;
        let long = h * (0.006 + depth * 0.025) * flash;
        canvas.line((x - long, y), (x + long, y), 0.4 + depth, [0.9, 0.93, 1.0], flash * 0.85);
    }
    mist(canvas, shore + h * 0.04, h * 0.045, -time * h * 0.018, [0.5, 0.62, 0.82], 0.35);
    // A rower's lantern crossing slowly.
    let x = (time * h * 0.014 + w * 0.2).rem_euclid(w + h * 0.4) - h * 0.2;
    let y = h * 0.74 + (time * 1.1).sin() * h * 0.003;
    let dark = [0.015, 0.025, 0.05];
    fill(canvas, &[(x - h * 0.1, y - h * 0.016), (x + h * 0.105, y - h * 0.022), (x + h * 0.07, y + h * 0.014), (x - h * 0.07, y + h * 0.014)], dark, 1.0);
    taper(canvas, &[(x - h * 0.02, y - h * 0.012), (x - h * 0.028, y - h * 0.062)], h * 0.016, h * 0.011, dark, 1.0);
    canvas.dot(x - h * 0.027, y - h * 0.076, h * 0.012, dark, 1.0);
    let row = (time * 1.6).sin();
    canvas.line((x - h * 0.025, y - h * 0.045), (x - h * 0.08 - row * h * 0.03, y + h * 0.02), 1.0, dark, 1.0);
    canvas.line((x + h * 0.06, y - h * 0.02), (x + h * 0.075, y - h * 0.07), 1.2, dark, 1.0);
    let flame = 0.9 + 0.1 * (time * 7.0).sin() * (time * 3.3).cos();
    canvas.glow(x + h * 0.075, y - h * 0.07, h * 0.1 * flame, [1.0, 0.65, 0.25], 0.75);
    canvas.dot(x + h * 0.075, y - h * 0.07, h * 0.008, [1.0, 0.9, 0.6], 1.0);
    for k in 0..12 {
        let k = k as f32;
        let y = h * 0.775 + k * h * 0.012;
        let at = x + h * 0.075 + (time * 2.2 + k).sin() * h * 0.006;
        canvas.line((at - h * 0.008, y), (at + h * 0.008, y), 0.8, [1.0, 0.68, 0.3], 0.55 * (1.0 - k / 12.0));
    }
    // Reeds at the near bank.
    for i in 0..110 {
        let side = if i % 2 == 0 { hash(i, 31).powi(2) * 0.24 } else { 1.0 - hash(i, 31).powi(2) * 0.2 };
        let x = side * w;
        let tall = h * (0.06 + 0.17 * hash(i, 32));
        let sway = (time * 0.9 + side * 9.0 + hash(i, 33)).sin() * h * 0.012;
        let tip = (x + sway + (hash(i, 34) - 0.5) * h * 0.06, h - tall);
        let stem = curve((x, h + 4.0), (x, h - tall * 0.6), tip);
        taper(canvas, &stem, h * 0.005, 0.3, [0.008, 0.02, 0.035], 1.0);
        if i % 9 == 0 {
            taper(canvas, &[(tip.0, tip.1 + h * 0.035), tip], h * 0.007, h * 0.006, [0.02, 0.025, 0.035], 1.0);
        }
    }
    for i in 0..14 {
        let k = i as f32;
        let x = if i % 2 == 0 { w * 0.13 } else { w * 0.89 } + (time * 0.31 + k * 2.0).sin() * h * 0.12;
        let y = h * 0.85 + (time * 0.43 + k).cos() * h * 0.07;
        let shine = (time * 1.4 + k * 2.3).sin().max(0.0);
        canvas.glow(x, y, h * 0.018, [0.85, 1.0, 0.45], shine);
    }
}

pub(crate) fn misty_peaks(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        heavens(canvas, [0.22, 0.29, 0.52], [0.79, 0.56, 0.62], [1.0, 0.82, 0.6], 0.55);
        let (x, y) = (w * 0.64, h * 0.34);
        canvas.glow(x, y, h * 0.6, [1.0, 0.72, 0.45], 0.6);
        canvas.glow(x, y, h * 0.2, [1.0, 0.92, 0.7], 0.8);
        canvas.dot(x, y, h * 0.065, [1.0, 0.95, 0.8], 1.0);
    });
    // Long thin clouds.
    for i in 0..9 {
        let x = (hash(i, 1) * w + time * h * 0.008 * (0.5 + hash(i, 2))).rem_euclid(w + h * 0.8) - h * 0.4;
        let y = h * (0.07 + 0.26 * hash(i, 3));
        for k in 0..3 {
            let k = k as f32;
            oval(canvas, x + k * h * 0.07, y + (k - 1.0).abs() * h * 0.006, h * (0.14 - 0.02 * k), h * 0.008, 0.0, [1.0, 0.8, 0.72], 0.28);
        }
    }
    let haze = [0.96, 0.76, 0.66];
    let deep = [0.06, 0.11, 0.17];
    for layer in 0..5 {
        let near = layer as f32 / 4.0;
        let base = h * (0.54 + 0.11 * layer as f32);
        let colour = mix([0.66, 0.52, 0.66], deep, smooth(near * 0.95 + 0.05));
        let foot = mix(colour, haze, 0.55 * (1.0 - near * 0.7));
        // The camera drifts, so nearer ranges slide by faster.
        let shift = time * h * 0.003 * (1.0 + layer as f32 * 1.6);
        ridge(canvas, base, h * (0.27 - 0.03 * layer as f32), 0.34 - near * 0.13, shift, 7.0 + layer as f32 * 13.0, colour, foot, h);
        if layer < 4 {
            mist(canvas, base + h * 0.035, h * 0.075, time * h * (0.014 + 0.008 * layer as f32), mix(haze, [0.93, 0.86, 0.9], near), 0.95 - near * 0.3);
        }
        if layer == 1 {
            // An eagle wheeling between the ranges.
            let a = time * 0.21;
            let (x, y) = (w * 0.36 + a.cos() * h * 0.3, h * 0.32 + a.sin() * h * 0.07);
            let big = h * (0.045 + 0.008 * a.sin());
            let beat = (time * 2.4).sin() * smooth((time * 0.5).sin() * 2.0);
            let tilt = -a.sin() * 0.2;
            for side in [-1.0, 1.0] {
                let elbow = (x + side * big * 0.55, y - big * (0.18 + 0.2 * beat) + side * tilt * big);
                let tip = (x + side * big * 1.25, y - big * (0.08 + 0.55 * beat) + side * tilt * big * 2.0);
                taper(canvas, &curve((x, y), elbow, tip), big * 0.13, 0.4, [0.12, 0.1, 0.18], 1.0);
            }
            oval(canvas, x, y + big * 0.04, big * 0.1, big * 0.18, 0.0, [0.12, 0.1, 0.18], 1.0);
        }
    }
    // Pines along the nearest crest.
    for i in 0..60 {
        let shift = time * h * 0.024;
        let span = w + h * 0.3;
        let x = (hash(i, 8) * span - shift).rem_euclid(span) - h * 0.15;
        let tall = h * (0.05 + 0.09 * hash(i, 9));
        let foot = h * (0.99 + 0.03 * hash(i, 10));
        let dark = [0.025, 0.055, 0.09];
        for tier in 0..5 {
            let t = tier as f32 / 5.0;
            let half = tall * 0.26 * (1.0 - t * 0.75);
            let y = foot - tall * t;
            fill(canvas, &[(x - half, y), (x, y - tall * 0.36), (x + half, y)], dark, 1.0);
        }
    }
}

pub(crate) fn bamboo_grove(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|x, y| {
            let base = mix([0.8, 0.92, 0.68], [0.1, 0.27, 0.17], y.powf(0.8));
            let patch = cloud(x * w / h * 4.0, y * 3.0) - 0.5;
            base.map(|v| v + patch * 0.14)
        });
        canvas.glow(w * 0.7, -h * 0.1, h * 0.9, [1.0, 0.98, 0.8], 0.7);
        for i in 0..46 {
            let x = hash(i, 1) * w;
            let wide = h * (0.004 + 0.006 * hash(i, 2));
            let lean = (hash(i, 3) - 0.5) * h * 0.08;
            taper(canvas, &[(x, h), (x + lean, 0.0)], wide, wide * 0.8, [0.3, 0.5, 0.3], 0.3);
        }
    });
    let stalk = |canvas: &mut Canvas, i: i32, x: f32, wide: f32, dim: f32| {
        let lean = (hash(i, 4) - 0.5) * h * 0.14;
        let gust = (time * 0.55 + x / h * 2.0).sin() * 0.7 + (time * 1.3 + i as f32).sin() * 0.3;
        let at = |t: f32| (x + lean * t + gust * h * 0.022 * t * t, h * (1.05 - t * 1.12));
        let tone = mix([0.55, 0.72, 0.28], [0.3, 0.55, 0.24], hash(i, 5));
        let mist = [0.45, 0.66, 0.42];
        let tone = mix(tone, mist, dim);
        let joints = 7;
        for k in 0..joints {
            let (a, b) = (k as f32 / joints as f32, (k + 1) as f32 / joints as f32);
            let part = [at(a), at((a + b) / 2.0), at(b - 0.006)];
            let thick = wide * (1.0 - a * 0.3);
            taper(canvas, &part, thick, thick * 0.96, tone.map(|v| v * 0.68), 1.0);
            let lit = part.map(|p| (p.0 + thick * 0.18, p.1));
            taper(canvas, &lit, thick * 0.6, thick * 0.58, tone, 1.0);
            let shine = part.map(|p| (p.0 + thick * 0.38, p.1));
            taper(canvas, &shine, thick * 0.14, thick * 0.13, mix(tone, [1.0, 1.0, 0.75], 0.5 * (1.0 - dim)), 1.0);
            let (nx, ny) = at(b - 0.003);
            oval(canvas, nx, ny, thick * 1.14, (thick * 0.2).max(1.0), 0.0, mix(tone, [0.85, 0.85, 0.55], 0.4), 1.0);
        }
        // Sprigs of leaves from some of the joints.
        for sprig in 0..4 {
            let t = (2.0 + sprig as f32 + (hash(i, 60 + sprig) * 2.0).floor()) / joints as f32;
            let side = if hash(i, 70 + sprig) < 0.5 { -1.0 } else { 1.0 };
            let from = at(t.min(0.93));
            let end = (from.0 + side * wide * 5.0 + gust * wide, from.1 - wide * 1.8);
            canvas.line(from, end, (wide * 0.09).max(0.5), tone, 1.0);
            for l in 0..5 {
                let flutter = (time * 2.1 + i as f32 + (l + sprig * 5) as f32).sin() * 0.11;
                let droop = 0.45 + l as f32 * 0.38 + flutter;
                let angle = if side > 0.0 { droop - 0.3 } else { PI - droop + 0.3 };
                let long = wide * (4.2 + 2.0 * hash(i, 80 + l));
                let colour = tone.map(|v| v * (0.72 + 0.09 * l as f32));
                blade(canvas, end, angle, long, long * 0.095, colour, 1.0);
            }
        }
    };
    for i in 0..9 {
        let x = w * (i as f32 + 0.2 + 0.6 * hash(i, 6)) / 9.0;
        stalk(canvas, i + 100, x, h * 0.01, 0.6);
    }
    // Shafts of light slanting through.
    for i in 0..4 {
        let k = i as f32;
        let x = w * (0.3 + 0.2 * k) + (time * 0.17 + k * 2.0).sin() * h * 0.05;
        let strength = 0.085 + 0.045 * (time * 0.4 + k * 1.7).sin();
        for (wide, part) in [(1.0, 0.5), (0.55, 0.6)] {
            let half = h * 0.06 * wide;
            fill(canvas, &[(x - half, -2.0), (x + half, -2.0), (x - h * 0.42 + half * 2.0, h), (x - h * 0.42 - half * 2.0, h)], [1.0, 0.98, 0.75], strength * part);
        }
    }
    for i in 0..5 {
        let x = w * (i as f32 + 0.15 + 0.7 * hash(i, 7)) / 5.0;
        stalk(canvas, i + 200, x, h * 0.02, 0.22);
    }
    for (i, place) in [0.05f32, 0.93].into_iter().enumerate() {
        stalk(canvas, i as i32 + 300, w * place, h * 0.036, 0.0);
    }
    for i in 0..26 {
        let turn = hash(i, 8) + time * (0.045 + 0.03 * hash(i, 9));
        let fall = turn.rem_euclid(1.0);
        let swing = (time * 1.4 + i as f32 * 2.0).sin();
        let x = (hash(i, 10) * w - fall * h * 0.2 + swing * h * 0.035).rem_euclid(w);
        let y = fall * h * 1.1 - h * 0.05;
        let long = h * (0.02 + 0.016 * hash(i, 11));
        blade(canvas, (x, y), swing * 0.9 + i as f32, long, long * (0.05 + 0.1 * (time * 2.0 + i as f32).cos().abs()), [0.78, 0.85, 0.35], 0.92);
    }
    canvas.vignette(0.45);
}

pub(crate) fn sea_turtle(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        heavens(canvas, [0.3, 0.76, 0.82], [0.04, 0.38, 0.58], [0.01, 0.12, 0.28], 0.95);
        ridge(canvas, h * 0.86, h * 0.14, 0.3, 0.0, 21.0, [0.05, 0.24, 0.38], [0.02, 0.14, 0.27], h);
        ridge(canvas, h * 0.95, h * 0.07, 0.25, 0.0, 29.0, [0.45, 0.45, 0.4], [0.2, 0.23, 0.28], h);
    });
    for i in 0..7 {
        let k = i as f32;
        let x = w * (k + 0.3) / 7.0 + (time * 0.22 + k * 2.1).sin() * h * 0.09;
        let half = h * (0.018 + 0.022 * hash(i, 1));
        let strength = 0.075 + 0.045 * (time * 0.5 + k * 1.3).sin();
        fill(canvas, &[(x - half, -2.0), (x + half, -2.0), (x + h * 0.36 + half * 3.3, h + 2.0), (x + h * 0.36 - half * 3.3, h + 2.0)], [0.7, 1.0, 0.95], strength);
    }
    // A school of small fish far off.
    let lead = (-time * h * 0.035 + w * 0.6).rem_euclid(w + h * 0.8) - h * 0.4;
    for i in 0..44 {
        let k = i as f32;
        let x = lead + (hash(i, 2) - 0.5) * h * 0.55 + (time * 0.8 + k).sin() * h * 0.012;
        let y = h * 0.27 + (hash(i, 3) - 0.5) * h * 0.2 + (time * 1.1 + k * 0.7).sin() * h * 0.014;
        let flick = (time * 7.0 + k).sin() * h * 0.003;
        oval(canvas, x, y, h * 0.012, h * 0.0045, 0.0, [0.03, 0.25, 0.42], 0.9);
        fill(canvas, &[(x + h * 0.01, y), (x + h * 0.021, y - h * 0.006 + flick), (x + h * 0.021, y + h * 0.006 + flick)], [0.03, 0.25, 0.42], 0.9);
    }
    // The turtle glides while the sea bed drifts past.
    let s = (h * 0.19).min(w * 0.16);
    let x = w * 0.5 + (time * 0.11).sin() * w * 0.08;
    let y = h * 0.52 + (time * 0.23).sin() * h * 0.07 - (time * 1.5 + 0.9).sin() * s * 0.07;
    let tilt = -(time * 0.23).cos() * 0.09 - 0.05;
    let (ts, tc) = tilt.sin_cos();
    let at = |u: f32, v: f32| (x + (u * tc - v * ts) * s, y + (u * ts + v * tc) * s);
    let skin = [0.42, 0.58, 0.36];
    let beat = (time * 1.5).sin();
    let flipper = |canvas: &mut Canvas, root: (f32, f32), swing: f32, long: f32, colour: Rgb| {
        let from = at(root.0, root.1);
        let angle = PI - 0.75 - swing * 0.75 + tilt;
        let (sn, cs) = angle.sin_cos();
        let out = |u: f32, v: f32| (from.0 + (cs * u - sn * v) * long * s, from.1 + (sn * u + cs * v) * long * s);
        let lag = (time * 1.5 - 0.8).sin() * 0.12;
        fill(canvas, &[out(-0.05, -0.1), out(0.25, -0.2), out(0.55, -0.19), out(0.82, -0.1 + lag * 0.5), out(1.05, 0.08 + lag), out(0.85, 0.09 + lag * 0.6), out(0.5, 0.08), out(0.2, 0.12), out(-0.05, 0.11)], colour, 1.0);
        for n in 0..6 {
            let t = 0.15 + n as f32 * 0.13;
            let p = out(t, -0.07 + lag * t * t);
            oval(canvas, p.0, p.1, long * s * 0.05, long * s * 0.032, angle, mix(colour, [0.85, 0.85, 0.6], 0.3), 0.6);
        }
    };
    let far = skin.map(|v| v * 0.6);
    flipper(canvas, (0.4, 0.05), -beat * 0.8 - 0.1, 1.2, far);
    flipper(canvas, (-0.82, 0.12), -beat * 0.2 - 0.3, 0.55, far);
    taper(canvas, &[at(-0.95, 0.12), at(-1.25, 0.2)], s * 0.09, 1.0, far, 1.0);
    // Neck and head.
    let nod = (time * 0.7).sin() * 0.04;
    taper(canvas, &[at(0.7, 0.05), at(1.05, -0.03 + nod * 0.5), at(1.3, -0.1 + nod)], s * 0.22, s * 0.17, skin, 1.0);
    let head = at(1.38, -0.11 + nod);
    oval(canvas, head.0, head.1, s * 0.29, s * 0.205, tilt - 0.08, skin, 1.0);
    for n in 0..9 {
        let p = at(1.22 + 0.1 * (n % 3) as f32 + 0.05 * (n / 3) as f32, -0.24 + nod + 0.075 * (n / 3) as f32);
        oval(canvas, p.0, p.1, s * 0.043, s * 0.03, tilt, [0.25, 0.36, 0.25], 0.8);
    }
    let eye = at(1.48, -0.15 + nod);
    canvas.dot(eye.0, eye.1, s * 0.05, [0.95, 0.9, 0.7], 1.0);
    canvas.dot(eye.0 + s * 0.008, eye.1, s * 0.033, [0.03, 0.04, 0.05], 1.0);
    canvas.dot(eye.0 + s * 0.02, eye.1 - s * 0.014, s * 0.011, [1.0; 3], 1.0);
    canvas.line(at(1.45, -0.02 + nod), at(1.66, -0.07 + nod), 0.8, [0.18, 0.27, 0.2], 1.0);
    // Belly and the domed shell.
    let belly: Vec<_> = (0..=20).map(|n| { let a = n as f32 / 20.0 * PI; at(a.cos() * 0.93, 0.1 + a.sin() * 0.3) }).collect();
    fill(canvas, &belly, [0.82, 0.8, 0.55], 1.0);
    let dome = |u: f32, v: f32| at(u, 0.14 - v * (1.0 - u * u * 0.9).max(0.0).sqrt() * 0.75);
    let shell = |grow: f32| -> Vec<Point> { (0..=30).map(|n| { let a = n as f32 / 30.0 * PI; at(a.cos() * grow, 0.14 - a.sin().max(0.0).powf(0.8) * 0.66 * grow) }).chain([at(0.0, 0.2 * grow)]).collect() };
    fill(canvas, &shell(1.05), [0.2, 0.17, 0.08], 1.0);
    fill(canvas, &shell(0.98), [0.5, 0.36, 0.15], 1.0);
    // Plates in rows across the dome.
    for (row, low, high, count) in [(0, 0.55, 0.82, 4), (1, 0.2, 0.52, 5), (2, 0.0, 0.17, 9)] {
        for n in 0..count {
            let reach = [0.62, 0.86, 0.9][row];
            let part = |k: f32| -reach + 2.0 * reach * k / count as f32;
            let (a, b) = (part(n as f32 + 0.07), part(n as f32 + 0.93));
            let mid = (a + b) / 2.0;
            let lift = if row == 2 { 0.0 } else { 0.05 };
            let plate = [dome(a, low + lift), dome(a, high - lift), dome(mid, high + lift * 0.7), dome(b, high - lift), dome(b, low + lift), dome(mid, low - lift * 0.5)];
            let tone = mix([0.55, 0.38, 0.14], [0.72, 0.55, 0.22], hash(n + row as i32 * 11, 4));
            fill(canvas, &plate, tone, 1.0);
            let core = plate.map(|p| { let c = dome(mid, (low + high) / 2.0 + 0.04); (c.0 + (p.0 - c.0) * 0.5, c.1 + (p.1 - c.1) * 0.5) });
            fill(canvas, &core, mix(tone, [0.95, 0.8, 0.4], 0.35), 0.85);
        }
    }
    taper(canvas, &curve(at(-0.7, -0.28), at(0.0, -0.66), at(0.62, -0.34)), s * 0.015, s * 0.045, [0.85, 1.0, 0.95], 0.22);
    flipper(canvas, (0.52, 0.16), beat, 1.45, skin);
    flipper(canvas, (-0.7, 0.2), beat * 0.25 + 0.15, 0.65, skin);
    // Weed and coral on the near bed.
    for i in 0..46 {
        let span = w + h * 0.3;
        let x = (hash(i, 5) * span - time * h * 0.02).rem_euclid(span) - h * 0.15;
        let tall = h * (0.06 + 0.2 * hash(i, 6).powi(2));
        let sway = (time * 0.9 + i as f32).sin() * h * 0.025;
        let base = (x, h * 1.02);
        if i % 3 == 0 {
            let tone = [[0.85, 0.32, 0.4], [0.9, 0.52, 0.22], [0.55, 0.3, 0.6]][i as usize / 3 % 3].map(|v| v * 0.8);
            for b in -3..=3 {
                let tip = (x + b as f32 * tall * 0.17 + sway * 0.15, h * 0.98 - tall * (0.75 - 0.09 * (b as f32).abs()));
                taper(canvas, &curve(base, (x + b as f32 * tall * 0.04, h - tall * 0.35), tip), h * 0.009, h * 0.0035, tone, 1.0);
                canvas.dot(tip.0, tip.1, h * 0.005, mix(tone, [1.0; 3], 0.3), 1.0);
            }
        } else {
            let weed = curve(base, (x - sway * 0.8, h - tall * 0.55), (x + sway, h - tall));
            taper(canvas, &weed, h * 0.008, 0.5, [0.06, 0.36, 0.28], 1.0);
        }
    }
    for i in 0..60 {
        let k = i as f32;
        let rise = (hash(i, 7) + time * (0.03 + 0.05 * hash(i, 8))).rem_euclid(1.0);
        let x = hash(i, 9) * w + (time * 1.2 + k).sin() * h * 0.012;
        let r = 0.6 + 3.0 * hash(i, 10).powi(3);
        ripple(canvas, x, h * (1.0 - rise), r, 1.0, [0.8, 0.98, 1.0], 0.4);
        canvas.dot(x - r * 0.35, h * (1.0 - rise) - r * 0.35, r * 0.25, [1.0; 3], 0.7);
    }
    canvas.vignette(0.4);
}

pub(crate) fn wheat_field(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        heavens(canvas, [0.25, 0.46, 0.76], [0.62, 0.74, 0.85], [1.0, 0.86, 0.6], 0.56);
        canvas.glow(w * 0.28, h * 0.4, h * 0.5, [1.0, 0.82, 0.45], 0.7);
        canvas.dot(w * 0.28, h * 0.4, h * 0.055, [1.0, 0.95, 0.75], 1.0);
    });
    for i in 0..6 {
        let span = w + h * 0.8;
        let x = (hash(i, 1) * span + time * h * 0.014 * (0.6 + hash(i, 2))).rem_euclid(span) - h * 0.4;
        let y = h * (0.07 + 0.2 * hash(i, 3));
        let big = h * (0.035 + 0.03 * hash(i, 4));
        for (dx, dy, r) in [(-1.6, 0.15, 0.6), (-0.8, -0.2, 0.95), (0.2, -0.5, 1.2), (1.1, -0.1, 0.9), (1.9, 0.2, 0.55)] {
            canvas.glow(x + dx * big, y + dy * big, r * big * 1.7, [1.0, 0.95, 0.88], 0.95);
        }
    }
    ridge(canvas, h * 0.56, h * 0.09, 0.45, 0.0, 5.0, [0.38, 0.45, 0.55], [0.7, 0.65, 0.55], h);
    ridge(canvas, h * 0.6, h * 0.05, 0.3, 0.0, 9.0, [0.4, 0.45, 0.26], [0.66, 0.55, 0.25], h);
    // A lone tree on the far side.
    let (tx, ty) = (w * 0.76, h * 0.6);
    taper(canvas, &[(tx, ty), (tx, ty - h * 0.09)], h * 0.012, h * 0.006, [0.22, 0.17, 0.1], 1.0);
    for i in 0..30 {
        let (a, out) = (hash(i, 6) * TAU, hash(i, 7).sqrt());
        let x = tx + a.cos() * out * h * 0.08 + (time * 0.8 + i as f32).sin() * h * 0.002;
        let y = ty - h * 0.12 + a.sin() * out * h * 0.05;
        canvas.dot(x, y, h * 0.024, mix([0.18, 0.27, 0.12], [0.42, 0.46, 0.18], (0.5 - a.sin() * out * 0.5) * hash(i, 8) * 1.4), 1.0);
    }
    // The field: a wash of gold, then stalks from far to near.
    for py in (h * 0.6) as i32..h as i32 {
        let d = (py as f32 - h * 0.6) / (h * 0.4);
        canvas.rect(0.0, py as f32, w, 1.0, mix([0.8, 0.64, 0.28], [0.46, 0.3, 0.09], d), 1.0);
    }
    // Gusts sweep across, bending and brightening what they pass.
    let wind = |x: f32, depth: f32| noise(x / h * 1.8 - time * 0.55, depth * 2.5 + time * 0.08);
    let span = w + h * 0.1;
    for row in 0..12 {
        let depth = row as f32 / 11.0;
        let near = depth * depth;
        let base = h * (0.62 + 0.45 * near.mul_add(0.7, depth * 0.3));
        let tall = h * (0.022 + 0.19 * near);
        let count = (span / (h * (0.006 + 0.014 * depth))) as i32;
        for i in 0..count {
            let seed = i + row * 1000;
            let x = (i as f32 + hash(seed, 1)) / count as f32 * span - h * 0.05;
            let gust = wind(x, depth);
            let lean = tall * ((gust - 0.35) * 0.75 + (time * 2.3 + x * 0.05 + row as f32).sin() * 0.035);
            let foot = base + (hash(seed, 2) - 0.5) * tall * 0.3;
            let top = (x + lean, foot - tall * (0.75 + 0.35 * hash(seed, 3)) + lean.abs() * 0.25);
            let tone = mix([0.66, 0.46, 0.13], [1.0, 0.84, 0.42], hash(seed, 4) * 0.45 + (gust - 0.3) * 1.2);
            let tone = mix(tone, [0.82, 0.68, 0.38], (1.0 - depth) * 0.45);
            let wide = 0.45 + near * 1.6;
            let mid = (x + lean * 0.3, foot - tall * 0.5);
            taper(canvas, &[(x, foot + tall * 0.2), mid, top], wide, wide * 0.5, tone.map(|v| v * 0.75), 1.0);
            let angle = -PI / 2.0 + (lean / tall).atan() * 1.5;
            let long = tall * 0.24;
            blade(canvas, top, angle, long, wide * 1.7, tone, 1.0);
            if row > 7 {
                for side in [-0.35, 0.35] {
                    let tip = (top.0 + (angle + side).cos() * long * 1.5, top.1 + (angle + side).sin() * long * 1.5);
                    canvas.line(top, tip, 0.4, tone, 0.7);
                }
            }
        }
    }
    for i in 0..30 {
        let k = i as f32;
        let x = (hash(i, 9) * w + time * h * 0.04).rem_euclid(w);
        let y = h * (0.55 + 0.4 * hash(i, 10)) + (time * 0.9 + k).sin() * h * 0.035;
        canvas.glow(x, y, h * 0.008, [1.0, 0.95, 0.7], 0.5 + 0.4 * (time * 1.7 + k).sin());
    }
    canvas.vignette(0.3);
}

pub(crate) fn icebergs(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    let level = (h * 0.63) as usize;
    let sea = level as f32;
    back.lay(canvas, 1, |canvas| {
        heavens(canvas, [0.14, 0.2, 0.42], [0.48, 0.5, 0.72], [1.0, 0.72, 0.62], 0.63);
        canvas.glow(w * 0.2, sea - h * 0.06, h * 0.45, [1.0, 0.7, 0.5], 0.7);
        canvas.dot(w * 0.2, sea - h * 0.07, h * 0.04, [1.0, 0.9, 0.75], 1.0);
        ridge(canvas, sea - h * 0.015, h * 0.11, 0.26, 0.0, 33.0, [0.5, 0.5, 0.68], [0.75, 0.65, 0.73], sea);
    });
    stars(canvas, time, 60, 0.2);
    // Each berg: place, width, height and drift speed.
    for (i, &(place, wide, tall, speed)) in [(0.46, 0.2, 0.13, 0.004), (0.74, 0.46, 0.34, 0.007), (0.14, 0.34, 0.2, 0.011)].iter().enumerate() {
        let span = w + h;
        let x = (w * place + h * 0.5 + time * h * speed).rem_euclid(span) - h * 0.5;
        let base = sea + (time * 0.7 + i as f32 * 2.0).sin() * h * 0.003;
        let (wide, tall) = (h * wide, h * tall);
        let haze = if i == 0 { 0.4 } else { 0.0 };
        let tint = |c: Rgb| mix(c, [0.68, 0.62, 0.76], haze);
        let crest: [Point; 9] = std::array::from_fn(|k| {
            let u = k as f32 / 8.0;
            let lift = if k == 0 || k == 8 { 0.0 } else { (u * PI).sin().powf(0.5) * (0.45 + 0.75 * hash(i as i32 + 3, k as i32)) };
            (x + (u - 0.5) * wide, base - lift.min(1.0) * tall)
        });
        fill(canvas, &crest, tint([0.62, 0.7, 0.88]), 1.0);
        for k in 1..8 {
            let p = crest[k];
            let foot = x + (k as f32 / 8.0 - 0.5) * wide;
            // The faces turned to the sun catch its warmth.
            fill(canvas, &[crest[k - 1], p, (foot - wide * 0.03, base)], tint([0.99, 0.9, 0.9]), 0.45 + 0.5 * hash(k as i32, i as i32 + 9));
            fill(canvas, &[p, crest[k + 1], (foot + wide * 0.07, base)], tint([0.4, 0.52, 0.76]), 0.2 + 0.45 * hash(k as i32, i as i32 + 19));
        }
        canvas.rect(x - wide * 0.5, base - h * 0.012, wide, h * 0.012, tint([0.42, 0.78, 0.85]), 0.75);
        canvas.rect(x - wide * 0.5, base, wide, sea - base + 2.0, tint([0.42, 0.78, 0.85]), 0.75);
    }
    // A floe with penguins, near enough to have its own reflection below.
    let fx = w * 0.4 + (time * 0.05).sin() * h * 0.15;
    let fy = h * 0.82 + (time * 0.8).sin() * h * 0.005;
    mirror(canvas, level, time, [0.07, 0.15, 0.3], 0.78);
    for i in 0..90 {
        let depth = hash(i, 11);
        let flash = (time * (0.9 + hash(i, 12)) + i as f32).sin().max(0.0).powi(3);
        let x = w * 0.2 + (hash(i, 13) - 0.5) * h * (0.08 + depth * 0.4);
        let y = sea + depth * (h - sea) + 1.0;
        let long = h * 0.02 * flash;
        canvas.line((x - long, y), (x + long, y), 0.5, [1.0, 0.85, 0.7], flash * 0.75);
    }
    let s = h * 0.2;
    fill(canvas, &[(fx - s * 1.5, fy), (fx - s * 1.1, fy - s * 0.1), (fx + s * 0.9, fy - s * 0.13), (fx + s * 1.55, fy - s * 0.01), (fx + s * 1.1, fy + s * 0.1), (fx - s * 1.0, fy + s * 0.11)], [0.92, 0.94, 0.99], 1.0);
    fill(canvas, &[(fx - s * 1.5, fy), (fx - s * 1.0, fy + s * 0.11), (fx + s * 1.1, fy + s * 0.1), (fx + s * 1.55, fy - s * 0.01), (fx + s * 1.3, fy + s * 0.24), (fx - s * 1.15, fy + s * 0.25)], [0.45, 0.62, 0.82], 1.0);
    oval(canvas, fx, fy + s * 0.36, s * 1.3, s * 0.06, 0.0, [0.6, 0.8, 0.9], 0.25);
    for (n, (dx, big)) in [(-0.75, 1.0), (-0.3, 0.9), (0.55, 0.58)].into_iter().enumerate() {
        let k = n as f32;
        let p = s * 0.55 * big;
        let waddle = (time * 1.8 + k * 2.0).sin() * 0.07 * smooth((time * 0.4 + k * 2.0).sin() * 3.0);
        let (bx, by) = (fx + dx * s + (time * 0.4 + k * 2.0).cos() * s * 0.04, fy - s * 0.04);
        let at = |u: f32, v: f32| (bx + u * p + v * waddle * p, by - v * p);
        let black = [0.07, 0.08, 0.13];
        for side in [-0.18, 0.18] {
            let foot = at(side, 0.02);
            oval(canvas, foot.0, by, p * 0.14, p * 0.05, 0.0, [0.95, 0.6, 0.15], 1.0);
        }
        let body = at(0.0, 0.52);
        oval(canvas, body.0, body.1, p * 0.33, p * 0.52, waddle, black, 1.0);
        let front = at(0.05, 0.45);
        oval(canvas, front.0, front.1, p * 0.23, p * 0.42, waddle, [0.97, 0.96, 0.93], 1.0);
        let flap = (time * 1.1 + k * 3.0).sin().max(0.0).powi(8) * 0.3;
        for side in [-1.0, 1.0] {
            taper(canvas, &[at(side * 0.27, 0.75), at(side * (0.45 + flap), 0.3 + flap)], p * 0.08, p * 0.025, black, 1.0);
        }
        let head = at(0.02, 1.06);
        oval(canvas, head.0, head.1, p * 0.22, p * 0.21, 0.0, black, 1.0);
        let look = if (time * 0.23 + k).sin() > 0.0 { 1.0 } else { -1.0 };
        fill(canvas, &[at(0.02 + look * 0.16, 1.09), at(0.02 + look * 0.42, 1.0), at(0.02 + look * 0.16, 0.96)], [0.98, 0.6, 0.15], 1.0);
        oval(canvas, head.0 + look * p * 0.09, head.1 - p * 0.03, p * 0.055, p * 0.055, 0.0, [1.0; 3], 1.0);
        canvas.dot(head.0 + look * p * 0.1, head.1 - p * 0.03, p * 0.028, black, 1.0);
    }
    for i in 0..160 {
        let k = i as f32;
        let near = hash(i, 14);
        let x = (hash(i, 15) * w + time * h * (0.02 + 0.03 * near) + (time + k).sin() * h * 0.01).rem_euclid(w);
        let y = (hash(i, 16) * h + time * h * (0.025 + 0.04 * near)).rem_euclid(h);
        canvas.dot(x, y, 0.3 + near * 1.3, [1.0; 3], 0.3 + near * 0.5);
    }
}

/// An acacia: a forked trunk under flat layers of leaves.
fn acacia(canvas: &mut Canvas, x: f32, y: f32, s: f32, time: f32, colour: Rgb) {
    let crown = [(-0.38, -0.9, 0.42), (0.34, -1.02, 0.48), (-0.02, -1.14, 0.36)];
    for (dx, dy, _) in crown {
        let stem = curve((x, y), (x + dx * s * 0.1, y - s * 0.62), (x + dx * s, y + dy * s));
        taper(canvas, &stem, s * 0.055, s * 0.015, colour, 1.0);
    }
    for (n, (dx, dy, wide)) in crown.into_iter().enumerate() {
        let sway = (time * 0.7 + n as f32 * 2.0).sin() * s * 0.008;
        let (cx, cy) = (x + dx * s + sway, y + dy * s);
        oval(canvas, cx, cy, wide * s * 0.9, s * 0.065, 0.0, colour, 1.0);
        for i in 0..26 {
            let u = hash(i, n as i32 + 90) * 2.0 - 1.0;
            let lift = (1.0 - u * u).sqrt() * hash(i, n as i32 + 95);
            canvas.dot(cx + u * wide * s, cy - lift * s * 0.09 + s * 0.015, s * 0.035, colour, 1.0);
        }
    }
}

fn giraffe(canvas: &mut Canvas, x: f32, y: f32, s: f32, time: f32, offset: f32, colour: Rgb) {
    const PERIOD: f32 = 2.6;
    const DUTY: f32 = 0.66;
    let stride = s * 0.34;
    let phase = time / PERIOD + offset;
    let bob = (phase * TAU * 2.0).sin() * s * 0.008;
    let at = |u: f32, v: f32| (x + u * s, y - v * s + bob);
    // Each foot stays put on the ground, then swings forward.
    for (hip, delay, far) in [(-0.2, 0.5, true), (0.2, 0.75, true), (-0.17, 0.0, false), (0.23, 0.25, false)] {
        let t = (phase + delay).rem_euclid(1.0);
        let (reach, lift) = if t < DUTY {
            (stride * (0.5 - t / DUTY), 0.0)
        } else {
            let u = (t - DUTY) / (1.0 - DUTY);
            (stride * (smooth(u) - 0.5), (u * PI).sin() * s * 0.06)
        };
        let top = at(hip, 0.56);
        let foot = (x + hip * s + reach, y - lift);
        let fore = if hip > 0.0 { 1.0 } else { -1.0 };
        let knee = ((top.0 + foot.0) / 2.0 + fore * s * 0.012 + lift * 0.5 * fore, (top.1 + foot.1) / 2.0);
        let shade = if far { mix(colour, [0.6, 0.25, 0.15], 0.18) } else { colour };
        taper(canvas, &[top, knee], s * 0.032, s * 0.016, shade, 1.0);
        taper(canvas, &[knee, foot], s * 0.016, s * 0.012, shade, 1.0);
        oval(canvas, foot.0, foot.1 - s * 0.012, s * 0.022, s * 0.015, 0.0, shade, 1.0);
    }
    let body = at(0.0, 0.62);
    oval(canvas, body.0, body.1, s * 0.27, s * 0.13, -0.18, colour, 1.0);
    let nod = (phase * TAU * 2.0 + 1.0).sin() * 0.012;
    let head = (0.55 + nod, 1.17);
    taper(canvas, &[at(0.13, 0.64), at(0.29, 0.84), at(head.0 - 0.03, head.1 - 0.02)], s * 0.085, s * 0.033, colour, 1.0);
    taper(canvas, &[at(head.0 - 0.05, head.1), at(head.0 + 0.12, head.1 - 0.06)], s * 0.045, s * 0.022, colour, 1.0);
    for horn in [-0.035, 0.005] {
        canvas.line(at(head.0 + horn, head.1 + 0.02), at(head.0 + horn - 0.012, head.1 + 0.095), s * 0.008, colour, 1.0);
        canvas.dot(at(head.0 + horn - 0.012, head.1 + 0.095).0, at(head.0 + horn - 0.012, head.1 + 0.095).1, s * 0.014, colour, 1.0);
    }
    blade(canvas, at(head.0 - 0.05, head.1 + 0.02), PI + 0.45, s * 0.09, s * 0.022, colour, 1.0);
    let flick = (time * 2.0 + offset * 9.0).sin() * 0.04;
    let tail = curve(at(-0.25, 0.68), at(-0.34, 0.62), at(-0.33 + flick, 0.42));
    taper(canvas, &tail, s * 0.012, s * 0.005, colour, 1.0);
    blade(canvas, tail[12], PI / 2.0 - flick * 3.0, s * 0.1, s * 0.022, colour, 1.0);
}

pub(crate) fn savanna(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        heavens(canvas, [0.2, 0.1, 0.3], [0.82, 0.28, 0.24], [1.0, 0.72, 0.28], 0.78);
        let (x, y) = (w * 0.58, h * 0.6);
        canvas.glow(x, y, h * 0.55, [1.0, 0.75, 0.3], 0.65);
        canvas.dot(x, y, h * 0.19, [1.0, 0.86, 0.45], 1.0);
        canvas.glow(x, y, h * 0.19, [1.0, 0.95, 0.7], 0.6);
        ridge(canvas, h * 0.73, h * 0.09, 0.55, 0.0, 41.0, [0.46, 0.14, 0.2], [0.72, 0.28, 0.17], h);
        ridge(canvas, h * 0.77, h * 0.03, 0.4, 0.0, 47.0, [0.3, 0.08, 0.11], [0.3, 0.09, 0.09], h);
        acacia(canvas, w * 0.35, h * 0.765, h * 0.09, 0.0, [0.3, 0.08, 0.11]);
        acacia(canvas, w * 0.72, h * 0.775, h * 0.065, 0.0, [0.3, 0.08, 0.11]);
    });
    // Bands of cloud across the sun.
    for i in 0..10 {
        let span = w + h;
        let x = (hash(i, 1) * span + time * h * 0.006 * (0.5 + hash(i, 2))).rem_euclid(span) - h * 0.5;
        let y = h * (0.1 + 0.55 * hash(i, 3));
        let long = h * (0.1 + 0.18 * hash(i, 4));
        oval(canvas, x, y, long, h * 0.006, 0.0, [0.45, 0.13, 0.25], 0.6);
        oval(canvas, x + long * 0.3, y + h * 0.01, long * 0.7, h * 0.005, 0.0, [0.45, 0.13, 0.25], 0.45);
    }
    // A skein of birds.
    let lead = (time * h * 0.045 + w * 0.15).rem_euclid(w + h * 0.6) - h * 0.3;
    for i in 0..9 {
        let back_by = ((i + 1) / 2) as f32;
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let x = lead - back_by * h * 0.035;
        let y = h * 0.22 + side * back_by * h * 0.018 + (time * 0.6 + i as f32).sin() * h * 0.005;
        let beat = (time * 4.0 - back_by * 0.7).sin();
        for wing in [-1.0, 1.0] {
            let stroke = curve((x, y), (x + wing * h * 0.008, y - h * 0.006 * (1.0 + beat)), (x + wing * h * 0.018, y - h * 0.009 * beat));
            taper(canvas, &stroke, h * 0.0028, 0.3, [0.18, 0.04, 0.12], 1.0);
        }
    }
    let dark = [0.085, 0.02, 0.045];
    // Giraffes keep pace with their own footfalls, so their feet do not slide.
    for (i, (s, ground, lag)) in [(0.2, 0.815, 0.62), (0.3, 0.875, 0.0), (0.17, 0.885, 0.13)].into_iter().enumerate() {
        let s = h * s;
        let speed = s * 0.34 / (2.6 * 0.66);
        let span = w + h * 0.8;
        let x = (time * speed + w * 0.56 - lag * w * 0.6).rem_euclid(span) - h * 0.4;
        let colour = if i == 0 { [0.22, 0.05, 0.08] } else { dark };
        giraffe(canvas, x, h * ground, s, time, i as f32 * 0.37, colour);
    }
    ridge(canvas, h * 0.9, h * 0.035, 0.5, 0.0, 53.0, dark, [0.04, 0.01, 0.02], h);
    acacia(canvas, w * 0.13, h * 0.9, h * 0.36, time, dark);
    for i in 0..260 {
        let x = hash(i, 5) * w;
        let foot = h * (0.89 + 0.12 * hash(i, 6));
        let tall = h * (0.02 + 0.045 * hash(i, 7));
        let sway = (time * 1.3 - x / h * 4.0).sin() * tall * 0.2;
        for blade_at in -2..=2 {
            let lean = blade_at as f32 * tall * 0.22;
            fill(canvas, &[(x - 1.6, foot), (x + 1.6, foot), (x + lean + sway, foot - tall * (1.0 - 0.1 * (blade_at as f32).abs()))], [0.045, 0.012, 0.022], 1.0);
        }
    }
}

/// Where a dragonfly is: hovering, then darting to its next spot.
fn dart(i: i32, time: f32, w: f32, h: f32) -> Point {
    let turn = time / (2.0 + 0.5 * i as f32 * 0.4) + hash(i, 1);
    let (n, t) = (turn.floor() as i32, turn.rem_euclid(1.0));
    let spot = |n: i32| {
        let slot = (i as f32 + 0.1) / 4.0;
        (w * (slot + 0.8 / 4.0 * hash(n, i + 2)), h * (0.18 + 0.45 * hash(n, i + 12)))
    };
    let (a, b) = (spot(n), spot(n + 1));
    let go = smooth((t - 0.68) / 0.32);
    (
        a.0 + (b.0 - a.0) * go + (time * 3.1 + i as f32).sin() * h * 0.006,
        a.1 + (b.1 - a.1) * go + (time * 4.3 + i as f32).sin() * h * 0.007 - (go * PI).sin() * h * 0.05,
    )
}

pub(crate) fn dragonflies(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    let level = (h * 0.68) as usize;
    let water = level as f32;
    back.lay(canvas, 1, |canvas| {
        heavens(canvas, [0.12, 0.3, 0.38], [0.45, 0.62, 0.55], [0.98, 0.82, 0.55], 0.68);
        canvas.glow(w * 0.5, water - h * 0.12, h * 0.55, [1.0, 0.85, 0.55], 0.7);
        for i in 0..90 {
            let x = hash(i, 1) * w;
            let y = water - h * (0.02 + 0.07 * hash(i, 2));
            canvas.glow(x, y, h * (0.05 + 0.08 * hash(i, 3)), [0.18, 0.34, 0.26], 0.85);
        }
        ridge(canvas, water - h * 0.01, h * 0.05, 0.15, 0.0, 61.0, [0.13, 0.25, 0.2], [0.1, 0.2, 0.17], water);
    });
    mirror(canvas, level, time * 0.6, [0.06, 0.18, 0.2], 0.75);
    for n in 0..5 {
        let turn = time / 3.5 + n as f32 * 0.23;
        let (age, cycle) = (turn.rem_euclid(1.0), turn.floor() as i32);
        let x = w * hash(cycle, n + 5);
        let y = water + (h - water) * (0.15 + 0.7 * hash(cycle, n + 25));
        ripple(canvas, x, y, age * h * 0.08, 0.25, [0.85, 0.95, 0.85], (1.0 - age).powi(2) * 0.7);
    }
    for i in 0..13 {
        let x = hash(i, 7) * w + (time * 0.2 + i as f32).sin() * h * 0.01;
        let depth = i as f32 / 13.0;
        let y = water + (h - water) * (0.18 + 0.75 * depth);
        let big = h * (0.03 + 0.055 * depth);
        let mut pad = vec![(x, y)];
        pad.extend((0..=28).map(|n| {
            let a = hash(i, 8) * TAU + 0.3 + n as f32 / 28.0 * (TAU - 0.6);
            (x + a.cos() * big, y + a.sin() * big * 0.26)
        }));
        fill(canvas, &pad, mix([0.2, 0.42, 0.24], [0.33, 0.55, 0.25], hash(i, 9)), 1.0);
        if i % 4 == 1 {
            for p in -3..=3 {
                let a = -PI / 2.0 + p as f32 * 0.38;
                let colour = if p % 2 == 0 { [1.0, 0.72, 0.82] } else { [0.98, 0.88, 0.92] };
                blade(canvas, (x, y - big * 0.04), a, big * 0.6, big * 0.13, colour, 1.0);
            }
        }
    }
    // Reeds and cattails at both sides.
    for i in 0..90 {
        let edge = hash(i, 10).powi(2) * 0.22;
        let x = if i % 2 == 0 { edge * w } else { w - edge * w };
        let tall = h * (0.2 + 0.45 * hash(i, 11) * (1.0 - edge * 2.5));
        let sway = (time * 0.8 + i as f32 * 0.4).sin() * h * 0.012;
        let tip = (x + sway + (hash(i, 12) - 0.5) * h * 0.14, h - tall);
        let stem = curve((x, h * 1.02), (x, h - tall * 0.65), tip);
        let tone = mix([0.03, 0.1, 0.07], [0.14, 0.28, 0.13], hash(i, 13));
        taper(canvas, &stem, h * 0.008, 0.4, tone, 1.0);
        if i % 7 == 0 {
            let (a, b) = (stem[11], stem[8]);
            taper(canvas, &[a, b], h * 0.011, h * 0.011, [0.26, 0.13, 0.07], 1.0);
            canvas.dot(a.0, a.1, h * 0.011, [0.26, 0.13, 0.07], 1.0);
        }
    }
    for i in 0..4 {
        let at = dart(i, time, w, h);
        let was = dart(i, time - 0.12, w, h);
        let drift = at.0 - was.0;
        // Faces the way it last flew.
        let turn = time / (2.0 + 0.5 * i as f32 * 0.4) + hash(i, 1);
        let n = turn.floor() as i32 - i32::from(turn.rem_euclid(1.0) < 0.68);
        let slot = |n: i32| hash(n, i + 2);
        let facing = if slot(n + 1) >= slot(n) { 1.0 } else { -1.0 };
        let s = h * (0.085 + 0.012 * i as f32);
        let pitch = (drift / s * 0.8).clamp(-0.3, 0.3);
        let (ps, pc) = pitch.sin_cos();
        let p = |u: f32, v: f32| {
            let u = u * facing;
            (at.0 + (u * pc - v * ps) * s, at.1 + (u * ps + v * pc) * s)
        };
        let body = [[0.1, 0.75, 0.85], [0.95, 0.35, 0.2], [0.35, 0.5, 0.95], [0.55, 0.85, 0.25]][i as usize];
        let dim = body.map(|v| v * 0.45);
        let beat = (time * 34.0 + i as f32).sin();
        let wing = |canvas: &mut Canvas, root: f32, lean: f32, alpha: f32| {
            let from = p(root, -0.07);
            // The wing itself, and a fainter blur where it has just been.
            for (trail, strength) in [(-0.3, 0.5), (0.0, 1.9)] {
                let lift = beat * 0.42 + trail;
                let angle = -PI / 2.0 - facing * (lean + lift * 0.5) + pitch;
                let long = s * (0.95 - 0.08 * lift.abs());
                blade(canvas, from, angle, long, long * 0.13, [0.92, 0.98, 1.0], alpha * strength);
                let tip = (from.0 + angle.cos() * long, from.1 + angle.sin() * long);
                if trail == 0.0 {
                    canvas.line(from, tip, 0.4, [1.0; 3], alpha * 2.2);
                }
            }
        };
        wing(canvas, 0.1, -0.1, 0.13);
        wing(canvas, -0.1, 0.55, 0.13);
        let curl = (time * 1.7 + i as f32).sin() * 0.05;
        for k in 0..9 {
            let t = k as f32 / 9.0;
            let a = p(-0.12 - t * 1.15, curl * t * t * 4.0);
            let b = p(-0.12 - (t + 0.105) * 1.15, curl * (t + 0.105).powi(2) * 4.0);
            taper(canvas, &[a, b], s * (0.065 - 0.035 * t), s * (0.058 - 0.035 * t), if k % 2 == 0 { body } else { dim }, 1.0);
        }
        let chest = p(0.02, 0.0);
        oval(canvas, chest.0, chest.1, s * 0.19, s * 0.12, pitch, dim, 1.0);
        oval(canvas, chest.0, chest.1 - s * 0.035, s * 0.14, s * 0.055, pitch, body, 1.0);
        for k in 0..3 {
            let k = k as f32 * 0.09;
            canvas.line(p(k - 0.04, 0.08), p(k + 0.04, 0.24), 0.8, [0.05, 0.08, 0.08], 1.0);
        }
        let eye = p(0.25, -0.03);
        canvas.sphere(eye.0, eye.1, s * 0.1, body, (-1.0, -1.0));
        wing(canvas, 0.06, 0.25, 0.2);
        wing(canvas, -0.14, 0.9, 0.2);
    }
    for i in 0..30 {
        let k = i as f32;
        let x = hash(i, 14) * w + (time * 0.3 + k).sin() * h * 0.05;
        let y = h * (0.35 + 0.55 * hash(i, 15)) + (time * 0.45 + k * 2.0).sin() * h * 0.04;
        canvas.glow(x, y, h * 0.012, [1.0, 0.95, 0.6], (time * 0.9 + k * 1.9).sin().max(0.0) * 0.9);
    }
    canvas.vignette(0.35);
}

pub(crate) fn geyser(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    let vent = (w * 0.5, h * 0.78);
    back.lay(canvas, 1, |canvas| {
        heavens(canvas, [0.1, 0.18, 0.4], [0.36, 0.48, 0.72], [0.98, 0.74, 0.58], 0.68);
        ridge(canvas, h * 0.62, h * 0.2, 0.4, 0.0, 71.0, [0.25, 0.28, 0.46], [0.6, 0.5, 0.58], h);
        ridge(canvas, h * 0.67, h * 0.07, 0.16, 0.0, 77.0, [0.09, 0.17, 0.19], [0.15, 0.2, 0.2], h);
        // Ground of pale mineral crust.
        for py in (h * 0.67) as i32..h as i32 {
            let d = (py as f32 - h * 0.67) / (h * 0.33);
            for px in 0..w as i32 {
                let grain = cloud(px as f32 / h * 7.0 / (0.3 + d), d * 14.0) - 0.5;
                let colour = mix([0.5, 0.4, 0.38], [0.32, 0.24, 0.24], d).map(|v| v + grain * 0.22);
                canvas.blend(px, py, colour, 1.0);
            }
        }
        // Terraces stepping up to the vent.
        for (wide, lift, colour) in [(0.5, -0.07, [0.72, 0.45, 0.25]), (0.38, -0.045, [0.86, 0.66, 0.4]), (0.27, -0.022, [0.8, 0.78, 0.72]), (0.14, -0.004, [0.92, 0.89, 0.84])] {
            let (y, wide) = (vent.1 - h * lift, h * wide);
            oval(canvas, vent.0, y + h * 0.012, wide, wide * 0.16, 0.0, [0.3, 0.2, 0.18], 1.0);
            oval(canvas, vent.0, y, wide, wide * 0.155, 0.0, colour, 1.0);
        }
        oval(canvas, vent.0, vent.1, h * 0.05, h * 0.011, 0.0, [0.2, 0.45, 0.55], 1.0);
        for (x, y, big) in [(0.15, 0.85, 0.17), (0.86, 0.9, 0.2)] {
            let (x, y, big) = (w * x, h * y, h * big);
            oval(canvas, x, y, big * 1.12, big * 0.3, 0.0, [0.8, 0.55, 0.28], 1.0);
            oval(canvas, x, y, big, big * 0.24, 0.0, [0.25, 0.68, 0.68], 1.0);
            oval(canvas, x, y + big * 0.02, big * 0.55, big * 0.13, 0.0, [0.05, 0.32, 0.55], 0.9);
        }
        for i in 0..36 {
            let x = hash(i, 1) * w;
            if (x - vent.0).abs() < h * 0.4 {
                continue;
            }
            let tall = h * (0.05 + 0.09 * hash(i, 2));
            let foot = h * (0.69 + 0.03 * hash(i, 3));
            for tier in 0..5 {
                let t = tier as f32 / 5.0;
                let half = tall * 0.22 * (1.0 - t * 0.75);
                fill(canvas, &[(x - half, foot - tall * t), (x, foot - tall * (t + 0.36)), (x + half, foot - tall * t)], [0.05, 0.11, 0.13], 1.0);
            }
        }
    });
    stars(canvas, time, 50, 0.25);
    const CYCLE: f32 = 18.0;
    // How hard the vent is blowing at a moment.
    let force = |t: f32| {
        let p = (t + 1.0).rem_euclid(CYCLE);
        smooth((p - 4.0) / 1.8) * (1.0 - smooth((p - 12.0) / 3.0))
    };
    let now = force(time);
    // Steam from the pools and the vent, always.
    for (place, y, reach) in [(0.15, 0.85, 0.2), (0.86, 0.9, 0.24), (0.5, 0.78, 0.16)] {
        for i in 0..16 {
            let age = (hash(i, 4) + time * 0.09).rem_euclid(1.0);
            let x = w * place + (hash(i, 5) - 0.5) * h * 0.14 + age * age * h * 0.12 + (time * 0.6 + i as f32).sin() * h * 0.012;
            canvas.glow(x, h * y - age * h * reach, h * (0.02 + 0.055 * age), [0.93, 0.92, 0.95], (age * PI).sin() * 0.3);
        }
    }
    // The cloud thrown off the top drifts away downwind.
    for i in 0..110 {
        let life = 5.0;
        let turn = time / life + i as f32 / 110.0;
        let age = turn.rem_euclid(1.0);
        let born = time - age * life;
        let strength = force(born);
        if strength <= 0.02 {
            continue;
        }
        let x = vent.0 + age * age * h * 0.55 + age * h * 0.05 + (hash(i, 6) - 0.5) * h * (0.08 + 0.16 * age);
        let y = vent.1 - strength * h * (0.55 + 0.07 * hash(i, 7)) + (hash(i, 8) - 0.6) * h * 0.14 * (0.4 + age) + age * age * h * 0.06;
        let tone = mix([1.0, 0.92, 0.88], [0.66, 0.66, 0.8], hash(i, 8));
        canvas.glow(x, y, h * (0.035 + 0.075 * age), tone, strength * (1.0 - age) * smooth(age * 6.0) * 0.55);
    }
    // The column: water thrown up and falling back.
    let gravity = h * 1.1;
    for i in 0..1100 {
        let life = 1.5;
        let turn = time / life + hash(i, 9);
        let age = turn.rem_euclid(1.0) * life;
        let born = time - age;
        let strength = force(born);
        let lap = turn.floor() as i32;
        let push = strength * (0.55 + 0.45 * hash(i, 10).sqrt()) * (1.0 + 0.08 * (born * 7.0).sin());
        if push <= 0.05 {
            continue;
        }
        let up = (2.0 * gravity * h * 0.6 * push).sqrt();
        let aside = (hash(i, lap.rem_euclid(97) + 20) - 0.5) * h * 0.11;
        let height = up * age - gravity * age * age / 2.0;
        if height < 0.0 {
            continue;
        }
        let fall = (up - gravity * age) / up;
        let x = vent.0 + aside * age * (1.0 + age) + age * age * h * 0.03;
        let y = vent.1 - height;
        let trail = up * 0.016 * fall.abs();
        canvas.line((x, y), (x - aside * 0.02, y + trail * fall.signum()), 0.6 + age * 0.7, mix([0.95, 0.98, 1.0], [0.68, 0.8, 0.95], age / life), 0.6 * (1.0 - age / life * 0.6));
    }
    if now > 0.02 {
        let tall = h * 0.44 * now;
        let sway = (time * 5.0).sin() * h * 0.004;
        for (wide, alpha) in [(0.035, 0.25), (0.018, 0.4), (0.007, 0.7)] {
            taper(canvas, &curve((vent.0, vent.1), (vent.0 + sway, vent.1 - tall * 0.6), (vent.0 - sway, vent.1 - tall)), h * wide * now, h * wide * 0.35, [0.97, 0.99, 1.0], alpha);
        }
        for i in 0..10 {
            let k = i as f32;
            let x = vent.0 + (k - 4.5) * h * 0.022 + (time * 2.0 + k).sin() * h * 0.01;
            canvas.glow(x, vent.1 - h * 0.012, h * 0.055, [0.96, 0.97, 1.0], now * 0.55);
        }
    }
    // Bubbling before it blows.
    for i in 0..14 {
        let beat = (time * (2.0 + hash(i, 11)) + hash(i, 12)).rem_euclid(1.0);
        let x = vent.0 + (hash(i, 13) - 0.5) * h * 0.075;
        canvas.dot(x, vent.1 - (beat * PI).sin() * h * 0.022, h * 0.004, [0.95, 0.98, 1.0], (1.0 - now) * (1.0 - beat));
    }
    canvas.vignette(0.35);
}
