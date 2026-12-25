//! More flights: through gates, roads, caves and clouds.

use super::space::{seen, Faces, Point};
use crate::anim::{size, sky};
use crate::art::{mix, noise, Backdrop};
use crate::draw::{rainbow, Rgb};
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

/// The time wrapped to an hour, so that counting with it never overflows.
fn clock(time: f32) -> f32 {
    if time.is_finite() { time.rem_euclid(3600.0) } else { 0.0 }
}

/// The things passing by, farthest first: their number and their distance.
fn passing(gone: f32, count: i32, gap: f32, near: f32) -> impl DoubleEndedIterator<Item = (i32, f32)> {
    let first = (gone / gap).floor() as i32;
    (0..count).rev().map(move |n| {
        let number = first + n;
        (number, number as f32 * gap - gone + near)
    })
}

fn quad(canvas: &mut Canvas, corners: [Point; 4], colour: Rgb) {
    let flat = corners.map(|p| seen(canvas, p));
    canvas.polygon(&flat, colour, 1.0);
}

/// Each pixel as a point measured in screen heights from the middle.
fn per_pixel(canvas: &mut Canvas, colour: impl Fn(f32, f32) -> Rgb) {
    let wide = canvas.width as f32 / canvas.height as f32;
    canvas.paint(|x, y| colour((x - 0.5) * wide, y - 0.5));
}

/// Red gates over a stone path at dusk.
pub(crate) fn torii_path(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let time = clock(time);
    const HAZE: Rgb = [0.93, 0.52, 0.42];
    sky(canvas, back, [0.1, 0.08, 0.25], [1.0, 0.62, 0.42]);
    let (w, h) = size(canvas);
    canvas.glow(w / 2.0, h * 0.47, h * 0.36, [1.0, 0.9, 0.65], 0.9);
    for (far, colour) in [(0, [0.42, 0.22, 0.34]), (1, [0.24, 0.13, 0.24])] {
        let mut x = 0.0;
        while x < w {
            let ridge = 0.04 + noise(x / h * 3.0 + far as f32 * 9.0, 0.5) * (0.17 - far as f32 * 0.07);
            canvas.rect(x, h * (0.5 - ridge), 2.0, h * ridge, colour, 1.0);
            x += 2.0;
        }
    }
    canvas.rect(0.0, h * 0.5, w, h * 0.5, [0.13, 0.1, 0.13], 1.0);
    let sway = (time * 0.5).sin() * 0.12;
    let bend = |z: f32| ((time * 0.17).sin() * z * z * 0.006 - sway, (time * 3.6).sin() * 0.025);
    let fog = |colour: Rgb, z: f32| mix(colour, HAZE, ((z - 2.0) / 22.0).max(0.0).powf(0.8));
    let gone = time * 1.8;
    // The flagstones.
    for (n, z) in passing(gone, 40, 0.6, 0.45) {
        let z = z.max(0.3);
        let (a, b) = (bend(z), bend(z + 0.6));
        for k in 0..3 {
            let left = -0.9 + k as f32 * 0.6 + if n % 2 == 0 { 0.08 } else { -0.08 };
            let stone = [0.45, 0.39, 0.4].map(|c| c * (0.75 + 0.4 * hash(n, k)));
            let y = -1.2;
            quad(canvas, [
                [left + 0.03 + a.0, y + a.1, z + 0.04],
                [left + 0.57 + a.0, y + a.1, z + 0.04],
                [left + 0.57 + b.0, y + b.1, z + 0.56],
                [left + 0.03 + b.0, y + b.1, z + 0.56],
            ], fog(stone, z));
        }
    }
    for (n, z) in passing(gone, 17, 1.5, 0.7).filter(|p| p.1 > 0.45) {
        let (bx, by) = bend(z);
        let shade = 0.88 + 0.12 * hash(n, 5);
        let red = fog([0.86 * shade, 0.17 * shade, 0.08], z);
        let dark = fog([0.1, 0.05, 0.07], z);
        let at = |x: f32, y: f32| [bx + x, by + y, z];
        for side in [-1.0, 1.0] {
            quad(canvas, [at(side * 1.42, -1.2), at(side * 1.18, -1.2), at(side * 1.15, 1.18), at(side * 1.33, 1.18)], red);
            quad(canvas, [at(side * 1.47, -1.2), at(side * 1.13, -1.2), at(side * 1.13, -0.95), at(side * 1.47, -0.95)], dark);
        }
        quad(canvas, [at(-1.55, 0.72), at(1.55, 0.72), at(1.55, 0.9), at(-1.55, 0.9)], red);
        quad(canvas, [at(-0.09, 0.9), at(0.09, 0.9), at(0.09, 1.18), at(-0.09, 1.18)], red);
        // The top beam, its ends turned up.
        let beam = |low: f32, high: f32, long: f32| {
            let lift = |x: f32| 0.2 * (x / long).powi(4);
            let mut points: Vec<(f32, f32)> = (0..=10).map(|i| (i as f32 / 5.0 - 1.0) * long).map(|x| (x, low + lift(x))).collect();
            points.extend((0..=10).rev().map(|i| (i as f32 / 5.0 - 1.0) * long * 1.04).map(|x| (x, high + lift(x))));
            points
        };
        for (low, high, long, colour) in [(1.18, 1.36, 1.74, red), (1.36, 1.5, 1.82, dark)] {
            let flat: Vec<_> = beam(low, high, long).iter().map(|&(x, y)| seen(canvas, at(x, y))).collect();
            canvas.polygon(&flat, colour, 1.0);
        }
        // Stone lanterns stand between the gates.
        if n % 2 == 0 {
            let side = if n % 4 == 0 { -1.0 } else { 1.0 };
            let x = side * 0.98;
            quad(canvas, [at(x - 0.04, -1.2), at(x + 0.04, -1.2), at(x + 0.04, -0.75), at(x - 0.04, -0.75)], dark);
            quad(canvas, [at(x - 0.11, -0.75), at(x + 0.11, -0.75), at(x + 0.11, -0.52), at(x - 0.11, -0.52)], fog([1.0, 0.82, 0.4], z * 0.5));
            quad(canvas, [at(x - 0.18, -0.52), at(x + 0.18, -0.52), at(x + 0.03, -0.39), at(x - 0.03, -0.39)], dark);
            let flame = seen(canvas, at(x, -0.63));
            let flicker = 0.55 + 0.08 * (time * 7.0 + n as f32).sin();
            canvas.glow(flame.0, flame.1, (h * 0.34 / z).min(h * 0.22), [1.0, 0.66, 0.25], flicker * (1.0 - z / 26.0));
        }
    }
    // Petals on the air.
    for (n, z) in passing(time * 2.4, 90, 0.11, 0.4) {
        let x = (hash(n, 1) - 0.5) * 3.4 + (time * 1.3 + n as f32).sin() * 0.15;
        let y = (hash(n, 2) * 2.6 - time * 0.25).rem_euclid(2.6) - 1.2;
        let p = seen(canvas, [x, y, z]);
        canvas.ellipse(p.0, p.1, (h * 0.012 / z).clamp(1.0, 9.0), (h * 0.007 / z).clamp(0.8, 5.0), [1.0, 0.74, 0.8], (1.0 - z / 10.0).clamp(0.0, 0.95));
    }
}

