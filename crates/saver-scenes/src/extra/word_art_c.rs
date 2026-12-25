//! More subjects for the ASCII animations: bold shapes on black.

use crate::art::mix;
use crate::draw::{rainbow, Rgb};
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

type Point = (f32, f32);

/// A point `long` away from `from` in the direction `angle`.
fn toward(from: Point, angle: f32, long: f32) -> Point {
    (from.0 + angle.cos() * long, from.1 + angle.sin() * long)
}

/// A petal from `base`, pointed at its tip.
fn petal(canvas: &mut Canvas, base: Point, angle: f32, long: f32, wide: f32, colour: Rgb) {
    let side = |sign: f32, i: usize| {
        let t = i as f32 / 12.0;
        let out = (PI * t.powf(0.8)).sin() * wide * sign;
        let on = toward(base, angle, long * t);
        toward(on, angle + PI / 2.0, out)
    };
    let outline: Vec<Point> = (0..=12).map(|i| side(1.0, i)).chain((0..12).rev().map(|i| side(-1.0, i))).collect();
    canvas.polygon(&outline, colour, 1.0);
}

pub(crate) fn crane(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    let bob = (time * 1.6).sin() * 4.0;
    let flap = (time * 1.6 + 0.9).sin();
    let p = |x: f32, y: f32| (x, y + bob);
    let tip = |x: f32, y: f32| (x, y + bob + flap * 14.0);
    let mut fold = |corners: &[Point], colour: Rgb| {
        canvas.polygon(corners, colour, 1.0);
        for (i, &a) in corners.iter().enumerate() {
            canvas.line(a, corners[(i + 1) % corners.len()], 1.3, [0.0; 3], 1.0);
        }
    };
    // Far wing.
    fold(&[p(172.0, 126.0), tip(288.0, 24.0), p(226.0, 130.0)], [0.55, 0.15, 0.95]);
    fold(&[p(200.0, 130.0), tip(288.0, 24.0), p(234.0, 132.0)], [0.35, 0.2, 0.85]);
    // Tail.
    fold(&[p(212.0, 134.0), p(354.0, 62.0), p(246.0, 162.0)], [1.0, 0.45, 0.1]);
    fold(&[p(246.0, 162.0), p(354.0, 62.0), p(226.0, 170.0)], [0.9, 0.2, 0.15]);
    // Neck and head.
    fold(&[p(148.0, 142.0), p(62.0, 44.0), p(130.0, 166.0)], [1.0, 0.75, 0.15]);
    fold(&[p(148.0, 142.0), p(62.0, 44.0), p(166.0, 150.0)], [1.0, 0.5, 0.2]);
    fold(&[p(58.0, 38.0), p(84.0, 68.0), p(16.0, 76.0)], [1.0, 0.2, 0.3]);
    // Body.
    fold(&[p(130.0, 164.0), p(196.0, 122.0), p(190.0, 196.0)], [1.0, 0.25, 0.5]);
    fold(&[p(196.0, 122.0), p(250.0, 162.0), p(190.0, 196.0)], [0.85, 0.1, 0.45]);
    // Near wing.
    fold(&[p(142.0, 150.0), tip(184.0, 6.0), p(196.0, 160.0)], [0.15, 0.95, 1.0]);
    fold(&[p(196.0, 160.0), tip(184.0, 6.0), p(234.0, 146.0)], [0.15, 0.55, 1.0]);
    fold(&[p(142.0, 150.0), p(196.0, 160.0), p(234.0, 146.0), p(190.0, 186.0)], [1.0, 0.9, 0.95]);
}

