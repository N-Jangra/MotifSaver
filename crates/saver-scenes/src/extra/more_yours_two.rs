//! Eleven more ways to show your own words, sayings and countdown.

use super::more_yours::{arrange, centred, name_points, said, until};
use super::yours::{Words, Yours};
use crate::anim::{caption, letter, size, sky, smooth};
use crate::art::{mix, Backdrop};
use crate::draw::rainbow;
use crate::{hash, Canvas, Scene};
use std::f32::consts::{PI, TAU};

/// Any time at all, brought into a range that is safe to work with.
fn sane(time: f32) -> f32 {
    if time.is_finite() {
        time.rem_euclid(3600.0)
    } else {
        0.0
    }
}

fn name_fireworks(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let time = sane(time);
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.0, 0.01, 0.05], [0.09, 0.05, 0.16], y));
        for i in 0..100 {
            canvas.dot(hash(i, 201) * w, hash(i, 202) * h * 0.8, 0.7, [0.8, 0.85, 1.0], 0.4);
        }
        // A town along the bottom.
        let mut x = 0.0;
        let mut i = 0;
        while x < w {
            let (wide, tall) = (26.0 + 40.0 * hash(i, 203), h * (0.05 + 0.11 * hash(i, 204)));
            canvas.rect(x, h - tall, wide, tall, [0.015, 0.015, 0.035], 1.0);
            for k in 0..6 {
                canvas.rect(x + 5.0 + (k % 3) as f32 * wide / 3.5, h - tall + 8.0 + (k / 3) as f32 * 14.0, 4.0, 6.0, [1.0, 0.8, 0.4], if hash(i, 210 + k) > 0.6 { 0.7 } else { 0.0 });
            }
            x += wide + 2.0;
            i += 1;
        }
    });
    let (points, big) = name_points(&words.logo, w, h, h * 0.42, h * 0.6, 4);
    let age = time.rem_euclid(12.0);
    let show = (time / 12.0) as i32;
    let many = 5;
    let burst = |k: i32| {
        let at = 0.2 + k as f32 * 0.35;
        (at, w * (0.14 + 0.18 * k as f32), h * (0.25 + 0.3 * hash(k, show + 205)))
    };
    for k in 0..many {
        let (at, x, y) = burst(k);
        let rise = (age - at) / 1.1;
        if (0.0..1.0).contains(&rise) {
            for n in 0..14 {
                let p = (rise - n as f32 * 0.022).max(0.0);
                let p = 1.0 - (1.0 - p) * (1.0 - p);
                canvas.dot(x + (p * 14.0).sin() * 2.0, h + (y - h) * p, 2.6 - n as f32 * 0.16, [1.0, 0.85, 0.55], 1.0 - n as f32 / 14.0);
            }
        }
        let flash = age - at - 1.1;
        if (0.0..1.4).contains(&flash) {
            let colour = rainbow(hash(k, show + 206));
            canvas.glow(x, y, h * 0.3, colour, 0.5 * (1.0 - flash / 1.4));
            for n in 0..50 {
                let a = n as f32 / 50.0 * TAU;
                let far = h * 0.24 * (1.0 - (1.0 - flash / 1.4).powi(3)) * (0.7 + 0.3 * hash(n, k));
                canvas.dot(x + a.cos() * far, y + a.sin() * far + flash * flash * h * 0.05, 1.8, colour, 1.0 - flash / 1.4);
            }
        }
    }
    let radius = if big < 60.0 { 1.6 } else { 2.2 };
    let fade = 1.0 - smooth((age - 10.6) / 1.2);
    for (i, p) in points.iter().enumerate() {
        let n = i as i32;
        let k = ((p.x / w.max(1.0) * many as f32) as i32).clamp(0, many - 1);
        let (at, x, y) = burst(k);
        let since = age - at - 1.1 - hash(n, 207) * 0.3;
        if since <= 0.0 {
            continue;
        }
        let out = 1.0 - (1.0 - (since / 1.6).min(1.0)).powi(3);
        let drop = (age - 10.0 - hash(n, 208) * 0.5).max(0.0);
        let px = x + (p.x - x) * out;
        let py = y + (p.y - y) * out + drop * drop * h * 0.08;
        let twinkle = 0.82 + 0.18 * (time * 7.0 + i as f32 * 2.7).sin();
        let colour = mix(rainbow(hash(k, show + 206)), [1.0, 0.95, 0.8], 0.35 + 0.3 * hash(n, 209));
        canvas.dot(px, py, radius, colour.map(|c| c * twinkle), fade);
        if i % 31 == 0 {
            canvas.glow(px, py, 12.0, colour, 0.35 * fade);
        }
    }
}

/// The pane of glass at a point, and how far it is from the lead round it.
fn pane(x: f32, y: f32, step: f32) -> (i32, i32, f32) {
    let (ix, iy) = ((x / step).floor() as i32, (y / step).floor() as i32);
    let (mut first, mut second, mut who) = (f32::MAX, f32::MAX, (0, 0));
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (cx, cy) = (ix + dx, iy + dy);
            let sx = (cx as f32 + 0.15 + 0.7 * hash(cx, cy + 211)) * step;
            let sy = (cy as f32 + 0.15 + 0.7 * hash(cx + 212, cy)) * step;
            let far = (x - sx).hypot(y - sy);
            if far < first {
                (second, first, who) = (first, far, (cx, cy));
            } else if far < second {
                second = far;
            }
        }
    }
    (who.0, who.1, second - first)
}

