//! More games that play themselves. Each round follows from its number.

use crate::anim::{bone, caption, cloudlet, joint, keys, lerp, limb, size, sky, smooth, Athlete, SKIN};
use crate::art::{mix, Backdrop};
use crate::draw::rainbow;
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

const WHITE: [f32; 3] = [0.96; 3];
const GOLD: [f32; 3] = [1.0, 0.85, 0.35];

fn round(time: f32, long: f32) -> (i32, f32) {
    ((time / long) as i32, (time / long).fract())
}

fn ground(canvas: &mut Canvas, y: f32, colour: [f32; 3]) {
    let (w, h) = size(canvas);
    canvas.rect(0.0, y, w, h - y, colour, 1.0);
    canvas.rect(0.0, y, w, 4.0, [1.0; 3], 0.25);
}

/// A figure with its feet at (x, y). `step` goes round as it runs; with
/// `None` it stands.
fn person(canvas: &mut Canvas, x: f32, y: f32, tall: f32, step: Option<f32>, shirt: [f32; 3], hands: Option<[(f32, f32); 2]>) {
    let lean = if step.is_some() { tall * 0.07 } else { 0.0 };
    let bob = step.map_or(0.0, |s| (s * 2.0).sin().abs() * tall * 0.03);
    let hip = (x, y - tall * 0.42 - bob);
    let neck = (x + lean, y - tall * 0.74 - bob);
    let trousers = [0.16, 0.18, 0.32];
    for (side, dark) in [(1.0, 0.65), (-1.0, 1.0)] {
        let foot = match step {
            Some(s) => {
                let s = s + if side < 0.0 { PI } else { 0.0 };
                (x + s.cos() * tall * 0.24, y - s.sin().max(0.0) * tall * 0.16)
            }
            None => (x + side * tall * 0.1, y),
        };
        limb(canvas, hip, foot, tall * 0.07, tall * 0.035, trousers.map(|c| c * dark));
        canvas.line(foot, (foot.0 + tall * 0.07, foot.1), tall * 0.025, [0.08; 3], 1.0);
    }
    canvas.line(hip, neck, tall * 0.075, shirt, 1.0);
    let shoulder = (neck.0, neck.1 + tall * 0.05);
    for (k, side) in [(0, 1.0), (1, -1.0)] {
        let hand = hands.map_or_else(
            || {
                let swing = step.map_or(side * 0.35, |s| (s + if side > 0.0 { PI } else { 0.0 }).cos() * 1.1);
                (shoulder.0 + swing.sin() * tall * 0.26, shoulder.1 + swing.cos() * tall * 0.26)
            },
            |h| h[k],
        );
        limb(canvas, shoulder, hand, -tall * 0.05, tall * 0.028, shirt.map(|c| c * 0.8));
        canvas.dot(hand.0, hand.1, tall * 0.035, SKIN, 1.0);
    }
    let head = (neck.0 + lean * 0.4, neck.1 - tall * 0.13);
    canvas.sphere(head.0, head.1, tall * 0.115, SKIN, (-1.0, -1.0));
    canvas.ellipse(head.0 - tall * 0.02, head.1 - tall * 0.08, tall * 0.1, tall * 0.05, [0.2, 0.1, 0.05], 1.0);
    canvas.dot(head.0 + tall * 0.05, head.1 - tall * 0.01, tall * 0.016, [0.05; 3], 1.0);
}

fn target(canvas: &mut Canvas, x: f32, y: f32, radius: f32) {
    for (i, colour) in [WHITE, [0.1; 3], [0.2, 0.55, 0.95], [0.92, 0.2, 0.2], GOLD].into_iter().enumerate() {
        canvas.dot(x, y, radius * (1.0 - i as f32 * 0.2), colour, 1.0);
    }
}

pub(crate) fn archery(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.2, 0.45, 0.8], [0.75, 0.85, 0.95]);
    let (w, h) = size(canvas);
    for i in 0..4 {
        cloudlet(canvas, (hash(i, 40) * w + time * 14.0).rem_euclid(w + 200.0) - 100.0, h * (0.1 + 0.2 * hash(i, 41)), 40.0, [1.0; 3]);
    }
    ground(canvas, h * 0.82, [0.2, 0.55, 0.2]);
    let (shot, part) = round(time, 2.4);
    let (cx, cy, radius) = (w * 0.8, h * 0.5, h * 0.2);
    canvas.line((cx, cy), (cx - 50.0, h * 0.87), 6.0, [0.4, 0.25, 0.1], 1.0);
    canvas.line((cx, cy), (cx + 50.0, h * 0.87), 6.0, [0.4, 0.25, 0.1], 1.0);
    // The target shakes when it is hit.
    let shake = if part > 0.65 { (part * 90.0).sin() * (0.8 - part).max(0.0) * 30.0 } else { 0.0 };
    target(canvas, cx + shake, cy, radius);
    let hit = |n: i32| {
        let (far, turn) = (hash(n, 1) * hash(n, 2), hash(n, 3) * TAU);
        (cx + turn.cos() * far * radius * 0.95, cy + turn.sin() * far * radius * 0.95, 10 - (far * 0.95 * 5.0) as i32 * 2)
    };
    // The point is at (x, y) and it flies to the right.
    let arrow = |canvas: &mut Canvas, x: f32, y: f32, angle: f32| {
        let (sin, cos) = angle.sin_cos();
        let at = |back: f32, side: f32| (x - cos * back - sin * side, y - sin * back + cos * side);
        canvas.line(at(90.0, 0.0), at(8.0, 0.0), 2.0, [0.55, 0.35, 0.15], 1.0);
        canvas.polygon(&[at(-4.0, 0.0), at(14.0, 7.0), at(14.0, -7.0)], [0.2, 0.22, 0.28], 1.0);
        for side in [-10.0, 10.0] {
            canvas.polygon(&[at(70.0, 0.0), at(94.0, side), at(90.0, 0.0)], [0.95, 0.2, 0.2], 1.0);
        }
    };
    let first = shot - shot % 6;
    let landed = shot % 6 + i32::from(part > 0.65);
    for n in first..first + landed {
        let (x, y, _) = hit(n);
        arrow(canvas, x + shake, y, 0.06);
    }
    let (ax, ay) = (w * 0.17, h * 0.52);
    let drawn = if (0.12..0.42).contains(&part) { ((part - 0.12) / 0.22).min(1.0) } else { 0.0 };
    let nock = (ax + 24.0 - drawn * 52.0, ay);
    person(canvas, ax - 34.0, h * 0.86, h * 0.44, None, [0.15, 0.5, 0.25], Some([nock, (ax + 24.0, ay)]));
    let bow = |k: i32| {
        let a = k as f32 / 12.0 * 1.25;
        (ax + a.cos() * (46.0 - drawn * 8.0) - 20.0, ay + a.sin() * 92.0)
    };
    for k in -12..12 {
        canvas.line(bow(k), bow(k + 1), 4.0, [0.5, 0.28, 0.08], 1.0);
    }
    canvas.line(bow(-12), nock, 0.6, WHITE, 0.9);
    canvas.line(nock, bow(12), 0.6, WHITE, 0.9);
    if part < 0.42 {
        arrow(canvas, nock.0 + 92.0, ay, 0.0);
    } else if part <= 0.65 {
        let t = (part - 0.42) / 0.23;
        let (x, y, _) = hit(shot);
        let from = ax + 116.0;
        let fall = -(t * PI).cos() * PI * h * 0.07 / (x - from);
        arrow(canvas, from + (x - from) * t, ay + (y - ay) * t - (t * PI).sin() * h * 0.07, fall.atan());
    } else {
        let points = hit(shot).2;
        caption(canvas, &format!("+{points}"), 44, cx, cy - radius - 56.0 - (part - 0.65) * 60.0, GOLD);
    }
    let total: i32 = (first..first + landed).map(|n| hit(n).2).sum();
    caption(canvas, &format!("Archery  {total} points"), 30, w / 2.0, 12.0, [0.05, 0.08, 0.25]);
}

