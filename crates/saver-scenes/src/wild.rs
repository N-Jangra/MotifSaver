//! More of the outdoors.

use crate::anim::{cloudlet, limb, size, sky};
use crate::art::{mix, Backdrop};
use crate::draw::{rainbow, Rgb};
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

fn stars(canvas: &mut Canvas, time: f32, count: i32, low: f32) {
    let (w, h) = size(canvas);
    for i in 0..count {
        let twinkle = 0.5 + 0.4 * (time * 1.5 + i as f32).sin();
        canvas.dot(hash(i, 91) * w, hash(i, 92) * h * low, 0.4 + hash(i, 93), [0.95; 3], twinkle);
    }
}

/// Fills from a wavy top edge to the bottom.
fn swell(canvas: &mut Canvas, top: impl Fn(f32) -> f32, colour: Rgb, edge: Rgb) {
    let h = canvas.height as f32;
    for x in 0..canvas.width {
        let x = x as f32;
        let y = top(x);
        canvas.rect(x, y, 1.0, h - y, colour, 1.0);
        canvas.rect(x, y, 1.0, 3.0, edge, 0.8);
    }
}

/// A bird seen from the side, its wings at this point of their beat.
fn bird(canvas: &mut Canvas, x: f32, y: f32, span: f32, beat: f32, colour: Rgb) {
    let lift = beat.sin() * span * 0.6;
    for side in [-1.0, 1.0] {
        canvas.polygon(&[(x, y - span * 0.14), (x + side * span * 0.55, y - lift * 0.8 - span * 0.15), (x + side * span, y - lift), (x + side * span * 0.45, y - lift * 0.45 + span * 0.12), (x, y + span * 0.18)], colour, 1.0);
    }
}

/// A fir with its foot at (x, y); the top leans over by `sway`.
fn pine(canvas: &mut Canvas, x: f32, y: f32, tall: f32, sway: f32, colour: Rgb) {
    for tier in 0..4 {
        let k = tier as f32;
        let top = y - tall + k * tall * 0.2;
        let foot = top + tall * 0.4;
        let half = tall * (0.12 + 0.055 * k);
        let lean = sway * (1.0 - k / 4.0);
        canvas.polygon(&[(x + lean, top), (x + half + lean * 0.4, foot), (x - half + lean * 0.4, foot)], colour, 1.0);
    }
}

pub(crate) fn ocean(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.2, 0.4, 0.85], [1.0, 0.8, 0.6]);
    let (w, h) = size(canvas);
    canvas.glow(w * 0.7, h * 0.3, h * 0.3, [1.0, 0.85, 0.5], 0.9);
    canvas.dot(w * 0.7, h * 0.3, h * 0.08, [1.0, 0.95, 0.72], 1.0);
    for i in 0..5 {
        cloudlet(canvas, (hash(i, 1) * w + time * (6.0 + i as f32 * 3.0)).rem_euclid(w + 260.0) - 130.0, h * (0.08 + 0.25 * hash(i, 2)), 34.0, [1.0, 0.92, 0.88]);
    }
    for i in 0..4 {
        let x = (time * 40.0 + i as f32 * 90.0).rem_euclid(w + 200.0) - 100.0;
        bird(canvas, x, h * 0.22 + (i as f32 * 2.0 + time).sin() * 18.0, 13.0, time * 6.0 + i as f32, [0.95; 3]);
    }
    let surface = |layer: i32, x: f32| {
        let k = layer as f32;
        let way = if layer % 2 == 0 { 1.0 } else { -1.0 };
        let a = x / (80.0 + k * 34.0) + time * (0.9 + k * 0.3) * way;
        h * (0.5 + 0.1 * k) + (a.sin() + (a * 2.3 + time).sin() * 0.35) * (7.0 + k * 6.0)
    };
    for layer in 0..5 {
        let colour = mix([0.18, 0.55, 0.72], [0.0, 0.1, 0.28], layer as f32 / 4.0);
        swell(canvas, |x| surface(layer, x), colour, colour);
        for i in 0..40 {
            let x = (hash(i, 10 + layer) * w + time * 20.0 * (layer as f32 - 2.0)).rem_euclid(w);
            let crest = surface(layer, x);
            // Foam where the wave stands highest.
            if crest < h * (0.5 + 0.1 * layer as f32) - 3.0 {
                canvas.ellipse(x, crest + 3.0, 8.0 + hash(i, 3) * 14.0, 3.0, [0.92, 0.97, 1.0], 0.85);
            }
            let glint = (time * 2.0 + i as f32 * 1.7 + layer as f32).sin();
            let gx = w * 0.7 + (hash(i, 20 + layer) - 0.5) * w * (0.08 + 0.05 * layer as f32);
            canvas.rect(gx, surface(layer, gx) + 8.0 + hash(i, 4) * 30.0, 16.0 * glint.max(0.0), 2.0, [1.0, 0.9, 0.6], 0.8);
        }
        if layer == 1 {
            let x = (time * 30.0 + w * 0.2).rem_euclid(w + 260.0) - 130.0;
            let y = surface(1, x) - 2.0;
            let tip = (surface(1, x + 30.0) - surface(1, x - 30.0)) * 0.5;
            canvas.polygon(&[(x - 66.0, y - tip), (x + 70.0, y + tip), (x + 46.0, y + 22.0), (x - 44.0, y + 22.0)], [0.5, 0.2, 0.1], 1.0);
            canvas.line((x, y), (x - tip * 2.0, y - 130.0), 2.5, [0.3, 0.18, 0.1], 1.0);
            let belly = 46.0 + (time * 1.7).sin() * 8.0;
            canvas.polygon(&[(x - tip * 2.0 + 4.0, y - 126.0), (x + belly, y - 62.0), (x + 62.0, y - 14.0), (x + 4.0, y - 14.0)], [0.98, 0.96, 0.9], 1.0);
            canvas.polygon(&[(x - tip * 2.0 - 4.0, y - 112.0), (x - 48.0, y - 14.0), (x - 4.0, y - 14.0)], [0.95, 0.4, 0.3], 1.0);
        }
    }
    let leap = (time / 5.0).fract() / 0.3;
    if leap < 1.0 {
        let x = w * (0.1 + 0.7 * hash((time / 5.0) as i32, 8)) + leap * 160.0;
        let y = h * 0.85 - (leap * PI).sin() * h * 0.22;
        let tilt = (leap - 0.5) * 2.0;
        let at = |along: f32, up: f32| (x + along - up * tilt * 0.6, y + along * tilt * 0.6 + up);
        canvas.polygon(&[at(-50.0, 0.0), at(-10.0, -16.0), at(46.0, -2.0), at(10.0, 14.0)], [0.55, 0.68, 0.8], 1.0);
        canvas.polygon(&[at(-8.0, -12.0), at(-20.0, -34.0), at(12.0, -10.0)], [0.45, 0.58, 0.72], 1.0);
        canvas.polygon(&[at(-44.0, 0.0), at(-70.0, -16.0), at(-64.0, 14.0)], [0.45, 0.58, 0.72], 1.0);
    }
}

