//! Subjects for the ASCII animations.

use crate::art::{cloud, mix};
use crate::draw::{rainbow, Rgb};
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

type Point = (f32, f32);

/// A smooth closed outline through the given points.
fn smooth(corners: &[Point]) -> Vec<Point> {
    let n = corners.len();
    let mut out = Vec::with_capacity(n * 8);
    for i in 0..n {
        let [a, b, c, d] = [n - 1, 0, 1, 2].map(|k| corners[(i + k) % n]);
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

/// A stroke that narrows from one end to the other.
fn taper(canvas: &mut Canvas, from: Point, to: Point, wide: f32, narrow: f32, colour: Rgb) {
    let steps = ((to.0 - from.0).hypot(to.1 - from.1) / 1.5).ceil().max(1.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        canvas.dot(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t, wide + (narrow - wide) * t, colour, 1.0);
    }
}

/// Twinkling stars.
fn stars(canvas: &mut Canvas, time: f32, count: i32) {
    for i in 0..count {
        let twinkle = 0.55 + 0.45 * (time * (1.0 + hash(i, 3)) + i as f32).sin();
        canvas.dot(hash(i, 1) * 384.0, hash(i, 2) * 216.0, 1.0 + hash(i, 4), [0.75, 0.85, 1.0], twinkle);
    }
}

pub(crate) fn moon(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    stars(canvas, time, 70);
    canvas.glow(192.0, 108.0, 150.0, [0.45, 0.55, 1.0], 0.45);
    let turn = (time * 0.15).sin() * 0.12;
    // Shaded here, without the shine a polished ball would have.
    for py in 14..=202 {
        for px in 98..=286 {
            let (x, y) = ((px as f32 - 192.0) / 94.0, (py as f32 - 108.0) / 94.0);
            let out = x.hypot(y);
            if out > 1.0 {
                continue;
            }
            let z = (1.0 - out * out).sqrt();
            // The face rocks a little, as the real one does.
            let lon = x + turn;
            let seas = cloud(lon * 2.4 + 4.0, y * 2.4 + 9.0);
            let base = mix([1.0, 0.94, 0.72], [0.68, 0.6, 0.62], (seas - 0.45) * 5.0);
            let base = mix(base, [1.0, 0.98, 0.88], (cloud(lon * 9.0, y * 9.0) - 0.64) * 3.0);
            let lit = 0.62 + 0.4 * (z * 0.75 - x * 0.45 - y * 0.4).max(0.0);
            canvas.blend(px, py, base.map(|v| v * lit), (1.0 - out) * 94.0);
        }
    }
    let craters: [(f32, f32, f32); 6] = [(158.0, 62.0, 13.0), (226.0, 144.0, 18.0), (236.0, 78.0, 9.0), (144.0, 130.0, 10.0), (190.0, 176.0, 8.0), (196.0, 100.0, 7.0)];
    for (x, y, r) in craters {
        canvas.dot(x, y, r, [1.0, 0.98, 0.85], 0.95);
        canvas.dot(x + r * 0.18, y + r * 0.18, r * 0.68, [0.62, 0.5, 0.45], 0.95);
    }
    // Rays thrown out of the largest crater.
    for i in 0..7 {
        let a = i as f32 * 0.92 + 0.4;
        canvas.line((226.0 + a.cos() * 22.0, 144.0 + a.sin() * 22.0), (226.0 + a.cos() * 44.0, 144.0 + a.sin() * 34.0), 1.4, [1.0, 0.97, 0.85], 0.7);
    }
    // Thin clouds passing in front.
    for (i, y) in [(0, 55.0), (1, 150.0), (2, 185.0)] {
        let x = (time * (6.0 + i as f32 * 3.0) + i as f32 * 170.0).rem_euclid(560.0) - 90.0;
        for k in 0..7 {
            let k = k as f32 - 3.0;
            canvas.ellipse(x + k * 17.0, y + (k * 2.3).sin() * 3.0, 24.0, 9.0 - k.abs() * 1.6, [0.45, 0.3, 0.85], 0.55);
        }
    }
}

pub(crate) fn peacock(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    let hub = (192.0, 176.0);
    canvas.glow(hub.0, 120.0, 190.0, [0.0, 0.35, 0.3], 0.3);
    // Rows of feathers, the outermost first.
    for (row, &(long, count)) in [(162.0, 15), (122.0, 12), (82.0, 9)].iter().enumerate() {
        for i in 0..count {
            let spread = i as f32 / (count - 1) as f32 * 2.0 - 1.0;
            let angle = spread * 1.62 + (time * 1.3 + i as f32 * 0.5 + row as f32).sin() * 0.018;
            let (s, c) = angle.sin_cos();
            // The fan is wider than it is tall.
            let at = |d: f32| (hub.0 + s * d * 1.12, hub.1 - c * d * 0.97);
            let tip = at(long);
            taper(canvas, hub, tip, 2.0, 3.0, [0.05, 0.55, 0.3]);
            for k in 3..12 {
                let d = long * k as f32 / 12.0;
                let (x, y) = at(d);
                for side in [-1.0, 1.0] {
                    let barb = (x + (c * side * 9.0) + s * 7.0, y + (s * side * 9.0) - c * 7.0);
                    canvas.line((x, y), barb, 1.2, [0.1, 0.75, 0.35 + 0.2 * (k % 2) as f32], 0.9);
                }
            }
            let pulse = 1.0 + 0.08 * (time * 2.0 - i as f32 * 0.7 - row as f32).sin().max(0.0);
            let size = (14.0 - row as f32 * 1.5) * pulse;
            canvas.dot(tip.0, tip.1, size, [0.15, 0.95, 0.35], 1.0);
            canvas.dot(tip.0, tip.1, size * 0.76, [1.0, 0.75, 0.1], 1.0);
            canvas.dot(tip.0, tip.1 + 1.0, size * 0.52, [0.0, 0.85, 0.95], 1.0);
            canvas.dot(tip.0, tip.1 + 2.0, size * 0.3, [0.25, 0.1, 0.9], 1.0);
        }
    }
    // Body, neck, head and crest.
    let sway = (time * 1.1).sin() * 3.0;
    canvas.ellipse(192.0, 176.0, 25.0, 32.0, [0.05, 0.2, 0.95], 1.0);
    taper(canvas, (192.0, 165.0), (192.0 + sway, 112.0), 14.0, 8.0, [0.1, 0.35, 1.0]);
    for i in -2..=2 {
        let top = (192.0 + sway + i as f32 * 8.0, 82.0 + (i as f32).abs() * 3.0);
        canvas.line((192.0 + sway, 102.0), top, 1.3, [0.3, 0.8, 1.0], 1.0);
        canvas.dot(top.0, top.1, 3.5, [0.3, 1.0, 0.9], 1.0);
    }
    canvas.dot(192.0 + sway, 110.0, 12.0, [0.15, 0.5, 1.0], 1.0);
    for side in [-1.0, 1.0] {
        canvas.ellipse(192.0 + sway + side * 6.0, 107.0, 4.0, 3.0, [1.0; 3], 1.0);
        canvas.dot(192.0 + sway + side * 6.0, 107.0, 2.0, [0.0; 3], 1.0);
        canvas.line((192.0 + side * 9.0, 200.0), (192.0 + side * 14.0, 213.0), 2.0, [1.0, 0.65, 0.2], 1.0);
    }
    canvas.polygon(&[(186.0 + sway, 113.0), (198.0 + sway, 113.0), (192.0 + sway, 127.0)], [1.0, 0.75, 0.15], 1.0);
}

pub(crate) fn sakura(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    canvas.dot(326.0, 40.0, 24.0, [1.0, 0.9, 0.65], 1.0);
    let bark = [0.62, 0.3, 0.18];
    canvas.ellipse(192.0, 212.0, 150.0, 8.0, [0.45, 0.15, 0.35], 1.0);
    taper(canvas, (196.0, 212.0), (180.0, 164.0), 19.0, 13.0, bark);
    taper(canvas, (180.0, 164.0), (196.0, 112.0), 13.0, 9.0, bark);
    let limbs: [(Point, Point, f32); 7] = [
        ((182.0, 160.0), (100.0, 112.0), 8.0),
        ((100.0, 112.0), (50.0, 112.0), 5.0),
        ((188.0, 138.0), (282.0, 108.0), 8.0),
        ((282.0, 108.0), (330.0, 118.0), 5.0),
        ((196.0, 115.0), (140.0, 55.0), 7.0),
        ((196.0, 115.0), (250.0, 50.0), 7.0),
        ((196.0, 112.0), (196.0, 36.0), 6.0),
    ];
    for &(from, to, wide) in &limbs {
        taper(canvas, from, to, wide, 2.5, bark);
    }
    let clumps: [(f32, f32, f32); 13] = [
        (56.0, 106.0, 30.0), (98.0, 90.0, 36.0), (130.0, 56.0, 36.0), (174.0, 34.0, 34.0), (222.0, 34.0, 34.0), (262.0, 58.0, 36.0),
        (292.0, 94.0, 36.0), (328.0, 118.0, 27.0), (160.0, 80.0, 30.0), (228.0, 82.0, 30.0), (132.0, 112.0, 20.0), (258.0, 122.0, 19.0), (196.0, 60.0, 24.0),
    ];
    for (n, &(x, y, r)) in clumps.iter().enumerate() {
        let n = n as i32;
        let sway = (time * 0.9 + x * 0.03).sin() * 2.5;
        for i in 0..(r * 1.3) as i32 {
            let angle = hash(n, i) * TAU;
            let far = hash(i, n + 20).sqrt() * r;
            let (bx, by) = (x + sway + angle.cos() * far, y + angle.sin() * far * 0.7);
            let tone = hash(n + 40, i);
            let colour = mix([1.0, 0.3, 0.58], [1.0, 0.8, 0.88], tone);
            for p in 0..5 {
                let a = p as f32 / 5.0 * TAU + tone * 3.0;
                canvas.dot(bx + a.cos() * 3.6, by + a.sin() * 3.6, 3.0, colour, 1.0);
            }
            canvas.dot(bx, by, 1.8, [1.0, 0.85, 0.25], 1.0);
        }
    }
    for i in 0..45 {
        let speed = 12.0 + hash(i, 5) * 18.0;
        let y = (hash(i, 6) * 220.0 + time * speed).rem_euclid(220.0);
        let x = (hash(i, 7) * 384.0 + time * 8.0 + (time * 1.5 + i as f32).sin() * 10.0).rem_euclid(384.0);
        let lean = (time * 2.0 + i as f32).sin();
        canvas.ellipse(x, y, 3.0 + lean.abs() * 2.0, 2.5, [1.0, 0.55, 0.75], 1.0);
    }
}

pub(crate) fn snow_globe(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    let (cx, cy, r) = (192.0, 94.0, 90.0);
    canvas.glow(cx, cy, 150.0, [0.2, 0.4, 0.9], 0.3);
    // The night inside the glass.
    canvas.sphere_with(cx, cy, r, (-0.4, -0.6), |_, y| mix([0.05, 0.08, 0.35], [0.12, 0.3, 0.65], (y + 1.0) * 0.5));
    canvas.ellipse(cx, 156.0, 66.0, 18.0, [0.85, 0.92, 1.0], 1.0);
    // A cottage with lit windows.
    canvas.rect(204.0, 118.0, 46.0, 36.0, [0.8, 0.22, 0.18], 1.0);
    canvas.polygon(&[(197.0, 120.0), (227.0, 92.0), (257.0, 120.0)], [0.95, 0.95, 1.0], 1.0);
    let warm = 0.85 + 0.15 * (time * 3.0).sin();
    for x in [209.0, 234.0] {
        canvas.rect(x, 126.0, 11.0, 11.0, [warm, warm * 0.82, 0.15], 1.0);
    }
    canvas.rect(222.0, 139.0, 10.0, 15.0, [0.45, 0.22, 0.08], 1.0);
    // A tall fir with lamps.
    canvas.rect(150.0, 140.0, 10.0, 16.0, [0.55, 0.3, 0.12], 1.0);
    for k in 0..3 {
        let y = 70.0 + k as f32 * 24.0;
        let half = 20.0 + k as f32 * 9.0;
        canvas.polygon(&[(155.0, y - 14.0), (155.0 + half, y + 28.0), (155.0 - half, y + 28.0)], [0.05, 0.7 - k as f32 * 0.08, 0.35], 1.0);
    }
    for i in 0..10 {
        let y = 74.0 + i as f32 * 7.0;
        let x = 155.0 + (i as f32 * 2.3).sin() * (6.0 + i as f32 * 2.4);
        let lit = 0.7 + 0.3 * (time * 2.5 + i as f32 * 1.7).sin();
        canvas.dot(x, y, 3.2, rainbow(i as f32 * 0.17).map(|v| v.max(0.3) * lit), 1.0);
    }
    canvas.dot(155.0, 54.0, 6.0, [1.0, 0.9, 0.2], 1.0);
    for i in 0..110 {
        let speed = 8.0 + hash(i, 2) * 14.0;
        let y = (hash(i, 3) * 180.0 + time * speed).rem_euclid(180.0) + 4.0;
        let x = 102.0 + hash(i, 1) * 180.0 + (time + i as f32).sin() * 5.0;
        if (x - cx).hypot(y - cy) < r - 5.0 {
            canvas.dot(x, y, 1.2 + hash(i, 4) * 1.4, [1.0; 3], 1.0);
        }
    }
    // Rim of the glass and its shine.
    for i in 0..360 {
        let a = i as f32 / 360.0 * TAU;
        canvas.dot(cx + a.cos() * r, cy + a.sin() * r, 2.4, [0.55, 0.85, 1.0], 1.0);
    }
    for i in 0..40 {
        let a = PI * 1.08 + i as f32 / 40.0 * 1.0;
        canvas.dot(cx + a.cos() * 77.0, cy + a.sin() * 77.0, 3.5 * (i as f32 / 40.0 * PI).sin() + 0.5, [0.9, 0.97, 1.0], 0.95);
    }
    canvas.polygon(&[(132.0, 168.0), (252.0, 168.0), (272.0, 212.0), (112.0, 212.0)], [0.6, 0.25, 0.1], 1.0);
    for (y, half) in [(170.0, 62.0), (208.0, 81.0)] {
        canvas.pill(cx - half, y - 4.0, half * 2.0, 8.0, [1.0, 0.65, 0.1], [1.0, 0.9, 0.35]);
    }
    canvas.pill(160.0, 184.0, 64.0, 13.0, [1.0, 0.85, 0.3], [1.0, 0.65, 0.1]);
}

pub(crate) fn stag(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    stars(canvas, time, 45);
    canvas.glow(215.0, 100.0, 170.0, [0.1, 0.35, 0.8], 0.35);
    let body = [0.25, 0.8, 1.0];
    let far = [0.12, 0.42, 0.8];
    let breath = (time * 1.5).sin() * 1.2;
    canvas.ellipse(190.0, 210.0, 130.0, 6.0, [0.15, 0.3, 0.6], 1.0);
    // Legs: the far pair first.
    for (hip, knee, hoof, colour) in [
        ((135.0, 140.0), (142.0, 175.0), (132.0, 207.0), far),
        ((212.0, 140.0), (224.0, 173.0), (222.0, 207.0), far),
        ((118.0, 136.0), (102.0, 172.0), (108.0, 208.0), body),
        ((232.0, 140.0), (240.0, 174.0), (244.0, 208.0), body),
    ] {
        taper(canvas, hip, knee, 11.0, 5.0, colour);
        taper(canvas, knee, hoof, 5.0, 3.5, colour);
        canvas.dot(hoof.0 + 1.0, hoof.1, 4.5, [0.8, 0.95, 1.0], 1.0);
    }
    let torso = smooth(&[(102.0, 122.0), (130.0, 110.0), (175.0, 118.0), (218.0, 108.0), (250.0, 126.0), (240.0, 154.0), (200.0, 160.0), (150.0, 150.0), (112.0, 152.0)]);
    canvas.polygon(&torso, body, 1.0);
    canvas.ellipse(175.0, 138.0 + breath, 55.0, 13.0, [0.45, 0.92, 1.0], 0.8);
    canvas.polygon(&[(108.0, 120.0), (85.0, 114.0), (100.0, 136.0)], [0.85, 0.97, 1.0], 1.0);
    canvas.polygon(&smooth(&[(212.0, 112.0), (232.0, 78.0), (248.0, 66.0), (264.0, 78.0), (254.0, 100.0), (252.0, 135.0)]), body, 1.0);
    taper(canvas, (246.0, 92.0), (240.0, 140.0), 7.0, 4.0, [0.8, 0.96, 1.0]);
    // Antlers.
    let gold = [1.0, 0.85, 0.35];
    for (root, side, shade) in [((244.0, 68.0), -1.0f32, gold), ((260.0, 68.0), 1.0, [1.0, 0.92, 0.55])] {
        let at = |x: f32, y: f32| (root.0 + x * side, root.1 + y);
        let beam = [at(0.0, 0.0), at(22.0, -16.0), at(48.0, -28.0), at(64.0, -44.0), at(66.0, -62.0)];
        for (k, pair) in beam.windows(2).enumerate() {
            let wide = 5.0 - k as f32 * 0.8;
            taper(canvas, pair[0], pair[1], wide, wide - 0.8, shade);
        }
        for (from, to) in [(1, at(14.0, -42.0)), (2, at(38.0, -58.0)), (2, at(76.0, -26.0)), (3, at(84.0, -52.0)), (3, at(48.0, -66.0))] {
            taper(canvas, beam[from], to, 3.2, 1.8, shade);
            let spark = 0.5 + 0.5 * (time * 2.0 + to.0).sin();
            canvas.glow(to.0, to.1, 9.0, [1.0, 0.95, 0.7], spark);
            canvas.dot(to.0, to.1, 1.5 + spark * 1.5, [1.0; 3], 1.0);
        }
    }
    // Head, turned to the right.
    for (dx, dy) in [(-28.0, -6.0), (-16.0, -16.0)] {
        taper(canvas, (250.0, 76.0), (250.0 + dx, 76.0 + dy), 6.0, 1.5, body);
    }
    canvas.polygon(&smooth(&[(238.0, 68.0), (256.0, 62.0), (274.0, 74.0), (298.0, 90.0), (292.0, 100.0), (270.0, 94.0), (248.0, 90.0)]), [0.4, 0.9, 1.0], 1.0);
    canvas.dot(264.0, 76.0, 3.5, [1.0; 3], 1.0);
    canvas.dot(294.0, 93.0, 4.0, [0.1, 0.25, 0.6], 1.0);
    // Motes rising about it.
    for i in 0..40 {
        let y = 215.0 - (hash(i, 8) * 210.0 + time * (6.0 + hash(i, 9) * 12.0)).rem_euclid(210.0);
        let x = 40.0 + hash(i, 10) * 310.0 + (time + i as f32).sin() * 6.0;
        canvas.dot(x, y, 1.0 + hash(i, 11) * 1.5, mix([0.3, 1.0, 0.8], [1.0, 0.9, 0.5], hash(i, 12)), 0.9);
    }
}

pub(crate) fn supernova(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    stars(canvas, time, 60);
    let (cx, cy) = (192.0, 108.0);
    canvas.glow(cx, cy, 150.0, [0.55, 0.1, 0.8], 0.55);
    // Ragged shells of gas, turning against each other.
    for (shell, &(radius, colour)) in [(96.0, [0.55, 0.2, 1.0]), (76.0, [1.0, 0.15, 0.5]), (54.0, [1.0, 0.45, 0.05])].iter().enumerate() {
        let turn = time * 0.09 * if shell % 2 == 0 { 1.0 } else { -1.4 };
        for i in 0..150 {
            let a = i as f32 / 150.0 * TAU + turn;
            let ragged = cloud((i as f32 / 150.0 * TAU).cos() * 3.0 + 5.0 + shell as f32 * 7.0, (i as f32 / 150.0 * TAU).sin() * 3.0 + time * 0.12);
            let d = radius * (0.65 + ragged * 0.65);
            let (x, y) = (cx + a.cos() * d * 1.4, cy + a.sin() * d);
            canvas.dot(x, y, 3.0 + hash(i, shell as i32) * 6.0, mix(colour, [0.1, 0.8, 1.0], (ragged - 0.55) * 4.0), 0.9);
        }
    }
    // Spikes of light.
    for i in 0..16 {
        let a = i as f32 / 16.0 * TAU + time * 0.05;
        let long = if i % 2 == 0 { 170.0 } else { 105.0 } * (0.9 + 0.1 * (time * 2.0 + i as f32 * 2.1).sin());
        taper(canvas, (cx, cy), (cx + a.cos() * long, cy + a.sin() * long), if i % 2 == 0 { 4.5 } else { 3.0 }, 0.5, [1.0, 0.85, 0.45]);
    }
    // Embers flying out.
    for i in 0..110 {
        let age = (time * (0.12 + hash(i, 4) * 0.2) + hash(i, 5)).fract();
        let a = hash(i, 6) * TAU;
        let d = 25.0 + age * 190.0;
        canvas.dot(cx + a.cos() * d * 1.2, cy + a.sin() * d * 0.85, 3.0 * (1.0 - age) + 0.8, mix([1.0, 0.95, 0.6], [1.0, 0.25, 0.4], age), 1.0);
    }
    let pulse = 1.0 + 0.06 * (time * 3.0).sin();
    canvas.glow(cx, cy, 62.0 * pulse, [1.0, 0.95, 0.7], 1.0);
    canvas.dot(cx, cy, 24.0 * pulse, [1.0, 0.95, 0.7], 1.0);
    canvas.dot(cx, cy, 15.0 * pulse, [1.0; 3], 1.0);
}

pub(crate) fn whale(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    stars(canvas, time, 35);
    canvas.dot(52.0, 40.0, 20.0, [1.0, 0.9, 0.6], 1.0);
    let lift = (time * 1.1).sin() * 5.0;
    let tilt = (time * 1.1 - 0.8).sin() * 0.035;
    let (s, c) = tilt.sin_cos();
    let place = |(x, y): Point| (195.0 + (x - 195.0) * c - (y - 170.0) * s, 170.0 + (x - 195.0) * s + (y - 170.0) * c + lift);
    let shape = |points: &[Point]| smooth(points).into_iter().map(place).collect::<Vec<_>>();
    let back = [0.12, 0.4, 0.92];
    // The far flipper.
    canvas.polygon(&shape(&[(180.0, 98.0), (140.0, 82.0), (96.0, 52.0), (88.0, 40.0), (108.0, 43.0), (155.0, 62.0), (205.0, 80.0)]), [0.1, 0.3, 0.68], 1.0);
    // Body, rising from the sea with the head up to the right.
    canvas.polygon(
        &shape(&[(128.0, 215.0), (140.0, 160.0), (168.0, 104.0), (210.0, 58.0), (258.0, 28.0), (296.0, 17.0), (306.0, 27.0), (298.0, 50.0), (284.0, 92.0), (260.0, 142.0), (232.0, 180.0), (215.0, 215.0)]),
        back,
        1.0,
    );
    // Pale throat with its grooves.
    canvas.polygon(&shape(&[(298.0, 48.0), (284.0, 92.0), (260.0, 142.0), (232.0, 180.0), (215.0, 212.0), (192.0, 205.0), (205.0, 155.0), (232.0, 105.0), (265.0, 66.0)]), [0.82, 0.93, 1.0], 1.0);
    for k in 0..4 {
        let k = k as f32;
        let points = [(286.0 - k * 9.0, 61.0 + k * 3.0), (262.0 - k * 11.0, 105.0 + k * 4.0), (236.0 - k * 10.0, 152.0 + k * 4.0), (214.0 - k * 7.0, 195.0)];
        for pair in points.windows(2) {
            canvas.line(place(pair[0]), place(pair[1]), 1.8, [0.25, 0.55, 0.9], 1.0);
        }
    }
    // Mouth, eye and the knobs on its head.
    for pair in [(304.0, 29.0), (278.0, 50.0), (250.0, 66.0), (228.0, 90.0)].windows(2) {
        canvas.line(place(pair[0]), place(pair[1]), 2.2, [0.02, 0.08, 0.3], 1.0);
    }
    let eye = place((226.0, 80.0));
    canvas.dot(eye.0, eye.1, 6.0, [1.0; 3], 1.0);
    canvas.dot(eye.0 + 1.0, eye.1, 3.2, [0.0; 3], 1.0);
    for at in [(262.0, 30.0), (277.0, 24.0), (291.0, 22.0), (246.0, 40.0), (232.0, 51.0)] {
        let p = place(at);
        canvas.dot(p.0, p.1, 3.0, [0.55, 0.8, 1.0], 1.0);
    }
    // The long near flipper, white along its edge.
    let fin = shape(&[(212.0, 112.0), (248.0, 128.0), (300.0, 135.0), (352.0, 122.0), (366.0, 126.0), (352.0, 143.0), (306.0, 162.0), (252.0, 162.0), (208.0, 145.0)]);
    canvas.polygon(&fin, [0.18, 0.55, 1.0], 1.0);
    for pair in [(222.0, 118.0), (250.0, 131.0), (300.0, 138.0), (350.0, 126.0), (362.0, 127.0)].windows(2) {
        canvas.line(place(pair[0]), place(pair[1]), 4.0, [0.85, 0.95, 1.0], 1.0);
    }
    // The sea.
    for row in 0..4 {
        let level = 182.0 + row as f32 * 10.0;
        let colour = mix([0.0, 0.75, 0.8], [0.05, 0.2, 0.75], row as f32 / 3.0);
        for x in (0..384).step_by(3) {
            let y = level + (x as f32 * 0.045 + time * (1.6 - row as f32 * 0.2) + row as f32 * 2.0).sin() * 5.0;
            canvas.rect(x as f32, y, 3.0, 216.0 - y, colour, 1.0);
            canvas.rect(x as f32, y, 3.0, 2.5, [0.6, 0.95, 1.0], 0.8);
        }
    }
    // Spray thrown up round it.
    for i in 0..150 {
        let age = (time * (0.5 + hash(i, 2) * 0.4) + hash(i, 3)).fract();
        let side = hash(i, 4) * 2.0 - 1.0;
        let x = 178.0 + side * (42.0 + age * 75.0);
        let y = 194.0 - (age * (1.0 - age) * 4.0) * (20.0 + hash(i, 5) * 58.0);
        canvas.dot(x, y, 3.2 * (1.0 - age) + 0.8, mix([1.0; 3], [0.3, 0.75, 1.0], age), 1.0);
    }
    for i in 0..22 {
        let x = 112.0 + i as f32 * 6.5;
        canvas.dot(x, 196.0 + (time * 4.0 + i as f32).sin() * 3.0, 6.0, [0.85, 0.97, 1.0], 0.95);
    }
}

pub(crate) fn living_tree(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    stars(canvas, time, 40);
    canvas.glow(192.0, 80.0, 160.0, [0.05, 0.45, 0.3], 0.35);
    let bark = [0.85, 0.5, 0.18];
    // Roots, with sap running down them.
    for (i, &(x, y)) in [(70.0, 210.0), (125.0, 213.0), (172.0, 215.0), (222.0, 215.0), (268.0, 212.0), (320.0, 207.0)].iter().enumerate() {
        let from = (192.0, 168.0);
        let bend = ((from.0 + x) / 2.0, 194.0);
        taper(canvas, from, bend, 9.0, 5.0, bark);
        taper(canvas, bend, (x, y), 5.0, 2.0, bark);
        let t = (time * 0.4 + i as f32 * 0.37).fract();
        canvas.dot(bend.0 + (x - bend.0) * t, bend.1 + (y - bend.1) * t, 4.0, [0.4, 1.0, 0.8], 1.0);
    }
    taper(canvas, (192.0, 178.0), (192.0, 100.0), 20.0, 12.0, bark);
    let limbs: [(Point, Point); 7] = [
        ((188.0, 135.0), (105.0, 100.0)),
        ((196.0, 135.0), (279.0, 100.0)),
        ((190.0, 112.0), (135.0, 58.0)),
        ((194.0, 112.0), (249.0, 58.0)),
        ((192.0, 110.0), (192.0, 45.0)),
        ((140.0, 115.0), (70.0, 115.0)),
        ((244.0, 115.0), (314.0, 115.0)),
    ];
    for &(from, to) in &limbs {
        taper(canvas, from, to, 7.0, 2.5, bark);
    }
    // Light climbing the trunk in a twist.
    for i in 0..26 {
        let y = 180.0 - (i as f32 * 3.4 + time * 14.0).rem_euclid(88.0);
        canvas.dot(192.0 + (y * 0.12 + time).sin() * 9.0, y, 2.2, [1.0, 0.95, 0.5], 1.0);
    }
    let clumps: [(f32, f32, f32); 12] = [
        (68.0, 102.0, 30.0), (106.0, 80.0, 36.0), (134.0, 46.0, 34.0), (192.0, 33.0, 36.0), (250.0, 46.0, 34.0), (278.0, 80.0, 36.0),
        (316.0, 102.0, 30.0), (162.0, 70.0, 28.0), (222.0, 70.0, 28.0), (124.0, 112.0, 20.0), (260.0, 112.0, 20.0), (192.0, 62.0, 20.0),
    ];
    for (n, &(x, y, r)) in clumps.iter().enumerate() {
        let n = n as i32;
        let sway = (time * 0.8 + x * 0.025).sin() * 2.5;
        for i in 0..(r * 2.4) as i32 {
            let a = hash(n, i) * TAU;
            let far = hash(i, n + 30).sqrt() * r;
            let (lx, ly) = (x + sway + a.cos() * far, y + a.sin() * far * 0.72);
            let wave = 0.5 + 0.5 * (lx * 0.025 + ly * 0.04 - time * 1.2).sin();
            let leaf = mix([0.05, 0.65, 0.3], [0.55, 1.0, 0.15], hash(n + 50, i));
            canvas.dot(lx, ly, 3.8, mix(leaf, [0.0, 0.85, 0.9], wave * 0.6), 1.0);
        }
    }
    // Fruit of light and fireflies.
    for i in 0..18 {
        let (x, y, r) = clumps[i % clumps.len()];
        let at = (x + (hash(i as i32, 61) - 0.5) * r * 1.4, y + (hash(i as i32, 62) - 0.5) * r);
        let lit = 0.75 + 0.25 * (time * 2.0 + i as f32).sin();
        canvas.dot(at.0, at.1, 4.5, [lit, lit * 0.8, 0.1], 1.0);
    }
    for i in 0..30 {
        let x = hash(i, 71) * 384.0 + (time * 0.7 + i as f32).sin() * 14.0;
        let y = 90.0 + hash(i, 72) * 118.0 + (time * 0.9 + i as f32 * 2.0).cos() * 9.0;
        canvas.dot(x, y, 1.8, [1.0, 1.0, 0.4], 0.5 + 0.5 * (time * 3.0 + i as f32).sin());
    }
}

/// How many points every silhouette is given, so that one can become another.
const POINTS: usize = 180;

/// The same outline as evenly spaced points, clockwise from its topmost middle.
fn even(corners: &[Point]) -> Vec<Point> {
    let n = corners.len();
    let length = |i: usize| {
        let (a, b) = (corners[i], corners[(i + 1) % n]);
        (b.0 - a.0).hypot(b.1 - a.1)
    };
    let total: f32 = (0..n).map(length).sum();
    let (mut at, mut passed) = (0, 0.0);
    let mut out: Vec<Point> = (0..POINTS)
        .map(|i| {
            let want = total * i as f32 / POINTS as f32;
            while passed + length(at) < want && at + 1 < n {
                passed += length(at);
                at += 1;
            }
            let t = (want - passed) / length(at).max(0.001);
            let (a, b) = (corners[at], corners[(at + 1) % n]);
            (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t)
        })
        .collect();
    let area: f32 = (0..POINTS).map(|i| out[i].0 * out[(i + 1) % POINTS].1 - out[(i + 1) % POINTS].0 * out[i].1).sum();
    if area < 0.0 {
        out.reverse();
    }
    let first = (0..POINTS)
        .min_by(|&a, &b| {
            let score = |p: Point| p.0.atan2(-p.1).abs();
            score(out[a]).total_cmp(&score(out[b]))
        })
        .unwrap_or(0);
    out.rotate_left(first);
    out
}

/// The silhouettes, about the middle of the canvas.
fn form(which: usize) -> Vec<Point> {
    let round = |n: usize| (0..n).map(move |i| i as f32 / n as f32 * TAU);
    match which {
        // Star.
        0 => even(&(0..10)
            .map(|i| {
                let a = i as f32 / 10.0 * TAU;
                let r = if i % 2 == 0 { 108.0 } else { 48.0 };
                (a.sin() * r, -a.cos() * r + 8.0)
            })
            .collect::<Vec<_>>()),
        // Heart.
        1 => even(&round(200)
            .map(|t| {
                let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
                (16.0 * t.sin().powi(3) * 6.3, -y * 6.3 - 14.0)
            })
            .collect::<Vec<_>>()),
        // Butterfly.
        2 => {
            let half = [(5.0, -38.0), (40.0, -78.0), (100.0, -98.0), (142.0, -84.0), (132.0, -38.0), (96.0, -6.0), (50.0, 4.0), (104.0, 24.0), (108.0, 66.0), (80.0, 94.0), (42.0, 82.0), (14.0, 44.0), (0.0, 62.0)];
            let mut all = half.to_vec();
            all.extend(half.iter().rev().skip(1).map(|p: &Point| (-p.0, p.1)));
            all.push((0.0, -30.0));
            even(&smooth(&all))
        }
        // Crescent moon: the edge of one circle, then back along another.
        3 => {
            let (r, bite, shift) = (100.0f32, 86.0f32, 55.0f32);
            let x = (r * r - bite * bite + shift * shift) / (2.0 * shift);
            let (from, to) = (((r * r - x * x).sqrt()).atan2(x), TAU - ((r * r - x * x).sqrt()).atan2(x));
            let inner = ((r * r - x * x).sqrt()).atan2(x - shift);
            let mut all: Vec<Point> = (0..=100).map(|i| from + (to - from) * i as f32 / 100.0).map(|a| (a.cos() * r + 22.0, a.sin() * r)).collect();
            all.extend((0..=80).map(|i| TAU - inner - (TAU - 2.0 * inner) * i as f32 / 80.0).map(|a| (a.cos() * bite + shift + 22.0, a.sin() * bite)));
            even(&all)
        }
        // Flower.
        _ => even(&round(240)
            .map(|a| {
                let r = 62.0 + 40.0 * (a * 3.0).cos().abs().powf(0.5);
                (a.sin() * r, -a.cos() * r)
            })
            .collect::<Vec<_>>()),
    }
}

pub(crate) fn thousand_forms(time: f32, canvas: &mut Canvas) {
    const EACH: f32 = 4.0;
    canvas.clear([0.0; 3]);
    stars(canvas, time, 50);
    let which = (time / EACH) as usize;
    // Each shape is held, then flows into the next.
    let t = ((time / EACH).fract() * 2.2 - 1.2).clamp(0.0, 1.0);
    let t = t * t * (3.0 - 2.0 * t);
    let (from, to) = (form(which % 5), form((which + 1) % 5));
    let outline: Vec<Point> = from
        .iter()
        .zip(&to)
        .enumerate()
        .map(|(i, (a, b))| {
            let ripple = 1.0 + 0.018 * (i as f32 / POINTS as f32 * TAU * 6.0 + time * 2.5).sin();
            ((a.0 + (b.0 - a.0) * t) * ripple, (a.1 + (b.1 - a.1) * t) * ripple)
        })
        .collect();
    let hues = [0.13, 0.95, 0.52, 0.65, 0.82, 1.13];
    let hue = hues[which % 5] + (hues[which % 5 + 1] - hues[which % 5]) * t;
    canvas.glow(192.0, 108.0, 160.0, rainbow(hue), 0.25);
    let at = |k: f32| outline.iter().map(|p| (192.0 + p.0 * k, 108.0 + p.1 * k)).collect::<Vec<_>>();
    for ring in 0..9 {
        let k = 1.0 - ring as f32 * 0.108;
        let colour = rainbow(hue + ring as f32 * 0.028 + 0.025 * (time * 2.0 - ring as f32).sin());
        let pale = if ring % 2 == 0 { 0.05 } else { 0.4 } + ring as f32 * 0.03;
        canvas.polygon(&at(k), mix(colour, [1.0; 3], pale), 1.0);
    }
    let rim = at(1.04);
    for (i, p) in rim.iter().enumerate().step_by(3) {
        let lit = 0.5 + 0.5 * (i as f32 * 0.2 - time * 4.0).sin();
        canvas.dot(p.0, p.1, 1.5 + lit * 2.0, mix(rainbow(hue + 0.1), [1.0; 3], lit), 1.0);
    }
}
