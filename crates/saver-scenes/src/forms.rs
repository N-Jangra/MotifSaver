//! More shapes and patterns.

use crate::anim::{size, sky};
use crate::art::{mix, Backdrop};
use crate::draw::{rainbow, Rgb};
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

fn night(canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.06, 0.03, 0.13], [0.0, 0.01, 0.04]);
}

fn path(canvas: &mut Canvas, points: impl Iterator<Item = (f32, f32)>, wide: f32, colour: impl Fn(usize) -> Rgb, alpha: f32) {
    let mut last = None;
    for (i, point) in points.enumerate() {
        if let Some(from) = last {
            canvas.line(from, point, wide, colour(i), alpha);
        }
        last = Some(point);
    }
}

pub(crate) fn seeds(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    let turn = 2.399_963 + (time * 0.05).sin() * 0.004;
    for i in 0..620 {
        let out = (i as f32 / 620.0).sqrt();
        let angle = i as f32 * turn + time * 0.2;
        let pulse = 0.75 + 0.25 * (out * 14.0 - time * 3.0).sin();
        let (x, y) = (w / 2.0 + angle.cos() * out * h * 0.47, h / 2.0 + angle.sin() * out * h * 0.47);
        canvas.dot(x, y, (2.0 + out * 6.0) * pulse, rainbow(out * 0.8 - time * 0.06), 1.0);
    }
}

pub(crate) fn metaballs(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let aspect = canvas.width as f32 / canvas.height as f32;
    let balls: [(f32, f32); 6] = std::array::from_fn(|i| {
        let k = i as f32;
        (
            aspect * (0.5 + 0.36 * (time * (0.23 + 0.05 * k) + k * 2.1).sin()),
            0.5 + 0.34 * (time * (0.31 + 0.04 * k) + k * 4.3).cos(),
        )
    });
    canvas.paint(|x, y| {
        let x = x * aspect;
        let field: f32 = balls.iter().map(|b| 0.026 / ((x - b.0).powi(2) + (y - b.1).powi(2) + 0.001)).sum();
        let inside = ((field - 1.0) * 6.0).clamp(0.0, 1.0);
        let rim = (1.0 - (field - 1.15).abs() * 3.0).max(0.0);
        let dark = [0.03, 0.02 + field * 0.05, 0.1 + field * 0.14];
        let body = rainbow((field * 0.025).min(0.22) + 0.55 + time * 0.03);
        mix(dark, body, inside).map(|c| c + rim * 0.55)
    });
}

pub(crate) fn snowflake(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.03, 0.1, 0.25], [0.0, 0.02, 0.08]);
    let (w, h) = size(canvas);
    fn edge(out: &mut Vec<(f32, f32)>, a: (f32, f32), b: (f32, f32), depth: f32) {
        if depth <= 0.0 {
            out.push(b);
            return;
        }
        let grow = depth.min(1.0);
        let third = |t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        let (p, q) = (third(1.0 / 3.0), third(2.0 / 3.0));
        let (sin, cos) = (-PI / 3.0).sin_cos();
        let d = (q.0 - p.0, q.1 - p.1);
        let peak = (p.0 + d.0 * cos - d.1 * sin, p.1 + d.0 * sin + d.1 * cos);
        let mid = third(0.5);
        let peak = (mid.0 + (peak.0 - mid.0) * grow, mid.1 + (peak.1 - mid.1) * grow);
        for (from, to) in [(a, p), (p, peak), (peak, q), (q, b)] {
            edge(out, from, to, depth - 1.0);
        }
    }
    let depth = 2.0 - 2.0 * (time * 0.45).cos();
    for (ring, reach) in [0.4, 0.27, 0.15].into_iter().enumerate() {
        let spin = time * 0.12 * if ring % 2 == 0 { 1.0 } else { -1.0 };
        let corner = |k: i32| {
            let a = spin + k as f32 * TAU / 3.0 - PI / 2.0;
            (w / 2.0 + a.cos() * h * reach, h / 2.0 + a.sin() * h * reach)
        };
        let mut points = vec![corner(0)];
        for k in 0..3 {
            edge(&mut points, corner(k), corner(k + 1), depth.min(4.0));
        }
        let colour = mix([0.4, 0.75, 1.0], [0.9, 0.95, 1.0], ring as f32 / 2.0);
        path(canvas, points.into_iter(), 1.3, |_| colour, 0.95);
    }
    for i in 0..120 {
        let y = (hash(i, 1) * h + time * (14.0 + hash(i, 2) * 26.0)).rem_euclid(h);
        canvas.dot(hash(i, 3) * w + (time + i as f32).sin() * 10.0, y, 0.6 + hash(i, 4) * 1.6, [0.9, 0.95, 1.0], 0.6);
    }
}