fn stained_glass(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let time = sane(time);
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        let (cw, ch) = (canvas.width as usize, canvas.height as usize);
        for py in 0..ch {
            for px in 0..cw {
                let (x, y) = (px as f32, py as f32);
                let (a, b, edge) = pane(x, y, 56.0);
                let hue = [0.6, 0.66, 0.98, 0.44, 0.12, 0.76][(hash(a, b) * 5.99) as usize];
                let tone = 0.34 + 0.24 * hash(b, a + 213) + 0.04 * ((x * 0.09).sin() * (y * 0.11).sin());
                let border = x.min(w - 1.0 - x).min(y).min(h - 1.0 - y);
                let colour = if border < 14.0 || edge < 3.5 { [0.04, 0.035, 0.04] } else { rainbow(hue).map(|c| (c * 0.85 + 0.12) * tone * 1.3) };
                canvas.blend(px as i32, py as i32, colour, 1.0);
            }
        }
    });
    let (lines, big) = arrange(&words.logo, w * 0.82, h * 0.68, h * 0.24, 0.66, 1.3);
    let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1) as f32;
    let (pw, ph) = ((longest * big * 0.66 + big).min(w * 0.94), lines.len() as f32 * big * 1.3 + big * 0.5);
    let (left, top) = ((w - pw) / 2.0, (h - ph) / 2.0);
    canvas.rect(left - 7.0, top - 7.0, pw + 14.0, ph + 14.0, [0.04, 0.035, 0.04], 1.0);
    canvas.rect(left, top, pw, ph, [0.93, 0.86, 0.66], 1.0);
    for k in 1..(pw / 90.0) as i32 {
        let x = left + k as f32 * 90.0;
        canvas.line((x, top), (x - 20.0, top + ph), 1.0, [0.45, 0.38, 0.25], 0.5);
    }
    let mut n = 0;
    for (row, line) in lines.iter().enumerate() {
        let y = top + big * 0.25 + (row as f32 + 0.5) * big * 1.3;
        let first = (w - line.chars().count() as f32 * big * 0.66) / 2.0;
        for (i, c) in line.chars().enumerate() {
            let x = first + (i as f32 + 0.5) * big * 0.66;
            let r = (big * 0.045).max(1.0);
            for k in 0..8 {
                let a = k as f32 / 8.0 * TAU;
                letter(canvas, c, big as u32, x + a.cos() * r, y + a.sin() * r, [0.05, 0.03, 0.04]);
            }
            let glass = rainbow(n as f32 * 0.09 + time * 0.03).map(|v| v * 0.6 + 0.05);
            letter(canvas, c, big as u32, x, y, glass);
            n += 1;
        }
    }
    // Sunlight moves slowly across the window.
    let at = (time / 9.0).fract() * (w + h * 1.4) - h * 0.7;
    let cw = canvas.width as usize;
    for (i, pixel) in canvas.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        let off = ((i % cw) as f32 + (i / cw) as f32 * 0.6 - at).abs() / (h * 0.45);
        if off < 1.0 {
            let lift = 1.0 + (1.0 - off) * (1.0 - off) * 0.55;
            for v in &mut pixel[..3] {
                *v = (f32::from(*v) * lift).min(255.0) as u8;
            }
        }
    }
}

fn circuit(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let time = sane(time);
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.clear([0.015, 0.1, 0.075]);
        for x in (8..w as i32).step_by(16) {
            for y in (8..h as i32).step_by(16) {
                canvas.dot(x as f32, y as f32, 1.0, [0.1, 0.3, 0.2], 0.7);
            }
        }
        // Chips here and there, out of the way of the words.
        for i in 0..10 {
            let x = hash(i, 221) * w;
            let y = if i % 2 == 0 { h * 0.03 } else { h * 0.88 };
            for k in 0..6 {
                canvas.rect(x + 5.0 + k as f32 * 11.0, y - 6.0, 4.0, 48.0, [0.6, 0.62, 0.6], 1.0);
            }
            canvas.rect(x, y, 70.0, 36.0, [0.05, 0.06, 0.07], 1.0);
            canvas.dot(x + 8.0, y + 8.0, 2.5, [0.35, 0.4, 0.4], 1.0);
        }
    });
    let (points, big) = name_points(&words.logo, w, h, h / 2.0, h * 0.6, 1);
    let step = ((big / 17.0).round() as i32).max(3);
    let age = time.rem_euclid(14.0);
    // Tracks bring the current in from above and below.
    let lines = points.last().map_or(1, |p| p.line + 1) as f32;
    let reach = lines * big * 0.6 + big * 0.1;
    for i in 0..28 {
        let below = i % 2 == 1;
        let x = (i as f32 + 0.5) / 28.0 * w;
        let bend = if x < w / 2.0 { 1.0 } else { -1.0 } * h * 0.07 * hash(i, 222);
        let edge = if below { h } else { 0.0 };
        let end = h / 2.0 + if below { reach } else { -reach };
        let mid = edge + (end - edge) * (0.3 + 0.4 * hash(i, 223));
        let path = [(x, edge), (x, mid), (x + bend, mid + if below { -bend.abs() } else { bend.abs() }), (x + bend, end)];
        for k in 0..3 {
            canvas.line(path[k], path[k + 1], 1.6, [0.12, 0.45, 0.3], 1.0);
        }
        canvas.dot(x + bend, end, 4.5, [0.75, 0.62, 0.25], 1.0);
        canvas.dot(x + bend, end, 1.8, [0.05, 0.1, 0.08], 1.0);
        let p = (time * (0.35 + 0.3 * hash(i, 224)) + hash(i, 225)).fract() * 3.0;
        let k = (p as usize).min(2);
        let part = p - k as f32;
        let at = (path[k].0 + (path[k + 1].0 - path[k].0) * part, path[k].1 + (path[k + 1].1 - path[k].1) * part);
        canvas.glow(at.0, at.1, 10.0, [0.4, 1.0, 0.7], 0.8);
        canvas.dot(at.0, at.1, 2.2, [0.85, 1.0, 0.9], 1.0);
    }
    // The letters are rows of little lamps, powered from left to right.
    let front = age / 3.5 * w * 1.1;
    let off = smooth((age - 13.0) / 1.0);
    let r = step as f32 * 0.42;
    for p in points.iter().filter(|p| (p.x as i32) % step == 0 && (p.y as i32) % step == 0) {
        let on = ((front - p.x) / 40.0).clamp(0.0, 1.0) * (1.0 - off);
        let wave = (p.x * 0.02 + p.y * 0.03 - time * 3.0).sin();
        let lit = mix([1.0, 0.72, 0.15], [1.0, 0.97, 0.65], 0.5 + 0.5 * wave);
        canvas.dot(p.x, p.y, r, mix([0.2, 0.36, 0.26], lit, on), 1.0);
    }
}

