//! Ten more games that play themselves. Each is worked out from the time alone:
//! a round is played again from its start up to the moment being shown.

// Drawing calls take a place, a size and a colour, and grids are walked by index.
#![allow(clippy::too_many_arguments, clippy::needless_range_loop)]

use crate::anim::{caption, size};
use crate::art::{mix, Backdrop};
use crate::draw::Rgb;
use crate::{hash, Canvas};
use std::collections::{HashSet, VecDeque};
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

const WHITE: Rgb = [0.96, 0.97, 1.0];
const DIM: Rgb = [0.55, 0.6, 0.75];
const GOLD: Rgb = [1.0, 0.82, 0.3];

/// Which round this is, and how far into it.
fn round(time: f32, long: f32) -> (i32, f32) {
    ((time / long).floor() as i32, time.rem_euclid(long))
}

/// A repeatable value from 0 to 1.
fn luck(a: i32, b: i32) -> f32 {
    hash(a.wrapping_mul(7919).wrapping_add(13), b)
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A stage 960 wide and 540 high, fitted to the middle of the canvas.
struct Pen<'a> {
    c: &'a mut Canvas,
    s: f32,
    ox: f32,
    oy: f32,
}

impl<'a> Pen<'a> {
    fn new(c: &'a mut Canvas) -> Self {
        let (w, h) = size(c);
        let s = (w / 960.0).min(h / 540.0);
        Pen { s, ox: (w - 960.0 * s) / 2.0, oy: (h - 540.0 * s) / 2.0, c }
    }

    fn at(&self, p: (f32, f32)) -> (f32, f32) {
        (self.ox + p.0 * self.s, self.oy + p.1 * self.s)
    }

    /// Fills wherever `far` (distance outside the shape, in pixels) is below zero,
    /// within the box given in pixels.
    fn fill(&mut self, lo: (f32, f32), hi: (f32, f32), colour: Rgb, alpha: f32, far: impl Fn(f32, f32) -> f32) {
        let x0 = (lo.0.floor() as i32 - 1).max(0);
        let x1 = (hi.0.ceil() as i32 + 1).min(self.c.width as i32 - 1);
        let y0 = (lo.1.floor() as i32 - 1).max(0);
        let y1 = (hi.1.ceil() as i32 + 1).min(self.c.height as i32 - 1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                let cover = (0.5 - far(x as f32 + 0.5, y as f32 + 0.5)).clamp(0.0, 1.0);
                if cover > 0.0 {
                    self.c.blend(x, y, colour, cover * alpha);
                }
            }
        }
    }

    /// A capsule: a line with round ends.
    fn seg(&mut self, a: (f32, f32), b: (f32, f32), r: f32, colour: Rgb, alpha: f32) {
        let (a, b, r) = (self.at(a), self.at(b), r * self.s);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = (dx * dx + dy * dy).max(1e-6);
        self.fill((a.0.min(b.0) - r, a.1.min(b.1) - r), (a.0.max(b.0) + r, a.1.max(b.1) + r), colour, alpha, |x, y| {
            let t = (((x - a.0) * dx + (y - a.1) * dy) / long).clamp(0.0, 1.0);
            (x - a.0 - dx * t).hypot(y - a.1 - dy * t) - r
        });
    }

    fn disc(&mut self, x: f32, y: f32, r: f32, colour: Rgb, alpha: f32) {
        self.seg((x, y), (x, y), r, colour, alpha);
    }

    fn ring(&mut self, x: f32, y: f32, r: f32, thick: f32, colour: Rgb, alpha: f32) {
        let ((x, y), r, t) = (self.at((x, y)), r * self.s, thick * self.s / 2.0);
        let out = r + t;
        self.fill((x - out, y - out), (x + out, y + out), colour, alpha, |px, py| ((px - x).hypot(py - y) - r).abs() - t);
    }

    /// A rectangle with rounded corners.
    fn card(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, colour: Rgb, alpha: f32) {
        let ((x, y), w, h) = (self.at((x, y)), w * self.s, h * self.s);
        let r = (r * self.s).min(w / 2.0).min(h / 2.0);
        self.fill((x, y), (x + w, y + h), colour, alpha, |px, py| {
            let qx = (px - x - w / 2.0).abs() - w / 2.0 + r;
            let qy = (py - y - h / 2.0).abs() - h / 2.0 + r;
            qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r
        });
    }

    /// A shape with straight sides, its edges smoothed.
    fn poly(&mut self, corners: &[(f32, f32)], colour: Rgb) {
        let p: Vec<_> = corners.iter().map(|&c| self.at(c)).collect();
        let lo = p.iter().fold((f32::MAX, f32::MAX), |m, c| (m.0.min(c.0), m.1.min(c.1)));
        let hi = p.iter().fold((f32::MIN, f32::MIN), |m, c| (m.0.max(c.0), m.1.max(c.1)));
        self.fill(lo, hi, colour, 1.0, |x, y| {
            let (mut near, mut inside) = (f32::MAX, false);
            for (i, &a) in p.iter().enumerate() {
                let b = p[(i + 1) % p.len()];
                let (dx, dy) = (b.0 - a.0, b.1 - a.1);
                let t = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
                near = near.min((x - a.0 - dx * t).hypot(y - a.1 - dy * t));
                if (a.1 <= y) != (b.1 <= y) && x < a.0 + (y - a.1) / dy * dx {
                    inside = !inside;
                }
            }
            if inside { -near } else { near }
        });
    }

    fn glow(&mut self, x: f32, y: f32, r: f32, colour: Rgb, strength: f32) {
        let (x, y) = self.at((x, y));
        self.c.glow(x, y, r * self.s, colour, strength);
    }

    /// A line of words centred on x, its top at y.
    fn word(&mut self, line: &str, big: f32, x: f32, y: f32, colour: Rgb) {
        let (x, y) = self.at((x, y));
        caption(self.c, line, (big * self.s).max(6.0) as u32, x, y, colour);
    }

    /// A small title over a large number.
    fn score(&mut self, title: &str, value: &str, x: f32, y: f32, colour: Rgb) {
        self.word(title, 18.0, x, y, DIM);
        self.word(value, 44.0, x, y + 24.0, colour);
    }

    /// Sparks flying out, `age` seconds after something burst.
    fn burst(&mut self, x: f32, y: f32, age: f32, reach: f32, colour: Rgb, seed: i32) {
        if !(0.0..0.6).contains(&age) {
            return;
        }
        let fade = 1.0 - age / 0.6;
        for k in 0..9 {
            let turn = (k as f32 + luck(seed, k)) / 9.0 * TAU;
            let go = reach * (1.0 - fade * fade) * (0.6 + 0.4 * luck(seed, k + 20));
            self.disc(x + turn.cos() * go, y + turn.sin() * go, 1.0 + 3.0 * fade, mix(colour, WHITE, fade * 0.6), fade);
        }
    }

    /// A shaded ball with a shine.
    fn ball(&mut self, x: f32, y: f32, r: f32, colour: Rgb) {
        self.disc(x, y, r, colour.map(|v| v * 0.55), 1.0);
        self.disc(x - r * 0.08, y - r * 0.1, r * 0.84, colour, 1.0);
        self.disc(x - r * 0.3, y - r * 0.35, r * 0.28, mix(colour, WHITE, 0.75), 0.9);
    }
}

/// A backdrop fading down the screen, with a soft light in the middle.
fn ground(canvas: &mut Canvas, back: &mut Backdrop, key: i64, top: Rgb, bottom: Rgb, extra: impl FnOnce(&mut Pen)) {
    back.lay(canvas, key, |canvas| {
        canvas.paint(|x, y| {
            let lamp = (1.0 - (x - 0.5).hypot(y - 0.45) * 1.5).max(0.0) * 0.07;
            mix(top, bottom, y).map(|v| v + lamp)
        });
        extra(&mut Pen::new(canvas));
    });
}

/// Dims the picture at the start and end of a round, so that it loops softly.
fn fade(canvas: &mut Canvas, age: f32, long: f32) {
    let keep = (age / 0.4).min((long - age) / 0.4).clamp(0.0, 1.0);
    if keep < 1.0 {
        canvas.darken(keep);
    }
}

// ---------------------------------------------------------------- gem-swap

const GW: usize = 8;
const GH: usize = 8;
type Gems = [u8; GW * GH];

fn matched(g: &Gems) -> [bool; GW * GH] {
    let mut hit = [false; GW * GH];
    for y in 0..GH {
        for x in 0..GW {
            let i = y * GW + x;
            if x + 2 < GW && g[i] == g[i + 1] && g[i] == g[i + 2] {
                (hit[i], hit[i + 1], hit[i + 2]) = (true, true, true);
            }
            if y + 2 < GH && g[i] == g[i + GW] && g[i] == g[i + 2 * GW] {
                (hit[i], hit[i + GW], hit[i + 2 * GW]) = (true, true, true);
            }
        }
    }
    hit
}

/// The swap that lines up the most gems, ties broken by chance.
fn best_swap(g: &Gems, seed: i32) -> Option<(usize, usize)> {
    let mut best = None;
    let mut most = 0.0;
    for i in 0..GW * GH {
        for (j, ok) in [(i + 1, i % GW + 1 < GW), (i + GW, i + GW < GW * GH)] {
            if !ok {
                continue;
            }
            let mut after = *g;
            after.swap(i, j);
            let n = matched(&after).iter().filter(|&&h| h).count();
            let worth = n as f32 + luck(seed, (i * 2 + usize::from(j == i + GW)) as i32) * 0.9;
            if n > 0 && worth > most {
                (most, best) = (worth, Some((i, j)));
            }
        }
    }
    best
}

fn gem(pen: &mut Pen, kind: u8, x: f32, y: f32, r: f32) {
    const COLOURS: [Rgb; 6] = [[0.98, 0.25, 0.35], [1.0, 0.6, 0.12], [1.0, 0.88, 0.2], [0.2, 0.85, 0.4], [0.2, 0.6, 1.0], [0.72, 0.35, 0.98]];
    if r < 0.5 {
        return;
    }
    let colour = COLOURS[kind as usize % 6];
    let shape = |k: f32| -> Vec<(f32, f32)> {
        let (sides, turn, grow) = [(24, 0.0, 0.95), (4, 0.0, 1.15), (4, 0.25, 1.15), (3, -0.25, 1.2), (6, 0.0, 1.05), (10, -0.25, 1.2)][kind as usize % 6];
        (0..sides)
            .map(|i| {
                let a = (i as f32 / sides as f32 + if sides == 4 { turn / 2.0 } else { turn }) * TAU;
                let star = if sides == 10 && i % 2 == 1 { 0.55 } else { 1.0 };
                let low = if sides == 3 { r * 0.18 } else { 0.0 };
                (x + a.cos() * r * grow * star * k, y + low + a.sin() * r * grow * star * k)
            })
            .collect()
    };
    if kind.is_multiple_of(6) {
        pen.disc(x, y, r * 0.95, colour.map(|v| v * 0.6), 1.0);
        pen.disc(x, y, r * 0.68, colour, 1.0);
        pen.disc(x, y, r * 0.36, mix(colour, WHITE, 0.35), 1.0);
    } else {
        pen.poly(&shape(1.0), colour.map(|v| v * 0.6));
        pen.poly(&shape(0.72), colour);
        pen.disc(x, y, r * 0.3, mix(colour, WHITE, 0.35), 1.0);
    }
    pen.disc(x - r * 0.25, y - r * 0.25, r * 0.13, WHITE, 0.9);
}