pub(crate) fn volcano(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    let (cx, top) = (w / 2.0, h * 0.46);
    sky(canvas, back, [0.05, 0.02, 0.13], [0.45, 0.1, 0.1]);
    stars(canvas, time, 100, 0.4);
    // It builds up and bursts every few seconds.
    let burst = (time / 6.0).fract();
    let force = (1.0 - burst * 1.6).max(0.0);
    for i in 0..22 {
        let age = (hash(i, 1) + time * 0.13).fract();
        let x = cx + (hash(i, 2) - 0.5) * 80.0 + age * age * w * 0.24 + (time + i as f32).sin() * 14.0;
        let grey = mix([0.55, 0.28, 0.2], [0.22, 0.2, 0.26], age * 2.0);
        canvas.glow(x, top - age * h * 0.5, 30.0 + age * 110.0, grey, 0.95 * (1.0 - age));
    }
    canvas.glow(cx, top, h * (0.28 + force * 0.25), [1.0, 0.35, 0.03], 0.55 + force * 0.4);
    let flank = |side: f32| [(cx + side * w * 0.05, top), (cx + side * w * 0.17, h * 0.68), (cx + side * w * 0.44, h)];
    let (l, r) = (flank(-1.0), flank(1.0));
    canvas.polygon(&[l[0], r[0], r[1], r[2], l[2], l[1]], [0.14, 0.07, 0.09], 1.0);
    canvas.polygon(&[r[0], r[1], r[2], (cx + w * 0.1, h)], [0.09, 0.04, 0.07], 1.0);
    for flow in 0..5 {
        let mut last = (cx + (flow as f32 - 2.0) * w * 0.018, top + 2.0);
        for step in 1..24 {
            let next = (last.0 + (flow as f32 - 2.0) * 4.5 + (hash(flow, step) - 0.5) * 22.0, top + step as f32 * h * 0.023);
            // Bright pulses run down the streams.
            let heat = (0.5 + 0.5 * (step as f32 * 0.7 - time * 6.0 + flow as f32).sin()).powi(3);
            let wide = 6.5 - step as f32 * 0.18;
            canvas.line(last, next, wide, mix([0.75, 0.1, 0.0], [1.0, 0.55, 0.05], heat), 1.0);
            canvas.line(last, next, wide * 0.35, [1.0, 0.9, 0.4], heat);
            last = next;
        }
    }
    canvas.ellipse(cx, top, w * 0.052, 9.0, [1.0, 0.7, 0.2], 1.0);
    let turn = (time / 6.0) as i32;
    for i in 0..28 {
        let t = burst * 6.0 - hash(i, 5) * 0.8;
        if t <= 0.0 {
            continue;
        }
        let at = |t: f32| {
            (
                cx + (hash(i, 6 + turn) - 0.5) * w * 0.28 * t,
                top - (h * (0.3 + 0.25 * hash(i, 7 + turn)) * t - h * 0.14 * t * t),
            )
        };
        let (x, y) = at(t);
        if y < h {
            canvas.line(at((t - 0.12).max(0.0)), (x, y), 2.0, [1.0, 0.4, 0.05], 0.7);
            canvas.glow(x, y, 16.0, [1.0, 0.55, 0.1], 0.9);
            canvas.dot(x, y, 3.0 + hash(i, 8) * 3.0, [1.0, 0.92, 0.55], 1.0);
        }
    }
    for i in 0..70 {
        let age = (hash(i, 15) + time * 0.5).fract();
        let x = cx + (hash(i, 16) - 0.5) * w * 0.3 * age + (time * 3.0 + i as f32).sin() * 8.0;
        canvas.dot(x, top - age * h * 0.4, 1.8, [1.0, 0.7, 0.2], 1.0 - age);
    }
    canvas.rect(0.0, h * 0.96, w, h * 0.04, mix([0.8, 0.15, 0.0], [1.0, 0.45, 0.05], 0.5 + 0.5 * (time * 2.0).sin()), 1.0);
    for i in 0..30 {
        canvas.ellipse((hash(i, 20) * w + time * 12.0).rem_euclid(w), h * (0.96 + 0.04 * hash(i, 21)), 26.0, 5.0, [0.2, 0.06, 0.05], 0.9);
    }
}

