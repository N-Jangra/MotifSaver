//! Looks that screensavers have been known for.

use crate::anim::{caption, size, sky};
use crate::art::{mix, noise, Backdrop};
use crate::draw::{fold, rainbow};
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

fn aspect(canvas: &Canvas) -> f32 {
    canvas.width as f32 / canvas.height as f32
}

pub(crate) fn qix(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0; 3]);
    let (w, h) = size(canvas);
    for shape in 0..2 {
        for trail in (0..26).rev() {
            let t = time - trail as f32 * 0.06;
            let corners: [(f32, f32); 4] = std::array::from_fn(|i| {
                let n = shape * 4 + i as i32;
                (fold(hash(n, 1) * w * 2.0 + t * (90.0 + 130.0 * hash(n, 2)), w), fold(hash(n, 3) * h * 2.0 + t * (70.0 + 110.0 * hash(n, 4)), h))
            });
            for i in 0..4 {
                canvas.line(corners[i], corners[(i + 1) % 4], 0.7, rainbow(t * 0.07 + shape as f32 * 0.5), 1.0 - trail as f32 / 27.0);
            }
        }
    }
}

pub(crate) fn munching(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let wide = aspect(canvas);
    let step = (time * 30.0) as u32;
    canvas.paint(|x, y| {
        let (i, j) = ((x * wide * 256.0) as u32 % 256, (y * 256.0) as u32 % 256);
        // The classic rule: a square lights when its columns, crossed bit
        // for bit, fall under the count.
        let v = (i ^ j).wrapping_add(step) % 256;
        rainbow(v as f32 / 256.0 + (step / 256) as f32 * 0.17).map(|c| c * (v as f32 / 255.0).powi(2))
    });
}

pub(crate) fn quasicrystal(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let wide = aspect(canvas);
    // Seven plane waves a seventh of a half turn apart.
    let waves: [(f32, f32); 7] = std::array::from_fn(|i| {
        let a = i as f32 * PI / 7.0 + time * 0.015;
        (a.cos() * 55.0, a.sin() * 55.0)
    });
    canvas.paint(|x, y| {
        let (x, y) = ((x - 0.5) * wide, y - 0.5);
        let sum: f32 = waves.iter().map(|w| (x * w.0 + y * w.1 + time * 2.0).cos()).sum();
        let v = fold(sum + 7.0, 2.0) / 2.0;
        mix([0.04, 0.02, 0.15], [1.0, 0.75, 0.35], v)
    });
}

pub(crate) fn voronoi(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let wide = aspect(canvas);
    let seeds: [(f32, f32); 22] = std::array::from_fn(|i| {
        let n = i as i32;
        (fold(hash(n, 1) * 9.0 + time * (hash(n, 2) - 0.5) * 0.14, wide), fold(hash(n, 3) * 9.0 + time * (hash(n, 4) - 0.5) * 0.14, 1.0))
    });
    canvas.paint(|x, y| {
        let x = x * wide;
        let (mut first, mut second, mut which, mut next) = (9.0f32, 9.0f32, 0, 0);
        for (i, s) in seeds.iter().enumerate() {
            let far = (x - s.0).hypot(y - s.1);
            if far < first {
                (second, next, first, which) = (first, which, far, i);
            } else if far < second {
                (second, next) = (far, i);
            }
        }
        // How far it is to the line halfway between the two nearest seeds.
        let apart = (seeds[which].0 - seeds[next].0).hypot(seeds[which].1 - seeds[next].1).max(1e-4);
        let edge = ((second * second - first * first) / (2.0 * apart) * 260.0).min(1.0);
        rainbow(which as f32 * 0.618).map(|c| c * edge * (1.0 - first * 1.6).max(0.25))
    });
}