pub(crate) fn dna(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    let strand = |x: f32, which: f32| {
        let a = x * 0.023 - time * 1.3 + which * PI;
        (108.0 + a.sin() * 74.0 + (x * 0.012 + time * 0.5).sin() * 6.0, a.cos())
    };
    // Base pairs, each in two colours.
    let pairs: [[Rgb; 2]; 2] = [[[1.0, 0.85, 0.1], [0.2, 1.0, 0.35]], [[1.0, 0.25, 0.25], [0.65, 0.35, 1.0]]];
    for i in 0..16 {
        let x = 12.0 + i as f32 * 24.0;
        let (a, b) = (strand(x, 0.0).0, strand(x, 1.0).0);
        let middle = (a + b) / 2.0;
        let colours = pairs[i % 2];
        canvas.line((x, a), (x, middle), 4.0, colours[0], 1.0);
        canvas.line((x, middle), (x, b), 4.0, colours[1], 1.0);
    }
    // The two backbones, far side first.
    for near in [false, true] {
        for step in 0..=250 {
            let x = 4.0 + step as f32 * 1.5;
            for (which, colour) in [(0.0, [0.1, 0.8, 1.0]), (1.0, [1.0, 0.2, 0.75])] {
                let (y, depth) = strand(x, which);
                if (depth >= 0.0) == near {
                    canvas.dot(x, y, 5.5 + depth * 1.5, colour.map(|c| c * (0.72 + 0.28 * depth)), 1.0);
                }
            }
        }
    }
}

pub(crate) fn dragon(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    // The spine, from the tail at 0 to the neck at 1.
    let spine = |t: f32| {
        let x = 16.0 + t * 254.0 + (t * TAU * 2.0).sin() * 22.0 * (1.0 - t);
        let y = 120.0 + (t * TAU * 1.75 - time * 1.6).sin() * 52.0 * (1.0 - t * 0.55) - t * t * 16.0;
        (x, y)
    };
    let thick = |t: f32| 3.0 + 15.0 * (t * 1.6).min(1.0);
    let heading = |t: f32| {
        let (a, b) = (spine(t - 0.01), spine(t + 0.01));
        (b.1 - a.1).atan2(b.0 - a.0)
    };
    // Tail tuft.
    let tail = spine(0.0);
    for i in -2..=2 {
        petal(canvas, tail, heading(0.0) + PI + i as f32 * 0.4, 34.0 - (i as f32).abs() * 6.0, 6.0, [1.0, 0.3, 0.05]);
    }
    // Spines along the back.
    for i in 1..22 {
        let t = i as f32 / 22.0;
        let up = heading(t) - PI / 2.0;
        let base = toward(spine(t), up, thick(t) * 0.6);
        petal(canvas, base, up - 0.5, 9.0 + thick(t) * 0.8, 5.0, [1.0, 0.35, 0.05]);
    }
    // Legs with claws.
    for (t, swing) in [(0.3, 0.0), (0.72, 2.0)] {
        let hip = spine(t);
        let down = heading(t) + PI / 2.0 + (time * 2.0 + swing).sin() * 0.3;
        let knee = toward(hip, down - 0.5, 26.0);
        let foot = toward(knee, down + 0.5, 18.0);
        canvas.line(hip, knee, 6.0, [0.05, 0.75, 0.35], 1.0);
        canvas.line(knee, foot, 4.0, [0.05, 0.75, 0.35], 1.0);
        for claw in -1..=1 {
            canvas.line(foot, toward(foot, down + claw as f32 * 0.8, 13.0), 2.2, [1.0, 0.85, 0.2], 1.0);
        }
    }
    // Body with golden belly and rows of scales.
    for step in 0..=240 {
        let t = step as f32 / 240.0;
        let (x, y) = spine(t);
        canvas.dot(x, y, thick(t), [0.05, 0.85, 0.42], 1.0);
    }
    for step in 0..=240 {
        let t = step as f32 / 240.0;
        let under = toward(spine(t), heading(t) + PI / 2.0, thick(t) * 0.55);
        let band = if step % 8 < 5 { [1.0, 0.85, 0.15] } else { [1.0, 0.55, 0.05] };
        canvas.dot(under.0, under.1, thick(t) * 0.42, band, 1.0);
    }
    for i in 3..34 {
        let t = i as f32 / 34.0;
        let on = toward(spine(t), heading(t) - PI / 2.0, thick(t) * 0.2);
        canvas.dot(on.0, on.1, thick(t) * 0.22, [0.1, 0.55, 0.85], 1.0);
    }
    // Head, facing right.
    let (nx, ny) = spine(1.0);
    const BIG: f32 = 1.3;
    let p = |x: f32, y: f32| (nx + x * BIG, ny + y * BIG);
    let gape = 4.0 + (time * 2.3).sin() * 3.0;
    // Mane and horns.
    for i in 0..6 {
        let a = PI * 0.65 + i as f32 * 0.27 + (time * 3.0 + i as f32).sin() * 0.08;
        petal(canvas, p(8.0, -2.0), a, 54.0, 9.0, mix([1.0, 0.15, 0.05], [1.0, 0.6, 0.0], (i % 2) as f32));
    }
    for (x, long) in [(12.0, 44.0), (26.0, 36.0)] {
        petal(canvas, p(x, -14.0), -2.2, long * 1.2, 7.0, [1.0, 0.95, 0.65]);
    }
    // Jaws.
    canvas.polygon(&[p(10.0, 6.0), p(62.0, 12.0 + gape), p(58.0, 22.0 + gape), p(8.0, 20.0)], [0.05, 0.7, 0.35], 1.0);
    canvas.polygon(&[p(18.0, 6.0), p(64.0, 6.0), p(62.0, 12.0 + gape)], [1.0, 0.1, 0.15], 1.0);
    canvas.ellipse(nx + 18.0 * BIG, ny - 2.0 * BIG, 24.0 * BIG, 18.0 * BIG, [0.1, 0.95, 0.45], 1.0);
    canvas.polygon(&[p(22.0, -16.0), p(52.0, -10.0), p(70.0, -12.0), p(78.0, -2.0), p(68.0, 6.0), p(22.0, 9.0)], [0.1, 0.95, 0.45], 1.0);
    canvas.dot(nx + 71.0 * BIG, ny - 9.0 * BIG, 6.0 * BIG, [0.1, 0.95, 0.45], 1.0);
    canvas.dot(nx + 72.0 * BIG, ny - 9.0 * BIG, 2.0 * BIG, [0.0; 3], 1.0);
    for x in [38.0, 50.0, 62.0] {
        canvas.polygon(&[p(x, 6.0), p(x + 6.0, 6.0), p(x + 3.0, 13.0)], [1.0; 3], 1.0);
    }
    canvas.dot(nx + 26.0 * BIG, ny - 8.0 * BIG, 8.0 * BIG, [1.0, 0.95, 0.2], 1.0);
    canvas.ellipse(nx + 28.0 * BIG, ny - 8.0 * BIG, 2.5 * BIG, 6.0 * BIG, [0.0; 3], 1.0);
    // Long whiskers.
    for (lift, phase) in [(-1.0, 0.0), (1.0, 1.7)] {
        let mut last = p(68.0, -4.0);
        for i in 1..=10 {
            let t = i as f32 / 10.0;
            let next = p(68.0 + t * 30.0 - t * t * 16.0, -4.0 + lift * t * 40.0 + (time * 2.5 + phase + t * 5.0).sin() * 6.0 * t);
            canvas.line(last, next, 2.0, [1.0, 0.85, 0.3], 1.0);
            last = next;
        }
    }
}