fn blimp(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let time = sane(time);
    sky(canvas, back, [0.22, 0.45, 0.8], [0.98, 0.78, 0.62]);
    let (w, h) = size(canvas);
    let cloud = |canvas: &mut Canvas, i: i32, speed: f32, scale: f32| {
        let span = w + h * 0.8;
        let x = (hash(i, 231) * span - time * speed).rem_euclid(span) - h * 0.4;
        let y = h * (0.08 + 0.8 * hash(i, 232));
        for k in 0..4 {
            canvas.ellipse(x + (k as f32 - 1.5) * h * 0.07 * scale, y - (k % 3) as f32 * h * 0.02 * scale, h * 0.1 * scale, h * 0.045 * scale, [1.0, 0.96, 0.94], 0.55);
        }
    };
    (0..7).for_each(|i| cloud(canvas, i, h * 0.025, 0.7));
    let (cx, cy) = (w * 0.51 + (time * 0.23).sin() * w * 0.012, h * 0.44 + (time * 0.9).sin() * h * 0.015);
    let (a, b) = (w * 0.45, h * 0.37);
    let red = [0.78, 0.18, 0.2];
    for side in [-1.0f32, 1.0] {
        canvas.polygon(&[(cx - a * 0.72, cy + side * b * 0.3), (cx - a * 1.06, cy + side * b * 1.08), (cx - a * 0.9, cy + side * b * 1.08), (cx - a * 0.48, cy + side * b * 0.62)], red, 1.0);
    }
    // The gondola hangs below, its propeller turning.
    canvas.pill(cx - a * 0.2, cy + b * 0.98, a * 0.4, h * 0.075, [0.25, 0.27, 0.34], [0.4, 0.42, 0.5]);
    for k in 0..5 {
        canvas.dot(cx - a * 0.12 + k as f32 * a * 0.06, cy + b * 0.98 + h * 0.035, h * 0.012, [1.0, 0.9, 0.6], 1.0);
    }
    canvas.ellipse(cx - a * 0.22, cy + b * 0.98 + h * 0.037, h * 0.008, h * 0.05 * (time * 19.0).sin().abs().max(0.15), [0.1; 3], 0.8);
    canvas.ellipse(cx, cy, a, b, [0.62, 0.66, 0.74], 1.0);
    canvas.ellipse(cx, cy - b * 0.04, a * 0.98, b * 0.94, [0.82, 0.85, 0.9], 1.0);
    canvas.ellipse(cx, cy - b * 0.55, a * 0.62, b * 0.28, [0.95, 0.96, 1.0], 0.7);
    canvas.polygon(&[(cx - a * 0.97, cy), (cx - a * 0.7, cy - b * 0.04), (cx - a * 0.7, cy + b * 0.04)], red, 1.0);
    let (sw, sh) = (a * 1.42, b * 1.34);
    let (left, top) = (cx - sw / 2.0, cy - sh / 2.0);
    canvas.rect(left - 6.0, top - 6.0, sw + 12.0, sh + 12.0, red, 1.0);
    canvas.rect(left, top, sw, sh, [0.05, 0.06, 0.12], 1.0);
    for i in 0..48 {
        let along = i as f32 / 48.0;
        let lit = (i + (time * 6.0) as i32) % 4 == 0;
        let colour = if lit { [1.0, 0.95, 0.7] } else { [0.5, 0.2, 0.15] };
        let (x, y) = if i < 24 { (left + along * 2.0 * sw, top - 3.0) } else { (left + sw - (along - 0.5) * 2.0 * sw, top + sh + 3.0) };
        canvas.dot(x, y, 2.5, colour, 1.0);
    }
    let (lines, big) = arrange(&said(words), sw * 0.93, sh * 0.9, h * 0.15, 0.62, 1.3);
    centred(canvas, &lines, big, 1.3, cx, cy, [1.0, 0.86, 0.35]);
    (7..10).for_each(|i| cloud(canvas, i, h * 0.09, 0.45));
}