/// A road under a mountain, with traffic drawing light behind it.
pub(crate) fn highway_tunnel(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let time = clock(time);
    const HAZE: Rgb = [0.2, 0.12, 0.07];
    canvas.clear(HAZE);
    let (w, h) = size(canvas);
    let curve = (time * 0.21).sin() * 0.008;
    let at = |x: f32, y: f32, z: f32| [x + curve * z * z, y, z.max(0.3)];
    let fog = |colour: Rgb, z: f32| mix(colour, HAZE, (z / 34.0).max(0.0).powf(0.9));
    let gone = time * 7.0;
    // The round of the roof, from the right kerb over to the left.
    let arch = |i: usize| {
        let a = -0.25 + i as f32 / 14.0 * (PI + 0.5);
        (a.cos() * 2.6, a.sin() * 2.1 - 0.45)
    };
    for (n, z) in passing(gone, 34, 1.0, 0.35) {
        for i in 0..14 {
            let (a, b) = (arch(i), arch(i + 1));
            let base = if i < 3 || i > 10 { [0.52, 0.45, 0.35] } else { [0.27, 0.24, 0.23] };
            let shade = if n % 2 == 0 { 1.0 } else { 0.86 } * (0.92 + 0.16 * hash(n, i as i32));
            quad(canvas, [at(a.0, a.1, z), at(b.0, b.1, z), at(b.0, b.1, z + 1.0), at(a.0, a.1, z + 1.0)], fog(base.map(|c| c * shade), z));
        }
        quad(canvas, [at(-2.55, -1.0, z), at(2.55, -1.0, z), at(2.55, -1.0, z + 1.0), at(-2.55, -1.0, z + 1.0)], fog([0.09, 0.09, 0.11], z));
        for x in [-2.2, 2.2] {
            quad(canvas, [at(x - 0.04, -0.99, z), at(x + 0.04, -0.99, z), at(x + 0.04, -0.99, z + 1.0), at(x - 0.04, -0.99, z + 1.0)], fog([0.9, 0.9, 0.85], z));
        }
        if n % 3 != 0 {
            quad(canvas, [at(-0.05, -0.99, z), at(0.05, -0.99, z), at(0.05, -0.99, z + 0.8), at(-0.05, -0.99, z + 0.8)], fog([0.95, 0.75, 0.2], z));
        }
        // Sodium lamps along both shoulders of the roof.
        for i in [4, 10] {
            let (x, y) = arch(i);
            let (from, to) = (seen(canvas, at(x * 0.97, y * 0.97, z + 0.15)), seen(canvas, at(x * 0.97, y * 0.97, z + 0.75)));
            let fade = (1.0 - z / 36.0).clamp(0.0, 1.0);
            canvas.glow((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0, (h * 0.2 / z).min(h * 0.16), [1.0, 0.62, 0.18], fade * 0.55);
            canvas.line(from, to, (h * 0.012 / z).clamp(0.6, 8.0), fog([1.0, 0.9, 0.55], z * 0.5), 1.0);
        }
    }
    // Tail lights going our way, head lights coming.
    for car in 0..5 {
        let coming = car < 2;
        let speed = if coming { -11.0 - car as f32 * 3.0 } else { 1.5 + hash(car, 7) * 3.0 };
        let z = (hash(car, 8) * 30.0 + time * speed).rem_euclid(30.0) + 1.6;
        let lane = if coming { -1.15 } else { 1.15 };
        let colour = if coming { [0.95, 0.97, 1.0] } else { [1.0, 0.08, 0.05] };
        let trail = if coming { 3.5 } else { -1.3 };
        let fade = ((31.6 - z) / 6.0).clamp(0.0, 1.0) * ((z - 1.6) / 1.5).clamp(0.0, 1.0);
        for side in [-0.34, 0.34] {
            let mut last = seen(canvas, at(lane + side, -0.62, z));
            let lamp = last;
            for k in 1..=10 {
                let next = seen(canvas, at(lane + side, -0.62, (z + trail * k as f32 / 10.0).max(1.0)));
                canvas.line(last, next, (h * 0.012 / z).clamp(0.5, 6.0), colour, fade * (1.0 - k as f32 / 11.0) * 0.8);
                last = next;
            }
            canvas.glow(lamp.0, lamp.1, (h * 0.18 / z).clamp(3.0, h * 0.11), colour, fade * 0.8);
            canvas.dot(lamp.0, lamp.1, (h * 0.02 / z).clamp(0.8, 9.0), mix(colour, [1.0; 3], 0.35), fade);
        }
    }
    canvas.glow(w / 2.0 + curve * 900.0 * h / 30.0, h * 0.5, h * 0.12, [1.0, 0.7, 0.35], 0.35);
}

/// Falling down a round well lined with books.
pub(crate) fn book_well(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let time = clock(time);
    let pixel = 1.0 / canvas.height as f32;
    let bend = ((time * 0.29).sin() * 0.16, (time * 0.21).cos() * 0.11);
    per_pixel(canvas, |x, y| {
        let far = (1.0 - x.hypot(y) * 1.6).max(0.0);
        let (x, y) = (x - bend.0 * far * far, y - bend.1 * far * far);
        let r = x.hypot(y).max(0.012);
        let deep = 0.75 / r + time * 0.75;
        let turn = (y.atan2(x) / TAU + time * 0.012).rem_euclid(1.0);
        let (row, v) = (deep.floor() as i32, deep.fract());
        // The size of one pixel along the shelf and down the well.
        let (pu, pv) = (pixel / (r * TAU), 0.75 * pixel / (r * r));
        let u = turn * 70.0 + hash(row, 9);
        let pu = pu * 70.0;
        // Uneven widths: each edge between books is nudged.
        let edge = |i: i32| i as f32 + (hash(row, i.rem_euclid(70)) - 0.5) * 0.6;
        let mut i = u.floor() as i32;
        if u < edge(i) { i -= 1 } else if u >= edge(i + 1) { i += 1 }
        let book = i.rem_euclid(70);
        let pick = hash(book, row + 31);
        let cover: Rgb = [[0.62, 0.12, 0.12], [0.1, 0.32, 0.52], [0.13, 0.4, 0.24], [0.75, 0.55, 0.18], [0.42, 0.18, 0.4], [0.82, 0.74, 0.58], [0.5, 0.27, 0.13]][(pick * 6.99) as usize];
        let (left, right) = (u - edge(i), edge(i + 1) - u);
        let round = (left.min(right) * 3.0).clamp(0.0, 1.0);
        let mut spine = cover.map(|c| c * (0.55 + 0.45 * round));
        // Gilt bands near the top and bottom of the spine.
        let top = 0.16 + 0.3 * hash(book, row + 77);
        let gilt = |at: f32| ((0.025 - (v - at).abs()) / pv.max(0.001) + 0.5).clamp(0.0, 1.0) * (1.0 - pv * 14.0).clamp(0.0, 1.0);
        spine = mix(spine, [0.95, 0.8, 0.42], gilt(top + 0.1).max(gilt(0.76)) * 0.85);
        let shadow: Rgb = [0.1, 0.055, 0.035];
        let mut colour = mix(shadow, spine, ((v - top) / pv + 0.5).clamp(0.0, 1.0) * (left.min(right) / pu).clamp(0.0, 1.0));
        // Books too thin to see melt into one shade.
        colour = mix(colour, [0.32, 0.2, 0.15], (pu - 0.35) * 2.0);
        // The shelf board and its lit front edge.
        let board = ((v - 0.86) / pv + 0.5).clamp(0.0, 1.0);
        let wood = if v > 0.95 { [0.3, 0.16, 0.08] } else { [0.72, 0.47, 0.24] };
        colour = mix(colour, wood, board);
        colour = mix(colour, [0.36, 0.22, 0.14], (pv - 0.22) * 4.0);
        // Ladders' worth of upright posts.
        let post = (turn * 7.0).fract();
        let wide = 0.05;
        colour = mix(colour, [0.45, 0.28, 0.14], ((wide - (post - 0.5).abs()) / (pu / 10.0) + 0.5).clamp(0.0, 1.0));
        let near = (r * 2.3).min(1.0);
        let lit = colour.map(|c| c * near * (1.15 - 0.25 * r));
        mix([1.0, 0.72, 0.35], lit, ((r - 0.02) * 6.5).clamp(0.0, 1.0))
    });
    let (w, h) = size(canvas);
    // Loose pages drifting up out of the dark.
    for (n, z) in passing(time * 1.1, 14, 0.6, 0.6) {
        let a = hash(n, 1) * TAU + time * 0.2;
        let out = 0.35 + hash(n, 2) * 0.75;
        let p = (w / 2.0 + a.cos() * out * h * 0.55 / z, h / 2.0 + a.sin() * out * h * 0.55 / z);
        let s = (h * 0.03 / z).min(h * 0.07);
        let (sin, cos) = (time * (0.6 + hash(n, 3)) + n as f32).sin_cos();
        let flap = 0.35 + 0.5 * (time * 2.0 + n as f32).sin().abs();
        let corner = |x: f32, y: f32| (p.0 + (x * cos - y * sin * flap) * s, p.1 + (x * sin + y * cos * flap) * s);
        canvas.polygon(&[corner(-1.0, -0.7), corner(1.0, -0.7), corner(1.0, 0.7), corner(-1.0, 0.7)], [0.97, 0.91, 0.76], (1.0 - z / 9.0).clamp(0.0, 0.95) * (z * 2.0 - 1.0).clamp(0.0, 1.0));
    }
}

/// A fast run along a trench in a space station.
pub(crate) fn trench_run(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let time = clock(time);
    const HAZE: Rgb = [0.03, 0.05, 0.11];
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.0, 0.0, 0.02], [0.08, 0.13, 0.26], (y * 2.2).powi(3)));
        let (w, h) = size(canvas);
        for i in 0..230 {
            canvas.dot(hash(i, 1) * w, hash(i, 2) * h * 0.5, 0.5 + hash(i, 3).powi(4) * 1.6, [0.8, 0.86, 1.0], 0.35 + 0.6 * hash(i, 4));
        }
        canvas.sphere(w * 0.72, h * 0.14, h * 0.09, [0.35, 0.5, 0.75], (-1.0, -0.6));
    });
    let (w, h) = size(canvas);
    canvas.rect(0.0, h * 0.5, w, h * 0.5, HAZE, 1.0);
    let (swing, rise) = ((time * 0.7).sin() * 0.45, (time * 0.47).sin() * 0.18);
    let at = |x: f32, y: f32, z: f32| [x - swing, y - rise, z.max(0.3)];
    let fog = |colour: Rgb, z: f32| mix(colour, HAZE, z / 30.0);
    for (n, z) in passing(time * 8.0, 26, 1.2, 0.35) {
        let grey = |k: i32, base: f32| {
            let v = base * (0.7 + 0.6 * hash(n, k));
            fog([v * 0.92, v * 0.97, v * 1.1], z)
        };
        // The floor, then each wall, in panels.
        for k in 0..4 {
            let x = -1.8 + k as f32 * 0.9;
            quad(canvas, [at(x + 0.02, -1.1, z + 0.03), at(x + 0.88, -1.1, z + 0.03), at(x + 0.88, -1.1, z + 1.17), at(x + 0.02, -1.1, z + 1.17)], grey(k, 0.24));
        }
        for (s, side) in [-1.0f32, 1.0].into_iter().enumerate() {
            let s = s as i32;
            for k in 0..3 {
                let y = -1.1 + k as f32 * 0.6;
                quad(canvas, [at(side * 1.8, y + 0.02, z + 0.03), at(side * 1.8, y + 0.58, z + 0.03), at(side * 1.8, y + 0.58, z + 1.17), at(side * 1.8, y + 0.02, z + 1.17)], grey(10 + s * 3 + k, 0.36 + 0.04 * k as f32));
            }
            for k in 0..5 {
                if hash(n * 5 + k, 50 + s) > 0.72 {
                    let (y, along) = (-0.95 + 1.6 * hash(n * 5 + k, 52 + s), z + 0.2 * k as f32 + 0.05);
                    quad(canvas, [at(side * 1.79, y, along), at(side * 1.79, y + 0.07, along), at(side * 1.79, y + 0.07, along + 0.13), at(side * 1.79, y, along + 0.13)], fog([1.0, 0.86, 0.5], z * 0.7));
                }
            }
            // Something bolted to the wall.
            if hash(n, 20 + s) > 0.4 {
                let mut faces = Faces::default();
                let y = -0.8 + hash(n, 22 + s) * 1.1;
                let half = [0.1 + 0.14 * hash(n, 24 + s), 0.1 + 0.2 * hash(n, 26 + s), 0.18 + 0.3 * hash(n, 28 + s)];
                faces.cube(at(side * (1.8 - half[0]), y, z + 0.6), half, 0.0, 0.0, fog([0.55, 0.57, 0.64], z));
                faces.paint(canvas, 80.0);
            }
            // Strip lights.
            let (from, to) = (seen(canvas, at(side * 1.78, 0.7, z)), seen(canvas, at(side * 1.78, 0.7, z + 1.2)));
            canvas.line(from, to, (h * 0.006 / z).clamp(0.6, 5.0), fog([0.3, 0.85, 1.0], z * 0.6), 1.0);
            if hash(n, 30 + s) > 0.55 {
                let lamp = seen(canvas, at(side * 1.76, -0.2, z + 0.3));
                canvas.glow(lamp.0, lamp.1, (h * 0.09 / z).clamp(2.0, h * 0.08), [1.0, 0.45, 0.15], (1.0 - z / 30.0).max(0.0));
            }
        }
        // Now and then a bridge to fly under.
        if n.rem_euclid(7) == 0 {
            let z = z.max(0.3);
            quad(canvas, [at(-1.8, 0.82, z), at(1.8, 0.82, z), at(1.8, 1.08, z), at(-1.8, 1.08, z)], grey(40, 0.4));
            quad(canvas, [at(-1.8, 0.82, z), at(1.8, 0.82, z), at(1.8, 0.82, z + 0.5), at(-1.8, 0.82, z + 0.5)], grey(41, 0.18));
        }
    }
    // Bolts of light fired down the trench.
    for i in 0..4 {
        let z = (time * 17.0 + i as f32 * 6.0).rem_euclid(24.0) + 1.0;
        let x = if i % 2 == 0 { -0.55 } else { 0.55 };
        let (from, to) = (seen(canvas, [x, -0.55, z]), seen(canvas, [x, -0.55, z + 1.6]));
        let fade = 1.0 - z / 26.0;
        canvas.line(from, to, (h * 0.022 / z).clamp(1.4, 9.0), [0.2, 1.0, 0.45], fade * 0.35);
        canvas.line(from, to, (h * 0.008 / z).clamp(0.6, 4.0), [0.8, 1.0, 0.85], fade);
    }
}

