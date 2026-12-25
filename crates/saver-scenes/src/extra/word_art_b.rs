//! More subjects for the ASCII animations: creatures, skies and a compass.

use crate::art::{cloud, mix, noise};
use crate::draw::{rainbow, Rgb};
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

type Point = (f32, f32);

/// A closed, rounded outline through the given points (Catmull-Rom).
fn smooth(points: &[Point]) -> Vec<Point> {
    let n = points.len();
    let mut out = Vec::with_capacity(n * 8);
    for i in 0..n {
        let [a, b, c, d] = [n - 1, 0, 1, 2].map(|k| points[(i + k) % n]);
        for step in 0..8 {
            let t = step as f32 / 8.0;
            let at = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            out.push((at(a.0, b.0, c.0, d.0), at(a.1, b.1, c.1, d.1)));
        }
    }
    out
}

/// An outline drawn towards `about`, `k` of its size.
fn shrink(points: &[Point], about: Point, k: f32) -> Vec<Point> {
    points.iter().map(|p| (about.0 + (p.0 - about.0) * k, about.1 + (p.1 - about.1) * k)).collect()
}

/// A stroke along a curve, its width and colour changing from end to end.
fn stroke(canvas: &mut Canvas, along: impl Fn(f32) -> Point, steps: usize, width: (f32, f32), colour: (Rgb, Rgb)) {
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let (x, y) = along(t);
        canvas.dot(x, y, width.0 + (width.1 - width.0) * t, mix(colour.0, colour.1, t), 1.0);
    }
}

fn bend(a: Point, b: Point, c: Point, d: Point) -> impl Fn(f32) -> Point {
    move |t| {
        let u = 1.0 - t;
        let k = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
        (k[0] * a.0 + k[1] * b.0 + k[2] * c.0 + k[3] * d.0, k[0] * a.1 + k[1] * b.1 + k[2] * c.1 + k[3] * d.1)
    }
}

/// A pointed leaf, petal or feather from `from` towards `angle`.
fn blade(canvas: &mut Canvas, from: Point, angle: f32, long: f32, wide: f32, inner: Rgb, outer: Rgb) {
    let (s, c) = angle.sin_cos();
    let outline = |k: f32| -> Vec<Point> {
        let side = |i: usize, sign: f32| {
            let t = i as f32 / 16.0;
            let along = long * (0.5 + (t - 0.5) * k);
            let across = sign * wide * k * (PI * t.powf(0.8)).sin();
            (from.0 + c * along - s * across, from.1 + s * along + c * across)
        };
        (0..=16).map(|i| side(i, 1.0)).chain((0..=16).rev().map(|i| side(i, -1.0))).collect()
    };
    canvas.polygon(&outline(1.0), outer, 1.0);
    canvas.polygon(&outline(0.66), mix(outer, inner, 0.55), 1.0);
    canvas.polygon(&outline(0.34), inner, 1.0);
}

