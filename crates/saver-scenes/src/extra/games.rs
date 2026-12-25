//! More games that play themselves. Each is worked out from the time alone.

use crate::anim::{caption, size, sky, smooth};
use crate::art::Backdrop;
use crate::draw::{rainbow, Rgb};
use super::space::{add, seen, turned as spun, Faces, Point};
use crate::{hash, Canvas};
use std::f32::consts::TAU;

/// Which round this is, and how far into it.
fn round(time: f32, long: f32) -> (i32, f32) {
    ((time / long) as i32, time.rem_euclid(long))
}

const PIECES: [[(i32, i32); 4]; 7] = [
    [(0, 0), (1, 0), (2, 0), (3, 0)],
    [(0, 0), (1, 0), (0, 1), (1, 1)],
    [(0, 0), (1, 0), (2, 0), (1, 1)],
    [(0, 0), (0, 1), (1, 1), (2, 1)],
    [(2, 0), (0, 1), (1, 1), (2, 1)],
    [(1, 0), (2, 0), (0, 1), (1, 1)],
    [(0, 0), (1, 0), (1, 1), (2, 1)],
];
const WIDE: i32 = 10;
const TALL: i32 = 18;
type Well = [[u8; WIDE as usize]; TALL as usize];

fn turned(kind: usize, turns: usize) -> [(i32, i32); 4] {
    let mut cells = PIECES[kind];
    for _ in 0..turns {
        cells = cells.map(|(x, y)| (-y, x));
        let left = cells.iter().map(|c| c.0).min().unwrap_or(0);
        let top = cells.iter().map(|c| c.1).min().unwrap_or(0);
        cells = cells.map(|(x, y)| (x - left, y - top));
    }
    cells
}

fn fits(well: &Well, cells: &[(i32, i32); 4], x: i32, y: i32) -> bool {
    cells.iter().all(|c| {
        let (cx, cy) = (c.0 + x, c.1 + y);
        (0..WIDE).contains(&cx) && cy < TALL && (cy < 0 || well[cy as usize][cx as usize] == 0)
    })
}

/// Where a piece's four squares lie, its turn and its column.
type Place = ([(i32, i32); 4], i32, i32);

/// The best resting place: low, with few holes and full rows cleared.
fn best(well: &Well, kind: usize) -> Option<Place> {
    let mut chosen = None;
    let mut score = f32::MIN;
    for turns in 0..4 {
        let cells = turned(kind, turns);
        for x in 0..WIDE {
            if !fits(well, &cells, x, 0) {
                continue;
            }
            let y = (0..TALL).take_while(|&y| fits(well, &cells, x, y)).last().unwrap_or(0);
            let mut after = *well;
            cells.iter().for_each(|c| after[(c.1 + y) as usize][(c.0 + x) as usize] = 1);
            let full = after.iter().filter(|row| row.iter().all(|&v| v > 0)).count() as f32;
            let (mut holes, mut height) = (0, 0);
            for column in 0..WIDE as usize {
                if let Some(top) = (0..TALL as usize).find(|&r| after[r][column] > 0) {
                    height += TALL as usize - top;
                    holes += (top..TALL as usize).filter(|&r| after[r][column] == 0).count();
                }
            }
            let value = full * 8.0 - holes as f32 * 7.0 - height as f32 * 0.6 + y as f32;
            if value > score {
                (score, chosen) = (value, Some((cells, x, y)));
            }
        }
    }
    chosen
}

pub(crate) fn stacker(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.07, 0.05, 0.14], [0.01, 0.01, 0.04]);
    let (w, h) = size(canvas);
    let cell = (h / (TALL + 2) as f32).min(w / (WIDE + 2) as f32);
    let (left, top) = ((w - cell * WIDE as f32) / 2.0, (h - cell * TALL as f32) / 2.0);
    canvas.rect(left - 3.0, top - 3.0, cell * WIDE as f32 + 6.0, cell * TALL as f32 + 6.0, [0.3, 0.3, 0.45], 1.0);
    canvas.rect(left, top, cell * WIDE as f32, cell * TALL as f32, [0.02, 0.02, 0.05], 1.0);
    const EACH: f32 = 0.7;
    let (game, age) = round(time, 100.0 * EACH);
    let (moves, part) = ((age / EACH) as i32, (age / EACH).fract());
    let mut well: Well = [[0; WIDE as usize]; TALL as usize];
    let mut lines = 0;
    let block = |canvas: &mut Canvas, x: i32, y: f32, kind: u8| {
        let colour = rainbow(kind as f32 / 7.0);
        let (px, py) = (left + x as f32 * cell, top + y * cell);
        canvas.rect(px + 1.0, py + 1.0, cell - 2.0, cell - 2.0, colour.map(|v| v * 0.7), 1.0);
        canvas.rect(px + 4.0, py + 4.0, cell - 8.0, cell - 8.0, colour, 1.0);
    };
    for n in 0..=moves {
        let kind = (hash(n, game * 13 + 1) * 7.0) as usize % 7;
        let Some((cells, x, y)) = best(&well, kind) else { break };
        if n == moves {
            for c in cells {
                let at = y as f32 * (part * 1.4).min(1.0) + c.1 as f32;
                block(canvas, c.0 + x, at, kind as u8);
            }
            break;
        }
        cells.iter().for_each(|c| well[(c.1 + y) as usize][(c.0 + x) as usize] = kind as u8 + 1);
        for row in 0..TALL as usize {
            if well[row].iter().all(|&v| v > 0) {
                well.copy_within(0..row, 1);
                well[0] = [0; WIDE as usize];
                lines += 1;
            }
        }
    }
    for (y, row) in well.iter().enumerate() {
        for (x, &kind) in row.iter().enumerate() {
            if kind > 0 {
                block(canvas, x as i32, y as f32, kind - 1);
            }
        }
    }
    caption(canvas, &format!("LINES {lines}"), (cell * 0.9) as u32, left / 2.0, top, [1.0; 3]);
}