/// How far a rock or cloud edge reaches at this angle, seamless all round.
fn ragged(phase: [f32; 4], angle: f32) -> f32 {
    (angle * 2.0 + phase[0]).sin() * 0.16 + (angle * 3.0 + phase[1]).sin() * 0.11 + (angle * 5.0 + phase[2]).sin() * 0.06 + (angle * 9.0 + phase[3]).sin() * 0.03
}

fn phases(n: i32) -> [f32; 4] {
    [1, 2, 3, 4].map(|i| hash(n, i) * TAU)
}

/// Winding between walls of banded red rock.
pub(crate) fn slot_canyon(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let time = clock(time);
    let pixels = canvas.height as f32;
    let gone = time * 1.5;
    let layers: Vec<(i32, f32, f32, f32, [f32; 4])> = passing(gone, 24, 0.8, 0.5)
        .filter(|p| p.1 > 0.25)
        .map(|(n, z)| {
            // Where the gap of this slice sits, seen from where we are.
            let path = |s: f32| ((s * 0.47).sin() * 0.55 + (s * 0.21).sin() * 0.3, (s * 0.33).sin() * 0.12);
            let (here, there) = (path(gone), path(gone + z));
            (n, z, (there.0 - here.0) / z, (there.1 - here.1) / z, phases(n))
        })
        .rev()
        .collect();
    per_pixel(canvas, |x, y| {
        let mut colour = [0.0f32; 3];
        let mut clear = 1.0f32;
        for &(n, z, cx, cy, phase) in &layers {
            let (dx, dy) = (x - cx * 0.8, y - cy * 0.8);
            // Narrow from side to side, tall from floor to sky.
            let d = dx.hypot(dy * 0.55) * z;
            // No gap is narrower than this.
            if d < 0.23 {
                continue;
            }
            let angle = (dy * 0.55).atan2(dx);
            let gap = 0.6 + ragged(phase, angle);
            let cover = ((d - gap) / z * pixels + 0.5).clamp(0.0, 1.0);
            if cover <= 0.0 {
                continue;
            }
            let into = d - gap;
            // Strata run level across the rock.
            let height = -y * z + noise(x * z * 1.7 + n as f32, y * z * 1.7) * 0.22;
            let band = noise(height * 7.0, 0.5);
            let fine = (1.0 - z / 9.0).max(0.0);
            let rock = mix([0.5, 0.15, 0.08], [0.93, 0.52, 0.22], band + (noise(height * 23.0, 7.5) - 0.5) * fine);
            // Light falls on the inner edge and from above.
            let sun = (1.0 - into * 3.0).max(0.0) * (0.25 + 0.6 * (-angle.sin()).max(0.0));
            let shade = (0.95 - into * 0.55).max(0.3) * (0.82 + 0.3 * hash(n, 9));
            let lit = mix(rock.map(|c| c * shade), [1.0, 0.8, 0.5], sun * 0.75);
            let lit = mix(lit, [1.0, 0.72, 0.5], ((z - 2.0) / 17.0).max(0.0).powf(0.9));
            for k in 0..3 {
                colour[k] += lit[k] * cover * clear;
            }
            clear *= 1.0 - cover;
            if clear < 0.01 {
                break;
            }
        }
        let open = mix([1.0, 0.94, 0.8], [0.5, 0.72, 0.95], -y * 2.4);
        [0, 1, 2].map(|k| colour[k] + open[k] * clear)
    });
}

