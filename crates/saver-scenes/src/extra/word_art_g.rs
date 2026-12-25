//! More subjects for the ASCII animations: animals, things and the sky.

use crate::art::{cloud, mix};
use crate::draw::{rainbow, Rgb};
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

type Point = (f32, f32);

/// Any time at all, made safe to take sines of.
fn safe(time: f32) -> f32 {
    if time.is_finite() { time.rem_euclid(3600.0) } else { 0.0 }
}

fn bend(a: Point, b: Point, c: Point, d: Point) -> impl Fn(f32) -> Point {
    move |t| {
        let u = 1.0 - t;
        let k = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
        (k[0] * a.0 + k[1] * b.0 + k[2] * c.0 + k[3] * d.0, k[0] * a.1 + k[1] * b.1 + k[2] * c.1 + k[3] * d.1)
    }
}

fn stroke(canvas: &mut Canvas, along: impl Fn(f32) -> Point, steps: usize, width: (f32, f32), colour: (Rgb, Rgb)) {
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let (x, y) = along(t);
        canvas.dot(x, y, width.0 + (width.1 - width.0) * t, mix(colour.0, colour.1, t), 1.0);
    }
}

/// An oval turned by `lean`.
fn oval(canvas: &mut Canvas, x: f32, y: f32, wide: f32, tall: f32, lean: f32, colour: Rgb) {
    let (s, c) = lean.sin_cos();
    let points: [Point; 32] = std::array::from_fn(|i| {
        let a = i as f32 / 32.0 * TAU;
        let (u, v) = (a.cos() * wide, a.sin() * tall);
        (x + u * c - v * s, y + u * s + v * c)
    });
    canvas.polygon(&points, colour, 1.0);
}

fn stars(canvas: &mut Canvas, time: f32, count: i32, low: f32) {
    for i in 0..count {
        let glint = 0.6 + 0.4 * (time * 2.0 + i as f32 * 2.3).sin();
        canvas.dot(hash(i, 1) * 384.0, hash(i, 2) * low, if i % 9 == 0 { 2.6 } else { 1.6 }, [0.7, 0.85, 1.0], glint);
    }
}

/// Now and then, shut.
fn blink(time: f32) -> f32 {
    if (time + 1.0).rem_euclid(4.3) < 0.18 { 0.15 } else { 1.0 }
}

fn bamboo(canvas: &mut Canvas, time: f32, x: f32, lean: f32) {
    let at = |y: f32| x + lean * (216.0 - y) / 216.0 + (time * 0.8 + x).sin() * 3.0 * (216.0 - y) / 216.0;
    for i in 0..6 {
        let (low, high) = (216.0 - i as f32 * 38.0, 216.0 - (i + 1) as f32 * 38.0 + 4.0);
        canvas.line((at(low), low), (at(high), high), 7.0, [0.25, 0.85, 0.25], 1.0);
        canvas.line((at(high) - 8.0, high), (at(high) + 8.0, high), 3.0, [0.7, 1.0, 0.35], 1.0);
        if i % 2 == 1 {
            let side = if (i / 2) % 2 == 0 { 1.0 } else { -1.0 };
            oval(canvas, at(high) + side * 22.0, high - 6.0, 22.0, 6.0, side * -0.35, [0.4, 1.0, 0.35]);
        }
    }
}

pub(crate) fn panda(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    bamboo(canvas, time, 40.0, 14.0);
    bamboo(canvas, time, 348.0, -14.0);
    let white = [0.97, 0.97, 0.94];
    let dark = [0.24, 0.2, 0.44];
    let breath = (time * 1.6).sin() * 1.5;
    // Body and paws.
    canvas.ellipse(192.0, 196.0, 92.0, 56.0 + breath, white, 1.0);
    oval(canvas, 118.0, 180.0, 27.0, 46.0, 0.5, dark);
    oval(canvas, 266.0, 180.0, 27.0, 46.0, -0.5, dark);
    let y = 92.0 + breath;
    let tilt = (time * 0.7).sin() * 3.0;
    // Ears, head.
    for side in [-1.0f32, 1.0] {
        canvas.dot(192.0 + side * 66.0 + tilt, y - 56.0, 29.0, dark, 1.0);
        canvas.dot(192.0 + side * 66.0 + tilt, y - 56.0, 13.0, [0.6, 0.3, 0.65], 1.0);
    }
    oval(canvas, 192.0 + tilt, y, 90.0, 76.0, 0.0, white);
    // Eye patches and eyes.
    let open = blink(time);
    for side in [-1.0f32, 1.0] {
        let x = 192.0 + tilt + side * 37.0;
        oval(canvas, x, y - 4.0, 22.0, 31.0, side * 0.65, dark);
        oval(canvas, x - side * 4.0, y - 8.0, 11.0, 11.0 * open, 0.0, [1.0; 3]);
        if open > 0.5 {
            canvas.dot(x - side * 4.0, y - 7.0, 6.5, [0.1, 0.7, 0.9], 1.0);
            canvas.dot(x - side * 4.0, y - 7.0, 3.0, [0.0; 3], 1.0);
        }
        canvas.dot(192.0 + tilt + side * 58.0, y + 35.0, 11.0, [1.0, 0.55, 0.65], 1.0);
    }
    oval(canvas, 192.0 + tilt, y + 28.0, 17.0, 11.0, 0.0, dark);
    canvas.line((192.0 + tilt, y + 36.0), (192.0 + tilt, y + 48.0), 4.0, dark, 1.0);
    let mouth = bend((170.0 + tilt, y + 46.0), (180.0 + tilt, y + 60.0), (192.0 + tilt, y + 54.0), (192.0 + tilt, y + 46.0));
    stroke(canvas, mouth, 30, (2.6, 2.6), (dark, dark));
    let mouth = bend((214.0 + tilt, y + 46.0), (204.0 + tilt, y + 60.0), (192.0 + tilt, y + 54.0), (192.0 + tilt, y + 46.0));
    stroke(canvas, mouth, 30, (2.6, 2.6), (dark, dark));
}

