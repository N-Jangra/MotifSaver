//! More scenes made of characters.

use crate::anim::{caption, letter, mono, size};
use crate::art::{mix, cloud, Backdrop};
use crate::draw::{rainbow, Rgb};
use crate::{hash, Canvas};
use chrono::{Local, Timelike};
use std::f32::consts::{PI, TAU};

const CELL: f32 = 18.0;

/// Calls `paint` for the middle of every character cell; x and y run 0 to 1.
fn cells(canvas: &mut Canvas, paint: impl Fn(f32, f32, i32, i32) -> Option<(char, Rgb)>) {
    let (w, h) = size(canvas);
    for row in 0..(h / CELL) as i32 + 1 {
        for column in 0..(w / (CELL * 0.7)) as i32 + 1 {
            let (x, y) = ((column as f32 + 0.5) * CELL * 0.7, (row as f32 + 0.5) * CELL);
            if let Some((c, colour)) = paint(x / w, y / h, column, row) {
                letter(canvas, c, CELL as u32, x, y, colour);
            }
        }
    }
}

fn shade(ramp: &str, level: f32) -> char {
    let many = ramp.chars().count();
    ramp.chars().nth((level.clamp(0.0, 0.999) * many as f32) as usize).unwrap_or(' ')
}

pub(crate) fn fire(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0; 3]);
    cells(canvas, |x, y, _, _| {
        let heat = cloud(x * 14.0, y * 7.0 + time * 4.0) * 1.9 - (1.0 - y) * 1.15;
        (heat > 0.08).then(|| (shade(".:-=+*#%@", heat), [1.0, (heat * 1.3 - 0.2).clamp(0.0, 1.0), (heat - 0.75).max(0.0) * 2.0]))
    });
}

pub(crate) fn cube(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.01, 0.01, 0.04]);
    let (w, h) = size(canvas);
    let (a, b) = (time * 0.7, time * 0.45);
    let turn = |p: [f32; 3]| {
        let (x, z) = (p[0] * a.cos() - p[2] * a.sin(), p[0] * a.sin() + p[2] * a.cos());
        let (y, z) = (p[1] * b.cos() - z * b.sin(), p[1] * b.sin() + z * b.cos());
        let near = 4.0 / (4.0 - z);
        (w / 2.0 + x * near * h * 0.25, h / 2.0 + y * near * h * 0.25, z)
    };
    let mut marks = Vec::new();
    for edge in 0..12 {
        let axis = edge / 4;
        for i in 0..=18 {
            let mut p = [0.0; 3];
            p[axis] = i as f32 / 9.0 - 1.0;
            p[(axis + 1) % 3] = if edge & 1 == 0 { -1.0 } else { 1.0 };
            p[(axis + 2) % 3] = if edge & 2 == 0 { -1.0 } else { 1.0 };
            let end = i == 0 || i == 18;
            marks.push((turn(p), if end { '@' } else { ['#', '+', '*'][axis] }, axis));
        }
    }
    marks.sort_by(|a, b| a.0 .2.total_cmp(&b.0 .2));
    for ((x, y, z), c, axis) in marks {
        let colour = rainbow(axis as f32 / 3.0 + 0.45).map(|v| v * (0.65 + z * 0.22));
        letter(canvas, c, 20, x, y, colour);
    }
}

pub(crate) fn waves(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0, 0.02, 0.06]);
    cells(canvas, |x, y, _, _| {
        let surface = |k: f32| 0.3 + k * 0.17 + (x * (9.0 - k) + time * (1.1 + k * 0.3)).sin() * 0.05;
        let layer = (0..4).rev().find(|&k| y > surface(k as f32))?;
        let depth = y - surface(layer as f32);
        let c = if depth < 0.035 { '~' } else { ['≈', '-', '·', '.'][layer] };
        Some((c, [0.1 + layer as f32 * 0.02, 0.85 - layer as f32 * 0.17, 1.0 - layer as f32 * 0.1]))
    });
}