fn magnets(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let time = sane(time);
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|x, y| {
            let shine = (1.0 - (x - 0.3).abs() * 2.5).max(0.0) * 0.07;
            mix([0.82, 0.86, 0.87], [0.66, 0.71, 0.74], y).map(|c| c + shine)
        });
        canvas.rect(0.0, h * 0.92, w, 5.0, [0.35, 0.38, 0.4], 1.0);
        // The door handle.
        canvas.rect(w * 0.955 + 6.0, h * 0.12, w * 0.018, h * 0.62, [0.0; 3], 0.18);
        canvas.rect(w * 0.955, h * 0.1, w * 0.018, h * 0.62, [0.76, 0.78, 0.81], 1.0);
        canvas.rect(w * 0.955 + 2.0, h * 0.1, w * 0.005, h * 0.62, [0.96, 0.97, 0.98], 1.0);
    });
    let (lines, big) = arrange(&said(words), w * 0.86, h * 0.68, h * 0.18, 0.7, 1.3);
    let age = time.rem_euclid(18.0);
    let top = h * 0.46 - lines.len() as f32 * big * 0.65;
    let mut n = 0;
    for (row, line) in lines.iter().enumerate() {
        let left = (w - line.chars().count() as f32 * big * 0.7) / 2.0;
        for (i, c) in line.chars().enumerate() {
            n += 1;
            if c == ' ' {
                continue;
            }
            // Each slides from somewhere on the door into its place.
            let held = smooth((age - hash(n, 241) * 1.6) / 1.5) * (1.0 - smooth((age - 16.2 - hash(n, 242) * 0.5) / 1.2));
            let home = (left + (i as f32 + 0.5) * big * 0.7, top + (row as f32 + 0.5) * big * 1.3 + (hash(n, 243) - 0.5) * big * 0.14);
            let loose = (w * (0.05 + 0.86 * hash(n, 244)), h * (0.08 + 0.78 * hash(n, 245)));
            let (x, y) = (loose.0 + (home.0 - loose.0) * held, loose.1 + (home.1 - loose.1) * held);
            let colour = rainbow(n as f32 * 0.161).map(|v| v * 0.68 + 0.08);
            let thick = (big * 0.05).max(1.0);
            letter(canvas, c, big as u32, x + thick * 2.0, y + thick * 2.5, [0.45, 0.48, 0.5]);
            letter(canvas, c, big as u32, x + thick * 0.7, y + thick * 0.7, colour.map(|v| v * 0.55));
            letter(canvas, c, big as u32, x, y, colour);
        }
    }
    // A few round magnets and a slip of paper keep them company.
    for i in 0..5 {
        let x = w * (0.08 + 0.19 * i as f32) + (time * 0.4 + i as f32).sin() * 3.0;
        let y = if i % 2 == 0 { h * 0.07 } else { h * 0.85 };
        canvas.shadow(x + 4.0, y + 5.0, h * 0.035, h * 0.035, 0.3);
        canvas.sphere(x, y, h * 0.028, rainbow(i as f32 * 0.21 + 0.05), (-1.0, -1.0));
    }
}

fn frost(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let time = sane(time);
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|x, y| {
            let mist = crate::art::cloud(x * 9.0, y * 6.0);
            mix([0.64, 0.73, 0.84], [0.8, 0.85, 0.92], mist).map(|c| c - y * 0.12)
        });
        for i in 0..45 {
            let colour = [[1.0, 0.75, 0.35], [1.0, 0.4, 0.3], [0.5, 0.8, 1.0]][(i % 3) as usize];
            canvas.glow(hash(i, 251) * w, h * (0.35 + 0.65 * hash(i, 252)), h * (0.04 + 0.07 * hash(i, 253)), colour, 0.45);
        }
    });
    let (points, big) = name_points(&said(words), w * 0.95, h, h * 0.47, h * 0.7, 1);
    let shift = w * 0.025;
    let rows = points.last().map_or(1, |p| p.line + 1);
    let age = time.rem_euclid(17.0);
    let fog = 1.0 - smooth((age - 15.0) / 1.8);
    // A finger writes one line after another.
    let pen = (age - 0.3).max(0.0) / 5.5 * rows as f32;
    let row = pen as usize;
    let mut reach = (w, 0.0f32);
    for p in &points {
        if p.line == row {
            reach = (reach.0.min(p.x), reach.1.max(p.x));
        }
    }
    let tip = reach.0 + (reach.1 - reach.0) * pen.fract();
    let mut height = None;
    for p in &points {
        if p.line > row || (p.line == row && p.x > tip) {
            continue;
        }
        if p.line == row && p.x > tip - 3.0 {
            height = Some(height.map_or((p.y, p.y), |(a, b): (f32, f32)| (a.min(p.y), b.max(p.y))));
        }
        let glimpse = crate::art::noise(p.x * 0.05, p.y * 0.05 + time * 0.3);
        let colour = mix([0.03, 0.07, 0.17], [0.22, 0.17, 0.27], glimpse);
        canvas.blend((p.x + shift) as i32, p.y as i32, colour, fog);
    }
    // Drops run down from some of the letters.
    if !points.is_empty() {
        for i in 0..14 {
            let p = &points[(hash(i, 254) * (points.len() - 1) as f32) as usize];
            let run = ((age - 6.0 - hash(i, 255) * 4.0) / 6.0).clamp(0.0, 1.0) * h * (0.04 + 0.1 * hash(i, 256));
            if run > 1.0 {
                canvas.line((p.x + shift, p.y), (p.x + shift, p.y + run), 1.2, [0.1, 0.16, 0.3], 0.6 * fog);
                canvas.dot(p.x + shift, p.y + run, 2.8, [0.12, 0.18, 0.32], fog);
                canvas.dot(p.x + shift - 1.0, p.y + run - 1.0, 0.9, [1.0; 3], fog);
            }
        }
    }
    if let Some((a, b)) = height.filter(|_| row < rows) {
        let y = (a + b) / 2.0 + (time * 14.0).sin() * (b - a) * 0.4;
        canvas.glow(tip + shift, y, big * 0.35, [1.0; 3], 0.6);
        canvas.dot(tip + shift, y, (big * 0.07).max(3.0), [0.95, 0.98, 1.0], 0.9);
    }
    // The window frame.
    let wood = [0.24, 0.14, 0.09];
    for (x, y, fw, fh) in [(0.0, 0.0, w, h * 0.04), (0.0, h * 0.9, w, h * 0.1), (0.0, 0.0, h * 0.04, h), (w - h * 0.04, 0.0, h * 0.04, h)] {
        canvas.rect(x, y, fw, fh, wood, 1.0);
    }
    canvas.rect(0.0, h * 0.9, w, 5.0, [0.9, 0.94, 1.0], 0.9);
}