pub(crate) fn swarm(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.0, 0.0, 0.05], [0.03, 0.02, 0.1]);
    let (w, h) = size(canvas);
    for i in 0..80 {
        canvas.dot(hash(i, 1) * w, hash(i, 2) * h, 0.8, [0.6, 0.6, 0.8], 0.7);
    }
    const COLUMNS: usize = 8;
    const ROWS: usize = 4;
    const SHOT: f32 = 0.9;
    let (wave, age) = round(time, (COLUMNS * ROWS) as f32 * SHOT + 2.0);
    let gap = (w * 0.7 / COLUMNS as f32).min(h * 0.12);
    let march = |t: f32| (t * 0.8).sin() * gap * 0.9;
    let creature = |i: usize, t: f32| {
        let (column, row) = (i % COLUMNS, i / COLUMNS);
        (
            w / 2.0 + (column as f32 - (COLUMNS - 1) as f32 / 2.0) * gap + march(t),
            h * 0.12 + row as f32 * gap * 0.8 + t * h * 0.006,
        )
    };
    // Shot from the bottom row up, the columns in a jumbled order.
    let target = |n: usize| (ROWS - 1 - n / COLUMNS) * COLUMNS + (n * 5 + wave as usize) % COLUMNS;
    let shots = (age / SHOT) as usize;
    let part = (age / SHOT).fract();
    let dead: Vec<usize> = (0..shots.min(COLUMNS * ROWS)).map(target).collect();
    for i in (0..COLUMNS * ROWS).filter(|i| !dead.contains(i)) {
        let (x, y) = creature(i, age);
        let colour = rainbow((i / COLUMNS) as f32 / ROWS as f32 + 0.3);
        let s = gap * 0.26;
        canvas.ellipse(x, y, s, s * 0.7, colour, 1.0);
        let wag = if (age * 3.0) as i32 % 2 == 0 { s * 0.35 } else { -s * 0.1 };
        for side in [-1.0, 1.0] {
            canvas.line((x + side * s * 0.6, y + s * 0.4), (x + side * (s + wag), y + s * 1.1), 1.6, colour, 1.0);
            canvas.line((x + side * s * 0.4, y - s * 0.5), (x + side * s * 0.8, y - s * 1.1), 1.2, colour, 1.0);
            canvas.dot(x + side * s * 0.35, y - s * 0.1, s * 0.16, [0.0; 3], 1.0);
        }
    }
    let base = h * 0.9;
    // The ship slides under its next target and fires when there.
    let aim = |n: usize| creature(target(n.min(COLUMNS * ROWS - 1)), n as f32 * SHOT + SHOT).0;
    let from = if shots == 0 { w / 2.0 } else { aim(shots - 1) };
    let ship = from + (aim(shots) - from) * (part * 2.0).min(1.0);
    canvas.polygon(&[(ship, base - 22.0), (ship + 24.0, base + 10.0), (ship - 24.0, base + 10.0)], [0.4, 0.95, 1.0], 1.0);
    if shots < COLUMNS * ROWS {
        if part > 0.5 {
            let goal = creature(target(shots), age + (1.0 - part) * SHOT).1;
            let y = base - 22.0 + (goal - base + 22.0) * (part - 0.5) * 2.0;
            canvas.line((aim(shots), y), (aim(shots), y + 16.0), 2.0, [1.0, 0.95, 0.5], 1.0);
        }
    } else {
        caption(canvas, "WAVE CLEARED", 34, w / 2.0, h * 0.45, [1.0; 3]);
    }
}

pub(crate) fn flyer(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.3, 0.65, 0.95], [0.75, 0.9, 1.0]);
    let (w, h) = size(canvas);
    let apart = h * 0.62;
    let speed = h * 0.28;
    let bird_x = w * 0.3;
    let gap_of = |n: i32| h * (0.28 + 0.42 * hash(n, 4));
    let travelled = time * speed;
    let first = ((travelled - w) / apart).floor() as i32;
    for n in first..first + (w * 2.0 / apart) as i32 + 4 {
        let x = n as f32 * apart - travelled;
        let gap = gap_of(n);
        for (from, to, lip) in [(0.0, gap - h * 0.14, gap - h * 0.14 - 16.0), (gap + h * 0.14, h, gap + h * 0.14)] {
            canvas.rect(x, from, h * 0.11, to - from, [0.2, 0.65, 0.25], 1.0);
            canvas.rect(x + 8.0, from, 10.0, to - from, [0.45, 0.85, 0.4], 1.0);
            canvas.rect(x - 6.0, lip, h * 0.11 + 12.0, 16.0, [0.15, 0.5, 0.2], 1.0);
        }
    }
    // It eases from one gap to the next, flapping as it goes.
    let at = (travelled + bird_x - h * 0.055) / apart;
    let (n, part) = (at.floor() as i32, at.fract());
    let ease = ((part - 0.2) / 0.6).clamp(0.0, 1.0);
    let y = gap_of(n) + (gap_of(n + 1) - gap_of(n)) * ease * ease * (3.0 - 2.0 * ease) + (time * 9.0).sin() * h * 0.012;
    let r = h * 0.035;
    canvas.ellipse(bird_x, y, r * 1.2, r, [1.0, 0.82, 0.15], 1.0);
    canvas.ellipse(bird_x - r * 0.4, y + (time * 18.0).sin() * r * 0.4, r * 0.6, r * 0.35, [1.0, 0.95, 0.7], 1.0);
    canvas.dot(bird_x + r * 0.5, y - r * 0.35, r * 0.3, [1.0; 3], 1.0);
    canvas.dot(bird_x + r * 0.58, y - r * 0.35, r * 0.14, [0.0; 3], 1.0);
    canvas.polygon(&[(bird_x + r, y), (bird_x + r * 1.8, y + r * 0.2), (bird_x + r, y + r * 0.45)], [1.0, 0.45, 0.1], 1.0);
    let passed = (((travelled + bird_x) / apart) as i32 - (bird_x / apart) as i32).max(0);
    caption(canvas, &passed.to_string(), 54, w / 2.0, h * 0.05, [1.0; 3]);
}