pub(crate) fn eiffel(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    // Stars and a crescent moon.
    for i in 0..60 {
        let twinkle = 0.55 + 0.45 * (time * (1.0 + hash(i, 4)) + i as f32).sin();
        canvas.dot(hash(i, 1) * 384.0, hash(i, 2) * 150.0, 2.0, [0.6, 0.75, 1.0].map(|c| c * twinkle), 1.0);
    }
    canvas.dot(62.0, 50.0, 26.0, [0.95, 0.95, 0.8], 1.0);
    canvas.dot(74.0, 43.0, 24.0, [0.0; 3], 1.0);
    // Searchlights from the top.
    let sweep = (time * 0.6).sin() * 0.35;
    for angle in [sweep, PI + sweep] {
        canvas.polygon(&[(192.0, 34.0), toward((192.0, 34.0), angle - 0.07, 190.0), toward((192.0, 34.0), angle + 0.07, 190.0)], [0.35, 0.45, 0.9], 0.55);
    }
    // Half the width of the tower at a height from the ground (0) to the top (1).
    let half = |up: f32| 5.0 + 93.0 * (1.0 - up).powf(2.6);
    let at = |up: f32, side: f32| (192.0 + side * half(up), 208.0 - up * 180.0);
    let gold = [1.0, 0.68, 0.12];
    // Lattice.
    let levels = [0.0, 0.12, 0.25, 0.37, 0.48, 0.58, 0.67, 0.75, 0.83, 0.9];
    for pair in levels.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if a >= 0.25 {
            canvas.line(at(a, -1.0), at(b, 1.0), 1.6, [0.95, 0.45, 0.05], 1.0);
            canvas.line(at(a, 1.0), at(b, -1.0), 1.6, [0.95, 0.45, 0.05], 1.0);
        }
    }
    // Legs, thick at the foot.
    for side in [-1.0, 1.0] {
        for step in 0..150 {
            let up = step as f32 / 150.0 * 0.9;
            let (x, y) = at(up, side);
            let thick = 10.0 * (1.0 - up).powi(2) + 2.8;
            canvas.dot(x - side * thick * 0.5, y, thick, gold, 1.0);
        }
    }
    // The arch between the legs.
    for step in 0..=60 {
        let a = PI + step as f32 / 60.0 * PI;
        canvas.dot(192.0 + a.cos() * 45.0, 208.0 + a.sin() * 37.0, 4.0, [1.0, 0.55, 0.08], 1.0);
    }
    // Platforms, the cap and the mast.
    for (up, tall) in [(0.26, 9.0), (0.48, 7.0), (0.9, 6.0)] {
        let (x, y) = at(up, -1.0);
        canvas.rect(x - 8.0, y - tall / 2.0, half(up) * 2.0 + 16.0, tall, [1.0, 0.88, 0.4], 1.0);
    }
    canvas.line((192.0, 46.0), (192.0, 14.0), 3.0, gold, 1.0);
    canvas.dot(192.0, 33.0, 8.0, [1.0, 0.95, 0.7], 1.0);
    canvas.dot(192.0, 13.0, 5.0, [1.0, 0.2, 0.2].map(|c| c * (0.7 + 0.3 * (time * 4.0).sin())), 1.0);
    // Sparkles on the iron.
    let beat = (time * 5.0) as i32;
    for i in 0..22 {
        let up = hash(i, beat) * 0.88;
        let (x, y) = at(up, hash(i + 40, beat) * 2.0 - 1.0);
        canvas.dot(x, y, 2.6, [1.0, 1.0, 0.95], 1.0);
    }
    canvas.rect(40.0, 208.0, 304.0, 6.0, [0.15, 0.35, 0.9], 1.0);
}