pub(crate) fn penguin(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    stars(canvas, time, 30, 120.0);
    // Snow falling.
    for i in 0..45 {
        let y = (hash(i, 4) * 216.0 + time * (14.0 + hash(i, 5) * 16.0)).rem_euclid(216.0);
        let x = hash(i, 3) * 384.0 + (time + i as f32).sin() * 8.0;
        canvas.dot(x, y, 2.2, [0.85, 0.95, 1.0], 1.0);
    }
    canvas.polygon(&[(40.0, 216.0), (90.0, 192.0), (300.0, 190.0), (350.0, 216.0)], [0.35, 0.8, 1.0], 1.0);
    canvas.polygon(&[(70.0, 202.0), (95.0, 192.0), (298.0, 190.0), (320.0, 201.0)], [0.85, 0.98, 1.0], 1.0);
    let sway = (time * 2.0).sin() * 0.06;
    let (s, c) = sway.sin_cos();
    let at = |u: f32, v: f32| (192.0 + u * c + v * s, 196.0 + u * s - v * c);
    let orange = [1.0, 0.6, 0.05];
    for side in [-1.0f32, 1.0] {
        oval(canvas, 192.0 + side * 32.0, 196.0, 27.0, 10.0, side * 0.15, orange);
    }
    // Flippers.
    let flap = 0.45 + (time * 3.0).sin() * 0.25;
    let coat = [0.15, 0.3, 0.75];
    for side in [-1.0f32, 1.0] {
        let p = at(side * 58.0, 112.0);
        let tip = (p.0 + side * flap.sin() * 78.0, p.1 + flap.cos() * 70.0);
        canvas.polygon(&[p, (p.0 + side * 22.0, p.1 + 8.0), tip, (p.0 - side * 2.0, p.1 + 40.0)], coat, 1.0);
    }
    let body = |canvas: &mut Canvas, v: f32, wide: f32, tall: f32, colour: Rgb| {
        let p = at(0.0, v);
        oval(canvas, p.0, p.1, wide, tall, sway, colour);
    };
    body(canvas, 76.0, 69.0, 76.0, coat);
    body(canvas, 137.0, 55.0, 52.0, coat);
    body(canvas, 68.0, 51.0, 64.0, [0.97, 0.98, 1.0]);
    for side in [-1.0f32, 1.0] {
        let p = at(side * 21.0, 138.0);
        oval(canvas, p.0, p.1, 26.0, 28.0, 0.0, [0.97, 0.98, 1.0]);
        let e = at(side * 20.0, 144.0);
        oval(canvas, e.0, e.1, 8.0, 10.0 * blink(time), 0.0, [0.0; 3]);
        canvas.dot(e.0 + 2.0, e.1 - 3.0, 2.8, [1.0; 3], blink(time));
        let k = at(side * 38.0, 124.0);
        canvas.dot(k.0, k.1, 8.0, [1.0, 0.5, 0.6], 1.0);
    }
    canvas.polygon(&[at(-23.0, 128.0), at(0.0, 137.0), at(23.0, 128.0), at(0.0, 106.0)], orange, 1.0);
    canvas.line(at(-22.0, 127.0), at(22.0, 127.0), 2.2, [0.8, 0.25, 0.0], 1.0);
    // A scarf.
    canvas.line(at(-48.0, 104.0), at(0.0, 93.0), 7.5, [1.0, 0.15, 0.25], 1.0);
    canvas.line(at(0.0, 93.0), at(48.0, 104.0), 7.5, [1.0, 0.15, 0.25], 1.0);
    let end = at(30.0 + (time * 2.3).sin() * 4.0, 52.0);
    canvas.line(at(24.0, 96.0), end, 9.0, [1.0, 0.15, 0.25], 1.0);
}

