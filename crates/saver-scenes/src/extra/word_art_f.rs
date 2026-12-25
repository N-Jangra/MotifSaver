//! More subjects for the ASCII animations: places, instruments and weather.

use crate::art::mix;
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

fn stars(canvas: &mut Canvas, time: f32, count: i32, low: f32) {
    for i in 0..count {
        let glint = 0.6 + 0.4 * (time * 2.0 + i as f32 * 2.3).sin();
        canvas.dot(hash(i, 1) * 384.0, hash(i, 2) * low, if i % 9 == 0 { 2.6 } else { 1.6 }, [0.7, 0.85, 1.0], glint);
    }
}

fn puff(canvas: &mut Canvas, x: f32, y: f32, k: f32, colour: Rgb) {
    for (dx, dy, r) in [(-22.0, 3.0, 11.0), (-6.0, -4.0, 17.0), (13.0, 0.0, 14.0), (28.0, 5.0, 9.0)] {
        canvas.dot(x + dx * k, y + dy * k, r * k, colour, 1.0);
    }
    canvas.rect(x - 22.0 * k, y + 3.0 * k, 50.0 * k, 11.0 * k, colour, 1.0);
}

pub(crate) fn lighthouse(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    stars(canvas, time, 55, 120.0);
    let lamp = (192.0, 48.0);
    // The beam sweeps round: long when side on, short when it points at us.
    let turn = time * 0.9;
    for way in [0.0, PI] {
        let a = turn + way;
        let (reach, dip) = (a.cos() * 230.0, a.sin() * 20.0);
        for (k, alpha) in [(1.0, 0.3), (0.7, 0.3), (0.4, 0.3)] {
            let x = lamp.0 + reach * k;
            let y = lamp.1 + dip * k;
            let half = 27.0 * k;
            canvas.polygon(&[lamp, (x, y - half), (x, y + half)], [1.0, 0.92, 0.4], alpha);
        }
    }
    // Rock.
    canvas.polygon(&[(104.0, 196.0), (132.0, 172.0), (160.0, 178.0), (178.0, 166.0), (226.0, 170.0), (256.0, 180.0), (288.0, 200.0), (104.0, 204.0)], [0.45, 0.3, 0.4], 1.0);
    canvas.polygon(&[(140.0, 180.0), (178.0, 170.0), (196.0, 196.0), (150.0, 198.0)], [0.65, 0.45, 0.45], 1.0);
    // Tower in red and white bands, lit from the left.
    let half = |y: f32| 22.0 + (y - 66.0) / 108.0 * 20.0;
    for i in 0..6 {
        let (a, b) = (66.0 + i as f32 * 18.0, 84.0 + i as f32 * 18.0);
        let (light, shade) = if i % 2 == 0 { ([1.0, 0.16, 0.16], [0.6, 0.04, 0.12]) } else { ([1.0, 0.97, 0.92], [0.55, 0.65, 0.9]) };
        canvas.polygon(&[(192.0 - half(a), a), (192.0 + half(a), a), (192.0 + half(b), b), (192.0 - half(b), b)], light, 1.0);
        canvas.polygon(&[(192.0 + half(a) * 0.35, a), (192.0 + half(a), a), (192.0 + half(b), b), (192.0 + half(b) * 0.35, b)], shade, 1.0);
    }
    for y in [96.0, 132.0] {
        canvas.rect(185.0, y - 6.0, 11.0, 15.0, [1.0, 0.8, 0.15], 1.0);
    }
    canvas.rect(184.0, 156.0, 16.0, 18.0, [0.2, 0.55, 0.9], 1.0);
    canvas.dot(192.0, 156.0, 8.0, [0.2, 0.55, 0.9], 1.0);
    // Gallery, lantern room and roof.
    canvas.rect(162.0, 60.0, 60.0, 7.0, [0.3, 0.9, 0.9], 1.0);
    canvas.rect(172.0, 34.0, 40.0, 27.0, [1.0, 0.85, 0.2], 1.0);
    canvas.glow(lamp.0, lamp.1, 34.0, [1.0, 1.0, 0.85], 1.0);
    canvas.dot(lamp.0, lamp.1, 9.0, [1.0, 1.0, 0.9], 1.0);
    for x in [170.0, 181.0, 199.0, 210.0] {
        canvas.rect(x, 34.0, 4.0, 27.0, [0.2, 0.5, 0.6], 1.0);
    }
    canvas.polygon(&[(164.0, 36.0), (192.0, 13.0), (220.0, 36.0)], [1.0, 0.2, 0.15], 1.0);
    canvas.dot(192.0, 13.0, 5.0, [1.0, 0.75, 0.2], 1.0);
    // The sea.
    for row in 0..4 {
        let base = 188.0 + row as f32 * 8.0;
        let colour = mix([0.05, 0.3, 0.8], [0.1, 0.8, 0.85], row as f32 / 3.0);
        for x in 0..385 {
            let y = base + (x as f32 * 0.07 + time * (1.4 + row as f32 * 0.3) * if row % 2 == 0 { 1.0 } else { -1.0 }).sin() * 3.5;
            canvas.rect(x as f32, y, 1.0, 216.0 - y, colour, 1.0);
            canvas.rect(x as f32, y, 1.0, 2.5, [0.75, 0.95, 1.0], 1.0);
        }
    }
}