pub(crate) fn tunnel(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0; 3]);
    let aspect = canvas.width as f32 / canvas.height as f32;
    cells(canvas, |x, y, _, _| {
        let (dx, dy) = ((x - 0.5) * aspect, y - 0.5);
        let far = 0.22 / dx.hypot(dy).max(0.02);
        let around = dy.atan2(dx) / TAU * 16.0;
        let on = ((far * 3.0 + time * 3.0).floor() as i32 + around.floor() as i32).rem_euclid(2) == 0;
        let bright = (1.4 / (far + 0.4)).min(1.0);
        (far < 4.0).then(|| (if on { '#' } else { ':' }, rainbow(far * 0.2 - time * 0.1).map(|v| v * bright)))
    });
}

pub(crate) fn progress(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.02, 0.03, 0.02]);
    let (w, h) = size(canvas);
    let tall = (h / 14.0).min(w / 26.0);
    let text = tall * 0.62;
    let names = ["downloading", "unpacking", "compiling", "linking", "testing", "indexing", "cleaning", "polishing"];
    let left = (w - text * 0.62 * 40.0) / 2.0;
    for (i, name) in names.iter().enumerate() {
        let speed = 0.05 + 0.09 * hash(i as i32, 1);
        let done = (hash(i as i32, 2) + time * speed).rem_euclid(1.15).min(1.0);
        let filled = (done * 20.0) as usize;
        let bar = format!("[{}{}]", "#".repeat(filled), ".".repeat(20 - filled));
        let y = h * 0.14 + i as f32 * tall * 1.35;
        let colour = if done >= 1.0 { [0.4, 1.0, 0.5] } else { [0.85, 0.9, 0.95] };
        mono(canvas, &format!("{name:<12}{bar} {:>3}%", (done * 100.0) as u32), text as u32, left, y, colour);
    }
}

pub(crate) fn fireworks(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0, 0.0, 0.03]);
    let (w, h) = size(canvas);
    for n in 0..4 {
        let clock = time + n as f32 * 0.8;
        let (shot, age) = ((clock / 3.2) as i32 * 7 + n, clock.rem_euclid(3.2));
        let x = w * (0.15 + 0.7 * hash(shot, 1));
        let top = h * (0.18 + 0.3 * hash(shot, 2));
        let colour = rainbow(hash(shot, 3));
        if age < 1.0 {
            let y = h - (h - top) * (1.0 - (1.0 - age).powi(2));
            letter(canvas, '|', 20, x, y, [1.0, 0.9, 0.6]);
            continue;
        }
        let out = age - 1.0;
        for i in 0..28 {
            let angle = i as f32 / 28.0 * TAU;
            let reach = h * (0.1 + 0.08 * hash(shot, i + 9)) * (1.0 - (-out * 2.6).exp());
            let (px, py) = (x + angle.cos() * reach, top + angle.sin() * reach + out * out * h * 0.035);
            let c = if out < 0.5 { '*' } else if out < 1.3 { '+' } else { '.' };
            letter(canvas, c, 18, px, py, colour.map(|v| v * (1.0 - out / 2.3).max(0.0)));
        }
    }
}

pub(crate) fn big_digits(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    // Each digit is 3 by 5, a bit per cell, the top row first.
    const FONT: [u16; 10] = [0x7B6F, 0x2C97, 0x73E7, 0x73CF, 0x5BC9, 0x79CF, 0x79EF, 0x7249, 0x7BEF, 0x7BCF];
    canvas.clear([0.0; 3]);
    let (w, h) = size(canvas);
    let now = Local::now();
    let digits = [now.hour() / 10, now.hour() % 10, 10, now.minute() / 10, now.minute() % 10];
    let cell = (w / 20.0).min(h / 9.0);
    let (left, top) = ((w - cell * 17.0) / 2.0, (h - cell * 5.0) / 2.0);
    let mut x = left;
    for digit in digits {
        let wide = if digit == 10 { 1 } else { 3 };
        for row in 0..5 {
            for column in 0..wide {
                let on = match digit {
                    10 => (row == 1 || row == 3) && time.fract() < 0.6,
                    d => FONT[d as usize] >> (14 - row * 3 - column) & 1 == 1,
                };
                if on {
                    let colour = rainbow(0.45 + column as f32 * 0.02 + row as f32 * 0.02 + time * 0.03);
                    for k in 0..4 {
                        let at = (x + (column as f32 + 0.25 + 0.5 * (k % 2) as f32) * cell, top + (row as f32 + 0.25 + 0.5 * (k / 2) as f32) * cell);
                        letter(canvas, '#', (cell * 0.6) as u32, at.0, at.1, colour);
                    }
                }
            }
        }
        x += cell * (wide as f32 + 1.0);
    }
}