const BOWL: f32 = 6.4;
const RELEASE: f32 = 2.0;

/// A pin as it stands or tumbles: its middle and how far it has turned.
fn pin(canvas: &mut Canvas, x: f32, y: f32, turn: f32, long: f32, tone: f32) {
    let (sin, cos) = turn.sin_cos();
    let at = |along: f32| (x + sin * along * long, y - cos * along * long);
    let white = WHITE.map(|c| c * tone);
    let wide = long * 0.17;
    for (from, to, start, end) in [(-0.47, -0.22, 0.62, 1.0), (-0.22, 0.12, 1.0, 0.46), (0.12, 0.34, 0.46, 0.42), (0.34, 0.43, 0.42, 0.62)] {
        bone(canvas, at(from), at(to), wide * start, wide * end, white);
    }
    canvas.line(at(0.14), at(0.17), wide * 0.45, [0.9, 0.15, 0.2].map(|c| c * tone), 1.0);
    canvas.line(at(0.24), at(0.27), wide * 0.42, [0.9, 0.15, 0.2].map(|c| c * tone), 1.0);
}

pub(crate) fn bowling(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    // Everything is measured in this from the middle of the lane.
    let u = h.min(w / 1.45);
    let (middle, floor) = (w / 2.0, h * 0.5 + u * 0.3);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.13, 0.06, 0.24], [0.02, 0.02, 0.07], y));
        for i in 0..9 {
            let x = w * (i as f32 + 0.5) / 9.0;
            canvas.glow(x, floor - u * 0.55, u * 0.13, rainbow(i as f32 / 9.0), 0.35);
        }
        // The pit, then the lane running across.
        canvas.rect(middle + u * 0.66, floor - u * 0.2, w, u * 0.28, [0.02, 0.01, 0.03], 1.0);
        canvas.rect(0.0, floor - u * 0.075, middle + u * 0.68, u * 0.15, [0.74, 0.52, 0.27], 1.0);
        for k in 1..7 {
            canvas.rect(0.0, floor - u * 0.075 + k as f32 * u * 0.15 / 7.0, middle + u * 0.68, 1.0, [0.45, 0.28, 0.1], 0.7);
        }
        canvas.rect(0.0, floor + u * 0.075, middle + u * 0.68, u * 0.025, [0.22, 0.23, 0.3], 1.0);
        canvas.rect(0.0, floor + u * 0.1, w, h, [0.09, 0.06, 0.15], 1.0);
        canvas.rect(middle - u * 0.22, floor - u * 0.075, 4.0, u * 0.15, [0.8, 0.1, 0.15], 1.0);
        for k in 0..5 {
            let x = middle + u * (-0.02 + 0.045 * k as f32);
            let z = floor + (k as f32 - 2.0) * u * 0.02;
            canvas.polygon(&[(x, z - 4.0), (x + 16.0, z), (x, z + 4.0)], [0.4, 0.2, 0.08], 0.8);
        }
    });
    let turn = (time / BOWL).floor() as i32;
    let t = time.rem_euclid(BOWL);
    let dice = |a: i32, b: i32| hash(turn.wrapping_mul(31).wrapping_add(a), b);

    // Where the ten stand, along the lane and across it.
    let mut pins = [(0.0f32, 0.0f32, 0usize, 0usize); 10];
    let mut n = 0;
    for row in 0..4usize {
        for k in 0..=row {
            let across = k as f32 - row as f32 / 2.0;
            pins[n] = (u * (0.42 + 0.072 * row as f32) + across * u * 0.016, across * u * 0.048, row, k);
            n += 1;
        }
    }
    // The ball's path, and who it sends into whom.
    let strike = dice(0, 90) < 0.45;
    let aim = if strike { (dice(1, 2) - 0.5) * u * 0.02 } else { (if dice(2, 2) < 0.5 { -1.0 } else { 1.0 }) * u * (0.026 + 0.022 * dice(3, 2)) };
    let hand_at = (-u * 0.2, floor - u * 0.06);
    let speed = u * 0.62;
    let reaches = |x: f32| RELEASE + 0.1 + (x - hand_at.0) / speed;
    let mut hit: [Option<f32>; 10] = [None; 10];
    for (i, &(x, z, row, k)) in pins.iter().enumerate() {
        if (z - aim).abs() < u * 0.03 && row < 3 {
            hit[i] = Some(reaches(x) - 0.04);
        }
        if row > 0 {
            // The two that stand in front of this one.
            let start = (row - 1) * row / 2;
            for (parent, side) in [(k.checked_sub(1).map(|k| start + k), 1), ((k < row).then_some(start + k), 0)] {
                if let Some(when) = parent.and_then(|p| hit[p]) {
                    if strike || dice(i as i32, 5 + side) < 0.55 {
                        let when = when + 0.09 + 0.05 * dice(i as i32, 8);
                        hit[i] = Some(hit[i].map_or(when, |old| old.min(when)));
                    }
                }
            }
        }
    }
    if strike {
        for (i, pin) in pins.iter().enumerate() {
            hit[i].get_or_insert(reaches(pin.0) + 0.2 + 0.1 * dice(i as i32, 9));
        }
    }
    let down = hit.iter().flatten().count();

    // The bowler: four steps, a swing, a slide, and the walk back.
    let tall = u * 0.46;
    let ground = floor + u * 0.05;
    let home = -u * 0.66;
    let line = -u * 0.29;
    let walk = smooth((t - 4.7) / 1.5);
    let go = smooth((t - 0.6) / 1.55);
    let hip_x = middle + home + (line - home) * go * (1.0 - walk);
    let slide = smooth((t - 1.55) / 0.4) * (1.0 - smooth((t - 3.3) / 0.6));
    let hip = (hip_x, ground - tall * (0.45 - 0.09 * slide));
    let lean = 0.1 + 0.5 * slide;
    let walking = t > 0.6 && t < 1.55 || walk > 0.0 && walk < 1.0;
    let face = if walk > 0.0 && walk < 1.0 { -1.0 } else { 1.0 };
    let phase = (hip_x - middle - home) / (tall * 0.8);
    let mut feet = [(hip_x - tall * 0.07, ground), (hip_x + tall * 0.09, ground)];
    if walking {
        for (side, foot) in feet.iter_mut().enumerate() {
            let s = (phase + side as f32 * 0.5) * TAU * face;
            *foot = (hip_x + s.cos() * tall * 0.17, ground - (-s.sin()).max(0.0) * tall * 0.09);
        }
    }
    if slide > 0.0 {
        // The front foot slides to the line, the back leg swings behind.
        feet[1] = lerp(feet[1], (hip_x + tall * 0.24, ground), slide);
        feet[0] = lerp(feet[0], (hip_x - tall * 0.33, ground - tall * 0.08), slide);
    }
    let neck = (hip.0 + lean.sin() * face * tall * 0.3, hip.1 - lean.cos() * tall * 0.3);
    let shoulder = lerp(neck, hip, 0.08);
    // The arm's angle from hanging down, forward being positive.
    let [angle, bent] = keys(t, &[
        (0.0, [0.35, 0.8]),
        (0.6, [0.35, 0.8]),
        (1.05, [0.45, 0.95]),
        (1.55, [-1.65, 1.0]),
        (RELEASE, [0.3, 1.0]),
        (2.35, [1.9, 0.98]),
        (2.7, [2.5, 0.85]),
        (3.5, [0.2, 0.95]),
    ]);
    let angle = angle * (1.0 - walk) + walk * (phase * TAU).sin() * 0.4;
    let reach = tall * 0.31 * bent;
    let hand = (shoulder.0 + angle.sin() * reach * face, shoulder.1 + angle.cos() * reach);
    let mut other = (shoulder.0 + tall * 0.12 * face - tall * 0.28 * slide, shoulder.1 + tall * 0.2 - tall * 0.22 * slide);
    let mut free = hand;
    if down == 10 && t > 3.9 && t < 4.7 {
        let up = smooth((t - 3.9) / 0.2) * (1.0 - smooth((t - 4.5) / 0.2));
        let pump = (t * 14.0).sin() * tall * 0.04;
        free = lerp(hand, (shoulder.0 + tall * 0.15, shoulder.1 - tall * 0.26 + pump), up);
        other = lerp(other, (shoulder.0 - tall * 0.13, shoulder.1 - tall * 0.26 - pump), up);
    }
    let bowler = Athlete { tall, face, hip, neck, feet, hands: [other, free], shirt: [0.88, 0.2, 0.5], shorts: [0.16, 0.18, 0.35] };
    canvas.shadow(hip_x, ground + 3.0, tall * 0.2, tall * 0.035, 0.45);

    // The pins, the farthest first.
    let long = u * 0.135;
    for i in [6, 7, 3, 8, 4, 1, 9, 5, 2, 0] {
        let (px, z, row, _) = pins[i];
        let (mut x, foot) = (middle + px, floor + z - u * 0.008);
        let mut y = foot - long * 0.47;
        let mut spin = 0.0;
        // Set down from above at the start, swept away at the end.
        y -= u * 0.45 * (1.0 - smooth((t - 0.1 - row as f32 * 0.05) / 0.5));
        if let Some(when) = hit[i].filter(|&when| t > when) {
            let age = t - when;
            let go = 1.0 - (-age * 2.6).exp();
            let way = (z - aim) / (u * 0.06) + (dice(i as i32, 11) - 0.5);
            x += u * (0.07 + 0.14 * dice(i as i32, 12)) * go;
            let turns = if dice(i as i32, 13) < 0.35 { 3.0 } else { 1.0 };
            spin = turns * PI / 2.0 * smooth(age / (0.4 + 0.2 * turns)).powf(0.8) * if way < -0.6 && turns < 2.0 { -1.0 } else { 1.0 };
            let lying = smooth(age / 0.5);
            let air = 0.55 + 0.2 * turns;
            let hop = if age < air { (age / air * PI).sin() * u * (0.02 + 0.1 * dice(i as i32, 14)) } else { 0.0 };
            y = foot + way * u * 0.02 * go - long * (0.47 - 0.3 * lying) - hop;
        }
        let sweep = smooth((t - 5.3) / 0.6);
        if sweep > 0.0 && hit[i].is_some() {
            x += u * 0.4 * sweep;
        } else {
            y -= u * 0.45 * sweep;
        }
        canvas.shadow(x, foot, long * 0.22, long * 0.06, 0.35);
        pin(canvas, x, y, spin, long, 0.82 + 0.06 * row as f32);
    }
    let radius = u * 0.037;
    let colour = rainbow(dice(4, 3));
    let ball = |canvas: &mut Canvas, x: f32, y: f32, rolled: f32| {
        canvas.sphere(x, y, radius, colour, (-1.0, -1.0));
        for (off, far) in [(0.0f32, 0.55f32), (0.6, 0.55), (0.3, 0.2)] {
            let a = rolled / radius + off;
            canvas.dot(x + a.cos() * radius * far, y + a.sin() * radius * far, radius * 0.13, [0.04; 3], 1.0);
        }
    };
    let held = t < RELEASE;
    bowler.leg(canvas, 0);
    bowler.arm(canvas, 0);
    bowler.body(canvas);
    bowler.leg(canvas, 1);
    bowler.arm(canvas, 1);
    if held {
        ball(canvas, hand.0 + radius * 0.3, hand.1 + radius * 0.75, 0.0);
    } else {
        // Off the hand, down to the boards, then rolling to the pins.
        let age = t - RELEASE;
        let from = (middle + line + tall * 0.3, ground - tall * 0.12);
        let x = from.0 + speed * age * if down > 0 && from.0 + speed * age > middle + u * 0.48 { 0.97 } else { 1.0 };
        let path = smooth((x - from.0) / (middle + u * 0.42 - from.0));
        let rest = floor + aim * path + u * 0.04 * (1.0 - path) - radius;
        let y = rest + (from.1 - rest) * (1.0 - smooth(age / 0.18));
        if x < middle + u * 0.74 {
            canvas.shadow(x, floor + aim * path + u * 0.04 * (1.0 - path), radius, radius * 0.3, 0.45);
            ball(canvas, x, y, x - from.0);
        }
    }
    let line = if t < 3.6 { "Bowling".into() } else if down == 10 { "STRIKE!".into() } else { format!("{down} pins") };
    caption(canvas, &line, (h.min(w) * 0.075) as u32, w / 2.0, h * 0.04, GOLD);
}