pub(crate) fn giraffe(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    stars(canvas, time, 35, 90.0);
    canvas.dot(62.0, 62.0, 34.0, [1.0, 0.45, 0.15], 1.0);
    canvas.ellipse(192.0, 232.0, 230.0, 26.0, [0.2, 0.65, 0.2], 1.0);
    // A flat-topped tree on the right.
    canvas.line((344.0, 210.0), (336.0, 100.0), 6.0, [0.6, 0.35, 0.2], 1.0);
    for (x, y, w) in [(336.0, 90.0, 46.0), (306.0, 104.0, 28.0), (362.0, 108.0, 30.0)] {
        oval(canvas, x, y, w, 14.0, 0.0, [0.15, 0.75, 0.35]);
    }
    let hide: Rgb = [1.0, 0.76, 0.18];
    let spot: Rgb = [0.75, 0.3, 0.04];
    let nod = (time * 0.9).sin() * 6.0;
    // Far legs, tail, body, near legs.
    for (x, foot) in [(128.0, 120.0), (196.0, 204.0)] {
        canvas.line((x, 140.0), (foot, 206.0), 7.0, [0.75, 0.5, 0.1], 1.0);
        canvas.dot(foot, 207.0, 7.0, spot, 1.0);
    }
    let swish = (time * 2.0).sin() * 10.0;
    stroke(canvas, bend((100.0, 126.0), (78.0, 130.0), (78.0, 150.0), (78.0 + swish, 176.0)), 40, (4.0, 3.0), (hide, hide));
    canvas.ellipse(78.0 + swish, 182.0, 7.0, 11.0, spot, 1.0);
    oval(canvas, 156.0, 138.0, 62.0, 34.0, -0.12, hide);
    for (x, foot) in [(112.0, 100.0), (184.0, 184.0)] {
        canvas.line((x, 140.0), (x - 3.0, 172.0), 10.0, hide, 1.0);
        canvas.line((x - 3.0, 172.0), (foot, 207.0), 7.0, hide, 1.0);
        canvas.dot(foot, 208.0, 8.0, spot, 1.0);
    }
    // Neck and head.
    let head = (252.0 + nod, 44.0 + nod * 0.4);
    canvas.polygon(&[(170.0, 114.0), (head.0 - 15.0, head.1 - 4.0), (head.0 + 10.0, head.1 + 8.0), (212.0, 146.0)], hide, 1.0);
    for i in 0..9 {
        let t = i as f32 / 8.0;
        let p = (170.0 + (head.0 - 15.0 - 170.0) * t, 114.0 + (head.1 - 4.0 - 114.0) * t);
        canvas.dot(p.0 - 2.0, p.1, 6.0, spot, 1.0);
    }
    for (x, y, r) in [(120.0, 128.0, 13.0), (148.0, 150.0, 12.0), (152.0, 120.0, 11.0), (180.0, 140.0, 13.0), (110.0, 150.0, 8.0)] {
        oval(canvas, x, y, r, r * 0.8, x, spot);
    }
    for i in 0..5 {
        let t = 0.08 + i as f32 * 0.19;
        let side = if i % 2 == 0 { -5.0 } else { 7.0 };
        oval(canvas, 193.0 + (head.0 - 3.0 - 193.0) * t + side, 128.0 + (head.1 - 128.0) * t, 9.0, 11.0, 0.6, spot);
    }
    for dx in [-8.0, 8.0] {
        canvas.line((head.0 + dx, head.1 - 8.0), (head.0 + dx - 4.0, head.1 - 32.0), 3.5, hide, 1.0);
        canvas.dot(head.0 + dx - 4.0, head.1 - 33.0, 6.0, spot, 1.0);
    }
    let flick = (time * 3.1).sin().max(0.0).powi(6) * 0.4;
    oval(canvas, head.0 - 24.0, head.1 - 9.0, 19.0, 8.0, 0.35 + flick, hide);
    oval(canvas, head.0 + 6.0, head.1, 26.0, 19.0, 0.3, hide);
    oval(canvas, head.0 + 33.0, head.1 + 13.0, 23.0, 14.0, 0.45, [1.0, 0.9, 0.55]);
    canvas.dot(head.0 + 45.0, head.1 + 13.0, 3.5, spot, 1.0);
    oval(canvas, head.0 + 8.0, head.1 - 5.0, 7.0, 7.0 * blink(time), 0.0, [0.0; 3]);
    canvas.dot(head.0 + 10.0, head.1 - 7.0, 2.2, [1.0; 3], blink(time));
    canvas.line((head.0 + 26.0, head.1 + 22.0), (head.0 + 47.0, head.1 + 24.0), 2.0, spot, 1.0);
}

