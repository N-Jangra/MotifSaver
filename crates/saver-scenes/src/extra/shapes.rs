//! More geometry.

use crate::anim::{size, sky};
use crate::art::{mix, Backdrop};
use crate::draw::{rainbow, Rgb};
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

fn night(canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.05, 0.03, 0.11], [0.0, 0.01, 0.04]);
}

/// Turns a point about two axes and views it from a little way off.
fn view(canvas: &Canvas, p: [f32; 3], a: f32, b: f32, scale: f32) -> (f32, f32, f32) {
    let (w, h) = size(canvas);
    let (x, z) = (p[0] * a.cos() - p[2] * a.sin(), p[0] * a.sin() + p[2] * a.cos());
    let (y, z) = (p[1] * b.cos() - z * b.sin(), p[1] * b.sin() + z * b.cos());
    let near = 4.0 / (4.0 - z);
    (w / 2.0 + x * near * h * scale, h / 2.0 + y * near * h * scale, z)
}

/// A line between two seen points, fainter when further away.
fn rod(canvas: &mut Canvas, a: (f32, f32, f32), b: (f32, f32, f32), wide: f32, colour: Rgb) {
    let near = ((a.2 + b.2) / 2.0 * 0.45 + 0.65).clamp(0.2, 1.0);
    canvas.line((a.0, a.1), (b.0, b.1), wide, colour, near);
}

pub(crate) fn wire_globe(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let at = |canvas: &Canvas, lat: f32, lon: f32| {
        view(canvas, [lat.cos() * lon.cos(), lat.sin(), lat.cos() * lon.sin()], time * 0.45, -0.45, 0.34)
    };
    for i in 0..18 {
        let lon = i as f32 / 18.0 * TAU;
        for k in 0..32 {
            let lat = |k: i32| k as f32 / 32.0 * PI - PI / 2.0;
            rod(canvas, at(canvas, lat(k), lon), at(canvas, lat(k + 1), lon), 0.9, rainbow(0.45 + i as f32 / 60.0));
        }
    }
    for i in 1..9 {
        let lat = i as f32 / 9.0 * PI - PI / 2.0;
        for k in 0..48 {
            let lon = |k: i32| k as f32 / 48.0 * TAU;
            rod(canvas, at(canvas, lat, lon(k)), at(canvas, lat, lon(k + 1)), 0.9, rainbow(0.6 + i as f32 / 40.0));
        }
    }
}

pub(crate) fn torus_knot(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    // Winds twice one way and three times the other, then other pairs.
    let (p, q) = [(2.0, 3.0), (3.0, 4.0), (2.0, 5.0), (3.0, 5.0)][(time / 14.0) as usize % 4];
    let point = |t: f32| {
        let r = 1.0 + 0.45 * (q * t).cos();
        [r * (p * t).cos() * 0.72, r * (p * t).sin() * 0.72, 0.45 * (q * t).sin()]
    };
    let mut beads: Vec<_> = (0..700)
        .map(|i| {
            let t = i as f32 / 700.0 * TAU;
            (view(canvas, point(t), time * 0.5, (time * 0.23).sin() * 0.7, 0.34), i)
        })
        .collect();
    beads.sort_by(|a, b| a.0 .2.total_cmp(&b.0 .2));
    let h = canvas.height as f32;
    for ((x, y, z), i) in beads {
        let colour = rainbow(i as f32 / 700.0 + time * 0.06).map(|v| v * (0.65 + z * 0.3).clamp(0.2, 1.0));
        canvas.dot(x, y, h * (0.014 + z * 0.004).max(0.006), colour, 1.0);
    }
}

pub(crate) fn hypercube(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (a, b) = (time * 0.5, time * 0.31);
    let corner = |canvas: &Canvas, n: usize| {
        let mut p: [f32; 4] = std::array::from_fn(|k| if n >> k & 1 == 1 { 1.0 } else { -1.0 });
        (p[0], p[3]) = (p[0] * a.cos() - p[3] * a.sin(), p[0] * a.sin() + p[3] * a.cos());
        (p[1], p[2]) = (p[1] * b.cos() - p[2] * b.sin(), p[1] * b.sin() + p[2] * b.cos());
        // From four dimensions to three, the further side drawn smaller.
        let near = 2.4 / (3.0 - p[3]);
        view(canvas, [p[0] * near * 0.6, p[1] * near * 0.6, p[2] * near * 0.6], time * 0.2, -0.35, 0.3)
    };
    let h = canvas.height as f32;
    for n in 0..16 {
        for axis in 0..4 {
            if n >> axis & 1 == 0 {
                rod(canvas, corner(canvas, n), corner(canvas, n | 1 << axis), 1.6, rainbow(axis as f32 / 4.0 + 0.1));
            }
        }
    }
    for n in 0..16 {
        let at = corner(canvas, n);
        canvas.dot(at.0, at.1, h * 0.009, [1.0; 3], 0.9);
    }
}