pub(crate) fn darts(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    let (cx, cy, radius) = (w / 2.0, h * 0.54, h * 0.4);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|x, y| mix([0.35, 0.18, 0.12], [0.08, 0.03, 0.03], (x - 0.5).hypot(y - 0.5) * 1.7));
        canvas.shadow(cx + 12.0, cy + 14.0, radius * 1.2, radius * 1.2, 0.6);
        canvas.dot(cx, cy, radius * 1.12, [0.06; 3], 1.0);
        for y in (cy - radius) as i32..=(cy + radius) as i32 {
            for x in (cx - radius) as i32..=(cx + radius) as i32 {
                let (dx, dy) = (x as f32 - cx, y as f32 - cy);
                let far = dx.hypot(dy) / radius;
                if far > 1.0 {
                    continue;
                }
                let slice = ((dy.atan2(dx) / TAU + 1.025) * 20.0) as i32 % 2;
                let ring = (0.92..1.0).contains(&far) || (0.55..0.63).contains(&far);
                let colour = match (ring, slice) {
                    (true, 0) => [0.85, 0.12, 0.14],
                    (true, _) => [0.1, 0.55, 0.25],
                    (false, 0) => [0.08; 3],
                    (false, _) => [0.9, 0.85, 0.7],
                };
                canvas.blend(x, y, colour, 1.0);
            }
        }
        canvas.dot(cx, cy, radius * 0.1, [0.1, 0.55, 0.25], 1.0);
        canvas.dot(cx, cy, radius * 0.045, [0.85, 0.12, 0.14], 1.0);
    });
    let (throw, part) = round(time, 1.6);
    let spot = |n: i32| {
        let (far, turn) = (hash(n, 1).powf(0.8) * 0.93, hash(n, 2) * TAU);
        (cx + turn.cos() * far * radius, cy + turn.sin() * far * radius)
    };
    for n in throw - throw % 3..=throw {
        let flight = if n == throw { (part / 0.35).min(1.0) } else { 1.0 };
        let (x, y) = spot(n);
        let (x, y) = (x + (1.0 - flight) * w * 0.3, y + (1.0 - flight) * h * 0.5);
        let grow = 1.0 + (1.0 - flight) * 1.6;
        let tail = (x + 34.0 * grow, y + 26.0 * grow);
        canvas.shadow(x + 10.0, y + 12.0, 14.0 * grow, 8.0 * grow, 0.4 * flight);
        canvas.line((x, y), tail, 4.0 * grow, [0.8, 0.83, 0.9], 1.0);
        for side in [(30.0, -4.0), (-4.0, 30.0)] {
            let tip = (tail.0 + side.0 * grow, tail.1 + side.1 * grow);
            canvas.polygon(&[tail, tip, (tail.0 + 24.0 * grow, tail.1 + 20.0 * grow)], rainbow(n as f32 * 0.33), 1.0);
        }
    }
    caption(canvas, &format!("Dart {} of 3", throw % 3 + 1), 30, w / 2.0, 8.0, WHITE);
}

/// A hoof through one stride, from its place under the body: forward and up.
fn hoof(phase: f32) -> (f32, f32) {
    let p = phase.rem_euclid(1.0);
    const DOWN: f32 = 0.3;
    if p < DOWN {
        // On the ground, going back under the body.
        (21.0 - 42.0 * p / DOWN, 0.0)
    } else {
        let [x, up] = keys((p - DOWN) / (1.0 - DOWN), &[(0.0, [-21.0, 0.0]), (0.22, [-27.0, 14.0]), (0.5, [-2.0, 21.0]), (0.78, [27.0, 13.0]), (1.0, [21.0, 0.0])]);
        (x, up)
    }
}