pub(crate) fn ferris_wheel(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    let hub = (192.0, 100.0);
    let turn = time * 0.35;
    for side in [-1.0, 1.0] {
        canvas.line(hub, (192.0 + side * 66.0, 210.0), 6.0, [0.45, 0.55, 0.85], 1.0);
    }
    canvas.line((161.0, 162.0), (223.0, 162.0), 3.0, [0.45, 0.55, 0.85], 1.0);
    canvas.rect(66.0, 207.0, 252.0, 8.0, [0.2, 0.85, 0.45], 1.0);
    for i in 0..12 {
        let a = turn + i as f32 / 12.0 * TAU;
        canvas.line(hub, toward(hub, a, 82.0), 2.0, rainbow(i as f32 / 12.0), 1.0);
    }
    for i in 0..360 {
        let a = i as f32 / 360.0 * TAU;
        let (x, y) = toward(hub, a, 82.0);
        canvas.dot(x, y, 4.0, [1.0, 0.25, 0.65], 1.0);
        let (x, y) = toward(hub, a, 56.0);
        canvas.dot(x, y, 2.2, [0.2, 0.85, 1.0], 1.0);
    }
    for i in 0..36 {
        let (x, y) = toward(hub, turn + i as f32 / 36.0 * TAU, 82.0);
        let on = (i + (time * 4.0) as i32) % 3 == 0;
        canvas.dot(x, y, 3.0, if on { [1.0, 1.0, 0.9] } else { [1.0, 0.75, 0.1] }, 1.0);
    }
    // Cabins hang level from the rim.
    for i in 0..10 {
        let (x, y) = toward(hub, turn + i as f32 / 10.0 * TAU, 87.0);
        let colour = rainbow(i as f32 / 10.0);
        canvas.ellipse(x, y + 8.0, 15.0, 7.0, colour, 1.0);
        canvas.rect(x - 14.0, y + 9.0, 28.0, 11.0, colour, 1.0);
        canvas.rect(x - 9.0, y + 8.0, 18.0, 6.0, [1.0, 0.98, 0.75], 1.0);
        canvas.dot(x, y, 3.0, [1.0; 3], 1.0);
    }
    canvas.dot(hub.0, hub.1, 14.0, [1.0, 0.85, 0.2], 1.0);
    canvas.dot(hub.0, hub.1, 6.0, [1.0, 0.3, 0.3], 1.0);
}