pub(crate) fn waterfall(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    let pool = h * 0.78;
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.55, 0.82, 0.98], [0.82, 0.93, 0.9], y * 1.5));
        for i in 0..16 {
            pine(canvas, i as f32 * w / 15.0, h * (0.3 + 0.06 * hash(i, 1)), h * (0.16 + 0.1 * hash(i, 2)), 0.0, [0.25, 0.48, 0.42]);
        }
        for side in [-1.0, 1.0] {
            let edge = w * 0.5 + side * w * 0.13;
            let out = w * 0.5 + side * w * 0.52;
            canvas.polygon(&[(out, h * 0.2), (edge + side * 40.0, h * 0.24), (edge, h * 0.3), (edge - side * 6.0, pool), (out, pool)], [0.34, 0.3, 0.28], 1.0);
            // Ledges of rock, lit along the top.
            for i in 0..30 {
                let x = edge + side * (20.0 + hash(i, 3 + side as i32) * w * 0.34);
                let y = h * (0.32 + 0.45 * hash(i, 5 + side as i32));
                let (half, deep) = (24.0 + hash(i, 6) * 46.0, 10.0 + hash(i, 7) * 18.0);
                canvas.polygon(&[(x - half, y), (x + half, y - 4.0), (x + half * 0.8, y + deep), (x - half * 0.7, y + deep * 1.2)], mix([0.2, 0.18, 0.2], [0.45, 0.4, 0.35], hash(i, 8)), 1.0);
                canvas.line((x - half, y), (x + half, y - 4.0), 1.0, [0.5, 0.46, 0.4], 1.0);
            }
            for i in 0..9 {
                let x = edge + side * (70.0 + i as f32 * w * 0.045);
                pine(canvas, x, h * (0.25 + 0.04 * hash(i, 9 + side as i32)), h * (0.14 + 0.12 * hash(i, 10)), 0.0, [0.1, 0.36, 0.2]);
            }
        }
    });
    canvas.rect(w * 0.37, h * 0.28, w * 0.26, pool - h * 0.28, [0.42, 0.72, 0.92], 0.95);
    for i in 0..260 {
        let long = pool - h * 0.28;
        let y = h * 0.28 + (hash(i, 1) * long + time * h * (0.7 + hash(i, 2) * 0.6)).rem_euclid(long);
        let x = w * (0.375 + hash(i, 3) * 0.25);
        canvas.line((x, y), (x, (y + 20.0 + hash(i, 4) * 44.0).min(pool)), 0.8 + hash(i, 5) * 1.4, [0.95, 0.99, 1.0], 0.6);
    }
    for x in 0..(w * 0.26) as i32 {
        let x = w * 0.37 + x as f32;
        canvas.rect(x, h * 0.28 - 4.0 + (x * 0.09 + time * 7.0).sin() * 3.0, 1.0, 10.0, [0.95, 1.0, 1.0], 0.9);
    }
    canvas.rect(0.0, pool, w, h - pool, [0.1, 0.42, 0.58], 1.0);
    for i in 0..6 {
        let age = (time * 0.5 + i as f32 / 6.0).fract();
        for side in [-1.0, 1.0] {
            canvas.ellipse(w / 2.0 + side * age * w * 0.2, pool + 22.0 + age * 70.0, w * (0.06 + age * 0.09), 3.0 + age * 4.0, [0.75, 0.93, 1.0], (1.0 - age) * 0.6);
        }
    }
    for i in 0..60 {
        let age = (hash(i, 8) + time * 0.7).fract();
        let x = w * (0.36 + hash(i, 9) * 0.28) + (hash(i, 10) - 0.5) * age * 140.0;
        canvas.glow(x, pool + 6.0 - (age * PI).sin() * h * 0.1, 14.0 + age * 22.0, [0.96, 0.99, 1.0], 0.75 * (1.0 - age));
    }
    for i in 0..2 {
        let leap = (time / 4.0 + i as f32 * 0.5).fract() / 0.25;
        if leap < 1.0 {
            let side = i as f32 * 2.0 - 1.0;
            let x = w / 2.0 + side * w * (0.24 - leap * 0.09);
            let y = pool + 50.0 - (leap * PI).sin() * h * 0.2;
            canvas.ellipse(x, y, 20.0, 9.0, [1.0, 0.55, 0.25], 1.0);
            canvas.polygon(&[(x + side * 16.0, y), (x + side * 34.0, y - 11.0), (x + side * 34.0, y + 11.0)], [1.0, 0.45, 0.2], 1.0);
        }
    }
}