pub(crate) fn minesweeper(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.08, 0.09, 0.14]);
    let (w, h) = size(canvas);
    const C: usize = 12;
    const R: usize = 9;
    let cell = (w / (C + 1) as f32).min(h / (R + 1) as f32);
    let (left, top) = ((w - cell * C as f32) / 2.0, (h - cell * R as f32) / 2.0);
    const STEP: f32 = 0.35;
    let (game, age) = round(time, 34.0);
    let mine = |i: usize| hash(i as i32, game * 31 + 5) < 0.15;
    let around = |i: usize| {
        let (x, y) = ((i % C) as i32, (i / C) as i32);
        (-1..=1).flat_map(move |dy| (-1..=1).map(move |dx| (x + dx, y + dy)))
            .filter(move |&(a, b)| (a, b) != (x, y) && (0..C as i32).contains(&a) && (0..R as i32).contains(&b))
            .map(|(a, b)| b as usize * C + a as usize)
    };
    let count = |i: usize| around(i).filter(|&n| mine(n)).count();
    let mut open = [false; C * R];
    let mut moves = (age / STEP) as usize;
    for k in 0..C * R {
        let i = (k * 41 + game as usize * 7) % (C * R);
        if moves == 0 {
            break;
        }
        if mine(i) || open[i] {
            continue;
        }
        moves -= 1;
        let mut wave = vec![i];
        while let Some(at) = wave.pop() {
            if !open[at] {
                open[at] = true;
                // An empty square opens its neighbours.
                if count(at) == 0 {
                    wave.extend(around(at));
                }
            }
        }
    }
    let done = (0..C * R).all(|i| mine(i) || open[i]);
    for i in 0..C * R {
        let (x, y) = (left + (i % C) as f32 * cell, top + (i / C) as f32 * cell);
        let face: Rgb = if open[i] { [0.78, 0.8, 0.84] } else { [0.3, 0.42, 0.7] };
        canvas.rect(x + 2.0, y + 2.0, cell - 4.0, cell - 4.0, face, 1.0);
        let n = count(i);
        if open[i] && n > 0 {
            let colour = [[0.1, 0.2, 0.9], [0.0, 0.5, 0.1], [0.85, 0.1, 0.1], [0.3, 0.0, 0.55]][(n - 1).min(3)];
            caption(canvas, &n.to_string(), (cell * 0.7) as u32, x + cell / 2.0, y + cell * 0.08, colour);
        }
        // Flagged once every safe square beside it shows it must be a mine.
        if mine(i) && (done || around(i).filter(|&a| !mine(a)).all(|a| open[a])) {
            canvas.line((x + cell * 0.4, y + cell * 0.2), (x + cell * 0.4, y + cell * 0.8), 2.0, [0.95; 3], 1.0);
            canvas.polygon(&[(x + cell * 0.42, y + cell * 0.18), (x + cell * 0.78, y + cell * 0.34), (x + cell * 0.42, y + cell * 0.5)], [1.0, 0.25, 0.2], 1.0);
        }
    }
    if done {
        canvas.rect(w / 2.0 - cell * 3.0, canvas.height as f32 / 2.0 - cell * 0.8, cell * 6.0, cell * 1.6, [0.03, 0.05, 0.08], 0.85);
        caption(canvas, "CLEARED", cell as u32, w / 2.0, canvas.height as f32 / 2.0 - cell * 0.55, [0.5, 1.0, 0.6]);
    }
}

/// Slides one line towards its start; equal neighbours join once.
pub(crate) fn merge(line: [u32; 4]) -> [u32; 4] {
    let mut out = [0; 4];
    let mut at = 0;
    let mut joined = false;
    for v in line.into_iter().filter(|&v| v > 0) {
        if at > 0 && out[at - 1] == v && !joined {
            out[at - 1] = v * 2;
            joined = true;
        } else {
            out[at] = v;
            at += 1;
            joined = false;
        }
    }
    out
}

