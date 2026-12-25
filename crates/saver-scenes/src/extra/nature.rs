//! More outdoor scenes.

use crate::anim::{cloudlet, keys, size, sky, smooth};
use crate::art::{mix, Backdrop};
use crate::draw::{rainbow, Rgb};
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

fn stars(canvas: &mut Canvas, time: f32, many: i32, depth: f32) {
    let (w, h) = size(canvas);
    for i in 0..many {
        let twinkle = 0.55 + 0.4 * (time * (1.0 + hash(i, 3)) + i as f32).sin();
        canvas.dot(hash(i, 1) * w, hash(i, 2) * h * depth, 0.9, [0.9, 0.93, 1.0], twinkle);
    }
}

/// A hill line filled down to the bottom of the picture.
fn land(canvas: &mut Canvas, level: f32, rise: f32, phase: f32, colour: Rgb) {
    let (w, h) = size(canvas);
    let mut x = 0.0;
    while x < w {
        let y = h * (level - rise * ((x / h * 2.3 + phase).sin() * 0.6 + (x / h * 5.1 + phase * 2.0).sin() * 0.4));
        canvas.rect(x, y, 4.0, h - y, colour, 1.0);
        x += 4.0;
    }
}

pub(crate) fn blossom(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.55, 0.75, 0.98], [0.98, 0.87, 0.9]);
    let (w, h) = size(canvas);
    land(canvas, 0.9, 0.04, 1.0, [0.35, 0.6, 0.3]);
    let sway = (time * 0.6).sin() * h * 0.006;
    let trunk = w * 0.22;
    canvas.polygon(&[(trunk - h * 0.04, h * 0.92), (trunk - h * 0.012, h * 0.45), (trunk + h * 0.02, h * 0.45), (trunk + h * 0.045, h * 0.92)], [0.3, 0.18, 0.14], 1.0);
    for (dx, dy) in [(-0.22, 0.3), (0.26, 0.26), (-0.08, 0.18), (0.11, 0.17)] {
        canvas.line((trunk, h * 0.55), (trunk + dx * h + sway, dy * h), 5.0, [0.3, 0.18, 0.14], 1.0);
    }
    for i in 0..420 {
        let (angle, out) = (hash(i, 1) * TAU, hash(i, 2).sqrt());
        let x = trunk + angle.cos() * out * h * 0.36 + sway * (1.0 + hash(i, 3));
        let y = h * 0.28 + angle.sin() * out * h * 0.2;
        canvas.dot(x, y, 4.0 + hash(i, 4) * 6.0, mix([0.95, 0.55, 0.7], [1.0, 0.85, 0.9], hash(i, 5)), 0.9);
    }
    for i in 0..90 {
        let fall = (hash(i, 6) + time * (0.04 + 0.04 * hash(i, 7))).fract();
        let x = (hash(i, 8) * w + time * h * 0.06 + (time * 2.0 + i as f32).sin() * h * 0.025).rem_euclid(w);
        let flip = (time * 3.0 + i as f32).sin().abs();
        canvas.ellipse(x, h * (0.1 + fall * 0.82), 5.0, 1.5 + 2.5 * flip, [1.0, 0.68, 0.8], 0.95);
    }
}

pub(crate) fn campfire(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.01, 0.02, 0.09], [0.07, 0.06, 0.14]);
    let (w, h) = size(canvas);
    stars(canvas, time, 140, 0.6);
    land(canvas, 0.82, 0.03, 0.4, [0.05, 0.07, 0.05]);
    let (x, base) = (w / 2.0, h * 0.84);
    let flicker = 0.85 + 0.1 * (time * 11.0).sin() + 0.05 * (time * 23.0).sin();
    canvas.glow(x, base - h * 0.08, h * 0.5 * flicker, [1.0, 0.45, 0.1], 0.6);
    for (wide, tall, colour) in [(0.11, 0.34, [0.9, 0.2, 0.05]), (0.075, 0.25, [1.0, 0.55, 0.05]), (0.04, 0.15, [1.0, 0.92, 0.4])] {
        for tongue in -1..=1 {
            let k = tongue as f32;
            let tall = h * tall * (1.0 - k.abs() * 0.35) * (0.85 + 0.15 * (time * 7.0 + k * 2.0 + wide * 40.0).sin());
            let at = x + k * h * wide * 0.7;
            let tip = at + (time * 5.0 + k * 3.0).sin() * h * 0.02;
            canvas.polygon(&[(at - h * wide * 0.6, base), (at - h * wide * 0.4, base - tall * 0.4), (tip, base - tall), (at + h * wide * 0.4, base - tall * 0.45), (at + h * wide * 0.6, base)], colour, 0.9);
        }
    }
    for side in [-1.0, 1.0] {
        canvas.line((x - side * h * 0.14, base + h * 0.03), (x + side * h * 0.14, base - h * 0.015), h * 0.018, [0.28, 0.16, 0.08], 1.0);
    }
    for i in 0..30 {
        let age = (hash(i, 1) + time * (0.25 + 0.2 * hash(i, 2))).fract();
        let drift = (hash(i, 3) - 0.5) * h * 0.3 * age + (time * 3.0 + i as f32).sin() * h * 0.012;
        canvas.dot(x + drift, base - h * 0.15 - age * h * 0.45, 2.0, [1.0, 0.7, 0.2], 1.0 - age);
    }
}