pub(crate) fn butterflies(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.45, 0.75, 1.0], [0.9, 0.95, 0.8]);
    let (w, h) = size(canvas);
    for i in 0..4 {
        cloudlet(canvas, (hash(i, 30) * w + time * 9.0).rem_euclid(w + 240.0) - 120.0, h * (0.1 + 0.18 * hash(i, 31)), 34.0, [1.0; 3]);
    }
    swell(canvas, |x| h * 0.74 + (x / 130.0).sin() * 18.0, [0.42, 0.7, 0.32], [0.6, 0.85, 0.35]);
    swell(canvas, |x| h * 0.86 - (x / 170.0).sin() * 14.0, [0.25, 0.55, 0.22], [0.5, 0.75, 0.3]);
    for i in 0..18 {
        let x = (i as f32 + hash(i, 1)) * w / 18.0;
        let sway = (time * 1.4 + i as f32).sin() * 9.0;
        let head = (x + sway, h * (0.73 + hash(i, 2) * 0.18));
        canvas.line((x, h), head, 2.5, [0.14, 0.42, 0.13], 1.0);
        canvas.ellipse(x + sway * 0.4 + 9.0, (h + head.1) / 2.0, 12.0, 5.0, [0.2, 0.55, 0.18], 1.0);
        let petal = rainbow(0.82 + hash(i, 3) * 0.32);
        for k in 0..7 {
            let (sin, cos) = (k as f32 / 7.0 * TAU + sway * 0.02).sin_cos();
            canvas.dot(head.0 + cos * 15.0, head.1 + sin * 15.0, 10.0, petal, 1.0);
        }
        canvas.sphere(head.0, head.1, 10.0, [1.0, 0.82, 0.15], (-1.0, -1.0));
    }
    for i in 0..8 {
        let p = i as f32 * 1.7;
        let x = w * (0.5 + 0.44 * (time * (0.13 + 0.012 * i as f32) + p).sin());
        let y = h * (0.42 + 0.28 * (time * (0.23 + 0.015 * i as f32) + p * 2.0).sin()) + (time * 5.0 + p).sin() * 10.0;
        let flap = 0.15 + 0.85 * (time * 9.0 + p).sin().abs();
        let colour = rainbow(i as f32 * 0.125);
        for side in [-1.0, 1.0] {
            let at = |out: f32, up: f32| (x + side * out * flap, y + up);
            let upper = [at(0.0, -6.0), at(22.0, -34.0), at(46.0, -30.0), at(42.0, -6.0), at(0.0, 4.0)];
            let lower = [at(0.0, 2.0), at(34.0, 6.0), at(28.0, 30.0), at(10.0, 26.0)];
            canvas.polygon(&upper, colour.map(|c| c * 0.35), 1.0);
            canvas.polygon(&upper.map(|p| (x + (p.0 - x) * 0.82, y - 8.0 + (p.1 - y + 8.0) * 0.76)), colour, 1.0);
            canvas.polygon(&lower, colour.map(|c| c * 0.35), 1.0);
            canvas.polygon(&lower.map(|p| (x + (p.0 - x) * 0.76, y + 14.0 + (p.1 - y - 14.0) * 0.7)), mix(colour, [1.0; 3], 0.35), 1.0);
            canvas.dot(x + side * 34.0 * flap, y - 22.0, 5.0 * flap, [1.0; 3], 1.0);
            canvas.line((x, y - 16.0), (x + side * 11.0, y - 34.0), 0.6, [0.12, 0.08, 0.05], 1.0);
            canvas.dot(x + side * 11.0, y - 34.0, 2.2, [0.12, 0.08, 0.05], 1.0);
        }
        canvas.line((x, y - 14.0), (x, y + 18.0), 3.5, [0.12, 0.08, 0.05], 1.0);
    }
}