pub(crate) fn tile_merge(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.16, 0.13, 0.11], [0.07, 0.05, 0.05]);
    let (w, h) = size(canvas);
    let cell = (h / 4.8).min(w / 4.8);
    let (left, top) = ((w - cell * 4.0) / 2.0, (h - cell * 4.0) / 2.0);
    let (game, age) = round(time, 90.0);
    let mut grid = [0u32; 16];
    let spawn = |grid: &mut [u32; 16], n: i32| {
        let free: Vec<usize> = (0..16).filter(|&i| grid[i] == 0).collect();
        if !free.is_empty() {
            let at = free[(hash(n, game * 17 + 2) * free.len() as f32) as usize % free.len()];
            grid[at] = if hash(n, game + 77) < 0.9 { 2 } else { 4 };
        }
    };
    spawn(&mut grid, -1);
    spawn(&mut grid, -2);
    // Down, left, right, up: the first that changes something.
    let index = |way: usize, line: usize, k: usize| match way {
        0 => (3 - k) * 4 + line,
        1 => line * 4 + k,
        2 => line * 4 + 3 - k,
        _ => k * 4 + line,
    };
    for n in 0..(age / 0.3) as i32 {
        let moved = (0..4).find_map(|way| {
            let mut next = grid;
            for line in 0..4 {
                let slid = merge(std::array::from_fn(|k| grid[index(way, line, k)]));
                (0..4).for_each(|k| next[index(way, line, k)] = slid[k]);
            }
            (next != grid).then_some(next)
        });
        let Some(next) = moved else { break };
        grid = next;
        spawn(&mut grid, n);
    }
    canvas.rect(left - 6.0, top - 6.0, cell * 4.0 + 12.0, cell * 4.0 + 12.0, [0.45, 0.4, 0.36], 1.0);
    for (i, &v) in grid.iter().enumerate() {
        let (x, y) = (left + (i % 4) as f32 * cell, top + (i / 4) as f32 * cell);
        let colour = if v == 0 { [0.55, 0.5, 0.46] } else { rainbow(0.14 - v.trailing_zeros() as f32 * 0.085).map(|c| c * 0.75 + 0.1) };
        canvas.rect(x + 6.0, y + 6.0, cell - 12.0, cell - 12.0, colour, 1.0);
        if v > 0 {
            caption(canvas, &v.to_string(), (cell * 0.34) as u32, x + cell / 2.0, y + cell * 0.28, [1.0; 3]);
        }
    }
}

pub(crate) fn memory_match(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.05, 0.2, 0.16], [0.02, 0.08, 0.08]);
    let (w, h) = size(canvas);
    let cell = (w / 6.6).min(h / 4.6);
    let (left, top) = ((w - cell * 6.0) / 2.0, (h - cell * 4.0) / 2.0);
    let (game, age) = round(time, 12.0 * 2.2 + 3.0);
    let mut deck: [usize; 24] = std::array::from_fn(|i| i / 2);
    for i in (1..24).rev() {
        deck.swap(i, (hash(i as i32, game * 7 + 3) * i as f32) as usize);
    }
    // Pairs are found one by one; a wrong guess comes first now and then.
    let turn = (age / 2.2) as usize;
    let part = age - turn as f32 * 2.2;
    let found = |pair: usize| pair < turn;
    let first = deck.iter().position(|&p| p == turn);
    let second = deck.iter().rposition(|&p| p == turn);
    let wrong = deck.iter().position(|&p| p > turn);
    let guess = if turn % 3 == 1 && part < 1.2 { wrong } else { second };
    for (i, &pair) in deck.iter().enumerate() {
        let (x, y) = (left + (i % 6) as f32 * cell, top + (i / 6) as f32 * cell);
        let up = found(pair) || (turn < 12 && ((Some(i) == first && part > 0.2) || (Some(i) == guess && part > 0.6)));
        let face = if up { [0.95, 0.95, 0.9] } else { [0.25, 0.3, 0.75] };
        canvas.rect(x + 6.0, y + 6.0, cell - 12.0, cell - 12.0, face, 1.0);
        let (cx, cy, r) = (x + cell / 2.0, y + cell / 2.0, cell * 0.27);
        if !up {
            canvas.dot(cx, cy, r * 0.5, [0.5, 0.55, 0.95], 1.0);
            continue;
        }
        // Twelve pictures: a shape with so many sides, in its own colour.
        let sides = 3 + pair % 6;
        let colour = rainbow(pair as f32 / 12.0).map(|c| c * 0.85);
        let corners: Vec<_> = (0..sides * if pair < 6 { 1 } else { 2 })
            .map(|k| {
                let many = sides * if pair < 6 { 1 } else { 2 };
                let reach = if pair >= 6 && k % 2 == 1 { r * 0.45 } else { r };
                let a = k as f32 / many as f32 * TAU - TAU / 4.0;
                (cx + a.cos() * reach, cy + a.sin() * reach)
            })
            .collect();
        canvas.polygon(&corners, colour, 1.0);
    }
    if turn >= 12 {
        canvas.rect(w / 2.0 - cell * 2.3, canvas.height as f32 / 2.0 - cell * 0.45, cell * 4.6, cell * 0.9, [0.03, 0.08, 0.08], 0.85);
        caption(canvas, "ALL PAIRS FOUND", (cell * 0.4) as u32, w / 2.0, canvas.height as f32 / 2.0 - cell * 0.22, [1.0; 3]);
    }
}