pub(crate) fn hourglass(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    // Sixteen seconds of running sand, then four turning over.
    let cycle = (time + 2.0).rem_euclid(20.0);
    let gone = (cycle / 16.0).min(1.0);
    let flip = ((cycle - 16.0) / 4.0).clamp(0.0, 1.0);
    let angle = flip * flip * (3.0 - 2.0 * flip) * PI;
    let (sin, cos) = angle.sin_cos();
    // Points are measured from the neck.
    let turned = |x: f32, y: f32| (192.0 + x * cos - y * sin, 108.0 + x * sin + y * cos);
    // Half the width of the glass, `y` from the neck.
    let half = |y: f32| 7.0 + 57.0 * ((y.abs() / 82.0).min(1.0) * PI / 2.0).sin().powf(1.3);
    let band = |canvas: &mut Canvas, from: f32, to: f32, inset: f32, colour: Rgb| {
        if to <= from {
            return;
        }
        let ys: Vec<f32> = (0..=20).map(|i| from + (to - from) * i as f32 / 20.0).collect();
        let outline: Vec<Point> = ys
            .iter()
            .map(|&y| turned(half(y) - inset, y))
            .chain(ys.iter().rev().map(|&y| turned(inset - half(y), y)))
            .collect();
        canvas.polygon(&outline, colour, 1.0);
    };
    let sand = [1.0, 0.72, 0.1];
    // Sand above the neck and in the heap below.
    let top = -68.0 * (1.0 - gone).sqrt();
    band(canvas, top, 0.0, 5.0, sand);
    let floor = 82.0 - 68.0 * (1.0 - (1.0 - gone).sqrt());
    band(canvas, floor, 82.0, 5.0, sand);
    if gone > 0.0 && gone < 1.0 {
        canvas.polygon(&[turned(-26.0, floor + 1.0), turned(0.0, floor - 13.0), turned(26.0, floor + 1.0)], sand, 1.0);
        canvas.line(turned(0.0, 0.0), turned(0.0, floor - 8.0), 2.6, [1.0, 0.85, 0.3], 1.0);
        for i in 0..14 {
            let fall = (time * 1.7 + hash(i, 7)).fract();
            let (x, y) = turned((hash(i, 8) - 0.5) * 14.0, fall * (floor - 8.0).max(0.0));
            canvas.dot(x, y, 1.8, [1.0, 0.95, 0.6], 1.0);
        }
    }
    // Glass.
    for side in [-1.0, 1.0] {
        for i in 0..=130 {
            let y = -82.0 + i as f32 / 130.0 * 164.0;
            let (x, py) = turned(side * half(y), y);
            canvas.dot(x, py, 3.4, [0.3, 0.85, 1.0], 1.0);
        }
        canvas.line(turned(side * 48.0, -58.0), turned(side * 30.0, -30.0), 2.0, [0.9, 1.0, 1.0], 1.0);
        // Posts.
        canvas.line(turned(side * 84.0, -88.0), turned(side * 84.0, 88.0), 6.0, [0.85, 0.35, 0.1], 1.0);
        for y in [-60.0, 0.0, 60.0] {
            let (x, py) = turned(side * 84.0, y);
            canvas.dot(x, py, 10.0, [1.0, 0.55, 0.15], 1.0);
        }
    }
    // Caps.
    for side in [-1.0, 1.0] {
        let plate = |a: f32, b: f32, wide: f32| [turned(-wide, side * a), turned(wide, side * a), turned(wide, side * b), turned(-wide, side * b)];
        canvas.polygon(&plate(83.0, 93.0, 100.0), [1.0, 0.4, 0.12], 1.0);
        canvas.polygon(&plate(93.0, 101.0, 90.0), [0.75, 0.18, 0.25], 1.0);
    }
}