pub(crate) fn glyph_spiral(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.02, 0.0, 0.05]);
    let (w, h) = size(canvas);
    let words = "MOTIFSAVER*";
    for i in 0..220 {
        let out = (i as f32 / 220.0 + time * 0.04).fract();
        let angle = out * TAU * 7.0 - time * 0.5;
        let reach = out * h * 0.5;
        let c = words.chars().nth(i % words.len()).unwrap_or('*');
        let at = (w / 2.0 + angle.cos() * reach, h / 2.0 + angle.sin() * reach);
        letter(canvas, c, (8.0 + out * 22.0) as u32, at.0, at.1, rainbow(out - time * 0.08).map(|v| v * (out * 3.0).min(1.0)));
    }
}

pub(crate) fn warp_stars(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0; 3]);
    let (w, h) = size(canvas);
    for i in 0..220 {
        let near = (hash(i, 1) + time * (0.12 + 0.2 * hash(i, 2))).fract();
        let angle = hash(i, 3) * TAU;
        let reach = near * near * w.hypot(h) * 0.55;
        let c = if near < 0.45 { '.' } else if near < 0.72 { '+' } else { '*' };
        let at = (w / 2.0 + angle.cos() * reach, h / 2.0 + angle.sin() * reach);
        letter(canvas, c, (12.0 + near * 16.0) as u32, at.0, at.1, [0.7 + near * 0.3, 0.8 + near * 0.2, 1.0].map(|v| v * near.min(0.5) * 2.0));
    }
}

/// The first 36 elements, with their row and column in the table.
const ELEMENTS: [&str; 36] = [
    "H", "He", "Li", "Be", "B", "C", "N", "O", "F", "Ne", "Na", "Mg", "Al", "Si", "P", "S", "Cl", "Ar",
    "K", "Ca", "Sc", "Ti", "V", "Cr", "Mn", "Fe", "Co", "Ni", "Cu", "Zn", "Ga", "Ge", "As", "Se", "Br", "Kr",
];
const NAMES: [&str; 36] = [
    "Hydrogen", "Helium", "Lithium", "Beryllium", "Boron", "Carbon", "Nitrogen", "Oxygen", "Fluorine", "Neon",
    "Sodium", "Magnesium", "Aluminium", "Silicon", "Phosphorus", "Sulfur", "Chlorine", "Argon", "Potassium",
    "Calcium", "Scandium", "Titanium", "Vanadium", "Chromium", "Manganese", "Iron", "Cobalt", "Nickel", "Copper",
    "Zinc", "Gallium", "Germanium", "Arsenic", "Selenium", "Bromine", "Krypton",
];

fn place(number: usize) -> (usize, usize) {
    match number {
        1 => (0, 0),
        2 => (0, 17),
        3 | 4 => (1, number - 3),
        5..=10 => (1, number + 7),
        11 | 12 => (2, number - 11),
        13..=18 => (2, number - 1),
        _ => (3, number - 19),
    }
}