pub(crate) fn harmonograph(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    let figure = (time / 12.0) as i32;
    let shown = ((time - figure as f32 * 12.0) / 9.0).clamp(0.05, 1.0);
    let f = |k: i32| 2.0 + (hash(figure, k) * 2.0).round() + (hash(figure, k + 9) - 0.5) * 0.03;
    let (a, b, c, d) = (f(1), f(2), f(3), f(4));
    let points = (0..=1400).map(|i| {
        let t = i as f32 / 1400.0 * shown * 60.0;
        let fade = (-t * 0.028).exp();
        (
            w / 2.0 + ((t * a).sin() + (t * b + 1.3).sin()) * fade * h * 0.22,
            h / 2.0 + ((t * c + 0.6).sin() + (t * d).sin()) * fade * h * 0.22,
        )
    });
    path(canvas, points, 0.8, |i| rainbow(i as f32 / 1400.0 * 0.6 + figure as f32 * 0.23), 0.85);
}

pub(crate) fn epicycles(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    const ARMS: [(f32, f32); 4] = [(1.0, 0.22), (-3.0, 0.11), (5.0, 0.07), (-11.0, 0.03)];
    let arm = |t: f32, count: usize| {
        ARMS.iter().take(count).fold((w / 2.0, h / 2.0), |at, &(speed, long)| {
            (at.0 + (t * speed).cos() * long * h, at.1 + (t * speed).sin() * long * h)
        })
    };
    let now = time * 0.6;
    path(canvas, (0..700).map(|i| arm(now - (700 - i) as f32 * 0.008, 4)), 1.8, |i| rainbow(i as f32 / 700.0 + time * 0.05), 0.9);
    for (count, &(_, size)) in ARMS.iter().enumerate() {
        let (from, to) = (arm(now, count), arm(now, count + 1));
        let long = size * h;
        let around = (0..=60).map(|k| {
            let a = k as f32 / 60.0 * TAU;
            (from.0 + a.cos() * long, from.1 + a.sin() * long)
        });
        path(canvas, around, 0.4, |_| [0.45, 0.55, 0.85], 0.5);
        canvas.line(from, to, 1.2, [0.9, 0.93, 1.0], 0.9);
        canvas.dot(from.0, from.1, 4.0, [0.9, 0.93, 1.0], 1.0);
    }
    let tip = arm(now, 4);
    canvas.glow(tip.0, tip.1, 26.0, [1.0; 3], 0.9);
}

pub(crate) fn voronoi(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let aspect = canvas.width as f32 / canvas.height as f32;
    let points: [(f32, f32, Rgb); 14] = std::array::from_fn(|i| {
        let k = i as i32;
        (
            aspect * (0.5 + 0.46 * (time * (0.1 + 0.2 * hash(k, 1)) + hash(k, 2) * TAU).sin()),
            0.5 + 0.46 * (time * (0.1 + 0.2 * hash(k, 3)) + hash(k, 4) * TAU).cos(),
            rainbow(0.45 + hash(k, 5) * 0.45),
        )
    });
    canvas.paint(|x, y| {
        let x = x * aspect;
        let (mut first, mut second, mut colour) = (9.0f32, 9.0f32, [0.0; 3]);
        for &(px, py, c) in &points {
            let far = (x - px).powi(2) + (y - py).powi(2);
            if far < first {
                (second, first, colour) = (first, far, c);
            } else if far < second {
                second = far;
            }
        }
        let (first, second) = (first.sqrt(), second.sqrt());
        let edge = (1.0 - (second - first) * 55.0).max(0.0);
        let shade = 0.9 - first * 1.6;
        colour.map(|c| c * shade.max(0.15) + edge * 0.8)
    });
}