pub(crate) fn manta_ray(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    // Coral reef along the bottom: fans, brain coral and waving anemones.
    let hues: [Rgb; 5] = [[1.0, 0.3, 0.45], [1.0, 0.55, 0.1], [0.75, 0.3, 1.0], [0.15, 0.9, 0.6], [1.0, 0.85, 0.2]];
    for i in 0..9 {
        let x = 14.0 + i as f32 * 45.0;
        let colour = hues[i % 5];
        match i % 3 {
            0 => {
                for b in 0..5 {
                    let lean = (b as f32 - 2.0) * 11.0;
                    let sway = (time * 1.1 + i as f32 + b as f32).sin() * 2.5;
                    let top = 172.0 + (b as f32 - 2.0).abs() * 7.0 - hash(i as i32, b) * 8.0;
                    stroke(canvas, bend((x, 218.0), (x + lean * 0.3, 195.0), (x + lean, 196.0), (x + lean + sway, top)), 24, (4.5, 3.0), (mix(colour, [0.3, 0.0, 0.2], 0.4), colour));
                }
            }
            1 => {
                for ring in (1..=4).rev() {
                    let r = ring as f32 * 7.0;
                    canvas.ellipse(x, 214.0, r * 1.2, r, mix(colour, [1.0, 1.0, 0.8], if ring % 2 == 0 { 0.0 } else { 0.45 }), 1.0);
                }
            }
            _ => {
                for b in 0..7 {
                    let lean = (b as f32 - 3.0) * 7.0;
                    let sway = (time * 1.6 + b as f32 * 0.7 + i as f32).sin() * 6.0;
                    stroke(canvas, bend((x + lean * 0.3, 216.0), (x + lean * 0.6, 200.0), (x + lean, 190.0), (x + lean + sway, 180.0)), 18, (3.0, 3.5), (colour, [1.0, 0.95, 0.9]));
                }
            }
        }
    }
    // A few small fish.
    for i in 0..5 {
        let x = (hash(i, 4) * 440.0 + time * (14.0 + i as f32 * 3.0)).rem_euclid(440.0) - 28.0;
        let y = [24.0, 148.0, 135.0, 12.0, 156.0][i as usize] + (time * 2.0 + i as f32).sin() * 3.0;
        let colour = hues[(i as usize + 1) % 5];
        canvas.ellipse(x, y, 9.0, 5.0, colour, 1.0);
        canvas.polygon(&[(x - 7.0, y), (x - 16.0, y - 6.0), (x - 16.0, y + 6.0)], colour, 1.0);
    }
    // The manta, seen from above, its wingtips beating.
    let beat = (time * 1.7).sin();
    let lift = (time * 1.7 - 1.2).sin() * 4.0;
    let (cx, cy) = (192.0, 80.0 + lift);
    let half: [Point; 10] = [(14.0, -44.0), (42.0, -40.0), (86.0, -34.0), (132.0, -18.0), (178.0, 14.0), (128.0, 10.0), (88.0, 14.0), (52.0, 24.0), (28.0, 42.0), (9.0, 52.0)];
    let place = |p: &Point, side: f32| {
        let far = (p.0 / 178.0).powi(2);
        (cx + side * p.0 * (1.0 - 0.1 * far * beat.abs()), cy + p.1 + far * beat * 26.0)
    };
    // Tail.
    let wag = (time * 1.4).sin() * 22.0;
    stroke(canvas, bend((cx, cy + 46.0), (cx, cy + 75.0), (cx + wag, cy + 80.0), (cx - wag * 0.5 + 34.0, cy + 102.0)), 70, (4.5, 2.0), ([0.2, 0.5, 1.0], [0.6, 0.9, 1.0]));
    // Horned head fins.
    for side in [-1.0f32, 1.0] {
        stroke(canvas, bend((cx + side * 15.0, cy - 40.0), (cx + side * 30.0, cy - 56.0), (cx + side * 28.0, cy - 68.0), (cx + side * 16.0, cy - 70.0)), 40, (9.0, 4.5), ([0.15, 0.45, 0.95], [0.6, 0.95, 1.0]));
    }
    let points: Vec<Point> = half.iter().map(|p| place(p, 1.0)).chain(half.iter().rev().map(|p| place(p, -1.0))).collect();
    let body = smooth(&points);
    canvas.polygon(&body, [0.35, 0.9, 1.0], 1.0);
    canvas.polygon(&shrink(&body, (cx, cy + 3.0), 0.91), [0.1, 0.35, 0.9], 1.0);
    canvas.polygon(&shrink(&body, (cx, cy - 4.0), 0.66), [0.18, 0.22, 0.7], 1.0);
    canvas.polygon(&shrink(&body, (cx, cy - 8.0), 0.34), [0.3, 0.2, 0.62], 1.0);
    for side in [-1.0f32, 1.0] {
        // Pale shoulder patches and glowing spots.
        stroke(canvas, bend((cx + side * 8.0, cy - 30.0), (cx + side * 24.0, cy - 30.0), (cx + side * 46.0, cy - 26.0), (cx + side * 70.0, cy - 17.0)), 30, (7.0, 2.0), ([0.9, 1.0, 1.0], [0.4, 0.8, 1.0]));
        for i in 0..7 {
            let p = place(&(28.0 + i as f32 * 19.0, 2.0 - (i % 2) as f32 * 11.0 - i as f32), side);
            let pulse = 0.75 + 0.25 * (time * 3.0 - i as f32).sin();
            canvas.dot(p.0, p.1, 4.5 - i as f32 * 0.3, [0.4 * pulse, pulse, pulse], 1.0);
        }
        canvas.dot(cx + side * 17.0, cy - 39.0, 4.0, [1.0, 1.0, 0.85], 1.0);
    }
    for i in 0..3 {
        canvas.line((cx - 6.0, cy - 8.0 + i as f32 * 14.0), (cx + 6.0, cy - 8.0 + i as f32 * 14.0), 2.0, [0.5, 0.85, 1.0], 1.0);
    }
}