pub(crate) fn gem_swap(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    const CELL: f32 = 60.0;
    let (left, top) = (480.0 - CELL * GW as f32 / 2.0, 30.0);
    ground(canvas, back, 1, [0.12, 0.05, 0.2], [0.02, 0.02, 0.07], |pen| {
        pen.card(left - 12.0, top - 12.0, CELL * 8.0 + 24.0, CELL * 8.0 + 24.0, 18.0, [0.4, 0.3, 0.65], 0.7);
        pen.card(left - 8.0, top - 8.0, CELL * 8.0 + 16.0, CELL * 8.0 + 16.0, 14.0, [0.05, 0.03, 0.11], 1.0);
        for i in 0..64 {
            if (i % 8 + i / 8) % 2 == 0 {
                pen.card(left + (i % 8) as f32 * CELL, top + (i / 8) as f32 * CELL, CELL, CELL, 8.0, [0.3, 0.25, 0.5], 0.2);
            }
        }
    });
    const LONG: f32 = 40.0;
    let (game, age) = round(time, LONG);
    let mut pen = Pen::new(canvas);
    let mut dice = 0;
    let mut fresh = |seed: i32| {
        dice += 1;
        (luck(seed, dice) * 6.0) as u8 % 6
    };
    let mut g: Gems = [0; GW * GH];
    for i in 0..GW * GH {
        loop {
            g[i] = fresh(game);
            let left_two = i % GW >= 2 && g[i - 1] == g[i] && g[i - 2] == g[i];
            let up_two = i >= 2 * GW && g[i - GW] == g[i] && g[i - 2 * GW] == g[i];
            if !left_two && !up_two {
                break;
            }
        }
    }
    let centre = |i: usize| (left + ((i % GW) as f32 + 0.5) * CELL, top + ((i / GW) as f32 + 0.5) * CELL);
    let (mut now, mut score, mut moves, mut chain) = (0.0f32, 0u32, 0u32, 0u32);
    for n in 0..60 {
        let Some((a, b)) = best_swap(&g, game.wrapping_mul(131) + n) else { break };
        const THINK: f32 = 0.55;
        const SWAP: f32 = 0.28;
        if age < now + THINK + SWAP {
            let t = ease((age - now - THINK) / SWAP);
            let (pa, pb) = (centre(a), centre(b));
            for i in 0..GW * GH {
                let p = centre(i);
                let p = if i == a {
                    (pa.0 + (pb.0 - pa.0) * t, pa.1 + (pb.1 - pa.1) * t)
                } else if i == b {
                    (pb.0 + (pa.0 - pb.0) * t, pb.1 + (pa.1 - pb.1) * t)
                } else {
                    p
                };
                gem(&mut pen, g[i], p.0, p.1, 23.0);
            }
            if t == 0.0 {
                let beat = (age * 9.0).sin() * 2.0;
                for p in [pa, pb] {
                    pen.ring(p.0, p.1, 28.0 + beat, 2.5, WHITE, 0.85);
                }
            }
            break;
        }
        now += THINK + SWAP;
        g.swap(a, b);
        moves += 1;
        chain = 0;
        let mut shown = false;
        loop {
            let hit = matched(&g);
            let count = hit.iter().filter(|&&h| h).count();
            if count == 0 {
                break;
            }
            chain += 1;
            const POP: f32 = 0.32;
            if age < now + POP {
                let t = (age - now) / POP;
                for i in 0..GW * GH {
                    let p = centre(i);
                    if hit[i] {
                        pen.glow(p.0, p.1, 45.0, WHITE, 0.7 * (1.0 - t));
                        gem(&mut pen, g[i], p.0, p.1, 23.0 * (1.0 + t * 0.5) * (1.0 - t * t));
                        pen.burst(p.0, p.1, t * 0.45, 42.0, WHITE, i as i32);
                    } else {
                        gem(&mut pen, g[i], p.0, p.1, 23.0);
                    }
                }
                shown = true;
                break;
            }
            now += POP;
            score += count as u32 * 10 * chain;
            // Gems drop into the gaps and new ones fall in from above.
            let mut drop = [0usize; GW * GH];
            for x in 0..GW {
                let mut to = GH;
                for y in (0..GH).rev() {
                    if !hit[y * GW + x] {
                        to -= 1;
                        g[to * GW + x] = g[y * GW + x];
                        drop[to * GW + x] = to - y;
                    }
                }
                for y in 0..to {
                    g[y * GW + x] = fresh(game);
                    drop[y * GW + x] = to;
                }
            }
            const FALL: f32 = 0.4;
            if age < now + FALL {
                let t = (age - now) / FALL;
                for i in 0..GW * GH {
                    let p = centre(i);
                    let y = p.1 - drop[i] as f32 * CELL * (1.0 - (t * 1.15).min(1.0).powi(2));
                    if y > top {
                        gem(&mut pen, g[i], p.0, y, 23.0);
                    }
                }
                shown = true;
                break;
            }
            now += FALL;
        }
        if shown {
            break;
        }
    }
    pen.score("SCORE", &score.to_string(), 115.0, 150.0, GOLD);
    pen.score("MOVES", &moves.to_string(), 845.0, 150.0, WHITE);
    if chain > 1 {
        pen.score("CHAIN", &format!("x{chain}"), 115.0, 300.0, [1.0, 0.5, 0.8]);
    }
    fade(canvas, age, LONG);
}

// ----------------------------------------------------------- bubble-cannon

const BC: i32 = 13;
const BR: i32 = 14;
const RAD: f32 = 19.0;
const ROW: f32 = RAD * 1.732;
const BL: f32 = 480.0 - BC as f32 * RAD;
const BT: f32 = 26.0;
type Bubbles = [[u8; BC as usize]; BR as usize];

fn seat(row: i32, col: i32) -> (f32, f32) {
    let shift = if row % 2 == 1 { RAD } else { 0.0 };
    (BL + RAD + col as f32 * RAD * 2.0 + shift, BT + RAD + row as f32 * ROW)
}

fn wide(row: i32) -> i32 {
    BC - row % 2
}

fn beside(row: i32, col: i32) -> impl Iterator<Item = (i32, i32)> {
    let s = row % 2;
    [(row, col - 1), (row, col + 1), (row - 1, col - 1 + s), (row - 1, col + s), (row + 1, col - 1 + s), (row + 1, col + s)]
        .into_iter()
        .filter(|&(r, c)| (0..BR).contains(&r) && c >= 0 && c < wide(r))
}

/// Where a shot at this lean from upright comes to rest, and its path.
fn flight(b: &Bubbles, from: (f32, f32), lean: f32) -> (Vec<(f32, f32)>, (i32, i32)) {
    let (mut x, mut y) = from;
    let (mut vx, vy) = (lean.sin() * 6.0, -lean.cos() * 6.0);
    let mut path = vec![from];
    for _ in 0..400 {
        x += vx;
        y += vy;
        let (lo, hi) = (BL + RAD, BL + BC as f32 * RAD * 2.0 - RAD);
        if x < lo || x > hi {
            x = if x < lo { 2.0 * lo - x } else { 2.0 * hi - x };
            vx = -vx;
            path.push((x, y));
        }
        let near = ((y - BT - RAD) / ROW).round() as i32;
        let struck = (near - 1..=near + 1).filter(|r| (0..BR).contains(r)).any(|r| {
            (0..wide(r)).any(|c| {
                let p = seat(r, c);
                b[r as usize][c as usize] > 0 && (p.0 - x).hypot(p.1 - y) < RAD * 1.72
            })
        });
        if struck || y <= BT + RAD {
            break;
        }
    }
    path.push((x, y));
    let near = ((y - BT - RAD) / ROW).round().max(0.0) as i32;
    let mut rest = (0, 0);
    let mut close = f32::MAX;
    for r in (near - 1).max(0)..=(near + 1).min(BR - 1) {
        for c in 0..wide(r) {
            let p = seat(r, c);
            let far = (p.0 - x).hypot(p.1 - y);
            if b[r as usize][c as usize] == 0 && far < close {
                (close, rest) = (far, (r, c));
            }
        }
    }
    (path, rest)
}

fn cluster(b: &Bubbles, start: (i32, i32)) -> Vec<(i32, i32)> {
    let kind = b[start.0 as usize][start.1 as usize];
    let mut found = vec![start];
    let mut i = 0;
    while i < found.len() {
        let (r, c) = found[i];
        for n in beside(r, c) {
            if b[n.0 as usize][n.1 as usize] == kind && !found.contains(&n) {
                found.push(n);
            }
        }
        i += 1;
    }
    found
}

fn hanging(b: &Bubbles) -> Vec<(i32, i32)> {
    let mut held = [[false; BC as usize]; BR as usize];
    let mut stack: Vec<(i32, i32)> = (0..BC).filter(|&c| b[0][c as usize] > 0).map(|c| (0, c)).collect();
    stack.iter().for_each(|&(r, c)| held[r as usize][c as usize] = true);
    while let Some((r, c)) = stack.pop() {
        for (y, x) in beside(r, c) {
            if b[y as usize][x as usize] > 0 && !held[y as usize][x as usize] {
                held[y as usize][x as usize] = true;
                stack.push((y, x));
            }
        }
    }
    (0..BR)
        .flat_map(|r| (0..wide(r)).map(move |c| (r, c)))
        .filter(|&(r, c)| b[r as usize][c as usize] > 0 && !held[r as usize][c as usize])
        .collect()
}