pub(crate) fn infinity(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    let tilt = (time * 0.7).sin() * 0.06;
    let at = |t: f32| {
        let (s, c) = t.sin_cos();
        let d = 1.0 + s * s;
        let (x, y) = (170.0 * c / d, 215.0 * s * c / d);
        (192.0 + x * tilt.cos() - y * tilt.sin(), 108.0 + x * tilt.sin() + y * tilt.cos())
    };
    // A round tube: wide dark edge to bright middle, coloured along its length.
    for i in 0..700 {
        let t = i as f32 / 700.0 * TAU;
        let (x, y) = at(t);
        let colour = rainbow(i as f32 / 700.0 - time * 0.12);
        let pulse = ((t * 3.0 - time * 3.0).sin().max(0.0)).powi(6);
        // A black rim where one strand passes over the other.
        if i > 510 && i < 540 {
            canvas.dot(x, y, 18.0, [0.0; 3], 1.0);
        }
        canvas.dot(x, y, 14.0, colour.map(|c| c * 0.75), 1.0);
        canvas.dot(x - 2.0, y - 3.0, 8.0, mix(colour, [1.0; 3], 0.15 + pulse * 0.6), 1.0);
    }
    // Sparks running round.
    for k in 0..3 {
        for j in 0..14 {
            let (x, y) = at(time * 1.2 + k as f32 * TAU / 3.0 - j as f32 * 0.035);
            canvas.dot(x, y, 7.0 - j as f32 * 0.4, [1.0; 3], 1.0 - j as f32 / 16.0);
        }
    }
}

/// A fish seen from above, swimming round the pond.
fn fish(canvas: &mut Canvas, time: f32, lead: f32, body: Rgb, patch: Rgb, seed: i32) {
    // `s` runs from the nose at 0 to the tail at 1.
    let spine = |s: f32| {
        let a = lead - s * 1.75;
        let wave = (time * 4.0 - s * 4.5 + seed as f32).sin() * s * s * 13.0;
        (192.0 + a.cos() * (112.0 + wave), 108.0 + a.sin() * (68.0 + wave))
    };
    let heading = |s: f32| {
        let (a, b) = (spine(s + 0.02), spine(s - 0.02));
        (b.1 - a.1).atan2(b.0 - a.0)
    };
    let thick = |s: f32| if s < 0.3 { 12.0 + 12.0 * (s / 0.3 * PI / 2.0).sin() } else { 24.0 - 19.0 * (s - 0.3) / 0.7 };
    let fin = mix(body, patch, 0.5);
    for side in [-1.0, 1.0] {
        let flutter = (time * 3.0 + side).sin() * 0.2;
        petal(canvas, spine(0.28), heading(0.28) + side * (2.1 + flutter), 46.0, 12.0, fin);
        petal(canvas, spine(0.97), heading(0.97) + PI + side * (0.45 + flutter * 0.5), 46.0, 11.0, fin);
    }
    for i in 0..=90 {
        let s = i as f32 / 90.0;
        let (x, y) = spine(s);
        canvas.dot(x, y, thick(s), body, 1.0);
    }
    for (k, s) in [0.1, 0.38, 0.66].into_iter().enumerate() {
        let side = hash(seed, k as i32) - 0.5;
        let (x, y) = toward(spine(s), heading(s) + PI / 2.0, side * thick(s) * 0.7);
        canvas.dot(x, y, thick(s) * 0.7, patch, 1.0);
        let (x, y) = toward(spine(s + 0.07), heading(s) - PI / 2.0, side * thick(s) * 0.6);
        canvas.dot(x, y, thick(s) * 0.45, patch, 1.0);
    }
    for side in [-1.0, 1.0] {
        let (x, y) = toward(spine(0.07), heading(0.07) + side * PI / 2.0, 9.0);
        canvas.dot(x, y, 4.5, [1.0; 3], 1.0);
        canvas.dot(x, y, 2.5, [0.0; 3], 1.0);
        canvas.line(spine(0.0), toward(spine(0.0), heading(0.0) + side * 0.6, 24.0), 1.8, fin, 1.0);
    }
}