pub(crate) fn castle(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    stars(canvas, time, 50, 110.0);
    canvas.glow(52.0, 42.0, 40.0, [1.0, 0.9, 0.5], 0.6);
    canvas.dot(52.0, 42.0, 21.0, [1.0, 0.93, 0.6], 1.0);
    canvas.ellipse(192.0, 232.0, 230.0, 46.0, [0.1, 0.6, 0.25], 1.0);
    let stone: Rgb = [0.62, 0.55, 0.9];
    let shade: Rgb = [0.35, 0.28, 0.65];
    let block = |canvas: &mut Canvas, x: f32, y: f32, wide: f32, bottom: f32| {
        canvas.rect(x, y, wide, bottom - y, stone, 1.0);
        canvas.rect(x + wide * 0.7, y, wide * 0.3, bottom - y, shade, 1.0);
        // Battlements.
        let teeth = (wide / 18.0) as i32;
        let step = wide / (teeth as f32 - 0.45).max(1.0);
        for i in 0..teeth {
            canvas.rect(x + i as f32 * step, y - 10.0, step * 0.55, 11.0, stone, 1.0);
        }
        // Courses of stone.
        let mut row = y + 12.0;
        while row < bottom {
            canvas.rect(x, row, wide, 2.0, shade, 0.7);
            row += 14.0;
        }
    };
    // Curtain wall, keep and towers.
    block(canvas, 88.0, 130.0, 208.0, 192.0);
    block(canvas, 150.0, 90.0, 84.0, 150.0);
    for (x, top) in [(70.0, 92.0), (268.0, 92.0)] {
        block(canvas, x, top, 46.0, 196.0);
    }
    for (x, y, wide, tall, pole) in [(93.0, 84.0, 34.0, 46.0, 0), (291.0, 84.0, 34.0, 46.0, 1), (192.0, 80.0, 38.0, 52.0, 2)] {
        canvas.polygon(&[(x - wide, y), (x, y - tall), (x + wide, y)], [1.0, 0.25, 0.3], 1.0);
        canvas.polygon(&[(x, y - tall), (x + wide, y), (x + wide * 0.3, y)], [0.7, 0.05, 0.3], 1.0);
        let top = y - tall;
        canvas.rect(x - 2.0, top - 22.0, 4.0, 24.0, [1.0, 0.85, 0.3], 1.0);
        let colour = [[0.1, 0.9, 1.0], [0.3, 1.0, 0.4], [1.0, 0.75, 0.1]][pole];
        for i in 0..26 {
            let wave = (time * 4.0 - i as f32 * 0.3 + pole as f32).sin() * i as f32 * 0.14;
            canvas.rect(x + 2.0 + i as f32, top - 22.0 + wave + i as f32 * 0.2, 1.5, 14.0 - i as f32 * 0.35, colour, 1.0);
        }
    }
    // Arched windows, flickering.
    for (i, (x, y)) in [(93.0, 116.0), (93.0, 156.0), (291.0, 116.0), (291.0, 156.0), (172.0, 112.0), (212.0, 112.0)].into_iter().enumerate() {
        let f = 0.85 + 0.15 * (time * 5.0 + i as f32 * 2.0).sin() * (time * 1.7 + i as f32).sin();
        let glass = [f, 0.75 * f, 0.1];
        canvas.dot(x, y, 7.0, glass, 1.0);
        canvas.rect(x - 7.0, y, 15.0, 14.0, glass, 1.0);
    }
    // Gate with portcullis and a drawbridge road.
    canvas.dot(192.0, 160.0, 27.0, [1.0, 0.6, 0.15], 1.0);
    canvas.rect(165.0, 160.0, 55.0, 32.0, [1.0, 0.6, 0.15], 1.0);
    canvas.dot(192.0, 161.0, 21.0, [0.12, 0.05, 0.02], 1.0);
    canvas.rect(171.0, 161.0, 43.0, 31.0, [0.12, 0.05, 0.02], 1.0);
    for i in 0..3 {
        canvas.rect(178.0 + i as f32 * 12.0, 142.0, 4.0, 50.0, [0.8, 0.55, 0.2], 1.0);
    }
    canvas.rect(171.0, 166.0, 43.0, 4.0, [0.8, 0.55, 0.2], 1.0);
    canvas.polygon(&[(168.0, 192.0), (216.0, 192.0), (246.0, 216.0), (138.0, 216.0)], [0.85, 0.6, 0.3], 1.0);
}