pub(crate) fn octopus(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    for i in 0..22 {
        let y = 216.0 - (hash(i, 2) * 240.0 + time * (10.0 + hash(i, 3) * 18.0)).rem_euclid(240.0);
        let x = hash(i, 1) * 384.0 + (time + i as f32).sin() * 5.0;
        let r = 4.0 + hash(i, 4) * 5.0;
        canvas.dot(x, y, r, [0.25, 0.7, 1.0], 0.8);
        canvas.dot(x, y, r * 0.6, [0.0; 3], 1.0);
    }
    let bob = (time * 1.3).sin() * 4.0;
    let skin: Rgb = [1.0, 0.25, 0.55];
    let shade: Rgb = [0.75, 0.1, 0.55];
    // Eight arms, curling.
    for i in 0..8 {
        let k = i as f32 - 3.5;
        let side = k.signum();
        let from = (192.0 + k * 15.0, 120.0 + bob);
        let reach = k.abs() / 3.5;
        let wave = (time * 1.8 + i as f32 * 1.3).sin() * 13.0;
        let end = (192.0 + k * 44.0 + wave, 202.0 - reach * reach * 70.0);
        let arm = bend(from, (192.0 + k * 22.0, 172.0 + wave), (192.0 + k * 40.0 - side * wave, 228.0 - reach * 25.0), end);
        let colour = if i % 2 == 0 { skin } else { shade };
        stroke(canvas, &arm, 70, (15.0, 4.0), (colour, colour));
        for j in 1..8 {
            let t = j as f32 / 8.5;
            let p = arm(t);
            canvas.dot(p.0, p.1 + 3.0, 4.8 - t * 2.4, [1.0, 0.8, 0.75], 1.0);
        }
    }
    oval(canvas, 192.0, 70.0 + bob, 70.0 + (time * 1.3).cos() * 3.0, 66.0, 0.0, skin);
    oval(canvas, 192.0, 108.0 + bob, 58.0, 30.0, 0.0, skin);
    for (x, y, r) in [(160.0, 34.0, 10.0), (182.0, 20.0, 6.0), (146.0, 56.0, 6.0)] {
        canvas.dot(x, y + bob, r, [1.0, 0.65, 0.8], 1.0);
    }
    for side in [-1.0f32, 1.0] {
        let x = 192.0 + side * 30.0;
        let open = blink(time);
        oval(canvas, x, 92.0 + bob, 20.0, 23.0 * open, 0.0, [1.0, 0.98, 0.9]);
        oval(canvas, x + (time * 0.6).sin() * 5.0, 95.0 + bob, 10.0, 13.0 * open, 0.0, [0.05, 0.0, 0.1]);
        canvas.dot(x + (time * 0.6).sin() * 5.0 + 4.0, 89.0 + bob, 4.0, [1.0; 3], open);
    }
    let mouth = bend((180.0, 119.0 + bob), (186.0, 130.0 + bob), (198.0, 130.0 + bob), (204.0, 119.0 + bob));
    stroke(canvas, mouth, 30, (2.8, 2.8), ([0.3, 0.0, 0.2], [0.3, 0.0, 0.2]));
}