pub(crate) fn jellyfish(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    let pulse = (time * 2.0).sin();
    let (cx, cy) = (192.0 + (time * 0.4).sin() * 12.0, 92.0 - pulse * 5.0);
    let (wide, tall) = (92.0 - pulse * 9.0, 76.0 + pulse * 6.0);
    // Drifting plankton.
    for i in 0..45 {
        let x = hash(i, 1) * 384.0 + (time * 0.5 + i as f32).sin() * 6.0;
        let y = (hash(i, 2) * 216.0 - time * (4.0 + hash(i, 3) * 6.0)).rem_euclid(216.0);
        canvas.dot(x, y, 2.0, rainbow(0.5 + hash(i, 5) * 0.3), 0.8);
    }
    // Long fine tentacles.
    for i in 0..9 {
        let k = i as f32 / 8.0 * 2.0 - 1.0;
        let along = |t: f32| (cx + k * wide * 0.9 * (1.0 - 0.15 * t) + (t * 7.0 - time * 2.4 + i as f32).sin() * 11.0 * t + k * t * 26.0, cy + 4.0 + t * (116.0 - k.abs() * 18.0));
        let colour = if i % 2 == 0 { [1.0, 0.3, 0.85] } else { [0.3, 0.85, 1.0] };
        stroke(canvas, along, 90, (3.2, 2.0), (colour, mix(colour, [0.3, 0.15, 0.8], 0.6)));
    }
    // Frilled arms.
    for i in 0..4 {
        let k = i as f32 - 1.5;
        let along = |t: f32| (cx + k * 17.0 + (t * 5.0 - time * 2.0 + k).sin() * 10.0 * t, cy + t * 96.0);
        for j in 0..48 {
            let t = j as f32 / 48.0;
            let (x, y) = along(t);
            let frill = 2.5 + (1.0 - t) * 5.0 + (j as f32 * 1.3 - time * 4.0).sin() * 2.0;
            canvas.dot(x, y, frill, mix([1.0, 0.75, 0.9], [0.8, 0.2, 0.75], t), 1.0);
        }
    }
    // The bell, with a scalloped hem.
    let dome = |k: f32| -> Vec<Point> {
        let top = (0..=40).map(|i| {
            let a = PI + i as f32 / 40.0 * PI;
            (cx + a.cos() * wide * k, cy + a.sin() * tall * k)
        });
        let hem = (0..=40).map(|i| {
            let t = i as f32 / 40.0;
            (cx + wide * k * (1.0 - 2.0 * t), cy + (t * PI * 8.0).sin().abs() * 11.0 * k)
        });
        top.chain(hem).collect()
    };
    canvas.polygon(&dome(1.0), [0.55, 0.3, 1.0], 1.0);
    canvas.polygon(&dome(0.87), [0.85, 0.25, 0.85], 1.0);
    canvas.polygon(&dome(0.68), [1.0, 0.4, 0.7], 1.0);
    canvas.polygon(&dome(0.42), [0.55, 0.2, 0.75], 1.0);
    for i in 0..4 {
        let x = cx + (i as f32 - 1.5) * 21.0;
        canvas.ellipse(x, cy - 17.0 - if i == 1 || i == 2 { 7.0 } else { 0.0 }, 8.0, 12.0, [1.0, 0.85, 0.55], 1.0);
    }
    for i in 0..9 {
        let a = PI + (i as f32 + 0.5) / 9.0 * PI;
        canvas.dot(cx + a.cos() * wide * 0.93, cy + a.sin() * tall * 0.93, 3.5, [0.7, 1.0, 1.0], 1.0);
    }
    // Shine on the dome.
    stroke(canvas, bend((cx - wide * 0.72, cy - tall * 0.3), (cx - wide * 0.65, cy - tall * 0.72), (cx - wide * 0.3, cy - tall * 0.84), (cx - wide * 0.05, cy - tall * 0.83)), 40, (3.0, 4.0), ([0.75, 0.9, 1.0], [1.0, 1.0, 1.0]));
}

pub(crate) fn phoenix(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    let beat = (time * 2.2).sin();
    let (cx, cy) = (192.0, 94.0 + (time * 2.2 - 1.4).sin() * 5.0);
    // Sparks rising.
    for i in 0..60 {
        let y = (hash(i, 2) * 216.0 - time * (14.0 + hash(i, 3) * 22.0)).rem_euclid(216.0);
        let x = hash(i, 1) * 384.0 + (time + i as f32).sin() * 8.0;
        canvas.dot(x, y, 1.0 + hash(i, 4) * 1.6, [1.0, 0.35 + hash(i, 5) * 0.5, 0.05], 0.9);
    }
    // Streaming tail plumes.
    for i in 0..5 {
        let k = i as f32 - 2.0;
        let wave = (time * 2.0 - k.abs() * 0.8 + k).sin();
        let end = (cx + k * 44.0 + wave * 14.0, 210.0 - k.abs() * 12.0);
        let curve = bend((cx, cy + 24.0), (cx + k * 8.0, cy + 70.0), (cx + k * 40.0 - wave * 20.0, cy + 78.0), end);
        stroke(canvas, &curve, 70, (5.5, 2.5), ([1.0, 0.75, 0.1], [0.95, 0.12, 0.25]));
        canvas.dot(end.0, end.1, 8.0, [1.0, 0.2, 0.2], 1.0);
        canvas.dot(end.0, end.1, 5.0, [1.0, 0.85, 0.2], 1.0);
        canvas.dot(end.0, end.1, 2.5, [0.2, 0.9, 0.9], 1.0);
    }
    // Wings: layers of long feathers fanned along the arm.
    for side in [-1.0f32, 1.0] {
        let shoulder = (cx + side * 12.0, cy);
        let elbow = (cx + side * 70.0, cy - 52.0 - beat * 12.0);
        let tip = (cx + side * 136.0, cy - 60.0 - beat * 20.0);
        let arm = bend(shoulder, (cx + side * 34.0, cy - 44.0 - beat * 6.0), elbow, tip);
        for (layer, (inner, outer, reach)) in
            [([1.0, 0.3, 0.1], [0.8, 0.05, 0.3], 1.0), ([1.0, 0.6, 0.05], [1.0, 0.22, 0.05], 0.68), ([1.0, 0.95, 0.4], [1.0, 0.6, 0.0], 0.38)].into_iter().enumerate()
        {
            for f in (0..11).rev() {
                let t = f as f32 / 10.0;
                let from = arm(t);
                let spread = PI * 0.55 - t * PI * 0.68 + (time * 2.2 - t * 2.0).sin() * 0.1;
                let angle = if side > 0.0 { spread } else { PI - spread };
                let long = (64.0 + t * 24.0 - (t - 0.8).max(0.0) * 60.0) * reach;
                blade(canvas, from, angle, long, 8.5 - layer as f32, inner, outer);
            }
        }
        stroke(canvas, arm, 60, (8.0, 3.0), ([1.0, 0.95, 0.5], [1.0, 0.55, 0.1]));
    }
    // Body, neck and head.
    blade(canvas, (cx, cy + 40.0), -PI / 2.0, 60.0, 20.0, [1.0, 0.9, 0.35], [1.0, 0.35, 0.05]);
    stroke(canvas, bend((cx, cy - 8.0), (cx - 4.0, cy - 30.0), (cx - 6.0, cy - 40.0), (cx + 1.0, cy - 48.0)), 30, (10.0, 8.0), ([1.0, 0.65, 0.05], [1.0, 0.85, 0.2]));
    let head = (cx + 1.0, cy - 50.0);
    for i in 0..3 {
        let sway = (time * 3.0 + i as f32).sin() * 3.0;
        let end = (head.0 - 24.0 - i as f32 * 4.0, head.1 - 30.0 + i as f32 * 11.0 + sway);
        stroke(canvas, bend(head, (head.0 - 4.0, head.1 - 16.0), (head.0 - 14.0, head.1 - 30.0), end), 30, (3.5, 2.0), ([1.0, 0.8, 0.2], [1.0, 0.15, 0.35]));
    }
    canvas.dot(head.0, head.1, 11.0, [1.0, 0.8, 0.15], 1.0);
    canvas.polygon(&[(head.0 + 8.0, head.1 - 6.0), (head.0 + 28.0, head.1 + 3.0), (head.0 + 8.0, head.1 + 6.0)], [1.0, 0.97, 0.75], 1.0);
    canvas.dot(head.0 + 3.0, head.1 - 2.0, 3.5, [0.3, 1.0, 1.0], 1.0);
}