pub(crate) fn mountain_sunrise(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    let sun = (192.0, 98.0 + (time * 0.25).cos() * 12.0);
    // Sky in bands, warmer towards the horizon.
    for y in 0..160 {
        let t = y as f32 / 159.0;
        let colour = if t < 0.5 { mix([0.12, 0.1, 0.45], [0.75, 0.15, 0.55], t * 2.0) } else { mix([0.75, 0.15, 0.55], [1.0, 0.55, 0.1], t * 2.0 - 1.0) };
        canvas.rect(0.0, y as f32, 384.0, 1.0, colour, 1.0);
    }
    for i in 0..18 {
        let a = i as f32 / 18.0 * TAU + time * 0.12;
        let tip = |d: f32| (sun.0 + (a + d).cos() * 260.0, sun.1 + (a + d).sin() * 260.0);
        canvas.polygon(&[sun, tip(-0.07), tip(0.07)], [1.0, 0.85, 0.3], 0.35);
    }
    canvas.glow(sun.0, sun.1, 80.0, [1.0, 0.9, 0.4], 0.9);
    canvas.dot(sun.0, sun.1, 36.0, [1.0, 0.8, 0.15], 1.0);
    canvas.dot(sun.0, sun.1, 27.0, [1.0, 0.97, 0.6], 1.0);
    for i in 0..3 {
        let x = (i as f32 * 160.0 + time * (5.0 + i as f32 * 2.0)).rem_euclid(480.0) - 48.0;
        puff(canvas, x, 24.0 + i as f32 * 17.0, 0.9, [1.0, 0.65, 0.7]);
    }
    for (peak, top, wide, rock, dark) in [
        (66.0, 62.0, 130.0, [0.45, 0.25, 0.75], [0.25, 0.12, 0.5]),
        (322.0, 52.0, 140.0, [0.45, 0.25, 0.75], [0.25, 0.12, 0.5]),
        (138.0, 104.0, 104.0, [0.15, 0.45, 0.8], [0.06, 0.22, 0.55]),
        (262.0, 110.0, 96.0, [0.15, 0.45, 0.8], [0.06, 0.22, 0.55]),
    ] {
        let base = 164.0;
        canvas.polygon(&[(peak - wide, base), (peak, top), (peak + wide, base)], rock, 1.0);
        canvas.polygon(&[(peak, top), (peak + wide, base), (peak + wide * 0.15, base)], dark, 1.0);
        let k = 0.34;
        let y = top + (base - top) * k;
        let w = wide * k;
        canvas.polygon(&[(peak, top), (peak + w, y), (peak + w * 0.5, y - 7.0), (peak + w * 0.1, y + 6.0), (peak - w * 0.4, y - 6.0), (peak - w, y)], [0.97, 0.97, 1.0], 1.0);
    }
    // Lake with the sun's broken reflection.
    canvas.rect(0.0, 164.0, 384.0, 52.0, [0.08, 0.2, 0.55], 1.0);
    for row in 0..8 {
        let y = 168.0 + row as f32 * 6.5;
        let half = 40.0 - row as f32 * 2.0 + (time * 2.0 + row as f32 * 1.7).sin() * 11.0;
        canvas.rect(sun.0 - half, y, half * 2.0, 3.5, mix([1.0, 0.9, 0.3], [1.0, 0.35, 0.3], row as f32 / 7.0), 1.0);
        for side in 0..3 {
            let x = (hash(row, side) * 384.0 + time * 9.0).rem_euclid(410.0) - 26.0;
            if (x - sun.0).abs() > 70.0 {
                canvas.rect(x, y, 24.0, 2.5, [0.3, 0.65, 0.95], 1.0);
            }
        }
    }
    // Pines on the near shores, and birds.
    for i in 0..12 {
        let x = if i < 6 { 6.0 + i as f32 * 17.0 } else { 278.0 + (i - 6) as f32 * 20.0 };
        let tall = 28.0 + hash(i, 7) * 22.0;
        for k in 0..3 {
            let y = 202.0 - tall + k as f32 * tall * 0.27;
            canvas.polygon(&[(x, y), (x + 9.0 + k as f32 * 2.5, y + tall * 0.45), (x - 9.0 - k as f32 * 2.5, y + tall * 0.45)], [0.05, 0.55, 0.3], 1.0);
        }
    }
    canvas.ellipse(20.0, 214.0, 130.0, 16.0, [0.05, 0.4, 0.22], 1.0);
    canvas.ellipse(368.0, 214.0, 130.0, 16.0, [0.05, 0.4, 0.22], 1.0);
    for i in 0..3 {
        let x = (120.0 + i as f32 * 30.0 + time * 9.0).rem_euclid(420.0) - 18.0;
        let y = 44.0 + (i % 2) as f32 * 14.0;
        let flap = (time * 5.0 + i as f32).sin() * 5.0;
        canvas.line((x - 10.0, y - flap), (x, y), 2.0, [0.1, 0.03, 0.2], 1.0);
        canvas.line((x, y), (x + 10.0, y - flap), 2.0, [0.1, 0.03, 0.2], 1.0);
    }
}

