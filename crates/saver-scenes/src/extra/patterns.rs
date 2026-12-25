//! More abstract scenes.

use crate::anim::{size, sky};
use crate::art::{mix, noise, Backdrop};
use crate::draw::rainbow;
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

fn aspect(canvas: &Canvas) -> f32 {
    canvas.width as f32 / canvas.height as f32
}

pub(crate) fn lava_lamp(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let wide = aspect(canvas);
    let blobs: [(f32, f32, f32); 9] = std::array::from_fn(|i| {
        let n = i as i32;
        let rise = (time * (0.05 + 0.05 * hash(n, 1)) + hash(n, 2) * TAU).sin();
        (wide * (0.15 + 0.7 * hash(n, 3)) + (time * 0.2 + n as f32).sin() * 0.08, 0.5 + rise * 0.46, 0.0025 + 0.006 * hash(n, 4))
    });
    canvas.paint(|x, y| {
        let x = x * wide;
        let field: f32 = blobs.iter().map(|b| b.2 / ((x - b.0).powi(2) + (y - b.1).powi(2) * 0.6 + 0.002)).sum();
        let back = [0.18 + y * 0.12, 0.02, 0.2 - y * 0.08];
        mix(back, [1.0, 0.25 + y * 0.55, 0.08], (field - 1.0) * 5.0)
    });
}

pub(crate) fn lorenz(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.02, 0.02, 0.07], [0.0, 0.0, 0.02]);
    let (w, h) = size(canvas);
    // Followed from the same start each frame, so only the time matters.
    let steps = 1500 + ((time * 260.0) as usize % 9000);
    let turn = time * 0.15;
    let mut p = (0.1f32, 0.0f32, 0.0f32);
    let mut last = None;
    for i in 0..steps {
        let dt = 0.006;
        let d = (10.0 * (p.1 - p.0), p.0 * (28.0 - p.2) - p.1, p.0 * p.1 - 8.0 / 3.0 * p.2);
        p = (p.0 + d.0 * dt, p.1 + d.1 * dt, p.2 + d.2 * dt);
        if i + 1500 < steps {
            continue;
        }
        let across = p.0 * turn.cos() - p.1 * turn.sin();
        let seen = (w / 2.0 + across * h * 0.018, h * 0.94 - p.2 * h * 0.018);
        if let Some(from) = last {
            let fresh = 1.0 - (steps - i) as f32 / 1500.0;
            canvas.line(from, seen, 0.6 + fresh, rainbow(i as f32 / 2400.0), fresh);
        }
        last = Some(seen);
    }
    if let Some(at) = last {
        canvas.glow(at.0, at.1, 20.0, [1.0; 3], 1.0);
    }
}

pub(crate) fn julia(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let wide = aspect(canvas);
    let a = time * 0.11;
    let c = (0.7885 * a.cos(), 0.7885 * a.sin());
    canvas.paint(|x, y| {
        let (mut re, mut im) = ((x - 0.5) * wide * 2.4, (y - 0.5) * 2.4);
        let mut n = 0;
        while n < 48 && re * re + im * im < 16.0 {
            (re, im) = (re * re - im * im + c.0, 2.0 * re * im + c.1);
            n += 1;
        }
        if n == 48 {
            return [0.0, 0.0, 0.04];
        }
        let smooth = n as f32 - (re * re + im * im).max(4.0).ln().ln() / std::f32::consts::LN_2;
        let bright = (smooth / 9.0).clamp(0.0, 1.0);
        rainbow(smooth * 0.035 + 0.55).map(|v| v * bright)
    });
}

pub(crate) fn interference(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let wide = aspect(canvas);
    let sources: [(f32, f32); 3] = std::array::from_fn(|i| {
        let k = i as f32 * TAU / 3.0 + time * 0.14;
        (wide * 0.5 + k.cos() * 0.33, 0.5 + k.sin() * 0.33)
    });
    canvas.paint(|x, y| {
        let x = x * wide;
        let sum: f32 = sources.iter().map(|s| ((x - s.0).hypot(y - s.1) * 75.0 - time * 5.0).sin()).sum::<f32>() / 3.0;
        mix([0.0, 0.03, 0.12], if sum > 0.0 { [0.3, 0.95, 1.0] } else { [0.85, 0.2, 0.75] }, sum.abs().powf(1.3))
    });
}