pub(crate) fn cynosure(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let (w, h) = size(canvas);
    canvas.clear([0.08, 0.08, 0.1]);
    for i in 0..60 {
        let age = time / 0.5 - (59 - i) as f32;
        if age < 0.0 {
            continue;
        }
        // Each rectangle keeps the place it was given until written over.
        let n = age.floor() as i32;
        let (wide, tall) = (w * (0.08 + 0.3 * hash(n, 1)), h * (0.08 + 0.35 * hash(n, 2)));
        let (x, y) = (hash(n, 3) * (w - wide), hash(n, 4) * (h - tall));
        let grow = (age.fract() * 3.0 + if i < 59 { 1.0 } else { 0.0 }).min(1.0);
        let colour = rainbow(n as f32 * 0.013).map(|c| c * 0.6 + 0.2);
        canvas.rect(x + 10.0, y + 12.0, wide * grow, tall * grow, [0.0; 3], 0.35);
        canvas.rect(x, y, wide * grow, tall * grow, colour, 1.0);
    }
}

pub(crate) fn deco(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let (w, h) = size(canvas);
    let turn = (time / 6.0) as i32;
    canvas.clear([0.05; 3]);
    // Halve rectangles again and again, a step at a time.
    let shown = ((time / 6.0).fract() * 14.0) as usize;
    let mut boxes = vec![(0.0, 0.0, w, h, 1u32)];
    let mut done = Vec::new();
    while let Some((x, y, wide, tall, n)) = boxes.pop() {
        let depth = (31 - n.leading_zeros()) as usize;
        let split = depth < shown.min(7) && (depth < 2 || hash(turn, n as i32) < 0.75);
        if !split {
            done.push((x, y, wide, tall, n));
            continue;
        }
        let part = 0.3 + 0.4 * hash(turn + 99, n as i32);
        if wide > tall {
            boxes.push((x, y, wide * part, tall, n * 2));
            boxes.push((x + wide * part, y, wide * (1.0 - part), tall, n * 2 + 1));
        } else {
            boxes.push((x, y, wide, tall * part, n * 2));
            boxes.push((x, y + tall * part, wide, tall * (1.0 - part), n * 2 + 1));
        }
    }
    for (x, y, wide, tall, n) in done {
        let glint = 0.85 + 0.15 * (time * 2.0 + n as f32).sin();
        canvas.rect(x + 2.0, y + 2.0, wide - 4.0, tall - 4.0, rainbow(hash(turn, n as i32 + 500)).map(|c| c * 0.75 * glint), 1.0);
    }
}

pub(crate) fn hypnowheel(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let wide = aspect(canvas);
    canvas.paint(|x, y| {
        let (x, y) = ((x - 0.5) * wide, y - 0.5);
        let (a, r) = (y.atan2(x), x.hypot(y));
        let one = (a * 12.0 + r * 18.0 - time * 1.7).sin() > 0.0;
        let two = (a * 9.0 - r * 26.0 + time * 1.1).sin() > 0.0;
        let colour = if one != two { rainbow(r * 0.6 - time * 0.05) } else { [0.02; 3] };
        colour.map(|c| c * (r * 9.0).min(1.0))
    });
}

pub(crate) fn rotozoom(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let wide = aspect(canvas);
    let zoom = 3.0 + 2.4 * (time * 0.43).sin();
    let (s, c) = (time * 0.31).sin_cos();
    canvas.paint(|x, y| {
        let (x, y) = ((x - 0.5) * wide * zoom, (y - 0.5) * zoom);
        let (u, v) = (x * c - y * s + time * 0.2, x * s + y * c);
        let odd = ((u * 3.0).floor() + (v * 3.0).floor()) as i64 & 1 == 0;
        let ball = ((u * 3.0).rem_euclid(1.0) - 0.5).hypot((v * 3.0).rem_euclid(1.0) - 0.5) < 0.3;
        match (odd, ball) {
            (true, false) => [0.95, 0.55, 0.1],
            (false, false) => [0.1, 0.12, 0.35],
            (true, true) => [0.2, 0.75, 0.7],
            (false, true) => [0.9, 0.9, 0.8],
        }
    });
}

pub(crate) fn marbling(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let wide = aspect(canvas);
    let t = time * 0.06;
    canvas.paint(|x, y| {
        let x = x * wide * 2.2;
        let y = y * 2.2;
        // Noise bent by noise gives the veins of marbled paper.
        let a = noise(x + t, y);
        let b = noise(x + 5.2, y - t);
        let v = noise(x + 3.0 * a, y + 3.0 * b + t);
        let vein = (v * 9.0).fract();
        let colour = [[0.95, 0.9, 0.78], [0.12, 0.3, 0.45], [0.75, 0.25, 0.2], [0.9, 0.65, 0.2]][(v * 9.0) as usize % 4];
        colour.map(|c| c * (0.8 + 0.2 * (vein * PI).sin()))
    });
}