pub(crate) fn fruit_reels(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.2, 0.03, 0.12], [0.05, 0.01, 0.05]);
    let (w, h) = size(canvas);
    let cell = (w / 4.2).min(h / 4.0);
    let (left, mid) = (w / 2.0 - cell * 1.5, h / 2.0);
    let (spin, age) = round(time, 5.0);
    let win = hash(spin, 8) < 0.35;
    let result = |reel: i32| if win { (hash(spin, 1) * 5.0) as i32 } else { (hash(spin, reel + 2) * 5.0) as i32 % 5 };
    let picture = |canvas: &mut Canvas, kind: i32, x: f32, y: f32| {
        let r = cell * 0.26;
        match kind.rem_euclid(5) {
            0 => {
                for side in [-0.5, 0.5] {
                    canvas.line((x + side * r, y + r * 0.3), (x + r * 0.2, y - r), 3.0, [0.2, 0.6, 0.2], 1.0);
                    canvas.sphere(x + side * r * 1.2, y + r * 0.45, r * 0.55, [0.9, 0.1, 0.2], (-1.0, -1.0));
                }
            }
            1 => canvas.sphere(x, y, r, [1.0, 0.85, 0.1], (-1.0, -1.0)),
            2 => canvas.sphere(x, y, r, [1.0, 0.5, 0.05], (-1.0, -1.0)),
            3 => caption(canvas, "7", (cell * 0.75) as u32, x, y - cell * 0.42, [0.9, 0.1, 0.15]),
            _ => canvas.polygon(&[(x, y - r), (x + r, y), (x, y + r), (x - r, y)], [0.2, 0.55, 1.0], 1.0),
        }
    };
    // The cabinet, its brass edge, lamps and lever.
    let (cx, cy) = (left - cell * 0.35, mid - cell * 1.95);
    let (cw, ch) = (cell * 3.7, cell * 3.75);
    canvas.rect(cx - 8.0, cy - 8.0, cw + 16.0, ch + 16.0, [0.95, 0.75, 0.3], 1.0);
    canvas.rect(cx, cy, cw, ch, [0.62, 0.07, 0.12], 1.0);
    canvas.rect(left - 6.0, mid - cell * 1.2, cell * 3.0 + 12.0, cell * 2.4, [0.12, 0.05, 0.08], 1.0);
    caption(canvas, "FRUIT REELS", (cell * 0.34) as u32, w / 2.0, cy + cell * 0.14, [1.0, 0.85, 0.35]);
    for i in 0..30 {
        let along = i as f32 / 30.0;
        let lit = (i + (time * 6.0) as i32) % 3 == 0;
        let colour = if lit { [1.0, 0.95, 0.6] } else { [0.45, 0.25, 0.1] };
        for y in [cy + 9.0, cy + ch - 9.0] {
            canvas.dot(cx + 14.0 + along * (cw - 24.0), y, 4.5, colour, 1.0);
        }
    }
    let pull = if age < 0.6 { (age / 0.6 * std::f32::consts::PI).sin() } else { 0.0 };
    let knob = (cx + cw + cell * 0.38, mid - cell * (1.0 - 1.5 * pull));
    canvas.line((cx + cw, mid + cell * 0.6), (knob.0, mid + cell * 0.6), 6.0, [0.6, 0.62, 0.68], 1.0);
    canvas.line((knob.0, mid + cell * 0.6), knob, 6.0, [0.75, 0.77, 0.82], 1.0);
    canvas.sphere(knob.0, knob.1, cell * 0.17, [0.9, 0.1, 0.15], (-1.0, -1.0));
    canvas.rect(left, mid + cell * 1.35, cell * 3.0, cell * 0.3, [0.15, 0.03, 0.06], 1.0);
    for reel in 0..3 {
        let x = left + reel as f32 * cell;
        canvas.rect(x + 6.0, mid - cell * 1.1, cell - 12.0, cell * 2.2, [0.94, 0.93, 0.88], 1.0);
        let stop = 1.4 + reel as f32 * 0.6;
        let left_to_go = (stop - age).max(0.0);
        let position = result(reel) as f32 + left_to_go * left_to_go * 6.0;
        let base = position.floor() as i32;
        for edge in 0..10 {
            // Shade towards the top and bottom makes the reel look round.
            let dark = 0.05 * (10 - edge) as f32;
            for y in [mid - cell * 1.1 + edge as f32 * cell * 0.05, mid + cell * 1.05 - edge as f32 * cell * 0.05] {
                canvas.rect(x + 6.0, y, cell - 12.0, cell * 0.05, [0.0; 3], dark);
            }
        }
        for k in -1..=1 {
            let y = mid + (k as f32 + position.fract()) * cell * 0.75 - if k == 1 && position.fract() > 0.6 { cell * 0.02 } else { 0.0 };
            if (y - mid).abs() < cell * 0.8 {
                picture(canvas, base - k, x + cell / 2.0, y);
            }
        }
    }
    canvas.rect(left - 8.0, mid - 2.0, cell * 3.0 + 16.0, 4.0, [1.0, 0.8, 0.2], 0.5);
    let same = result(0) == result(1) && result(1) == result(2);
    if age > 2.8 && same && (age * 4.0) as i32 % 2 == 0 {
        caption(canvas, "THREE ALIKE!", (cell * 0.3) as u32, w / 2.0, mid + cell * 1.36, [1.0, 0.9, 0.3]);
    }
}

const DOMINOES: usize = 60;
/// How far apart they stand, how tall, thick and wide they are.
const APART: f32 = 0.55;
const DOMINO_TALL: f32 = 1.05;
const THICK: f32 = 0.16;
const DOMINO_WIDE: f32 = 0.56;

/// Where the run has got to `along` it, and the way it is heading.
fn path(along: f32) -> ([f32; 2], [f32; 2]) {
    let z = |x: f32| (x * 0.42).sin() * 2.2;
    let slope = (along * 0.42).cos() * 0.42 * 2.2;
    let long = slope.hypot(1.0);
    ([along, z(along)], [1.0 / long, slope / long])
}