/// A galloping horse and its jockey, its hooves on `ground`. `pace` is 1 at
/// full gallop and 0 standing.
fn horse(canvas: &mut Canvas, x: f32, ground: f32, phase: f32, pace: f32, coat: [f32; 3], silks: [f32; 3], number: i32) {
    let s = canvas.height as f32 / 540.0;
    let turn = phase * TAU;
    let bob = (turn - 1.0).sin() * 3.5 * pace;
    let rock = (turn + 0.6).sin() * 0.09 * pace;
    let (sin, cos) = rock.sin_cos();
    // Points of the body, turning with it about its middle.
    let at = |fx: f32, fy: f32| (x + (fx * cos - fy * sin) * s, ground + (-52.0 + bob + fx * sin + fy * cos) * s);
    let shade = coat.map(|c| c * 0.62);
    let dark = [0.12, 0.07, 0.04];
    // Which hoof, when it strikes, and whether it is a hind one.
    let leg = |canvas: &mut Canvas, hind: bool, offset: f32, colour: [f32; 3]| {
        let (ahead, up) = hoof(phase - offset);
        let (ahead, up) = (ahead * pace, up * pace);
        let tucked = (up / 21.0).clamp(0.0, 1.0);
        let top = if hind { at(-27.0, -1.0) } else { at(24.0, 4.0) };
        let under = if hind { -27.0 } else { 27.0 };
        let foot = (x + (under + ahead) * s, ground - up * s);
        let fetlock = (foot.0 - (3.0 - 10.0 * tucked) * s, foot.1 - (7.0 - 5.0 * tucked) * s);
        let (first, start) = if hind {
            // The thigh swings, then the hock bends backwards.
            let swing = 0.35 + ahead / 60.0;
            ((top.0 + swing.sin() * 20.0 * s, top.1 + swing.cos() * 20.0 * s), top)
        } else {
            let swing = -0.3 + ahead / 70.0;
            ((top.0 + swing.sin() * 15.0 * s, top.1 + swing.cos() * 15.0 * s), top)
        };
        let (mid, end) = joint(first, fetlock, 19.0 * s, 18.0 * s, if hind { -1.0 } else { 1.0 });
        bone(canvas, start, first, if hind { 11.0 } else { 7.5 } * s, 5.0 * s, colour);
        bone(canvas, first, mid, 5.0 * s, 3.4 * s, colour);
        bone(canvas, mid, end, 3.0 * s, 2.2 * s, colour);
        let toe = (end.0 + (foot.0 - fetlock.0), end.1 + (foot.1 - fetlock.1));
        bone(canvas, end, toe, 2.6 * s, 3.8 * s, dark);
    };
    canvas.shadow(x, ground + 2.0, 50.0 * s, 7.0 * s, 0.4);
    leg(canvas, true, 0.14, shade);
    leg(canvas, false, 0.55, shade);
    // Tail, streaming when fast.
    for k in 0..4 {
        let mut last = at(-36.0, -9.0);
        for j in 1..6 {
            let j = j as f32;
            let wave = (turn * 2.0 - j * 0.9 + k as f32).sin() * j * 0.8 * pace;
            let next = at(-36.0 - j * (2.0 + 4.0 * pace), -9.0 + j * j * (1.1 - 0.85 * pace) + k as f32 * j * 0.6 + wave);
            canvas.line(last, next, 2.4 * s, dark, 1.0);
            last = next;
        }
    }
    bone(canvas, at(-24.0, -2.0), at(20.0, 0.0), 17.0 * s, 16.0 * s, coat);
    canvas.dot(at(-24.0, -3.0).0, at(-24.0, -3.0).1, 17.5 * s, coat, 1.0);
    // The neck stretches with each stride.
    let stretch = (turn + 2.2).sin() * pace;
    let poll = at(46.0 + 6.0 * stretch, -30.0 + 6.0 * stretch);
    let nose = at(64.0 + 8.0 * stretch, -15.0 + 6.0 * stretch);
    bone(canvas, at(20.0, -1.0), poll, 15.0 * s, 7.0 * s, coat);
    bone(canvas, poll, nose, 8.5 * s, 4.5 * s, coat);
    canvas.polygon(&[(poll.0 - 3.0 * s, poll.1 - 5.0 * s), (poll.0 - 1.0 * s, poll.1 - 18.0 * s), (poll.0 + 5.0 * s, poll.1 - 6.0 * s)], shade, 1.0);
    canvas.dot(poll.0 + 6.0 * s, poll.1, 1.8 * s, [0.02; 3], 1.0);
    for k in 0..6 {
        let base = lerp(at(18.0, -14.0), (poll.0 - 4.0 * s, poll.1 - 6.0 * s), k as f32 / 5.0);
        let wave = (turn * 2.0 + k as f32).sin() * 3.0 * pace;
        canvas.line(base, (base.0 - (5.0 + 8.0 * pace) * s, base.1 + (2.0 + wave) * s), 2.0 * s, dark, 1.0);
    }
    leg(canvas, true, 0.02, coat);
    leg(canvas, false, 0.42, coat);
    // Saddle cloth, then the jockey crouched over the withers.
    canvas.polygon(&[at(-19.0, -16.0), at(5.0, -16.0), at(5.0, 3.0), at(-19.0, 3.0)], WHITE, 1.0);
    let digit = at(-10.0, -5.0);
    caption(canvas, &number.to_string(), (17.0 * s) as u32, digit.0, digit.1 - 8.0 * s, [0.05; 3]);
    // The rider's knees take up the movement.
    let ride = -bob * 0.6;
    let seat = at(-9.0, -33.0 + ride - 6.0 * (pace - 1.0));
    let stirrup = at(7.0, -7.0);
    let (knee, heel) = joint(seat, stirrup, 16.0 * s, 16.0 * s, 1.0);
    let shoulders = at(14.0, -42.0 + ride * 0.7);
    let hands = lerp(at(31.0, -24.0), (poll.0 - 10.0 * s, poll.1 + 4.0 * s), 0.3);
    canvas.line(hands, (nose.0 - 3.0 * s, nose.1), 0.8 * s, dark, 1.0);
    bone(canvas, seat, knee, 5.0 * s, 3.8 * s, WHITE);
    bone(canvas, knee, heel, 3.4 * s, 2.6 * s, [0.1; 3]);
    bone(canvas, seat, shoulders, 5.5 * s, 7.0 * s, silks);
    let (elbow, fist) = joint(shoulders, hands, 13.0 * s, 13.0 * s, -1.0);
    bone(canvas, shoulders, elbow, 3.8 * s, 3.0 * s, silks.map(|c| c * 0.8));
    bone(canvas, elbow, fist, 2.8 * s, 2.2 * s, SKIN);
    let head = (shoulders.0 + 9.0 * s, shoulders.1 - 8.0 * s);
    canvas.sphere(head.0, head.1, 7.0 * s, SKIN, (-1.0, -1.0));
    canvas.ellipse(head.0, head.1 - 4.0 * s, 8.5 * s, 5.0 * s, silks, 1.0);
    canvas.line((head.0 + 4.0 * s, head.1 - 3.0 * s), (head.0 + 11.0 * s, head.1 - 2.0 * s), 1.5 * s, silks, 1.0);
}