pub(crate) fn elements(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.01, 0.02, 0.05]);
    let (w, h) = size(canvas);
    let cell = (w / 19.0).min(h / 8.0);
    let (left, top) = ((w - cell * 18.0) / 2.0, (h - cell * 4.0) / 2.0 + cell * 0.8);
    let lit = (time / 1.5) as usize % 36;
    for (i, symbol) in ELEMENTS.iter().enumerate() {
        let (row, column) = place(i + 1);
        let (x, y) = (left + column as f32 * cell, top + row as f32 * cell);
        let colour = rainbow(column as f32 / 24.0 + 0.3);
        let glow = if i == lit { 1.0 } else { 0.22 + 0.08 * ((time * 2.0 + i as f32 * 0.5).sin() * PI / 3.0) };
        canvas.rect(x + 2.0, y + 2.0, cell - 4.0, cell - 4.0, colour, glow);
        caption(canvas, symbol, (cell * 0.42) as u32, x + cell / 2.0, y + cell * 0.24, if i == lit { [0.0; 3] } else { [1.0; 3] });
    }
    let title = format!("{}  {}", lit + 1, NAMES[lit]);
    caption(canvas, &title, (cell * 0.8) as u32, w / 2.0, top - cell * 1.5, [1.0; 3]);
}

pub(crate) fn aquarium(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0, 0.03, 0.08]);
    let (w, h) = size(canvas);
    for i in 0..(w / 14.0) as i32 + 1 {
        letter(canvas, '~', 18, i as f32 * 14.0, h * 0.06 + (time * 2.0 + i as f32 * 0.6).sin() * 3.0, [0.4, 0.8, 1.0]);
        letter(canvas, '.', 18, i as f32 * 14.0, h * 0.96, [0.8, 0.7, 0.4]);
    }
    for i in 0..9 {
        let x = w * (hash(i, 1) * 0.96 + 0.02);
        for k in 0..(3 + (hash(i, 2) * 6.0) as i32) {
            let lean = (time * 1.4 + k as f32 * 0.7 + i as f32).sin() * 5.0;
            letter(canvas, if k % 2 == 0 { '(' } else { ')' }, 20, x + lean, h * 0.93 - k as f32 * 18.0, [0.2, 0.75, 0.35]);
        }
    }
    for i in 0..11 {
        let right = i % 2 == 0;
        let shape = if right { "><(((*>" } else { "<*)))><" };
        let span = w + 160.0;
        let gone = (hash(i, 3) * span + time * (30.0 + 60.0 * hash(i, 4))).rem_euclid(span);
        let x = if right { gone - 100.0 } else { w - gone };
        mono(canvas, shape, 20, x, h * (0.14 + 0.68 * hash(i, 5)), rainbow(i as f32 * 0.17));
    }
    for i in 0..30 {
        let rise = (hash(i, 6) + time * (0.05 + 0.08 * hash(i, 7))).fract();
        letter(canvas, if i % 3 == 0 { 'O' } else { 'o' }, 14, w * hash(i % 6, 8) + (time * 3.0 + i as f32).sin() * 6.0, h * (0.9 - 0.82 * rise), [0.7, 0.9, 1.0]);
    }
}