fn gallery(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let time = sane(time);
    sky(canvas, back, [0.3, 0.09, 0.12], [0.2, 0.05, 0.08]);
    let (w, h) = size(canvas);
    canvas.rect(0.0, h * 0.86, w, h * 0.14, [0.34, 0.22, 0.13], 1.0);
    canvas.rect(0.0, h * 0.85, w, h * 0.018, [0.85, 0.8, 0.72], 1.0);
    let turn = (time / 11.0) as i64;
    // The view walks along to the next picture.
    let walk = smooth((time.rem_euclid(11.0) - 9.3) / 1.7);
    let pitch = w * 0.88;
    let many = words.quotes.len() as i64;
    for k in -1..=2 {
        let cx = w / 2.0 + (k as f32 - walk) * pitch;
        let which = (turn + k as i64).rem_euclid(many) as usize;
        let (fw, fh) = (w * 0.76, h * 0.66);
        let (left, top) = (cx - fw / 2.0, h * 0.11);
        if left > w || left + fw < 0.0 {
            continue;
        }
        canvas.glow(cx, top, h * 0.6, [1.0, 0.85, 0.6], 0.28);
        canvas.rect(left + 10.0, top + 14.0, fw, fh, [0.0; 3], 0.4);
        for (inset, colour) in [(0.0, [0.55, 0.38, 0.12]), (5.0, [0.95, 0.75, 0.32]), (13.0, [0.66, 0.47, 0.16]), (21.0, [0.93, 0.76, 0.38]), (25.0, [0.96, 0.93, 0.85])] {
            canvas.rect(left + inset, top + inset, fw - inset * 2.0, fh - inset * 2.0, colour, 1.0);
        }
        for (x, y) in [(left + 13.0, top + 13.0), (left + fw - 13.0, top + 13.0), (left + 13.0, top + fh - 13.0), (left + fw - 13.0, top + fh - 13.0)] {
            canvas.sphere(x, y, 9.0, [0.95, 0.76, 0.34], (-1.0, -1.0));
        }
        let (lines, big) = arrange(&words.quotes[which], fw - 90.0, fh - 90.0, h * 0.1, 0.62, 1.4);
        centred(canvas, &lines, big, 1.4, cx, top + fh / 2.0, [0.16, 0.11, 0.12]);
        canvas.pill(cx - w * 0.07, top - h * 0.045, w * 0.14, h * 0.022, [0.5, 0.38, 0.15], [0.8, 0.65, 0.3]);
        let plate = format!("No. {}", which + 1);
        canvas.rect(cx - h * 0.09, h * 0.79, h * 0.18, h * 0.045, [0.85, 0.68, 0.3], 1.0);
        caption(canvas, &plate, (h * 0.03) as u32, cx, h * 0.793, [0.2, 0.12, 0.05]);
    }
    // Someone stops to look.
    let x = w * 0.14 + (time * 0.5).sin() * h * 0.015;
    let step = (walk * PI * 4.0).sin().abs() * h * 0.015;
    canvas.ellipse(x, h * 1.04 - step, h * 0.12, h * 0.14, [0.06, 0.04, 0.06], 1.0);
    canvas.dot(x, h * 0.865 - step, h * 0.05, [0.06, 0.04, 0.06], 1.0);
}