pub(crate) fn horses(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.35, 0.65, 0.95], [0.85, 0.92, 1.0]);
    let (w, h) = size(canvas);
    let race = (time / 14.0).floor() as i32;
    let part = (time / 14.0 - (time / 14.0).floor()).clamp(0.0, 1.0);
    let along = part / 0.82;
    // How far down a course of 1 each horse is; past the post they pull up.
    let at = |k: i32, along: f32| {
        along * (1.0 + (hash(race, k) - 0.5) * 0.12) + (along * 11.0 + k as f32 * 2.0).sin() * 0.018 * along.min(1.0 - along * 0.5).max(0.0)
    };
    let place = |k: i32| {
        if along <= 1.0 {
            at(k, along)
        } else {
            at(k, 1.0) + 0.075 * (1.0 - (-(along - 1.0) / 0.075).exp())
        }
    };
    let pace = if along <= 1.0 { (along / 0.04).clamp(0.0, 1.0) } else { (-(along - 1.0) / 0.075).exp() };
    let course = w * 4.0;
    let leader = (0..5).map(place).fold(0.0, f32::max);
    let camera = (leader.min(1.0) * course - w * 0.65).clamp(0.0, course - w * 0.6);
    for i in 0..30 {
        let x = i as f32 * 150.0 - (camera * 0.5).rem_euclid(150.0) - 150.0;
        canvas.polygon(&[(x, h * 0.25), (x + 75.0, h * 0.08), (x + 150.0, h * 0.25)], [0.45, 0.6, 0.55], 1.0);
    }
    ground(canvas, h * 0.25, [0.74, 0.52, 0.3]);
    for i in 0..=(w / 100.0) as i32 + 1 {
        let x = i as f32 * 100.0 - camera.rem_euclid(100.0);
        canvas.rect(x, h * 0.18, 7.0, h * 0.09, WHITE, 1.0);
        canvas.rect(x + 40.0, h * 0.975, 26.0, 4.0, [0.55, 0.36, 0.2], 1.0);
    }
    canvas.rect(0.0, h * 0.19, w, 6.0, WHITE, 1.0);
    // Room is left ahead of the leader for its head.
    let lead_in = (w * 0.35 - 75.0 * h / 540.0).clamp(0.0, 66.0);
    let line = course - camera + lead_in + 64.0;
    for k in 0..30 {
        let y = h * 0.27 + k as f32 * h * 0.0244;
        canvas.rect(line + f32::from(k % 2 == 0) * 10.0, y, 10.0, h * 0.0244, [0.05; 3], 1.0);
        canvas.rect(line + f32::from(k % 2 == 1) * 10.0, y, 10.0, h * 0.0244, WHITE, 1.0);
    }
    for k in 0..5 {
        let lane = h * (0.415 + 0.137 * k as f32);
        let run = place(k) * course;
        let x = run - camera + lead_in;
        // One stride to each length of ground, so the hooves do not skate.
        let stride = 140.0 * h / 540.0;
        let phase = (run / stride).fract() + k as f32 * 0.23;
        if pace > 0.3 {
            for puff in 0..5 {
                let age = (phase * 1.0 + puff as f32 * 0.2).fract();
                canvas.dot(x - 34.0 - age * 55.0, lane - age * 14.0 - 2.0, 3.0 + age * 8.0, [0.85, 0.68, 0.45], (1.0 - age) * 0.6 * pace);
            }
        }
        let coat = mix([0.3, 0.15, 0.06], [0.72, 0.56, 0.4], hash(race, k + 9));
        horse(canvas, x, lane, phase, pace, coat, rainbow(k as f32 * 0.2), k + 1);
    }
    let winner = (0..5).max_by(|&a, &b| at(a, 1.0).total_cmp(&at(b, 1.0))).unwrap_or(0);
    let words = if along < 1.0 { format!("Race {}", race.wrapping_add(1)) } else { format!("Horse {} wins!", winner + 1) };
    caption(canvas, &words, 36, w / 2.0, 10.0, [0.1, 0.1, 0.3]);
}

pub(crate) fn meteors(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|x, y| mix([0.0, 0.0, 0.06], [0.14, 0.04, 0.2], y * 0.6 + (x * 5.0).sin() * (y * 7.0).sin() * 0.2));
        canvas.glow(w * 0.82, h * 0.2, h * 0.25, [0.3, 0.5, 0.9], 0.35);
        canvas.sphere(w * 0.82, h * 0.2, h * 0.09, [0.35, 0.55, 0.85], (-1.0, -0.5));
    });
    for i in 0..140 {
        let speed = 30.0 + hash(i, 2) * 200.0;
        let (x, y) = (hash(i, 3) * w, (hash(i, 1) * h + time * speed).rem_euclid(h));
        canvas.line((x, y), (x, y + speed * 0.04), 0.4 + hash(i, 4) * 0.6, WHITE, 0.6);
    }
    let ship = |t: f32| w / 2.0 + (t * 0.9).sin() * w * 0.3 + (t * 2.3).sin() * w * 0.08;
    let (x, y) = (ship(time), h * 0.82);
    for i in 0..11 {
        let span = h * 1.4;
        let speed = h * (0.3 + hash(i, 5) * 0.3);
        let fell = hash(i, 6) * span + time * speed;
        let pass = (fell / span) as i32;
        let my = fell.rem_euclid(span) - h * 0.15;
        // Where the ship will be when the rock gets there, and keep clear.
        let there = ship(time + (y - my) / speed);
        let mut mx = hash(i, 7 + pass) * w;
        if (mx - there).abs() < 100.0 {
            mx = there + if mx < there { -120.0 } else { 120.0 };
        }
        let radius = 16.0 + hash(i, 8) * 26.0;
        canvas.polygon(&[(mx - radius * 0.7, my), (mx, my - radius * 5.0), (mx + radius * 0.7, my)], [1.0, 0.45, 0.1], 0.18);
        canvas.polygon(&[(mx - radius * 0.4, my), (mx, my - radius * 3.0), (mx + radius * 0.4, my)], [1.0, 0.75, 0.2], 0.3);
        let spin = time * (hash(i, 9) - 0.5) * 4.0;
        let lump: Vec<(f32, f32)> = (0..11)
            .map(|k| {
                let a = spin + k as f32 / 11.0 * TAU;
                let far = radius * (0.75 + 0.4 * hash(i * 13 + k, 10));
                (mx + a.cos() * far, my + a.sin() * far)
            })
            .collect();
        canvas.polygon(&lump, [0.36, 0.27, 0.24], 1.0);
        let lit: Vec<(f32, f32)> = lump.iter().map(|p| (mx + (p.0 - mx) * 0.66 - radius * 0.14, my + (p.1 - my) * 0.66 - radius * 0.14)).collect();
        canvas.polygon(&lit, [0.55, 0.43, 0.36], 1.0);
        for k in 0..3 {
            let a = spin + k as f32 * 2.2;
            canvas.dot(mx + a.cos() * radius * 0.45, my + a.sin() * radius * 0.45, radius * 0.16, [0.24, 0.17, 0.16], 1.0);
        }
    }
    // The ship banks the way it is going.
    let bank = ((ship(time + 0.1) - x) / 30.0).clamp(-1.0, 1.0);
    for k in 0..10 {
        let flicker = hash((time * 30.0) as i32, k);
        canvas.glow(x - bank * k as f32 * 3.0 + (flicker - 0.5) * 6.0, y + 34.0 + k as f32 * 7.0, 14.0 - k as f32, [0.3, 0.7, 1.0], 0.95);
    }
    for side in [-1.0, 1.0] {
        let wide = 46.0 * (1.0 - side * bank * 0.35);
        canvas.polygon(&[(x, y - 16.0), (x + side * wide, y + 26.0), (x + side * 10.0, y + 22.0)], [0.9, 0.2, 0.28], 1.0);
    }
    canvas.polygon(&[(x, y - 46.0), (x + 15.0, y - 4.0), (x + 11.0, y + 30.0), (x - 11.0, y + 30.0), (x - 15.0, y - 4.0)], [0.85, 0.88, 0.95], 1.0);
    canvas.sphere(x, y - 10.0, 9.0, [0.2, 0.7, 1.0], (-1.0, -1.0));
    caption(canvas, &format!("Distance {}", (time * 37.0) as u32), 28, w / 2.0, 10.0, GOLD);
}

/// The running stride of one leg: the foot ahead of the hips and above the
/// ground, in body heights.
fn stride(phase: f32) -> (f32, f32) {
    let p = phase.rem_euclid(1.0);
    if p < 0.3 {
        // Planted, the ground going by under it.
        (0.15 - p, 0.0)
    } else {
        let [x, up] = keys(p, &[(0.3, [-0.15, 0.0]), (0.45, [-0.27, 0.13]), (0.62, [-0.14, 0.24]), (0.8, [0.14, 0.17]), (0.91, [0.22, 0.07]), (1.0, [0.15, 0.0])]);
        (x, up)
    }
}