pub(crate) fn ripples(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let aspect = canvas.width as f32 / canvas.height as f32;
    // Each drop falls, and then its rings spread.
    const FALL: f32 = 0.14;
    let drops: [(f32, f32, f32); 5] = std::array::from_fn(|i| {
        let k = i as i32;
        let clock = time * 0.3 + i as f32 / 5.0;
        let turn = clock as i32;
        (aspect * (0.1 + 0.8 * hash(k, 2 + turn)), 0.25 + 0.65 * hash(k, 40 + turn), clock.fract() - FALL)
    });
    canvas.paint(|x, y| {
        let x = x * aspect;
        // Seen from a little above, so the rings lie flat.
        let mut lift = ((x * 9.0 + time * 1.4 + (y * 14.0).sin()).sin() * (y * 31.0 - time * 2.0).sin()) * 0.07;
        for &(dx, dy, age) in &drops {
            if age < 0.0 {
                continue;
            }
            let far = ((x - dx).powi(2) + ((y - dy) * 1.8).powi(2)).sqrt() - age * 0.75;
            if far.abs() < 0.11 {
                lift += (far * 85.0).cos() * (1.0 - far.abs() / 0.11) * (1.0 - age / (1.0 - FALL)).powi(2);
            }
        }
        let water = mix([0.03, 0.26, 0.45], [0.01, 0.1, 0.24], y);
        water.map(|c| c + lift * 0.3 + lift.max(0.0).powi(3) * 0.55)
    });
    let (w, h) = size(canvas);
    for &(dx, dy, age) in &drops {
        let (x, y) = (dx / aspect * w, dy * h);
        if age < 0.0 {
            let high = -age / FALL * h * 0.7;
            canvas.line((x, y - high - 14.0), (x, y - high), 1.2, [0.7, 0.88, 1.0], 0.7);
            canvas.dot(x, y - high, 2.6, [0.9, 0.97, 1.0], 1.0);
        } else if age < 0.12 {
            let t = age / 0.12;
            for k in 0..5 {
                let side = (k as f32 - 2.0) * 9.0;
                canvas.dot(x + side * t, y - (t * PI).sin() * (26.0 - side.abs()), 1.8, [0.9, 0.97, 1.0], 1.0 - t);
            }
        }
    }
    for i in 0..4 {
        let (x, y) = (w * (0.12 + 0.25 * i as f32 + 0.1 * hash(i, 90)), h * (0.2 + 0.7 * hash(i, 91)));
        let (x, y) = (x + (time * 0.3 + i as f32).sin() * 12.0, y + (time * 0.9 + i as f32 * 2.0).sin() * 3.0);
        canvas.ellipse(x, y, 36.0, 17.0, [0.13, 0.45, 0.24], 1.0);
        canvas.polygon(&[(x, y), (x + 40.0, y - 9.0), (x + 40.0, y + 3.0)], [0.02, 0.17, 0.34], 1.0);
        if i % 2 == 0 {
            for k in 0..6 {
                let (sin, cos) = (k as f32 / 6.0 * TAU).sin_cos();
                canvas.ellipse(x - 8.0 + cos * 8.0, y - 7.0 + sin * 4.0, 7.0, 4.0, [1.0, 0.6, 0.75], 1.0);
            }
            canvas.dot(x - 8.0, y - 7.0, 4.0, [1.0, 0.85, 0.3], 1.0);
        }
    }
}