pub(crate) fn bubble_cannon(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    const COLOURS: [Rgb; 4] = [[0.98, 0.3, 0.45], [0.2, 0.7, 1.0], [1.0, 0.8, 0.2], [0.35, 0.9, 0.45]];
    let span = BC as f32 * RAD * 2.0;
    ground(canvas, back, 2, [0.04, 0.13, 0.2], [0.01, 0.02, 0.06], |pen| {
        pen.card(BL - 10.0, BT - 10.0, span + 20.0, 510.0, 16.0, [0.25, 0.55, 0.75], 0.6);
        pen.card(BL - 6.0, BT - 6.0, span + 12.0, 502.0, 12.0, [0.02, 0.05, 0.1], 1.0);
        for i in 0..24 {
            pen.disc(BL + 8.0 + i as f32 * (span - 16.0) / 23.0, 448.0, 1.5, [0.9, 0.3, 0.35], 0.6);
        }
    });
    const LONG: f32 = 36.0;
    const SHOT: f32 = 1.2;
    let (game, age) = round(time, LONG);
    let mut pen = Pen::new(canvas);
    let mut b: Bubbles = [[0; BC as usize]; BR as usize];
    for r in 0..7 {
        for c in 0..wide(r) {
            // Pairs of the same colour side by side make it a game worth aiming at.
            b[r as usize][c as usize] = 1 + (luck(game.wrapping_mul(17) + r / 2, (c + r / 2) / 2) * 4.0) as u8 % 4;
        }
    }
    let gun = (480.0, 492.0);
    let shots = (age / SHOT) as i32;
    let mut score = 0;
    let colour_of = |b: &Bubbles, n: i32| {
        // Only colours still on the board are loaded.
        let want = (luck(game.wrapping_add(99), n) * 4.0) as u8 % 4;
        (0..4).map(|k| (want + k) % 4 + 1).find(|k| b.iter().flatten().any(|v| v == k)).unwrap_or(1)
    };
    let draw = |pen: &mut Pen, b: &Bubbles, lift: f32| {
        for r in 0..BR {
            for c in 0..wide(r) {
                let k = b[r as usize][c as usize];
                if k > 0 {
                    let p = seat(r, c);
                    if p.1 - lift > BT {
                        pen.ball(p.0, p.1 - lift, RAD - 1.0, COLOURS[k as usize - 1]);
                    }
                }
            }
        }
    };
    let mut aim = 0.0;
    let mut arrived = -10;
    for n in 0..=shots {
        let kind = colour_of(&b, n);
        // Every angle is tried and the richest one taken.
        let mut best = (f32::MIN, 0.0);
        for k in 0..41 {
            let lean = (k - 20) as f32 * 0.062;
            let (_, rest) = flight(&b, gun, lean);
            let mut after = b;
            after[rest.0 as usize][rest.1 as usize] = kind;
            let size = cluster(&after, rest).len() as f32;
            let value = if size >= 3.0 { 20.0 + size } else { size * 3.0 } - rest.0 as f32 + luck(n, k) * 0.5;
            if value > best.0 {
                best = (value, lean);
            }
        }
        let (path, rest) = flight(&b, gun, best.1);
        let mut after = b;
        after[rest.0 as usize][rest.1 as usize] = kind;
        let group = cluster(&after, rest);
        let mut popped = Vec::new();
        let mut fallen = Vec::new();
        if group.len() >= 3 {
            for &(r, c) in &group {
                popped.push((seat(r, c), kind));
                after[r as usize][c as usize] = 0;
            }
            for (r, c) in hanging(&after) {
                fallen.push((seat(r, c), after[r as usize][c as usize]));
                after[r as usize][c as usize] = 0;
            }
        }
        let gain = popped.len() as u32 * 10 + fallen.len() as u32 * 25;
        if n < shots {
            b = after;
            score += gain;
            aim = best.1;
            // When the wall has worn thin, two more rows come down from the top.
            if (8..BR).all(|r| b[r as usize].iter().all(|&v| v == 0)) && (n % 5 == 4 || b[3].iter().all(|&v| v == 0)) {
                b.copy_within(0..BR as usize - 2, 2);
                for r in 0..2 {
                    for c in 0..wide(r) {
                        b[r as usize][c as usize] = 1 + (luck(game.wrapping_mul(17) + n * 3 + r, (c + r) / 2) * 4.0) as u8 % 4;
                    }
                }
                arrived = n + 1;
            }
            continue;
        }
        let part = age - n as f32 * SHOT;
        let lean = aim + (best.1 - aim) * ease(part / 0.4);
        let long: f32 = path.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).sum();
        let gone = ((part - 0.45) * 1100.0).min(long);
        let land = 0.45 + long / 1100.0;
        let lift = if arrived == n { (1.0 - ease(part / 0.4)) * ROW * 2.0 } else { 0.0 };
        if part < land {
            draw(&mut pen, &b, lift);
        } else {
            draw(&mut pen, &after, 0.0);
            let since = part - land;
            score += gain;
            for (i, &(p, k)) in popped.iter().enumerate() {
                pen.burst(p.0, p.1, since, 34.0, COLOURS[k as usize - 1], i as i32);
                if since < 0.14 {
                    pen.ball(p.0, p.1, (RAD - 1.0) * (1.0 - since / 0.14), COLOURS[k as usize - 1]);
                }
            }
            for &(p, k) in &fallen {
                let y = p.1 + since * since * 900.0;
                if y < 500.0 {
                    pen.ball(p.0, y, RAD - 1.0, COLOURS[k as usize - 1]);
                }
            }
        }
        // A dotted guide while aiming.
        if part < 0.45 {
            for k in 2..14 {
                let go = k as f32 * 16.0 + part * 40.0 % 16.0;
                pen.disc(gun.0 + lean.sin() * go, gun.1 - lean.cos() * go, 2.2, WHITE, 0.7 - k as f32 * 0.045);
            }
        }
        pen.disc(gun.0, gun.1, 29.0, [0.15, 0.3, 0.45], 1.0);
        pen.seg(gun, (gun.0 + lean.sin() * 40.0, gun.1 - lean.cos() * 40.0), 12.0, [0.4, 0.65, 0.8], 1.0);
        if part < 0.45 {
            pen.ball(gun.0, gun.1, RAD - 1.0, COLOURS[kind as usize - 1]);
        } else if part < land {
            let mut rest = gone;
            for p in path.windows(2) {
                let l = (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1);
                if rest <= l {
                    let t = rest / l.max(0.001);
                    let at = (p[0].0 + (p[1].0 - p[0].0) * t, p[0].1 + (p[1].1 - p[0].1) * t);
                    pen.glow(at.0, at.1, 34.0, COLOURS[kind as usize - 1], 0.6);
                    pen.ball(at.0, at.1, RAD - 1.0, COLOURS[kind as usize - 1]);
                    break;
                }
                rest -= l;
            }
        }
        let next = colour_of(&after, n + 1);
        pen.word("NEXT", 16.0, 640.0, 470.0, DIM);
        pen.ball(640.0, 502.0, 13.0, COLOURS[next as usize - 1]);
    }
    pen.score("SCORE", &score.to_string(), 115.0, 150.0, GOLD);
    pen.score("SHOTS", &shots.to_string(), 845.0, 150.0, WHITE);
    fade(canvas, age, LONG);
}

// ----------------------------------------------------------------- pinball

const BUMPERS: [(f32, f32); 3] = [(428.0, 150.0), (532.0, 150.0), (480.0, 232.0)];
const WALLS: [((f32, f32), (f32, f32)); 11] = [
    ((330.0, 510.0), (330.0, 130.0)),
    ((330.0, 130.0), (362.0, 66.0)),
    ((362.0, 66.0), (424.0, 28.0)),
    ((424.0, 28.0), (536.0, 28.0)),
    ((536.0, 28.0), (598.0, 66.0)),
    ((598.0, 66.0), (630.0, 130.0)),
    ((630.0, 130.0), (630.0, 510.0)),
    ((330.0, 392.0), (408.0, 462.0)),
    ((630.0, 392.0), (552.0, 462.0)),
    ((366.0, 318.0), (382.0, 372.0)),
    ((594.0, 318.0), (578.0, 372.0)),
];

/// Pushes the ball off a line, telling whether it struck hard.
fn deflect(p: &mut (f32, f32), v: &mut (f32, f32), (a, b): ((f32, f32), (f32, f32)), thick: f32, spring: f32) -> bool {
    let r = 10.0;
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let k = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
    let (nx, ny) = (p.0 - a.0 - dx * k, p.1 - a.1 - dy * k);
    let far = nx.hypot(ny);
    if far >= r + thick || far < 1e-4 {
        return false;
    }
    let (nx, ny) = (nx / far, ny / far);
    *p = (p.0 + nx * (r + thick - far), p.1 + ny * (r + thick - far));
    let into = v.0 * nx + v.1 * ny;
    if into < 0.0 {
        *v = (v.0 - (1.0 + spring) * into * nx, v.1 - (1.0 + spring) * into * ny);
    }
    into < -40.0
}

pub(crate) fn pinball(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    ground(canvas, back, 3, [0.09, 0.03, 0.14], [0.01, 0.01, 0.04], |pen| {
        pen.poly(&[(330.0, 540.0), (330.0, 130.0), (362.0, 66.0), (424.0, 28.0), (536.0, 28.0), (598.0, 66.0), (630.0, 130.0), (630.0, 540.0)], [0.07, 0.05, 0.17]);
        for k in 1..6 {
            pen.ring(480.0, 195.0, 30.0 + k as f32 * 22.0, 1.0, [0.4, 0.3, 0.8], 0.14);
        }
        for (a, b) in WALLS {
            pen.seg(a, b, 7.0, [0.25, 0.3, 0.7], 0.45);
            pen.seg(a, b, 3.0, [0.55, 0.75, 1.0], 1.0);
        }
    });
    const LONG: f32 = 30.0;
    const DT: f32 = 1.0 / 240.0;
    let (game, age) = round(time, LONG);
    let (mut p, mut v) = ((612.0f32, 384.0f32), (-30.0f32, -880.0 - 80.0 * luck(game, 1)));
    let mut hit = [-10.0f32; 5];
    let mut lit = [-10.0f32; 5];
    let mut flip = [-10.0f32; 2];
    let (mut score, mut kicks) = (0u32, 0);
    let mut trail = [p; 8];
    let lift = |since: f32| if since < 0.07 { since / 0.07 } else { (1.0 - (since - 0.17) / 0.12).clamp(0.0, 1.0) };
    let flipper = |side: usize, up: f32| {
        let dir = if side == 0 { 1.0 } else { -1.0 };
        let pivot = (480.0 - dir * 72.0, 462.0);
        let a = 0.48 - up * 0.95;
        (pivot, (pivot.0 + dir * a.cos() * 58.0, pivot.1 + a.sin() * 58.0))
    };
    for step in 0..(age / DT) as usize {
        let t = step as f32 * DT;
        v.1 += 520.0 * DT;
        p.0 += v.0 * DT;
        p.1 += v.1 * DT;
        for (i, &(a, b)) in WALLS.iter().enumerate() {
            let sling = i >= 9;
            if deflect(&mut p, &mut v, (a, b), 3.0, if sling { 1.0 } else { 0.62 }) && sling {
                let k = i - 9 + 3;
                if t - hit[k] > 0.2 {
                    (hit[k], lit[k]) = (t, t);
                    score += 50;
                    v.1 -= 160.0;
                }
            }
        }
        for (i, &c) in BUMPERS.iter().enumerate() {
            if deflect(&mut p, &mut v, (c, c), 24.0, 0.9) {
                let (dx, dy) = (p.0 - c.0, p.1 - c.1);
                let far = dx.hypot(dy).max(1.0);
                v = (v.0 + dx / far * 190.0, v.1 + dy / far * 190.0);
                (hit[i], lit[i]) = (t, t);
                score += 100;
            }
        }
        for side in 0..2 {
            let (a, b) = flipper(side, lift(t - flip[side]));
            deflect(&mut p, &mut v, (a, b), 7.0, 0.3);
            let near = if side == 0 { (404.0..484.0).contains(&p.0) } else { (476.0..556.0).contains(&p.0) };
            // The player waits until the ball is well down the flipper.
            if near && p.1 > 455.0 && p.1 < 495.0 && v.1 > 0.0 && t < LONG - 3.0 && t - flip[side] > 0.3 {
                flip[side] = t;
                kicks += 1;
                let aim = luck(game.wrapping_add(5), kicks) - 0.5;
                v = (aim * 420.0 + if side == 0 { 70.0 } else { -70.0 }, -760.0 - luck(kicks, 4) * 160.0);
                p.1 -= 8.0;
            }
        }
        let fast = v.0.hypot(v.1);
        if fast > 950.0 {
            v = (v.0 / fast * 950.0, v.1 / fast * 950.0);
        }
        if step % 3 == 0 {
            trail.rotate_right(1);
            trail[0] = p;
        }
    }
    let mut pen = Pen::new(canvas);
    for (i, &(x, y)) in BUMPERS.iter().enumerate() {
        let flash = (1.0 - (age - lit[i]) / 0.3).clamp(0.0, 1.0);
        let colour = [[1.0, 0.3, 0.6], [0.2, 0.85, 1.0], [1.0, 0.75, 0.2]][i];
        pen.glow(x, y, 55.0 + flash * 20.0, colour, 0.25 + flash * 0.6);
        pen.disc(x, y, 25.0 + flash * 3.0, colour, 1.0);
        pen.disc(x, y, 18.0, mix([0.12, 0.07, 0.2], WHITE, flash * 0.8), 1.0);
        pen.disc(x, y, 8.0, mix(colour, WHITE, flash), 1.0);
        pen.burst(x, y, age - hit[i], 52.0, colour, i as i32);
    }
    for k in 3..5 {
        let flash = (1.0 - (age - lit[k]) / 0.25).clamp(0.0, 1.0);
        let (a, b) = WALLS[k + 6];
        pen.seg(a, b, 3.5 + flash * 3.0, mix([1.0, 0.45, 0.3], WHITE, flash), 1.0);
    }
    for i in 0..5 {
        let on = (age * 4.0) as usize % 5 == i;
        let x = 416.0 + i as f32 * 32.0;
        pen.disc(x, 62.0, 5.0, if on { GOLD } else { [0.3, 0.25, 0.4] }, 1.0);
        if on {
            pen.glow(x, 62.0, 18.0, GOLD, 0.6);
        }
    }
    for side in 0..2 {
        let (a, b) = flipper(side, lift(age - flip[side]));
        pen.seg(a, b, 8.0, [1.0, 0.35, 0.4], 1.0);
        pen.seg(a, b, 3.0, [1.0, 0.75, 0.7], 1.0);
        pen.disc(a.0, a.1, 4.0, WHITE, 1.0);
    }
    if p.1 < 545.0 {
        for (i, &(x, y)) in trail.iter().enumerate().skip(1) {
            pen.disc(x, y, 10.0 - i as f32, [0.6, 0.8, 1.0], 0.3 - i as f32 * 0.033);
        }
        pen.glow(p.0, p.1, 28.0, [0.7, 0.85, 1.0], 0.5);
        pen.ball(p.0, p.1, 10.0, [0.78, 0.82, 0.92]);
    } else {
        pen.word("BALL LOST", 30.0, 480.0, 320.0, [1.0, 0.5, 0.5]);
    }
    pen.score("SCORE", &score.to_string(), 165.0, 190.0, GOLD);
    pen.score("BALL", &format!("{}", game.rem_euclid(3) + 1), 795.0, 190.0, WHITE);
    fade(canvas, age, LONG);
}

