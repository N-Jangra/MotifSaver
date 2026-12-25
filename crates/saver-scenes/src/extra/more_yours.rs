//! Further ways to show your own words, sayings and countdown.

use super::yours::{days_left, wrapped, Words, Yours};
use crate::anim::{caption, letter, size, sky, smooth};
use crate::art::{mix, Backdrop};
use crate::draw::{font, rainbow, text, Rgb};
use crate::{hash, Canvas, Scene};
use chrono::{Datelike, Local};
use std::f32::consts::{PI, TAU};

/// Breaks words into lines and picks the largest character size, up to
/// `largest`, at which they fit a box. `advance` and `leading` are the width of
/// a character and the height of a line, as parts of the size.
pub(crate) fn arrange(words: &str, wide: f32, tall: f32, largest: f32, advance: f32, leading: f32) -> (Vec<String>, f32) {
    let mut big = largest.max(4.0);
    loop {
        let room = ((wide / (big * advance)) as usize).max(1);
        // A word longer than a line is only split once the letters are small.
        let longest = words.split(|c: char| c == '|' || c.is_whitespace()).map(|w| w.chars().count()).max().unwrap_or(0);
        if longest <= room || big <= largest * 0.25 {
            let mut lines = Vec::new();
            for line in wrapped(words, room) {
                let chars: Vec<char> = line.chars().collect();
                lines.extend(chars.chunks(room).map(|c| c.iter().collect::<String>().trim().to_string()));
            }
            lines.retain(|l| !l.is_empty());
            if lines.len() as f32 * big * leading <= tall || big <= 4.0 {
                return (lines, big.floor().max(4.0));
            }
        }
        big *= 0.92;
    }
}

/// The message as one run of words, its line breaks kept.
pub(crate) fn said(words: &Words) -> String {
    words.message.join("|")
}

/// Lines centred on (x, y).
pub(crate) fn centred(canvas: &mut Canvas, lines: &[String], big: f32, leading: f32, x: f32, y: f32, colour: Rgb) {
    let top = y - lines.len() as f32 * big * leading / 2.0 + big * (leading / 2.0 - 0.62);
    for (i, line) in lines.iter().enumerate() {
        caption(canvas, line, big as u32, x, top + i as f32 * big * leading, colour);
    }
}

/// A point inside the letters of the name.
pub(crate) struct Point {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) line: usize,
}

/// Points `step` apart filling the name, ordered line by line, left to right.
pub(crate) fn name_points(name: &str, w: f32, h: f32, cy: f32, tall: f32, step: usize) -> (Vec<Point>, f32) {
    let (lines, big) = arrange(name, w * 0.9, tall, h * 0.3, 0.68, 1.2);
    let mut points = Vec::new();
    let Some(face) = font() else { return (points, big) };
    for (n, line) in lines.iter().enumerate() {
        let mut mask = text(face, line, big);
        if mask.width as f32 > w * 0.94 {
            mask = text(face, line, big * w * 0.94 / mask.width as f32);
        }
        let left = (w - mask.width as f32) / 2.0;
        let middle = cy + (n as f32 - (lines.len() as f32 - 1.0) / 2.0) * big * 1.2;
        let top = middle - big * 0.64;
        for x in (0..mask.width).step_by(step) {
            for y in (0..mask.height).step_by(step) {
                if mask.alpha[y * mask.width + x] > 110 {
                    points.push(Point { x: left + x as f32, y: top + y as f32, line: n });
                }
            }
        }
    }
    (points, big)
}

fn name_swarm(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.01, 0.03, 0.08], [0.02, 0.09, 0.09]);
    let (w, h) = size(canvas);
    let (points, big) = name_points(&words.logo, w, h, h / 2.0, h * 0.75, 4);
    let step = if big < 60.0 { 0.95 } else { 1.0 };
    let age = time.rem_euclid(12.0);
    for (i, p) in points.iter().enumerate() {
        let i = i as i32;
        // Each flies in from its own place, rests in the letter and leaves.
        let come = smooth((age - hash(i, 1) * 1.6) / 2.6);
        let go = smooth((age - 9.6 - hash(i, 2) * 0.8) / 1.6);
        let held = come * (1.0 - go);
        let drift = time * (0.3 + hash(i, 3)) + hash(i, 4) * TAU;
        let free = (hash(i, 5) * w + drift.sin() * 30.0, hash(i, 6) * h + drift.cos() * 30.0);
        let x = free.0 + (p.x - free.0) * held + (time * 3.0 + i as f32).sin() * 0.8;
        let y = free.1 + (p.y - free.1) * held + (time * 2.6 + i as f32).cos() * 0.8;
        let pulse = 0.75 + 0.25 * (time * 2.0 - p.x * 0.015).sin();
        let colour = mix([0.5, 0.85, 0.45], [1.0, 0.95, 0.5], hash(i, 7));
        // Only some of those flying free are shown, so the sky is not a fog.
        let seen = if i % 6 == 0 { 1.0 } else { held };
        if seen > 0.02 {
            canvas.dot(x, y, step * (1.3 + hash(i, 8)), colour.map(|c| c * pulse), seen);
            if i % 23 == 0 {
                canvas.glow(x, y, 11.0, colour, 0.35 * seen);
            }
        }
    }
}

fn skywriting(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.1, 0.34, 0.72], [0.62, 0.8, 0.95], y));
        for i in 0..14 {
            let k = i % 7;
            let x = hash(k, 71) * w + (i / 7) as f32 * 34.0;
            canvas.ellipse(x, h * 0.93 - hash(i, 72) * h * 0.05, h * 0.16, h * 0.06, [0.95, 0.97, 1.0], 0.5);
        }
    });
    let (points, big) = name_points(&words.logo, w, h, h * 0.46, h * 0.64, 3);
    let age = time.rem_euclid(14.0);
    let written = (age / 9.0).min(1.0) * points.len() as f32;
    let fade = 1.0 - smooth((age - 12.5) / 1.5);
    for (i, p) in points.iter().take(written as usize).enumerate() {
        let i_ = i as i32;
        // Fresh smoke is small and bright, then spreads and drifts.
        let old = ((written - i as f32) / points.len() as f32 * 3.0).min(1.0);
        let x = p.x + old * (hash(i_, 73) - 0.5) * 3.0 + (p.y * 0.05 + time).sin() * old * 1.5;
        let y = p.y + old * (hash(i_, 74) - 0.5) * 3.0;
        canvas.dot(x, y, 2.0 + old * big * 0.008, [1.0, 1.0, 1.0], (0.85 - old * 0.25) * fade);
    }
    // The plane stays at the end of the smoke, then flies off.
    if let Some(last) = points.get((written as usize).saturating_sub(1)) {
        let off = smooth((age - 9.0) / 3.0);
        let x = last.x + off * (w * 1.15 - last.x);
        let y = last.y - off * h * 0.25 + (time * 9.0).sin() * 1.5;
        let s = h * 0.035;
        let red = [0.86, 0.16, 0.12];
        canvas.polygon(&[(x - s * 1.2, y), (x - s * 1.6, y - s), (x - s * 0.9, y - s * 0.1)], red, 1.0);
        canvas.pill(x - s * 1.3, y - s * 0.35, s * 2.6, s * 0.7, [0.7, 0.1, 0.1], red);
        canvas.polygon(&[(x + s * 0.3, y), (x - s * 0.6, y + s * 1.2), (x - s * 0.2, y)], [0.95, 0.8, 0.2], 1.0);
        canvas.dot(x + s * 0.45, y - s * 0.3, s * 0.25, [0.75, 0.92, 1.0], 1.0);
        canvas.ellipse(x + s * 1.35, y, s * 0.12, s * 0.75 * (time * 23.0).sin().abs().max(0.2), [0.15; 3], 0.8);
    }
}