pub(crate) fn pop_squares(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let (w, h) = size(canvas);
    canvas.clear([0.0; 3]);
    let cell = h / 12.0;
    for row in 0..12 {
        for column in 0..(w / cell) as i32 + 1 {
            let n = row * 131 + column;
            let v = 0.5 + 0.5 * (time * (0.6 + 1.8 * hash(n, 1)) + hash(n, 2) * TAU).sin();
            let colour = mix([0.03, 0.05, 0.25], [0.35, 0.75, 1.0], v * v);
            canvas.rect(column as f32 * cell + 1.0, row as f32 * cell + 1.0, cell - 2.0, cell - 2.0, colour, 1.0);
        }
    }
}

pub(crate) fn flurry(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0; 3]);
    let (w, h) = size(canvas);
    let centre = |t: f32| (w / 2.0 + (t * 0.9).sin() * w * 0.22 + (t * 2.3).sin() * w * 0.05, h / 2.0 + (t * 1.3).cos() * h * 0.22);
    for arm in 0..9 {
        for i in 0..70 {
            let age = i as f32 / 70.0;
            let t = time - age * 1.6;
            let a = arm as f32 / 9.0 * TAU + t * 1.8 + (t * 3.0 + arm as f32).sin() * 0.6;
            let at = centre(t);
            let out = age * h * 0.36;
            canvas.glow(at.0 + a.cos() * out, at.1 + a.sin() * out, h * (0.012 + 0.03 * age), rainbow(time * 0.05 + arm as f32 * 0.11), (1.0 - age) * 0.45);
        }
    }
}

pub(crate) fn sonar(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0, 0.04, 0.02]);
    let (w, h) = size(canvas);
    let (x, y, r) = (w / 2.0, h / 2.0, h * 0.44);
    let sweep = time * 1.4;
    for i in 0..90 {
        let a = sweep - i as f32 * 0.012;
        canvas.line((x, y), (x + a.cos() * r, y + a.sin() * r), 2.4, [0.1, 0.9, 0.35], 0.22 * (1.0 - i as f32 / 90.0));
    }
    let ink = [0.15, 0.7, 0.3];
    for ring in 1..=4 {
        for i in 0..200 {
            let a = i as f32 / 200.0 * TAU;
            let far = r * ring as f32 / 4.0;
            canvas.dot(x + a.cos() * far, y + a.sin() * far, 0.9, ink, 0.8);
        }
    }
    canvas.line((x - r, y), (x + r, y), 0.5, ink, 0.6);
    canvas.line((x, y - r), (x, y + r), 0.5, ink, 0.6);
    for n in 0..7 {
        let a = hash(n, 1) * TAU + (time * 0.02 * (hash(n, 2) - 0.5));
        let far = r * (0.2 + 0.75 * hash(n, 3));
        // An echo is bright as the beam passes and then dies away.
        let since = (sweep - a).rem_euclid(TAU);
        canvas.glow(x + a.cos() * far, y + a.sin() * far, h * 0.025, [0.6, 1.0, 0.7], (1.0 - since / TAU).powi(3));
    }
    canvas.line((x, y), (x + sweep.cos() * r, y + sweep.sin() * r), 1.4, [0.6, 1.0, 0.7], 1.0);
}

pub(crate) fn ridges(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0; 3]);
    let (w, h) = size(canvas);
    for line in 0..46 {
        let base = h * (0.14 + line as f32 * 0.0165);
        let points: Vec<(f32, f32)> = (0..=160)
            .map(|i| {
                let u = i as f32 / 160.0;
                let middle = (1.0 - ((u - 0.5) * 3.2).powi(2)).max(0.0);
                let rough = (noise(u * 22.0 + line as f32 * 7.3, time * 0.7 + line as f32) - 0.35).max(0.0);
                (w * (0.26 + 0.48 * u), base - middle * middle * rough * h * 0.2 - noise(u * 60.0, time + line as f32) * 2.0)
            })
            .collect();
        // What lies below a ridge hides the lines behind it.
        let mut under = points.clone();
        under.extend([(w * 0.74, base + h * 0.02), (w * 0.26, base + h * 0.02)]);
        canvas.polygon(&under, [0.0; 3], 1.0);
        for pair in points.windows(2) {
            canvas.line(pair[0], pair[1], 0.7, [0.95; 3], 1.0);
        }
    }
}