// ------------------------------------------------------------- tower-guard

const ROAD: [(f32, f32); 8] = [(-30.0, 130.0), (200.0, 130.0), (200.0, 410.0), (420.0, 410.0), (420.0, 170.0), (680.0, 170.0), (680.0, 390.0), (990.0, 390.0)];
const TOWERS: [(f32, f32, u8); 7] = [
    (130.0, 220.0, 0),
    (290.0, 320.0, 1),
    (340.0, 200.0, 0),
    (500.0, 280.0, 2),
    (600.0, 260.0, 0),
    (610.0, 90.0, 1),
    (770.0, 300.0, 2),
];

fn road_length() -> f32 {
    ROAD.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).sum()
}

fn along_road(mut far: f32) -> (f32, f32) {
    for p in ROAD.windows(2) {
        let l = (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1);
        if far <= l {
            let t = (far / l).max(0.0);
            return (p[0].0 + (p[1].0 - p[0].0) * t, p[0].1 + (p[1].1 - p[0].1) * t);
        }
        far -= l;
    }
    ROAD[7]
}

pub(crate) fn tower_guard(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    ground(canvas, back, 4, [0.09, 0.22, 0.16], [0.04, 0.12, 0.11], |pen| {
        for i in 0..260 {
            pen.disc(luck(i, 1) * 960.0, luck(i, 2) * 540.0, 2.0 + luck(i, 3) * 5.0, [0.2, 0.42, 0.25], 0.22);
        }
        for p in ROAD.windows(2) {
            pen.seg(p[0], p[1], 27.0, [0.3, 0.22, 0.16], 1.0);
        }
        for p in ROAD.windows(2) {
            pen.seg(p[0], p[1], 22.0, [0.56, 0.45, 0.3], 1.0);
        }
        for (x, y, _) in TOWERS {
            pen.disc(x, y + 4.0, 27.0, [0.02, 0.06, 0.05], 0.5);
            pen.disc(x, y, 25.0, [0.4, 0.45, 0.5], 1.0);
            pen.disc(x, y, 20.0, [0.24, 0.28, 0.34], 1.0);
        }
    });
    const LONG: f32 = 48.0;
    const DT: f32 = 1.0 / 30.0;
    const FOES: usize = 40;
    let (game, age) = round(time, LONG);
    // Four waves of ten, each tougher than the last.
    let born = |i: usize| (i / 10) as f32 * 10.0 + (i % 10) as f32 * 0.6 + 0.5;
    let full = |i: usize| (50.0 + (i / 10) as f32 * 40.0) * if i % 10 == 9 { 3.5 } else { 1.0 };
    let speed = |i: usize| if i % 10 == 9 { 62.0 } else { 88.0 + luck(game, i as i32) * 14.0 };
    let mut health: [f32; FOES] = std::array::from_fn(full);
    let mut walked = [0.0f32; FOES];
    let mut slowed = [0.0f32; FOES];
    let mut died = [None::<(f32, (f32, f32))>; FOES];
    let mut through = [false; FOES];
    let mut ready = [0.0f32; 7];
    let mut turn = [0.0f32; 7];
    let mut shots: [Option<(f32, (f32, f32))>; 7] = [None; 7];
    let (mut lives, mut gold) = (20i32, 100u32);
    let end = road_length();
    for step in 0..(age / DT) as usize {
        let t = step as f32 * DT;
        for i in 0..FOES {
            if t >= born(i) && health[i] > 0.0 && !through[i] {
                walked[i] += speed(i) * if t < slowed[i] { 0.55 } else { 1.0 } * DT;
                if walked[i] >= end {
                    through[i] = true;
                    lives -= 1;
                }
            }
        }
        for (k, &(x, y, kind)) in TOWERS.iter().enumerate() {
            if t < ready[k] {
                continue;
            }
            let (range, power, wait) = [(130.0, 14.0, 0.4), (150.0, 40.0, 1.3), (120.0, 7.0, 0.55)][kind as usize];
            // The foe furthest along that is in reach.
            let mut mark = None;
            let mut most = 0.0;
            for i in 0..FOES {
                if t >= born(i) && health[i] > 0.0 && !through[i] && walked[i] > most {
                    let p = along_road(walked[i]);
                    if (p.0 - x).hypot(p.1 - y) < range && p.0 > 0.0 {
                        (mark, most) = (Some((i, p)), walked[i]);
                    }
                }
            }
            if let Some((i, p)) = mark {
                ready[k] = t + wait;
                turn[k] = (p.1 - y).atan2(p.0 - x);
                shots[k] = Some((t, p));
                health[i] -= power;
                if kind == 2 {
                    slowed[i] = t + 1.2;
                }
                if health[i] <= 0.0 {
                    died[i] = Some((t, p));
                    gold += if i % 10 == 9 { 25 } else { 5 };
                }
            }
        }
    }
    let mut pen = Pen::new(canvas);
    for i in (0..FOES).rev() {
        if let Some((at, p)) = died[i] {
            pen.burst(p.0, p.1, age - at, 36.0, [1.0, 0.55, 0.25], i as i32);
            if age - at < 0.7 {
                let up = (age - at) * 40.0;
                pen.word(if i % 10 == 9 { "+25" } else { "+5" }, 17.0, p.0, p.1 - 24.0 - up, GOLD);
            }
        }
        if age < born(i) || health[i] <= 0.0 || through[i] {
            continue;
        }
        let p = along_road(walked[i]);
        let big = if i % 10 == 9 { 1.5 } else { 1.0 };
        let hop = (walked[i] * 0.16).sin().abs() * 3.0;
        let colour = [[0.9, 0.3, 0.35], [0.95, 0.55, 0.2], [0.75, 0.35, 0.9], [0.35, 0.55, 0.95]][i / 10];
        pen.disc(p.0, p.1 + 9.0 * big, 9.0 * big, [0.05, 0.04, 0.03], 0.35);
        pen.ball(p.0, p.1 - hop, 13.0 * big, if age < slowed[i] { mix(colour, [0.6, 0.95, 1.0], 0.55) } else { colour });
        let ahead = along_road(walked[i] + 6.0);
        let (dx, dy) = (ahead.0 - p.0, ahead.1 - p.1);
        let l = dx.hypot(dy).max(0.01);
        for side in [-1.0, 1.0] {
            let eye = (p.0 + (dx / l * 5.0 - dy / l * side * 4.0) * big, p.1 - hop + (dy / l * 5.0 + dx / l * side * 4.0) * big - 2.0);
            pen.disc(eye.0, eye.1, 2.8 * big, WHITE, 1.0);
            pen.disc(eye.0 + dx / l, eye.1 + dy / l, 1.4 * big, [0.05, 0.02, 0.05], 1.0);
        }
        let share = health[i] / full(i);
        pen.card(p.0 - 13.0, p.1 - 20.0 * big - hop, 26.0, 4.0, 2.0, [0.1, 0.05, 0.05], 0.85);
        pen.card(p.0 - 13.0, p.1 - 20.0 * big - hop, 26.0 * share, 4.0, 2.0, mix([1.0, 0.3, 0.2], [0.35, 1.0, 0.4], share), 1.0);
    }
    for (k, &(x, y, kind)) in TOWERS.iter().enumerate() {
        let colour = [[0.45, 0.85, 1.0], [1.0, 0.6, 0.25], [0.6, 0.95, 1.0]][kind as usize];
        let since = shots[k].map_or(9.0, |s| age - s.0);
        let kick = (1.0 - since / 0.15).clamp(0.0, 1.0) * 4.0;
        let (c, s) = (turn[k].cos(), turn[k].sin());
        if kind < 2 {
            let (long, thick) = if kind == 0 { (25.0, 4.0) } else { (22.0, 7.0) };
            pen.seg((x, y), (x + c * (long - kick), y + s * (long - kick)), thick, [0.12, 0.14, 0.2], 1.0);
            pen.ball(x, y, 12.0, colour);
        } else {
            pen.poly(&[(x, y - 17.0), (x + 11.0, y), (x, y + 13.0), (x - 11.0, y)], colour);
            pen.poly(&[(x, y - 17.0), (x, y + 13.0), (x - 11.0, y)], [0.35, 0.65, 0.95]);
            pen.glow(x, y, 34.0, colour, 0.3 + kick * 0.1);
        }
        if let Some((_, to)) = shots[k] {
            if kind == 1 && since < 0.45 {
                pen.glow(to.0, to.1, 20.0 + since * 80.0, colour, 0.8 * (1.0 - since / 0.45));
                pen.ring(to.0, to.1, 6.0 + since * 70.0, 2.0, colour, 1.0 - since / 0.45);
            }
            if since < 0.14 {
                let fade = 1.0 - since / 0.14;
                pen.seg((x + c * 22.0, y + s * 22.0), to, if kind == 1 { 3.5 } else { 2.0 }, colour, fade);
                pen.glow(to.0, to.1, 20.0, colour, fade);
            }
        }
    }
    for (title, value, x, colour) in [("GOLD", gold.to_string(), 90.0, GOLD), ("WAVE", format!("{}/4", ((age / 10.0) as i32 + 1).min(4)), 480.0, WHITE), ("LIVES", lives.to_string(), 870.0, [1.0, 0.45, 0.5])] {
        pen.card(x - 60.0, 462.0, 120.0, 72.0, 12.0, [0.02, 0.06, 0.07], 0.75);
        pen.word(title, 15.0, x, 468.0, DIM);
        pen.word(&value, 34.0, x, 488.0, colour);
    }
    fade(canvas, age, LONG);
}

// --------------------------------------------------------------- mini-golf

struct Hole {
    /// The tee, the places the ball stops or bounces, then the cup. `true` marks a bounce.
    path: &'static [(f32, f32, bool)],
    blocks: &'static [(f32, f32, f32, f32)],
    pond: (f32, f32, f32),
}

const HOLES: [Hole; 4] = [
    Hole {
        path: &[(170.0, 400.0, false), (430.0, 106.0, true), (640.0, 250.0, false), (790.0, 340.0, false)],
        blocks: &[(380.0, 230.0, 70.0, 230.0)],
        pond: (650.0, 400.0, 44.0),
    },
    Hole {
        path: &[(170.0, 150.0, false), (330.0, 390.0, false), (545.0, 434.0, true), (690.0, 300.0, false), (790.0, 160.0, false)],
        blocks: &[(250.0, 90.0, 60.0, 170.0), (560.0, 90.0, 60.0, 250.0)],
        pond: (430.0, 180.0, 58.0),
    },
    Hole {
        path: &[(170.0, 270.0, false), (480.0, 106.0, true), (790.0, 270.0, false)],
        blocks: &[(440.0, 210.0, 80.0, 120.0), (650.0, 360.0, 40.0, 90.0)],
        pond: (300.0, 390.0, 46.0),
    },
    Hole {
        path: &[(790.0, 420.0, false), (600.0, 390.0, false), (360.0, 434.0, true), (260.0, 290.0, false), (180.0, 140.0, false)],
        blocks: &[(440.0, 90.0, 60.0, 230.0), (660.0, 220.0, 190.0, 50.0)],
        pond: (310.0, 140.0, 44.0),
    },
];