fn split_flap(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let time = sane(time);
    sky(canvas, back, [0.2, 0.22, 0.26], [0.08, 0.09, 0.11]);
    let (w, h) = size(canvas);
    canvas.rect(w * 0.025, h * 0.06, w * 0.95, h * 0.88, [0.05, 0.05, 0.06], 1.0);
    canvas.rect(w * 0.025, h * 0.06, w * 0.95, 6.0, [0.95, 0.7, 0.15], 1.0);
    let turn = (time / 12.0) as usize;
    let age = time.rem_euclid(12.0);
    let (bw, bh) = (w * 0.89, h * 0.74);
    let (lines, big) = arrange(&words.quotes[turn % words.quotes.len()], bw, bh, h * 0.14, 0.72, 1.3);
    let (cw, ch) = (big * 0.72, big * 1.3);
    // The board keeps its full grid, the words in the middle of it.
    let columns = ((bw / cw) as usize).max(1).min(400);
    let rows = ((bh / ch) as usize).max(lines.len()).min(100);
    let (left, top) = ((w - columns as f32 * cw) / 2.0, (h - rows as f32 * ch) / 2.0);
    let first = (rows - lines.len().min(rows)) / 2;
    let gap = (big * 0.05).max(0.5);
    for row in 0..rows {
        let line: Vec<char> = row.checked_sub(first).and_then(|i| lines.get(i)).map_or_else(Vec::new, |l| l.chars().collect());
        let from = columns.saturating_sub(line.len()) / 2;
        for col in 0..columns {
            let (x, y) = (left + col as f32 * cw, top + row as f32 * ch);
            canvas.rect(x + gap, y + gap, cw - gap * 2.0, ch - gap * 2.0, [0.13, 0.13, 0.15], 1.0);
            let target = col.checked_sub(from).and_then(|i| line.get(i)).copied().unwrap_or(' ');
            let seed = (row * 401 + col) as i32;
            let settles = 0.3 + col as f32 / columns as f32 * 1.8 + hash(seed, 261) * 0.8;
            let flipping = age < settles && (target != ' ' || age < settles * 0.5);
            let shown = if flipping {
                let k = (age * 14.0) as i32 + seed;
                char::from(b'A' + (hash(k, seed) * 25.9) as u8)
            } else {
                target
            };
            if shown != ' ' {
                let colour = if flipping { [0.6, 0.58, 0.5] } else { [1.0, 0.95, 0.8] };
                letter(canvas, shown, big as u32, x + cw / 2.0, y + ch / 2.0, colour);
            }
            canvas.rect(x + gap, y + ch / 2.0 - 0.5, cw - gap * 2.0, if flipping { 3.0 } else { 1.0 }, [0.02; 3], 0.85);
        }
    }
}

fn trail(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let time = sane(time);
    let (w, h) = size(canvas);
    let way = move |p: f32| (w * (0.08 + 0.72 * p) + (p * PI * 5.0).sin() * w * 0.05 * (1.0 - p), h * (0.95 - 0.47 * p));
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.16, 0.2, 0.45], [1.0, 0.68, 0.5], y * 1.3));
        canvas.polygon(&[(0.0, h * 0.75), (w * 0.22, h * 0.52), (w * 0.45, h * 0.78), (0.0, h)], [0.3, 0.27, 0.45], 1.0);
        let peak = way(1.0);
        canvas.polygon(&[(w * 0.1, h), (peak.0, peak.1), (w * 1.05, h)], [0.2, 0.25, 0.33], 1.0);
        canvas.polygon(&[(peak.0, peak.1), (peak.0 + (w * 1.05 - peak.0) * 0.2, peak.1 + (h - peak.1) * 0.2), (peak.0 + w * 0.01, peak.1 + h * 0.07), (peak.0 - w * 0.03, peak.1 + h * 0.11), (peak.0 - (peak.0 - w * 0.1) * 0.2, peak.1 + (h - peak.1) * 0.2)], [0.95, 0.95, 1.0], 1.0);
        canvas.rect(0.0, h * 0.94, w, h * 0.06, [0.1, 0.17, 0.18], 1.0);
        for i in 0..40 {
            let (x, y, s) = (hash(i, 271) * w, h * (0.93 + 0.07 * hash(i, 272)), h * (0.03 + 0.03 * hash(i, 273)));
            canvas.polygon(&[(x - s * 0.6, y), (x, y - s * 2.0), (x + s * 0.6, y)], [0.05, 0.12, 0.13], 1.0);
        }
    });
    let (days, note) = until(words);
    // The last thirty days are walked stone by stone.
    let left = days.clamp(0, 30) as f32;
    let here = 1.0 - left / 31.0;
    for i in 0..=30 {
        let p = i as f32 / 31.0;
        let (x, y) = way(p);
        let ahead = p > here;
        let beat = if ahead { 0.5 + 0.5 * (time * 3.0 - i as f32 * 0.5).sin() } else { 0.0 };
        let colour = if ahead { [1.0, 0.85, 0.35] } else { [0.45, 0.42, 0.45] };
        canvas.dot(x, y, h * 0.008 + beat * h * 0.003, colour, 1.0);
    }
    let (fx, fy) = way(1.0);
    canvas.line((fx, fy), (fx, fy - h * 0.13), 2.0, [0.9; 3], 1.0);
    let flag: Vec<(f32, f32)> = (0..=8).map(|k| (fx + k as f32 * h * 0.012, fy - h * 0.13 + (time * 5.0 - k as f32 * 0.7).sin() * k as f32 * 0.8)).collect();
    let cloth: Vec<(f32, f32)> = flag.iter().copied().chain(flag.iter().rev().map(|p| (p.0, p.1 + h * 0.05))).collect();
    canvas.polygon(&cloth, [0.9, 0.18, 0.2], 1.0);
    // The walker.
    let (x, y) = way(here);
    let s = h * 0.03;
    let swing = (time * 5.0).sin();
    let hop = swing.abs() * s * 0.15;
    canvas.glow(x, y - s * 1.5, s * 3.0, [1.0, 0.95, 0.7], 0.5);
    let dark = [0.06, 0.05, 0.1];
    for side in [-1.0f32, 1.0] {
        canvas.line((x, y - s - hop), (x + side * swing * s * 0.6, y), s * 0.16, dark, 1.0);
    }
    canvas.line((x, y - s - hop), (x + s * 0.2, y - s * 2.2 - hop), s * 0.28, [0.85, 0.25, 0.15], 1.0);
    canvas.ellipse(x - s * 0.35, y - s * 1.8 - hop, s * 0.35, s * 0.55, [0.15, 0.45, 0.35], 1.0);
    canvas.dot(x + s * 0.3, y - s * 2.8 - hop, s * 0.42, [0.95, 0.75, 0.55], 1.0);
    canvas.line((x + s * 0.2, y - s * 1.8 - hop), (x + s * (1.0 + 0.2 * swing), y), 1.0, dark, 1.0);
    let figure = days.to_string();
    let big = (w * 0.6 / (figure.len() as f32 * 0.62)).min(h * 0.24);
    caption(canvas, &figure, big as u32, w * 0.36, h * 0.03, [1.0, 0.96, 0.85]);
    let (lines, small) = arrange(&note, w * 0.64, h * 0.2, h * 0.065, 0.62, 1.3);
    centred(canvas, &lines, small, 1.3, w * 0.36, h * 0.38, [1.0, 0.95, 0.9]);
}