pub(crate) fn hurdles(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.15, 0.1, 0.4], [0.95, 0.55, 0.4]);
    let (w, h) = size(canvas);
    let tall = h * 0.32;
    let gap = (w * 0.45).max(tall * 4.0);
    // Seconds wrapped to a whole number of barriers keep it exact for good.
    let speed = tall * 1.9;
    let gone = (f64::from(time) * f64::from(speed)).rem_euclid(f64::from(gap) * 1000.0) as f32;
    for (layer, tone, slow) in [(0.0, [0.32, 0.18, 0.36], 0.1), (1.0, [0.2, 0.12, 0.28], 0.25)] {
        for i in 0..10 {
            let span = w + 300.0;
            let x = (i as f32 * span / 10.0 - gone * slow).rem_euclid(span) - 150.0;
            let high = h * (0.12 + 0.14 * hash(i, 1 + layer as i32)) * (1.0 - layer * 0.35);
            canvas.polygon(&[(x - 130.0, h * 0.72), (x, h * 0.72 - high), (x + 130.0, h * 0.72)], tone, 1.0);
        }
    }
    ground(canvas, h * 0.72, [0.68, 0.28, 0.2]);
    for lane in [0.79, 0.94] {
        canvas.rect(0.0, h * lane, w, 3.0, WHITE, 0.5);
    }
    for i in 0..=(w / 130.0) as i32 + 1 {
        canvas.rect(i as f32 * 130.0 - gone.rem_euclid(130.0), h * 0.97, 50.0, 4.0, [0.4, 0.14, 0.1], 1.0);
    }
    let floor = h * 0.86;
    let runner = w * 0.3;
    // How far past the nearest barrier, in body heights.
    let past = (gone + runner - gap * 0.5).rem_euclid(gap);
    let past = (if past > gap / 2.0 { past - gap } else { past }) / tall;
    for i in -1..=(w / gap) as i32 + 1 {
        let x = i as f32 * gap - (gone - gap * 0.5).rem_euclid(gap);
        for leg in [-0.07, 0.07] {
            let foot = floor + leg * tall * 0.5;
            canvas.line((x + leg * tall, foot), (x + leg * tall, foot - tall * 0.37), 3.5, [0.82; 3], 1.0);
            canvas.line((x + leg * tall, foot), (x + leg * tall - tall * 0.12, foot), 3.0, [0.82; 3], 1.0);
        }
        let top = |leg: f32| (x + leg * tall, floor + leg * tall * 0.5 - tall * 0.37);
        bone(canvas, top(-0.07), top(0.07), 6.0, 6.0, WHITE);
        canvas.line(top(-0.025), top(0.025), 6.2, [0.85, 0.15, 0.2], 1.0);
    }
    // Over the barrier from takeoff to landing; otherwise running.
    const LEAVE: f32 = -0.75;
    const LAND: f32 = 0.65;
    let air = (past - LEAVE) / (LAND - LEAVE);
    let flying = smooth(air / 0.14) * smooth((1.0 - air) / 0.14);
    // A whole number of strides between barriers.
    let cycle = gap / tall / (gap / tall).round().max(1.0);
    let phase = (past - LAND) / cycle + 0.02;
    let bounce = ((phase * 2.0 - 0.28) * TAU).cos() * 0.018;
    let rise = if (0.0..1.0).contains(&air) { 4.0 * air * (1.0 - air) } else { 0.0 };
    let hip_up = 0.43 + bounce * (1.0 - flying) + 0.23 * rise;
    let hip = (runner, floor - hip_up * tall);
    let dive = rise.sqrt();
    let lean: f32 = 0.2 + 0.55 * dive;
    let neck = (hip.0 + lean.sin() * tall * 0.3, hip.1 - lean.cos() * tall * 0.3);
    // The leading and trailing legs in the air, from the hips: ahead and down.
    let lead = keys(air, &[(0.0, [0.1, 0.36]), (0.22, [0.32, 0.12]), (0.5, [0.44, 0.09]), (0.75, [0.27, 0.27]), (1.0, [0.12, 0.43])]);
    let trail = keys(air, &[(0.0, [-0.22, 0.41]), (0.25, [-0.31, 0.24]), (0.5, [-0.2, 0.07]), (0.75, [-0.02, 0.15]), (1.0, [0.2, 0.22])]);
    let foot = |offset: f32, fly: [f32; 2]| {
        let (x, up) = stride(phase + offset);
        lerp((runner + x * tall, floor - up * tall - 3.0), (hip.0 + fly[0] * tall, hip.1 + fly[1] * tall), flying)
    };
    let feet = [foot(0.5, trail), foot(0.0, lead)];
    let shoulder = lerp(neck, hip, 0.08);
    // Arms pump against the legs; one reaches forward over the barrier.
    let hand = |offset: f32, fly: (f32, f32)| {
        let swing = -stride(phase + offset).0 * 4.2;
        let elbow = (shoulder.0 + swing.sin() * tall * 0.16, shoulder.1 + swing.cos() * tall * 0.16);
        let fore = swing + 1.5;
        let pumping = (elbow.0 + fore.sin() * tall * 0.14, elbow.1 + fore.cos() * tall * 0.14);
        lerp(pumping, (shoulder.0 + fly.0 * tall, shoulder.1 + fly.1 * tall), flying)
    };
    let hands = [hand(0.5, (0.29, 0.06)), hand(0.0, (-0.17, 0.2))];
    canvas.shadow(runner, floor + 2.0, tall * (0.24 - rise * 0.08), tall * 0.04, 0.55 - rise * 0.3);
    Athlete { tall, face: 1.0, hip, neck, feet, hands, shirt: [0.1, 0.8, 0.75], shorts: [0.12, 0.14, 0.35] }.draw(canvas);
    let cleared = ((f64::from(time) * f64::from(speed) + f64::from(runner - gap * 0.5)) / f64::from(gap)).floor().min(1e15) as i64 + 1;
    caption(canvas, &format!("Hurdles cleared {}", cleared.max(0)), (w / 14.0).min(30.0) as u32, w / 2.0, 14.0, WHITE);
}