pub(crate) fn mini_golf(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    const EACH: f32 = 8.6;
    let (n, age) = round(time, EACH);
    let hole = &HOLES[n.rem_euclid(4) as usize];
    ground(canvas, back, 50 + i64::from(n.rem_euclid(4)), [0.06, 0.1, 0.16], [0.02, 0.04, 0.08], |pen| {
        pen.card(96.0, 76.0, 768.0, 388.0, 30.0, [0.02, 0.03, 0.05], 0.6);
        pen.card(86.0, 66.0, 788.0, 408.0, 34.0, [0.55, 0.36, 0.2], 1.0);
        pen.card(100.0, 80.0, 760.0, 380.0, 20.0, [0.17, 0.55, 0.3], 1.0);
        for i in 0..10 {
            pen.card(100.0 + i as f32 * 76.0, 80.0, 38.0, 380.0, 0.0, [0.3, 0.7, 0.35], 0.14);
        }
        let (x, y, r) = hole.pond;
        pen.disc(x, y, r + 6.0, [0.75, 0.68, 0.45], 1.0);
        pen.disc(x, y, r, [0.16, 0.5, 0.8], 1.0);
        for &(x, y, w, h) in hole.blocks {
            pen.card(x + 6.0, y + 8.0, w, h, 8.0, [0.0, 0.1, 0.05], 0.4);
            pen.card(x, y, w, h, 8.0, [0.55, 0.36, 0.2], 1.0);
            pen.card(x + 7.0, y + 7.0, w - 14.0, h - 14.0, 5.0, [0.7, 0.5, 0.3], 1.0);
        }
        let &(tx, ty, _) = &hole.path[0];
        pen.card(tx - 24.0, ty - 24.0, 48.0, 48.0, 8.0, [0.1, 0.35, 0.22], 0.8);
        let &(cx, cy, _) = &hole.path[hole.path.len() - 1];
        pen.disc(cx, cy, 14.0, [0.1, 0.35, 0.18], 1.0);
        pen.disc(cx, cy, 11.0, [0.01, 0.03, 0.02], 1.0);
    });
    let mut pen = Pen::new(canvas);
    let (px, py, pr) = hole.pond;
    for k in 0..3 {
        let grow = (time * 0.35 + k as f32 / 3.0).rem_euclid(1.0);
        pen.ring(px, py, grow * (pr - 3.0), 1.5, [0.7, 0.9, 1.0], (1.0 - grow) * 0.45);
    }
    // Each stroke aims, strikes and rolls to a stop, perhaps off a wall on the way.
    let mut ball = (hole.path[0].0, hole.path[0].1);
    let (mut at, mut from, mut strokes) = (0.6, 0, 0);
    let mut aiming = None;
    let mut sunk = None;
    while from + 1 < hole.path.len() {
        let mut to = from + 1;
        while hole.path[to].2 {
            to += 1;
        }
        const AIM: f32 = 0.8;
        const ROLL: f32 = 1.3;
        if age < at {
            break;
        }
        let stretch = &hole.path[from..=to];
        if age < at + AIM {
            aiming = Some((stretch[1], (age - at) / AIM));
            break;
        }
        strokes += 1;
        let t = ((age - at - AIM) / ROLL).min(1.0);
        let lengths: Vec<f32> = stretch.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).collect();
        let mut far = lengths.iter().sum::<f32>() * (1.0 - (1.0 - t) * (1.0 - t));
        for (i, l) in lengths.iter().enumerate() {
            if far <= *l + 0.01 {
                let k = far / l;
                ball = (stretch[i].0 + (stretch[i + 1].0 - stretch[i].0) * k, stretch[i].1 + (stretch[i + 1].1 - stretch[i].1) * k);
                break;
            }
            far -= l;
        }
        if t >= 1.0 && to + 1 == hole.path.len() {
            sunk = Some(age - at - AIM - ROLL);
        }
        at += AIM + ROLL;
        from = to;
    }
    let cup = hole.path[hole.path.len() - 1];
    let flag_lift = sunk.map_or(0.0, |s| ease(s * 3.0) * 8.0);
    pen.seg((cup.0, cup.1 - flag_lift), (cup.0, cup.1 - 70.0 - flag_lift), 2.2, WHITE, 1.0);
    let wave = |k: f32| (time * 5.0 - k * 2.5).sin() * 4.0 * k;
    let y = cup.1 - 70.0 - flag_lift;
    pen.poly(&[(cup.0, y), (cup.0 + 20.0, y + 4.0 + wave(0.5)), (cup.0 + 40.0, y + 12.0 + wave(1.0)), (cup.0 + 20.0, y + 19.0 + wave(0.5)), (cup.0, y + 24.0)], [1.0, 0.32, 0.35]);
    if let Some((aim, t)) = aiming {
        let (dx, dy) = (aim.0 - ball.0, aim.1 - ball.1);
        let l = dx.hypot(dy).max(1.0);
        let (ux, uy) = (dx / l, dy / l);
        for k in 1..9 {
            let go = 14.0 + k as f32 * 13.0 * ease(t * 2.0);
            pen.disc(ball.0 + ux * go, ball.1 + uy * go, 2.5, WHITE, 0.8 - k as f32 * 0.08);
        }
        // The putter draws back and swings through.
        let back = if t < 0.75 { ease(t / 0.75) * 34.0 } else { 34.0 * (1.0 - (t - 0.75) / 0.25) };
        let head = (ball.0 - ux * (12.0 + back), ball.1 - uy * (12.0 + back));
        pen.seg((head.0 - uy * 13.0, head.1 + ux * 13.0), (head.0 + uy * 13.0, head.1 - ux * 13.0), 4.5, [0.85, 0.88, 0.95], 1.0);
        pen.seg(head, (head.0 - ux * 40.0 - uy * 20.0, head.1 - uy * 40.0 + ux * 20.0), 2.0, [0.6, 0.62, 0.7], 1.0);
    }
    match sunk {
        Some(s) if s < 0.25 => pen.ball(cup.0, cup.1, 9.0 * (1.0 - s / 0.25), WHITE),
        Some(s) => {
            for k in 0..3 {
                pen.burst(cup.0, cup.1, s - 0.25 - k as f32 * 0.18, 60.0 + k as f32 * 15.0, [GOLD, [1.0, 0.45, 0.6], [0.4, 0.85, 1.0]][k], k as i32);
            }
            pen.word(["HOLE IN ONE", "BIRDIE", "IN THE CUP"][(strokes - 1).clamp(0, 2) as usize], 40.0, 480.0, 486.0, GOLD);
        }
        None => {
            pen.disc(ball.0 + 3.0, ball.1 + 4.0, 9.0, [0.0, 0.1, 0.05], 0.45);
            pen.ball(ball.0, ball.1, 9.0, WHITE);
        }
    }
    pen.word(&format!("HOLE {}   STROKES {strokes}", n.rem_euclid(4) + 1), 28.0, 480.0, 20.0, WHITE);
    fade(canvas, age, EACH);
}

// ----------------------------------------------------------- road-crossing

const LANE: f32 = 54.0;
const HOP: f32 = 0.3;

/// How fast each row's traffic goes; rows 0, 4 and 8 are grass.
const TRAFFIC: [f32; 9] = [0.0, -95.0, 130.0, -165.0, 0.0, 120.0, -100.0, 150.0, 0.0];

fn lane_y(row: i32) -> f32 {
    27.0 + (8 - row) as f32 * LANE + 27.0
}

/// The fronts and lengths of the cars in a row at a time.
fn cars(row: usize, t: f32) -> impl Iterator<Item = (f32, f32, usize)> {
    let apart = 330.0 + luck(row as i32, 3) * 60.0;
    let count = 4;
    let span = apart * count as f32;
    (0..count).filter(move |_| TRAFFIC[row] != 0.0).map(move |i| {
        let long = if (i + row).is_multiple_of(3) { 130.0 } else { 80.0 };
        let x = (i as f32 * apart + luck(row as i32, i as i32) * 90.0 + TRAFFIC[row] * t).rem_euclid(span) - 180.0;
        (x, long, i + row * 3)
    })
}

/// Whether a spot stays clear of cars for this while.
fn clear(row: i32, x: f32, from: f32, long: f32) -> bool {
    (0..=8).all(|k| {
        let t = from + long * k as f32 / 8.0;
        cars(row as usize, t).all(|c| (c.0 - x).abs() > c.1 / 2.0 + 22.0)
    })
}

pub(crate) fn road_crossing(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    ground(canvas, back, 6, [0.1, 0.11, 0.15], [0.07, 0.08, 0.11], |pen| {
        for row in 0..9 {
            let y = lane_y(row) - LANE / 2.0;
            if TRAFFIC[row as usize] == 0.0 {
                pen.card(-600.0, y, 2200.0, LANE, 0.0, [0.2, 0.5, 0.26], 1.0);
                for i in 0..70 {
                    pen.disc(luck(row, i) * 960.0, y + 5.0 + luck(row, i + 90) * 44.0, 3.0, [0.35, 0.68, 0.32], 0.7);
                }
            } else {
                pen.card(-600.0, y, 2200.0, LANE, 0.0, [0.17, 0.18, 0.23], 1.0);
                if TRAFFIC[row as usize + 1] != 0.0 {
                    for i in -8..24 {
                        pen.card(i as f32 * 62.0, y - 2.0, 30.0, 4.0, 2.0, [0.9, 0.9, 0.85], 0.55);
                    }
                }
            }
        }
    });
    const LONG: f32 = 45.0;
    let (game, age) = round(time, LONG);
    // Traffic runs on from a different moment each round.
    let start = game.rem_euclid(97) as f32 * 7.3;
    let (mut row, mut x, mut was, mut since) = (0i32, 480.0f32, (0i32, 480.0f32), 0.0f32);
    let (mut crossed, mut arrived) = (0, -9.0f32);
    for beat in 0..=(age / HOP) as i32 {
        since = beat as f32 * HOP;
        was = (row, x);
        if row == 8 {
            // Across: start again from a fresh spot at the bottom.
            (row, x) = (0, 300.0 + luck(game, crossed) * 360.0);
            was = (row, x);
            continue;
        }
        let t = start + since;
        let drift = if x < 420.0 { 54.0 } else { -54.0 };
        let choices = [(row + 1, x), (row, x), (row + 1, x + drift), (row, x + drift), (row, x - drift), (row - 1, x)];
        let fine = |&(r, at): &(i32, f32)| {
            (0..9).contains(&r) && (150.0..810.0).contains(&at) && clear(r, at, t + HOP * 0.4, HOP * 1.7) && clear(row, x, t, HOP * 0.5)
        };
        // Onward when the next lane is open; otherwise hold, or get out of the way.
        let pick = choices.iter().find(|c| fine(c)).copied().unwrap_or((row, x));
        (row, x) = pick;
        if row == 8 {
            crossed += 1;
            arrived = since + HOP;
        }
    }
    let part = ((age - since) / (HOP * 0.7)).clamp(0.0, 1.0);
    let mut pen = Pen::new(canvas);
    let air = (part * PI).sin();
    let at = (was.1 + (x - was.1) * ease(part), lane_y(was.0) + (lane_y(row) - lane_y(was.0)) * ease(part));
    let y = at.1 - air * 14.0;
    pen.disc(at.0, at.1 + 13.0, 15.0 - air * 4.0, [0.0; 3], 0.35);
    for r in 1..8 {
        let way = TRAFFIC[r].signum();
        for (cx, long, k) in cars(r, start + age) {
            let cy = lane_y(r as i32);
            let colour = [[0.95, 0.3, 0.35], [0.2, 0.65, 1.0], [1.0, 0.7, 0.2], [0.65, 0.45, 0.95], [0.3, 0.82, 0.65]][k % 5];
            pen.card(cx - long / 2.0 + 3.0, cy - 13.0, long, 36.0, 10.0, [0.0; 3], 0.35);
            for wheel in [-1.0, 1.0] {
                for side in [-1.0, 1.0] {
                    pen.card(cx + wheel * (long / 2.0 - 17.0) - 9.0, cy + side * 18.0 - 4.0, 18.0, 8.0, 3.0, [0.03; 3], 1.0);
                }
            }
            pen.card(cx - long / 2.0, cy - 18.0, long, 36.0, 11.0, colour.map(|v| v * 0.75), 1.0);
            pen.card(cx - long / 2.0 + 3.0, cy - 15.0, long - 6.0, 27.0, 9.0, colour, 1.0);
            let nose = cx + way * long / 2.0;
            if long > 100.0 {
                // A lorry: a cab in front of a long box.
                pen.card(cx - way * 18.0 - 44.0, cy - 17.0, 88.0, 32.0, 4.0, [0.86, 0.88, 0.92], 1.0);
            } else {
                pen.card(cx - way * 6.0 - 17.0, cy - 13.0, 34.0, 24.0, 7.0, mix(colour, WHITE, 0.3), 1.0);
            }
            pen.card(nose - way * 24.0 - 5.0, cy - 13.0, 10.0, 24.0, 3.0, [0.08, 0.14, 0.25], 1.0);
            for side in [-9.0, 9.0] {
                pen.disc(nose - way * 2.0, cy + side, 3.5, [1.0, 0.96, 0.7], 1.0);
                pen.glow(nose + way * 14.0, cy + side, 20.0, [1.0, 0.92, 0.55], 0.4);
            }
        }
    }
    let big = 1.0 + air * 0.18;
    for side in [-1.0, 1.0] {
        pen.seg((at.0 + side * 6.0, y + 11.0), (at.0 + side * 9.0, y + 18.0), 2.5, [1.0, 0.55, 0.1], 1.0);
        pen.disc(at.0 + side * 13.0 * big, y + 3.0 - air * 6.0, 6.0 * big, [0.95, 0.82, 0.4], 1.0);
    }
    pen.ball(at.0, y, 15.0 * big, [1.0, 0.95, 0.65]);
    for side in [-1.0, 1.0] {
        pen.disc(at.0 + side * 5.0, y - 6.0, 2.6, [0.08, 0.05, 0.08], 1.0);
    }
    pen.poly(&[(at.0 - 4.0, y - 2.0), (at.0 + 4.0, y - 2.0), (at.0, y + 5.0)], [1.0, 0.5, 0.1]);
    pen.disc(at.0, y - 15.0 * big, 3.5, [0.95, 0.25, 0.3], 1.0);
    let cheer = age - arrived;
    pen.burst(at.0, lane_y(8), cheer, 70.0, GOLD, crossed);
    pen.card(16.0, 34.0, 150.0, 40.0, 10.0, [0.02, 0.04, 0.05], 0.8);
    pen.word(&format!("CROSSED {crossed}"), 22.0, 91.0, 40.0, GOLD);
    fade(canvas, age, LONG);
}