pub(crate) fn roses(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    let petals = [2.0, 3.0, 4.0, 5.0, 7.0];
    let which = (time / 9.0) as usize;
    let k = petals[which % petals.len()];
    let drawn = (time / 9.0).fract() * 1.5;
    for ring in 0..3 {
        let reach = h * (0.45 - 0.13 * ring as f32);
        let steps = (drawn.min(1.0) * 600.0) as i32;
        let at = |i: i32| {
            let a = i as f32 / 600.0 * TAU;
            let r = (k * a).cos() * reach;
            let turn = a + time * 0.15 * if ring % 2 == 0 { 1.0 } else { -1.0 };
            (w / 2.0 + turn.cos() * r, h / 2.0 + turn.sin() * r)
        };
        for i in 0..steps {
            canvas.line(at(i), at(i + 1), 1.4, rainbow(i as f32 / 600.0 * 0.5 + ring as f32 * 0.25 + which as f32 * 0.17), 0.95);
        }
    }
}

pub(crate) fn dragon(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    // The turn at step n is given by the bit above its lowest set bit.
    let mut at = (0i32, 0i32);
    let mut heading = 0usize;
    let mut points = vec![at];
    for n in 1..=1u32 << 12 {
        let (dx, dy) = [(1, 0), (0, 1), (-1, 0), (0, -1)][heading];
        at = (at.0 + dx, at.1 + dy);
        points.push(at);
        let left = n >> (n.trailing_zeros() + 1) & 1 == 1;
        heading = (heading + if left { 3 } else { 1 }) % 4;
    }
    let low = points.iter().fold((0, 0), |a, p| (a.0.min(p.0), a.1.min(p.1)));
    let high = points.iter().fold((0, 0), |a, p| (a.0.max(p.0), a.1.max(p.1)));
    let step = (w * 0.9 / (high.0 - low.0) as f32).min(h * 0.9 / (high.1 - low.1) as f32);
    let seen = |p: (i32, i32)| {
        (w / 2.0 + (p.0 as f32 - (low.0 + high.0) as f32 / 2.0) * step, h / 2.0 + (p.1 as f32 - (low.1 + high.1) as f32 / 2.0) * step)
    };
    let grown = ((time / 20.0).fract() * 1.2).min(1.0);
    for i in 0..(grown * (points.len() - 1) as f32) as usize {
        let along = i as f32 / points.len() as f32;
        canvas.line(seen(points[i]), seen(points[i + 1]), 0.9, rainbow(along + time * 0.03), 1.0);
    }
}

/// The point `d` steps along a Hilbert curve on a grid `side` cells wide.
pub(crate) fn hilbert_point(side: u32, d: u32) -> (u32, u32) {
    let (mut x, mut y, mut left) = (0, 0, d);
    let mut block = 1;
    while block < side {
        let right = 1 & (left / 2);
        let up = 1 & (left ^ right);
        if up == 0 {
            if right == 1 {
                (x, y) = (block - 1 - x, block - 1 - y);
            }
            (x, y) = (y, x);
        }
        x += block * right;
        y += block * up;
        left /= 4;
        block *= 2;
    }
    (x, y)
}

pub(crate) fn hilbert(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    let (round, part) = ((time / 12.0) as usize, (time / 12.0).fract());
    let side = [8u32, 16, 32, 64][round % 4];
    let gap = h * 0.92 / side as f32;
    let left = (w - gap * (side - 1) as f32) / 2.0;
    let seen = |d: u32| {
        let p = hilbert_point(side, d);
        (left + p.0 as f32 * gap, h * 0.04 + gap / 2.0 + p.1 as f32 * gap)
    };
    let grown = ((part * 1.25).min(1.0) * (side * side - 1) as f32) as u32;
    for d in 0..grown {
        let colour = rainbow(d as f32 / (side * side) as f32 + time * 0.04);
        canvas.line(seen(d), seen(d + 1), (gap * 0.09).max(0.7), colour, 1.0);
    }
    let head = seen(grown);
    canvas.glow(head.0, head.1, 18.0, [1.0; 3], 1.0);
}

pub(crate) fn truchet(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    let tile = h / 8.0;
    for row in 0..8 {
        for column in 0..(w / tile) as i32 + 1 {
            let (x, y) = (column as f32 * tile, row as f32 * tile);
            // Every so often a tile turns a quarter.
            let n = row * 97 + column;
            let beat = time * 0.25 + hash(n, 1) * 4.0;
            let turns = beat.floor() + ((beat.fract() * 4.0).min(1.0));
            let quarter = turns * PI / 2.0 + (hash(n, 2) * 4.0).floor() * PI / 2.0;
            let centre = (x + tile / 2.0, y + tile / 2.0);
            for half in [0.0, PI] {
                let base = quarter + half;
                let pivot = (centre.0 + (base + PI / 4.0).cos() * tile * 0.707, centre.1 + (base + PI / 4.0).sin() * tile * 0.707);
                let at = |i: i32| {
                    let a = base + PI + i as f32 / 10.0 * PI / 2.0;
                    (pivot.0 + a.cos() * tile / 2.0, pivot.1 + a.sin() * tile / 2.0)
                };
                let colour = rainbow((column + row) as f32 * 0.035 + time * 0.05);
                for i in 0..10 {
                    canvas.line(at(i), at(i + 1), tile * 0.07, colour, 1.0);
                }
            }
        }
    }
}