fn liquid(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.07, 0.07, 0.12], [0.02, 0.02, 0.04]);
    let (w, h) = size(canvas);
    let (points, big) = name_points(&words.logo, w, h, h / 2.0, h * 0.75, 1);
    let lines = points.last().map_or(1, |p| p.line + 1) as f32;
    let top = h / 2.0 - lines * big * 0.6;
    let bottom = h / 2.0 + lines * big * 0.6;
    let age = time.rem_euclid(14.0);
    let full = smooth(age / 8.0) * (1.0 - smooth((age - 11.5) / 2.5));
    let level = bottom + big * 0.1 - (bottom - top + big * 0.2) * full;
    let hue = 0.5 + (time / 14.0).floor() * 0.17;
    let (high, low) = (rainbow(hue), rainbow(hue + 0.14));
    let wave = |x: f32| level + (x * 0.03 + time * 3.0).sin() * big * 0.05 + (x * 0.071 - time * 2.0).sin() * big * 0.025;
    for p in &points {
        let surface = wave(p.x);
        let colour = if p.y < surface {
            [0.24, 0.25, 0.33]
        } else if p.y < surface + 3.0 {
            [0.95, 0.98, 1.0]
        } else {
            mix(mix(high, [1.0; 3], 0.5), mix(low, [1.0; 3], 0.3), (p.y - surface) / (big * 1.2))
        };
        canvas.blend(p.x as i32, p.y as i32, colour, 1.0);
    }
    // Bubbles rise through the letters that are under the surface.
    if !points.is_empty() {
        for i in 0..90 {
            let p = &points[(hash(i, 81) * (points.len() - 1) as f32) as usize];
            let y = p.y - (time * (0.6 + hash(i, 82))).fract() * big * 0.4;
            if y > wave(p.x) + 6.0 {
                canvas.dot(p.x + (time * 3.0 + i as f32).sin() * 2.0, y, 1.0 + hash(i, 83) * 1.8, [1.0; 3], 0.55);
            }
        }
    }
}

fn toy_blocks(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.98, 0.88, 0.72], [0.9, 0.72, 0.6]);
    let (w, h) = size(canvas);
    canvas.rect(0.0, h * 0.86, w, h * 0.14, [0.55, 0.35, 0.22], 1.0);
    canvas.rect(0.0, h * 0.86, w, 4.0, [0.75, 0.52, 0.33], 1.0);
    let (lines, cell) = arrange(&words.logo, w * 0.92, h * 0.76, h * 0.2, 1.06, 1.06);
    let many: usize = lines.iter().map(|l| l.chars().count()).sum();
    let gap = (3.0 / many.max(1) as f32).min(0.3);
    let age = time.rem_euclid(many as f32 * gap + 8.0);
    let mut n = 0;
    for (row, line) in lines.iter().enumerate() {
        let count = line.chars().count() as f32;
        let floor = h * 0.86 - (lines.len() - 1 - row) as f32 * cell * 1.06;
        for (i, c) in line.chars().enumerate() {
            // The lower rows land first.
            let turn: usize = lines[row + 1..].iter().map(|l| l.chars().count()).sum::<usize>() + i;
            n += 1;
            if c == ' ' {
                continue;
            }
            let t = age - turn as f32 * gap;
            if t < 0.0 {
                continue;
            }
            let fall = (t / 0.7).min(1.0);
            let bounce = if t > 0.7 && t < 1.1 { ((t - 0.7) / 0.4 * PI).sin() * cell * 0.14 } else { 0.0 };
            let leave = (age - many as f32 * gap - 6.5 - i as f32 * 0.03).max(0.0);
            let x = w / 2.0 + (i as f32 - (count - 1.0) / 2.0) * cell * 1.06 + leave * leave * w * 0.9;
            let y = -cell + (floor - cell / 2.0 + cell) * fall * fall - bounce;
            let colour = rainbow(n as f32 * 0.137).map(|v| v * 0.62 + 0.18);
            let half = cell / 2.0;
            canvas.rect(x - half + cell * 0.08, y - half + cell * 0.08, cell, cell, [0.0; 3], 0.2);
            canvas.rect(x - half, y - half, cell, cell, colour.map(|v| v * 0.75), 1.0);
            canvas.rect(x - half + cell * 0.1, y - half + cell * 0.1, cell * 0.8, cell * 0.8, [0.99, 0.95, 0.85], 1.0);
            letter(canvas, c, (cell * 0.72) as u32, x, y, colour.map(|v| v * 0.7));
        }
    }
}