pub(crate) fn flower(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    let (cx, cy) = (192.0, 108.0);
    for i in 0..6 {
        let side = if i < 3 { -1.0 } else { 1.0 };
        let angle = (i % 3) as f32 * 0.5 - 0.5 + (time * 0.9 + i as f32).sin() * 0.07;
        let angle = if side < 0.0 { PI - angle } else { angle };
        blade(canvas, (cx + side * 66.0, cy + 18.0), angle, 112.0 - (i % 3) as f32 * 8.0, 20.0, [0.6, 1.0, 0.3], [0.05, 0.55, 0.3]);
    }
    let layers: [(usize, f32, f32, Rgb, Rgb); 4] = [
        (12, 108.0, 26.0, [1.0, 0.35, 0.6], [0.65, 0.1, 0.75]),
        (10, 84.0, 24.0, [1.0, 0.6, 0.75], [1.0, 0.15, 0.45]),
        (8, 62.0, 20.0, [1.0, 0.85, 0.4], [1.0, 0.38, 0.25]),
        (6, 40.0, 14.0, [1.0, 1.0, 0.75], [1.0, 0.65, 0.15]),
    ];
    for (l, (count, long, wide, inner, outer)) in layers.into_iter().enumerate() {
        let way = if l % 2 == 0 { 1.0 } else { -1.0 };
        for i in 0..count {
            let angle = i as f32 / count as f32 * TAU + time * 0.09 * way + l as f32 * 0.27;
            let open = long * (1.0 + 0.05 * (time * 1.5 + i as f32 * 1.1 + l as f32).sin());
            blade(canvas, (cx, cy), angle, open, wide, inner, outer);
        }
    }
    canvas.dot(cx, cy, 19.0, [0.95, 0.55, 0.05], 1.0);
    for i in 0..36 {
        let r = (i as f32 / 36.0).sqrt() * 17.0;
        let a = i as f32 * 2.39996 - time * 0.3;
        canvas.dot(cx + a.cos() * r, cy + a.sin() * r, 2.2, if i % 3 == 0 { [0.6, 0.2, 0.1] } else { [1.0, 0.95, 0.3] }, 1.0);
    }
}