pub(crate) fn hot_air(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.3, 0.55, 0.92], [0.99, 0.82, 0.65]);
    let (w, h) = size(canvas);
    for i in 0..5 {
        let x = (hash(i, 1) * w + time * h * 0.02 * (1.0 + hash(i, 2))).rem_euclid(w + h * 0.3) - h * 0.15;
        cloudlet(canvas, x, h * (0.1 + 0.4 * hash(i, 3)), h * 0.045, [1.0; 3]);
    }
    for i in 0..6 {
        let big = h * (0.05 + 0.06 * hash(i, 4));
        let x = (hash(i, 5) * w + time * big * 0.18).rem_euclid(w + big * 4.0) - big * 2.0;
        let y = h * (0.18 + 0.42 * hash(i, 6)) + (time * 0.4 + i as f32).sin() * h * 0.03;
        let colour = rainbow(i as f32 / 6.0);
        canvas.polygon(&[(x - big * 0.75, y + big * 0.55), (x + big * 0.75, y + big * 0.55), (x + big * 0.22, y + big * 1.4), (x - big * 0.22, y + big * 1.4)], colour, 1.0);
        canvas.sphere_with(x, y, big, (-1.0, -1.0), |dx, _| if ((dx.clamp(-1.0, 1.0).asin() / PI + 0.5) * 7.0) as i32 % 2 == 0 { colour } else { [1.0, 0.93, 0.8] });
        for side in [-0.2, 0.2] {
            canvas.line((x + big * side, y + big * 1.4), (x + big * side * 0.7, y + big * 1.75), 0.8, [0.2, 0.15, 0.1], 1.0);
        }
        canvas.rect(x - big * 0.2, y + big * 1.75, big * 0.4, big * 0.3, [0.45, 0.28, 0.14], 1.0);
    }
    land(canvas, 0.86, 0.05, 2.0, [0.3, 0.5, 0.35]);
    land(canvas, 0.93, 0.04, 4.5, [0.2, 0.38, 0.25]);
}

pub(crate) fn duck_pond(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.55, 0.8, 0.98], [0.85, 0.94, 0.98]);
    let (w, h) = size(canvas);
    land(canvas, 0.38, 0.05, 1.5, [0.4, 0.65, 0.35]);
    canvas.rect(0.0, h * 0.44, w, h * 0.56, [0.22, 0.45, 0.62], 1.0);
    for i in 0..60 {
        let y = h * (0.46 + 0.52 * hash(i, 1));
        let x = (hash(i, 2) * w + (time * 0.5 + i as f32).sin() * 20.0).rem_euclid(w);
        canvas.rect(x, y, 14.0 + 22.0 * hash(i, 3), 2.0, [0.55, 0.75, 0.88], 0.6);
    }
    for n in 0..5 {
        // A mother and, behind, four ducklings on the same path.
        let big = h * if n == 0 { 0.05 } else { 0.027 };
        let lag = if n == 0 { 0.0 } else { 0.4 + n as f32 * 1.5 };
        let phase = (time - lag) * 0.22;
        let x = w * 0.5 + phase.sin() * w * 0.36;
        let facing = if phase.cos() >= 0.0 { 1.0 } else { -1.0 };
        let y = h * 0.7 + phase.cos() * h * 0.17 + (time * 3.0 + n as f32).sin() * 2.0;
        let body = if n == 0 { [0.97, 0.96, 0.92] } else { [1.0, 0.85, 0.2] };
        canvas.ellipse(x, y + big * 0.75, big * 1.4, big * 0.18, [0.6, 0.8, 0.92], 0.6);
        canvas.ellipse(x, y, big * 1.3, big * 0.7, body, 1.0);
        canvas.polygon(&[(x - facing * big * 0.9, y - big * 0.3), (x - facing * big * 1.7, y - big * 0.75), (x - facing * big * 1.0, y + big * 0.1)], body, 1.0);
        canvas.dot(x + facing * big * 0.95, y - big * 0.75, big * 0.5, body, 1.0);
        canvas.polygon(&[(x + facing * big * 1.35, y - big * 0.85), (x + facing * big * 1.95, y - big * 0.65), (x + facing * big * 1.35, y - big * 0.5)], [1.0, 0.55, 0.05], 1.0);
        canvas.dot(x + facing * big * 1.1, y - big * 0.88, big * 0.09, [0.05; 3], 1.0);
    }
    for i in 0..7 {
        let (x, y) = (w * hash(i, 8), h * (0.82 + 0.15 * hash(i, 9)));
        canvas.ellipse(x, y, h * 0.04, h * 0.013, [0.2, 0.55, 0.25], 1.0);
        if i % 3 == 0 {
            canvas.dot(x, y - h * 0.01, h * 0.012, [1.0, 0.7, 0.8], 1.0);
        }
    }
}