fn spotlight(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.clear([0.025, 0.02, 0.03]);
        for row in 0..(h / 30.0) as i32 + 1 {
            for column in -1..(w / 70.0) as i32 + 1 {
                let x = column as f32 * 70.0 + if row % 2 == 0 { 0.0 } else { 35.0 };
                let tone = 0.07 + 0.03 * hash(column, row);
                canvas.rect(x + 2.0, row as f32 * 30.0 + 2.0, 66.0, 26.0, [tone, tone * 0.65, tone * 0.65], 1.0);
            }
        }
    });
    let (lines, big) = arrange(&words.logo, w * 0.88, h * 0.7, h * 0.24, 0.62, 1.3);
    let lamps = [(0.0f32, [1.0, 0.82, 0.55]), (2.6, [0.55, 0.75, 1.0])].map(|(phase, colour)| {
        let x = w * (0.5 + 0.38 * (time * 0.7 + phase).sin());
        let y = h * (0.5 + 0.17 * (time * 1.1 + phase).cos());
        (x, y, colour)
    });
    let reach = h * 0.34;
    for (i, &(x, y, colour)) in lamps.iter().enumerate() {
        let from = w * if i == 0 { 0.08 } else { 0.92 };
        canvas.polygon(&[(from - 8.0, h), (x - reach * 0.6, y), (x + reach * 0.6, y), (from + 8.0, h)], colour, 0.07);
        canvas.glow(x, y, reach, colour, 0.45);
        canvas.dot(from, h - 4.0, h * 0.03, mix(colour, [1.0; 3], 0.4), 1.0);
    }
    // Now and then all the lights come up.
    let age = time.rem_euclid(12.0);
    let house = smooth((age - 8.0) / 0.8) * (1.0 - smooth((age - 11.0) / 1.0));
    let top = h / 2.0 - lines.len() as f32 * big * 0.65;
    for (row, line) in lines.iter().enumerate() {
        let y = top + (row as f32 + 0.5) * big * 1.3;
        let left = (w - line.chars().count() as f32 * big * 0.62) / 2.0;
        for (i, c) in line.chars().enumerate() {
            let x = left + (i as f32 + 0.5) * big * 0.62;
            let mut colour = [0.2, 0.17, 0.2];
            for &(lx, ly, light) in &lamps {
                let near = smooth(1.5 - (x - lx).hypot(y - ly) / reach * 1.4);
                colour = mix(colour, light, near);
            }
            colour = mix(colour, [1.0, 0.95, 0.85], house);
            letter(canvas, c, big as u32, x + 3.0, y + 4.0, [0.0; 3]);
            letter(canvas, c, big as u32, x, y, colour);
        }
    }
}

fn lightbox(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.16, 0.2, 0.26], [0.07, 0.08, 0.12]);
    let (w, h) = size(canvas);
    canvas.rect(0.0, h * 0.89, w, h * 0.11, [0.3, 0.18, 0.11], 1.0);
    let glow = 0.95 + 0.05 * (time * 2.3).sin();
    canvas.glow(w / 2.0, h / 2.0, w.min(h * 1.8) * 0.6, [1.0, 0.85, 0.6], 0.22 * glow);
    let (bw, bh) = (w * 0.88, h * 0.76);
    let (x, y) = ((w - bw) / 2.0, h * 0.89 - bh);
    canvas.rect(x, y, bw, bh, [0.05, 0.05, 0.06], 1.0);
    canvas.rect(x + 14.0, y + 14.0, bw - 28.0, bh - 28.0, [1.0, 0.95, 0.83].map(|v| v * glow), 1.0);
    let (lines, big) = arrange(&said(words), bw - 60.0, bh - 60.0, h * 0.15, 0.68, 1.4);
    let rows = ((bh - 28.0) / (big * 1.4)) as i32;
    let first = y + bh / 2.0 - rows as f32 * big * 0.7;
    for r in 0..=rows {
        canvas.rect(x + 14.0, first + r as f32 * big * 1.4 - 1.0, bw - 28.0, 2.0, [0.6, 0.55, 0.45], 0.55);
    }
    // The letters are slotted in one at a time.
    let total: usize = lines.iter().map(|l| l.chars().count()).sum();
    let pace = (4.0 / total.max(1) as f32).min(0.14);
    let age = time.rem_euclid(total as f32 * pace + 9.0);
    let top = y + bh / 2.0 - lines.len() as f32 * big * 0.7;
    let mut n = 0;
    for (row, line) in lines.iter().enumerate() {
        let left = x + (bw - line.chars().count() as f32 * big * 0.68) / 2.0;
        for (i, c) in line.chars().enumerate() {
            let t = ((age - n as f32 * pace) / 0.35).clamp(0.0, 1.0);
            n += 1;
            if c == ' ' || t <= 0.0 {
                continue;
            }
            let lx = left + (i as f32 + 0.5) * big * 0.68;
            let ly = top + (row as f32 + 0.5) * big * 1.4 - (1.0 - smooth(t)) * big * 0.6;
            let colour = if hash(n, 91) > 0.86 { [0.75, 0.1, 0.12] } else { [0.08, 0.07, 0.09] };
            canvas.rect(lx - big * 0.31, ly - big * 0.58, big * 0.62, big * 1.16, [1.0; 3], 0.4 * t);
            letter(canvas, c, big as u32, lx, ly, colour);
        }
    }
}

fn road_sign(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.01, 0.02, 0.09], [0.12, 0.12, 0.25], y));
        for i in 0..120 {
            canvas.dot(hash(i, 101) * w, hash(i, 102) * h * 0.6, 0.8, [0.9, 0.92, 1.0], 0.6);
        }
        let ridge: Vec<(f32, f32)> = (0..=16).map(|i| (w * i as f32 / 16.0, h * (0.74 - 0.09 * hash(i, 103)))).chain([(w, h), (0.0, h)]).collect();
        canvas.polygon(&ridge, [0.03, 0.05, 0.09], 1.0);
    });
    canvas.rect(0.0, h * 0.82, w, h * 0.18, [0.09, 0.09, 0.11], 1.0);
    let dash = w / 7.0;
    for i in 0..9 {
        let x = i as f32 * dash - (time * w * 0.35).rem_euclid(dash);
        canvas.rect(x, h * 0.91, dash * 0.45, 6.0, [0.9, 0.85, 0.5], 1.0);
    }
    let (sw, sh) = (w * 0.86, h * 0.6);
    let (x, y) = ((w - sw) / 2.0, h * 0.09);
    for post in [0.2, 0.8] {
        canvas.rect(x + sw * post - 7.0, y + sh, 14.0, h * 0.83 - y - sh, [0.4, 0.42, 0.46], 1.0);
    }
    canvas.rect(x, y, sw, sh, [0.85, 0.9, 0.88], 1.0);
    canvas.rect(x + 6.0, y + 6.0, sw - 12.0, sh - 12.0, [0.0, 0.34, 0.22], 1.0);
    let (lines, big) = arrange(&said(words), sw - 70.0, sh - 60.0, h * 0.14, 0.62, 1.35);
    centred(canvas, &lines, big, 1.35, w / 2.0, y + sh / 2.0, [0.95, 0.98, 0.95]);
    // Headlights of a passing car light the sign up.
    let age = (time / 7.0).rem_euclid(1.0);
    let car = -w * 0.3 + age * w * 1.6;
    canvas.glow(car + h * 0.1, y + sh * 0.6, h * 0.45, [1.0, 0.95, 0.75], 0.16);
    canvas.polygon(&[(car, h * 0.87), (car + h * 0.45, h * 0.82), (car + h * 0.45, h * 0.95)], [1.0, 0.93, 0.65], 0.16);
    let s = h * 0.1;
    canvas.pill(car - s * 1.8, h * 0.85, s * 1.9, s * 0.55, [0.6, 0.08, 0.1], [0.85, 0.15, 0.15]);
    canvas.ellipse(car - s, h * 0.855, s * 0.55, s * 0.35, [0.5, 0.1, 0.12], 1.0);
    for wheel in [-1.45, -0.3] {
        canvas.dot(car + s * wheel, h * 0.85 + s * 0.55, s * 0.19, [0.01; 3], 1.0);
        canvas.dot(car + s * wheel, h * 0.85 + s * 0.55, s * 0.07, [0.6; 3], 1.0);
    }
    canvas.dot(car, h * 0.875, s * 0.08, [1.0, 1.0, 0.85], 1.0);
}