pub(crate) fn butterfly(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    let open = 1.0 - 0.45 * (0.5 - 0.5 * (time * 2.6).cos()).powf(1.5);
    let (cx, cy) = (192.0, 104.0 + (time * 2.6).sin() * 4.0);
    for i in 0..30 {
        let x = hash(i, 1) * 384.0 + (time * 0.6 + i as f32).sin() * 9.0;
        let y = (hash(i, 2) * 216.0 - time * 6.0).rem_euclid(216.0);
        canvas.dot(x, y, 1.8, [0.3, 0.7, 1.0], 0.7);
    }
    let fore: [Point; 9] = [(4.0, -18.0), (40.0, -64.0), (100.0, -94.0), (164.0, -96.0), (172.0, -70.0), (146.0, -36.0), (132.0, -6.0), (80.0, 2.0), (6.0, 0.0)];
    let hind: [Point; 8] = [(4.0, 0.0), (60.0, 2.0), (112.0, 20.0), (116.0, 56.0), (88.0, 90.0), (52.0, 98.0), (28.0, 66.0), (5.0, 22.0)];
    for side in [-1.0f32, 1.0] {
        let place = |p: &Point| (cx + side * p.0 * open, cy + p.1 - (p.0 / 172.0) * (1.0 - open) * 34.0);
        for (shape, root) in [(&hind[..], (8.0, 8.0)), (&fore[..], (8.0, -10.0))] {
            let wing = smooth(&shape.iter().map(place).collect::<Vec<_>>());
            let about = place(&root);
            canvas.polygon(&wing, [0.25, 0.1, 0.65], 1.0);
            canvas.polygon(&shrink(&wing, about, 0.9), [0.0, 0.4, 1.0], 1.0);
            canvas.polygon(&shrink(&wing, about, 0.7), [0.05, 0.7, 1.0], 1.0);
            canvas.polygon(&shrink(&wing, about, 0.46), [0.4, 0.95, 1.0], 1.0);
            canvas.polygon(&shrink(&wing, about, 0.22), [0.55, 0.3, 0.95], 1.0);
            // Veins, and pale spots round the edge.
            for i in (8..wing.len() - 8).step_by(9) {
                let rim = shrink(&wing[i..=i], about, 0.82)[0];
                canvas.line(about, rim, 1.4, [0.1, 0.2, 0.7], 0.9);
            }
            for i in (6..wing.len() - 10).step_by(5) {
                let p = shrink(&wing[i..=i], about, 0.945)[0];
                canvas.dot(p.0, p.1, 2.8, [1.0, 0.95, 0.85], 1.0);
            }
        }
    }
    for side in [-1.0f32, 1.0] {
        let end = (cx + side * (40.0 + (time * 2.0).sin() * 4.0), cy - 80.0);
        stroke(canvas, bend((cx, cy - 36.0), (cx + side * 6.0, cy - 62.0), (cx + side * 20.0, cy - 78.0), end), 50, (2.2, 2.2), ([0.75, 0.6, 1.0], [1.0, 0.8, 0.5]));
        canvas.dot(end.0, end.1, 5.0, [1.0, 0.75, 0.3], 1.0);
    }
    stroke(canvas, |t| (cx, cy - 22.0 + t * 74.0), 60, (9.0, 4.0), ([1.0, 0.65, 0.2], [0.8, 0.25, 0.55]));
    for i in 0..5 {
        canvas.line((cx - 5.0, cy + 6.0 + i as f32 * 9.0), (cx + 5.0, cy + 6.0 + i as f32 * 9.0), 1.6, [1.0, 0.9, 0.55], 1.0);
    }
    canvas.dot(cx, cy - 32.0, 11.0, [1.0, 0.75, 0.3], 1.0);
    for side in [-1.0f32, 1.0] {
        canvas.dot(cx + side * 6.0, cy - 35.0, 3.5, [0.4, 1.0, 0.9], 1.0);
    }
}

pub(crate) fn swan(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    // Moon and stars.
    canvas.glow(58.0, 46.0, 54.0, [1.0, 0.85, 0.5], 0.5);
    canvas.dot(58.0, 46.0, 25.0, [1.0, 0.9, 0.6], 1.0);
    for i in 0..40 {
        let glint = 0.6 + 0.4 * (time * 2.0 + i as f32 * 2.3).sin();
        canvas.dot(hash(i, 1) * 384.0, hash(i, 2) * 120.0, 1.5, [0.7 * glint, 0.8 * glint, glint], 1.0);
    }
    // Water.
    let water = 162.0;
    for row in 0..9 {
        let y = water + 4.0 + row as f32 * 6.0;
        for i in 0..9 {
            let x = (i as f32 * 52.0 + row as f32 * 23.0 + time * (8.0 + row as f32 * 2.0)).rem_euclid(460.0) - 38.0;
            let long = 16.0 + hash(row, i) * 22.0;
            let near = (1.0 - (x - 196.0).abs() / 130.0).max(0.0);
            let colour = mix([0.05, 0.3, 0.75], [0.75, 0.85, 1.0], near * (1.0 - row as f32 / 11.0));
            canvas.line((x, y), (x + long, y), 1.7, colour, 1.0);
        }
    }
    let bob = (time * 1.3).sin() * 2.5;
    let at = |x: f32, y: f32| (x, y + bob);
    // Far wing, raised behind the body.
    let lift = (time * 1.1).sin() * 0.07;
    for i in 0..9 {
        let t = i as f32 / 8.0;
        blade(canvas, at(196.0 + t * 22.0, 122.0), -2.05 + t * 1.6 + lift, 92.0 - (t - 0.45).abs() * 36.0, 12.0, [0.75, 0.82, 1.0], [0.45, 0.5, 0.9]);
    }
    // Body with an upturned tail.
    let body = smooth(&[at(136.0, 122.0), at(166.0, 112.0), at(214.0, 122.0), at(258.0, 126.0), at(304.0, 98.0), at(290.0, 140.0), at(256.0, 162.0), at(192.0, 168.0), at(142.0, 154.0)]);
    canvas.polygon(&body, [0.9, 0.93, 1.0], 1.0);
    // Near wing.
    for i in 0..6 {
        let t = i as f32 / 5.0;
        let droop = -0.32 + t * 0.46 + lift * 0.6;
        blade(canvas, at(170.0 + t * 8.0, 126.0 + t * 20.0), droop, 126.0 - t * 34.0, 10.0, [1.0, 1.0, 1.0], [0.6, 0.68, 0.98]);
    }
    // The curved neck and head.
    let nod = (time * 1.3 + 1.0).sin() * 3.0;
    let neck = bend(at(158.0, 140.0), (86.0, 122.0 + bob), (190.0 + nod, 56.0), (143.0 + nod, 38.0 + bob));
    stroke(canvas, &neck, 100, (18.0, 8.5), ([0.92, 0.94, 1.0], [1.0, 1.0, 1.0]));
    let head = at(137.0 + nod, 40.0);
    canvas.dot(head.0, head.1, 13.0, [1.0; 3], 1.0);
    canvas.polygon(&[(head.0 - 9.0, head.1 - 7.0), (head.0 - 36.0, head.1 + 17.0), (head.0 - 26.0, head.1 + 20.0), (head.0 - 2.0, head.1 + 9.0)], [1.0, 0.5, 0.05], 1.0);
    canvas.line((head.0 - 9.0, head.1 - 3.0), (head.0 - 3.0, head.1 - 3.0), 4.0, [0.2, 0.15, 0.3], 1.0);
    canvas.dot(head.0 - 3.0, head.1 - 4.0, 2.2, [0.4, 0.9, 1.0], 1.0);
    // Where it meets the water.
    for i in 0..3 {
        let grow = (time * 0.6 + i as f32 / 3.0).fract();
        let (rx, ry) = (90.0 + grow * 90.0, 6.0 + grow * 12.0);
        for k in 0..220 {
            let a = k as f32 / 220.0 * PI;
            canvas.dot(216.0 + a.cos() * rx, water + a.sin() * ry, 1.5, [0.3, 0.8, 1.0], 1.0 - grow);
        }
    }
}