/// Half the whale's height above and below its backbone, from nose (0) to
/// the root of the flukes (1), in lengths.
fn girth(s: f32) -> (f32, f32) {
    let [up, down] = keys(s, &[
        (0.0, [0.008, 0.012]),
        (0.05, [0.036, 0.05]),
        (0.14, [0.058, 0.092]),
        (0.26, [0.083, 0.122]),
        (0.4, [0.102, 0.124]),
        (0.55, [0.092, 0.092]),
        (0.66, [0.072, 0.064]),
        (0.8, [0.043, 0.036]),
        (0.91, [0.024, 0.022]),
        (1.0, [0.016, 0.015]),
    ]);
    (up, down)
}

/// A humpback `long` from nose to tail, its middle at (x, y), heading right.
fn humpback(canvas: &mut Canvas, x: f32, y: f32, long: f32, beat: f32) {
    let skin = [0.13, 0.23, 0.36];
    let pale = [0.66, 0.76, 0.82];
    // The swimming wave grows towards the tail.
    let spine = |s: f32| {
        let wave = (beat - s * 3.2).sin() * (0.008 + 0.085 * s * s);
        (x + long * (0.5 - s), y + long * wave)
    };
    // A long flipper, swung from its root, knobbed along the front.
    let flipper = |canvas: &mut Canvas, s: f32, swing: f32, size: f32, top: Rgb, edge: Rgb| {
        let root = spine(s);
        let root = (root.0, root.1 + girth(s).1 * long * 0.55);
        let at = |far: f32| {
            let a = swing + far * far * 0.55;
            (root.0 - a.cos() * far * long * size, root.1 + a.sin() * far * long * size)
        };
        let mut front = Vec::new();
        let mut rear = Vec::new();
        for i in 0..=14 {
            let far = i as f32 / 14.0;
            let (p, q) = (at(far), at(far + 0.04));
            let (dx, dy) = (q.0 - p.0, q.1 - p.1);
            let len = dx.hypot(dy).max(0.001);
            let (nx, ny) = (dy / len, -dx / len);
            let wide = long * 0.038 * ((far * 2.6 + 0.45).min(PI - 0.02)).sin().max(0.05) * (1.0 - far * 0.35);
            let knob = 1.0 + 0.18 * (far * 40.0).sin().max(0.0) * (1.0 - far);
            front.push((p.0 + nx * wide * knob, p.1 + ny * wide * knob));
            rear.push((p.0 - nx * wide * 0.8, p.1 - ny * wide * 0.8));
        }
        let outline: Vec<_> = front.iter().chain(rear.iter().rev()).copied().collect();
        canvas.polygon(&outline, top, 1.0);
        for pair in front.windows(2) {
            canvas.line(pair[0], pair[1], long * 0.004, edge, 0.9);
        }
    };
    let paddle = (beat * 0.55).sin();
    flipper(canvas, 0.31, 0.62 + 0.28 * paddle, 0.25, [0.07, 0.14, 0.25], [0.22, 0.34, 0.46]);

    // The flukes lag behind the stroke of the tail.
    let root = spine(0.985);
    let before = spine(0.9);
    let tilt = (root.1 - before.1).atan2(before.0 - root.0) - 0.45 * (beat - 4.4).cos();
    let (sin, cos) = tilt.sin_cos();
    let fluke = |back: f32, side: f32| (root.0 - long * (back * cos + side * sin * 0.4), root.1 + long * (back * sin + side * cos));
    let shape = [(-0.02, -0.014), (0.05, -0.05), (0.1, -0.11), (0.175, -0.15), (0.13, -0.085), (0.14, -0.045), (0.105, 0.0), (0.14, 0.045), (0.13, 0.085), (0.175, 0.15), (0.1, 0.11), (0.05, 0.05), (-0.02, 0.014)];
    let outline: Vec<_> = shape.iter().map(|&(b, s)| fluke(b, s)).collect();
    canvas.polygon(&outline, skin, 1.0);
    let underside: Vec<_> = [(0.04, 0.02), (0.1, 0.08), (0.15, 0.125), (0.115, 0.06), (0.095, 0.015)].iter().map(|&(b, s)| fluke(b, s)).collect();
    canvas.polygon(&underside, pale, 0.45);

    // The body, column by column, darker above and pale beneath.
    let (nose, tail) = (spine(0.0).0, spine(1.0).0);
    for column in tail.floor() as i32..=nose.ceil() as i32 {
        if column < 0 || column >= canvas.width as i32 {
            continue;
        }
        let s = ((nose - column as f32) / long).clamp(0.0, 1.0);
        let middle = spine(s).1;
        let (up, down) = girth(s);
        let (top, bottom) = (middle - up * long, middle + down * long);
        // Where the pale throat and belly begin.
        let line = 0.66 - 0.16 * (1.0 - s * 2.0).max(0.0) + 0.3 * smooth((s - 0.5) * 3.0);
        for row in top.floor() as i32..=bottom.ceil() as i32 {
            let py = row as f32;
            let cover = (py - top + 0.5).min(bottom - py + 0.5).clamp(0.0, 1.0);
            if cover <= 0.0 {
                continue;
            }
            let v = (py - top) / (bottom - top).max(1.0);
            let belly = smooth((v - line) / 0.1);
            // Light from above, and ripples of it moving over the back.
            let ripple = ((column as f32 * 0.07 + beat * 1.3).sin() * (column as f32 * 0.043 - beat + py * 0.09).sin()).max(0.0);
            let lit = (1.0 - v * 2.6).max(0.0);
            let colour = mix(skin, pale, belly);
            let shine = lit * (0.16 + 0.2 * ripple);
            let shade = 1.0 - 0.35 * smooth((v - 0.75) / 0.25);
            canvas.blend(column, row, [(colour[0] + shine * 0.6) * shade, (colour[1] + shine) * shade, (colour[2] + shine) * shade], cover);
        }
    }
    let flank = |s: f32, v: f32| {
        let (up, down) = girth(s);
        let p = spine(s);
        (p.0, p.1 - up * long + (up + down) * long * v)
    };
    let mut curve = |from: f32, to: f32, v: &dyn Fn(f32) -> f32, wide: f32, colour: Rgb, alpha: f32| {
        let mut last = flank(from, v(from));
        for i in 1..=24 {
            let s = from + (to - from) * i as f32 / 24.0;
            let next = flank(s, v(s));
            canvas.line(last, next, wide, colour, alpha);
            last = next;
        }
    };
    // Grooves of the throat, and the long line of the mouth.
    for k in 0..6 {
        let level = 0.6 + k as f32 * 0.065;
        curve(0.03 + k as f32 * 0.006, 0.47 - k as f32 * 0.025, &|s| level + 0.1 * smooth((s - 0.05) * 2.5) - 0.08, long * 0.0014, [0.24, 0.36, 0.5], 0.8);
    }
    curve(0.005, 0.245, &|s| 0.45 + 0.19 * smooth(s / 0.245), long * 0.0032, [0.03, 0.07, 0.14], 1.0);
    // Knobs along the head.
    for k in 0..11 {
        let s = 0.02 + k as f32 * 0.018;
        let p = flank(s, if k % 2 == 0 { 0.05 } else { 0.24 });
        canvas.dot(p.0, p.1, long * 0.0052, [0.2, 0.33, 0.47], 1.0);
        canvas.dot(p.0 - long * 0.0015, p.1 - long * 0.0015, long * 0.002, [0.55, 0.72, 0.82], 0.9);
    }
    // The small hump and fin of the back.
    let (a, b, c) = (flank(0.62, 0.04), flank(0.69, 0.04), flank(0.695, 0.0));
    canvas.polygon(&[a, (c.0 - long * 0.012, c.1 - long * 0.028), b], skin, 1.0);
    let eye = flank(0.235, 0.57);
    canvas.dot(eye.0, eye.1, long * 0.0115, [0.3, 0.45, 0.58], 1.0);
    canvas.dot(eye.0, eye.1, long * 0.007, [0.01; 3], 1.0);
    canvas.dot(eye.0 + long * 0.002, eye.1 - long * 0.002, long * 0.0022, [0.95; 3], 1.0);
    flipper(canvas, 0.34, 0.95 + 0.34 * paddle, 0.3, [0.2, 0.33, 0.47], [0.82, 0.9, 0.94]);
}