fn marble_jar(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let time = sane(time);
    sky(canvas, back, [0.94, 0.86, 0.74], [0.8, 0.66, 0.54]);
    let (w, h) = size(canvas);
    canvas.rect(0.0, h * 0.9, w, h * 0.1, [0.45, 0.27, 0.16], 1.0);
    canvas.rect(0.0, h * 0.9, w, 4.0, [0.68, 0.45, 0.28], 1.0);
    let (days, note) = until(words);
    let jw = (w * 0.4).min(h * 0.72);
    let (cx, top, bottom) = (w * 0.25, h * 0.14, h * 0.9);
    let left = cx - jw / 2.0;
    canvas.shadow(cx, bottom, jw * 0.65, h * 0.03, 0.4);
    canvas.rect(left, top + h * 0.05, jw, bottom - top - h * 0.05, [0.85, 0.95, 1.0], 0.35);
    // One marble a day, up to two hundred; they drop in one after another.
    let many = days.clamp(0, 200) as i32;
    let room = (bottom - top) * 0.82;
    let mut r = (jw * room / (many.max(12) as f32 * 4.2)).sqrt().min(jw * 0.1);
    let mut across = ((jw - 8.0) / (r * 2.0)).floor().max(1.0) as i32;
    while ((many + across - 1) / across) as f32 * r * 1.85 > room && r > 1.0 {
        r *= 0.95;
        across = ((jw - 8.0) / (r * 2.0)).floor().max(1.0) as i32;
    }
    let age = time.rem_euclid(20.0);
    let pace = 4.0 / many.max(1) as f32;
    for i in 0..many {
        let (row, col) = (i / across, i % across);
        let spare = jw - 8.0 - across as f32 * r * 2.0;
        let x = left + 4.0 + r + col as f32 * r * 2.0 + spare * if row % 2 == 0 { 0.15 } else { 0.85 };
        let rest = bottom - 5.0 - r - row as f32 * r * 1.85 + (hash(i, 281) - 0.5) * r * 0.2;
        let t = age - i as f32 * pace.min(0.25);
        if t < 0.0 {
            continue;
        }
        let fall = (t / 0.6).min(1.0);
        let hop = if t > 0.6 && t < 0.9 { ((t - 0.6) / 0.3 * PI).sin() * r * 0.6 } else { 0.0 };
        let y = top - r + (rest - top + r) * fall * fall - hop;
        canvas.sphere(x, y, r, rainbow(hash(i, 282)).map(|v| v * 0.75 + 0.1), (-1.0, -1.0));
    }
    let rim = [0.55, 0.68, 0.74];
    for x in [left, left + jw] {
        canvas.line((x, top + h * 0.04), (x, bottom - 4.0), 3.0, rim, 1.0);
    }
    canvas.line((left, bottom - 4.0), (left + jw, bottom - 4.0), 3.0, rim, 1.0);
    canvas.pill(left - 8.0, top + h * 0.02, jw + 16.0, h * 0.035, [0.7, 0.8, 0.85], rim);
    canvas.rect(left + jw * 0.08, top + h * 0.08, jw * 0.05, (bottom - top) * 0.78, [1.0; 3], 0.3);
    // A card beside the jar says what they count.
    let (pw, ph) = (w * 0.45, h * 0.7);
    let (px, py) = (w * 0.51, h * 0.13 + (time * 1.1).sin() * 3.0);
    let mid = px + pw / 2.0;
    canvas.rect(px + 8.0, py + 10.0, pw, ph, [0.0; 3], 0.22);
    canvas.rect(px, py, pw, ph, [0.99, 0.97, 0.91], 1.0);
    canvas.rect(px, py, pw, ph * 0.04, [0.82, 0.25, 0.22], 1.0);
    let figure = days.to_string();
    let big = (pw * 0.86 / (figure.len() as f32 * 0.62)).min(ph * 0.46);
    caption(canvas, &figure, big as u32, mid, py + ph * 0.32 - big * 0.62, [0.2, 0.14, 0.2]);
    let (lines, small) = arrange(&note, pw * 0.88, ph * 0.34, h * 0.07, 0.62, 1.3);
    centred(canvas, &lines, small, 1.3, mid, py + ph * 0.74, [0.45, 0.22, 0.2]);
}

macro_rules! scenes {
    ($($scene:ident => $draw:ident),* $(,)?) => {
        $(pub(crate) fn $scene() -> Box<dyn Scene> { Yours::boxed($draw) })*
    };
}