/// Paints every pixel from a function of its place.
fn every(canvas: &mut Canvas, colour: impl Fn(f32, f32) -> Rgb) {
    let width = canvas.width as usize;
    for (i, pixel) in canvas.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let c = colour((i % width) as f32 + 0.5, (i / width) as f32 + 0.5);
        for (byte, v) in pixel.iter_mut().zip(c) {
            *byte = (v.clamp(0.0, 1.0) * 255.0) as u8;
        }
        pixel[3] = 255;
    }
}

pub(crate) fn universe(time: f32, canvas: &mut Canvas) {
    let (st, ct) = (-0.22f32).sin_cos();
    every(canvas, |x, y| {
        let (dx, dy) = (x - 192.0, y - 108.0);
        let (u, v) = ((dx * ct + dy * st) / 182.0, (dy * ct - dx * st) / 98.0);
        let r = u.hypot(v).max(0.001);
        let angle = v.atan2(u);
        let phase = angle * 2.0 - r.ln() * 7.0 - time * 0.7;
        let arm = (0.5 + 0.5 * phase.cos()).powf(2.2);
        // Between the arms and beyond the disc there is nothing to work out.
        if r >= 1.08 || (r > 0.34 && arm < 0.065) {
            return [0.0; 3];
        }
        // Grain that turns with the disc.
        let (s, c) = (angle - time * 0.12).sin_cos();
        let grain = cloud(c * r * 9.0 + 20.0, s * r * 9.0 + 20.0);
        let disc = ((1.08 - r) * 2.6).clamp(0.0, 1.0);
        let lit = (arm * (0.45 + grain * 1.3) - 0.12).max(0.0) * disc * 1.5;
        let hue = mix([1.0, 0.45, 0.75], [0.2, 0.55, 1.0], (r - 0.2) * 1.8);
        let hue = mix(hue, [0.55, 1.0, 1.0], (grain - 0.55) * 4.0);
        let core = (1.0 - r / 0.34).max(0.0);
        let gold = mix([1.0, 0.55, 0.15], [1.0, 1.0, 0.85], core * 1.4);
        let mut out = hue.map(|h| h * lit.min(1.0));
        out = mix(out, gold, (core * 2.2).min(1.0));
        out
    });
    for i in 0..110 {
        let glint = 0.55 + 0.45 * (time * (1.0 + hash(i, 4) * 2.0) + i as f32).sin();
        let size = if i % 17 == 0 { 2.8 } else { 1.3 };
        canvas.dot(hash(i, 1) * 384.0, hash(i, 2) * 216.0, size, mix([0.6, 0.75, 1.0], [1.0, 0.9, 0.6], hash(i, 3)), glint);
    }
}