pub(crate) fn train(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.02, 0.03, 0.12], [0.22, 0.1, 0.24], y));
        let (mx, my) = (w * 0.82, h * 0.17);
        canvas.glow(mx, my, h * 0.2, [0.9, 0.85, 0.6], 0.4);
        canvas.dot(mx, my, h * 0.06, [0.98, 0.95, 0.8], 1.0);
    });
    let small = (h * 0.03) as u32;
    let step = small as f32 * 0.62;
    for i in 0..90 {
        let glint = 0.55 + 0.45 * (time * 1.7 + i as f32).sin();
        let mark = if glint > 0.85 { '+' } else { '.' };
        letter(canvas, mark, small, hash(i, 1) * w, hash(i, 2) * h * 0.5, [0.8, 0.85, 1.0].map(|v| v * glint));
    }
    // Two ranges of hills, the nearer one passing faster.
    for (base, high, speed, colour) in [(0.56, 0.16, 14.0, [0.22, 0.2, 0.42]), (0.66, 0.11, 40.0, [0.12, 0.3, 0.3])] {
        for column in 0..(w / step) as i32 + 1 {
            let x = column as f32 * step;
            let along = (x + time * speed) / w;
            let top = h * (base - high * (0.5 + 0.3 * (along * 9.0).sin() + 0.2 * (along * 23.0).sin()));
            let mut y = top;
            while y < h * 0.79 {
                let mark = if y == top { '^' } else { ':' };
                letter(canvas, mark, small, x, y, colour.map(|v| v * if y == top { 1.8 } else { 1.0 }));
                y += small as f32;
            }
        }
    }
    let big = (h * 0.042) as u32;
    let tall = big as f32 * 0.95;
    let advance = big as f32 * 0.62;
    const ENGINE: [&str; 9] = [
        "          ____                        ",
        "          \\  /       _________       ",
        "     __    ||   ___   |  _   _  |     ",
        "    |  |___||__/   \\__| |_| |_| |     ",
        "  __|                 |         |___  ",
        " [o=|  MOTIF  EXPRESS |  No. 7  |   | ",
        "    |_________________|_________|___| ",
        "  /_|=============================|=  ",
        " //_|                             |   ",
    ];
    const COACH: [&str; 7] = [
        "  ___________________________  ",
        " |  __   __   __   __   __   | ",
        " | |  | |  | |  | |  | |  |  | ",
        " | |__| |__| |__| |__| |__|  | ",
        " |___________________________| ",
        " |===========================|=",
        "   |                     |     ",
    ];
    let engine_long = 38.0 * advance;
    let coach_long = 31.0 * advance;
    let long = engine_long + 3.0 * coach_long;
    let x = w - (time * w * 0.09 + w * 0.2).rem_euclid(w + long);
    let rail = h * 0.82;
    let sway = (time * 11.0).sin() * 1.2;
    // Wheels turn by stepping through the strokes of a spoke.
    let spoke = ['|', '/', '-', '\\'][(time * 10.0) as usize % 4];
    let wheel = |canvas: &mut Canvas, at: f32| mono(canvas, &format!("({spoke})"), big, at, rail - tall * 1.15, [1.0, 0.75, 0.3]);
    let top = rail - tall * 10.0 + sway;
    // Solid behind the letters, so the hills do not show through.
    canvas.rect(x + 5.0 * advance, top + tall * 2.4, advance * 27.0, tall * 5.4, [0.09, 0.04, 0.08], 1.0);
    for (row, line) in ENGINE.iter().enumerate() {
        let colour = if row < 2 { [0.75, 0.75, 0.82] } else if row < 7 { [1.0, 0.45, 0.4] } else { [0.8, 0.8, 0.88] };
        mono(canvas, line, big, x, top + row as f32 * tall, colour);
    }
    for place in [5.0, 12.0, 19.0, 28.0] {
        wheel(canvas, x + place * advance);
    }
    // The rod joining the driving wheels.
    let turn = time * 10.0 / 4.0 * TAU;
    let (rx, ry) = (turn.cos() * advance * 0.6, turn.sin() * tall * 0.2);
    let pin = rail - tall * 0.55;
    canvas.line((x + 6.5 * advance + rx, pin + ry), (x + 20.5 * advance + rx, pin + ry), 2.0, [0.9, 0.9, 0.95], 0.9);
    canvas.glow(x + 2.0 * advance, top + 5.5 * tall, h * 0.11, [1.0, 0.9, 0.55], 0.7);
    for car in 0..3 {
        let left = x + engine_long + car as f32 * coach_long;
        let bob = (time * 11.0 + car as f32 * 1.7).sin() * 1.2;
        let body = rail - tall * 8.0 + bob;
        // Warm light in the windows.
        for pane in 0..5 {
            canvas.rect(left + (4.0 + pane as f32 * 5.0) * advance, body + tall * 2.0, advance * 2.0, tall * 1.6, [1.0, 0.78, 0.3], 0.75);
        }
        for (row, line) in COACH.iter().enumerate() {
            mono(canvas, line, big, left, body + row as f32 * tall, [0.55, 0.8, 1.0]);
        }
        wheel(canvas, left + 4.0 * advance);
        wheel(canvas, left + 24.0 * advance);
    }
    // Smoke left behind the funnel, spreading and fading as it rises.
    for i in 0..26 {
        let age = (time * 0.55 + i as f32 / 26.0).fract();
        let px = x + 13.0 * advance + age * w * 0.4 + (age * 9.0 + i as f32).sin() * advance;
        let py = top - age.sqrt() * h * 0.3 + (hash(i, 4) - 0.5) * age * h * 0.08;
        let mark = if age < 0.25 { '@' } else if age < 0.5 { 'O' } else if age < 0.75 { 'o' } else { '.' };
        letter(canvas, mark, big + (age * 26.0) as u32, px, py, [0.82, 0.8, 0.9].map(|v| v * (1.0 - age * 0.75)));
    }
    for column in 0..(w / advance) as i32 + 1 {
        letter(canvas, '=', big, column as f32 * advance, rail + tall * 0.2, [0.65, 0.65, 0.72]);
        let tie = column as f32 * advance * 3.0 - (time * w * 0.02).rem_euclid(advance * 3.0);
        letter(canvas, '#', big, tie, rail + tall * 1.0, [0.5, 0.32, 0.22]);
    }
}