fn cross_stitch(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.clear([0.9, 0.86, 0.76]);
        for x in (0..w as i32).step_by(6) {
            canvas.rect(x as f32, 0.0, 1.0, h, [0.72, 0.66, 0.55], 0.35);
        }
        for y in (0..h as i32).step_by(6) {
            canvas.rect(0.0, y as f32, w, 1.0, [0.72, 0.66, 0.55], 0.35);
        }
        // A border of little flowers.
        let cross = |canvas: &mut Canvas, x: f32, y: f32, colour: Rgb| {
            canvas.line((x - 4.0, y - 4.0), (x + 4.0, y + 4.0), 1.5, colour, 1.0);
            canvas.line((x + 4.0, y - 4.0), (x - 4.0, y + 4.0), 1.5, colour, 1.0);
        };
        let (across, down) = (((w - 60.0) / 36.0).max(1.0) as i32, ((h - 60.0) / 36.0).max(1.0) as i32);
        let edge = (0..=across)
            .flat_map(|i| [30.0, h - 30.0].map(|y| (30.0 + (w - 60.0) * i as f32 / across as f32, y)))
            .chain((1..down).flat_map(|i| [30.0, w - 30.0].map(|x| (x, 30.0 + (h - 60.0) * i as f32 / down as f32))));
        for (x, y) in edge {
            for (dx, dy) in [(-9.0, 0.0), (9.0, 0.0), (0.0, -9.0), (0.0, 9.0)] {
                cross(canvas, x + dx, y + dy, [0.75, 0.2, 0.35]);
            }
            cross(canvas, x, y, [0.9, 0.65, 0.15]);
        }
    });
    let (points, big) = name_points(&said(words), w - 60.0, h, h / 2.0, h * 0.66, 1);
    // Keep the points on a grid of stitches, moved back to the middle.
    let cell = (big / 15.0).round().max(2.0) as i32;
    let stitches: Vec<&Point> = points.iter().filter(|p| (p.x as i32) % cell == 0 && (p.y as i32) % cell == 0).collect();
    let age = time.rem_euclid(15.0);
    let done = ((age / 9.0).min(1.0) * stitches.len() as f32) as usize;
    let r = cell as f32 * 0.5;
    let shown = 1.0 - smooth((age - 14.0) / 1.0);
    let threads = [[0.12, 0.22, 0.55], [0.6, 0.08, 0.2], [0.08, 0.4, 0.28], [0.42, 0.14, 0.45]];
    for p in &stitches {
        let at = (p.x + 30.0, p.y);
        canvas.dot(at.0, at.1, 0.8, [0.55, 0.5, 0.45], 0.7);
    }
    for p in stitches.iter().take(done) {
        let (x, y) = (p.x + 30.0, p.y);
        let colour = threads[p.line % threads.len()];
        let wide = (r * 0.34).max(0.7);
        canvas.line((x - r, y + r), (x + r, y - r), wide, colour.map(|c| c * 0.75), shown);
        canvas.line((x - r, y - r), (x + r, y + r), wide, colour, shown);
    }
    if let Some(p) = stitches.get(done) {
        let tip = (p.x + 30.0, p.y);
        let lift = (time * 9.0).sin().abs() * h * 0.03;
        let eye = (tip.0 + h * 0.09, tip.1 - h * 0.11 - lift);
        canvas.line((tip.0, tip.1 - lift), eye, 2.0, [0.45, 0.47, 0.52], 1.0);
        canvas.line(eye, (eye.0 + h * 0.08, eye.1 + h * 0.05), 1.0, threads[p.line % threads.len()], 1.0);
        canvas.dot(eye.0, eye.1, 3.5, [0.45, 0.47, 0.52], 1.0);
    }
}