/// Swimming through the bones of something vast.
pub(crate) fn whale_ribs(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let time = clock(time);
    const DEEP: Rgb = [0.02, 0.2, 0.27];
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|x, y| {
            let base = mix([0.04, 0.36, 0.45], [0.0, 0.03, 0.08], y * 1.15);
            let ray = noise((x - 0.5) / (y + 0.35) * 14.0, 3.0);
            mix(base, [0.5, 0.85, 0.85], (ray - 0.45).max(0.0) * (1.0 - y * 1.6).max(0.0))
        });
    });
    let (_, h) = size(canvas);
    let gone = time * 1.3;
    let drift = (time * 0.33).sin() * 0.25;
    let at = |x: f32, y: f32, z: f32| {
        let bend = ((gone + z) * 0.23).sin() - (gone * 0.23).sin();
        [x + bend * 0.55 - drift, y + (time * 0.41).sin() * 0.1, z]
    };
    for (n, z) in passing(gone, 15, 1.3, 0.8).filter(|p| p.1 > 0.35) {
        let fog = |colour: Rgb| mix(colour, DEEP, ((z - 1.5) / 17.0).max(0.0).powf(0.7));
        let bone = fog([0.93, 0.88, 0.72].map(|c| c * (0.85 + 0.25 * hash(n, 1))));
        let shade = fog([0.42, 0.4, 0.35]);
        for side in [-1.0f32, 1.0] {
            // Some ribs are long gone or broken short.
            let k = n * 2 + i32::from(side > 0.0);
            let reach = if hash(k, 8) > 0.8 { 0.35 + 0.3 * hash(k, 9) } else { 0.86 + 0.14 * hash(k, 9) };
            let rib = |canvas: &Canvas, t: f32| {
                let a = t * PI * 0.82;
                let out = a.sin() * (1.7 + 0.25 * hash(n, 2)) + (t * t * 9.0).sin() * 0.05;
                seen(canvas, at(side * (0.1 + out), a.cos() * 1.38 - 0.08, z + t * t * 0.8))
            };
            let points: [(f32, f32); 25] = std::array::from_fn(|i| rib(canvas, i as f32 / 24.0 * reach));
            // Stout at the root, flat along the middle, fine at the tip.
            let wide: [f32; 25] = std::array::from_fn(|i| {
                let t = i as f32 / 24.0 * reach;
                (h * 0.1 / z * (1.0 - t * 0.75 + (t * PI).sin() * 0.3)).clamp(0.6, 40.0)
            });
            for (lift, colour, thick) in [(0.0, shade, 1.0), (-0.25, bone, 0.68)] {
                // The bone's outline: down one edge and back up the other.
                let edge = |i: usize, way: f32| {
                    let (from, to) = (points[i.saturating_sub(1)], points[(i + 1).min(24)]);
                    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
                    let long = dx.hypot(dy).max(0.001);
                    let half = wide[i] * thick * way;
                    (points[i].0 - dy / long * half, points[i].1 + dx / long * half + wide[i] * lift)
                };
                let outline: Vec<_> = (0..25).map(|i| edge(i, 1.0)).chain((0..25).rev().map(|i| edge(i, -1.0))).collect();
                canvas.polygon(&outline, colour, 1.0);
                for i in [0, 24] {
                    canvas.dot(points[i].0, points[i].1 + wide[i] * lift, wide[i] * thick, colour, 1.0);
                }
            }
        }
        // The backbone: knuckled joints, each with its spine and wings.
        let joint = |canvas: &Canvas, x: f32, y: f32, along: f32| seen(canvas, at(x, y, z + along));
        for k in [2, 1, 0] {
            let along = k as f32 * 0.43;
            let p = joint(canvas, 0.0, 1.34, along);
            let size = (h * 0.13 / (z + along)).min(h * 0.16);
            canvas.line(p, joint(canvas, 0.0, 1.78, along + 0.2), size * 0.2, shade, 1.0);
            canvas.line(joint(canvas, -0.3, 1.3, along), joint(canvas, 0.3, 1.3, along), size * 0.22, shade, 1.0);
            canvas.ellipse(p.0, p.1, size, size * 0.72, shade, 1.0);
            canvas.ellipse(p.0, p.1 - size * 0.18, size * 0.82, size * 0.52, bone, 1.0);
        }
    }
    for (n, z) in passing(time * 0.8, 200, 0.04, 0.4) {
        let x = (hash(n, 1) - 0.5) * 4.0 + (time * 0.7 + n as f32).sin() * 0.08;
        let y = (hash(n, 2) - 0.5) * 2.6;
        let p = seen(canvas, at(x, y, z));
        canvas.dot(p.0, p.1, (h * 0.0035 / z).clamp(0.6, 3.5), [0.65, 0.95, 0.9], (1.0 - z / 8.4).max(0.0) * 0.7);
    }
}