/// Which cells of a one-line automaton are lit in the row after `row`.
pub(crate) fn automaton(row: &[bool], rule: u8) -> Vec<bool> {
    let many = row.len();
    (0..many)
        .map(|i| {
            let pattern = (row[(i + many - 1) % many] as u8) << 2 | (row[i] as u8) << 1 | row[(i + 1) % many] as u8;
            rule >> pattern & 1 == 1
        })
        .collect()
}

pub(crate) fn rules(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let cell = 6.0;
    let (w, h) = size(canvas);
    let (columns, rows) = ((w / cell) as usize + 1, (h / cell) as usize + 1);
    let turn = (time / 14.0) as usize;
    let rule = [30u8, 90, 110, 150, 105][turn % 5];
    back.lay(canvas, turn as i64 + 1, |canvas| {
        canvas.clear([0.02, 0.01, 0.06]);
        let mut row: Vec<bool> = (0..columns).map(|i| i == columns / 2).collect();
        for y in 0..rows {
            let colour = rainbow(y as f32 / rows as f32 * 0.6 + turn as f32 * 0.2);
            for (x, _) in row.iter().enumerate().filter(|(_, &on)| on) {
                canvas.rect(x as f32 * cell, y as f32 * cell, cell - 1.0, cell - 1.0, colour, 1.0);
            }
            row = automaton(&row, rule);
        }
    });
    // The picture is uncovered from the top down.
    let shown = ((time / 14.0).fract() * 1.3).min(1.0) * h;
    canvas.rect(0.0, shown, w, h - shown, [0.02, 0.01, 0.06], 1.0);
    canvas.rect(0.0, shown, w, 3.0, [1.0; 3], 0.6);
}

pub(crate) fn ant_trail(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    // Langton's ant: turn right on a blank square, left on a marked one.
    const C: i32 = 96;
    const R: i32 = 54;
    let mut marked = vec![0u8; (C * R) as usize];
    let steps = 200 + (time * 420.0) as usize % 12000;
    let (mut x, mut y, mut heading) = (C / 2, R / 2, 0usize);
    for step in 0..steps {
        let at = (y * C + x) as usize;
        let blank = marked[at] == 0;
        heading = (heading + if blank { 1 } else { 3 }) % 4;
        marked[at] = if blank { 1 + (step / 1500 % 8) as u8 } else { 0 };
        let (dx, dy) = [(0, -1), (1, 0), (0, 1), (-1, 0)][heading];
        (x, y) = ((x + dx).rem_euclid(C), (y + dy).rem_euclid(R));
    }
    canvas.clear([0.02, 0.02, 0.05]);
    let (w, h) = size(canvas);
    let cell = (w / C as f32).min(h / R as f32);
    let (left, top) = ((w - cell * C as f32) / 2.0, (h - cell * R as f32) / 2.0);
    for (i, &v) in marked.iter().enumerate().filter(|(_, &v)| v > 0) {
        let (cx, cy) = ((i as i32 % C) as f32, (i as i32 / C) as f32);
        canvas.rect(left + cx * cell, top + cy * cell, cell - 1.0, cell - 1.0, rainbow(v as f32 / 8.0 + 0.4), 1.0);
    }
    canvas.dot(left + (x as f32 + 0.5) * cell, top + (y as f32 + 0.5) * cell, cell * 0.8, [1.0, 0.25, 0.15], 1.0);
}