pub(crate) fn fishing(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    let sea = h * 0.34;
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| {
            if y < 0.34 {
                mix([0.3, 0.5, 0.9], [1.0, 0.75, 0.6], y * 2.6)
            } else {
                mix([0.05, 0.45, 0.6], [0.01, 0.07, 0.2], (y - 0.34) * 1.5)
            }
        });
        canvas.glow(w * 0.8, h * 0.18, h * 0.12, [1.0, 0.9, 0.6], 1.0);
    });
    for i in 0..4 {
        cloudlet(canvas, (hash(i, 80) * w + time * (8.0 + i as f32 * 3.0)).rem_euclid(w + 240.0) - 120.0, h * (0.07 + 0.16 * hash(i, 81)), 30.0, [1.0, 0.93, 0.9]);
    }
    for i in 0..26 {
        let x = (i as f32 + hash(i, 82)) * w / 26.0;
        let mut last = (x, h);
        for k in 1..7 {
            let next = (x + (time * 1.4 + i as f32 - k as f32 * 0.6).sin() * k as f32 * 2.5, h - k as f32 * (5.0 + hash(i, 83) * 8.0));
            canvas.line(last, next, 4.0 - k as f32 * 0.4, [0.08, 0.42, 0.3], 1.0);
            last = next;
        }
    }
    for i in 0..24 {
        let y = h - (hash(i, 84) * h * 0.66 + time * 34.0).rem_euclid(h * 0.66);
        canvas.dot(hash(i, 85) * w, y, 1.0 + hash(i, 86) * 2.5, [0.6, 0.85, 1.0], 0.5);
    }
    let (cast, part) = round(time, 5.0);
    let deep = sea + h * (0.2 + 0.35 * hash(cast, 1));
    let tip = (w * 0.47, sea - h * 0.17);
    let reel = ((part - 0.6) / 0.3).clamp(0.0, 1.0);
    let hook = (tip.0, sea + (deep - sea) * (part / 0.25).min(1.0) - (deep - tip.1 - 30.0) * reel);
    let boat = (w * 0.34, sea + (time * 1.5).sin() * 4.0);
    canvas.ellipse(boat.0, boat.1 + 6.0, w * 0.09, 18.0, [0.5, 0.25, 0.12], 1.0);
    canvas.rect(boat.0 - w * 0.09, boat.1 - 6.0, w * 0.18, 9.0, [0.7, 0.4, 0.2], 1.0);
    person(canvas, boat.0, boat.1 - 4.0, h * 0.2, None, [0.95, 0.7, 0.1], Some([(boat.0 + 26.0, boat.1 - h * 0.11), (boat.0 + 14.0, boat.1 - h * 0.09)]));
    canvas.line((boat.0 + 6.0, boat.1 - h * 0.1), tip, 2.0, [0.3, 0.18, 0.08], 1.0);
    canvas.line(tip, hook, 0.5, WHITE, 0.9);
    canvas.dot(hook.0, hook.1, 4.0, [0.85, 0.87, 0.9], 1.0);
    let fish = |canvas: &mut Canvas, x: f32, y: f32, face: f32, colour: [f32; 3], long: f32| {
        let wag = (time * 9.0 + x * 0.05).sin() * long * 0.2;
        canvas.line((x - face * long, y), (x - face * long * 1.5, y - long * 0.45 + wag), 3.0, colour, 1.0);
        canvas.line((x - face * long, y), (x - face * long * 1.5, y + long * 0.45 + wag), 3.0, colour, 1.0);
        canvas.ellipse(x, y, long, long * 0.45, colour, 1.0);
        canvas.dot(x + face * long * 0.55, y - long * 0.1, 2.5, [0.02; 3], 1.0);
    };
    for i in 0..7 {
        let face = if i % 2 == 0 { 1.0 } else { -1.0 };
        let x = (hash(i, 2) * w * 1.3 + time * face * (30.0 + hash(i, 3) * 60.0)).rem_euclid(w * 1.3) - w * 0.15;
        fish(canvas, x, sea + h * (0.12 + 0.5 * hash(i, 4)), face, rainbow(hash(i, 5)), 18.0 + hash(i, 6) * 14.0);
    }
    // One takes the hook.
    if part > 0.25 {
        let come = ((part - 0.25) / 0.3).min(1.0);
        fish(canvas, hook.0 - 24.0 + (1.0 - come) * w * 0.4, hook.1, -1.0 + 2.0 * f32::from(come >= 1.0), GOLD, 24.0);
    }
    caption(canvas, &format!("Caught {}", cast + i32::from(part > 0.9)), 30, w / 2.0, 12.0, [0.1, 0.1, 0.3]);
}

pub(crate) fn balloons(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.25, 0.55, 0.95], [0.9, 0.93, 1.0]);
    let (w, h) = size(canvas);
    for i in 0..5 {
        cloudlet(canvas, (hash(i, 50) * w + time * (8.0 + i as f32 * 4.0)).rem_euclid(w + 240.0) - 120.0, h * (0.15 + 0.6 * hash(i, 51)), 46.0, [1.0; 3]);
    }
    for i in 0..30 {
        let x = i as f32 * w / 29.0;
        canvas.ellipse(x, h, w * 0.04, h * (0.05 + 0.06 * hash(i, 52)), [0.25, 0.6, 0.3], 1.0);
    }
    let mut popped = 0;
    for i in 0..14 {
        let span = h * 1.5;
        let rose = hash(i, 1) * span + time * (45.0 + hash(i, 2) * 55.0);
        let flight = (rose / span) as i32;
        let y = h * 1.2 - rose.rem_euclid(span);
        let x = w * (0.05 + 0.9 * hash(i, 3 + flight)) + (time * 1.3 + i as f32).sin() * 18.0;
        let colour = rainbow(hash(i, flight + 40));
        let pops = h * (0.12 + 0.6 * hash(i, flight + 80));
        popped += flight + i32::from(y < pops);
        if y < pops {
            let gone = (pops - y) / (h * 0.1);
            if gone < 1.0 {
                for k in 0..14 {
                    let (sin, cos) = (k as f32 / 14.0 * TAU).sin_cos();
                    let at = |far: f32| (x + cos * far, pops + sin * far + gone * gone * 50.0);
                    canvas.line(at(20.0 + gone * 60.0), at(36.0 + gone * 80.0), 4.0 * (1.0 - gone), colour, 1.0);
                }
                caption(canvas, "POP!", 34, x, pops - 16.0, WHITE);
            }
            continue;
        }
        let mut last = (x, y + 50.0);
        for k in 1..9 {
            let next = (x + (time * 3.0 + i as f32 - k as f32 * 0.8).sin() * k as f32, y + 50.0 + k as f32 * 10.0);
            canvas.line(last, next, 0.6, [0.25; 3], 0.9);
            last = next;
        }
        canvas.sphere_with(x, y, 40.0, (-1.0, -1.0), |_, _| colour);
        canvas.polygon(&[(x, y + 38.0), (x - 9.0, y + 52.0), (x + 9.0, y + 52.0)], colour.map(|c| c * 0.8), 1.0);
    }
    caption(canvas, &format!("Popped {popped}"), 32, w / 2.0, 10.0, [0.1, 0.1, 0.35]);
}