pub(crate) fn aurora(time: f32, canvas: &mut Canvas) {
    let ridge = |x: f32| {
        let peak = |at: f32, high: f32, wide: f32| (high * (1.0 - (x - at).abs() / wide)).max(0.0);
        let high = peak(60.0, 58.0, 90.0).max(peak(150.0, 34.0, 70.0)).max(peak(262.0, 68.0, 105.0)).max(peak(362.0, 40.0, 75.0));
        (172.0 - high.max(8.0) - noise(x * 0.09, 3.0) * 7.0, high)
    };
    let sky = |x: f32, y: f32| {
        let mut out = [0.0f32; 3];
        // Three curtains, each with a bright wavy lower hem and rays above.
        for (i, (base, low, high)) in [(70.0, [0.1, 1.0, 0.8], [0.45, 0.2, 1.0]), (106.0, [0.2, 1.0, 0.35], [0.1, 0.55, 0.9]), (132.0, [0.85, 0.3, 1.0], [1.0, 0.15, 0.45])].into_iter().enumerate() {
            let k = i as f32;
            let hem = base + (x * 0.019 + time * 0.55 + k * 2.3).sin() * 22.0 + (x * 0.047 - time * 0.8 + k).sin() * 7.0;
            let up = hem - y;
            if !(-5.0..80.0).contains(&up) {
                continue;
            }
            let ray = noise(x * 0.11 + k * 31.0 + (y * 0.012), time * 0.7 + k);
            let patch = ((noise(x * 0.016 + k * 9.0 - time * 0.16, k) - 0.22) * 2.6).clamp(0.0, 1.0);
            let tall = 34.0 + ray * 46.0;
            let lit = if up >= 0.0 { (1.0 - up / tall).max(0.0).powf(1.2) * (0.3 + ray * 1.1) } else { (1.0 + up / 5.0).max(0.0) };
            let colour = mix(low, high, up / tall * 1.4);
            for c in 0..3 {
                out[c] += colour[c] * lit * patch * 1.15;
            }
        }
        out
    };
    // The skyline is the same all the way down, so it is found once.
    let skyline: Vec<(f32, f32)> = (0..canvas.width).map(|x| ridge(x as f32 + 0.5)).collect();
    every(canvas, |x, y| {
        let (top, high) = skyline[x as usize];
        if y > 172.0 {
            // The lake gives the sky back, rippled.
            let ripple = (y * 1.4 - time * 3.0 + (x * 0.05).sin()).sin();
            let back = sky(x + ripple * 4.0, (172.0 - y) * 2.6 + 148.0);
            let base = mix([0.02, 0.1, 0.24], back, 0.65);
            base.map(|v| v * (0.8 + 0.2 * ripple))
        } else if y > top {
            // Dark rock, which shows no words, under caps of snow.
            let snow = y < top + 5.0 || (high > 25.0 && y < top + high * 0.34 + noise(x * 0.17, y * 0.09) * 10.0 - 4.0);
            if snow { [0.85, 0.95, 1.0] } else { [0.03, 0.04, 0.07] }
        } else {
            sky(x, y)
        }
    });
    for i in 0..60 {
        let glint = 0.5 + 0.5 * (time * 2.0 + i as f32 * 1.9).sin();
        canvas.dot(hash(i, 1) * 384.0, hash(i, 2) * 90.0, 1.4, [0.9, 0.95, 1.0], glint);
    }
}

pub(crate) fn black_hole(time: f32, canvas: &mut Canvas) {
    // Hot gas: bright streaks circling, faster near the middle.
    let gas = |r: f32, angle: f32| {
        let turn = angle + time * 90.0 / r.max(40.0);
        let (s, c) = turn.sin_cos();
        let streak = cloud(r * 0.14 + c * 1.3, s * 2.6 + r * 0.03);
        (streak * 2.1 - 0.35).clamp(0.15, 1.25)
    };
    let fire = |heat: f32| {
        if heat > 0.6 {
            mix([1.0, 0.65, 0.1], [1.0, 0.98, 0.85], (heat - 0.6) * 2.5)
        } else {
            mix([0.55, 0.04, 0.2], [1.0, 0.65, 0.1], heat / 0.6)
        }
    };
    every(canvas, |x, y| {
        let (dx, dy) = (x - 192.0, y - 108.0);
        let (u, v) = (dx * 0.995 + dy * 0.1, dy * 0.995 - dx * 0.1);
        let r = u.hypot(v).max(0.001);
        // The side coming towards us is the brighter.
        let side = 1.0 - u / 190.0 * 0.35;
        let mut out = [0.0f32; 3];
        // Light from the far side of the disc, bent over and under.
        if r > 49.0 && r < 96.0 {
            let reach = if v < 0.0 { 46.0 } else { 26.0 };
            let fade = (1.0 - (r - 52.0) / reach).clamp(0.0, 1.0) * ((r - 49.0) / 3.0).min(1.0);
            let heat = fade * (0.45 + 0.55 * gas(r * 1.6, v.atan2(u))) * side;
            out = fire(heat).map(|c| c * (heat * 2.0).min(1.0));
        }
        // The thin ring of light at the edge of the shadow.
        let ring = (1.0 - (r - 46.0).abs() / 3.5).max(0.0);
        out = mix(out, [1.0, 0.85, 0.55], ring * 1.6);
        // The flat disc, passing in front below and hidden behind above.
        let deep = v * 4.3;
        let far = u.hypot(deep);
        if far > 58.0 && far < 188.0 && (v > 0.0 || r > 49.0) {
            let edge = ((far - 58.0) / 10.0).min((188.0 - far) / 60.0).clamp(0.0, 1.0);
            let heat = (1.25 - (far - 58.0) / 150.0) * gas(far, deep.atan2(u)) * side;
            out = mix(out, fire(heat), edge * (0.35 + heat).min(1.0));
        }
        out
    });
    for i in 0..90 {
        let (x, y) = (hash(i, 1) * 384.0, hash(i, 2) * 216.0);
        if (x - 192.0).hypot((y - 108.0) * 1.3) > 110.0 {
            let glint = 0.55 + 0.45 * (time * 1.7 + i as f32).sin();
            canvas.dot(x, y, 1.4, mix([0.6, 0.75, 1.0], [1.0, 0.85, 0.7], hash(i, 3)), glint);
        }
    }
}