pub(crate) fn flock(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.14, 0.1, 0.35], [1.0, 0.55, 0.3]);
    let (w, h) = size(canvas);
    canvas.glow(w * 0.5, h * 0.82, h * 0.42, [1.0, 0.75, 0.35], 1.0);
    canvas.dot(w * 0.5, h * 0.8, h * 0.11, [1.0, 0.86, 0.5], 1.0);
    for i in 0..6 {
        cloudlet(canvas, (hash(i, 30) * w + time * 10.0).rem_euclid(w + 300.0) - 150.0, h * (0.1 + 0.5 * hash(i, 31)), 44.0, [0.75, 0.32, 0.4]);
    }
    let lead = (w * (0.5 + 0.3 * (time * 0.27).sin()), h * (0.4 + 0.18 * (time * 0.41).sin()));
    let heading = if (time * 0.27).cos() > 0.0 { 1.0 } else { -1.0 };
    for i in 0..70 {
        // The flock swirls about the leader, tighter and looser by turns.
        let turn = time * (0.35 + 0.3 * hash(i, 1)) + hash(i, 2) * TAU;
        let far = (0.25 + hash(i, 3).sqrt()) * (0.85 + 0.25 * (time * 0.6).sin());
        let x = lead.0 + turn.cos() * far * w * 0.2;
        let y = lead.1 + (turn * 1.3).sin() * far * h * 0.2;
        bird(canvas, x, y, 9.0 + hash(i, 4) * 9.0, time * 9.0 + hash(i, 5) * TAU, [0.07, 0.03, 0.12]);
    }
    for i in 0..5 {
        let back = i as f32;
        bird(canvas, lead.0 + heading * (w * 0.24 - back * 26.0), lead.1 - h * 0.1 + back * back * 4.0, 16.0, time * 7.0 + back, [0.07, 0.03, 0.12]);
    }
    swell(canvas, |x| h * 0.86 - (x / 190.0).sin().abs() * h * 0.07, [0.08, 0.04, 0.12], [0.35, 0.16, 0.2]);
    for i in 0..22 {
        let x = (i as f32 + hash(i, 40)) * w / 22.0;
        pine(canvas, x, h * 0.98, h * (0.08 + 0.12 * hash(i, 41)), (time * 1.5 + x * 0.01).sin() * 4.0, [0.05, 0.02, 0.08]);
    }
}

pub(crate) fn forest(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.02, 0.05, 0.18], [0.1, 0.25, 0.34], y * 1.3));
        canvas.glow(w * 0.2, h * 0.2, h * 0.3, [0.7, 0.8, 1.0], 0.4);
        canvas.dot(w * 0.2, h * 0.2, h * 0.08, [0.96, 0.96, 0.86], 1.0);
        for (dx, dy, r) in [(-14.0, -8.0, 9.0), (12.0, 10.0, 12.0), (8.0, -18.0, 5.0)] {
            canvas.dot(w * 0.2 + dx, h * 0.2 + dy, r, [0.82, 0.83, 0.78], 1.0);
        }
    });
    stars(canvas, time, 90, 0.45);
    let shoot = (time / 7.0).fract() / 0.12;
    if shoot < 1.0 {
        let from = (w * (0.4 + 0.5 * hash((time / 7.0) as i32, 2)), h * 0.08);
        let at = |t: f32| (from.0 - t * w * 0.25, from.1 + t * h * 0.2);
        canvas.line(at((shoot - 0.25).max(0.0)), at(shoot), 1.2, [1.0; 3], 1.0 - shoot * 0.6);
    }
    for i in 0..3 {
        cloudlet(canvas, (w * 0.1 * i as f32 + time * (11.0 + i as f32 * 5.0)).rem_euclid(w + 300.0) - 150.0, h * (0.16 + 0.07 * i as f32), 40.0, [0.22, 0.3, 0.48]);
    }
    for layer in 0..3 {
        let k = layer as f32;
        let tone = [[0.08, 0.2, 0.25], [0.04, 0.12, 0.15], [0.01, 0.05, 0.07]][layer];
        let foot = h * (0.72 + 0.13 * k);
        for i in 0..18 {
            let x = (i as f32 + hash(i, layer as i32)) * w / 17.0;
            let sway = (time * 1.3 + x * 0.008).sin() * (2.0 + k * 3.0);
            pine(canvas, x, foot, h * (0.2 + 0.24 * hash(i, layer as i32 + 5)), sway, tone);
        }
        canvas.rect(0.0, foot - 4.0, w, h, tone, 1.0);
        for i in 0..7 {
            let x = (hash(i, 60 + layer as i32) * w + time * (14.0 - k * 9.0)).rem_euclid(w + 300.0) - 150.0;
            canvas.ellipse(x, foot - 8.0, 130.0, 12.0, [0.55, 0.7, 0.8], 0.09);
        }
    }
    for i in 0..80 {
        let x = hash(i, 11) * w + (time * 0.9 + i as f32).sin() * 55.0;
        let y = h * (0.52 + 0.45 * hash(i, 12)) + (time * 1.3 + i as f32 * 3.0).cos() * 30.0;
        let blink = (time * 2.2 + hash(i, 13) * TAU).sin().max(0.0);
        canvas.glow(x, y, 16.0, [0.8, 1.0, 0.3], blink);
        canvas.dot(x, y, 2.2, [1.0, 1.0, 0.7], blink);
    }
    // An owl crosses in front of the moon.
    let x = (time * 70.0).rem_euclid(w * 1.8) - w * 0.3;
    bird(canvas, x, h * 0.24 + (time * 1.1).sin() * 26.0, 30.0, time * 5.0, [0.02, 0.03, 0.08]);
    canvas.ellipse(x, h * 0.24 + (time * 1.1).sin() * 26.0 + 3.0, 9.0, 12.0, [0.02, 0.03, 0.08], 1.0);
}