pub(crate) fn whale(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.07, 0.42, 0.62], [0.0, 0.03, 0.1]);
    let (w, h) = size(canvas);
    // Shafts of light swaying down from the surface.
    for i in 0..9 {
        let x = w * (i as f32 + 0.3) / 9.0 + (time * 0.25 + i as f32 * 2.0).sin() * w * 0.05;
        let wide = h * (0.014 + 0.035 * hash(i, 5));
        let shine = 0.55 + 0.45 * (time * 0.6 + i as f32 * 1.7).sin();
        for (spread, alpha) in [(1.0, 0.035), (0.55, 0.035), (0.2, 0.03)] {
            canvas.polygon(&[(x - wide * spread, 0.0), (x + wide * spread, 0.0), (x + h * 0.25 + wide * spread * 3.3, h), (x + h * 0.25 - wide * spread * 3.3, h)], [0.6, 0.9, 1.0], alpha * shine);
        }
    }
    // Motes hanging in the water.
    for i in 0..110 {
        let depth = hash(i, 8);
        let mx = (hash(i, 6) * w - time * (2.0 + 9.0 * depth)).rem_euclid(w);
        let my = hash(i, 7) * h + (time * 0.5 + i as f32).sin() * 5.0;
        canvas.dot(mx, my, 0.6 + depth * 1.4, [0.65, 0.85, 0.95], 0.15 + 0.3 * depth);
    }
    // A shoal far off.
    for i in 0..34 {
        let fx = (w * 1.2 - time * h * 0.035 + hash(i, 11) * h * 0.4).rem_euclid(w * 1.4) - w * 0.2;
        let fy = h * (0.18 + 0.14 * hash(i, 12)) + (time * 1.7 + i as f32).sin() * 4.0;
        let wag = (time * 9.0 + i as f32).sin() * 1.5;
        canvas.ellipse(fx, fy, 6.0, 2.2, [0.02, 0.2, 0.33], 0.8);
        canvas.line((fx + 5.0, fy), (fx + 10.0, fy + wag), 1.0, [0.02, 0.2, 0.33], 0.8);
    }
    let long = (h * 1.05).min(w * 0.82);
    let span = w + long * 1.3;
    let swum = (f64::from(time) * f64::from(h * 0.055) + f64::from(span * 0.55)).rem_euclid(f64::from(span)) as f32;
    let x = swum - long * 0.65;
    let y = h * 0.52 + (time * 0.23).sin() * h * 0.07;
    let beat = time * 1.25;
    canvas.glow(x, y, long * 0.55, [0.0, 0.1, 0.22], 0.5);
    humpback(canvas, x, y, long, beat);
    // Bubbles let go from the blowhole, and others rising from below.
    for i in 0..26 {
        let age = (hash(i, 21) + time * 0.22).fract().abs();
        let bx = x + long * 0.3 - age * long * 0.45 + (time * 3.0 + i as f32).sin() * (3.0 + age * 14.0);
        let by = y - long * 0.075 - age * h * (0.45 + 0.2 * hash(i, 22));
        let r = 1.2 + 4.0 * hash(i, 23) * (0.4 + age);
        canvas.dot(bx, by, r, [0.65, 0.88, 1.0], (1.0 - age) * 0.4);
        canvas.dot(bx - r * 0.3, by - r * 0.3, r * 0.3, [1.0; 3], (1.0 - age) * 0.8);
    }
    for i in 0..30 {
        let age = (hash(i, 1) + time * (0.04 + 0.07 * hash(i, 2))).fract().abs();
        canvas.dot(hash(i, 3) * w + (time + i as f32).sin() * 6.0, h * (1.0 - age), 1.0 + 2.5 * hash(i, 4), [0.7, 0.9, 1.0], 0.35);
    }
}