pub(crate) fn bonsai(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    let wood: Rgb = [0.72, 0.4, 0.18];
    let grain: Rgb = [0.95, 0.62, 0.3];
    let limb = |canvas: &mut Canvas, p: [Point; 4], wide: (f32, f32)| {
        stroke(canvas, bend(p[0], p[1], p[2], p[3]), 90, wide, (wood, wood));
    };
    limb(canvas, [(196.0, 176.0), (140.0, 140.0), (246.0, 118.0), (196.0, 62.0)], (19.0, 7.0));
    limb(canvas, [(186.0, 140.0), (150.0, 128.0), (130.0, 140.0), (98.0, 118.0)], (9.0, 4.0));
    limb(canvas, [(208.0, 114.0), (240.0, 118.0), (250.0, 92.0), (288.0, 98.0)], (8.0, 4.0));
    stroke(canvas, bend((196.0, 172.0), (160.0, 142.0), (232.0, 122.0), (200.0, 80.0)), 70, (3.0, 2.0), (grain, grain));
    for side in [-1.0f32, 1.0] {
        stroke(canvas, bend((194.0, 160.0), (194.0, 178.0), (194.0 + side * 24.0, 170.0), (194.0 + side * 48.0, 180.0)), 40, (10.0, 3.0), (wood, wood));
    }
    // Pads of leaves.
    for (n, (x, y, wide, tall)) in [(98.0, 104.0, 62.0, 25.0), (292.0, 84.0, 60.0, 25.0), (188.0, 46.0, 80.0, 36.0)].into_iter().enumerate() {
        let sway = (time * 0.9 + n as f32 * 2.0).sin() * 3.0;
        oval(canvas, x + sway, y + 6.0, wide, tall * 0.7, 0.0, [0.05, 0.45, 0.2]);
        for i in 0..46 {
            let a = hash(i, n as i32 + 20) * TAU;
            let r = hash(i, n as i32 + 30).sqrt();
            let (px, py) = (x + sway + a.cos() * r * wide, y + a.sin() * r * tall - (1.0 - r) * 5.0);
            let up = ((y + tall - py) / (2.0 * tall)).clamp(0.0, 1.0);
            canvas.dot(px, py, 9.0, mix([0.08, 0.55, 0.2], [0.55, 1.0, 0.25], up), 1.0);
        }
        for i in 0..6 {
            canvas.dot(x + sway + (hash(i, n as i32 + 40) - 0.5) * wide * 1.6, y + (hash(i, n as i32 + 50) - 0.6) * tall, 4.0, [1.0, 0.55, 0.75], 1.0);
        }
    }
    // Soil and pot.
    canvas.ellipse(192.0, 180.0, 98.0, 9.0, [0.25, 0.7, 0.25], 1.0);
    canvas.polygon(&[(94.0, 184.0), (290.0, 184.0), (264.0, 208.0), (120.0, 208.0)], [0.1, 0.5, 0.95], 1.0);
    canvas.rect(86.0, 179.0, 212.0, 9.0, [0.35, 0.85, 1.0], 1.0);
    canvas.rect(114.0, 193.0, 156.0, 4.0, [1.0, 0.85, 0.35], 1.0);
    for x in [132.0, 228.0] {
        canvas.rect(x, 208.0, 24.0, 7.0, [0.35, 0.85, 1.0], 1.0);
    }
    for i in 0..8 {
        let age = (time * 0.13 + hash(i, 2)).fract();
        let x = 90.0 + hash(i, 1) * 220.0 + (age * 12.0 + i as f32).sin() * 12.0;
        oval(canvas, x, 60.0 + age * 160.0, 6.0, 3.5, age * 9.0, [1.0, 0.6, 0.8]);
    }
}

pub(crate) fn steam_train(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    stars(canvas, time, 40, 90.0);
    // Smoke trailing back from the funnel.
    for i in (0..11).rev() {
        let age = (time * 0.35 + i as f32 / 11.0).fract();
        let x = 290.0 - age * 270.0;
        let y = 40.0 - (age * PI * 0.8).sin() * 16.0 + (i % 3) as f32 * 4.0;
        canvas.dot(x, y, 9.0 + age * 20.0, mix([0.95, 0.97, 1.0], [0.3, 0.35, 0.6], age), 1.0);
    }
    let jig = (time * 9.0).sin() * 0.8;
    let red: Rgb = [0.95, 0.12, 0.15];
    let gold: Rgb = [1.0, 0.8, 0.15];
    let teal: Rgb = [0.05, 0.65, 0.55];
    // Cab.
    canvas.rect(52.0, 70.0 + jig, 98.0, 100.0, red, 1.0);
    canvas.rect(40.0, 58.0 + jig, 122.0, 14.0, gold, 1.0);
    canvas.rect(66.0, 84.0 + jig, 34.0, 34.0, [0.6, 0.95, 1.0], 1.0);
    canvas.rect(108.0, 84.0 + jig, 30.0, 34.0, [0.6, 0.95, 1.0], 1.0);
    canvas.rect(62.0, 132.0 + jig, 78.0, 6.0, gold, 1.0);
    // Boiler, bands, domes and funnel.
    canvas.rect(150.0, 96.0 + jig, 166.0, 66.0, teal, 1.0);
    canvas.rect(150.0, 100.0 + jig, 166.0, 10.0, [0.45, 1.0, 0.8], 1.0);
    for x in [172.0, 222.0, 270.0] {
        canvas.rect(x, 96.0 + jig, 8.0, 66.0, gold, 1.0);
    }
    canvas.dot(197.0, 98.0 + jig, 17.0, gold, 1.0);
    canvas.dot(248.0, 98.0 + jig, 13.0, red, 1.0);
    canvas.polygon(&[(278.0, 98.0 + jig), (306.0, 98.0 + jig), (316.0, 56.0 + jig), (268.0, 56.0 + jig)], [0.4, 0.35, 0.75], 1.0);
    canvas.rect(262.0, 48.0 + jig, 60.0, 11.0, gold, 1.0);
    canvas.rect(312.0, 92.0 + jig, 22.0, 74.0, [0.4, 0.35, 0.75], 1.0);
    canvas.glow(336.0, 90.0, 26.0, [1.0, 0.95, 0.5], 0.8);
    canvas.dot(334.0, 90.0 + jig, 12.0, [1.0, 1.0, 0.7], 1.0);
    canvas.rect(44.0, 160.0 + jig, 294.0, 14.0, red, 1.0);
    // Cowcatcher.
    canvas.polygon(&[(322.0, 166.0), (342.0, 166.0), (374.0, 200.0), (318.0, 200.0)], gold, 1.0);
    for x in [330.0, 342.0, 354.0] {
        canvas.line((x - 3.0, 176.0), (x + 3.0, 200.0), 2.0, [0.5, 0.2, 0.0], 1.0);
    }
    // Wheels and the coupling rod.
    let turn = time * 3.0;
    let wheels = [(84.0, 174.0, 30.0), (156.0, 174.0, 30.0), (228.0, 174.0, 30.0), (291.0, 184.0, 20.0)];
    for (x, y, r) in wheels {
        canvas.dot(x, y, r, gold, 1.0);
        canvas.dot(x, y, r - 6.0, [0.12, 0.04, 0.12], 1.0);
        for i in 0..6 {
            let (s, c) = (turn * 30.0 / r + i as f32 * TAU / 6.0).sin_cos();
            canvas.line((x, y), (x + c * (r - 4.0), y + s * (r - 4.0)), 2.4, red, 1.0);
        }
        canvas.dot(x, y, 6.0, gold, 1.0);
    }
    let (dx, dy) = (turn.cos() * 14.0, turn.sin() * 14.0);
    canvas.line((84.0 + dx, 174.0 + dy), (228.0 + dx, 174.0 + dy), 4.5, [0.85, 0.9, 1.0], 1.0);
    for x in [84.0, 156.0, 228.0] {
        canvas.dot(x + dx, 174.0 + dy, 6.0, [1.0; 3], 1.0);
    }
    // Rail and sleepers rushing by.
    canvas.rect(0.0, 204.0, 384.0, 5.0, [0.75, 0.8, 0.95], 1.0);
    for i in 0..13 {
        let x = (i as f32 * 32.0 - time * 70.0).rem_euclid(416.0) - 24.0;
        canvas.rect(x, 209.0, 18.0, 7.0, [0.65, 0.4, 0.2], 1.0);
    }
}