pub(crate) fn jellyfish(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.03, 0.2, 0.38], [0.0, 0.02, 0.1]);
    let (w, h) = size(canvas);
    for i in 0..5 {
        let x = w * (0.1 + 0.2 * i as f32) + (time * 0.2 + i as f32).sin() * 50.0;
        // A shaft of light, wider and fainter as it goes down.
        for row in 0..h as i32 {
            let down = row as f32 / h;
            let half = 14.0 + down * 34.0;
            canvas.rect(x - down * 90.0 - half, row as f32, half * 2.0, 1.0, [0.3, 0.7, 0.9], 0.07 * (1.0 - down));
        }
    }
    for i in 0..7 {
        let pulse = (time * 2.0 + i as f32).sin();
        let big = 30.0 + hash(i, 1) * 36.0;
        let span = h + big * 8.0;
        let y = span - (hash(i, 2) * span + time * (18.0 + hash(i, 3) * 20.0) + pulse * 8.0).rem_euclid(span) - big * 3.0;
        let x = w * (0.08 + 0.14 * i as f32) + (time * 0.4 + i as f32 * 2.0).sin() * 40.0;
        let colour = rainbow(0.6 + hash(i, 4) * 0.4);
        let (wide, tall) = (big * (1.0 + pulse * 0.14), big * (0.75 - pulse * 0.12));
        for arm in -3..=3 {
            let mut last = (x + arm as f32 * wide * 0.27, y);
            for k in 1..10 {
                let k = k as f32;
                let next = (x + arm as f32 * wide * 0.27 + (time * 3.0 - k * 0.7 + arm as f32).sin() * k * 1.8, y + k * big * 0.25);
                canvas.line(last, next, 2.2 - k * 0.15, mix(colour, [1.0; 3], 0.35), 0.95 - k * 0.07);
                last = next;
            }
        }
        canvas.glow(x, y - tall * 0.4, big * 1.9, colour, 0.6);
        for row in 0..tall as i32 {
            let part = 1.0 - row as f32 / tall;
            let half = wide * (1.0 - part * part).sqrt();
            canvas.rect(x - half, y - tall * part, half * 2.0, 1.0, mix(colour, [1.0; 3], 0.15 + part * 0.6), 0.88);
        }
    }
    for i in 0..3 {
        let long = w + 300.0;
        let face = if i == 1 { -1.0 } else { 1.0 };
        for k in 0..9 {
            let x = (hash(i, 30) * long + time * face * (26.0 + i as f32 * 12.0) + hash(k, 31) * 110.0).rem_euclid(long) - 150.0;
            let y = h * (0.2 + 0.3 * i as f32) + hash(k, 32 + i) * 60.0 + (time * 2.0 + k as f32).sin() * 5.0;
            canvas.ellipse(x, y, 9.0, 4.0, [0.5, 0.85, 0.95], 0.8);
            canvas.polygon(&[(x - face * 7.0, y), (x - face * 16.0, y - 5.0), (x - face * 16.0, y + 5.0)], [0.5, 0.85, 0.95], 0.8);
        }
    }
    for i in 0..30 {
        let x = i as f32 * w / 29.0;
        let mut last = (x, h);
        for k in 1..8 {
            let next = (x + (time * 1.2 + i as f32 - k as f32 * 0.5).sin() * k as f32 * 3.0, h - k as f32 * (6.0 + hash(i, 33) * 9.0));
            canvas.line(last, next, 5.0 - k as f32 * 0.5, [0.05, 0.35, 0.3], 1.0);
            last = next;
        }
    }
    for i in 0..90 {
        let y = h - (hash(i, 8) * h + time * 12.0).rem_euclid(h);
        canvas.dot(hash(i, 9) * w, y, 0.6 + hash(i, 10), [0.6, 0.85, 1.0], 0.4);
    }
}