fn bottle(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.98, 0.62, 0.42], [0.99, 0.86, 0.62]);
    let (w, h) = size(canvas);
    canvas.glow(w * 0.82, h * 0.2, h * 0.28, [1.0, 0.95, 0.7], 0.9);
    let surf = |x: f32, base: f32, phase: f32| base + (x * 0.018 + time * 1.4 + phase).sin() * h * 0.014;
    let water = |canvas: &mut Canvas, base: f32, phase: f32, colour: Rgb| {
        let mut x = 0.0;
        while x < w {
            let y = surf(x, base, phase);
            canvas.rect(x, y, 4.0, h - y, colour, 1.0);
            canvas.rect(x, y, 4.0, 3.0, [1.0, 0.95, 0.88], 0.8);
            x += 4.0;
        }
    };
    water(canvas, h * 0.6, 0.0, [0.1, 0.45, 0.58]);
    water(canvas, h * 0.72, 2.0, [0.06, 0.33, 0.48]);
    canvas.polygon(&[(0.0, h * 0.86), (w, h * 0.8), (w, h), (0.0, h)], [0.87, 0.72, 0.48], 1.0);
    for i in 0..250 {
        canvas.dot(hash(i, 111) * w, h * (0.87 + 0.13 * hash(i, 112)), 1.2, [0.68, 0.52, 0.32], 0.7);
    }
    // The bottle washes in, then its note unrolls.
    let age = time.rem_euclid(16.0);
    let come = smooth(age / 3.5);
    let s = h * 0.09;
    let (x, y) = (-s * 3.0 + (w * 0.14 + s * 3.0) * come, h * 0.87 + (1.0 - come) * (time * 4.0).sin() * s * 0.3);
    let tilt = (1.0 - come) * (time * 2.5).sin() * 0.4 - 0.12;
    let at = |dx: f32, dy: f32| (x + (dx * tilt.cos() - dy * tilt.sin()) * s, y + (dx * tilt.sin() + dy * tilt.cos()) * s);
    let glass = [at(-1.4, -0.55), at(0.6, -0.55), at(1.1, -0.2), at(1.9, -0.2), at(1.9, 0.2), at(1.1, 0.2), at(0.6, 0.55), at(-1.4, 0.55)];
    canvas.polygon(&glass, [0.15, 0.55, 0.35], 0.85);
    canvas.polygon(&[at(1.9, -0.24), at(2.3, -0.2), at(2.3, 0.2), at(1.9, 0.24)], [0.55, 0.36, 0.18], 1.0);
    canvas.line(at(-1.2, -0.33), at(0.4, -0.33), s * 0.07, [0.75, 1.0, 0.85], 0.8);
    let open = smooth((age - 3.8) / 1.6) * (1.0 - smooth((age - 14.8) / 1.2));
    if open <= 0.0 {
        return;
    }
    let (pw, ph) = (w * 0.84, h * 0.68);
    let tall = ph * open;
    let (left, top) = ((w - pw) / 2.0, h * 0.42 - tall / 2.0);
    canvas.rect(left + 8.0, top + 10.0, pw, tall, [0.2, 0.1, 0.05], 0.3);
    canvas.rect(left, top, pw, tall, [0.97, 0.91, 0.74], 1.0);
    for edge in [top, top + tall] {
        canvas.pill(left - 14.0, edge - 11.0, pw + 28.0, 22.0, [0.82, 0.68, 0.45], [0.9, 0.78, 0.55]);
    }
    let (lines, big) = arrange(&said(words), pw - 60.0, ph - 70.0, h * 0.13, 0.62, 1.4);
    let first = h * 0.42 - lines.len() as f32 * big * 0.7;
    for (i, line) in lines.iter().enumerate() {
        let y = first + i as f32 * big * 1.4;
        if y > top + 4.0 && y + big * 1.2 < top + tall {
            caption(canvas, line, big as u32, w / 2.0, y + big * 0.08, [0.27, 0.15, 0.08]);
        }
    }
}

fn fortune(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.45, 0.05, 0.08], [0.18, 0.01, 0.04]);
    let (w, h) = size(canvas);
    let turn = (time / 11.0).floor();
    let age = time.rem_euclid(11.0);
    let which = (turn.max(0.0) as usize) % words.quotes.len();
    for i in 0..40 {
        let y = (hash(i, 121) * h - time * (6.0 + 10.0 * hash(i, 122))).rem_euclid(h);
        canvas.dot(hash(i, 123) * w, y, 1.0 + 2.0 * hash(i, 124), [1.0, 0.8, 0.35], 0.35);
    }
    let cracked = smooth((age - 1.8) / 0.8) * (1.0 - smooth((age - 9.8) / 1.0));
    let shake = if age > 0.8 && age < 1.8 { (age * 40.0).sin() * h * 0.008 } else { 0.0 };
    let s = h * 0.2;
    let y = h * (0.5 + 0.26 * cracked);
    canvas.shadow(w / 2.0, h * 0.9, s * (1.3 + cracked), s * 0.16, 0.45);
    for side in [-1.0f32, 1.0] {
        let cx = w / 2.0 + shake + side * cracked * s * 1.25;
        let lean = side * cracked * 0.35;
        // Half of a folded crescent.
        let shape: Vec<(f32, f32)> = (0..=20)
            .map(|k| {
                let a = k as f32 / 20.0 * PI;
                (side * a.sin() * s * 1.1, -a.cos() * s * 0.62)
            })
            .chain((0..=8).map(|k| {
                let v = 1.0 - k as f32 / 8.0;
                let y = (v * 2.0 - 1.0) * s * 0.62;
                (side * s * 0.16 * (1.0 - (y / (s * 0.62)).powi(2)), y)
            }))
            .map(|(px, py)| (cx + px * lean.cos() - py * lean.sin(), y + px * lean.sin() + py * lean.cos()))
            .collect();
        canvas.polygon(&shape, [0.88, 0.6, 0.24], 1.0);
        for k in 0..20 {
            canvas.line(shape[k], shape[k + 1], 3.0, [0.97, 0.76, 0.38], 1.0);
        }
        for k in 0..24 {
            let px = cx + side * hash(k, 125) * s * 0.7;
            let py = y + (hash(k, 126) - 0.5) * s * 0.7;
            canvas.dot(px, py, 2.0, [0.7, 0.42, 0.14], 0.6);
        }
    }
    if cracked <= 0.0 {
        return;
    }
    let (full, ph) = (w * 0.9, h * 0.44);
    let pw = full * cracked;
    let (left, top) = ((w - pw) / 2.0, h * 0.1);
    canvas.rect(left + 6.0, top + 8.0, pw, ph, [0.0; 3], 0.35);
    canvas.rect(left, top, pw, ph, [0.99, 0.97, 0.92], 1.0);
    for edge in [left + 12.0, left + pw - 16.0] {
        canvas.rect(edge, top + 12.0, 4.0, ph - 24.0, [0.75, 0.12, 0.15], 0.8);
    }
    if cracked > 0.98 {
        let (lines, big) = arrange(&words.quotes[which], full - 80.0, ph - 40.0, h * 0.1, 0.62, 1.35);
        let ink = smooth((age - 2.6) / 0.8);
        centred(canvas, &lines, big, 1.35, w / 2.0, top + ph / 2.0, mix([0.99, 0.97, 0.92], [0.2, 0.08, 0.12], ink));
    }
}