pub(crate) fn film_leader(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let (w, h) = size(canvas);
    let count = 8 - (time as u32 % 7);
    let part = time.fract();
    let flicker = 0.92 + 0.08 * hash((time * 18.0) as i32, 1);
    canvas.clear([0.72 * flicker; 3]);
    let (x, y, r) = (w / 2.0, h / 2.0, h * 0.34);
    let mut wedge = vec![(x, y)];
    for i in 0..=60 {
        let a = part * i as f32 / 60.0 * TAU - PI / 2.0;
        wedge.push((x + a.cos() * w, y + a.sin() * w));
    }
    canvas.polygon(&wedge, [0.45; 3], 0.8);
    canvas.line((0.0, y), (w, y), 1.2, [0.08; 3], 1.0);
    canvas.line((x, 0.0), (x, h), 1.2, [0.08; 3], 1.0);
    for ring in [r, r * 0.86] {
        for i in 0..120 {
            let at = |i: i32| {
                let a = i as f32 / 120.0 * TAU;
                (x + a.cos() * ring, y + a.sin() * ring)
            };
            canvas.line(at(i), at(i + 1), 2.4, [0.97; 3], 1.0);
        }
    }
    caption(canvas, &count.to_string(), (r * 1.3) as u32, x, y - r * 0.82, [0.06; 3]);
    for i in 0..3 {
        let n = (time * 18.0) as i32 * 3 + i;
        canvas.dot(hash(n, 2) * w, hash(n, 3) * h, 1.0 + 3.0 * hash(n, 4), [0.05; 3], 0.8);
    }
}

/// A circle as its curvature and its curvature times its centre.
type Circle = [f32; 3];

fn pack(three: [Circle; 3], opposite: Circle, out: &mut Vec<Circle>) {
    // Descartes: the two circles touching three add up to twice their sum.
    let next: Circle = std::array::from_fn(|k| 2.0 * (three[0][k] + three[1][k] + three[2][k]) - opposite[k]);
    if next[0] > 110.0 {
        return;
    }
    out.push(next);
    let [a, b, c] = three;
    pack([a, b, next], c, out);
    pack([a, c, next], b, out);
    pack([b, c, next], a, out);
}

/// The Apollonian gasket inside a circle of radius one.
pub(crate) fn gasket() -> Vec<Circle> {
    let (outer, a, b) = ([-1.0, 0.0, 0.0], [2.0, 1.0, 0.0], [2.0, -1.0, 0.0]);
    let (c, d) = ([3.0, 0.0, 2.0], [3.0, 0.0, -2.0]);
    let mut all = vec![a, b, c, d];
    for top in [c, d] {
        pack([outer, a, top], b, &mut all);
        pack([outer, b, top], a, &mut all);
        pack([a, b, top], outer, &mut all);
    }
    all
}

pub(crate) fn apollonian(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.04, 0.02, 0.08], [0.0, 0.0, 0.02]);
    let (w, h) = size(canvas);
    let r = h * 0.47;
    canvas.dot(w / 2.0, h / 2.0, r, [0.15, 0.12, 0.25], 1.0);
    let (s, c) = (time * 0.12).sin_cos();
    for circle in gasket() {
        let k = circle[0];
        let (x, y) = (circle[1] / k, circle[2] / k);
        let at = (w / 2.0 + (x * c - y * s) * r, h / 2.0 + (x * s + y * c) * r);
        canvas.dot(at.0, at.1, (r / k - 0.7).max(0.4), rainbow(k.ln() * 0.19 + time * 0.04), 1.0);
    }
}