pub(crate) fn dial(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.01, 0.02, 0.02]);
    let (w, h) = size(canvas);
    let (cx, cy, r) = (w / 2.0, h / 2.0, h * 0.44);
    let at = |turn: f32, far: f32| (cx + (turn * TAU - PI / 2.0).cos() * far, cy + (turn * TAU - PI / 2.0).sin() * far);
    for i in 0..90 {
        let p = at(i as f32 / 90.0, r);
        letter(canvas, '.', 18, p.0, p.1, [0.3, 0.7, 0.5]);
    }
    for n in 1..=12 {
        let p = at(n as f32 / 12.0, r * 0.84);
        caption(canvas, &n.to_string(), 30, p.0, p.1 - 18.0, [0.9, 1.0, 0.95]);
    }
    let now = Local::now();
    let minute = now.minute() as f32 / 60.0;
    let hour = ((now.hour() % 12) as f32 + minute) / 12.0;
    let second = now.second() as f32 / 60.0;
    for (turn, long, mark, colour) in [(hour, 0.5, '#', [1.0, 0.8, 0.3]), (minute, 0.72, '*', [0.4, 0.85, 1.0]), (second, 0.76, '+', [1.0, 0.35, 0.3])] {
        for k in 1..=(long * 22.0) as i32 {
            let p = at(turn, r * k as f32 / 22.0);
            letter(canvas, mark, 20, p.0, p.1, colour);
        }
    }
    letter(canvas, 'O', 30, cx, cy, [1.0; 3]);
    letter(canvas, '*', 16, at(time * 0.25, r * 0.93).0, at(time * 0.25, r * 0.93).1, [1.0; 3]);
}

pub(crate) fn life_letters(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0; 3]);
    const C: usize = 80;
    const R: usize = 32;
    // Played afresh from the start of each round, so only the time matters.
    let round = (time / 30.0) as i32;
    let steps = ((time % 30.0) * 6.0) as usize;
    let mut grid: Vec<u8> = (0..C * R).map(|i| u8::from(hash(i as i32, round) < 0.32)).collect();
    for _ in 0..steps {
        let old = grid.clone();
        for (i, cell) in grid.iter_mut().enumerate() {
            let (x, y) = (i % C, i / C);
            let near = [(C - 1, R - 1), (0, R - 1), (1, R - 1), (C - 1, 0), (1, 0), (C - 1, 1), (0, 1), (1, 1)].iter().filter(|(dx, dy)| old[(y + dy) % R * C + (x + dx) % C] > 0).count();
            *cell = if near == 3 || (near == 2 && old[i] > 0) { old[i].saturating_add(1) } else { 0 };
        }
    }
    let (w, h) = size(canvas);
    for (i, &age) in grid.iter().enumerate().filter(|(_, &a)| a > 0) {
        let mark = if age == 1 { '+' } else if age < 5 { '*' } else { '@' };
        letter(canvas, mark, (h / R as f32) as u32, ((i % C) as f32 + 0.5) * w / C as f32, ((i / C) as f32 + 0.5) * h / R as f32, rainbow(0.35 + f32::from(age.min(20)) * 0.02));
    }
}