pub(crate) fn desert(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.28, 0.18, 0.55], [1.0, 0.68, 0.38]);
    let (w, h) = size(canvas);
    let sun = (time * 0.03 + 0.2).fract();
    let (sx, sy) = (w * (0.15 + 0.7 * sun), h * (0.45 - (sun * PI).sin() * 0.25));
    canvas.glow(sx, sy, h * 0.24, [1.0, 0.82, 0.4], 0.9);
    canvas.dot(sx, sy, h * 0.065, [1.0, 0.93, 0.7], 1.0);
    for (i, x) in [0.2, 0.34].into_iter().enumerate() {
        let (x, tall) = (w * x, h * (0.26 - 0.07 * i as f32));
        canvas.polygon(&[(x - tall * 1.2, h * 0.64), (x, h * 0.64 - tall), (x + tall * 0.2, h * 0.64)], [0.72, 0.4, 0.38], 1.0);
        canvas.polygon(&[(x, h * 0.64 - tall), (x + tall * 1.2, h * 0.64), (x + tall * 0.2, h * 0.64)], [0.48, 0.25, 0.34], 1.0);
    }
    let dune = |layer: f32, x: f32| {
        let along = x + time * (6.0 + layer * 18.0);
        h * (0.62 + 0.12 * layer) - (along / (170.0 - layer * 20.0)).sin() * h * 0.045 - (along / 67.0).sin() * 8.0
    };
    for layer in 0..3 {
        let k = layer as f32;
        swell(canvas, |x| dune(k, x), mix([0.75, 0.38, 0.3], [0.95, 0.68, 0.32], k / 2.0), [1.0, 0.85, 0.55]);
        if layer != 1 {
            continue;
        }
        for camel in 0..4 {
            let x = (time * 34.0 + camel as f32 * 190.0).rem_euclid(w + 500.0) - 250.0;
            let y = dune(k, x) - 56.0;
            let dark = [0.24, 0.1, 0.08];
            let gait = time * 4.0 + camel as f32;
            for (top, offset, tone) in [(-28.0, 0.0, 0.6), (24.0, 2.0, 0.6), (-18.0, PI, 1.0), (32.0, PI + 2.0, 1.0)] {
                let s = gait + offset;
                let foot = (x + top + s.cos() * 14.0, y + 56.0 - s.sin().max(0.0) * 9.0);
                limb(canvas, (x + top, y + 6.0), foot, 6.0, 3.5, dark.map(|c| c * tone));
            }
            let bob = (gait * 2.0).sin() * 2.0;
            canvas.ellipse(x, y + bob, 42.0, 19.0, dark, 1.0);
            canvas.ellipse(x - 4.0, y - 17.0 + bob, 19.0, 17.0, dark, 1.0);
            canvas.polygon(&[(x + 30.0, y - 4.0 + bob), (x + 52.0, y - 48.0 + bob), (x + 62.0, y - 46.0 + bob), (x + 44.0, y + 8.0 + bob)], dark, 1.0);
            canvas.ellipse(x + 66.0, y - 48.0 + bob, 15.0, 8.0, dark, 1.0);
            canvas.line((x - 40.0, y + bob), (x - 52.0, y + 20.0 + gait.sin() * 4.0), 1.8, dark, 1.0);
            canvas.rect(x - 18.0, y - 30.0 + bob, 28.0, 12.0, rainbow(camel as f32 * 0.27), 1.0);
        }
    }
    for i in 0..50 {
        let x = (hash(i, 9) * w + time * (120.0 + hash(i, 10) * 160.0)).rem_euclid(w);
        canvas.line((x, h * (0.7 + 0.3 * hash(i, 11))), (x + 14.0, h * (0.7 + 0.3 * hash(i, 11)) - 1.0), 0.6, [1.0, 0.9, 0.65], 0.5);
    }
    let x = w * 0.86;
    for (from, to, wide) in [((0.0, 0.0), (0.0, -150.0), 13.0), ((0.0, -70.0), (-34.0, -76.0), 8.0), ((-34.0, -76.0), (-34.0, -116.0), 8.0), ((0.0, -96.0), (32.0, -100.0), 8.0), ((32.0, -100.0), (32.0, -132.0), 8.0)] {
        canvas.line((x + from.0, h * 0.95 + from.1), (x + to.0, h * 0.95 + to.1), wide, [0.12, 0.38, 0.2], 1.0);
    }
}

pub(crate) fn lighthouse(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.02, 0.03, 0.13], [0.13, 0.16, 0.36]);
    let (w, h) = size(canvas);
    stars(canvas, time, 150, 0.6);
    let (x, lamp) = (w * 0.72, h * 0.3);
    let turn = (time * 0.9).sin();
    let toward = (time * 0.9).cos().max(0.0);
    for (spread, alpha) in [(0.34, 0.07), (0.2, 0.09), (0.08, 0.13)] {
        let end = x + turn * w * 0.95;
        let far = spread * h * turn.abs().max(0.15);
        canvas.polygon(&[(x, lamp - 6.0), (end, lamp + 30.0 - far), (end, lamp + 30.0 + far), (x, lamp + 6.0)], [1.0, 0.95, 0.7], alpha);
    }
    // A boat with its lamp, and the moon.
    canvas.glow(w * 0.14, h * 0.18, h * 0.16, [0.6, 0.7, 1.0], 0.4);
    canvas.dot(w * 0.14, h * 0.18, h * 0.05, [0.94, 0.94, 0.86], 1.0);
    let sail = (time * 24.0).rem_euclid(w + 200.0) - 100.0;
    let bob = (time * 1.8).sin() * 3.0;
    canvas.polygon(&[(sail - 34.0, h * 0.74 + bob), (sail + 34.0, h * 0.74 + bob), (sail + 22.0, h * 0.77 + bob), (sail - 22.0, h * 0.77 + bob)], [0.02, 0.02, 0.05], 1.0);
    canvas.polygon(&[(sail, h * 0.66 + bob), (sail + 26.0, h * 0.73 + bob), (sail, h * 0.73 + bob)], [0.5, 0.55, 0.7], 1.0);
    canvas.glow(sail - 20.0, h * 0.73 + bob, 16.0, [1.0, 0.75, 0.3], 1.0);
    for row in 0..(h * 0.42) as i32 {
        let part = row as f32 / (h * 0.42);
        let half = 18.0 + part * 20.0;
        let band = if (part * 5.0) as i32 % 2 == 0 { [0.9; 3] } else { [0.8, 0.15, 0.18] };
        let y = lamp + 14.0 + row as f32;
        canvas.rect(x - half, y, half * 2.0, 1.0, band, 1.0);
        canvas.rect(x + half * 0.3, y, half * 0.7, 1.0, [0.0; 3], 0.3);
    }
    canvas.rect(x - 24.0, lamp - 14.0, 48.0, 28.0, [0.15, 0.15, 0.2], 1.0);
    canvas.rect(x - 16.0, lamp - 11.0, 32.0, 22.0, [1.0, 0.9, 0.5], 1.0);
    canvas.ellipse(x, lamp - 15.0, 30.0, 9.0, [0.7, 0.12, 0.15], 1.0);
    canvas.glow(x, lamp, 50.0 + toward * 130.0, [1.0, 0.92, 0.6], 0.55 + toward * 0.4);
    canvas.ellipse(x, h * 0.76, w * 0.13, h * 0.08, [0.09, 0.08, 0.12], 1.0);
    for layer in 0..4 {
        let k = layer as f32;
        swell(
            canvas,
            |x| h * (0.77 + 0.06 * k) + (x / (60.0 + k * 25.0) + time * (1.0 + k * 0.3)).sin() * (3.0 + k * 3.0),
            mix([0.08, 0.14, 0.3], [0.01, 0.03, 0.1], k / 3.0),
            [0.5, 0.65, 0.85],
        );
    }
}