pub(crate) fn dandelion(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.45, 0.68, 0.95], [0.92, 0.95, 0.85]);
    let (w, h) = size(canvas);
    land(canvas, 0.9, 0.03, 0.8, [0.38, 0.62, 0.28]);
    let gust = (time * 0.7).sin() * h * 0.015;
    let head = (w * 0.24 + gust, h * 0.45);
    canvas.line((w * 0.23, h * 0.94), head, 3.0, [0.35, 0.55, 0.22], 1.0);
    let seed = |canvas: &mut Canvas, x: f32, y: f32, angle: f32| {
        let top = (x + angle.cos() * h * 0.03, y + angle.sin() * h * 0.03);
        canvas.line((x, y), top, 0.7, [0.45, 0.4, 0.3], 0.9);
        for k in -3..=3 {
            let a = angle + k as f32 * 0.4;
            canvas.line(top, (top.0 + a.cos() * h * 0.022, top.1 + a.sin() * h * 0.022), 0.6, [1.0; 3], 0.95);
        }
    };
    for i in 0..34 {
        let angle = i as f32 / 34.0 * TAU;
        seed(canvas, head.0 + angle.cos() * h * 0.045, head.1 + angle.sin() * h * 0.045, angle);
    }
    canvas.dot(head.0, head.1, h * 0.02, [0.55, 0.45, 0.25], 1.0);
    for i in 0..26 {
        let age = (hash(i, 1) + time * 0.06).fract();
        let x = head.0 + age * w * 0.85 + (time * 1.3 + i as f32).sin() * h * 0.03;
        let y = head.1 - age * h * (0.05 + 0.4 * hash(i, 2)) + (age * 9.0 + i as f32).sin() * h * 0.04;
        seed(canvas, x, y, -TAU / 4.0 + (time + i as f32).sin() * 0.35);
    }
}

pub(crate) fn windmills(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.25, 0.4, 0.75], [1.0, 0.75, 0.55]);
    let (w, h) = size(canvas);
    canvas.glow(w * 0.75, h * 0.62, h * 0.3, [1.0, 0.85, 0.5], 1.0);
    land(canvas, 0.74, 0.06, 0.2, [0.25, 0.3, 0.35]);
    for (place, ground, tall) in [(0.18, 0.78, 0.45), (0.45, 0.72, 0.3), (0.68, 0.8, 0.52), (0.88, 0.73, 0.28)] {
        let (x, top) = (w * place, h * (ground - tall));
        canvas.polygon(&[(x - h * tall * 0.03, h * ground), (x - 2.0, top), (x + 2.0, top), (x + h * tall * 0.03, h * ground)], [0.93, 0.94, 0.96], 1.0);
        for blade in 0..3 {
            let a = time * (0.9 + place) + blade as f32 * TAU / 3.0;
            let (dx, dy) = (a.cos() * h * tall * 0.5, a.sin() * h * tall * 0.5);
            canvas.polygon(&[(x, top), (x + dx * 0.25 - dy * 0.07, top + dy * 0.25 + dx * 0.07), (x + dx, top + dy)], [0.97, 0.97, 0.98], 1.0);
        }
        canvas.dot(x, top, h * tall * 0.022, [0.6, 0.62, 0.68], 1.0);
    }
    land(canvas, 0.88, 0.04, 3.0, [0.16, 0.24, 0.18]);
}