pub(crate) fn pirate_skull_flag(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    stars(canvas, time, 30, 216.0);
    // The cloth ripples, more the further from the pole.
    let wave = |x: f32| (x * 0.028 - time * 3.0).sin() * 9.0 * ((x - 50.0) / 300.0).clamp(0.0, 1.0);
    for i in 0..304 {
        let x = 50.0 + i as f32;
        let fold = (x * 0.028 - time * 3.0).cos();
        let cloth = [0.2, 0.16, 0.3].map(|v| v * (1.0 + fold * 0.3));
        canvas.rect(x, 16.0 + wave(x), 1.0, 164.0, cloth, 1.0);
        canvas.rect(x, 16.0 + wave(x), 1.0, 6.0, [0.9, 0.1, 0.2], 1.0);
        canvas.rect(x, 174.0 + wave(x), 1.0, 6.0, [0.9, 0.1, 0.2], 1.0);
    }
    canvas.rect(40.0, 8.0, 10.0, 208.0, [0.75, 0.45, 0.2], 1.0);
    canvas.dot(45.0, 9.0, 9.0, [1.0, 0.82, 0.2], 1.0);
    let cx = 204.0;
    let y = 80.0 + wave(cx);
    let bone: Rgb = [1.0, 0.96, 0.82];
    // Crossed bones behind.
    for side in [-1.0f32, 1.0] {
        let (a, b) = ((cx - 88.0, y + 34.0 - side * 36.0 + 36.0 * 0.5), (cx + 88.0, y + 34.0 + side * 36.0 + 36.0 * 0.5));
        canvas.line(a, b, 8.0, bone, 1.0);
        for (p, out) in [(a, -1.0f32), (b, 1.0)] {
            let slope = side * 0.4;
            canvas.dot(p.0 + out * 4.0 - slope * 9.0, p.1 + 9.0, 10.0, bone, 1.0);
            canvas.dot(p.0 + out * 4.0 + slope * 9.0, p.1 - 9.0, 10.0, bone, 1.0);
        }
    }
    oval(canvas, cx, y - 4.0, 56.0, 49.0, 0.0, bone);
    canvas.rect(cx - 32.0, y + 22.0, 64.0, 37.0, bone, 1.0);
    canvas.dot(cx - 32.0, y + 30.0, 9.0, bone, 1.0);
    canvas.dot(cx + 32.0, y + 30.0, 9.0, bone, 1.0);
    let ember = 0.75 + 0.25 * (time * 4.0).sin();
    for side in [-1.0f32, 1.0] {
        oval(canvas, cx + side * 24.0, y + 2.0, 18.0, 17.0, side * -0.3, [0.02, 0.0, 0.05]);
        canvas.dot(cx + side * 22.0, y + 4.0, 6.0, [ember, 0.15, 0.1], 1.0);
    }
    canvas.polygon(&[(cx, y + 18.0), (cx + 10.0, y + 35.0), (cx - 10.0, y + 35.0)], [0.02, 0.0, 0.05], 1.0);
    canvas.rect(cx - 26.0, y + 43.0, 52.0, 4.0, [0.15, 0.08, 0.15], 1.0);
    for i in -2..=2 {
        canvas.rect(cx + i as f32 * 11.0 - 2.0, y + 41.0, 4.0, 18.0, [0.15, 0.08, 0.15], 1.0);
    }
}