/// Carried along a blood vessel among red cells.
pub(crate) fn blood_stream(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let time = clock(time);
    // The flow surges with each beat.
    let beat = (time * PI * 2.4).sin().max(0.0).powi(4);
    let flow = time * 0.9 + 0.12 * (time * PI * 2.4).sin();
    let bend = ((time * 0.37).sin() * 0.2, (time * 0.27).cos() * 0.13);
    let pixel = 1.0 / canvas.height as f32;
    per_pixel(canvas, |x, y| {
        let far = (1.0 - x.hypot(y) * 1.5).max(0.0);
        let (x, y) = (x - bend.0 * far * far, y - bend.1 * far * far);
        let r = x.hypot(y).max(0.02);
        let deep = 0.55 / r * (1.0 + beat * 0.03) + flow;
        let (s, c) = (y / r, x / r);
        let fine = (1.0 - 0.55 * pixel / (r * r) * 5.0).clamp(0.0, 1.0);
        // Soft folds running round, and fine vessels across them.
        let fold = noise(c * 2.0 + deep * 0.6, s * 2.0 + deep * 2.4);
        let vein = noise(c * 4.0 + deep * 1.7 + fold, s * 4.0 - deep * 1.3);
        let vein = (1.0 - (vein - 0.5).abs() * 9.0).max(0.0) * fine;
        let ridge = (deep * PI * 1.6 + fold * 2.0).sin().max(0.0).powi(2);
        let wall = mix([0.33, 0.01, 0.05], [0.82, 0.12, 0.13], fold * 0.8 + ridge * 0.45);
        let wall = mix(wall, [0.25, 0.0, 0.08], vein * 0.6);
        let gloss = (noise(c * 6.0 + deep, s * 6.0 + deep * 2.0) - 0.74).max(0.0) * 0.55 * fine;
        let near = (r * 2.0).min(1.0);
        let wall = wall.map(|v| (v + gloss) * (0.45 + 0.65 * near));
        mix([1.0, 0.52, 0.36], wall, ((r - 0.03) * 3.6).clamp(0.0, 1.0).powf(0.7))
    });
    let (w, h) = size(canvas);
    for (n, z) in passing(time * 2.1 + 0.2 * (time * PI * 2.4).sin(), 34, 0.3, 0.55) {
        let a = hash(n, 1) * TAU + time * 0.15;
        let out = 0.2 + hash(n, 2) * 0.62;
        let p = (w / 2.0 + a.cos() * out * h * 0.75 / z, h / 2.0 + a.sin() * out * h * 0.75 / z);
        let big = (h * 0.1 / z).min(h * 0.18);
        let alpha = (1.0 - z / 10.5).clamp(0.0, 1.0) * ((z - 0.55) * 2.5).clamp(0.0, 1.0);
        let white = hash(n, 5) > 0.93;
        let spin = hash(n, 3) * TAU + time * (hash(n, 4) - 0.5) * 2.0;
        let flat = if white { 1.0 } else { 0.4 + 0.6 * (spin * 0.7 + time).cos().abs() };
        let (sin, cos) = spin.sin_cos();
        // A disc seen at a slant, hollowed in the middle.
        let disc = |canvas: &mut Canvas, scale: f32, dx: f32, dy: f32, colour: Rgb| {
            let points: [(f32, f32); 24] = std::array::from_fn(|i| {
                let (s, c) = (i as f32 / 24.0 * TAU).sin_cos();
                let (u, v) = (c * big * scale, s * big * scale * flat);
                (p.0 + dx + u * cos - v * sin, p.1 + dy + u * sin + v * cos)
            });
            canvas.polygon(&points, colour, alpha);
        };
        let tone = |c: Rgb| mix([0.85, 0.3, 0.24], c, 1.0 - z / 13.0);
        if white {
            canvas.sphere(p.0, p.1, big * 0.8 * alpha, tone([0.96, 0.85, 0.82]), (-0.5, -0.8));
        } else {
            disc(canvas, 1.05, big * 0.04, big * 0.1, tone([0.4, 0.0, 0.03]));
            disc(canvas, 1.0, 0.0, 0.0, tone([0.88, 0.1, 0.1]));
            disc(canvas, 0.66, -big * 0.03, -big * 0.04, tone([1.0, 0.27, 0.2]));
            disc(canvas, 0.46, 0.0, 0.0, tone([0.66, 0.04, 0.07]));
        }
    }
}