pub(crate) fn comet(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.0, 0.01, 0.06], [0.06, 0.08, 0.18]);
    let (w, h) = size(canvas);
    stars(canvas, time, 320, 0.95);
    // A faint band of the galaxy.
    for i in 0..700 {
        let u = hash(i, 71);
        let y = h * (0.75 - 0.6 * u) + (hash(i, 72) - 0.5) * (hash(i, 73) - 0.5) * h * 0.55;
        canvas.dot(u * w, y, 1.0, [0.7, 0.75, 1.0], 0.28);
    }
    canvas.glow(0.0, h, h * 0.55, [1.0, 0.55, 0.25], 0.55);
    // The tail always points away from the sun, low on the left.
    let along = (time / 40.0 + 0.3).fract();
    let head = (w * (0.15 + 0.75 * along), h * (0.45 - 0.9 * along * (1.0 - along)));
    let away = {
        let (dx, dy) = (head.0 - w * 0.0, head.1 - h * 1.1);
        let long = dx.hypot(dy).max(1.0);
        (dx / long, dy / long)
    };
    for i in 0..220 {
        let out = (hash(i, 4) + time * 0.25).fract();
        let spread = (hash(i, 5) - 0.5) * out * h * 0.12;
        let x = head.0 + away.0 * out * h * 0.55 - away.1 * spread;
        let y = head.1 + away.1 * out * h * 0.55 + away.0 * spread;
        canvas.dot(x, y, 2.6 * (1.0 - out) + 0.6, mix([0.85, 0.95, 1.0], [0.25, 0.45, 0.9], out), (1.0 - out) * 0.8);
    }
    // A broad curved tail of dust and a thin straight one of gas.
    for i in 0..90 {
        let out = i as f32 / 90.0;
        let bent = out * out * h * 0.16;
        let dust = (head.0 + away.0 * out * h * 0.75 + away.1 * bent, head.1 + away.1 * out * h * 0.75 - away.0 * bent);
        canvas.glow(dust.0, dust.1, h * (0.02 + 0.055 * out), [1.0, 0.88, 0.65], (1.0 - out) * 0.16);
        let gas = (head.0 + away.0 * out * h * 0.95, head.1 + away.1 * out * h * 0.95);
        canvas.glow(gas.0, gas.1, h * (0.008 + 0.016 * out), [0.4, 0.65, 1.0], (1.0 - out) * 0.45);
    }
    canvas.glow(head.0, head.1, h * 0.13, [0.55, 0.95, 0.85], 0.8);
    canvas.glow(head.0, head.1, h * 0.05, [0.9, 1.0, 1.0], 1.0);
    canvas.dot(head.0, head.1, h * 0.016, [1.0; 3], 1.0);
    land(canvas, 0.86, 0.09, 1.1, [0.07, 0.09, 0.17]);
    land(canvas, 0.93, 0.06, 2.6, [0.015, 0.02, 0.045]);
    for i in 0..26 {
        let x = w * (0.55 + 0.4 * hash(i, 74));
        let twinkle = 0.7 + 0.3 * (time * 1.5 + i as f32).sin();
        canvas.rect(x, h * (0.94 + 0.05 * hash(i, 75)), 4.0, 4.0, [1.0, 0.8, 0.4], twinkle);
    }
}

/// A forked stroke of lightning from the cloud to the ground.
fn bolt(canvas: &mut Canvas, seed: i32, x: f32, from: f32, to: f32, strength: f32) {
    let h = canvas.height as f32;
    let mut last = (x, from);
    for k in 1..=14 {
        let next = (last.0 + (hash(seed, k) - 0.5) * h * 0.08, from + (to - from) * k as f32 / 14.0);
        canvas.line(last, next, 3.5, [0.6, 0.65, 1.0], strength * 0.25);
        canvas.line(last, next, 0.9, [1.0; 3], strength);
        if k % 4 == 2 {
            let mut twig = last;
            let way = if hash(seed, k + 40) < 0.5 { -1.0 } else { 1.0 };
            for j in 0..5 {
                let on = (twig.0 + way * h * 0.025 * hash(seed.wrapping_add(k), j), twig.1 + h * 0.03);
                canvas.line(twig, on, 0.6, [0.85, 0.88, 1.0], strength * 0.7);
                twig = on;
            }
        }
        last = next;
    }
}