fn book(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.2, 0.11, 0.07], [0.09, 0.05, 0.03]);
    let (w, h) = size(canvas);
    canvas.glow(w / 2.0, h * 0.2, h * 0.9, [1.0, 0.75, 0.4], 0.22);
    let half = w * 0.45;
    let (mid, top, tall) = (w / 2.0, h * 0.09, h * 0.8);
    canvas.rect(mid - half - 14.0, top - 4.0, half * 2.0 + 28.0, tall + 22.0, [0.35, 0.08, 0.1], 1.0);
    let paper = [0.96, 0.92, 0.82];
    let ink = [0.2, 0.14, 0.12];
    let many = words.quotes.len();
    let turn = (time / 10.0).floor().max(0.0) as usize;
    let age = time.rem_euclid(10.0);
    // How far the leaf has turned; it shows the next saying underneath.
    let flip = smooth((age - 8.6) / 1.4);
    let page = |canvas: &mut Canvas, n: usize, x: f32| {
        let (lines, big) = arrange(&words.quotes[n % many], half * 0.82, tall * 0.68, h * 0.085, 0.62, 1.45);
        centred(canvas, &lines, big, 1.45, x, top + tall * 0.47, ink);
        caption(canvas, &(n % many + 1).to_string(), (h * 0.04) as u32, x, top + tall * 0.91, ink);
        caption(canvas, "~ * ~", (h * 0.05) as u32, x, top + tall * 0.06, [0.6, 0.35, 0.2]);
    };
    let ornament = |canvas: &mut Canvas| {
        let x = mid - half / 2.0;
        let r = (half * 0.3).min(tall * 0.24);
        for i in 0..48 {
            let a = i as f32 / 48.0 * TAU + time * 0.15;
            let long = r * (0.75 + 0.25 * (a * 6.0 - time * 0.9).sin());
            canvas.line((x, top + tall / 2.0), (x + a.cos() * long, top + tall / 2.0 + a.sin() * long), 1.0, [0.65, 0.4, 0.2], 0.55);
        }
        canvas.dot(x, top + tall / 2.0, r * 0.32, paper, 1.0);
        canvas.sphere(x, top + tall / 2.0, r * 0.2, [0.55, 0.12, 0.14], (-1.0, -1.0));
    };
    canvas.rect(mid - half, top, half * 2.0, tall, paper, 1.0);
    ornament(canvas);
    page(canvas, turn + usize::from(flip > 0.0), mid + half / 2.0);
    if flip > 0.0 {
        let across = (flip * PI).cos() * half;
        let lift = (flip * PI).sin() * h * 0.06;
        let leaf = [(mid, top), (mid + across, top - lift), (mid + across, top + tall - lift), (mid, top + tall)];
        canvas.polygon(&leaf, paper.map(|c| c * (0.86 + 0.14 * (flip * 2.0 - 1.0).abs())), 1.0);
        canvas.line(leaf[1], leaf[2], 1.5, [0.6, 0.52, 0.4], 1.0);
    }
    for i in 0..24 {
        canvas.rect(mid - 24.0 + i as f32 * 2.0, top, 2.0, tall, [0.25, 0.15, 0.08], 0.3 * (1.0 - (i as f32 - 11.5).abs() / 12.0));
    }
}

fn quote_stars(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.01, 0.01, 0.06], [0.08, 0.05, 0.18]);
    let (w, h) = size(canvas);
    for i in 0..220 {
        let twinkle = 0.4 + 0.35 * (time * (1.0 + hash(i, 131)) + i as f32).sin();
        canvas.dot(hash(i, 132) * w, hash(i, 133) * h, 0.6 + hash(i, 134), [0.85, 0.9, 1.0], twinkle);
    }
    let turn = (time / 11.0).floor().max(0.0) as usize;
    let age = time.rem_euclid(11.0);
    // A shooting star between one saying and the next.
    let shoot = (age - 0.1) / 1.3;
    if (0.0..1.0).contains(&shoot) {
        let at = |p: f32| (w * (0.05 + 0.9 * p), h * (0.06 + 0.2 * p));
        for k in 0..30 {
            let p = shoot - k as f32 * 0.006;
            canvas.dot(at(p).0, at(p).1, 2.8 - k as f32 * 0.08, [1.0, 0.95, 0.8], 1.0 - k as f32 / 30.0);
        }
    }
    // Stars joined into a figure around the words, a new one each time.
    let seed = 140 + (turn % 50) as i32;
    let stars: Vec<(f32, f32)> = (0..11)
        .map(|i| {
            let a = i as f32 / 11.0 * TAU + (hash(i, seed) - 0.5) * 0.3;
            let out = 0.88 + 0.16 * hash(i, seed + 60);
            (w / 2.0 + a.cos() * w * 0.43 * out, h / 2.0 + a.sin() * h * 0.4 * out)
        })
        .collect();
    let leave = 1.0 - smooth((age - 10.0) / 1.0);
    let drawn = (age - 0.4) * 4.0;
    for (i, &from) in stars.iter().enumerate() {
        let part = (drawn - i as f32).clamp(0.0, 1.0);
        if part <= 0.0 {
            continue;
        }
        let to = stars[(i + 1) % stars.len()];
        let end = (from.0 + (to.0 - from.0) * part, from.1 + (to.1 - from.1) * part);
        canvas.line(from, end, 0.8, [0.5, 0.65, 1.0], 0.55 * leave);
    }
    for (i, &(x, y)) in stars.iter().enumerate() {
        let shown = (drawn - i as f32 + 0.5).clamp(0.0, 1.0) * leave;
        if shown > 0.0 {
            let r = h * 0.009 * (1.0 + 0.25 * (time * 3.0 + i as f32).sin());
            canvas.glow(x, y, r * 4.0, [0.6, 0.75, 1.0], 0.7 * shown);
            canvas.dot(x, y, r, [1.0, 0.97, 0.85], shown);
        }
    }
    let quote = &words.quotes[turn % words.quotes.len()];
    let (lines, big) = arrange(quote, w * 0.66, h * 0.54, h * 0.11, 0.62, 1.4);
    let total: usize = lines.iter().map(|l| l.chars().count()).sum();
    let top = h / 2.0 - lines.len() as f32 * big * 0.7;
    let mut n = 0;
    for (row, line) in lines.iter().enumerate() {
        let left = (w - line.chars().count() as f32 * big * 0.62) / 2.0;
        for (i, c) in line.chars().enumerate() {
            let shown = smooth((age - 1.2 - n as f32 / total.max(1) as f32 * 2.2) / 0.7) * leave;
            n += 1;
            if c != ' ' && shown > 0.02 {
                let colour = mix([0.04, 0.03, 0.11], [1.0, 0.93, 0.72], shown);
                let y = top + (row as f32 + 0.5) * big * 1.4 + (1.0 - shown) * big * 0.3;
                letter(canvas, c, big as u32, left + (i as f32 + 0.5) * big * 0.62, y, colour);
            }
        }
    }
}

/// Days left, with what they lead up to.
pub(crate) fn until(words: &Words) -> (i64, String) {
    let (days, name) = days_left(&words.countdown, Local::now().date_naive());
    (days, format!("{} until {name}", if days == 1 { "day" } else { "days" }))
}