pub(crate) fn meadow(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|x, y| {
            let base = mix([0.3, 0.55, 0.95], [0.8, 0.92, 1.0], y * 1.3);
            let far = ((x - 0.5) * 1.78).hypot(y - 0.85);
            let band = (far - 0.55) / 0.2;
            if (0.0..1.0).contains(&band) && y < 0.75 {
                mix(base, rainbow(0.78 - band * 0.78), (band * PI).sin() * 0.6)
            } else {
                base
            }
        });
    });
    canvas.glow(w * 0.08, h * 0.1, h * 0.2, [1.0, 0.95, 0.6], 0.9);
    for k in 0..12 {
        let (sin, cos) = (k as f32 / 12.0 * TAU + time * 0.25).sin_cos();
        canvas.line((w * 0.08 + cos * 42.0, h * 0.1 + sin * 42.0), (w * 0.08 + cos * 62.0, h * 0.1 + sin * 62.0), 2.0, [1.0, 0.9, 0.35], 0.9);
    }
    canvas.dot(w * 0.08, h * 0.1, 32.0, [1.0, 0.92, 0.35], 1.0);
    for i in 0..5 {
        let x = (hash(i, 1) * w * 1.4 + time * (14.0 + hash(i, 2) * 18.0)).rem_euclid(w * 1.4) - w * 0.2;
        cloudlet(canvas, x, h * (0.12 + 0.24 * hash(i, 3)), 44.0, [1.0; 3]);
    }
    swell(canvas, |x| h * 0.66 - (x / 230.0).sin() * h * 0.06, [0.45, 0.72, 0.3], [0.65, 0.85, 0.35]);
    // A windmill on the far hill.
    let mill = (w * 0.76, h * 0.45);
    canvas.polygon(&[(mill.0 - 12.0, mill.1), (mill.0 + 12.0, mill.1), (mill.0 + 26.0, h * 0.66), (mill.0 - 26.0, h * 0.66)], [0.92, 0.9, 0.84], 1.0);
    for k in 0..4 {
        let (sin, cos) = (k as f32 / 4.0 * TAU + time * 1.1).sin_cos();
        let at = |far: f32, side: f32| (mill.0 + cos * far - sin * side, mill.1 + sin * far + cos * side);
        canvas.polygon(&[at(10.0, 0.0), at(84.0, 0.0), at(84.0, 17.0), at(24.0, 17.0)], [0.55, 0.3, 0.2], 1.0);
    }
    canvas.dot(mill.0, mill.1, 7.0, [0.3, 0.2, 0.15], 1.0);
    swell(canvas, |x| h * 0.78 + (x / 180.0).sin() * h * 0.04, [0.27, 0.58, 0.2], [0.45, 0.75, 0.25]);
    for i in 0..420 {
        let x = hash(i, 5) * w;
        let y = h * (0.8 + 0.2 * hash(i, 6));
        // Gusts run across the grass.
        let sway = (time * 2.4 - x * 0.012).sin() * 13.0 + (time * 3.7 + x).sin() * 3.0;
        canvas.line((x, y), (x + sway, y - 16.0 - hash(i, 7) * 22.0), 0.9, [0.18, 0.46, 0.1], 1.0);
        if i % 6 == 0 {
            canvas.dot(x + sway, y - 34.0, 6.5, rainbow(hash(i, 8)), 1.0);
            canvas.dot(x + sway, y - 34.0, 2.5, [1.0, 0.95, 0.4], 1.0);
        }
    }
    for i in 0..5 {
        let p = i as f32 * 2.1;
        let x = w * (0.5 + 0.45 * (time * 0.2 + p).sin());
        let y = h * (0.72 + 0.12 * (time * 0.57 + p).sin()) + (time * 7.0 + p).sin() * 7.0;
        let flap = (time * 14.0 + p).sin().abs() * 11.0 + 2.0;
        for side in [-1.0, 1.0] {
            canvas.ellipse(x + side * flap, y - 4.0, flap, 9.0, rainbow(i as f32 * 0.21), 0.95);
        }
        canvas.line((x, y - 7.0), (x, y + 7.0), 1.8, [0.1; 3], 1.0);
    }
}