pub(crate) fn tornado(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    let horizon = h * 0.76;
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| {
            if y < 0.5 {
                mix([0.07, 0.09, 0.12], [0.2, 0.26, 0.25], y * 2.0)
            } else {
                mix([0.2, 0.26, 0.25], [0.72, 0.62, 0.38], (y - 0.5) * 3.8)
            }
        });
    });
    // A stroke now and then, flickering twice.
    let spell = (time / 3.7).floor() as i32;
    let since = time.rem_euclid(3.7) - 0.4 - 2.0 * hash(spell, 31);
    let flash = if (0.0..0.45).contains(&since) && hash(spell, 32) < 0.8 {
        (1.0 - since / 0.45) * if (0.1..0.17).contains(&since) { 0.15 } else { 1.0 }
    } else {
        0.0
    };
    if flash > 0.0 {
        canvas.rect(0.0, 0.0, w, horizon, [0.75, 0.8, 1.0], flash * 0.3);
        bolt(canvas, spell, w * (0.08 + 0.84 * hash(spell, 33)), h * 0.16, horizon, flash);
    }
    // Where the funnel stands and how its middle snakes.
    let foot = w * 0.5 + w * 0.22 * (time * 0.14).sin();
    let head = w * 0.5 + w * 0.12 * (time * 0.14 + 0.6).sin();
    let middle = |up: f32| {
        foot + (head - foot) * up * up
            + ((up * 4.2 - time * 1.1).sin() * 0.045 + (up * 9.0 - time * 1.9).sin() * 0.012) * h * (up * PI).sin()
    };
    // Cloud layers, rolling; those nearest the funnel wheel round it.
    for i in 0..70 {
        let layer = hash(i, 2);
        let span = w + h * 0.4;
        let x = (hash(i, 1) * span + time * h * (0.012 + 0.025 * layer)).rem_euclid(span) - h * 0.2;
        let y = h * (0.01 + 0.17 * layer) + (time * 0.4 + i as f32).sin() * h * 0.006;
        let tone = mix([0.05, 0.06, 0.09], [0.2, 0.23, 0.26], layer);
        cloudlet(canvas, x, y, h * (0.075 - 0.025 * layer), mix(tone, [0.7, 0.74, 0.9], flash * 0.5 * layer));
    }
    for i in 0..46 {
        let a = hash(i, 41) * TAU + time * (0.5 + 0.3 * hash(i, 42));
        let out = hash(i, 43).sqrt() * h * 0.34;
        let tone = mix([0.07, 0.08, 0.11], [0.19, 0.2, 0.22], 0.5 + 0.5 * a.sin());
        cloudlet(canvas, head + a.cos() * out, h * 0.19 + a.sin() * out * 0.17, h * 0.045, tone);
    }
    // The ground, with furrows running to the horizon.
    canvas.rect(0.0, horizon, w, h - horizon, [0.19, 0.15, 0.09], 1.0);
    for i in -12..=12 {
        let top = w * 0.5 + i as f32 * h * 0.05;
        let bottom = w * 0.5 + i as f32 * h * 0.3;
        canvas.line((top, horizon), (bottom, h), 1.6, [0.3, 0.24, 0.13], 0.7);
    }
    canvas.rect(0.0, horizon, w, 3.0, [0.85, 0.72, 0.42], 0.6);
    // A farm, small against it.
    let farm = w * 0.14;
    canvas.rect(farm, horizon - h * 0.035, h * 0.07, h * 0.04, [0.05, 0.04, 0.05], 1.0);
    canvas.polygon(&[(farm - h * 0.008, horizon - h * 0.033), (farm + h * 0.035, horizon - h * 0.065), (farm + h * 0.078, horizon - h * 0.033)], [0.05, 0.04, 0.05], 1.0);
    canvas.rect(farm + h * 0.025, horizon - h * 0.022, h * 0.012, h * 0.012, [1.0, 0.8, 0.4], 1.0);
    for i in 0..14 {
        let x = w * 0.66 + i as f32 * h * 0.035;
        canvas.line((x, horizon + h * 0.02), (x, horizon - h * 0.012), 1.2, [0.06, 0.04, 0.03], 1.0);
    }
    canvas.line((w * 0.66, horizon), (w * 0.66 + h * 0.46, horizon), 0.6, [0.06, 0.04, 0.03], 1.0);

    let ground = horizon + h * 0.075;
    let top = h * 0.17;
    let radius = |up: f32| h * (0.022 + 0.055 * up + 0.17 * up.powi(4));
    // Flying wreckage: the far half now, the near half after the funnel.
    let wreckage = |canvas: &mut Canvas, near: bool| {
        for i in 0..170 {
            let up = (hash(i, 51) + time * (0.04 + 0.09 * hash(i, 52))).rem_euclid(1.0) * 0.72;
            let a = time * (3.4 - 2.0 * up) * (0.8 + 0.4 * hash(i, 53)) + hash(i, 54) * TAU;
            if (a.sin() > 0.0) != near {
                continue;
            }
            let out = radius(up) * (1.15 + 0.9 * hash(i, 55));
            let x = middle(up) + a.cos() * out;
            let y = ground - up * (ground - top) + a.sin() * out * 0.22;
            let fade = (up * 12.0).min((0.72 - up) * 6.0).clamp(0.0, 1.0);
            let tone = if near { [0.09, 0.07, 0.05] } else { [0.16, 0.15, 0.13] };
            if i % 9 == 0 {
                // A plank, turning over.
                let (s, c) = (time * 7.0 + i as f32).sin_cos();
                let long = h * 0.016;
                canvas.line((x - c * long, y - s * long), (x + c * long, y + s * long), 1.8, tone, fade);
            } else {
                canvas.dot(x, y, 1.0 + 2.6 * hash(i, 56), tone, fade * 0.85);
            }
        }
    };
    wreckage(canvas, false);
    for row in top as i32..ground as i32 {
        let up = (ground - row as f32) / (ground - top);
        let (c, r) = (middle(up), radius(up) * (1.0 + 0.06 * (up * 31.0 - time * 6.0).sin()));
        let thin = 0.96 - 0.3 * smooth((up - 0.8) / 0.2);
        for column in (c - r).floor() as i32..=(c + r).ceil() as i32 {
            if column < 0 || column >= canvas.width as i32 {
                continue;
            }
            let across = ((column as f32 - c) / r).clamp(-1.0, 1.0);
            // Bands wound round the funnel, turning.
            let round = across.asin() - time * 3.6;
            let twist = up * 26.0;
            let band = (round * 3.0 + twist).sin() * 0.55 + (round * 7.0 + twist * 1.9 - time * 2.0).sin() * 0.3 + (round * 13.0 - twist * 0.7).sin() * 0.15;
            let face = (1.0 - across * across).sqrt();
            let lit = (0.55 - across * 0.45) * (0.45 + 0.55 * face);
            let colour = mix([0.08, 0.085, 0.1], [0.55, 0.54, 0.5], lit + band * 0.16);
            let colour = mix(colour, [0.3, 0.22, 0.13], smooth((0.22 - up) / 0.22));
            let colour = mix(colour, [0.75, 0.78, 0.95], flash * 0.3);
            let edge = ((1.0 - across.abs()) * (3.0 + band * 1.6)).clamp(0.0, 1.0);
            canvas.blend(column, row, colour, edge * thin);
        }
    }
    for k in -2..=2 {
        let k = k as f32;
        cloudlet(canvas, head + k * h * 0.085, top - h * 0.008 * (2.0 - k.abs()), h * (0.075 - 0.01 * k.abs()), [0.13, 0.14, 0.17]);
    }
    wreckage(canvas, true);
    // Dust boiling up round the foot.
    for i in 0..90 {
        let age = (hash(i, 61) + time * (0.35 + 0.3 * hash(i, 62))).rem_euclid(1.0);
        let a = hash(i, 63) * TAU + time * 2.6;
        let out = h * (0.02 + 0.17 * age);
        let y = ground + a.sin() * out * 0.2 - age * h * 0.08 * hash(i, 64);
        let tone = mix([0.28, 0.2, 0.11], [0.62, 0.5, 0.31], 0.5 + 0.5 * a.sin());
        canvas.glow(foot + a.cos() * out, y, h * (0.018 + 0.035 * age), tone, (1.0 - age) * 0.75);
    }
    // Rain driven slantwise.
    for i in 0..150 {
        let fall = (hash(i, 71) * h + time * h * (1.1 + 0.5 * hash(i, 72))).rem_euclid(h);
        let x = (hash(i, 73) * w + fall * 0.35).rem_euclid(w);
        canvas.line((x, fall), (x + h * 0.012, fall + h * 0.034), 0.4, [0.7, 0.78, 0.85], 0.22);
    }
}