/// Where a queen stands in each row after each try, until all eight are safe.
pub(crate) fn queens_tries() -> Vec<Vec<usize>> {
    let mut tries = Vec::new();
    let mut rows: Vec<usize> = Vec::new();
    let mut column = 0;
    while rows.len() < 8 {
        if column == 8 {
            column = rows.pop().map_or(0, |c| c + 1);
            continue;
        }
        let row = rows.len();
        let safe = rows.iter().enumerate().all(|(r, &c)| c != column && c.abs_diff(column) != row - r);
        rows.push(column);
        tries.push(rows.clone());
        if safe {
            column = 0;
        } else {
            rows.pop();
            column += 1;
        }
    }
    tries
}

pub(crate) fn queens(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.1, 0.08, 0.14], [0.03, 0.02, 0.05]);
    let (w, h) = size(canvas);
    let cell = (h * 0.096).min(w * 0.11);
    let (left, top) = (w / 2.0 - cell * 4.0, h / 2.0 - cell * 4.0);
    let tries = queens_tries();
    // Run through the search, rest on the answer, begin again.
    let step = (time.rem_euclid(tries.len() as f32 / 12.0 + 6.0) * 12.0) as usize;
    let now = &tries[step.min(tries.len() - 1)];
    canvas.glow(w / 2.0, h / 2.0, cell * 7.0, [0.55, 0.4, 0.75], 0.35);
    canvas.rect(left - 16.0, top - 16.0, cell * 8.0 + 32.0, cell * 8.0 + 32.0, [0.34, 0.2, 0.12], 1.0);
    canvas.rect(left - 4.0, top - 4.0, cell * 8.0 + 8.0, cell * 8.0 + 8.0, [0.85, 0.68, 0.35], 1.0);
    for i in 0..64 {
        let colour = if (i % 8 + i / 8) % 2 == 0 { [0.9, 0.85, 0.72] } else { [0.5, 0.33, 0.24] };
        canvas.rect(left + (i % 8) as f32 * cell, top + (i / 8) as f32 * cell, cell, cell, colour, 1.0);
    }
    let middle = |row: usize, column: usize| (left + (column as f32 + 0.5) * cell, top + (row as f32 + 0.5) * cell);
    // A red line joins the newest queen to each one it is attacked by.
    if let Some(&column) = now.last() {
        let row = now.len() - 1;
        for (r, &c) in now[..row].iter().enumerate() {
            if c == column || c.abs_diff(column) == row - r {
                canvas.line(middle(row, column), middle(r, c), 3.5, [1.0, 0.15, 0.1], 0.8);
            }
        }
    }
    let found = now.len() == 8 && step >= tries.len() - 1;
    let note = if found { "Solved: no queen attacks another".to_string() } else { format!("Try {} of {}", step.min(tries.len() - 1) + 1, tries.len()) };
    caption(canvas, &note, (cell * 0.36) as u32, w / 2.0, top + cell * 8.0 + 24.0, [0.95, 0.9, 0.8]);
    for (row, &column) in now.iter().enumerate() {
        let attacked = now.iter().enumerate().any(|(r, &c)| r != row && (c == column || c.abs_diff(column) == r.abs_diff(row)));
        let ink = if attacked { [0.85, 0.12, 0.12] } else if found { [0.95, 0.68, 0.1] } else { [0.12, 0.1, 0.2] };
        canvas.ellipse(left + (column as f32 + 0.5) * cell + 3.0, top + (row as f32 + 0.82) * cell, cell * 0.36, cell * 0.08, [0.0; 3], 0.35);
        let (x, y) = (left + (column as f32 + 0.5) * cell, top + (row as f32 + 0.5) * cell);
        // A crown with three points.
        canvas.polygon(&[(x - cell * 0.3, y + cell * 0.22), (x - cell * 0.34, y - cell * 0.2), (x - cell * 0.14, y), (x, y - cell * 0.28), (x + cell * 0.14, y), (x + cell * 0.34, y - cell * 0.2), (x + cell * 0.3, y + cell * 0.22)], ink, 1.0);
        canvas.rect(x - cell * 0.3, y + cell * 0.26, cell * 0.6, cell * 0.08, ink, 1.0);
        for (dx, dy) in [(-0.34, -0.22), (0.0, -0.31), (0.34, -0.22)] {
            canvas.sphere(x + cell * dx, y + cell * dy, cell * 0.075, ink.map(|v| v * 0.7 + 0.3), (-1.0, -1.0));
        }
    }
}