/// How long the run is shown, when the first is struck, how long one takes
/// to go flat unhindered, and when they begin to be stood up again.
const RUN: f32 = 17.0;
const PUSH: f32 = 1.2;
const DROP: f32 = 0.5;
const STAND: f32 = 14.2;

/// How far each has turned at `age`, from where their feet are along the run.
/// Each falls freely until it meets the next, then rests against it.
fn leaning(feet: &[f32], age: f32) -> [f32; DOMINOES] {
    use std::f32::consts::FRAC_PI_2;
    let mut apart = [APART; DOMINOES];
    let mut start = [PUSH; DOMINOES];
    for i in 1..DOMINOES {
        let (a, b) = (path(feet[i - 1]).0, path(feet[i]).0);
        apart[i - 1] = (b[0] - a[0]).hypot(b[1] - a[1]);
        // The next is struck when the top of this one reaches it.
        let touch = ((apart[i - 1] - THICK) / DOMINO_TALL).asin();
        start[i] = start[i - 1] + DROP * (touch / FRAC_PI_2).sqrt();
    }
    let mut lean = [0.0; DOMINOES];
    let mut next = 0.0f32;
    for i in (0..DOMINOES).rev() {
        let part = ((age - start[i]) / DROP).max(0.0);
        let mut to = (part * part * FRAC_PI_2).min(FRAC_PI_2);
        if i + 1 < DOMINOES {
            to = to.min(next + ((apart[i] * next.cos() - THICK) / DOMINO_TALL).clamp(-1.0, 1.0).asin());
        }
        next = to;
        // Stood up again one after another, from the first.
        lean[i] = to * (1.0 - smooth((age - STAND - i as f32 * 0.018) / 0.6));
    }
    lean
}

/// A line of dominoes going over, one into the next, followed by the eye.
pub(crate) fn dominoes(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.1, 0.07, 0.16], [0.28, 0.16, 0.14]);
    let (w, h) = size(canvas);
    let (run, age) = round(time, RUN);
    // Where each one's foot is along the run.
    let mut feet = Vec::with_capacity(DOMINOES);
    let mut along = 0.0;
    for _ in 0..DOMINOES {
        feet.push(along);
        along += APART * path(along).1[0];
    }
    let lean_of = leaning(&feet, age);
    let fall = |i: usize| lean_of[i];
    // The eye goes along with the front of the fall, then back to the start.
    let step = DROP * (((APART - THICK) / DOMINO_TALL).asin() / std::f32::consts::FRAC_PI_2).sqrt();
    let back_again = smooth((age - STAND) / (RUN - STAND - 0.3));
    let front = ((age - PUSH) / step).clamp(0.0, (DOMINOES - 1) as f32) * (1.0 - back_again);
    let eye = feet[front as usize] + (feet[(front as usize + 1).min(DOMINOES - 1)] - feet[front as usize]) * front.fract();
    let target = path(eye).0;
    let view = |p: Point| add(spun([p[0] - target[0], p[1] - 0.3, p[2] - target[1] * 0.6], 0.35, -0.5), [0.0, 0.0, 7.0]);
    // The table: boards running across.
    for k in -12..=12 {
        let z = k as f32 * 0.6;
        let shade = if k % 2 == 0 { [0.42, 0.26, 0.15] } else { [0.37, 0.22, 0.13] };
        let x0 = (target[0] - 11.0).floor();
        let mut boards = Faces::default();
        for piece in 0..22 {
            let x = x0 + piece as f32;
            boards.add(&[view([x, 0.0, z]), view([x + 1.0, 0.0, z]), view([x + 1.0, 0.0, z + 0.6]), view([x, 0.0, z + 0.6])], shade);
        }
        boards.paint(canvas, 40.0);
    }
    let mut order: Vec<(f32, usize)> = (0..DOMINOES).filter(|&i| (feet[i] - eye).abs() < 11.0).map(|i| {
        let (p, _) = path(feet[i]);
        (view([p[0], DOMINO_TALL / 2.0, p[1]])[2], i)
    }).collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0));
    for &(_, i) in &order {
        let ([x, z], [dx, dz]) = path(feet[i]);
        let lean = fall(i);
        // It turns about the foot of its leading face.
        let place = |ahead: f32, up: f32, side: f32| {
            let f = THICK / 2.0 + (ahead - THICK / 2.0) * lean.cos() + up * lean.sin();
            let y = -(ahead - THICK / 2.0) * lean.sin() + up * lean.cos();
            view([x + dx * f - dz * side, y, z + dz * f + dx * side])
        };
        let shadow: Vec<_> = [(-THICK, -DOMINO_WIDE), (THICK + DOMINO_TALL * lean.sin(), -DOMINO_WIDE), (THICK + DOMINO_TALL * lean.sin(), DOMINO_WIDE), (-THICK, DOMINO_WIDE)]
            .iter()
            .map(|&(f, s)| seen(canvas, view([x + dx * f - dz * s * 0.55 + 0.08, 0.005, z + dz * f + dx * s * 0.55 + 0.08])))
            .collect();
        canvas.polygon(&shadow, [0.0; 3], 0.28);
        let corner = |k: usize| place(if k & 1 == 0 { -THICK / 2.0 } else { THICK / 2.0 }, if k & 2 == 0 { 0.0 } else { DOMINO_TALL }, if k & 4 == 0 { -DOMINO_WIDE / 2.0 } else { DOMINO_WIDE / 2.0 });
        let colour = rainbow(i as f32 / 40.0 + run as f32 * 0.21).map(|v| v * 0.85 + 0.12);
        let mut block = Faces::default();
        for face in [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]] {
            block.add(&face.map(corner), colour);
        }
        block.paint(canvas, 26.0);
        // Spots on whichever broad face is turned to the eye.
        for (ahead, value) in [(-THICK / 2.0 - 0.003, 1 + i % 6), (THICK / 2.0 + 0.003, 1 + (i * 5 + 2) % 6)] {
            let normal = place(ahead * 3.0, DOMINO_TALL / 2.0, 0.0);
            let middle = place(ahead, DOMINO_TALL / 2.0, 0.0);
            if (0..3).map(|k| (normal[k] - middle[k]) * middle[k]).sum::<f32>() >= 0.0 {
                continue;
            }
            let bar: Vec<_> = [(0.49, -0.42), (0.49, 0.42), (0.52, 0.42), (0.52, -0.42)].iter().map(|&(u, s)| seen(canvas, place(ahead, DOMINO_TALL * u, DOMINO_WIDE * s))).collect();
            canvas.polygon(&bar, [0.08; 3], 0.8);
            for half in [0.26, 0.76] {
                for (a, b) in super::solid::pips(value as u32) {
                    let p = place(ahead, DOMINO_TALL * half + b * DOMINO_TALL * 0.28, a * DOMINO_WIDE * 0.55);
                    let at = seen(canvas, p);
                    canvas.dot(at.0, at.1, h * 0.052 / p[2], [1.0, 0.98, 0.93], 1.0);
                }
            }
        }
    }
    // The ball that starts it, rolling up to the first one.
    let roll = (age / PUSH).min(1.0);
    let ([x, z], [dx, dz]) = path(0.0);
    let back_off = 2.6 * (1.0 - roll * roll).max(back_again) + 0.34;
    let p = view([x - dx * back_off, 0.22, z - dz * back_off]);
    if p[2] > 1.0 {
        let at = seen(canvas, p);
        canvas.ellipse(at.0, at.1 + h * 0.23 / p[2], h * 0.24 / p[2], h * 0.07 / p[2], [0.0; 3], 0.3);
        canvas.sphere(at.0, at.1, h * 0.25 / p[2], [0.9, 0.92, 0.97], (-1.0, -1.0));
    }
    let down = (0..DOMINOES).filter(|&i| fall(i) > 0.3).count();
    caption(canvas, &format!("{down} / {DOMINOES}"), (h * 0.05) as u32, w * 0.5, h * 0.03, [1.0, 0.9, 0.7]);
}