pub(crate) fn gears(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.18, 0.13, 0.11], [0.05, 0.04, 0.04]);
    let (w, h) = size(canvas);
    // Teeth all the same size, so a wheel's radius goes by how many it has.
    const PITCH: f32 = 5.5;
    let unit = h / 540.0;
    // Teeth, colour, the wheel that drives it and the direction from that one.
    let wheels: [(u32, Rgb, usize, f32); 6] = [
        (24, [0.86, 0.62, 0.2], 0, 0.0),
        (14, [0.68, 0.71, 0.78], 0, 0.0),
        (20, [0.78, 0.4, 0.22], 1, 0.3),
        (10, [0.86, 0.62, 0.2], 2, -0.75),
        (12, [0.78, 0.4, 0.22], 1, -1.75),
        (16, [0.68, 0.71, 0.78], 0, 2.9),
    ];
    // Where each sits, and how far it has turned.
    let mut placed: Vec<(f32, f32, f32)> = vec![(w / 2.0 - 130.0 * unit, h * 0.56, time * 0.5)];
    for (i, &(teeth, _, driver, way)) in wheels.iter().enumerate().skip(1) {
        let (x, y, turned) = placed[driver];
        let other = wheels[driver].0 as f32;
        let apart = (other + teeth as f32) * PITCH * unit;
        // A gap of one meets a tooth of the other where they touch.
        let spin = way + PI - (turned - way) * other / teeth as f32 + PI / teeth as f32;
        debug_assert!(i == placed.len());
        placed.push((x + way.cos() * apart, y + way.sin() * apart, spin));
    }
    for (&(teeth, colour, ..), &(x, y, spin)) in wheels.iter().zip(&placed) {
        let radius = teeth as f32 * PITCH * unit;
        let tooth = PITCH * 0.95 * unit;
        let at = |a: f32, far: f32| (x + a.cos() * far, y + a.sin() * far);
        let step = TAU / teeth as f32;
        let edge: Vec<(f32, f32)> = (0..teeth)
            .flat_map(|k| {
                let a = spin + k as f32 * step;
                [
                    at(a - step * 0.3, radius - tooth),
                    at(a - step * 0.15, radius + tooth),
                    at(a + step * 0.15, radius + tooth),
                    at(a + step * 0.3, radius - tooth),
                ]
            })
            .collect();
        canvas.shadow(x + 9.0, y + 13.0, radius * 1.15, radius * 1.15, 0.3);
        canvas.polygon(&edge, colour, 1.0);
        canvas.dot(x, y, radius * 0.76, colour.map(|c| c * 0.42), 1.0);
        for k in 0..5 {
            canvas.line((x, y), at(spin + k as f32 / 5.0 * TAU, radius * 0.78), radius * 0.08, colour, 1.0);
        }
        canvas.sphere(x, y, radius * 0.22, colour, (-1.0, -1.0));
        canvas.dot(x, y, radius * 0.07, [0.1; 3], 1.0);
    }
}

pub(crate) fn sierpinski(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    fn split(canvas: &mut Canvas, c: [(f32, f32); 3], depth: u32, hue: f32, grow: f32) {
        if depth == 0 {
            for k in 0..3 {
                canvas.line(c[k], c[(k + 1) % 3], 0.8, rainbow(hue), 0.95);
            }
            return;
        }
        let mid = |a: (f32, f32), b: (f32, f32)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        let m = [mid(c[0], c[1]), mid(c[1], c[2]), mid(c[2], c[0])];
        for (i, part) in [[c[0], m[0], m[2]], [m[0], c[1], m[1]], [m[2], m[1], c[2]]].into_iter().enumerate() {
            split(canvas, part, depth - 1, hue + grow * i as f32, grow);
        }
    }
    let depth = 1 + ((time * 0.7) as u32 % 6);
    let spin = time * 0.15;
    let corner = |k: i32| {
        let a = spin + k as f32 * TAU / 3.0 - PI / 2.0;
        (w / 2.0 + a.cos() * h * 0.46, h / 2.0 + a.sin() * h * 0.46)
    };
    split(canvas, [corner(0), corner(1), corner(2)], depth, time * 0.08, 0.09);
}