pub(crate) fn coffee_cup(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    // Three ribbons of steam.
    for (n, x) in [132.0f32, 176.0, 220.0].into_iter().enumerate() {
        for i in 0..60 {
            let up = i as f32 / 59.0;
            let px = x + (up * 7.0 - time * 2.0 + n as f32 * 2.0).sin() * (4.0 + up * 14.0);
            let py = 80.0 - up * 74.0;
            canvas.dot(px, py, 4.0 + (up * PI).sin() * 5.0, mix([1.0, 0.95, 0.9], [0.45, 0.55, 0.9], up), 1.0 - up * 0.5);
        }
    }
    let cup: Rgb = [0.95, 0.15, 0.25];
    // Saucer.
    canvas.ellipse(180.0, 196.0, 142.0, 19.0, [0.2, 0.7, 1.0], 1.0);
    canvas.ellipse(180.0, 191.0, 112.0, 11.0, [0.75, 0.95, 1.0], 1.0);
    // Handle.
    stroke(canvas, bend((262.0, 108.0), (338.0, 90.0), (326.0, 172.0), (246.0, 166.0)), 100, (11.0, 11.0), (cup, cup));
    // Body and rim.
    let body = bend((88.0, 96.0), (92.0, 170.0), (122.0, 192.0), (150.0, 192.0));
    let mut shape: Vec<Point> = (0..=20).map(|i| body(i as f32 / 20.0)).collect();
    let back: Vec<Point> = shape.iter().rev().map(|p| (360.0 - p.0, p.1)).collect();
    shape.extend(back);
    canvas.polygon(&shape, cup, 1.0);
    canvas.ellipse(180.0, 96.0, 92.0, 18.0, [1.0, 0.85, 0.75], 1.0);
    canvas.ellipse(180.0, 97.0, 80.0, 12.0, [0.55, 0.27, 0.1], 1.0);
    oval(canvas, 180.0 + (time * 0.8).sin() * 8.0, 97.0, 34.0, 6.0, 0.0, [0.9, 0.65, 0.35]);
    canvas.line((106.0, 122.0), (122.0, 164.0), 5.0, [1.0, 0.55, 0.6], 1.0);
    // A heart on the front.
    let beat = 1.0 + (time * 2.5).sin() * 0.06;
    for side in [-1.0f32, 1.0] {
        canvas.dot(180.0 + side * 13.0 * beat, 138.0, 16.0 * beat, [1.0, 0.92, 0.85], 1.0);
    }
    canvas.polygon(&[(180.0 - 28.0 * beat, 144.0), (180.0, 140.0), (180.0 + 28.0 * beat, 144.0), (180.0, 138.0 + 34.0 * beat)], [1.0, 0.92, 0.85], 1.0);
}