pub(crate) fn koi(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    // Ripples spreading on the water.
    for (i, (x, y)) in [(192.0, 108.0), (40.0, 180.0), (350.0, 40.0)].into_iter().enumerate() {
        for ring in 0..3 {
            let age = (time * 0.22 + ring as f32 / 3.0 + i as f32 * 0.17).fract();
            for k in 0..160 {
                let (px, py) = toward((0.0, 0.0), k as f32 / 160.0 * TAU, 8.0 + age * 48.0);
                canvas.dot(x + px, y + py * 0.7, 1.6, [0.1, 0.5, 0.95], 1.0 - age);
            }
        }
    }
    // Lily pads in the corners, one with a flower.
    for (x, y, r, a) in [(38.0, 34.0, 32.0, 0.6), (352.0, 186.0, 36.0, 3.8), (348.0, 30.0, 20.0, 2.0)] {
        let notch = a + (time * 0.4).sin() * 0.2;
        canvas.dot(x, y, r, [0.05, 0.65, 0.25], 1.0);
        canvas.polygon(&[(x, y), toward((x, y), notch - 0.25, r + 3.0), toward((x, y), notch + 0.25, r + 3.0)], [0.0; 3], 1.0);
        for k in 1..7 {
            canvas.line((x, y), toward((x, y), notch + k as f32 * TAU / 7.0, r * 0.8), 1.2, [0.4, 0.95, 0.35], 1.0);
        }
    }
    for k in 0..8 {
        petal(canvas, (38.0, 34.0), k as f32 * TAU / 8.0, 20.0, 6.0, [1.0, 0.45, 0.75]);
    }
    canvas.dot(38.0, 34.0, 6.0, [1.0, 0.9, 0.2], 1.0);
    let lead = time * 0.45 + 0.4;
    fish(canvas, time, lead, [1.0, 0.45, 0.05], [1.0, 0.97, 0.9], 1);
    fish(canvas, time, lead + PI, [0.95, 0.95, 1.0], [1.0, 0.12, 0.08], 5);
}

/// A paper lantern, `size` from its middle to its top.
fn lantern(canvas: &mut Canvas, x: f32, y: f32, size: f32, lean: f32, flicker: f32, paper: Rgb) {
    // From the top (-1) to the mouth (1): wide shoulders, narrow below.
    let half = |v: f32| size * if v < -0.55 { 0.82 * ((v + 1.0) / 0.45).sqrt().max(0.25) } else { 0.82 - 0.3 * (v + 0.55) / 1.55 };
    let rows = (size * 2.0) as i32;
    for row in 0..=rows {
        let v = row as f32 / rows as f32 * 2.0 - 1.0;
        let w = half(v);
        let middle = x + v * lean * size;
        let py = y + v * size;
        for k in -(w as i32)..=w as i32 {
            let u = k as f32 / w;
            let heat = (1.0 - (u * u + (v - 0.55) * (v - 0.55) * 0.45).sqrt()).max(0.0) * flicker;
            let rib = if (u.asin() * 5.0 / PI + 0.5).rem_euclid(1.0) < 0.14 { 0.62 } else { 1.0 };
            let colour = mix(paper, [1.0, 0.98, 0.6], heat * 1.5).map(|c| c * rib * (1.0 - u.abs() * 0.22));
            canvas.blend((middle + k as f32) as i32, py as i32, colour, 1.0);
        }
    }
    let mouth = (x + lean * size, y + size);
    canvas.rect(mouth.0 - half(1.0) - 1.0, mouth.1 - 1.0, half(1.0) * 2.0 + 2.0, (size * 0.12).max(3.0), [0.75, 0.12, 0.1], 1.0);
    canvas.ellipse(mouth.0, mouth.1 + size * 0.14, size * 0.16, size * 0.2 * flicker, [1.0, 0.95, 0.35], 1.0);
}

pub(crate) fn lanterns(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    // Far ones rising.
    for i in 0..14 {
        let x = 14.0 + i as f32 * 27.0 + (time * 0.5 + i as f32).sin() * 6.0;
        let y = (hash(i, 2) * 250.0 - time * (6.0 + hash(i, 3) * 6.0)).rem_euclid(250.0) - 15.0;
        lantern(canvas, x, y, 8.0 + hash(i, 4) * 4.0, 0.0, 0.9, [1.0, 0.35, 0.08]);
    }
    let near: [(f32, f32, f32, Rgb); 5] = [
        (44.0, 134.0, 34.0, [1.0, 0.2, 0.15]),
        (112.0, 62.0, 42.0, [1.0, 0.45, 0.05]),
        (200.0, 124.0, 58.0, [1.0, 0.3, 0.05]),
        (286.0, 58.0, 39.0, [1.0, 0.15, 0.35]),
        (346.0, 142.0, 34.0, [1.0, 0.55, 0.05]),
    ];
    for (i, (x, y, size, paper)) in near.into_iter().enumerate() {
        let k = i as f32;
        let bob = (time * 0.8 + k * 1.9).sin() * 9.0;
        let lean = (time * 0.6 + k * 2.3).sin() * 0.1;
        let flicker = 0.9 + 0.1 * (time * 7.0 + k * 3.0).sin();
        // A thin black rim keeps it apart from those behind.
        canvas.ellipse(x, y + bob, size * 0.95, size * 1.08, [0.0; 3], 1.0);
        lantern(canvas, x, y + bob, size, lean, flicker, paper);
    }
}