pub(crate) fn guitar(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    // Lays the guitar along a rising slant: u along the neck, v across it.
    let (s, c) = (-0.3f32).sin_cos();
    let sway = (time * 1.2).sin() * 2.5;
    let at = |u: f32, v: f32| (96.0 + c * u - s * v, 148.0 + sway + s * u + c * v);
    let outline = |k: f32| -> Vec<Point> {
        let half: [Point; 13] = [(-66.0, 0.0), (-62.0, 34.0), (-42.0, 58.0), (-10.0, 66.0), (18.0, 56.0), (36.0, 39.0), (52.0, 37.0), (68.0, 48.0), (90.0, 49.0), (108.0, 39.0), (116.0, 22.0), (118.0, 8.0), (118.0, 0.0)];
        let top = half.iter().map(|p| (p.0, p.1));
        let bottom = half.iter().rev().map(|p| (p.0, -p.1));
        top.chain(bottom).map(|p| at(26.0 + (p.0 - 26.0) * k, p.1 * k)).collect()
    };
    let quad = |canvas: &mut Canvas, u: (f32, f32), v: f32, colour: Rgb| {
        canvas.polygon(&[at(u.0, -v), at(u.1, -v), at(u.1, v), at(u.0, v)], colour, 1.0);
    };
    canvas.polygon(&outline(1.08), [1.0, 0.95, 0.75], 1.0);
    canvas.polygon(&outline(0.99), [0.75, 0.15, 0.05], 1.0);
    canvas.polygon(&outline(0.86), [1.0, 0.45, 0.05], 1.0);
    canvas.polygon(&outline(0.68), [1.0, 0.68, 0.15], 1.0);
    // Neck, frets, head and pegs.
    quad(canvas, (80.0, 232.0), 14.0, [0.55, 0.25, 0.12]);
    let mut u = 122.0;
    for i in 0..9 {
        quad(canvas, (u, u + 3.0), 14.0, [0.9, 0.9, 1.0]);
        if i % 2 == 1 {
            let p = at(u - 6.0, 0.0);
            canvas.dot(p.0, p.1, 3.5, [0.3, 0.95, 1.0], 1.0);
        }
        u += 15.0 - i as f32 * 0.8;
    }
    canvas.polygon(&[at(230.0, -15.0), at(280.0, -23.0), at(288.0, 0.0), at(280.0, 23.0), at(230.0, 15.0)], [0.9, 0.4, 0.1], 1.0);
    for i in 0..3 {
        for side in [-1.0f32, 1.0] {
            let u = 241.0 + i as f32 * 15.0;
            canvas.line(at(u, side * 18.0), at(u, side * 33.0), 2.2, [0.75, 0.85, 1.0], 1.0);
            let p = at(u, side * 34.0);
            canvas.dot(p.0, p.1, 5.5, [0.35, 0.9, 1.0], 1.0);
        }
    }
    // Sound hole, rosette, scratch plate and bridge.
    let hole = at(56.0, 0.0);
    canvas.dot(hole.0, hole.1, 30.0, [0.2, 0.9, 0.8], 1.0);
    canvas.dot(hole.0, hole.1, 26.0, [0.9, 0.1, 0.4], 1.0);
    canvas.dot(hole.0, hole.1, 21.0, [0.1, 0.02, 0.02], 1.0);
    quad(canvas, (-24.0, -10.0), 26.0, [0.4, 0.1, 0.1]);
    // Strings, ringing one after another.
    for i in 0..4 {
        let v = (i as f32 - 1.5) * 6.4;
        let ring = (time * 1.6 - i as f32 * 0.25).rem_euclid(2.0);
        let swing = (1.0 - ring).max(0.0) * 3.0 * (time * 38.0 + i as f32).sin();
        let along = |t: f32| at(-17.0 + t * 260.0, v + (t * PI).sin() * swing);
        stroke(canvas, along, 190, (1.2, 1.2), ([1.0, 1.0, 0.95], [1.0, 1.0, 0.95]));
        let p = at(-17.0, v);
        canvas.dot(p.0, p.1, 2.8, [1.0, 1.0, 0.8], 1.0);
    }
    for i in 0..5 {
        let age = (time * 0.28 + i as f32 / 5.0).fract();
        let x = 30.0 + i as f32 * 22.0 + (age * 9.0).sin() * 9.0 + if i > 2 { 190.0 } else { 0.0 };
        let y = if i > 2 { 212.0 - age * 70.0 } else { 90.0 - age * 80.0 };
        let colour = rainbow(i as f32 / 5.0 + 0.45);
        canvas.ellipse(x, y, 8.0, 6.0, colour, 1.0);
        canvas.rect(x + 4.0, y - 24.0, 4.0, 24.0, colour, 1.0);
        canvas.line((x + 6.0, y - 22.0), (x + 15.0, y - 14.0), 2.5, colour, 1.0);
    }
}

pub(crate) fn music_notes(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    // A flowing stave behind.
    for line in 0..5 {
        for x in (0..386).step_by(2) {
            let x = x as f32;
            let y = 80.0 + line as f32 * 17.0 + (x * 0.016 - time * 1.1).sin() * 20.0;
            canvas.dot(x, y, 2.0, rainbow(x / 500.0 + time * 0.04 + 0.5).map(|v| v * 0.6), 1.0);
        }
    }
    let lift = |i: f32| (time * 2.2 + i * 1.6).sin() * 9.0;
    let head = |canvas: &mut Canvas, x: f32, y: f32, colour: Rgb| {
        let oval = |k: f32| -> Vec<Point> {
            (0..28).map(|i| {
                let a = i as f32 / 28.0 * TAU;
                let (u, v) = (a.cos() * 27.0 * k, a.sin() * 19.0 * k);
                (x + u * 0.91 + v * 0.42, y - u * 0.42 + v * 0.91)
            }).collect()
        };
        canvas.polygon(&oval(1.0), colour, 1.0);
        canvas.polygon(&oval(0.55), mix(colour, [1.0; 3], 0.55), 1.0);
    };
    // The beamed pair.
    let (a, b) = (lift(0.0), lift(0.7));
    let pink = [1.0, 0.2, 0.6];
    head(canvas, 134.0, 168.0 + a, pink);
    head(canvas, 232.0, 152.0 + b, pink);
    canvas.rect(151.0, 48.0 + a, 9.0, 118.0, pink, 1.0);
    canvas.rect(249.0, 32.0 + b, 9.0, 118.0, pink, 1.0);
    for drop in [0.0, 28.0] {
        canvas.polygon(&[(151.0, 46.0 + a + drop), (258.0, 28.0 + b + drop), (258.0, 46.0 + b + drop), (151.0, 64.0 + a + drop)], [1.0, 0.45, 0.2], 1.0);
    }
    // A single quaver.
    let c = lift(2.0);
    let cyan = [0.1, 0.85, 1.0];
    head(canvas, 318.0, 160.0 + c, cyan);
    canvas.rect(335.0, 54.0 + c, 9.0, 104.0, cyan, 1.0);
    stroke(canvas, bend((340.0, 58.0 + c), (342.0, 90.0 + c), (384.0, 90.0 + c), (362.0, 134.0 + c)), 60, (8.0, 2.5), (cyan, [0.4, 0.4, 1.0]));
    // A treble clef.
    let d = lift(3.4);
    let gold = [1.0, 0.82, 0.1];
    let y = |v: f32| v + d * 0.6;
    let parts: [[Point; 4]; 5] = [
        [(62.0, 122.0), (74.0, 108.0), (96.0, 126.0), (70.0, 140.0)],
        [(70.0, 140.0), (38.0, 154.0), (20.0, 112.0), (56.0, 84.0)],
        [(56.0, 84.0), (96.0, 52.0), (84.0, 8.0), (66.0, 30.0)],
        [(66.0, 30.0), (50.0, 56.0), (80.0, 150.0), (78.0, 180.0)],
        [(78.0, 180.0), (78.0, 204.0), (46.0, 202.0), (50.0, 184.0)],
    ];
    for [p, q, r, s] in parts {
        stroke(canvas, bend((p.0, y(p.1)), (q.0, y(q.1)), (r.0, y(r.1)), (s.0, y(s.1))), 80, (6.0, 6.0), (gold, gold));
    }
    canvas.dot(56.0, y(186.0), 10.0, gold, 1.0);
    // Sparkles.
    for i in 0..16 {
        let k = (time * 1.3 + i as f32 * 1.7).sin().max(0.0);
        let (x, y) = (hash(i, 1) * 384.0, hash(i, 2) * 216.0);
        canvas.line((x - 6.0 * k, y), (x + 6.0 * k, y), 1.3, [0.8, 1.0, 0.7], k);
        canvas.line((x, y - 6.0 * k), (x, y + 6.0 * k), 1.3, [0.8, 1.0, 0.7], k);
    }
}