pub(crate) fn contours(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let wide = aspect(canvas);
    canvas.paint(|x, y| {
        let x = x * wide;
        let height = noise(x * 3.0 + time * 0.09, y * 3.0) * 0.7 + noise(x * 7.0, y * 7.0 - time * 0.13) * 0.3;
        let level = height * 14.0;
        let line = (1.0 - (level - level.round()).abs() * 9.0).clamp(0.0, 1.0);
        mix([0.02, 0.03, 0.08], rainbow(level.round() / 14.0 + time * 0.03), line)
    });
}

pub(crate) fn chevrons(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let wide = aspect(canvas);
    canvas.paint(|x, y| {
        let x = x * wide;
        let zig = ((x * 4.0).rem_euclid(2.0) - 1.0).abs() * 0.16;
        let band = (y + zig + (x * 1.3 + time * 0.5).sin() * 0.05) * 11.0 - time * 1.2;
        let edge = ((band.rem_euclid(1.0) - 0.5).abs() * 2.0).powf(0.5);
        rainbow(band.floor() * 0.09).map(|v| v * (0.25 + 0.75 * (1.0 - edge * edge)))
    });
}

pub(crate) fn gravity(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.02, 0.0, 0.05], [0.0, 0.0, 0.02]);
    let (w, h) = size(canvas);
    // Dots spiralling into two turning wells.
    for well in 0..2 {
        let a = time * 0.17 + well as f32 * PI;
        let centre = (w / 2.0 + a.cos() * w * 0.22, h / 2.0 + a.sin() * h * 0.2);
        let spin = if well == 0 { 1.0 } else { -1.0 };
        for i in 0..500 {
            let life = (hash(i, well + 1) + time * 0.09).fract();
            let reach = h * 0.55 * (1.0 - life).powf(1.4);
            let at = |back: f32| {
                let angle = hash(i, well + 5) * TAU + spin * (life - back) * (life - back) * 11.0;
                let out = reach + back * h * 0.45;
                (centre.0 + angle.cos() * out, centre.1 + angle.sin() * out * 0.7)
            };
            let colour = rainbow(well as f32 * 0.5 + life * 0.35);
            canvas.line(at(0.012), at(0.0), 0.7, colour, life.min(1.0 - life) * 2.0);
        }
        canvas.glow(centre.0, centre.1, h * 0.07, [1.0, 0.9, 0.8], 0.8);
    }
}

pub(crate) fn bloom(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.06, 0.02, 0.08], [0.01, 0.0, 0.03]);
    let (w, h) = size(canvas);
    for i in (0..150).rev() {
        let out = (i as f32 / 150.0 + time * 0.03).fract();
        let angle = i as f32 * 2.399_963 + time * 0.12;
        let reach = out.sqrt() * h * 0.5;
        let long = h * 0.02 + out * h * 0.06;
        let at = |along: f32, side: f32| {
            let (c, s) = (angle.cos(), angle.sin());
            (w / 2.0 + c * (reach + along) - s * side, h / 2.0 + s * (reach + along) + c * side)
        };
        let petal = [at(-long * 0.5, 0.0), at(0.0, long * 0.34), at(long * 0.8, 0.0), at(0.0, -long * 0.34)];
        canvas.polygon(&petal, rainbow(0.85 + out * 0.3 - time * 0.02), (out * 8.0).min(1.0) * (1.0 - out * out * 0.6));
    }
}

pub(crate) fn kinetic(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.03, 0.03, 0.06]);
    let (w, h) = size(canvas);
    let step = h / 10.0;
    for row in 0..10 {
        for column in 0..(w / step) as i32 + 1 {
            let (x, y) = ((column as f32 + 0.5) * step, (row as f32 + 0.5) * step);
            // A wave of turning passes out from a wandering point.
            let far = (x - w * (0.5 + 0.3 * (time * 0.23).sin())).hypot(y - h * (0.5 + 0.3 * (time * 0.31).cos()));
            let a = far / h * 5.0 - time * 1.6;
            let (dx, dy) = (a.cos() * step * 0.4, a.sin() * step * 0.4);
            canvas.line((x - dx, y - dy), (x + dx, y + dy), step * 0.07, rainbow(far / h * 0.6 + time * 0.04), 1.0);
        }
    }
}