// ----------------------------------------------------------------- curling

const HOUSE: (f32, f32) = (750.0, 270.0);
const STONE: f32 = 19.0;
const DRAG: f32 = 150.0;

pub(crate) fn curling(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    ground(canvas, back, 7, [0.05, 0.09, 0.18], [0.02, 0.03, 0.08], |pen| {
        pen.card(20.0, 100.0, 920.0, 340.0, 20.0, [0.35, 0.5, 0.75], 1.0);
        pen.card(28.0, 108.0, 904.0, 324.0, 14.0, [0.86, 0.93, 0.98], 1.0);
        for i in 0..500 {
            pen.disc(34.0 + luck(i, 1) * 890.0, 114.0 + luck(i, 2) * 310.0, 1.3, [0.65, 0.78, 0.9], 0.6);
        }
        for (r, colour) in [(128.0, [0.25, 0.55, 0.9]), (90.0, [0.93, 0.96, 1.0]), (54.0, [0.95, 0.35, 0.4]), (18.0, [0.95, 0.97, 1.0])] {
            pen.disc(HOUSE.0, HOUSE.1, r, colour, 1.0);
        }
        pen.seg((34.0, 270.0), (926.0, 270.0), 1.0, [0.3, 0.45, 0.7], 0.6);
        pen.seg((HOUSE.0, 110.0), (HOUSE.0, 430.0), 1.0, [0.3, 0.45, 0.7], 0.6);
        pen.seg((230.0, 110.0), (230.0, 430.0), 3.0, [0.9, 0.3, 0.35], 0.8);
    });
    const EACH: f32 = 4.6;
    const STONES: usize = 8;
    const LONG: f32 = EACH * STONES as f32 + 4.0;
    const DT: f32 = 1.0 / 60.0;
    let (game, age) = round(time, LONG);
    let start = (80.0f32, 270.0f32);
    let mut stones: Vec<((f32, f32), (f32, f32))> = Vec::new();
    let mut thrown = 0;
    let mut knocks: Vec<(f32, (f32, f32))> = Vec::new();
    for step in 0..(age / DT) as usize {
        let t = step as f32 * DT;
        if thrown < STONES && t >= thrown as f32 * EACH + 1.0 {
            // Knock out a well placed rival, or else draw towards the button.
            let rival = stones
                .iter()
                .enumerate()
                .filter(|(i, s)| i % 2 != thrown % 2 && (s.0 .0 - HOUSE.0).hypot(s.0 .1 - HOUSE.1) < 80.0)
                .map(|(_, s)| s.0)
                .next();
            let seed = game.wrapping_mul(31) + thrown as i32;
            let (goal, extra) = match rival {
                Some(p) if luck(seed, 1) < 0.55 => (p, 420.0),
                _ => ((HOUSE.0 + (luck(seed, 2) - 0.6) * 130.0, HOUSE.1 + (luck(seed, 3) - 0.5) * 150.0), 0.0),
            };
            let (dx, dy) = (goal.0 - start.0, goal.1 - start.1);
            let far = dx.hypot(dy);
            let go = (2.0 * DRAG * (far + extra)).sqrt();
            stones.push((start, (dx / far * go, dy / far * go)));
            thrown += 1;
        }
        for s in &mut stones {
            let v = s.1 .0.hypot(s.1 .1);
            if v > 0.0 {
                let keep = (v - DRAG * DT).max(0.0) / v;
                s.1 = (s.1 .0 * keep, s.1 .1 * keep);
                s.0 = (s.0 .0 + s.1 .0 * DT, s.0 .1 + s.1 .1 * DT);
            }
            if s.0 .1 < 108.0 + STONE || s.0 .1 > 432.0 - STONE {
                s.1 .1 = -s.1 .1 * 0.5;
                s.0 .1 = s.0 .1.clamp(108.0 + STONE, 432.0 - STONE);
            }
        }
        for i in 0..stones.len() {
            for j in i + 1..stones.len() {
                let (a, b) = (stones[i], stones[j]);
                let (dx, dy) = (b.0 .0 - a.0 .0, b.0 .1 - a.0 .1);
                let far = dx.hypot(dy);
                // Stones gone off the back of the sheet no longer collide.
                if far >= STONE * 2.0 || far < 0.01 || a.0 .0 > 932.0 || b.0 .0 > 932.0 {
                    continue;
                }
                let (nx, ny) = (dx / far, dy / far);
                let closing = (a.1 .0 - b.1 .0) * nx + (a.1 .1 - b.1 .1) * ny;
                if closing > 0.0 {
                    let push = closing * 0.96;
                    stones[i].1 = (a.1 .0 - push * nx, a.1 .1 - push * ny);
                    stones[j].1 = (b.1 .0 + push * nx, b.1 .1 + push * ny);
                    if closing > 40.0 {
                        knocks.push((t, (a.0 .0 + nx * STONE, a.0 .1 + ny * STONE)));
                    }
                }
                let over = STONE * 2.0 - far;
                stones[i].0 = (a.0 .0 - nx * over / 2.0, a.0 .1 - ny * over / 2.0);
                stones[j].0 = (b.0 .0 + nx * over / 2.0, b.0 .1 + ny * over / 2.0);
            }
        }
    }
    let mut pen = Pen::new(canvas);
    const SIDES: [Rgb; 2] = [[0.95, 0.22, 0.3], [1.0, 0.75, 0.1]];
    let stone = |pen: &mut Pen, p: (f32, f32), side: usize, spin: f32| {
        pen.disc(p.0 + 4.0, p.1 + 5.0, STONE, [0.1, 0.2, 0.35], 0.3);
        pen.ball(p.0, p.1, STONE, [0.55, 0.58, 0.65]);
        pen.disc(p.0, p.1, 12.0, SIDES[side], 1.0);
        let (c, s) = (spin.cos() * 9.0, spin.sin() * 9.0);
        pen.seg((p.0 - c, p.1 - s), (p.0 + c, p.1 + s), 3.5, [0.2, 0.22, 0.3], 1.0);
    };
    for (i, s) in stones.iter().enumerate() {
        if s.0 .0 > 932.0 {
            continue;
        }
        let v = s.1 .0.hypot(s.1 .1);
        // Sweepers work ahead of the newest stone while it travels.
        if i + 1 == stones.len() && v > 25.0 && s.0 .0 < HOUSE.0 - 60.0 {
            let (ux, uy) = (s.1 .0 / v, s.1 .1 / v);
            for side in [-1.0f32, 1.0] {
                let swish = (age * 18.0 + side).sin() * 13.0;
                let head = (s.0 .0 + ux * (44.0 + side * 8.0) - uy * swish, s.0 .1 + uy * (44.0 + side * 8.0) + ux * swish);
                let hand = (head.0 - uy * side * 52.0, head.1 + ux * side * 52.0);
                pen.seg(head, hand, 2.5, [0.25, 0.3, 0.45], 1.0);
                pen.seg((head.0 - ux * 9.0, head.1 - uy * 9.0), (head.0 + ux * 9.0, head.1 + uy * 9.0), 5.0, [0.15, 0.2, 0.35], 1.0);
                pen.ball(hand.0, hand.1, 12.0, SIDES[i % 2].map(|c| c * 0.85));
            }
        }
        stone(&mut pen, s.0, i % 2, (s.0 .0 + s.0 .1 * 2.0) * 0.012 + i as f32);
    }
    for (k, &(t, p)) in knocks.iter().enumerate() {
        pen.burst(p.0, p.1, age - t, 45.0, [0.35, 0.65, 1.0], k as i32);
    }
    if thrown < STONES && age >= thrown as f32 * EACH {
        let ready = ease((age - thrown as f32 * EACH) / 0.8);
        stone(&mut pen, (start.0 - (1.0 - ready) * 30.0, start.1), thrown % 2, 1.2);
    }
    // Stones left to throw.
    for side in 0..2 {
        for k in 0..(4 - (thrown + 1 - side) / 2) {
            pen.disc(60.0 + k as f32 * 24.0 + side as f32 * 740.0, 70.0, 9.0, SIDES[side], 1.0);
        }
    }
    pen.word("RED", 24.0, 250.0, 56.0, SIDES[0]);
    pen.word("YELLOW", 24.0, 710.0, 56.0, SIDES[1]);
    pen.word(&format!("END {}", game.rem_euclid(10) + 1), 28.0, 480.0, 40.0, WHITE);
    if age > EACH * STONES as f32 {
        let mut near: Vec<(f32, usize)> = stones.iter().enumerate().map(|(i, s)| ((s.0 .0 - HOUSE.0).hypot(s.0 .1 - HOUSE.1), i % 2)).filter(|s| s.0 < 128.0 + STONE).collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        let line = match near.first() {
            Some(&(_, side)) => {
                let points = near.iter().take_while(|s| s.1 == side).count();
                format!("{} SCORES {points}", ["RED", "YELLOW"][side])
            }
            None => "BLANK END".to_string(),
        };
        pen.word(&line, 38.0, 480.0, 468.0, GOLD);
    }
    fade(canvas, age, LONG);
}

// -------------------------------------------------------------- crate-push