pub(crate) fn hot_air_balloon(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    stars(canvas, time, 30, 150.0);
    for i in 0..4 {
        let x = (i as f32 * 125.0 + time * (6.0 + i as f32 * 2.0)).rem_euclid(500.0) - 58.0;
        puff(canvas, x, [40.0, 122.0, 82.0, 160.0][i], 1.0, [0.45, 0.65, 0.95]);
    }
    canvas.ellipse(70.0, 228.0, 160.0, 34.0, [0.1, 0.65, 0.3], 1.0);
    canvas.ellipse(310.0, 232.0, 170.0, 34.0, [0.05, 0.45, 0.35], 1.0);
    let envelope = |canvas: &mut Canvas, cx: f32, cy: f32, k: f32, shift: f32| {
        // Widths from the crown down to the mouth.
        let width = |v: f32| {
            if v < 0.0 { (1.0 - v * v).max(0.0).sqrt() } else { 1.0 - (v / 1.45).powf(1.7) * 0.82 }
        };
        let gores = 8;
        for g in 0..gores {
            let edge = |i: i32| -((i as f32 / gores as f32 * PI).cos());
            let (a, b) = (edge(g), edge(g + 1));
            let side = |x: f32| (0..=36).map(move |i| {
                let v = -1.0 + i as f32 / 36.0 * 2.25;
                (cx + x * width(v) * 72.0 * k, cy + v * 70.0 * k)
            });
            let shape: Vec<Point> = side(a).chain(side(b).rev()).collect();
            let base = rainbow(g as f32 / gores as f32 * 0.85 + shift);
            let shade = 1.0 - ((a + b) * 0.5 - -0.3).abs() * 0.28;
            canvas.polygon(&shape, base.map(|v| (v * shade + 0.06).min(1.0)), 1.0);
        }
    };
    let bob = (time * 0.8).sin() * 5.0;
    let cx = 192.0 + (time * 0.33).sin() * 10.0;
    for (x, y, k, shift) in [(52.0, 70.0, 0.3, 0.3), (336.0, 96.0, 0.38, 0.6)] {
        let y = y + (time * 0.9 + x).sin() * 5.0;
        envelope(canvas, x, y, k, shift);
        canvas.rect(x - 6.0, y + 104.0 * k, 12.0, 9.0, [0.85, 0.5, 0.15], 1.0);
    }
    let cy = 76.0 + bob;
    envelope(canvas, cx, cy, 1.0, 0.0);
    // Ropes, burner and basket.
    let mouth = cy + 1.25 * 70.0;
    for side in [-1.0f32, 1.0] {
        canvas.line((cx + side * 26.0, mouth - 2.0), (cx + side * 17.0, mouth + 28.0), 2.0, [0.95, 0.9, 0.7], 1.0);
    }
    let flame = 13.0 + (time * 11.0).sin() * 3.0 + (time * 17.0).sin() * 2.0;
    canvas.polygon(&[(cx - 8.0, mouth + 18.0), (cx, mouth + 18.0 - flame * 1.4), (cx + 8.0, mouth + 18.0)], [1.0, 0.5, 0.05], 1.0);
    canvas.polygon(&[(cx - 4.0, mouth + 18.0), (cx, mouth + 18.0 - flame * 0.8), (cx + 4.0, mouth + 18.0)], [1.0, 0.98, 0.5], 1.0);
    canvas.rect(cx - 21.0, mouth + 26.0, 42.0, 27.0, [0.8, 0.45, 0.12], 1.0);
    canvas.rect(cx - 25.0, mouth + 24.0, 50.0, 6.0, [1.0, 0.72, 0.3], 1.0);
    for i in 0..5 {
        canvas.rect(cx - 19.0 + i as f32 * 9.0, mouth + 30.0, 3.0, 23.0, [0.5, 0.25, 0.08], 1.0);
    }
}