/// The message traced in the sand, between visits of the tide.
fn sand(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let time = sane(time);
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.93, 0.8, 0.56], [0.78, 0.62, 0.4], y));
        for i in 0..2500 {
            let shade = if i % 2 == 0 { [0.55, 0.42, 0.26] } else { [1.0, 0.93, 0.74] };
            canvas.dot(hash(i, 251) * w, hash(i, 252) * h, 1.1, shade, 0.5);
        }
        // Shells and a starfish along the foot of the beach.
        for i in 0..6 {
            let (x, y) = (w * (0.05 + 0.17 * i as f32), h * (0.88 + 0.08 * hash(i, 253)));
            canvas.ellipse(x, y, h * 0.018, h * 0.013, [0.98, 0.88, 0.82], 1.0);
        }
        let (x, y, r) = (w * 0.9, h * 0.8, h * 0.05);
        for k in 0..5 {
            let a = k as f32 / 5.0 * TAU - PI / 2.0;
            canvas.line((x, y), (x + a.cos() * r, y + a.sin() * r), r * 0.28, [0.88, 0.42, 0.24], 1.0);
        }
    });
    let age = time.rem_euclid(14.0);
    let (lines, big) = arrange(&said(words), w * 0.8, h * 0.5, h * 0.22, 0.62, 1.25);
    // Each letter is traced in turn: a shadowed groove with a bright lip.
    let total: usize = lines.iter().map(|l| l.chars().count()).sum();
    let shown = ((age / 5.0).min(1.0) * total as f32).ceil() as usize;
    let top = h * 0.58 - lines.len() as f32 * big * 1.25 / 2.0;
    let mut n = 0;
    for (row, line) in lines.iter().enumerate() {
        let y = top + (row as f32 + 0.5) * big * 1.25;
        let first = (w - line.chars().count() as f32 * big * 0.62) / 2.0;
        for (i, c) in line.chars().enumerate() {
            if n < shown {
                let x = first + (i as f32 + 0.5) * big * 0.62;
                let r = (big * 0.035).max(1.0);
                letter(canvas, c, big as u32, x + r, y + r, [1.0, 0.94, 0.76]);
                letter(canvas, c, big as u32, x, y, [0.42, 0.29, 0.16]);
            }
            n += 1;
        }
    }
    // The tide comes down over the words, then draws back.
    let tide = if age > 9.5 { ((age - 9.5) / 4.5 * PI).sin().max(0.0) } else { 0.0 };
    let reach = h * (0.1 + 0.92 * tide) + (time * 1.3).sin() * h * 0.008;
    let edge = |x: f32| reach + (x / h.max(1.0) * 7.0 + time * 1.7).sin() * h * 0.018 + (x / h.max(1.0) * 17.0 - time).sin() * h * 0.008;
    let wide = canvas.width as i32;
    for x in (0..wide).step_by(4) {
        let x = x as f32;
        let to = edge(x + 2.0).max(0.0);
        canvas.rect(x, 0.0, 4.0, to * 0.5, [0.08, 0.45, 0.62], 1.0);
        canvas.rect(x, to * 0.5, 4.0, to * 0.5, [0.2, 0.66, 0.74], 0.93);
        canvas.rect(x, to - h * 0.014, 4.0, h * 0.02, [0.97, 0.99, 1.0], 0.95);
    }
    for i in 0..60 {
        let x = hash(i, 254) * w;
        let y = edge(x) + h * 0.025 * hash(i, 255);
        canvas.dot(x, y, 1.0 + 2.0 * hash(i, 256), [1.0; 3], 0.5 + 0.4 * (time * 3.0 + i as f32).sin());
    }
}

scenes!(
    name_fireworks_scene => name_fireworks,
    stained_glass_scene => stained_glass,
    circuit_scene => circuit,
    blimp_scene => blimp,
    magnets_scene => magnets,
    frost_scene => frost,
    gallery_scene => gallery,
    split_flap_scene => split_flap,
    trail_scene => trail,
    marble_jar_scene => marble_jar,
    sand_scene => sand,
);

#[cfg(test)]
mod tests {
    use crate::config::Config;
    use crate::{Canvas, SCENES};
    use std::time::Instant;

    #[test]
    fn long_words_and_odd_screens_are_safe_and_quick() {
        let mut long = Config::default();
        long.logo_text = "Zoë Ångström-Łukasiewicz ünïcode name that goes on and on ok".into();
        long.message = "Größe 日本語 ".repeat(20);
        long.quotes = format!("{}; ok", "a very long saying indeed ".repeat(8));
        long.countdown = "9999-12-31 the far end of time".into();
        let mut solid = long.clone();
        solid.logo_text = "W".repeat(60);
        solid.message = "é".repeat(200);
        let from = SCENES.iter().position(|i| i.name == "name-fireworks").unwrap();
        for info in &SCENES[from..from + 11] {
            for config in [&long, &solid] {
                let mut scene = (info.create)();
                scene.configure(config);
                let mut canvas = Canvas::default();
                for (w, h) in [(1, 1), (1, 1000), (100_000, 10), (600, 1000), (1920, 1080)] {
                    scene.resize(&mut canvas, w, h);
                    for t in [0.0, 5.0, 10.5, 1e9, f32::MAX, f32::INFINITY, f32::NAN, -3.0] {
                        scene.draw(t, &mut canvas);
                    }
                }
                let start = Instant::now();
                (0..600).step_by(9).for_each(|f| scene.draw(f as f32 / 30.0, &mut canvas));
                let each = start.elapsed().as_secs_f32() * 1000.0 / 67.0;
                println!("{} {each:.1} ms", info.name);
                assert!(cfg!(debug_assertions) || each < 30.0, "{} {each}", info.name);
            }
        }
    }
}