pub(crate) fn plasma_letters(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0; 3]);
    cells(canvas, |x, y, _, _| {
        let v = (x * 11.0 + time).sin() + (y * 9.0 - time * 1.3).sin() + ((x + y) * 8.0 + time * 0.7).sin() + ((x - 0.5).hypot(y - 0.5) * 22.0 - time * 2.0).sin();
        let level = v / 8.0 + 0.5;
        Some((shade(" .,:;ox%#@", level), rainbow(level + time * 0.05)))
    });
}

pub(crate) fn rocket(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| canvas.paint(|_, y| mix([0.0, 0.01, 0.06], [0.1, 0.03, 0.18], y)));
    let big = (h * 0.045) as u32;
    let tall = big as f32 * 0.95;
    let advance = big as f32 * 0.62;
    // Stars rush downwards, the nearer ones faster and drawn as streaks.
    for i in 0..130 {
        let near = hash(i, 3);
        let y = (hash(i, 2) * h + time * h * (0.08 + near * 0.55)).rem_euclid(h);
        let mark = if near > 0.75 { '|' } else if near > 0.4 { '+' } else { '.' };
        letter(canvas, mark, 10 + (near * 12.0) as u32, hash(i, 1) * w, y, [0.75, 0.85, 1.0].map(|v| v * (0.3 + near * 0.7)));
    }
    // A planet going by.
    let pass = (time / 26.0 + 0.3).fract();
    canvas.sphere(w * 0.2, pass * (h * 1.6) - h * 0.3, h * 0.11, [0.35, 0.55, 0.95], (-1.0, -1.0));
    const SHIP: [&str; 10] = [
        "     ^     ",
        "    / \\    ",
        "   /   \\   ",
        "  |  _  |  ",
        "  | (_) |  ",
        "  |     |  ",
        "  |     |  ",
        " /| | | |\\ ",
        "/ | | | | \\",
        "|_|_____|_|",
    ];
    let cx = w / 2.0 + (time * 0.7).sin() * w * 0.08;
    let top = h * 0.16 + (time * 1.9).sin() * h * 0.015;
    let left = cx - 5.5 * advance;
    let foot = top + 10.2 * tall;
    canvas.glow(cx, foot + tall, h * 0.2, [1.0, 0.55, 0.15], 0.55 + 0.15 * (time * 23.0).sin());
    for (row, line) in SHIP.iter().enumerate() {
        let colour = if row < 3 || row > 6 { [1.0, 0.45, 0.4] } else { [0.9, 0.93, 1.0] };
        mono(canvas, line, big, left, top + row as f32 * tall, colour);
    }
    // The flame: hot and narrow at the nozzle, ragged further down.
    for i in 0..150 {
        let age = (time * 1.9 + hash(i, 6)).fract();
        let spread = (hash(i, 7) - 0.5) * advance * (3.0 + age * 9.0);
        let mark = if age < 0.25 { '@' } else if age < 0.45 { '#' } else if age < 0.65 { '*' } else if age < 0.85 { ':' } else { '.' };
        let hot = mix([1.0, 0.95, 0.6], [1.0, 0.3, 0.05], age * 1.6);
        letter(canvas, mark, big, cx + spread, foot + age * h * 0.34, mix(hot, [0.35, 0.3, 0.4], (age - 0.6) * 2.5));
    }
}