pub(crate) fn superformula(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    for layer in 0..9 {
        let t = time - layer as f32 * 0.22;
        let lobes = 3.0 + ((t / 8.0) as i32).rem_euclid(6) as f32;
        let next = 3.0 + ((t / 8.0) as i32 + 1).rem_euclid(6) as f32;
        let blend = ((t / 8.0).rem_euclid(1.0) * 4.0 - 3.0).max(0.0);
        let (n1, n2) = (1.2 + (t * 0.4).sin() * 0.7, 3.0 + (t * 0.3).cos() * 2.0);
        let radius = |a: f32, m: f32| {
            let part = (m * a / 4.0).cos().abs().powf(n2) + (m * a / 4.0).sin().abs().powf(n2);
            part.powf(-1.0 / n1.max(0.3))
        };
        let samples: Vec<(f32, f32)> = (0..=240)
            .map(|i| {
                let a = i as f32 / 240.0 * TAU;
                let r = radius(a, lobes) * (1.0 - blend) + radius(a, next) * blend;
                (a + t * 0.2, r)
            })
            .collect();
        let widest = samples.iter().map(|s| s.1).fold(0.01, f32::max);
        let reach = h * (0.47 - layer as f32 * 0.035) / widest;
        let seen = |s: (f32, f32)| (w / 2.0 + s.0.cos() * s.1 * reach, h / 2.0 + s.0.sin() * s.1 * reach);
        for pair in samples.windows(2) {
            canvas.line(seen(pair[0]), seen(pair[1]), 1.0, rainbow(layer as f32 * 0.07 + time * 0.05), 1.0 - layer as f32 * 0.07);
        }
    }
}

pub(crate) fn star_polygons(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    let columns = 4;
    for n in 0..8 {
        // {points / skip}: join every skip-th point round a circle.
        let (points, skip) = [(5, 2), (6, 2), (7, 2), (7, 3), (8, 3), (9, 4), (10, 3), (12, 5)][n];
        let cell = (w / columns as f32).min(h / 2.0);
        let cx = w / 2.0 + ((n % columns) as f32 - 1.5) * cell;
        let cy = h / 2.0 + ((n / columns) as f32 - 0.5) * cell;
        let turn = time * 0.3 * if n % 2 == 0 { 1.0 } else { -1.0 };
        let at = |k: usize| {
            let a = k as f32 / points as f32 * TAU + turn;
            (cx + a.cos() * cell * 0.38, cy + a.sin() * cell * 0.38)
        };
        let colour = rainbow(n as f32 / 8.0 + time * 0.03);
        let drawn = (time * 2.0 + n as f32).rem_euclid(points as f32 + 3.0);
        // When the two share a factor the star is several shapes, each
        // started one point further on.
        let each = points / gcd(points, skip);
        for k in 0..points {
            let start = k / each;
            let (from, to) = (at(start + k % each * skip), at(start + (k % each + 1) * skip));
            canvas.line(from, to, 1.5, colour, if (k as f32) < drawn { 1.0 } else { 0.2 });
            canvas.dot(from.0, from.1, 3.5, [1.0; 3], 0.9);
        }
    }
}

fn gcd(a: usize, b: usize) -> usize {
    if b == 0 { a } else { gcd(b, a % b) }
}

pub(crate) fn mobius(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let point = |u: f32, v: f32| {
        let r = 1.0 + v * (u / 2.0).cos();
        [r * u.cos(), v * (u / 2.0).sin(), r * u.sin()]
    };
    const AROUND: usize = 80;
    let mut faces = Vec::new();
    for i in 0..AROUND {
        let u = |i: usize| i as f32 / AROUND as f32 * TAU;
        let corners = [point(u(i), -0.42), point(u(i + 1), -0.42), point(u(i + 1), 0.42), point(u(i), 0.42)]
            .map(|p| view(canvas, p, time * 0.4, -0.65, 0.29));
        let depth: f32 = corners.iter().map(|c| c.2).sum::<f32>() / 4.0;
        faces.push((depth, i, corners));
    }
    faces.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (depth, i, c) in faces {
        let shade = (0.62 + depth * 0.3).clamp(0.25, 1.0);
        let colour = mix([0.0; 3], rainbow(i as f32 / AROUND as f32 + time * 0.04), shade);
        canvas.polygon(&c.map(|c| (c.0, c.1)), colour, 1.0);
        canvas.line((c[0].0, c[0].1), (c[1].0, c[1].1), 1.0, [1.0; 3], 0.7);
        canvas.line((c[3].0, c[3].1), (c[2].0, c[2].1), 1.0, [1.0; 3], 0.7);
    }
}