const LEVELS: [&[&str]; 3] = [
    &["#########", "#   #   #", "# $   $ #", "# .## #.#", "#  @$   #", "###   # #", "#  .    #", "#########"],
    &["#########", "#       #", "# .$ $. #", "#  ###  #", "#   @   #", "## $   ##", "#  .    #", "#########"],
    &["##########", "#    #   #", "# $  $ $ #", "#  ##    #", "#.  @  #.#", "#   ##   #", "#  .     #", "##########"],
];

/// A player's way through a level: each step as a change of column and row.
fn solve(map: &[&str]) -> Vec<(i32, i32)> {
    let w = map[0].len();
    let cells: Vec<u8> = map.iter().flat_map(|r| r.bytes()).collect();
    let goals: Vec<usize> = (0..cells.len()).filter(|&i| cells[i] == b'.').collect();
    let mut boxes: Vec<u8> = (0..cells.len()).filter(|&i| cells[i] == b'$').map(|i| i as u8).collect();
    boxes.sort_unstable();
    let man = cells.iter().position(|&c| c == b'@').unwrap_or(0) as u8;
    let mut states = vec![(man, boxes.clone(), 0usize, (0, 0))];
    let mut seen = HashSet::from([(man, boxes)]);
    let mut queue = VecDeque::from([0usize]);
    while let Some(at) = queue.pop_front() {
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let step = dx + dy * w as i32;
            let (man, mut boxes) = (states[at].0 as i32, states[at].1.clone());
            let to = man + step;
            if cells[to as usize] == b'#' {
                continue;
            }
            if let Some(k) = boxes.iter().position(|&b| b as i32 == to) {
                let on = to + step;
                if cells[on as usize] == b'#' || boxes.contains(&(on as u8)) {
                    continue;
                }
                boxes[k] = on as u8;
                boxes.sort_unstable();
            }
            if seen.len() > 600_000 || !seen.insert((to as u8, boxes.clone())) {
                continue;
            }
            let done = boxes.iter().all(|&b| goals.contains(&(b as usize)));
            states.push((to as u8, boxes, at, (dx, dy)));
            if done {
                let mut way = Vec::new();
                let mut n = states.len() - 1;
                while n != 0 {
                    way.push(states[n].3);
                    n = states[n].2;
                }
                way.reverse();
                return way;
            }
            queue.push_back(states.len() - 1);
        }
    }
    Vec::new()
}

pub(crate) fn crate_push(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    static WAYS: OnceLock<[Vec<(i32, i32)>; 3]> = OnceLock::new();
    let ways = WAYS.get_or_init(|| LEVELS.map(solve));
    const STEP: f32 = 0.26;
    let long = |k: usize| ways[k].len() as f32 * STEP + 3.5;
    let total: f32 = (0..3).map(long).sum();
    let mut age = time.rem_euclid(total);
    let mut level = 0;
    while level < 2 && age >= long(level) {
        age -= long(level);
        level += 1;
    }
    let map = LEVELS[level];
    let (w, h) = (map[0].len(), map.len());
    let cell = 58.0;
    let (left, top) = (480.0 - w as f32 * cell / 2.0, 270.0 - h as f32 * cell / 2.0 + 16.0);
    let spot = |x: i32, y: i32| (left + (x as f32 + 0.5) * cell, top + (y as f32 + 0.5) * cell);
    let tile = |x: i32, y: i32| map[y as usize].as_bytes()[x as usize];
    ground(canvas, back, 80 + level as i64, [0.12, 0.1, 0.17], [0.04, 0.04, 0.08], |pen| {
        for y in 0..h as i32 {
            for x in 0..w as i32 {
                let p = spot(x, y);
                let half = cell / 2.0;
                if tile(x, y) == b'#' {
                    pen.card(p.0 - half, p.1 - half, cell, cell, 8.0, [0.2, 0.24, 0.42], 1.0);
                    pen.card(p.0 - half + 3.0, p.1 - half + 3.0, cell - 6.0, cell - 12.0, 6.0, [0.36, 0.42, 0.66], 1.0);
                } else {
                    let shade = if (x + y) % 2 == 0 { 0.02 } else { 0.0 };
                    pen.card(p.0 - half, p.1 - half, cell, cell, 0.0, [0.75 + shade, 0.68 + shade, 0.56 + shade], 1.0);
                    pen.card(p.0 - half + 1.0, p.1 - half + 1.0, cell - 2.0, cell - 2.0, 4.0, [0.8 + shade, 0.73 + shade, 0.6 + shade], 1.0);
                    if tile(x, y) == b'.' {
                        pen.ring(p.0, p.1, 13.0, 4.0, [0.85, 0.25, 0.35], 1.0);
                        pen.disc(p.0, p.1, 5.0, [0.85, 0.25, 0.35], 1.0);
                    }
                }
            }
        }
    });
    let mut boxes = Vec::new();
    let mut man = (0, 0);
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            match tile(x, y) {
                b'$' => boxes.push((x, y)),
                b'@' => man = (x, y),
                _ => {}
            }
        }
    }
    let way = &ways[level];
    let moved = ((age - 0.8) / STEP).max(0.0);
    let steps = (moved as usize).min(way.len());
    let mut pushes = 0;
    let push = |man: &mut (i32, i32), boxes: &mut Vec<(i32, i32)>, d: (i32, i32)| {
        *man = (man.0 + d.0, man.1 + d.1);
        let hit = boxes.iter().position(|&b| b == *man);
        if let Some(k) = hit {
            boxes[k] = (boxes[k].0 + d.0, boxes[k].1 + d.1);
        }
        hit
    };
    for &d in &way[..steps] {
        pushes += i32::from(push(&mut man, &mut boxes, d).is_some());
    }
    // The step under way slides.
    let (mut walk, mut shoved, mut facing) = ((0.0, 0.0), None, (0, 1));
    if steps > 0 {
        facing = way[steps - 1];
    }
    if steps < way.len() && age > 0.8 {
        let d = way[steps];
        let part = moved.fract();
        facing = d;
        walk = (d.0 as f32 * cell * part, d.1 as f32 * cell * part);
        let next = (man.0 + d.0, man.1 + d.1);
        shoved = boxes.iter().position(|&b| b == next);
    }
    let mut pen = Pen::new(canvas);
    let mut home = 0;
    for (k, &b) in boxes.iter().enumerate() {
        let mut p = spot(b.0, b.1);
        if shoved == Some(k) {
            p = (p.0 + walk.0, p.1 + walk.1);
        }
        let done = tile(b.0, b.1) == b'.' && shoved != Some(k);
        home += i32::from(done);
        let colour = if done { [0.35, 0.8, 0.4] } else { [0.85, 0.55, 0.22] };
        if done {
            pen.glow(p.0, p.1, 48.0, [0.5, 1.0, 0.5], 0.55 + 0.15 * (time * 4.0).sin());
        }
        pen.card(p.0 - 22.0, p.1 - 18.0, 48.0, 48.0, 7.0, [0.2, 0.12, 0.05], 0.35);
        pen.card(p.0 - 24.0, p.1 - 24.0, 48.0, 48.0, 7.0, colour.map(|v| v * 0.65), 1.0);
        pen.card(p.0 - 18.0, p.1 - 18.0, 36.0, 36.0, 3.0, colour, 1.0);
        pen.seg((p.0 - 15.0, p.1 + 15.0), (p.0 + 15.0, p.1 - 15.0), 3.0, colour.map(|v| v * 0.72), 1.0);
    }
    let p = spot(man.0, man.1);
    let p = (p.0 + walk.0, p.1 + walk.1);
    let stride = (moved * PI).sin() * if steps < way.len() { 6.0 } else { 0.0 };
    let (fx, fy) = (facing.0 as f32, facing.1 as f32);
    pen.disc(p.0 + 3.0, p.1 + 7.0, 19.0, [0.2, 0.12, 0.05], 0.35);
    for side in [-1.0, 1.0] {
        pen.disc(p.0 - fy * side * 10.0 + fx * stride * side, p.1 + fx * side * 10.0 + fy * stride * side, 8.0, [0.18, 0.2, 0.35], 1.0);
        let hand = if shoved.is_some() { 22.0 } else { 4.0 - stride * side };
        pen.disc(p.0 - fy * side * 17.0 + fx * hand, p.1 + fx * side * 17.0 + fy * hand, 6.0, [0.98, 0.76, 0.58], 1.0);
    }
    pen.ball(p.0, p.1, 17.0, [0.25, 0.55, 0.95]);
    pen.ball(p.0 + fx * 3.0, p.1 + fy * 3.0, 11.0, [1.0, 0.8, 0.25]);
    pen.disc(p.0 + fx * 12.0, p.1 + fy * 12.0, 4.0, [0.98, 0.76, 0.58], 1.0);
    pen.word(&format!("LEVEL {}   MOVES {steps}   PUSHES {pushes}", level + 1), 26.0, 480.0, 14.0, WHITE);
    if home == boxes.len() as i32 {
        let since = age - 0.8 - way.len() as f32 * STEP;
        for (k, &b) in boxes.iter().enumerate() {
            let q = spot(b.0, b.1);
            pen.burst(q.0, q.1, since - k as f32 * 0.15, 55.0, GOLD, k as i32);
        }
        pen.card(330.0, 248.0, 300.0, 60.0, 16.0, [0.05, 0.04, 0.1], 0.88);
        pen.word("SOLVED", 40.0, 480.0, 254.0, GOLD);
    }
    fade(canvas, age, long(level));
}

// ------------------------------------------------------------------ slalom

const GATE: f32 = 250.0;
const SPEED: f32 = 290.0;

/// Where the skier is across the slope, this far down it.
fn carve(down: f32) -> f32 {
    let n = (down / GATE).floor() as i32;
    let turn_at = |n: i32| {
        let side = if n.rem_euclid(2) == 0 { -1.0 } else { 1.0 };
        480.0 + side * (80.0 + luck(n, 8) * 70.0)
    };
    let t = down / GATE - n as f32;
    turn_at(n) + (turn_at(n + 1) - turn_at(n)) * (0.5 - (t * PI).cos() * 0.5)
}