pub(crate) fn compass(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    let (cx, cy) = (192.0, 108.0);
    let at = |angle: f32, r: f32| (cx + angle.sin() * r, cy - angle.cos() * r);
    canvas.glow(cx, cy, 150.0, [0.1, 0.3, 0.8], 0.3);
    canvas.dot(cx, cy, 107.0, [1.0, 0.72, 0.15], 1.0);
    canvas.dot(cx, cy, 101.0, [0.55, 0.3, 0.05], 1.0);
    canvas.dot(cx, cy, 97.0, [1.0, 0.88, 0.45], 1.0);
    canvas.dot(cx, cy, 93.0, [0.02, 0.03, 0.08], 1.0);
    for i in 0..48 {
        // None beside the four letters, which need room to be read.
        if ![0, 1, 11].contains(&(i % 12)) {
            let a = i as f32 / 48.0 * TAU;
            canvas.line(at(a, if i % 6 == 0 { 80.0 } else { 85.0 }), at(a, 90.0), if i % 6 == 0 { 2.2 } else { 1.2 }, [0.5, 0.85, 1.0], 1.0);
        }
    }
    // Bosses round the rim, lit one after another.
    for i in 0..8 {
        let a = i as f32 / 8.0 * TAU + TAU / 16.0;
        let p = at(a, 102.0);
        let lit = 0.5 + 0.5 * (time * 2.0 - i as f32 * 0.8).sin();
        canvas.dot(p.0, p.1, 4.5, mix([0.9, 0.15, 0.15], [1.0, 1.0, 0.8], lit), 1.0);
    }
    // The rose: each point half light, half shade.
    for (count, turn, long, light, shade) in [
        (8, TAU / 16.0, 36.0, [0.35, 0.8, 0.75], [0.1, 0.45, 0.5]),
        (4, TAU / 8.0, 46.0, [0.4, 0.65, 1.0], [0.2, 0.3, 0.75]),
        (4, 0.0, 54.0, [1.0, 0.92, 0.6], [0.85, 0.52, 0.1]),
    ] {
        for i in 0..count {
            let a = i as f32 / count as f32 * TAU + turn;
            canvas.polygon(&[at(a, long), at(a - 0.75, 17.0), (cx, cy)], light, 1.0);
            canvas.polygon(&[at(a, long), at(a + 0.75, 17.0), (cx, cy)], shade, 1.0);
        }
    }
    // Big letters in thick strokes, each on a grid from -1 to 1.
    let letters: [&[Point]; 4] = [
        &[(-1.0, 1.0), (-1.0, -1.0), (1.0, 1.0), (1.0, -1.0)],
        &[(1.0, -1.0), (-1.0, -1.0), (-1.0, 0.0), (0.6, 0.0), (-1.0, 0.0), (-1.0, 1.0), (1.0, 1.0)],
        &[(1.0, -1.0), (-1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (1.0, 1.0), (-1.0, 1.0)],
        &[(-1.3, -1.0), (-0.7, 1.0), (0.0, -0.3), (0.7, 1.0), (1.3, -1.0)],
    ];
    for (i, path) in letters.into_iter().enumerate() {
        let p = at(i as f32 * TAU / 4.0, 71.0);
        let colour = if i == 0 { [1.0, 0.35, 0.3] } else { [1.0, 0.95, 0.8] };
        for pair in path.windows(2) {
            let [a, b] = [pair[0], pair[1]].map(|q| (p.0 + q.0 * 13.0, p.1 + q.1 * 15.0));
            canvas.line(a, b, 2.8, colour, 1.0);
        }
    }
    // The needle hunts for north.
    let a = (time * 0.7).sin() * 0.55 + (time * 2.3).sin() * 0.13;
    for (way, light, shade) in [(0.0, [1.0, 0.3, 0.3], [0.8, 0.05, 0.15]), (PI, [0.95, 0.97, 1.0], [0.55, 0.65, 0.85])] {
        let a = a + way;
        canvas.polygon(&[at(a, 54.0), at(a - PI / 2.0, 11.0), (cx, cy)], light, 1.0);
        canvas.polygon(&[at(a, 54.0), at(a + PI / 2.0, 11.0), (cx, cy)], shade, 1.0);
    }
    canvas.dot(cx, cy, 10.0, [1.0, 0.8, 0.25], 1.0);
    canvas.dot(cx, cy, 4.0, [1.0, 1.0, 0.85], 1.0);
}