pub(crate) fn spider_web(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.03, 0.1, 0.12], [0.1, 0.22, 0.2]);
    let (w, h) = size(canvas);
    let (cx, cy) = (w / 2.0, h / 2.0);
    const SPOKES: i32 = 14;
    let breeze = |out: f32| (time * 0.9).sin() * out * out * h * 0.02;
    let node = |spoke: i32, out: f32| {
        let a = spoke as f32 / SPOKES as f32 * TAU + 0.12;
        (cx + a.cos() * out * h * 0.47 + breeze(out), cy + a.sin() * out * h * 0.47)
    };
    for spoke in 0..SPOKES {
        canvas.line((cx, cy), node(spoke, 1.0), 0.7, [0.85, 0.9, 0.95], 0.75);
    }
    for ring in 1..=11 {
        let out = ring as f32 / 12.0;
        for spoke in 0..SPOKES {
            let (a, b) = (node(spoke, out), node(spoke + 1, out));
            let sag = ((a.0 + b.0) / 2.0 + (cx - (a.0 + b.0) / 2.0) * 0.06, (a.1 + b.1) / 2.0 + (cy - (a.1 + b.1) / 2.0) * 0.06 + out * 3.0);
            canvas.line(a, sag, 0.6, [0.85, 0.9, 0.95], 0.65);
            canvas.line(sag, b, 0.6, [0.85, 0.9, 0.95], 0.65);
            // Dew that catches the light in turn.
            let shine = (time * 2.0 + (ring * 5 + spoke * 3) as f32).sin().max(0.0);
            canvas.glow(a.0, a.1, 7.0, [0.7, 0.95, 1.0], shine);
        }
    }
    // The spider walks out along a spoke and back.
    let spoke = (time / 8.0) as i32 * 5 % SPOKES;
    let out = (time / 8.0 * PI).sin().abs() * 0.75;
    let (x, y) = node(spoke, out);
    for leg in 0..8 {
        let side = if leg < 4 { -1.0 } else { 1.0 };
        let k = (leg % 4) as f32;
        let step = (time * 7.0 + k * 1.6).sin() * 3.0;
        let knee = (x + side * h * 0.03, y + (k - 1.5) * h * 0.018 - h * 0.012);
        canvas.line((x, y), knee, 1.4, [0.04; 3], 1.0);
        canvas.line(knee, (x + side * h * 0.045, y + (k - 1.5) * h * 0.028 + step), 1.1, [0.04; 3], 1.0);
    }
    canvas.dot(x, y + h * 0.012, h * 0.022, [0.05, 0.03, 0.03], 1.0);
    canvas.dot(x, y - h * 0.012, h * 0.013, [0.08, 0.05, 0.05], 1.0);
    canvas.dot(x, y + h * 0.016, h * 0.007, [0.9, 0.15, 0.1], 1.0);
}