pub(crate) fn tug(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.4, 0.7, 1.0], [0.9, 0.95, 1.0]);
    let (w, h) = size(canvas);
    for i in 0..4 {
        cloudlet(canvas, (hash(i, 60) * w + time * 16.0).rem_euclid(w + 200.0) - 100.0, h * (0.14 + 0.2 * hash(i, 61)), 40.0, [1.0; 3]);
    }
    let floor = h * 0.84;
    ground(canvas, h * 0.74, [0.25, 0.6, 0.22]);
    // A mud pool between them, where the losers end up.
    let u = h.min(w / 1.78);
    canvas.ellipse(w / 2.0, floor + u * 0.015, u * 0.21, u * 0.045, [0.35, 0.22, 0.12], 1.0);
    canvas.ellipse(w / 2.0 - u * 0.03, floor + u * 0.01, u * 0.12, u * 0.018, [0.5, 0.34, 0.2], 1.0);
    let pull = (time / 9.0).floor() as i32;
    let part = (time / 9.0 - (time / 9.0).floor()).clamp(0.0, 1.0);
    let side: f32 = if hash(pull, 1) < 0.5 { -1.0 } else { 1.0 };
    let again = smooth((part - 0.9) / 0.1);
    let won = smooth((part - 0.72) / 0.11) * (1.0 - again);
    let heave = (part * TAU * 5.0).sin() * 0.05 * (part * 8.0).min(1.0) * (1.0 - smooth((part - 0.68) / 0.06));
    // How far the rope has moved towards the winners, in units.
    let moved = heave + side * (0.03 * smooth(part / 0.4) + 0.12 * smooth((part - 0.45) / 0.38)) * (1.0 - again);
    let middle = w / 2.0 + moved * u;
    let tall = u * 0.36;
    let rope = floor - tall * 0.5;
    let mut men = Vec::with_capacity(6);
    for team in [-1.0f32, 1.0] {
        let shirt = if team < 0.0 { [0.2, 0.4, 0.95] } else { [0.95, 0.3, 0.25] };
        let losing = if team == side { 0.0 } else { won };
        for k in (0..3).rev() {
            let station = w / 2.0 + team * u * (0.25 + 0.165 * k as f32);
            let effort = (time * 4.6 + k as f32 * 0.9 + team).sin();
            // Feet stay put, then lift and shift as the body is dragged.
            let step = tall * 0.2;
            let plant = |phase: f32| {
                let q = moved * u / step + phase;
                let part = smooth((q - q.floor() - 0.65) / 0.35);
                ((q.floor() + part - phase) * step, (part * PI).sin() * tall * 0.07)
            };
            // Leaning back away from the middle, harder on each heave.
            let lean = 0.62 + 0.13 * effort - team * heave * 3.0;
            let lean = lean * (1.0 - losing) - 1.25 * losing;
            let back = team;
            let hip = (station + moved * u + back * tall * (0.06 + 0.03 * effort) * (1.0 - losing), floor - tall * (0.33 - 0.02 * effort) + losing * tall * 0.2);
            let neck = (hip.0 + back * lean.sin() * tall * 0.3, hip.1 - lean.cos() * tall * 0.3);
            let feet = std::array::from_fn(|i| {
                let (shift, lift) = plant(k as f32 * 0.31 + i as f32 * 0.5);
                let ahead = if i == 0 { 0.2 } else { 0.36 };
                let dug = (station + shift - team * tall * ahead, floor - lift);
                // Fallen: the legs trail out behind.
                let fallen = (hip.0 + back * tall * (0.3 + 0.1 * i as f32), floor - 4.0);
                lerp(dug, fallen, losing)
            });
            let shoulder = lerp(neck, hip, 0.08);
            let hands = std::array::from_fn(|i| {
                let grip = (shoulder.0 - team * tall * (0.2 + 0.07 * i as f32), rope);
                let sprawl = (shoulder.0 - team * tall * (0.22 + 0.05 * i as f32), floor - 6.0);
                lerp(grip, sprawl, losing)
            });
            men.push(Athlete { tall, face: -team, hip, neck, feet, hands, shirt, shorts: [0.18, 0.2, 0.36] });
        }
    }
    for man in &men {
        canvas.shadow(man.hip.0, floor + 3.0, tall * 0.24, tall * 0.04, 0.4);
        man.leg(canvas, 0);
        man.arm(canvas, 0);
        man.body(canvas);
        man.leg(canvas, 1);
        // Grit thrown up by heels that are being dragged.
        for i in 0..3 {
            let age = (time * 1.7 + i as f32 / 3.0 + man.hip.0 * 0.013).fract();
            canvas.dot(man.feet[1].0 - man.face * age * tall * 0.14, floor - (age * PI).sin() * tall * 0.07, 2.2, [0.4, 0.27, 0.14], 1.0 - age);
        }
    }
    // The rope runs from the last pair of hands on one side to the other.
    let sag = |x: f32| {
        let fallen = if (x - middle) * side < 0.0 { won } else { 0.0 };
        rope + fallen * (tall * 0.44) * (((x - middle).abs() - u * 0.1) / (u * 0.3)).clamp(0.0, 1.0)
    };
    let (from, to) = (middle - u * 0.69, middle + u * 0.69);
    let mut last = (from, sag(from));
    for i in 1..=48 {
        let x = from + (to - from) * i as f32 / 48.0;
        let next = (x, sag(x));
        canvas.line(last, next, 3.2, [0.72, 0.56, 0.3], 1.0);
        if i % 2 == 0 {
            canvas.line((x - 2.0, next.1 - 3.0), (x + 2.0, next.1 + 3.0), 0.8, [0.45, 0.32, 0.14], 1.0);
        }
        last = next;
    }
    canvas.polygon(&[(middle - 10.0, rope), (middle + 10.0, rope), (middle + 4.0, rope + 30.0), (middle - 7.0, rope + 27.0)], [0.9, 0.15, 0.2], 1.0);
    for man in &men {
        man.arm(canvas, 1);
    }
    if won > 0.3 && again < 0.3 {
        for i in 0..30 {
            let age = (hash(i, 4) + time * 1.3).fract();
            let x = middle - side * u * (0.02 + 0.2 * hash(i, 5)) + (hash(i, 6) - 0.5) * age * u * 0.1;
            canvas.dot(x, floor - (age * PI).sin() * u * 0.09 * hash(i, 7), 3.0, [0.35, 0.22, 0.12], won);
        }
    }
    let words = match (part > 0.8 && part < 0.95, side < 0.0) {
        (false, _) => "Tug of war",
        (true, true) => "Blue wins!",
        (true, false) => "Red wins!",
    };
    caption(canvas, words, 40, w / 2.0, 14.0, [0.1, 0.1, 0.35]);
}

pub(crate) fn catcher(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.35, 0.65, 0.95], [0.85, 0.95, 0.9], y));
        ground(canvas, h * 0.88, [0.28, 0.55, 0.22]);
        for side in [0.04, 0.96] {
            canvas.polygon(&[(w * side - 24.0, h * 0.9), (w * side - 12.0, h * 0.2), (w * side + 12.0, h * 0.2), (w * side + 24.0, h * 0.9)], [0.45, 0.27, 0.13], 1.0);
            canvas.line((w * side, h * 0.3), (w / 2.0, h * 0.06), 9.0, [0.45, 0.27, 0.13], 1.0);
        }
        for i in 0..260 {
            let x = hash(i, 70) * w;
            let y = hash(i, 71) * h * 0.13 + ((x / w - 0.5) * 2.0).powi(4) * h * 0.14 * hash(i, 72);
            let tone = mix([0.1, 0.38, 0.12], [0.35, 0.68, 0.2], hash(i, 73));
            canvas.dot(x, y, 16.0 + hash(i, 74) * 24.0, tone, 1.0);
        }
    });
    const EVERY: f32 = 1.3;
    let (drop, part) = round(time, EVERY);
    let at = |n: i32| w * (0.14 + 0.72 * hash(n, 1));
    let caught = |n: i32| hash(n + 1, 9) < 0.85;
    let rest = |n: i32| at(n) + if caught(n) { 0.0 } else { 110.0 };
    let from = if drop == 0 { w / 2.0 } else { rest(drop - 1) };
    let go = (part * 1.45).min(1.0);
    let basket = from + (rest(drop) - from) * go * go * (3.0 - 2.0 * go);
    let walking = (go < 1.0 && (rest(drop) - from).abs() > 20.0).then_some(time * 12.0);
    canvas.shadow(basket, h * 0.9, 80.0, 9.0, 0.4);
    let hands = [(basket - 40.0, h * 0.62), (basket + 40.0, h * 0.62)];
    person(canvas, basket, h * 0.9, h * 0.24, walking, [0.9, 0.35, 0.2], Some(hands));
    let fruit = |canvas: &mut Canvas, n: i32, x: f32, y: f32| {
        let colour = [[0.95, 0.15, 0.15], [1.0, 0.65, 0.05], [0.65, 0.85, 0.15]][(n.rem_euclid(3)) as usize];
        canvas.sphere(x, y, 22.0, colour, (-1.0, -1.0));
        canvas.line((x, y - 20.0), (x + 4.0, y - 32.0), 2.0, [0.25, 0.16, 0.05], 1.0);
        canvas.ellipse(x + 13.0, y - 29.0, 10.0, 5.0, [0.2, 0.55, 0.15], 1.0);
    };
    // Some wait on the branches.
    for k in 2..6 {
        let n = drop + k;
        let sway = (time * 2.0 + n as f32).sin() * 3.0;
        fruit(canvas, n, at(n) + sway, h * 0.13);
    }
    let fall = h * (0.13 + 0.5 * part * part);
    let ground_at = if caught(drop) { h * 0.62 } else { h * 0.88 };
    fruit(canvas, drop, at(drop), fall.min(ground_at));
    canvas.polygon(&[(basket - 52.0, h * 0.62), (basket + 52.0, h * 0.62), (basket + 36.0, h * 0.69), (basket - 36.0, h * 0.69)], [0.72, 0.48, 0.2], 1.0);
    for i in 0..=8 {
        let x = basket - 44.0 + i as f32 * 11.0;
        canvas.line((x, h * 0.63), (basket + (x - basket) * 0.72, h * 0.685), 1.5, [0.45, 0.28, 0.1], 1.0);
    }
    canvas.rect(basket - 56.0, h * 0.61, 112.0, 8.0, [0.55, 0.35, 0.14], 1.0);
    // About the share that are caught.
    caption(canvas, &format!("Fruit caught {}", drop * 17 / 20), 30, w / 2.0, 14.0, WHITE);
}