/// Balls rolled up a lane into rings worth more the smaller they are.
pub(crate) fn skee_ball(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.08, 0.02, 0.14], [0.02, 0.01, 0.04]);
    let (w, h) = size(canvas);
    const EACH: f32 = 2.6;
    const BALLS: i32 = 9;
    let (game, age) = round(time, BALLS as f32 * EACH + 4.0);
    let cx = w / 2.0;
    let target = (cx, h * 0.36);
    // Half the lane's width at a height on the screen.
    let half = |y: f32| h * (0.19 + 0.55 * ((y / h - 0.6) / 0.4));
    // Cabinet walls and their lamps.
    for side in [-1.0, 1.0] {
        let edge = |y: f32, out: f32| (cx + side * (half(y) + out), y);
        canvas.polygon(&[edge(h * 0.6, 0.0), edge(h * 0.6, h * 0.07), edge(h, h * 0.13), edge(h, 0.0)], [0.45, 0.07, 0.12], 1.0);
        canvas.line(edge(h * 0.6, 0.0), edge(h, 0.0), 4.0, [1.0, 0.8, 0.35], 1.0);
        for i in 0..9 {
            let y = h * (0.62 + 0.045 * i as f32);
            let lit = (i + (time * 7.0) as i32) % 3 == 0;
            let at = edge(y, h * 0.05);
            if lit {
                canvas.glow(at.0, at.1, h * 0.035, [1.0, 0.8, 0.4], 0.8);
            }
            canvas.dot(at.0, at.1, h * 0.008, if lit { [1.0, 0.95, 0.75] } else { [0.5, 0.3, 0.2] }, 1.0);
        }
    }
    // The wooden lane, plank by plank.
    for i in 0..10 {
        let at = |y: f32, k: i32| (cx + half(y) * (k as f32 / 5.0 - 1.0), y);
        let shade = if i % 2 == 0 { [0.72, 0.5, 0.27] } else { [0.64, 0.43, 0.22] };
        canvas.polygon(&[at(h * 0.66, i), at(h * 0.66, i + 1), at(h, i + 1), at(h, i)], shade, 1.0);
    }
    // The lip that throws the ball up.
    canvas.polygon(&[(cx - half(h * 0.66), h * 0.66), (cx - h * 0.19, h * 0.6), (cx + h * 0.19, h * 0.6), (cx + half(h * 0.66), h * 0.66)], [0.9, 0.68, 0.4], 1.0);
    canvas.line((cx - h * 0.19, h * 0.6), (cx + h * 0.19, h * 0.6), 4.0, [1.0, 0.85, 0.55], 1.0);
    // The target board, leaning away, with a raised wall round each ring.
    canvas.ellipse(target.0, target.1, h * 0.31, h * 0.245, [0.95, 0.75, 0.3], 1.0);
    canvas.ellipse(target.0, target.1, h * 0.295, h * 0.232, [0.13, 0.1, 0.22], 1.0);
    // Each ring: radius, how low it sits, score and colour.
    let rings = [(0.235f32, 0.0f32, 10u32, [0.2, 0.42, 0.85]), (0.165, 0.012, 20, [0.15, 0.65, 0.45]), (0.1, 0.022, 40, [0.95, 0.6, 0.12]), (0.042, 0.028, 100, [0.9, 0.15, 0.22])];
    let lands = |n: i32| {
        let luck = hash(n + game * 17, 3);
        if luck < 0.38 { 0 } else if luck < 0.68 { 1 } else if luck < 0.9 { 2 } else { 3 }
    };
    let thrown = ((age / EACH) as i32).min(BALLS);
    let part = (age / EACH).fract();
    let landed = thrown < BALLS && part >= 0.82;
    for (k, &(r, low, value, colour)) in rings.iter().enumerate() {
        let (x, y) = (target.0, target.1 + h * low);
        let flash = landed && lands(thrown) == k && (part * 30.0) as i32 % 2 == 0;
        let lit = if flash { [1.0, 1.0, 0.85] } else { colour };
        canvas.ellipse(x, y + h * 0.012, h * r, h * r * 0.78, lit.map(|v| v * 0.45), 1.0);
        canvas.ellipse(x, y, h * r, h * r * 0.78, lit, 1.0);
        canvas.ellipse(x, y + h * 0.006, h * (r - 0.016), h * (r - 0.016) * 0.78, colour.map(|v| v * 0.28), 1.0);
        let label = if k == 3 { y - h * 0.02 } else { y - h * r * 0.78 + h * 0.022 };
        caption(canvas, &value.to_string(), (h * 0.032) as u32, x, label, [1.0; 3]);
    }
    let score: u32 = (0..thrown + i32::from(landed)).map(|n| rings[lands(n)].2).sum();
    // The scoreboard.
    canvas.rect(cx - h * 0.3, h * 0.015, h * 0.6, h * 0.095, [0.95, 0.75, 0.3], 1.0);
    canvas.rect(cx - h * 0.29, h * 0.023, h * 0.58, h * 0.079, [0.05, 0.02, 0.02], 1.0);
    caption(canvas, &format!("SCORE {score:03}"), (h * 0.062) as u32, cx, h * 0.03, [1.0, 0.35, 0.2]);
    // Balls still to come, waiting in the tray.
    let rail = |y: f32, out: f32| (cx + half(y) + h * out, y);
    canvas.polygon(&[rail(h * 0.6, 0.165), rail(h * 0.6, 0.235), rail(h, 0.235), rail(h, 0.165)], [0.2, 0.08, 0.1], 1.0);
    for out in [0.165, 0.235] {
        canvas.line(rail(h * 0.6, out), rail(h, out), 3.0, [0.95, 0.75, 0.3], 1.0);
    }
    for i in 0..(BALLS - thrown - 1).max(0) {
        let y = h * (0.965 - 0.047 * i as f32);
        canvas.sphere(cx + half(y) + h * 0.2, y, h * 0.024, [0.75, 0.5, 0.3], (-1.0, -1.0));
    }
    if thrown < BALLS {
        let (r, low, value, _) = rings[lands(thrown)];
        let spread = if r < 0.05 { 0.0 } else { (hash(thrown, game + 3) - 0.5) * r * 1.1 };
        // It comes to rest in the band between this ring and the next.
        let drop = if r < 0.05 { 0.008 } else { r * 0.78 - 0.03 };
        let spot = (target.0 + h * spread, target.1 + h * (low + drop));
        let take_off = (cx + (spot.0 - cx) * 0.4, h * 0.6);
        let (x, y, big, ground) = if part < 0.4 {
            // Rolling up the lane, shrinking with distance.
            let t = part / 0.4;
            let y = h * 0.97 - h * 0.37 * t;
            (cx + (take_off.0 - cx) * t, y - h * 0.03, h * (0.052 - 0.022 * t), Some(y))
        } else {
            let t = ((part - 0.4) / 0.42).min(1.0);
            let arc = (t * std::f32::consts::PI).sin() * h * 0.2;
            (take_off.0 + (spot.0 - take_off.0) * t, take_off.1 - h * 0.03 + (spot.1 - take_off.1 + h * 0.03) * t - arc, h * (0.03 - 0.008 * t), None)
        };
        if let Some(floor) = ground {
            canvas.ellipse(x, floor, big * 1.1, big * 0.4, [0.0; 3], 0.35);
        }
        // Once in, it sinks out of sight.
        let sunk = ((part - 0.82) / 0.1).clamp(0.0, 1.0);
        if sunk < 1.0 {
            canvas.sphere(x, y + sunk * h * 0.012, big * (1.0 - sunk), [0.85, 0.62, 0.4], (-1.0, -1.0));
        }
        if landed {
            let rise = (part - 0.82) / 0.18;
            caption(canvas, &format!("+{value}"), (h * (0.07 + 0.02 * rise)) as u32, spot.0, spot.1 - h * (0.08 + 0.1 * rise), [1.0, 0.95, 0.4]);
            for k in 0..16 {
                let a = k as f32 / 16.0 * TAU;
                let out = h * (0.03 + 0.12 * rise);
                canvas.dot(spot.0 + a.cos() * out, spot.1 + a.sin() * out * 0.78, h * 0.007 * (1.0 - rise), rainbow(k as f32 / 16.0), 1.0);
            }
        }
    } else {
        caption(canvas, "GAME OVER", (h * 0.08) as u32, cx, h * 0.76, [1.0, 0.95, 0.5]);
    }
}