pub(crate) fn lotus(time: f32, canvas: &mut Canvas) {
    canvas.clear([0.0; 3]);
    // Water lines and lily pads.
    for row in 0..5 {
        let y = 170.0 + row as f32 * 10.0;
        for i in 0..7 {
            let x = i as f32 * 64.0 + hash(row, i) * 30.0 + (time * 0.7 + row as f32 * 1.4).sin() * 14.0;
            canvas.line((x, y), (x + 24.0 + hash(i, row) * 14.0, y), 2.0, [0.08, 0.45, 0.95], 1.0);
        }
    }
    for (x, y, w) in [(70.0, 178.0, 62.0), (322.0, 184.0, 54.0), (192.0, 176.0, 96.0)] {
        canvas.ellipse(x, y, w, w * 0.22, [0.04, 0.6, 0.28], 1.0);
        canvas.ellipse(x, y - 2.0, w * 0.75, w * 0.13, [0.1, 0.82, 0.35], 1.0);
        canvas.polygon(&[(x, y), (x + w, y + 3.0), (x + w * 0.8, y + w * 0.18)], [0.0; 3], 1.0);
    }
    let open = 1.0 + (time * 0.8).sin() * 0.06;
    let base = (192.0, 162.0);
    // Rows of petals from the back to the front: angles from upright.
    let rows: [(&[f32], f32, f32, Rgb, Rgb); 4] = [
        (&[-1.0, 1.0, -0.6, 0.6, -0.2, 0.2], 146.0, 23.0, [0.65, 0.08, 0.75], [0.9, 0.35, 1.0]),
        (&[-1.3, 1.3, -0.8, 0.8, -0.38, 0.38, 0.0], 128.0, 23.0, [0.95, 0.08, 0.5], [1.0, 0.45, 0.75]),
        (&[-1.52, 1.52, -1.0, 1.0, -0.45, 0.45], 100.0, 23.0, [1.0, 0.3, 0.55], [1.0, 0.75, 0.85]),
        (&[-1.3, 1.3, -0.72, 0.72], 62.0, 18.0, [1.0, 0.5, 0.65], [1.0, 0.92, 0.92]),
    ];
    for (row, (angles, long, wide, edge, heart)) in rows.into_iter().enumerate() {
        if row == 3 {
            // The seed head sits among the inner petals.
            canvas.ellipse(192.0, 124.0, 26.0, 16.0, [1.0, 0.75, 0.05], 1.0);
            for i in 0..11 {
                let x = 170.0 + i as f32 * 4.4;
                let top = 100.0 + (i as f32 - 5.0).abs() * 3.0 + (time * 2.0 + i as f32).sin() * 2.0;
                canvas.line((x, 126.0), (x, top), 1.5, [1.0, 0.85, 0.1], 1.0);
                canvas.dot(x, top, 3.0, [1.0, 1.0, 0.45], 1.0);
            }
        }
        for &from_up in angles {
            let angle = -PI / 2.0 + from_up * open;
            petal(canvas, base, angle, long + 4.0, wide + 3.0, [0.0; 3]);
            petal(canvas, base, angle, long, wide, edge);
            petal(canvas, base, angle, long * 0.78, wide * 0.58, mix(edge, heart, 0.6));
            petal(canvas, base, angle, long * 0.5, wide * 0.25, heart);
        }
    }
    // Drops of light above.
    for i in 0..18 {
        let x = hash(i, 11) * 384.0;
        let y = (hash(i, 12) * 150.0 - time * 5.0).rem_euclid(150.0);
        let twinkle = 0.6 + 0.4 * (time * 2.0 + i as f32).sin();
        canvas.dot(x, y, 2.4, [1.0, 0.8, 0.95].map(|c| c * twinkle), 1.0);
    }
}