/// Flying through a passage in the clouds towards the sun.
pub(crate) fn cloud_passage(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let time = clock(time);
    let gone = time * 1.2;
    let layers: Vec<(i32, f32, f32, f32)> = passing(gone, 8, 1.5, 0.5)
        .filter(|p| p.1 > 0.5)
        .map(|(n, z)| (n, z, (((gone + z) * 0.31).sin() - (gone * 0.31).sin()) / z * 0.4, (((gone + z) * 0.23).cos() - (gone * 0.23).cos()) / z * 0.25))
        .rev()
        .collect();
    per_pixel(canvas, |x, y| {
        let mut colour = [0.0f32; 3];
        let mut clear = 1.0f32;
        for &(n, z, cx, cy) in &layers {
            let (dx, dy) = (x - cx, y - cy);
            let r = dx.hypot(dy);
            let d = r * z;
            if !(0.3..2.55).contains(&d) {
                continue;
            }
            let (c, s) = (dx / r.max(1e-4), dy / r.max(1e-4));
            let seed = hash(n, 1) * 60.0;
            let puff = noise(c * 3.0 + seed, s * 3.0 + d * 1.5) * 0.6 + noise(c * 7.0 - seed, s * 7.0 + d * 3.5) * 0.28 + noise(x * z * 9.0 + seed, y * z * 9.0) * 0.12;
            // Thick beyond the edge, thinning again far out to show the next.
            let body = ((d - 0.3 - puff * 0.75) * 3.2).clamp(0.0, 1.0) * (1.0 - (d - 1.35 - puff * 0.5) * 1.5).clamp(0.0, 1.0);
            // Fade in from the distance and out as it passes.
            let body = body * ((13.0 - z) / 4.0).clamp(0.0, 1.0) * ((z - 0.5) / 1.2).clamp(0.0, 1.0) * 0.96;
            if body <= 0.0 {
                continue;
            }
            // Bright rims round the hole, blue shade in the hollows.
            let rim = (1.0 - (d - 0.45 - puff * 0.7) * 1.8).clamp(0.0, 1.0);
            let shade = (0.62 - s * 0.3 + (puff - 0.5) * 1.3 + rim * 0.45).clamp(0.0, 1.0);
            let lit = mix([0.42, 0.44, 0.68], [1.0, 0.93, 0.87], shade);
            let lit = mix(lit, [1.0, 0.8, 0.66], (z - 2.0) / 11.0);
            for k in 0..3 {
                colour[k] += lit[k] * body * clear;
            }
            clear *= 1.0 - body;
            if clear < 0.02 {
                break;
            }
        }
        let r = x.hypot(y);
        let open = mix([0.45, 0.66, 0.95], [0.1, 0.27, 0.62], r * 1.3);
        let open = mix(open, [1.0, 0.9, 0.68], (1.0 - r * 2.6).max(0.0).powf(1.5));
        let open = mix(open, [1.0; 3], (0.07 - r) * 40.0);
        [0, 1, 2].map(|k| colour[k] + open[k] * clear)
    });
}