fn tear_off(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.3, 0.45, 0.5], [0.14, 0.22, 0.28]);
    let (w, h) = size(canvas);
    canvas.dust(time);
    let (days, note) = until(words);
    let (pw, ph) = ((w * 0.8).min(h * 0.95), h * 0.8);
    let (x, y) = ((w - pw) / 2.0, h * 0.11);
    canvas.rect(x + 12.0, y + 16.0, pw, ph, [0.0; 3], 0.3);
    for k in (1..5).rev() {
        canvas.rect(x + k as f32 * 2.0, y + k as f32 * 4.0, pw, ph, [0.8, 0.78, 0.74].map(|c| c - k as f32 * 0.03), 1.0);
    }
    let sheet = |canvas: &mut Canvas, figure: i64| {
        canvas.rect(x, y, pw, ph, [0.98, 0.97, 0.94], 1.0);
        canvas.rect(x, y, pw, ph * 0.18, [0.8, 0.17, 0.17], 1.0);
        let today = Local::now().date_naive();
        let date = format!("{} {} {}", today.day(), today.format("%B"), today.year());
        let (lines, big) = arrange(&date, pw * 0.85, ph * 0.14, ph * 0.09, 0.62, 1.2);
        centred(canvas, &lines, big, 1.2, w / 2.0, y + ph * 0.11, [1.0; 3]);
        let figure = figure.to_string();
        let big = (pw * 0.8 / (figure.len() as f32 * 0.62)).min(ph * 0.5);
        caption(canvas, &figure, big as u32, w / 2.0, y + ph * 0.45 - big * 0.62, [0.14, 0.13, 0.18]);
        let (lines, big) = arrange(&note, pw * 0.86, ph * 0.26, ph * 0.056, 0.62, 1.3);
        centred(canvas, &lines, big, 1.3, w / 2.0, y + ph * 0.82, [0.35, 0.3, 0.35]);
    };
    sheet(canvas, days);
    // Yesterday's page tears away and drops.
    let age = (time + 4.0).rem_euclid(8.0);
    if age < 2.2 {
        let fall = smooth((age - 0.7) / 1.5);
        if fall <= 0.0 {
            sheet(canvas, days + 1);
        } else {
            let tilt = fall * 0.6;
            let (ox, oy) = (w / 2.0 + fall * fall * w * 0.25, y + ph / 2.0 + fall * fall * h * 1.3);
            let corner = |dx: f32, dy: f32| (ox + dx * tilt.cos() - dy * tilt.sin(), oy + dx * tilt.sin() + dy * tilt.cos());
            let (a, b) = (pw / 2.0, ph / 2.0);
            canvas.polygon(&[corner(-a, -b * 0.6), corner(a, -b * 0.6), corner(a, b), corner(-a, b)], [0.93, 0.91, 0.87], 1.0);
            let figure = (days + 1).to_string();
            let big = (pw * 0.8 / (figure.len() as f32 * 0.62)).min(ph * 0.5);
            caption(canvas, &figure, big as u32, ox, oy - big * 0.62, [0.3, 0.28, 0.32]);
        }
    }
    for ring in [0.22, 0.78] {
        canvas.pill(x + pw * ring - 8.0, y - 22.0, 16.0, 46.0, [0.55, 0.57, 0.6], [0.85, 0.87, 0.9]);
    }
}

fn launch(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.02, 0.03, 0.12], [0.3, 0.14, 0.26]);
    let (w, h) = size(canvas);
    let (days, note) = until(words);
    for i in 0..130 {
        canvas.dot(hash(i, 151) * w, hash(i, 152) * h * 0.75, 0.9, [0.9, 0.92, 1.0], 0.4 + 0.3 * (time * 2.0 + i as f32).sin());
    }
    canvas.rect(0.0, h * 0.88, w, h * 0.12, [0.06, 0.05, 0.08], 1.0);
    // The pad, its tower and the waiting rocket.
    let x = w * 0.8;
    let s = h * 0.06;
    let tower = x - s * 2.2;
    canvas.line((tower, h * 0.88), (tower, h * 0.24), 2.5, [0.55, 0.25, 0.2], 1.0);
    canvas.line((tower + s * 0.7, h * 0.88), (tower + s * 0.7, h * 0.24), 2.5, [0.55, 0.25, 0.2], 1.0);
    for k in 0..12 {
        let y = h * 0.88 - k as f32 * h * 0.053;
        canvas.line((tower, y), (tower + s * 0.7, y - h * 0.053), 1.2, [0.55, 0.25, 0.2], 1.0);
    }
    canvas.line((tower + s * 0.7, h * 0.4), (x - s * 0.6, h * 0.4), 2.0, [0.6; 3], 1.0);
    let base = h * 0.82;
    for side in [-1.0, 1.0] {
        canvas.polygon(&[(x + side * s * 0.6, base - s * 2.0), (x + side * s * 1.4, base + s * 0.4), (x + side * s * 0.6, base)], [0.8, 0.2, 0.18], 1.0);
    }
    canvas.rect(x - s * 0.7, base - s * 6.0, s * 1.4, s * 6.0, [0.9, 0.91, 0.95], 1.0);
    canvas.rect(x + s * 0.25, base - s * 6.0, s * 0.45, s * 6.0, [0.66, 0.68, 0.76], 1.0);
    let nose: Vec<(f32, f32)> = (0..=16)
        .map(|k| {
            let a = k as f32 / 16.0 * PI;
            (x - a.cos() * s * 0.7, base - s * 6.0 - a.sin().max(0.0).powf(1.4) * s * 2.0)
        })
        .collect();
    canvas.polygon(&nose, [0.8, 0.2, 0.18], 1.0);
    canvas.sphere(x, base - s * 4.6, s * 0.4, [0.3, 0.7, 0.95], (-1.0, -1.0));
    canvas.rect(x - s * 1.6, base + s * 0.4, s * 3.2, h * 0.88 - base - s * 0.4, [0.3, 0.3, 0.36], 1.0);
    // Venting steam.
    for i in 0..36 {
        let p = (time * 0.35 + hash(i, 153)).fract();
        let side = if i % 2 == 0 { 1.0 } else { -1.0 };
        let px = x + side * (s * 0.6 + p * s * 4.0 * hash(i, 154));
        canvas.dot(px, h * 0.87 - p * s * 1.2 * hash(i, 155), s * (0.2 + p * 0.7), [0.85, 0.85, 0.92], 0.35 * (1.0 - p));
    }
    // The count, on a board.
    let (bw, bh) = (w * 0.62, h * 0.7);
    let (bx, by) = (w * 0.04, h * 0.1);
    canvas.rect(bx, by, bw, bh, [0.02, 0.03, 0.05], 0.92);
    canvas.rect(bx, by, bw, 5.0, [1.0, 0.65, 0.15], 1.0);
    let amber = [1.0, 0.72, 0.2];
    let figure = format!("T-{days}");
    let big = (bw * 0.86 / (figure.len() as f32 * 0.62)).min(bh * 0.42);
    caption(canvas, &figure, big as u32, bx + bw / 2.0, by + bh * 0.32 - big * 0.62, amber);
    let (lines, big) = arrange(&note, bw * 0.9, bh * 0.32, h * 0.065, 0.62, 1.3);
    centred(canvas, &lines, big, 1.3, bx + bw / 2.0, by + bh * 0.67, [0.9, 0.93, 1.0]);
    for i in 0..20 {
        let on = i <= (time * 6.0).rem_euclid(24.0) as i32;
        let colour = if on { amber } else { [0.2, 0.16, 0.1] };
        canvas.rect(bx + bw * (0.05 + i as f32 * 0.045), by + bh * 0.9, bw * 0.032, bh * 0.035, colour, 1.0);
    }
}