pub(crate) fn earth(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    stars(canvas, time, 70, 216.0);
    let (cx, cy, r) = (192.0, 108.0, 100.0);
    canvas.glow(cx, cy, 128.0, [0.2, 0.55, 1.0], 0.6);
    // Land as blobs of (longitude, latitude, half width, half height) in degrees.
    const LAND: [[f32; 4]; 19] = [
        [-105.0, 50.0, 36.0, 20.0], [-150.0, 64.0, 18.0, 9.0], [-97.0, 30.0, 18.0, 14.0], [-86.0, 15.0, 9.0, 8.0],
        [-60.0, -8.0, 22.0, 18.0], [-65.0, -32.0, 11.0, 24.0], [-41.0, 74.0, 17.0, 11.0], [8.0, 15.0, 26.0, 20.0],
        [24.0, -8.0, 17.0, 27.0], [14.0, 49.0, 24.0, 12.0], [46.0, 24.0, 12.0, 12.0], [70.0, 55.0, 48.0, 19.0],
        [105.0, 46.0, 34.0, 22.0], [79.0, 22.0, 11.0, 15.0], [104.0, 14.0, 9.0, 11.0], [134.0, -25.0, 20.0, 13.0],
        [142.0, 62.0, 26.0, 12.0], [47.0, -19.0, 5.0, 9.0], [115.0, -2.0, 16.0, 5.0],
    ];
    let width = canvas.width as usize;
    let tilt = 0.3f32;
    let (s, c) = tilt.sin_cos();
    for (i, pixel) in canvas.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (dx, dy) = (((i % width) as f32 + 0.5 - cx) / r, ((i / width) as f32 + 0.5 - cy) / r);
        if dx * dx + dy * dy >= 1.0 {
            continue;
        }
        let z = (1.0 - dx * dx - dy * dy).sqrt();
        let (x, y) = (dx * c + dy * s, dy * c - dx * s);
        let lat = (-y).clamp(-1.0, 1.0).asin().to_degrees();
        let lon = (x.atan2(z) - time * 0.35).to_degrees() + 180.0;
        let ragged = cloud(lon * 0.09, lat * 0.09);
        let land = LAND.iter().any(|b| {
            let east = (lon - b[0] + 180.0).rem_euclid(360.0) - 180.0;
            (east / b[2]).powi(2) + ((lat - b[1]) / b[3]).powi(2) < 0.85 + ragged * 0.35
        });
        let colour = if lat.abs() > 76.0 + ragged * 6.0 || lat < -70.0 {
            [0.95, 0.98, 1.0]
        } else if land {
            mix([0.45, 1.0, 0.1], [1.0, 0.72, 0.1], (1.0 - (lat.abs() - 24.0).abs() / 16.0).clamp(0.0, 1.0))
        } else {
            [0.02, 0.16, 0.62]
        };
        let light = (0.45 + 0.65 * (-0.5 * dx - 0.4 * dy + 0.75 * z)).clamp(0.35, 1.1);
        for (byte, v) in pixel.iter_mut().zip(colour) {
            *byte = ((v * light).clamp(0.0, 1.0) * 255.0) as u8;
        }
    }
    // A satellite going round.
    let a = time * 0.6;
    let (x, y) = (cx + a.cos() * 165.0, cy + a.sin() * 46.0 - a.cos() * 25.0);
    if a.sin() > 0.0 || (x - cx).hypot(y - cy) > r {
        canvas.rect(x - 16.0, y - 4.0, 32.0, 8.0, [0.4, 0.8, 1.0], 1.0);
        canvas.dot(x, y, 7.0, [1.0, 0.85, 0.4], 1.0);
    }
}

pub(crate) fn fireworks(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    stars(canvas, time, 30, 150.0);
    // Skyline.
    for i in 0..16 {
        let x = i as f32 * 24.0;
        let top = 182.0 + hash(i, 3) * 22.0;
        canvas.rect(x, top, 22.0, 216.0 - top, [0.18, 0.2, 0.45], 1.0);
        for k in 0..2 {
            canvas.rect(x + 4.0 + k as f32 * 9.0, top + 6.0, 5.0, 6.0, [1.0, 0.85, 0.35], 1.0);
        }
    }
    // Bursts, each in its own time: a rocket up, then a ring of sparks.
    let spots = [(98.0, 72.0, 70.0), (282.0, 66.0, 64.0), (192.0, 92.0, 86.0), (58.0, 130.0, 46.0), (330.0, 134.0, 48.0)];
    for (n, (x, y, reach)) in spots.into_iter().enumerate() {
        let clock = time / 3.0 + n as f32 * 0.2 + 0.35;
        let (turn, age) = (clock.floor() as i32, clock.fract());
        let hue = hash(turn, n as i32 + 3) + n as f32 * 0.2;
        let colour = rainbow(hue);
        if age < 0.16 {
            let k = age / 0.16;
            let top = 200.0 - (200.0 - y) * (1.0 - (1.0 - k).powi(2));
            canvas.line((x, top), (x, top + 22.0), 2.4, [1.0, 0.85, 0.5], 1.0);
            canvas.dot(x, top, 4.0, [1.0; 3], 1.0);
            continue;
        }
        let k = (age - 0.16) / 0.84;
        let out = 1.0 - (1.0 - k).powi(3);
        let fade = (1.0 - (k - 0.6).max(0.0) / 0.4).clamp(0.0, 1.0);
        for (ring, count, size) in [(1.0, 22, 4.6), (0.62, 13, 4.0)] {
            for i in 0..count {
                let (s, c) = (i as f32 / count as f32 * TAU + ring * 2.0 + turn as f32).sin_cos();
                let at = |d: f32| (x + c * reach * ring * d, y + s * reach * ring * d + k * k * 22.0);
                let tint = if ring < 1.0 { mix(colour, [1.0; 3], 0.55) } else { colour };
                canvas.line(at(out * 0.6), at(out), size * 0.55, tint, fade);
                let p = at(out);
                canvas.dot(p.0, p.1, size * (1.0 - k * 0.4), tint, fade);
            }
        }
        canvas.glow(x, y, 30.0, [1.0, 0.95, 0.8], (1.0 - k * 4.0).max(0.0));
    }
}