/// Boating through a dark cave lit by glow-worms.
pub(crate) fn glowworm_cave(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let time = clock(time);
    let pixels = canvas.height as f32;
    let gone = time * 0.9;
    let slide = |z: f32| ((gone + z) * 0.27).sin() * 0.7 - (gone * 0.27).sin() * 0.7;
    let layers: Vec<(i32, f32, f32, [f32; 4])> = passing(gone, 13, 1.1, 0.6).filter(|p| p.1 > 0.25).map(|(n, z)| (n, z, slide(z) / z * 1.1, phases(n))).rev().collect();
    // Water lies level a little below the middle.
    const LEVEL: f32 = 0.16;
    per_pixel(canvas, |x, y| {
        let water = y > LEVEL;
        let (x, y) = if water {
            let ripple = ((y - LEVEL).sqrt() * 70.0 - time * 3.0 + x * 9.0).sin() * (y - LEVEL) * 0.035;
            (x + ripple, 2.0 * LEVEL - y)
        } else {
            (x, y)
        };
        let mut colour = mix([0.45, 0.85, 0.85], [0.02, 0.12, 0.2], x.hypot(y) * 2.2);
        for &(n, z, cx, phase) in &layers {
            let (dx, dy) = (x - cx, y - LEVEL);
            let d = dx.hypot(dy) * z;
            if d < 0.15 {
                continue;
            }
            let angle = dy.atan2(dx);
            // Teeth of stone hang from the roof.
            let tooth = noise(angle * 9.0 + hash(n, 3) * 40.0, 0.5);
            let gap = 0.78 + ragged(phase, angle) - (tooth - 0.45).max(0.0) * 0.75;
            let cover = ((d - gap) / z * pixels + 0.5).clamp(0.0, 1.0);
            if cover <= 0.0 {
                continue;
            }
            let rim = (1.0 - (d - gap) * 3.0).clamp(0.0, 1.0);
            let grain = noise(x * z * 6.0 + n as f32 * 3.0, y * z * 6.0);
            let rock = mix([0.015, 0.035, 0.055], [0.11, 0.34, 0.38], rim * (0.35 + grain) + (grain - 0.5) * 0.25);
            let rock = mix(rock, [0.1, 0.36, 0.43], (z - 2.0) / 13.0);
            colour = mix(colour, rock, cover);
            // The nearest rock hides all behind it.
            if cover >= 1.0 {
                break;
            }
        }
        if water { [colour[0] * 0.6, colour[1] * 0.72, colour[2] * 0.85 + 0.02] } else { colour }
    });
    let (w, h) = size(canvas);
    let level = h * (0.5 + LEVEL);
    for (n, z) in passing(gone, 80, 0.16, 0.7) {
        // A worm on the roof with a beaded thread below it.
        let a = PI * (0.12 + 0.76 * hash(n, 1));
        let reach = 0.75 + 0.2 * hash(n, 2);
        let x = w / 2.0 + (slide(z) * 1.1 + a.cos() * reach) * h / z;
        let y = level - a.sin() * reach * h / z;
        let fade = (1.0 - z / 13.5).clamp(0.0, 1.0) * (z - 0.7).clamp(0.0, 1.0);
        let pulse = 0.75 + 0.25 * (time * (1.0 + hash(n, 3) * 2.0) + n as f32).sin();
        let tint = mix([0.25, 0.95, 1.0], [0.55, 1.0, 0.65], hash(n, 4));
        let length = (0.05 + 0.22 * hash(n, 5)) * h / z;
        let length = length.min((level - y) * 0.8).max(0.0);
        canvas.line((x, y), (x, y + length), 0.4, tint, fade * 0.3);
        for k in 1..4 {
            canvas.dot(x, y + length * k as f32 / 3.0, (h * 0.0035 / z).clamp(0.5, 3.0), tint, fade * pulse * 0.8);
        }
        let core = (h * 0.007 / z).clamp(0.7, 6.0);
        for (at, strength) in [(y, 1.0), (2.0 * level - y, 0.35)] {
            canvas.glow(x, at, core * 7.0, tint, fade * pulse * strength);
            canvas.dot(x, at, core, mix(tint, [1.0; 3], 0.6), fade * pulse * strength);
        }
    }
}