fn cake(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.12, 0.06, 0.2], [0.26, 0.1, 0.24]);
    let (w, h) = size(canvas);
    let (days, note) = until(words);
    for i in 0..90 {
        let y = (hash(i, 161) * h + time * h * (0.02 + 0.04 * hash(i, 162))).rem_euclid(h);
        canvas.rect(hash(i, 163) * w + (time + i as f32).sin() * 8.0, y, 6.0, 6.0, rainbow(hash(i, 164)), 0.55);
    }
    let figure = days.to_string();
    let big = (w * 0.8 / (figure.len() as f32 * 0.62)).min(h * 0.24);
    caption(canvas, &figure, big as u32, w / 2.0, h * 0.04, [1.0, 0.9, 0.6]);
    let (lines, small) = arrange(&note, w * 0.9, h * 0.15, h * 0.065, 0.62, 1.3);
    centred(canvas, &lines, small, 1.3, w / 2.0, h * 0.35, [1.0, 0.95, 0.95]);
    let half = (w * 0.42).min(h * 0.55);
    let (cx, top) = (w / 2.0, h * 0.62);
    canvas.ellipse(cx, h * 0.89, half * 1.2, h * 0.055, [0.82, 0.84, 0.9], 1.0);
    canvas.rect(cx - half, top, half * 2.0, h * 0.26, [0.62, 0.32, 0.22], 1.0);
    canvas.ellipse(cx, h * 0.88, half, h * 0.04, [0.62, 0.32, 0.22], 1.0);
    canvas.rect(cx - half, top + h * 0.12, half * 2.0, h * 0.035, [0.98, 0.85, 0.7], 1.0);
    canvas.rect(cx - half, top, half * 2.0, h * 0.045, [0.98, 0.62, 0.72], 1.0);
    for i in 0..14 {
        let x = cx - half + (i as f32 + 0.5) * half / 7.0;
        canvas.pill(x - half / 14.0, top + h * 0.02, half / 7.0, h * (0.045 + 0.04 * hash(i, 165)), [0.98, 0.62, 0.72], [0.98, 0.62, 0.72]);
    }
    canvas.ellipse(cx, top, half, h * 0.05, [1.0, 0.74, 0.82], 1.0);
    // One candle a day, up to thirty-one, in two rows when crowded.
    let many = days.clamp(1, 31) as i32;
    let rows = if many > 16 { 2 } else { 1 };
    let per = (many + rows - 1) / rows;
    for row in 0..rows {
        let count = per.min(many - row * per);
        let gap = (half * 1.7 / per as f32).min(h * 0.11);
        for i in 0..count {
            let x = cx + (i as f32 - (count - 1) as f32 / 2.0) * gap;
            let foot = top + if rows == 2 { (row as f32 - 0.5) * h * 0.045 } else { 0.0 };
            let wide = (gap * 0.3).min(h * 0.022);
            let wick = foot - h * 0.1;
            canvas.rect(x - wide / 2.0, wick, wide, h * 0.1, rainbow((i + row * 7) as f32 * 0.21).map(|v| v * 0.6 + 0.4), 1.0);
            let flick = (time * 11.0 + (i + row * 13) as f32 * 2.3).sin();
            let fy = wick - h * 0.025;
            canvas.glow(x, fy, h * 0.045, [1.0, 0.7, 0.25], 0.55);
            canvas.ellipse(x + flick * 1.2, fy, h * 0.009, h * (0.022 + 0.004 * flick), [1.0, 0.72, 0.2], 1.0);
            canvas.ellipse(x + flick * 0.6, fy + h * 0.007, h * 0.005, h * 0.01, [1.0, 0.97, 0.75], 1.0);
        }
    }
}

macro_rules! scenes {
    ($($scene:ident => $draw:ident),* $(,)?) => {
        $(pub(crate) fn $scene() -> Box<dyn Scene> { Yours::boxed($draw) })*
    };
}

scenes!(
    name_swarm_scene => name_swarm,
    skywriting_scene => skywriting,
    liquid_scene => liquid,
    toy_blocks_scene => toy_blocks,
    spotlight_scene => spotlight,
    lightbox_scene => lightbox,
    road_sign_scene => road_sign,
    cross_stitch_scene => cross_stitch,
    bottle_scene => bottle,
    fortune_scene => fortune,
    book_scene => book,
    quote_stars_scene => quote_stars,
    tear_off_scene => tear_off,
    launch_scene => launch,
    cake_scene => cake,
);

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::{Canvas, SCENES};
    use std::time::Instant;

    #[test]
    fn long_words_and_odd_screens_are_safe_and_quick() {
        let mut config = Config::default();
        config.logo_text = "Zoë Ångström-Łukasiewicz ünïcode name that goes on and on ok".into();
        config.message = "Größe 日本語 ".repeat(20);
        config.quotes = format!("{}; ok", "a very long saying indeed ".repeat(8));
        config.countdown = "9999-12-31 the far end of time".into();
        let from = SCENES.iter().position(|i| i.name == "name-swarm").unwrap();
        for info in &SCENES[from..from + 15] {
            let mut scene = (info.create)();
            scene.configure(&config);
            let mut canvas = Canvas::default();
            for (w, h) in [(1, 1), (1, 1000), (100_000, 10), (600, 1000), (1920, 1080)] {
                scene.resize(&mut canvas, w, h);
                for t in [0.0, 5.0, 10.5, 1e9, f32::MAX, -3.0] {
                    scene.draw(t, &mut canvas);
                }
            }
            let start = Instant::now();
            (0..450).step_by(9).for_each(|f| scene.draw(f as f32 / 30.0, &mut canvas));
            let each = start.elapsed().as_secs_f32() * 1000.0 / 50.0;
            println!("{} {each:.1} ms", info.name);
            assert!(cfg!(debug_assertions) || each < 30.0, "{} {each}", info.name);
        }
    }
}