pub(crate) fn windmill(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    stars(canvas, time, 25, 80.0);
    canvas.glow(332.0, 42.0, 48.0, [1.0, 0.7, 0.2], 0.6);
    canvas.dot(332.0, 42.0, 22.0, [1.0, 0.85, 0.2], 1.0);
    for i in 0..3 {
        let x = (i as f32 * 170.0 + time * (7.0 + i as f32 * 2.0)).rem_euclid(500.0) - 58.0;
        puff(canvas, x, [38.0, 100.0, 66.0][i], 0.9, [0.4, 0.6, 0.95]);
    }
    // Tulip rows.
    canvas.rect(0.0, 176.0, 384.0, 40.0, [0.08, 0.45, 0.15], 1.0);
    for row in 0..3 {
        for i in 0..28 {
            let x = i as f32 * 14.5 + (row % 2) as f32 * 7.0 + (time * 2.0 + i as f32 * 0.6).sin() * 2.0;
            let y = 182.0 + row as f32 * 12.0;
            let colour = [[1.0, 0.15, 0.25], [1.0, 0.8, 0.1], [1.0, 0.3, 0.8]][row];
            canvas.ellipse(x, y, 5.0, 4.5, colour, 1.0);
            canvas.rect(x - 1.5, y + 4.0, 3.0, 7.0, [0.3, 0.9, 0.3], 1.0);
        }
    }
    // Tower, cap, door and windows.
    canvas.polygon(&[(160.0, 90.0), (224.0, 90.0), (248.0, 188.0), (136.0, 188.0)], [0.9, 0.45, 0.2], 1.0);
    canvas.polygon(&[(206.0, 90.0), (224.0, 90.0), (248.0, 188.0), (216.0, 188.0)], [0.62, 0.22, 0.18], 1.0);
    for row in 0..7 {
        let y = 102.0 + row as f32 * 12.0;
        let half = 32.0 + (y - 90.0) * 0.24;
        canvas.rect(192.0 - half, y, half * 2.0, 2.0, [0.55, 0.2, 0.1], 0.8);
    }
    canvas.polygon(&[(152.0, 93.0), (160.0, 68.0), (178.0, 54.0), (206.0, 54.0), (224.0, 68.0), (232.0, 93.0)], [0.2, 0.75, 0.8], 1.0);
    canvas.rect(152.0, 90.0, 80.0, 7.0, [1.0, 0.95, 0.8], 1.0);
    canvas.dot(192.0, 161.0, 13.0, [0.35, 0.8, 1.0], 1.0);
    canvas.rect(179.0, 161.0, 27.0, 27.0, [0.35, 0.8, 1.0], 1.0);
    canvas.rect(184.0, 122.0, 16.0, 18.0, [1.0, 0.9, 0.3], 1.0);
    // Four latticed sails.
    let hub = (192.0, 78.0);
    for i in 0..4 {
        let (s, c) = (time * 0.7 + i as f32 * TAU / 4.0 + 1.47).sin_cos();
        let at = |u: f32, v: f32| (hub.0 + c * u - s * v, hub.1 + s * u + c * v);
        canvas.polygon(&[at(24.0, 3.0), at(108.0, 3.0), at(108.0, 33.0), at(24.0, 33.0)], [1.0, 0.95, 0.75], 1.0);
        for k in 0..6 {
            let u = 26.0 + k as f32 * 16.2;
            canvas.line(at(u, 4.0), at(u, 32.0), 1.4, [0.85, 0.3, 0.3], 1.0);
        }
        canvas.line(at(25.0, 33.0), at(108.0, 33.0), 2.2, [1.0, 0.95, 0.75], 1.0);
        canvas.line(at(25.0, 18.0), at(108.0, 18.0), 1.4, [0.85, 0.3, 0.3], 1.0);
        canvas.line(at(0.0, 0.0), at(112.0, 0.0), 3.8, [1.0, 0.65, 0.2], 1.0);
    }
    canvas.dot(hub.0, hub.1, 10.0, [1.0, 0.25, 0.2], 1.0);
    canvas.dot(hub.0, hub.1, 4.0, [1.0, 0.9, 0.4], 1.0);
}