pub(crate) fn city(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.02, 0.02, 0.1], [0.3, 0.1, 0.28], y));
        canvas.glow(w * 0.18, h * 0.18, h * 0.18, [0.85, 0.85, 0.7], 0.35);
        canvas.dot(w * 0.18, h * 0.18, h * 0.055, [0.96, 0.95, 0.85], 1.0);
    });
    let small = (h * 0.028) as u32;
    let (step, tall) = (small as f32 * 0.62, small as f32);
    for i in 0..80 {
        let glint = 0.55 + 0.45 * (time * 1.5 + i as f32).sin();
        letter(canvas, if glint > 0.85 { '*' } else { '.' }, small, hash(i, 1) * w, hash(i, 2) * h * 0.4, [0.8, 0.85, 1.0].map(|v| v * glint));
    }
    // A plane crossing with a blinking light.
    let plane = (time * w * 0.04).rem_euclid(w * 1.4) - w * 0.2;
    mono(canvas, "--=>", small, plane, h * 0.1, [0.7, 0.75, 0.85]);
    if (time * 2.0).fract() < 0.3 {
        canvas.glow(plane, h * 0.1 + tall * 0.6, tall, [1.0, 0.2, 0.2], 1.0);
    }
    let ground = h * 0.84;
    // Far towers first, then near ones over them.
    for (layer, shade, high) in [(0, [0.11, 0.09, 0.24], 0.5), (1, [0.04, 0.05, 0.12], 0.36)] {
        let mut x = -(layer as f32) * step * 3.0;
        let mut n = 0;
        while x < w {
            let cols = 6 + (hash(n, 10 + layer) * 6.0) as i32;
            let rows = ((0.25 + 0.75 * hash(n, 20 + layer)) * h * high / tall) as i32 + 3;
            let wide = cols as f32 * step;
            let top = ground - rows as f32 * tall;
            canvas.rect(x, top, wide, ground - top, shade, 1.0);
            mono(canvas, &"_".repeat(cols as usize), small, x, top - tall * 0.9, [0.45, 0.4, 0.7]);
            for row in 0..rows - 1 {
                for col in (1..cols - 1).step_by(2) {
                    // Each window changes its mind now and then.
                    let seed = n * 997 + row * 31 + col + layer * 5000;
                    let turn = ((time + hash(seed, 1) * 20.0) / (6.0 + hash(seed, 2) * 14.0)) as i32;
                    let lit = hash(seed, turn) > 0.6;
                    let glow = if layer == 0 { 0.55 } else { 1.0 };
                    let colour = if lit { [1.0, 0.82, 0.4].map(|v| v * glow) } else { [0.2, 0.22, 0.4] };
                    letter(canvas, if lit { '#' } else { ':' }, small, x + (col as f32 + 0.5) * step, top + (row as f32 + 0.8) * tall, colour);
                }
            }
            x += wide + step;
            n += 1;
        }
    }
    canvas.rect(0.0, ground, w, h - ground, [0.03, 0.03, 0.07], 1.0);
    let big = (h * 0.035) as u32;
    for (lane, way, art, colour) in [(0.87, 1.0, "_/o\\_>", [1.0, 0.9, 0.6]), (0.93, -1.0, "<_/o\\_", [1.0, 0.35, 0.3])] {
        for car in 0..4 {
            let x = (hash(car, 40) * w + way * time * w * 0.12).rem_euclid(w * 1.2) - w * 0.1;
            let front = if way > 0.0 { x + big as f32 * 3.6 } else { x };
            canvas.glow(front, h * lane + big as f32 * 0.6, big as f32 * 1.6, colour, 0.6);
            mono(canvas, art, big, x, h * lane, colour);
        }
    }
    for column in (0..(w / step) as i32).step_by(3) {
        letter(canvas, '-', small, column as f32 * step, h * 0.91 + tall * 0.5, [0.55, 0.55, 0.65]);
    }
}