pub(crate) fn slalom(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    ground(canvas, back, 9, [0.88, 0.93, 0.99], [0.82, 0.88, 0.97], |_| {});
    const LONG: f32 = 30.0;
    let (run, age) = round(time, LONG);
    let base = run.rem_euclid(50) as f32 * 8000.0;
    let down = base + age * SPEED;
    let skier_y = 190.0;
    let screen = |d: f32| skier_y + d - down;
    let mut pen = Pen::new(canvas);
    // Soft hollows in the snow scroll by.
    let first = ((down - 400.0) / 90.0) as i32;
    for n in first..first + 14 {
        for k in 0..4 {
            let x = luck(n, k) * 1100.0 - 70.0;
            pen.disc(x, screen(n as f32 * 90.0 + luck(n, k + 9) * 90.0), 3.0 + luck(n, k + 4) * 5.0, [0.7, 0.8, 0.95], 0.5);
        }
    }
    // The tracks left behind.
    for side in [-7.0, 7.0] {
        let mut last = None;
        for k in 0..40 {
            let d = down - k as f32 * 8.0;
            if d < base {
                break;
            }
            let p = (carve(d) + side, screen(d));
            if let Some(q) = last {
                pen.seg(q, p, 2.2, [0.55, 0.68, 0.9], 0.8 - k as f32 * 0.012);
            }
            last = Some(p);
        }
    }
    let near = ((down - 450.0) / GATE).floor() as i32;
    for n in near..near + 5 {
        let d = n as f32 * GATE;
        let x = carve(d);
        let side = if n.rem_euclid(2) == 0 { -1.0 } else { 1.0 };
        let y = screen(d);
        let colour = if side < 0.0 { [0.92, 0.2, 0.28] } else { [0.15, 0.4, 0.95] };
        // The skier passes just inside each gate's turning pole.
        let poles = [x + side * 24.0, x + side * 92.0];
        for p in poles {
            pen.seg((p, y), (p + 14.0, y + 9.0), 3.0, [0.4, 0.5, 0.7], 0.35);
            pen.seg((p, y), (p, y - 38.0), 3.0, colour, 1.0);
        }
        pen.card(poles[0].min(poles[1]), y - 38.0, 68.0, 17.0, 3.0, colour, 0.92);
        if d <= down && d > down - 140.0 {
            pen.burst(x, skier_y - (down - d), (down - d) / SPEED, 55.0, colour, n);
        }
    }
    // Pines along both edges, the nearer drawn over the farther.
    let first = ((down - 300.0) / 46.0) as i32;
    for n in first..first + 16 {
        for side in [0, 1] {
            let off = luck(n, side + 30);
            let x = if side == 0 { 30.0 + off * 190.0 } else { 930.0 - off * 190.0 };
            let y = screen(n as f32 * 46.0 + luck(n, side + 60) * 30.0);
            let s = 0.75 + luck(n, side + 40) * 0.6;
            pen.disc(x + 18.0 * s, y + 3.0, 17.0 * s, [0.5, 0.62, 0.85], 0.3);
            pen.seg((x, y), (x, y - 14.0 * s), 4.0 * s, [0.4, 0.27, 0.2], 1.0);
            for k in 0..3 {
                let k = k as f32;
                let (by, half, tip) = (y - (10.0 + k * 17.0) * s, (26.0 - k * 6.0) * s, y - (40.0 + k * 17.0) * s);
                pen.poly(&[(x - half, by), (x, tip), (x + half, by)], [0.08 + k * 0.03, 0.34 + k * 0.05, 0.3]);
                pen.poly(&[(x - half * 0.35, tip + 11.0 * s), (x, tip), (x + half * 0.35, tip + 11.0 * s)], WHITE);
            }
        }
    }
    let x = carve(down);
    let lean = ((carve(down + 30.0) - carve(down - 30.0)) / 60.0).atan();
    let (s, c) = (lean.sin(), lean.cos());
    // Snow sprays from the edges in a hard turn.
    for k in 0..36 {
        let life = (age * 2.2 + luck(k, 5)).fract();
        let d = down - life * 80.0;
        let turn = ((carve(d + 30.0) - carve(d - 30.0)) / 60.0).clamp(-1.0, 1.0);
        let px = carve(d) - turn * life * (40.0 + luck(k, 6) * 45.0) + (luck(k, 7) - 0.5) * 18.0;
        pen.disc(px, screen(d) + 8.0, 2.0 + life * 5.0, [0.62, 0.75, 0.95], (1.0 - life) * turn.abs().min(0.8));
    }
    let at = |across: f32, along: f32| (x + along * s + across * c, skier_y + along * c - across * s);
    for side in [-8.0, 8.0] {
        pen.seg(at(side, -22.0), at(side, 30.0), 3.2, [0.1, 0.12, 0.22], 1.0);
    }
    for side in [-1.0, 1.0] {
        pen.seg(at(side * 14.0, 0.0), at(side * 31.0, -20.0), 1.6, [0.25, 0.3, 0.4], 1.0);
        pen.seg(at(side * 4.0, -2.0), at(side * 14.0, 0.0), 4.0, [0.95, 0.4, 0.1], 1.0);
        pen.seg(at(side * 7.0, 14.0), at(side * 4.0, -2.0), 5.0, [0.15, 0.2, 0.4], 1.0);
    }
    pen.seg(at(0.0, -6.0), at(0.0, 5.0), 11.0, [1.0, 0.55, 0.1], 1.0);
    let head = at(0.0, 7.0);
    pen.ball(head.0, head.1, 9.0, [0.9, 0.15, 0.3]);
    let gates = (down / GATE).floor() as i32 - (base / GATE).floor() as i32;
    pen.card(380.0, 14.0, 200.0, 74.0, 14.0, [0.06, 0.1, 0.22], 0.88);
    pen.word(&format!("{age:05.2}"), 34.0, 480.0, 18.0, WHITE);
    pen.word(&format!("GATES {}", gates.max(0)), 18.0, 480.0, 60.0, GOLD);
    fade(canvas, age, LONG);
}

// -------------------------------------------------------------- trail-duel

const TW: i32 = 40;
const TH: i32 = 22;
const WAYS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

/// How many squares can be reached from here.
fn room(taken: &[bool], from: (i32, i32)) -> usize {
    let mut seen = [false; (TW * TH) as usize];
    let mut stack = vec![from];
    let mut n = 0;
    while let Some((x, y)) = stack.pop() {
        if !(0..TW).contains(&x) || !(0..TH).contains(&y) {
            continue;
        }
        let i = (y * TW + x) as usize;
        if seen[i] || taken[i] {
            continue;
        }
        seen[i] = true;
        n += 1;
        WAYS.iter().for_each(|d| stack.push((x + d.0, y + d.1)));
    }
    n
}

pub(crate) fn trail_duel(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    const CELL: f32 = 21.0;
    let (left, top) = (480.0 - TW as f32 * CELL / 2.0, 62.0);
    let spot = move |p: (i32, i32)| (left + (p.0 as f32 + 0.5) * CELL, top + (p.1 as f32 + 0.5) * CELL);
    ground(canvas, back, 10, [0.02, 0.05, 0.1], [0.01, 0.01, 0.04], |pen| {
        let (w, h) = (TW as f32 * CELL, TH as f32 * CELL);
        for x in 0..=TW {
            let x = left + x as f32 * CELL;
            pen.seg((x, top), (x, top + h), 0.6, [0.2, 0.45, 0.7], 0.25);
        }
        for y in 0..=TH {
            let y = top + y as f32 * CELL;
            pen.seg((left, y), (left + w, y), 0.6, [0.2, 0.45, 0.7], 0.25);
        }
        for (a, b) in [((0.0, 0.0), (w, 0.0)), ((w, 0.0), (w, h)), ((w, h), (0.0, h)), ((0.0, h), (0.0, 0.0))] {
            pen.seg((left + a.0, top + a.1), (left + b.0, top + b.1), 2.5, [0.35, 0.7, 1.0], 0.9);
        }
    });
    const LONG: f32 = 60.0;
    const STEP: f32 = 0.09;
    const PAUSE: f32 = 2.6;
    let (game, age) = round(time, LONG);
    let (mut began, mut number, mut wins) = (0.0, 1, [0, 0]);
    let (paths, next, crashed, part) = loop {
        let seed = game.wrapping_mul(53).wrapping_add(number);
        let mut taken = [false; (TW * TH) as usize];
        let y0 = 5 + (luck(seed, 1) * 12.0) as i32;
        let mut paths = [vec![(5, y0)], vec![(TW - 6, TH - 1 - y0)]];
        let mut heading = [0usize, 2];
        for p in &paths {
            taken[(p[0].1 * TW + p[0].0) as usize] = true;
        }
        let ticks = ((age - began) / STEP) as i32;
        let part = ((age - began) / STEP).fract();
        let mut crashed: Option<(i32, [bool; 2])> = None;
        let mut next = [(0, 0); 2];
        for n in 0..=ticks {
            let mut hit = [false; 2];
            for who in 0..2 {
                let at = paths[who][paths[who].len() - 1];
                let other = paths[1 - who][paths[1 - who].len() - 1];
                let mut best = (f32::MIN, heading[who]);
                for turn in [0, 1, 3] {
                    let way = (heading[who] + turn) % 4;
                    let to = (at.0 + WAYS[way].0, at.1 + WAYS[way].1);
                    if !(0..TW).contains(&to.0) || !(0..TH).contains(&to.1) || taken[(to.1 * TW + to.0) as usize] {
                        continue;
                    }
                    // Keep room to move, lean towards the rival, and wander a little.
                    let near = (to.0 - other.0).abs() + (to.1 - other.1).abs();
                    let wander = luck(seed.wrapping_mul(71) + (n / 7), (way * 2 + who) as i32);
                    let value = room(&taken, to) as f32 * 4.0 - near as f32 * 0.5 + wander * 9.0 + if turn == 0 { 3.0 } else { 0.0 };
                    if value > best.0 {
                        best = (value, way);
                    }
                }
                heading[who] = best.1;
                next[who] = (at.0 + WAYS[best.1].0, at.1 + WAYS[best.1].1);
                hit[who] = best.0 == f32::MIN;
                if !hit[who] && who == 0 {
                    // The second rider sees where the first is going.
                    taken[(next[0].1 * TW + next[0].0) as usize] = true;
                }
            }
            if hit[0] || hit[1] {
                crashed = Some((n, hit));
                break;
            }
            if n == ticks {
                break;
            }
            for who in 0..2 {
                taken[(next[who].1 * TW + next[who].0) as usize] = true;
                paths[who].push(next[who]);
            }
        }

        if let Some((n, hit)) = crashed {
            let over = began + n as f32 * STEP + PAUSE;
            if age >= over {
                wins[0] += i32::from(!hit[0]);
                wins[1] += i32::from(!hit[1]);
                began = over;
                number += 1;
                continue;
            }
        }
        break (paths, next, crashed, part);
    };
    const COLOURS: [Rgb; 2] = [[0.15, 0.85, 1.0], [1.0, 0.45, 0.2]];
    let mut pen = Pen::new(canvas);
    let since = crashed.map(|c| age - began - c.0 as f32 * STEP);
    for who in 0..2 {
        let colour = COLOURS[who];
        let cells = &paths[who];
        let last = spot(cells[cells.len() - 1]);
        let head = match crashed {
            Some(_) => last,
            None => {
                let to = spot(next[who]);
                (last.0 + (to.0 - last.0) * part, last.1 + (to.1 - last.1) * part)
            }
        };
        // Straight runs are drawn as one line each.
        let mut corners = vec![spot(cells[0])];
        for k in cells.windows(3) {
            if (k[1].0 - k[0].0, k[1].1 - k[0].1) != (k[2].0 - k[1].0, k[2].1 - k[1].1) {
                corners.push(spot(k[1]));
            }
        }
        corners.push(last);
        corners.push(head);
        for p in corners.windows(2) {
            pen.seg(p[0], p[1], 9.0, colour, 0.2);
        }
        for p in corners.windows(2) {
            pen.seg(p[0], p[1], 4.0, colour, 1.0);
        }
        for p in corners.windows(2) {
            pen.seg(p[0], p[1], 1.4, mix(colour, WHITE, 0.7), 1.0);
        }
        match (crashed, since) {
            (Some((_, hit)), Some(s)) if hit[who] => {
                pen.glow(head.0, head.1, 60.0 + s * 60.0, colour, (1.0 - s).clamp(0.0, 1.0));
                for k in 0..3 {
                    pen.burst(head.0, head.1, s - k as f32 * 0.12, 55.0 + k as f32 * 25.0, colour, k);
                }
            }
            _ => {
                pen.glow(head.0, head.1, 32.0, colour, 0.85);
                pen.disc(head.0, head.1, 7.0, WHITE, 1.0);
            }
        }
    }
    pen.word(&format!("BLUE {}", wins[0]), 24.0, 200.0, 18.0, COLOURS[0]);
    pen.word(&format!("ORANGE {}", wins[1]), 24.0, 760.0, 18.0, COLOURS[1]);
    pen.word(&format!("ROUND {number}"), 26.0, 480.0, 16.0, WHITE);
    if let (Some((_, hit)), Some(s)) = (crashed, since) {
        if s > 0.35 {
            let (line, colour) = match hit {
                [true, false] => ("ORANGE WINS", COLOURS[1]),
                [false, true] => ("BLUE WINS", COLOURS[0]),
                _ => ("DRAW", WHITE),
            };
            pen.card(330.0, 240.0, 300.0, 64.0, 16.0, [0.01, 0.03, 0.08], 0.9);
            pen.word(line, 40.0, 480.0, 248.0, colour);
        }
    }
    // Each round and the whole match fade in and out.
    let since_began = age - began;
    let left = since.map_or(1.0, |s| PAUSE - s);
    fade(canvas, since_began.min(left), f32::MAX);
    fade(canvas, age, LONG);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_warehouse_can_be_solved() {
        assert!(LEVELS.iter().all(|map| !solve(map).is_empty()));
    }
}