pub(crate) fn saturn(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    stars(canvas, time, 80, 216.0);
    let (cx, cy) = (192.0, 108.0);
    let (s, c) = (-0.27f32 + (time * 0.3).sin() * 0.03).sin_cos();
    let width = canvas.width as usize;
    for (i, pixel) in canvas.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let (dx, dy) = ((i % width) as f32 + 0.5 - cx, (i / width) as f32 + 0.5 - cy);
        let (u, v) = (dx * c + dy * s, dy * c - dx * s);
        let ball = u.hypot(v) / 70.0;
        let ring = u.hypot(v * 3.5);
        let mut out = None;
        if ball < 1.0 {
            // Bands drifting round, shaded away from the sun.
            let lat = v / 70.0 + (u / 70.0).powi(2) * 0.16;
            let wobble = (u * 0.09 - time * 1.4 + lat * 9.0).sin() * 0.04;
            let band = ((lat + wobble) * 15.0).sin();
            let mut colour = mix([1.0, 0.55, 0.15], [1.0, 0.92, 0.6], 0.5 + band * 0.7);
            colour = mix(colour, [0.85, 0.3, 0.2], (((lat + wobble) * 7.0).sin() - 0.6).max(0.0) * 2.0);
            let light = (1.15 - ((u + 30.0).hypot(v + 30.0) / 130.0).powi(2)).clamp(0.3, 1.0);
            out = Some(colour.map(|v| v * light));
        }
        // The near half of the rings crosses the planet; the far half hides.
        if ring > 90.0 && ring < 170.0 && (v > 0.0 || ball >= 1.0) && !(ring > 134.0 && ring < 141.0) {
            let mut colour = if ring < 108.0 {
                [0.55, 0.35, 0.75]
            } else if ring < 134.0 {
                [1.0, 0.85, 0.5]
            } else {
                [0.3, 0.75, 0.95]
            };
            let grain = 0.85 + 0.15 * (ring * 0.9).sin();
            let spoke = 1.0 + 0.3 * ((v * 3.5).atan2(u) * 3.0 - time * 1.2).sin().max(0.0).powi(6);
            colour = colour.map(|v| (v * grain * spoke).min(1.0));
            out = Some(colour);
        }
        if let Some(colour) = out {
            for (byte, v) in pixel.iter_mut().zip(colour) {
                *byte = (v.clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
    }
    // A moon going round.
    let a = time * 0.5 + 0.4;
    let (x, y) = (cx + a.cos() * 165.0, cy + a.sin() * 82.0);
    canvas.dot(x, y, 11.0, [0.65, 0.85, 1.0], 1.0);
    canvas.dot(x + 3.0, y + 2.0, 4.0, [0.35, 0.5, 0.85], 1.0);
}

pub(crate) fn rose(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    let sway = (time * 0.9).sin() * 4.0;
    let (cx, cy) = (192.0 + sway, 68.0);
    // Stem, thorns and leaves.
    let stem = bend((cx, cy + 50.0), (cx - 4.0, 150.0), (204.0, 170.0), (188.0, 220.0));
    stroke(canvas, &stem, 90, (6.0, 6.0), ([0.3, 0.85, 0.25], [0.05, 0.55, 0.2]));
    for (t, side) in [(0.3, -1.0f32), (0.8, 1.0)] {
        let p = stem(t);
        canvas.polygon(&[(p.0, p.1 - 6.0), (p.0 + side * 17.0, p.1 - 10.0), (p.0, p.1 + 5.0)], [0.55, 0.95, 0.3], 1.0);
    }
    for (t, angle) in [(0.66, PI + 0.3), (0.48, -0.3)] {
        let from = stem(t);
        let angle: f32 = angle + (time * 1.3 + t * 9.0).sin() * 0.07;
        let (s, c) = angle.sin_cos();
        let shape = |k: f32| -> Vec<Point> {
            let side = |i: i32, sign: f32| {
                let t = i as f32 / 20.0;
                let along = 96.0 * (0.52 + (t - 0.5) * k);
                let tooth = 1.0 + if i % 2 == 0 { 0.1 } else { -0.03 };
                let across = sign * 25.0 * k * tooth * (PI * t.powf(0.75)).sin().max(0.0);
                (from.0 + c * along - s * across, from.1 + s * along + c * across)
            };
            (0..=20).map(|i| side(i, 1.0)).chain((0..=20).rev().map(|i| side(i, -1.0))).collect()
        };
        canvas.polygon(&shape(1.0), [0.05, 0.6, 0.22], 1.0);
        canvas.polygon(&shape(0.66), [0.2, 0.85, 0.3], 1.0);
        canvas.line(from, (from.0 + c * 84.0, from.1 + s * 84.0), 2.0, [0.7, 1.0, 0.4], 1.0);
    }
    // Sepals.
    for dx in [-52.0f32, -18.0, 26.0, 55.0] {
        canvas.polygon(&[(cx - 14.0, cy + 46.0), (cx + dx, cy + 76.0), (cx + 14.0, cy + 50.0)], [0.25, 0.75, 0.2], 1.0);
    }
    // Petals, each a rounded shape with a bright rim.
    let open = 0.9 + 0.032 * (time * 1.2).sin();
    let petal = |canvas: &mut Canvas, x: f32, y: f32, wide: f32, tall: f32, lean: f32, body: Rgb| {
        let (s, c) = lean.sin_cos();
        let shape = |k: f32, drop: f32| -> Vec<Point> {
            (0..36).map(|i| {
                let a = i as f32 / 36.0 * TAU;
                let ruffle = 1.0 + 0.04 * (a * 5.0).sin();
                let (u, v) = (a.cos() * wide * k * ruffle * open, a.sin() * tall * k * ruffle * open + drop);
                (cx + x + u * c - v * s, cy + y + u * s + v * c)
            }).collect()
        };
        canvas.polygon(&shape(1.0, 0.0), [1.0, 0.45, 0.6], 1.0);
        canvas.polygon(&shape(0.93, 3.0), body, 1.0);
        canvas.polygon(&shape(0.55, tall * 0.3), mix(body, [0.45, 0.0, 0.12], 0.45), 1.0);
    };
    let red = [0.95, 0.06, 0.2];
    let deep = [0.72, 0.0, 0.18];
    petal(canvas, 0.0, -28.0, 52.0, 42.0, 0.0, deep);
    petal(canvas, -44.0, -4.0, 42.0, 50.0, -0.45, red);
    petal(canvas, 44.0, -4.0, 42.0, 50.0, 0.45, red);
    petal(canvas, 0.0, -12.0, 45.0, 36.0, 0.0, red);
    // The wound heart of the flower.
    canvas.ellipse(cx, cy - 11.0, 37.0, 27.0, [0.4, 0.0, 0.1], 1.0);
    let spiral = |t: f32| {
        let a = t * TAU * 2.4 + 0.5 + (time * 0.7).sin() * 0.2;
        let r = 3.0 + t * 33.0;
        (cx + a.cos() * r, cy - 12.0 + a.sin() * r * 0.68)
    };
    stroke(canvas, spiral, 260, (3.0, 5.0), ([1.0, 0.65, 0.7], [1.0, 0.2, 0.35]));
    // Front petals cupping it.
    petal(canvas, -27.0, 26.0, 42.0, 30.0, 0.42, red);
    petal(canvas, 27.0, 26.0, 42.0, 30.0, -0.42, [1.0, 0.12, 0.28]);
    petal(canvas, 0.0, 39.0, 40.0, 21.0, 0.0, deep);
    // Falling petals and fireflies.
    for i in 0..7 {
        let y = (hash(i, 2) * 240.0 + time * (12.0 + hash(i, 3) * 10.0)).rem_euclid(240.0) - 12.0;
        let x = if i % 2 == 0 { 20.0 + hash(i, 1) * 90.0 } else { 275.0 + hash(i, 1) * 90.0 } + (time * 1.5 + i as f32).sin() * 12.0;
        let tip = (time * 2.0 + i as f32).sin() * 0.8;
        canvas.ellipse(x, y, 9.0, 4.0 + tip.abs() * 4.0, [1.0, 0.25, 0.45], 1.0);
    }
    for i in 0..18 {
        let k = 0.5 + 0.5 * (time * 2.0 + i as f32 * 2.1).sin();
        canvas.dot(hash(i, 7) * 384.0, hash(i, 8) * 216.0, 2.0, [1.0, 0.85, 0.35], k);
    }
}

pub(crate) fn rainy_umbrella(time: f32, canvas: &mut Canvas) {
    let time = safe(time);
    canvas.clear([0.0; 3]);
    let tilt = (time * 1.1).sin() * 0.07;
    let (cx, cy) = (192.0 + (time * 0.55).sin() * 6.0, 104.0);
    let (s, c) = tilt.sin_cos();
    let at = |u: f32, v: f32| (cx + u * c - v * s, cy + u * s + v * c);
    // Rain, which stops at the umbrella.
    for i in 0..110 {
        let speed = 120.0 + hash(i, 3) * 80.0;
        let y = (hash(i, 2) * 250.0 + time * speed).rem_euclid(250.0) - 16.0;
        let x = (hash(i, 1) * 420.0 - y * 0.18).rem_euclid(420.0) - 10.0;
        let dry = (x - cx).abs() < 130.0 && y > cy - 92.0 * (1.0 - ((x - cx) / 135.0).powi(2)).max(0.0).sqrt() - 8.0 && y < 196.0;
        if !dry {
            canvas.line((x, y), (x - 2.5, y + 12.0), 1.4, mix([0.2, 0.5, 1.0], [0.6, 0.95, 1.0], hash(i, 4)), 1.0);
        }
    }
    // Puddle and spreading rings.
    canvas.ellipse(192.0, 204.0, 170.0, 10.0, [0.05, 0.18, 0.5], 1.0);
    for i in 0..9 {
        let grow = (time * 0.9 + hash(i, 6)).fract();
        let x = 30.0 + i as f32 * 41.0;
        let y = 200.0 + (i % 3) as f32 * 5.0;
        for k in 0..60 {
            let a = k as f32 / 60.0 * TAU;
            canvas.dot(x + a.cos() * (5.0 + grow * 22.0), y + a.sin() * (2.0 + grow * 6.0), 1.4, [0.5, 0.85, 1.0], 1.0 - grow);
        }
    }
    // Shaft and hooked handle.
    canvas.line(at(0.0, -90.0), at(0.0, 76.0), 3.5, [0.85, 0.9, 1.0], 1.0);
    let hook = |t: f32| at(-15.0 + (t * PI).cos() * 15.0, 74.0 + (t * PI).sin() * 17.0);
    stroke(canvas, hook, 50, (6.0, 6.0), ([1.0, 0.6, 0.15], [1.0, 0.8, 0.3]));
    canvas.line(at(0.0, 52.0), at(0.0, 75.0), 6.0, [1.0, 0.6, 0.15], 1.0);
    // Canopy in coloured panels with a scalloped edge.
    let panels = 6;
    let hues: [Rgb; 6] = [[1.0, 0.15, 0.3], [1.0, 0.55, 0.05], [1.0, 0.9, 0.15], [0.15, 0.9, 0.4], [0.1, 0.7, 1.0], [0.75, 0.3, 1.0]];
    for p in 0..panels {
        let edge = |i: i32| -((i as f32 / panels as f32 * PI).cos()) * 138.0;
        let (a, b) = (edge(p), edge(p + 1));
        // A rib runs from the crown to its tip on the rim.
        let rib = |x: f32| (0..=24).map(move |i| {
            let t = i as f32 / 24.0 * PI / 2.0;
            (x * t.sin(), -90.0 * t.cos())
        });
        let hem = (0..=16).map(|i| {
            let t = i as f32 / 16.0;
            (a + (b - a) * t, -(t * PI).sin() * 15.0)
        });
        let shape: Vec<Point> = rib(a).chain(hem).chain(rib(b).collect::<Vec<_>>().into_iter().rev()).map(|q| at(q.0, q.1)).collect();
        canvas.polygon(&shape, hues[p as usize], 1.0);
        for x in [a, b] {
            let points: Vec<Point> = rib(x).map(|q| at(q.0, q.1)).collect();
            for w in points.windows(2) {
                canvas.line(w[0], w[1], 1.4, [1.0, 0.95, 0.9], 1.0);
            }
        }
        let tip = at(b, 0.0);
        canvas.dot(tip.0, tip.1, 4.0, [1.0, 0.95, 0.9], 1.0);
    }
    canvas.dot(at(-138.0, 0.0).0, at(-138.0, 0.0).1, 4.0, [1.0, 0.95, 0.9], 1.0);
    canvas.line(at(0.0, -90.0), at(0.0, -102.0), 3.0, [1.0, 0.95, 0.9], 1.0);
    // Drops bouncing off the top and dripping from the tips.
    for i in 0..24 {
        let age = (time * 2.2 + hash(i, 8)).fract();
        let u = (hash(i, 9) * 2.0 - 1.0) * 122.0;
        let top = -90.0 * (1.0 - (u / 138.0).powi(2)).max(0.0).sqrt();
        for side in [-1.0f32, 1.0] {
            let p = at(u + side * age * 9.0, top - (age * PI).sin() * 8.0);
            canvas.dot(p.0, p.1, 1.8, [0.7, 0.95, 1.0], 1.0 - age);
        }
    }
    for i in 0..7 {
        let age = (time * 0.9 + hash(i, 11)).fract();
        let p = at(-138.0 + i as f32 * 46.0, 5.0);
        if i != 3 {
            canvas.dot(p.0, p.1 + age * age * 80.0, 3.0, [0.5, 0.85, 1.0], 1.0);
        }
    }
}