/// A rolling funnel woven from points of light.
pub(crate) fn dust_funnel(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let time = clock(time);
    canvas.clear([0.008, 0.006, 0.03]);
    let (w, h) = size(canvas);
    canvas.glow(w / 2.0, h / 2.0, h * 0.45, [0.35, 0.16, 0.65], 0.9);
    let gone = time * 1.7;
    for (n, z) in passing(gone, 62, 0.26, 0.45) {
        let s = n as f32 * 0.26;
        let bend = (((s * 0.37).sin() - (gone * 0.37).sin()) * 0.55, ((s * 0.29).cos() - (gone * 0.29).cos()) * 0.4);
        let fade = (1.0 - z / 16.5).clamp(0.0, 1.0).powf(0.8) * (z * 1.8 - 0.8).clamp(0.0, 1.0);
        for i in 0..96 {
            let a = (i as f32 + 0.5 * (n & 1) as f32) / 96.0 * TAU;
            // Waves travel along and around the wall.
            let wave = (a * 3.0 + s * 1.9 - time * 1.4).sin() * 0.2 + (a * 5.0 - s * 1.1 + time).sin() * 0.09;
            let r = 1.25 + wave;
            let twist = a + s * 0.12;
            let p = seen(canvas, [bend.0 + twist.cos() * r, bend.1 + twist.sin() * r, z]);
            let crest = ((wave + 0.29) / 0.58).clamp(0.0, 1.0);
            let colour = mix(mix([0.12, 0.35, 1.0], [1.0, 0.2, 0.65], crest * 1.6), [1.0, 0.85, 0.45], crest * 2.4 - 1.4);
            let big = h * 0.0095 / z * (0.6 + crest);
            canvas.dot(p.0, p.1, big.clamp(1.1, 11.0), colour, fade * (0.7 + 0.3 * crest));
        }
    }
    // A few bright sparks running ahead.
    for i in 0..9 {
        let z = (hash(i, 1) * 14.0 + time * (1.0 + hash(i, 2) * 2.0)).rem_euclid(14.0) + 1.0;
        let a = hash(i, 3) * TAU + time * 0.6;
        let p = seen(canvas, [a.cos() * 0.55, a.sin() * 0.55, z]);
        let colour = rainbow(0.5 + hash(i, 4) * 0.4);
        let fade = (1.0 - z / 15.0) * ((15.0 - z) * 0.5).min(1.0) * (z - 1.0).min(1.0);
        canvas.glow(p.0, p.1, (h * 0.12 / z).max(3.0), colour, fade);
        canvas.dot(p.0, p.1, (h * 0.008 / z).clamp(0.8, 5.0), [1.0; 3], fade);
    }
}
