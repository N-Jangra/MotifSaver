//! Five more games and five more growing pictures. The games are worked out from
//! the time alone; the pictures are painted stroke by stroke on their own paper.

// Drawing calls take places, sizes and colours.
#![allow(clippy::too_many_arguments)]

use crate::anim::{caption, size};
use crate::art::{mix, noise, Backdrop};
use crate::draw::Rgb;
use crate::{hash, pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

type P = (f32, f32);

const WHITE: Rgb = [0.96, 0.97, 1.0];
const DIM: Rgb = [0.65, 0.7, 0.82];
const GOLD: Rgb = [1.0, 0.82, 0.3];
const RED: Rgb = [0.92, 0.3, 0.28];
const BLUE: Rgb = [0.26, 0.55, 0.95];
const GREEN: Rgb = [0.35, 0.85, 0.5];
const DARK: Rgb = [0.05, 0.07, 0.12];

const fn hex(v: u32) -> Rgb {
    [((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0]
}

fn luck(a: i32, b: i32) -> f32 {
    hash(a.wrapping_mul(7919).wrapping_add(31), b)
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How far `t` is from `a` to `b`, from 0 to 1.
fn span(t: f32, a: f32, b: f32) -> f32 {
    ((t - a) / (b - a).max(1e-4)).clamp(0.0, 1.0)
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp2(a: P, b: P, t: f32) -> P {
    (lerp(a.0, b.0, t), lerp(a.1, b.1, t))
}

fn add(a: P, b: P) -> P {
    (a.0 + b.0, a.1 + b.1)
}

/// From `a` to `b`, rising `high` above the straight way.
fn arc(a: P, b: P, high: f32, u: f32) -> P {
    let p = lerp2(a, b, u);
    (p.0, p.1 - high * 4.0 * u * (1.0 - u))
}

/// Which round this is, and how far into it. Safe for any time.
fn round(time: f32, long: f32) -> (i32, f32) {
    let time = if time.is_finite() { time } else { 0.0 };
    ((time / long).floor() as i32, time.rem_euclid(long).clamp(0.0, long))
}

/// The middle joint of a limb from `a` to `b` with bones `one` and `two`;
/// `side` says which way it bends.
fn joint(a: P, b: P, one: f32, two: f32, side: f32) -> (P, P) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let far = dx.hypot(dy).max(0.001);
    let (ux, uy) = (dx / far, dy / far);
    let d = far.clamp((one - two).abs() + 0.5, one + two - 0.1);
    let along = (one * one - two * two + d * d) / (2.0 * d);
    let out = (one * one - along * along).max(0.0).sqrt() * side;
    ((a.0 + ux * along - uy * out, a.1 + uy * along + ux * out), (a.0 + ux * d, a.1 + uy * d))
}

// ---------------------------------------------------------------- drawing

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

    fn at(&self, p: P) -> P {
        (self.ox + p.0 * self.s, self.oy + p.1 * self.s)
    }

    /// The stage places at the canvas's left and right edges.
    fn edges(&self) -> (f32, f32) {
        (-self.ox / self.s, (self.c.width as f32 - self.ox) / self.s)
    }

    /// The stage places at the canvas's top and bottom edges.
    fn ends(&self) -> (f32, f32) {
        (-self.oy / self.s, (self.c.height as f32 - self.oy) / self.s)
    }

    fn seg(&mut self, a: P, b: P, r: f32, colour: Rgb, alpha: f32) {
        capsule(self.c, self.at(a), self.at(b), r * self.s, colour, alpha);
    }

    fn disc(&mut self, p: P, r: f32, colour: Rgb, alpha: f32) {
        self.seg(p, p, r, colour, alpha);
    }

    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, colour: Rgb, alpha: f32) {
        let (a, b) = (self.at((x, y)), self.at((x + w, y + h)));
        self.c.rect(a.0.round(), a.1.round(), b.0.round() - a.0.round(), b.1.round() - a.1.round(), colour, alpha);
    }

    fn poly(&mut self, corners: &[P], colour: Rgb, alpha: f32) {
        let p: Vec<_> = corners.iter().map(|&c| self.at(c)).collect();
        self.c.polygon(&p, colour, alpha);
    }

    fn glow(&mut self, p: P, r: f32, colour: Rgb, strength: f32) {
        let (x, y) = self.at(p);
        self.c.glow(x, y, r * self.s, colour, strength);
    }

    /// A line of words centred on x, its top at y.
    fn word(&mut self, line: &str, big: f32, x: f32, y: f32, colour: Rgb) {
        let (x, y) = self.at((x, y));
        caption(self.c, line, (big * self.s).max(6.0) as u32, x, y, colour);
    }

    /// A dark board for scores.
    fn board(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.rect(x + 8.0, y, w - 16.0, h, DARK, 0.82);
        self.rect(x, y + 8.0, 8.0, h - 16.0, DARK, 0.82);
        self.rect(x + w - 8.0, y + 8.0, 8.0, h - 16.0, DARK, 0.82);
        for (cx, cy) in [(x + 8.0, y + 8.0), (x + w - 8.0, y + 8.0), (x + 8.0, y + h - 8.0), (x + w - 8.0, y + h - 8.0)] {
            self.disc((cx, cy), 8.0, DARK, 0.82);
        }
    }

    fn burst(&mut self, p: P, age: f32, reach: f32, colour: Rgb) {
        if !(0.0..0.4).contains(&age) {
            return;
        }
        let u = age / 0.4;
        for k in 0..8 {
            let turn = k as f32 / 8.0 * TAU + 0.3;
            let (dx, dy) = (turn.cos(), turn.sin());
            let (near, far) = (reach * (0.3 + 0.7 * u), reach * (0.6 + 0.7 * u));
            self.seg((p.0 + dx * near, p.1 + dy * near), (p.0 + dx * far, p.1 + dy * far), 2.0, colour, 1.0 - u);
        }
    }

    fn shadow(&mut self, x: f32, y: f32, wide: f32, strength: f32) {
        let (x, y) = self.at((x, y));
        self.c.shadow(x, y, wide * self.s, wide * self.s * 0.22, strength);
    }
}

/// A smooth line with round ends, on the canvas in its own pixels.
fn capsule(c: &mut Canvas, a: P, b: P, r: f32, colour: Rgb, alpha: f32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let long = (dx * dx + dy * dy).max(1e-6);
    let x0 = ((a.0.min(b.0) - r - 1.0).floor() as i32).max(0);
    let x1 = ((a.0.max(b.0) + r + 1.0).ceil() as i32).min(c.width as i32 - 1);
    let y0 = ((a.1.min(b.1) - r - 1.0).floor() as i32).max(0);
    let y1 = ((a.1.max(b.1) + r + 1.0).ceil() as i32).min(c.height as i32 - 1);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            let t = (((px - a.0) * dx + (py - a.1) * dy) / long).clamp(0.0, 1.0);
            let (ex, ey) = (px - a.0 - dx * t, py - a.1 - dy * t);
            let apart = ex * ex + ey * ey;
            // The root is only needed along the soft edge.
            let cover = if apart >= (r + 0.5) * (r + 0.5) {
                0.0
            } else if r > 0.5 && apart <= (r - 0.5) * (r - 0.5) {
                1.0
            } else {
                (r + 0.5 - apart.sqrt()).clamp(0.0, 1.0)
            };
            if cover > 0.0 {
                c.blend(x, y, colour, cover * alpha);
            }
        }
    }
}

/// The places of one person's body.
struct Body {
    hip: P,
    neck: P,
    head: P,
    hands: [P; 2],
    feet: [P; 2],
    /// Which way the person faces: 1 to the right, -1 to the left.
    face: f32,
}

#[derive(Clone, Copy)]
struct Kit {
    shirt: Rgb,
    shorts: Rgb,
    skin: Rgb,
}

/// Draws a person with jointed limbs; the far arm and leg are shaded.
/// Returns where the hands ended up.
fn person(pen: &mut Pen, b: &Body, kit: Kit, big: f32) -> [P; 2] {
    let mut hands = [b.neck; 2];
    let shoulder = lerp2(b.neck, b.hip, 0.08);
    for side in [1usize, 0] {
        if side == 0 {
            // The trunk goes between the far limbs and the near ones.
            pen.seg(b.hip, shoulder, 11.0 * big, kit.shirt, 1.0);
            pen.disc(b.hip, 10.5 * big, kit.shorts, 1.0);
            pen.seg(shoulder, b.head, 4.0 * big, kit.skin, 1.0);
            pen.disc(b.head, 11.0 * big, kit.skin, 1.0);
            let up = (b.head.0 - b.neck.0, b.head.1 - b.neck.1);
            let long = up.0.hypot(up.1).max(0.001);
            let crown = (b.head.0 + up.0 / long * 5.0 * big - b.face * 3.0 * big, b.head.1 + up.1 / long * 5.0 * big);
            pen.disc(crown, 8.0 * big, hex(0x2a1a12), 1.0);
            pen.disc((b.head.0 + b.face * 5.0 * big, b.head.1 - big), 1.7 * big, DARK, 1.0);
        }
        let shade = if side == 0 { 1.0 } else { 0.68 };
        let dim = |c: Rgb| c.map(|v| v * shade);
        let (knee, foot) = joint(b.hip, b.feet[side], 32.0 * big, 32.0 * big, -b.face);
        pen.seg(b.hip, knee, 7.0 * big, dim(kit.shorts), 1.0);
        pen.seg(knee, foot, 5.0 * big, dim(kit.skin), 1.0);
        pen.seg(foot, (foot.0 + b.face * 9.0 * big, foot.1), 4.2 * big, dim(WHITE), 1.0);
        let (elbow, hand) = joint(shoulder, b.hands[side], 27.0 * big, 27.0 * big, b.face);
        pen.seg(shoulder, elbow, 5.6 * big, dim(kit.shirt), 1.0);
        pen.seg(elbow, hand, 4.2 * big, dim(kit.skin), 1.0);
        pen.disc(hand, 4.6 * big, dim(kit.skin), 1.0);
        hands[side] = hand;
    }
    hands
}

/// Running legs: each foot's place under the hip for a point in the stride.
fn stride(hip: P, floor: f32, step: f32, face: f32, much: f32) -> [P; 2] {
    [0.0, PI].map(|off| {
        let a = step + off;
        let lifted = (-a.sin()).max(0.0) * 26.0 * much;
        (hip.0 + face * a.cos() * 30.0 * much, floor - 4.0 - lifted)
    })
}

/// A background painted once for each canvas size.
fn ground(canvas: &mut Canvas, back: &mut Backdrop, top: Rgb, bottom: Rgb, extra: impl FnOnce(&mut Pen)) {
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix(top, bottom, y));
        extra(&mut Pen::new(canvas));
    });
}

fn dim_ends(canvas: &mut Canvas, age: f32, long: f32) {
    let keep = (age / 0.4).min((long - age) / 0.4).clamp(0.0, 1.0);
    if keep < 1.0 {
        canvas.darken(keep);
    }
}

// ---------------------------------------------------------------- volleyball

const SAND: f32 = 470.0;

#[derive(Clone, Copy)]
struct Touch {
    at: f32,
    ball: P,
    /// Which of the four players, if anyone.
    who: Option<usize>,
    /// How high the ball rises on its way to the next touch.
    high: f32,
}

const EXCHANGES: [usize; 9] = [2, 1, 3, 1, 2, 2, 1, 3, 2];

fn rally(game: i32, k: usize, serving: usize) -> (Vec<Touch>, usize) {
    let seed = game.wrapping_mul(97).wrapping_add(k as i32);
    let x = |side: usize, far: f32| if side == 0 { 480.0 - far } else { 480.0 + far };
    let mut side = serving;
    let mut touches = vec![Touch { at: 1.0, ball: (x(side, 390.0), SAND - 190.0), who: Some(side * 2), high: 150.0 }];
    let mut at = 1.0;
    for n in 0..EXCHANGES[k] {
        side = 1 - side;
        let r = |j: i32| luck(seed, n as i32 * 7 + j);
        let pick = usize::from(r(1) > 0.5);
        at += 1.25;
        touches.push(Touch { at, ball: (x(side, 215.0 + r(2) * 160.0), SAND - 72.0), who: Some(side * 2 + pick), high: 140.0 });
        at += 0.95;
        touches.push(Touch { at, ball: (x(side, 140.0 + r(3) * 45.0), SAND - 170.0), who: Some(side * 2 + 1 - pick), high: 110.0 });
        at += 0.85;
        touches.push(Touch { at, ball: (x(side, 42.0), SAND - 232.0), who: Some(side * 2 + pick), high: 12.0 });
    }
    at += 0.6;
    let land = (x(1 - side, 120.0 + luck(seed, 90) * 270.0), SAND - 12.0);
    touches.push(Touch { at, ball: land, who: None, high: 0.0 });
    (touches, side)
}

fn point_long(k: usize) -> f32 {
    1.0 + EXCHANGES[k] as f32 * 3.05 + 0.6 + 1.9
}

pub(crate) fn volleyball(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    ground(canvas, back, hex(0x5ab8ee), hex(0xfbe3b0), |pen| {
        let (l, r) = pen.edges();
        let (_, bottom) = pen.ends();
        pen.glow((780.0, 90.0), 130.0, hex(0xfff2b0), 0.9);
        pen.disc((780.0, 90.0), 36.0, hex(0xfff6cc), 1.0);
        pen.rect(l, 320.0, r - l, 80.0, hex(0x1f87b8), 1.0);
        for i in 0..90 {
            let p = (l + luck(i, 1) * (r - l), 326.0 + luck(i, 2) * 66.0);
            pen.seg(p, (p.0 + 14.0 + luck(i, 3) * 20.0, p.1), 1.2, WHITE, 0.45);
        }
        pen.rect(l, 394.0, r - l, bottom - 394.0, hex(0xe8c887), 1.0);
        pen.rect(l, 394.0, r - l, 7.0, WHITE, 0.8);
        for i in 0..500 {
            let p = (l + luck(i, 5) * (r - l), 406.0 + luck(i, 6) * (bottom - 406.0));
            pen.disc(p, 1.6, hex(0xc9a562), 0.6);
        }
        pen.seg((60.0, SAND), (900.0, SAND), 3.0, BLUE, 0.9);
        pen.seg((480.0, SAND), (480.0, SAND - 178.0), 6.0, hex(0x6b4a2e), 1.0);
    });
    let long: f32 = (0..9).map(point_long).sum::<f32>() + 2.0;
    let (game, age) = round(time, long);
    let (mut start, mut score, mut serving) = (0.0f32, [0u32; 2], (luck(game, 0) > 0.5) as usize);
    let mut k = 0;
    let (touches, hitter, t) = loop {
        let (touches, last) = rally(game, k, serving);
        let t = age - start;
        if t < point_long(k) || k == 8 {
            break (touches, last, t);
        }
        score[last] += 1;
        serving = last;
        start += point_long(k);
        k += 1;
    };
    let down = touches.last().copied().unwrap_or(touches[0]);
    if t >= down.at {
        score[hitter] += 1;
    }
    // The ball.
    let ball = if t < touches[0].at {
        let u = span(t, 0.2, touches[0].at);
        let held = add(touches[0].ball, (0.0, 90.0));
        lerp2(held, touches[0].ball, ease(u))
    } else if t >= down.at {
        let u = span(t, down.at, down.at + 0.8);
        let way = if down.ball.0 > 480.0 { 1.0 } else { -1.0 };
        (down.ball.0 + way * 45.0 * u, down.ball.1 - 40.0 * 4.0 * u * (1.0 - u))
    } else {
        let i = touches.iter().rposition(|p| p.at <= t).unwrap_or(0);
        let (a, b) = (touches[i], touches[(i + 1).min(touches.len() - 1)]);
        arc(a.ball, b.ball, a.high, span(t, a.at, b.at))
    };
    let mut pen = Pen::new(canvas);
    // Players.
    for who in 0..4 {
        let face = if who < 2 { 1.0 } else { -1.0 };
        let home = 480.0 - face * if who % 2 == 0 { 300.0 } else { 140.0 };
        let mine = |p: &&Touch| p.who == Some(who);
        let before = touches.iter().rev().filter(mine).find(|p| p.at <= t);
        let next = touches.iter().filter(mine).find(|p| p.at > t);
        // Stand just behind the ball they play.
        let spot = |p: &Touch| p.ball.0 - face * if p.ball.1 < SAND - 200.0 { 30.0 } else { 38.0 };
        let from = before.map_or(home, spot);
        let from_at = before.map_or(0.0, |p| p.at + 0.25);
        let (mut x, mut run) = (from, 0.0);
        if let Some(n) = next {
            let go = (n.at - 1.0).max(from_at);
            let u = span(t, go, n.at - 0.2);
            x = lerp(from, spot(n), ease(u));
            run = (u * (1.0 - u) * 4.0) * ((spot(n) - from).abs() / 90.0).min(1.0);
        } else if before.is_some() {
            let u = span(t, from_at + 0.3, from_at + 1.6);
            x = lerp(from, home, ease(u));
            run = u * (1.0 - u) * 4.0;
        }
        // The nearest of their touches decides the pose.
        let act = [before, next].into_iter().flatten().min_by(|a, b| (a.at - t).abs().total_cmp(&(b.at - t).abs()));
        let mut jump = 0.0;
        let mut pose = 0.0;
        let mut kind = 0;
        if let Some(p) = act {
            let away = t - p.at;
            kind = if p.ball.1 < SAND - 200.0 {
                jump = 78.0 * (1.0 - (away / 0.45).powi(2)).max(0.0);
                1
            } else if p.ball.1 < SAND - 120.0 {
                2
            } else {
                3
            };
            pose = ease(1.0 - (away.abs() - 0.08) / 0.45);
        }
        let cheer = t >= down.at + 0.2 && (who / 2) == hitter;
        if cheer {
            jump = ((t - down.at) * 7.0 + who as f32).sin().abs() * 24.0;
        }
        let crouch = if kind == 3 { 18.0 * pose } else { 6.0 };
        let floor = SAND + (who % 2) as f32 * 6.0 - 3.0;
        let hip = (x, floor - 66.0 + crouch - jump);
        let neck = (hip.0 + face * (6.0 + if kind == 3 { 10.0 * pose } else { 0.0 }), hip.1 - 52.0);
        let rest = [add(neck, (face * 22.0, 36.0)), add(neck, (face * 8.0, 42.0))];
        let mut hands = rest;
        if cheer {
            hands = [add(neck, (face * 14.0, -52.0)), add(neck, (-face * 16.0, -52.0))];
        } else if let Some(p) = act {
            // Reach the hands to the ball itself at the moment of the touch.
            let to = add(p.ball, (-face * 6.0, 8.0));
            hands = [lerp2(rest[0], to, pose), lerp2(rest[1], if kind == 1 { add(neck, (-face * 30.0, -10.0)) } else { add(to, (-face * 5.0, 3.0)) }, pose)];
        }
        let mut feet = [(x + face * 20.0, floor - 4.0 - jump), (x - face * 18.0, floor - 4.0 - jump * 0.7)];
        if run > 0.05 && jump < 1.0 {
            let legs = stride(hip, floor, t * 14.0, face, run);
            feet = [lerp2(feet[0], legs[0], run), lerp2(feet[1], legs[1], run)];
        }
        pen.shadow(x, floor + 2.0, 32.0, 0.35);
        let kit = if who < 2 {
            Kit { shirt: RED, shorts: hex(0x7d1d2a), skin: hex(0xd99a6c) }
        } else {
            Kit { shirt: BLUE, shorts: hex(0x16376e), skin: hex(0xb87a52) }
        };
        person(&mut pen, &Body { hip, neck, head: add(neck, (face * 3.0, -18.0)), hands, feet, face }, kit, 1.05);
    }
    // The net, in front of the far hands.
    let top = SAND - 176.0;
    for i in 0..7 {
        let y = top + i as f32 * 12.0;
        pen.seg((476.0, y), (484.0, y), 1.0, WHITE, 0.8);
    }
    pen.seg((476.0, top), (476.0, top + 76.0), 1.0, WHITE, 0.8);
    pen.seg((484.0, top), (484.0, top + 76.0), 1.0, WHITE, 0.8);
    pen.seg((473.0, top), (487.0, top), 3.5, WHITE, 1.0);
    pen.shadow(ball.0, SAND + 2.0, 15.0, 0.3);
    pen.disc(ball, 13.0, hex(0xfffbe8), 1.0);
    let spin = t * 7.0;
    for j in 0..3 {
        let a = spin + j as f32 * TAU / 3.0;
        pen.seg(ball, (ball.0 + a.cos() * 11.0, ball.1 + a.sin() * 11.0), 1.8, [GOLD, BLUE, GOLD][j], 1.0);
    }
    pen.burst(down.ball, t - down.at, 40.0, WHITE);
    for p in &touches[..touches.len() - 1] {
        if p.ball.1 < SAND - 200.0 {
            pen.burst(p.ball, t - p.at, 28.0, WHITE);
        }
    }
    pen.board(330.0, 14.0, 300.0, 84.0);
    pen.word("RED", 20.0, 385.0, 22.0, RED);
    pen.word("BLUE", 20.0, 575.0, 22.0, BLUE);
    pen.word(&score[0].to_string(), 46.0, 385.0, 44.0, WHITE);
    pen.word(&score[1].to_string(), 46.0, 575.0, 44.0, WHITE);
    pen.word(&format!("POINT {}/9", k + 1), 16.0, 480.0, 48.0, DIM);
    if t >= down.at {
        let done = k == 8;
        let line = match (done, done && score[0] > score[1], hitter) {
            (true, true, _) => "RED WINS THE SET",
            (true, false, _) => "BLUE WINS THE SET",
            (false, _, 0) => "POINT RED",
            _ => "POINT BLUE",
        };
        pen.word(line, 30.0, 480.0, 112.0, DARK);
    }
    dim_ends(canvas, age, long);
}

// ---------------------------------------------------------------- cricket

const PITCH: f32 = 440.0;
const BALL_SLOT: f32 = 6.0;

/// What a delivery brings: runs, or -1 for a wicket.
fn outcome(game: i32, n: i32) -> i32 {
    let r = luck(game.wrapping_mul(61).wrapping_add(n), 4);
    match (r * 20.0) as u32 {
        0..=3 => 0,
        4..=7 => 1,
        8..=9 => 2,
        10..=13 => 4,
        14..=16 => 6,
        _ => -1,
    }
}

pub(crate) fn cricket(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    ground(canvas, back, hex(0x14284a), hex(0x6d8fb8), |pen| {
        let (l, r) = pen.edges();
        let (_, bottom) = pen.ends();
        for i in 0..900 {
            let p = (l + luck(i, 1) * (r - l), 208.0 + luck(i, 2) * 96.0);
            let c = [RED, GOLD, WHITE, BLUE, GREEN][(luck(i, 3) * 4.99) as usize];
            pen.disc(p, 3.2, mix(c, DARK, 0.45), 1.0);
        }
        for x in [90.0, 870.0] {
            pen.seg((x, 300.0), (x, 70.0), 4.0, hex(0x33415c), 1.0);
            pen.glow((x, 64.0), 110.0, WHITE, 0.6);
            for i in 0..8 {
                pen.disc((x - 18.0 + (i % 4) as f32 * 12.0, 56.0 + (i / 4) as f32 * 12.0), 5.0, WHITE, 1.0);
            }
        }
        pen.rect(l, 304.0, r - l, 12.0, hex(0xe8e8f0), 1.0);
        pen.rect(l, 316.0, r - l, bottom - 316.0, hex(0x2f8a45), 1.0);
        for i in -8..16 {
            pen.poly(&[(i as f32 * 130.0, 316.0), (i as f32 * 130.0 + 65.0, 316.0), (i as f32 * 150.0 - 40.0, bottom), (i as f32 * 150.0 - 115.0, bottom)], WHITE, 0.05);
        }
        pen.poly(&[(120.0, PITCH - 14.0), (840.0, PITCH - 14.0), (880.0, PITCH + 26.0), (80.0, PITCH + 26.0)], hex(0xcdb27c), 1.0);
        for x in [270.0, 690.0] {
            pen.seg((x + 8.0, PITCH - 12.0), (x - 8.0, PITCH + 24.0), 1.8, WHITE, 0.9);
        }
    });
    const BALLS: i32 = 12;
    let long = BALL_SLOT * BALLS as f32 + 4.0;
    let (game, age) = round(time, long);
    let n = ((age / BALL_SLOT) as i32).min(BALLS - 1);
    let t = age - n as f32 * BALL_SLOT;
    let got = outcome(game, n);
    let seed = game.wrapping_mul(17).wrapping_add(n);
    const RELEASE: f32 = 1.7;
    const HIT: f32 = 2.45;
    let release = (300.0, PITCH - 148.0);
    let bounce = (560.0 + luck(seed, 7) * 50.0, PITCH + 2.0);
    let contact = (712.0, PITCH - 46.0);
    let stumps = 776.0;
    let mut pen = Pen::new(canvas);
    let white_kit = Kit { shirt: hex(0xf2f2ee), shorts: hex(0xd8d8d2), skin: hex(0xb87a52) };

    // Stumps, flying if bowled.
    let broke = got < 0 && t > HIT + 0.12;
    let since = t - HIT - 0.12;
    for i in 0..3 {
        let x = stumps + (i as f32 - 1.0) * 10.0;
        let lean = if broke { (since * 3.0).min(1.0) * (i as f32 - 0.4) * 0.9 + 0.3 * (since * 3.0).min(1.0) } else { 0.0 };
        pen.seg((x, PITCH), (x + lean.sin() * 58.0, PITCH - lean.cos() * 58.0), 2.8, hex(0xf1d9a0), 1.0);
        pen.seg((130.0 + i as f32 * 8.0, PITCH), (130.0 + i as f32 * 8.0, PITCH - 50.0), 2.4, hex(0xd9c08a), 1.0);
    }
    for i in 0..2 {
        let x = stumps - 5.0 + i as f32 * 11.0;
        let u = if broke { since.min(1.2) } else { 0.0 };
        let p = (x + u * (50.0 + i as f32 * 40.0), (PITCH - 61.0 - u * (190.0 - i as f32 * 50.0) + u * u * 230.0).min(PITCH - 2.0));
        let a = u * 9.0;
        pen.seg((p.0 - a.cos() * 5.0, p.1 - a.sin() * 5.0), (p.0 + a.cos() * 5.0, p.1 + a.sin() * 5.0), 2.0, GOLD, 1.0);
    }

    // The bowler: run up, leap, arm over the top, follow through.
    let run = span(t, 0.2, RELEASE - 0.15);
    let follow = span(t, RELEASE, RELEASE + 0.8);
    let bx = lerp(20.0, 286.0, run) + follow * 60.0;
    let leap = 26.0 * (1.0 - ((t - RELEASE + 0.18) / 0.22).powi(2)).max(0.0);
    let running = if t < 0.2 || follow >= 1.0 { 0.0 } else if t < RELEASE - 0.3 { 1.0 } else { 0.55 };
    let hip = (bx, PITCH - 66.0 - leap + (t * 16.0).sin().abs() * 3.0 * running);
    let lean = 6.0 + 22.0 * follow * (1.0 - follow * 0.6);
    let neck = (hip.0 + lean, hip.1 - 52.0);
    let feet = if running > 0.0 { stride(hip, PITCH - leap, t * 13.0, 1.0, running) } else { [(bx + 14.0, PITCH - 4.0), (bx - 14.0, PITCH - 4.0)] };
    // Bowling arm sweeps a full circle and lets go at the top.
    let swing = span(t, RELEASE - 0.5, RELEASE + 0.35);
    let pumped = add(neck, ((t * 13.0).cos() * 24.0, 24.0 - (t * 13.0).sin() * 12.0));
    let angle = if t < RELEASE { lerp(2.4, 0.0, span(t, RELEASE - 0.5, RELEASE)) - FRAC_PI_2 } else { -FRAC_PI_2 + 2.4 * span(t, RELEASE, RELEASE + 0.35) };
    let circled = add(neck, (angle.cos() * 53.0, angle.sin() * 53.0));
    let arm = if swing <= 0.0 || (follow >= 1.0) { if running > 0.0 { pumped } else { add(neck, (12.0, 46.0)) } } else { circled };
    let other = if swing > 0.0 && t < RELEASE { add(neck, (36.0, -30.0)) } else { add(neck, (-(t * 13.0).cos() * 22.0 * running, 34.0)) };
    pen.shadow(bx, PITCH + 4.0, 34.0, 0.4);
    person(&mut pen, &Body { hip, neck, head: add(neck, (4.0, -18.0)), hands: [arm, other], feet, face: 1.0 }, Kit { shirt: hex(0x1d8f8a), shorts: hex(0x125a57), skin: hex(0xd99a6c) }, 1.05);

    // The ball, and what the bat does with it.
    let after = t - HIT;
    let ball = if t < RELEASE {
        None
    } else if t < 2.18 {
        let u = span(t, RELEASE, 2.18);
        Some((lerp(release.0, bounce.0, u), lerp(release.1, bounce.1, u * u * 0.6 + u * 0.4)))
    } else if t < HIT || got < 0 {
        let u = span(t, 2.18, HIT);
        let end = if got < 0 { (stumps, PITCH - 40.0) } else { contact };
        let p = arc(bounce, end, 22.0, u);
        Some(if broke { (stumps + since.min(1.0) * 55.0, (PITCH - 40.0 + since * 60.0).min(PITCH - 6.0)) } else { p })
    } else {
        Some(match got {
            6 => arc(contact, (-60.0, 180.0), 260.0, span(after, 0.0, 1.9)),
            4 => {
                let u = span(after, 0.0, 1.6);
                let along = 1.0 - (1.0 - u) * (1.0 - u);
                (lerp(contact.0, -80.0, along), lerp(contact.1, PITCH - 40.0, (u * 3.0).min(1.0)) - (u * 14.0).sin().abs() * 30.0 * (1.0 - u))
            }
            0 => {
                let u = span(after, 0.0, 0.9);
                (contact.0 - 80.0 * u, lerp(contact.1, PITCH - 5.0, ease(u * 1.6)))
            }
            _ => arc(contact, (contact.0 - 260.0 - got as f32 * 90.0, PITCH - 100.0), 60.0, span(after, 0.0, 1.4)),
        })
    };
    // The batters.
    let runs = if got == 1 || got == 2 { got } else { 0 };
    let ran = span(after, 0.35, 0.35 + 1.3 * runs.max(1) as f32);
    let legs = ran * runs as f32;
    let way = legs.min(runs as f32 - 0.001).max(0.0);
    let part = if ran >= 1.0 { if runs % 2 == 1 { 1.0 } else { 0.0 } } else if (way as i32) % 2 == 0 { way.fract() } else { 1.0 - way.fract() };
    let moving = runs > 0 && ran > 0.0 && ran < 1.0;
    let turn = if (way as i32) % 2 == 0 { -1.0 } else { 1.0 };
    let bat_x = lerp(742.0, 300.0, part);
    let partner_x = lerp(230.0, 700.0, part);
    let ahead = if moving { turn } else { -1.0 };
    // Bat angle: up behind, down through the ball, then on up.
    let lift = ease(span(t, 1.2, 2.0));
    let drive = ease(span(t, HIT - 0.16, HIT + 0.02));
    let finish = if got == 0 { 0.0 } else { ease(span(t, HIT, HIT + 0.3)) };
    let settle = ease(span(t, HIT + 0.9, HIT + 1.5));
    let bat_angle = lerp(lerp(lerp(0.35, -2.2, lift), 0.25, drive), 2.5, finish) * (1.0 - settle) + 0.35 * settle;
    let hip = (bat_x, PITCH - 62.0);
    let neck = (hip.0 + ahead * 10.0, hip.1 - 50.0);
    let grip = if moving { add(neck, (ahead * 20.0, 34.0)) } else { add(neck, (-bat_angle.sin() * 24.0 - 8.0, 16.0 + bat_angle.cos() * 24.0)) };
    let feet = if moving { stride(hip, PITCH, t * 14.0, ahead, 1.0) } else { [(bat_x - 24.0 - drive * 8.0, PITCH - 4.0), (bat_x + 16.0, PITCH - 4.0)] };
    pen.shadow(bat_x, PITCH + 4.0, 34.0, 0.4);
    let hands = person(&mut pen, &Body { hip, neck, head: add(neck, (ahead * 4.0, -18.0)), hands: [grip, add(grip, (2.0, -5.0))], feet, face: ahead }, white_kit, 1.05);
    for leg in feet {
        pen.seg((leg.0, leg.1 - 2.0), lerp2(leg, hip, 0.42), 6.5, WHITE, 1.0);
    }
    let dir = if moving { (ahead * 0.8, 0.6) } else { (-bat_angle.sin(), bat_angle.cos()) };
    let neck_of_bat = (hands[0].0 + dir.0 * 16.0, hands[0].1 + dir.1 * 16.0);
    pen.seg(hands[0], neck_of_bat, 3.0, DARK, 1.0);
    pen.seg(neck_of_bat, (hands[0].0 + dir.0 * 56.0, hands[0].1 + dir.1 * 56.0), 6.0, hex(0xe3bd74), 1.0);

    // The partner at the other end.
    let hip = (partner_x, PITCH - 56.0);
    let neck = (hip.0 + if moving { -turn * 10.0 } else { 6.0 }, hip.1 - 48.0);
    let face = if moving { -turn } else { 1.0 };
    let feet = if moving { stride(hip, PITCH + 12.0, t * 14.0 + 1.0, face, 1.0) } else { [(partner_x + 16.0, PITCH + 8.0), (partner_x - 12.0, PITCH + 8.0)] };
    let hands = person(&mut pen, &Body { hip, neck, head: add(neck, (face * 4.0, -18.0)), hands: [add(neck, (face * 16.0, 38.0)), add(neck, (face * 6.0, 40.0))], feet, face }, white_kit, 0.98);
    pen.seg(hands[0], add(hands[0], (face * 26.0, 30.0)), 4.5, hex(0xe3bd74), 1.0);

    if let Some(b) = ball {
        if got == 6 && after > 0.0 {
            for i in 1..8 {
                let p = arc(contact, (-60.0, 180.0), 260.0, span(after - i as f32 * 0.04, 0.0, 1.9));
                pen.disc(p, 7.0 - i as f32 * 0.7, WHITE, 0.3 - i as f32 * 0.03);
            }
        }
        pen.disc(b, 8.0, hex(0xd42a2a), 1.0);
        pen.disc((b.0 - 2.0, b.1 - 2.0), 2.2, WHITE, 0.8);
    }
    if got >= 0 {
        pen.burst(contact, after, 34.0, WHITE);
    }

    // Scoreboard.
    let done = if t > HIT + 0.9 { n + 1 } else { n };
    let total: i32 = (0..done).map(|i| outcome(game, i).max(0)).sum();
    let out = (0..done).filter(|&i| outcome(game, i) < 0).count();
    pen.board(280.0, 12.0, 400.0, 100.0);
    pen.word(&format!("{total}/{out}"), 48.0, 370.0, 24.0, WHITE);
    pen.word(&format!("OVERS {}.{}", done / 6, done % 6), 17.0, 370.0, 80.0, DIM);
    let over = n / 6;
    pen.word("THIS OVER", 15.0, 560.0, 24.0, DIM);
    for i in 0..6 {
        let at = (485.0 + i as f32 * 30.0, 66.0);
        let ball_no = over * 6 + i;
        if ball_no >= done {
            pen.disc(at, 12.0, DIM, 0.25);
            continue;
        }
        let v = outcome(game, ball_no);
        pen.disc(at, 12.5, match v { -1 => RED, 4 => BLUE, 6 => GOLD, _ => hex(0x46506a) }, 1.0);
        let mark = if v < 0 { "W".to_string() } else { v.to_string() };
        pen.word(&mark, 18.0, at.0, at.1 - 11.0, if v == 6 { DARK } else { WHITE });
    }
    if t > HIT + 0.5 {
        let line = match got { -1 => "BOWLED!", 0 => "NO RUN", 1 => "1 RUN", 2 => "2 RUNS", 4 => "FOUR!", _ => "SIX!" };
        pen.word(line, 38.0, 480.0, 130.0, if got < 0 { hex(0xff8a80) } else { GOLD });
    }
    dim_ends(canvas, age, long);
}

// ---------------------------------------------------------------- boxing

const CANVAS_FLOOR: f32 = 450.0;
const BEAT: f32 = 0.85;
const PUNCHES: i32 = 46;

/// Who throws the punch, whether high, and whether it lands (0), is blocked (1) or missed (2).
fn punch(game: i32, n: i32) -> (usize, bool, u32) {
    let s = game.wrapping_mul(131).wrapping_add(n);
    let r = luck(s, 3);
    (usize::from(luck(s, 1) > 0.5), luck(s, 2) > 0.3, if r < 0.45 { 0 } else if r < 0.78 { 1 } else { 2 })
}

pub(crate) fn boxing(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    ground(canvas, back, hex(0x0a0a18), hex(0x2a1c34), |pen| {
        let (l, r) = pen.edges();
        let (_, bottom) = pen.ends();
        for i in 0..700 {
            let p = (l + luck(i, 1) * (r - l), 150.0 + luck(i, 2) * 200.0);
            pen.disc(p, 9.0 + luck(i, 3) * 4.0, mix(hex(0x241a30), hex(0x6a4a62), luck(i, 4)), 1.0);
        }
        pen.rect(l, 130.0, r - l, 240.0, hex(0x0a0a18), 0.4);
        pen.poly(&[(430.0, 0.0), (530.0, 0.0), (850.0, CANVAS_FLOOR), (110.0, CANVAS_FLOOR)], hex(0xfff2d0), 0.07);
        pen.poly(&[(140.0, 392.0), (820.0, 392.0), (930.0, 492.0), (30.0, 492.0)], hex(0x3d6fa8), 1.0);
        pen.rect(30.0, 492.0, 900.0, bottom - 492.0, hex(0x5a1f2e), 1.0);
        pen.word("THE BIG NIGHT", 26.0, 480.0, 500.0, GOLD);
        // Far posts and ropes, behind the boxers.
        for x in [140.0, 820.0] {
            pen.seg((x, 394.0), (x, 252.0), 6.0, hex(0xcfd4de), 1.0);
        }
        for (i, y) in [262.0, 302.0, 342.0].into_iter().enumerate() {
            pen.seg((140.0, y), (820.0, y), 2.6, [RED, WHITE, BLUE][i], 0.8);
        }
    });
    let long = 1.5 + PUNCHES as f32 * BEAT + 5.0;
    let (bout, age) = round(time, long);
    let fight = age - 1.5;
    let n = ((fight / BEAT).floor() as i32).clamp(0, PUNCHES - 1);
    let t = fight - n as f32 * BEAT;
    let live = (0.0..PUNCHES as f32 * BEAT).contains(&fight);
    let (who, high, result) = punch(bout, n);
    // Punches that landed so far.
    let mut landed = [0u32; 2];
    for i in 0..PUNCHES {
        let (by, _, res) = punch(bout, i);
        if res == 0 && fight > i as f32 * BEAT + 0.3 {
            landed[by] += 1;
        }
    }
    let over = fight > PUNCHES as f32 * BEAT;
    let winner = usize::from(landed[1] > landed[0]);
    let out = if live { ease(t / 0.3) * (1.0 - ease((t - 0.38) / 0.35)) } else { 0.0 };
    let shock = if live && result == 0 { ease((t - 0.28) / 0.07) * (1.0 - ease((t - 0.4) / 0.4)) } else { 0.0 };
    // The pair drift together about the ring.
    let drift = (age * 0.55).sin() * 70.0 + (age * 0.23).sin() * 40.0;
    let mut pen = Pen::new(canvas);
    let guard = |f: usize| {
        let face: f32 = if f == 0 { 1.0 } else { -1.0 };
        let bob = (age * 6.3 + f as f32 * 2.0).sin();
        let x = 480.0 + drift - face * (68.0 + bob * 3.0);
        let dodge = if live && f != who && result == 2 { out * 30.0 } else { 0.0 };
        let hurt = if f != who { shock } else { 0.0 };
        let punching = if f == who { out } else { 0.0 };
        let hip = (x + face * punching * 16.0, CANVAS_FLOOR - 78.0 + bob.abs() * 4.0);
        let neck = (hip.0 + face * (16.0 + punching * 18.0 - dodge - hurt * 24.0), hip.1 - 62.0 + if high { 0.0 } else { punching * 8.0 });
        let head = (neck.0 + face * (6.0 - dodge * 0.4 - hurt * 16.0), neck.1 - 22.0);
        (face, x, hip, neck, head)
    };
    let fighters = [guard(0), guard(1)];
    for f in [1 - who, who] {
        let (face, x, hip, neck, head) = fighters[f];
        let mut hands = [(neck.0 + face * 34.0, neck.1 - 4.0), (neck.0 + face * 20.0, neck.1 + 4.0)];
        if live && f == who {
            let (_, _, _, their_neck, their_head) = fighters[1 - who];
            let mut aim = if high { (their_head.0 + face * -11.0, their_head.1 + 2.0) } else { (their_neck.0 - face * 8.0, their_neck.1 + 36.0) };
            if result == 1 {
                aim.0 -= face * 14.0;
            }
            let hook = (out * PI).sin() * if high { -14.0 } else { 14.0 };
            let at = lerp2(hands[0], aim, out);
            hands[0] = (at.0, at.1 + hook);
        } else if live && result == 1 {
            let block = ease(t / 0.2) * (1.0 - ease((t - 0.45) / 0.3));
            let to = if high { (head.0 + face * 15.0, head.1) } else { (neck.0 + face * 18.0, neck.1 + 34.0) };
            hands = [lerp2(hands[0], to, block), lerp2(hands[1], add(to, (-face * 3.0, 14.0)), block)];
        }
        if over {
            hands = if f == winner {
                let pump = (age * 6.0).sin() * 8.0;
                [(neck.0 + face * 22.0, neck.1 - 52.0 + pump), (neck.0 - face * 22.0, neck.1 - 52.0 - pump)]
            } else {
                [(neck.0 + face * 12.0, neck.1 + 48.0), (neck.0 - face * 4.0, neck.1 + 50.0)]
            };
        }
        let step = (age * 6.3 + f as f32 * 2.0).sin() * 5.0;
        let feet = [(x + face * (30.0 + step), CANVAS_FLOOR - 4.0), (x - face * (30.0 - step), CANVAS_FLOOR - 4.0)];
        let (colour, skin) = if f == 0 { (RED, hex(0xc98a5c)) } else { (BLUE, hex(0x8a5638)) };
        pen.shadow(x, CANVAS_FLOOR + 3.0, 46.0, 0.45);
        let gloves = person(&mut pen, &Body { hip, neck, head, hands, feet, face }, Kit { shirt: skin, shorts: colour, skin }, 1.25);
        pen.seg((hip.0 - 11.0, hip.1 - 6.0), (hip.0 + 11.0, hip.1 - 6.0), 3.5, WHITE, 1.0);
        for i in [1, 0] {
            let g = gloves[i];
            let c = if i == 0 { colour } else { colour.map(|v| v * 0.7) };
            pen.disc(g, 12.5, c, 1.0);
            pen.disc((g.0 - 3.0, g.1 - 4.0), 3.5, mix(c, WHITE, 0.6), 0.9);
        }
        if live && f == who && result != 2 {
            let p = gloves[0];
            if result == 0 {
                pen.glow(p, 46.0, GOLD, shock * 0.8);
                pen.burst(p, t - 0.3, 38.0, GOLD);
            } else {
                pen.burst(p, t - 0.3, 24.0, WHITE);
            }
        }
    }
    // Near ropes, low enough to see over.
    for x in [40.0, 920.0] {
        pen.seg((x, 488.0), (x, 400.0), 8.0, hex(0xe4e7ee), 1.0);
    }
    pen.seg((40.0, 412.0), (920.0, 412.0), 2.5, WHITE, 0.45);
    for f in 0..2 {
        let x = if f == 0 { 40.0 } else { 610.0 };
        let (name, colour) = if f == 0 { ("RED", RED) } else { ("BLUE", BLUE) };
        pen.board(x, 16.0, 310.0, 82.0);
        pen.word(name, 20.0, x + 55.0, 26.0, colour);
        pen.word(&landed[f].to_string(), 40.0, x + 260.0, 24.0, WHITE);
        // Each landed punch takes a little from the other's strength.
        let left = 1.0 - landed[1 - f] as f32 / 32.0;
        pen.rect(x + 18.0, 66.0, 274.0, 16.0, hex(0x333a52), 1.0);
        pen.rect(x + 18.0, 66.0, 274.0 * left.clamp(0.04, 1.0), 16.0, mix(RED, GREEN, left), 1.0);
    }
    pen.word("ROUND", 16.0, 480.0, 20.0, DIM);
    pen.word(&(bout.rem_euclid(12) + 1).to_string(), 32.0, 480.0, 40.0, GOLD);
    let secs = ((PUNCHES as f32 * BEAT - fight.max(0.0)).max(0.0)) as i32;
    pen.word(&format!("0:{secs:02}"), 18.0, 480.0, 78.0, WHITE);
    if over {
        let line = if landed[0] == landed[1] { "A DRAWN ROUND" } else if winner == 0 { "RED TAKES THE ROUND" } else { "BLUE TAKES THE ROUND" };
        pen.word(line, 34.0, 480.0, 140.0, GOLD);
    } else if fight < 0.0 {
        pen.word("BOX!", 40.0, 480.0, 140.0, GOLD);
    }
    dim_ends(canvas, age, long);
}

// ---------------------------------------------------------------- high-jump

const TRACK: f32 = 450.0;
const JUMP_SLOT: f32 = 6.5;
const JUMPS: i32 = 9;
const BAR_X: f32 = 590.0;

/// The bar's height in centimetres, the try at it, and whether it is cleared.
fn jumps(game: i32, n: i32) -> (i32, i32, bool) {
    let (mut cm, mut attempt, mut i) = (185, 0, 0);
    loop {
        let odds = 0.9 - (cm - 185) as f32 * 0.018;
        // Never a third miss, so the contest goes on.
        let ok = attempt == 2 || luck(game.wrapping_mul(53).wrapping_add(i), 9) < odds;
        if i >= n {
            return (cm, attempt, ok);
        }
        if ok {
            (cm, attempt) = (cm + 5, 0);
        } else {
            attempt += 1;
        }
        i += 1;
    }
}

/// The height of the bar above the ground on the stage.
fn bar_high(cm: i32) -> f32 {
    112.0 + (cm - 185) as f32 * 1.1
}

pub(crate) fn high_jump(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    ground(canvas, back, hex(0x3f7fd0), hex(0xcfe8fb), |pen| {
        let (l, r) = pen.edges();
        let (_, bottom) = pen.ends();
        pen.rect(l, 210.0, r - l, 150.0, hex(0x5a6788), 1.0);
        for i in 0..800 {
            let p = (l + luck(i, 1) * (r - l), 220.0 + (luck(i, 2) * 8.0).floor() * 17.0);
            let c = [RED, GOLD, WHITE, BLUE, GREEN][(luck(i, 3) * 4.99) as usize];
            pen.disc(p, 5.0, mix(c, hex(0x5a6788), 0.35), 1.0);
        }
        pen.rect(l, 360.0, r - l, 40.0, hex(0x2f8a45), 1.0);
        pen.rect(l, 400.0, r - l, bottom - 400.0, hex(0xc25a41), 1.0);
        for y in [408.0, 488.0, 520.0] {
            pen.rect(l, y, r - l, 3.0, WHITE, 0.7);
        }
        // The mat.
        pen.rect(600.0, 402.0, 250.0, 56.0, hex(0x2456b8), 1.0);
        pen.rect(600.0, 402.0, 250.0, 12.0, hex(0x3b7be0), 1.0);
        for x in [660.0, 725.0, 790.0] {
            pen.rect(x, 414.0, 3.0, 44.0, hex(0x1c4290), 1.0);
        }
    });
    let long = JUMP_SLOT * JUMPS as f32 + 3.0;
    let (game, age) = round(time, long);
    let n = ((age / JUMP_SLOT) as i32).min(JUMPS - 1);
    let t = age - n as f32 * JUMP_SLOT;
    let (cm, _, clears) = jumps(game, n);
    let high = bar_high(cm);
    let bar_y = TRACK - high;
    const OFF: f32 = 2.6;
    const DOWN: f32 = 3.75;
    let mut pen = Pen::new(canvas);
    // Uprights, and the bar falling if it was touched.
    pen.seg((BAR_X + 26.0, TRACK - 24.0), (BAR_X + 26.0, TRACK - 220.0), 3.0, hex(0xd8dde8), 1.0);
    let touched = !clears && t > 3.17;
    let fall = if touched { t - 3.17 } else { 0.0 };
    let dropped = (bar_y + fall * fall * 320.0).min(400.0);
    let tilt = if touched && dropped < 400.0 { (fall * 4.0).min(1.0) * 14.0 } else { 0.0 };

    // The jumper.
    let kit = Kit { shirt: hex(0xf2c531), shorts: hex(0x1c6b3f), skin: hex(0xa86b45) };
    let takeoff = (BAR_X - 92.0, TRACK - 76.0);
    let land = (BAR_X + 120.0, 392.0);
    let top = bar_y - if clears { 30.0 } else { 6.0 };
    let body = if t < OFF {
        // Run up, getting faster, dipping before the leap.
        let u = span(t, 0.7, OFF);
        let x = lerp(70.0, takeoff.0, u * u * 0.4 + u * 0.6);
        let much = if u <= 0.0 { 0.0 } else { (u * 4.0).min(1.0) };
        let dip = 10.0 * (1.0 - ((u - 0.85) / 0.15).powi(2)).max(0.0);
        let hip = (x, TRACK - 68.0 + dip - (t * 15.0).sin().abs() * 4.0 * much - 8.0 * span(u, 0.93, 1.0));
        let neck = (hip.0 + 14.0 * much - 18.0 * span(u, 0.85, 1.0), hip.1 - 52.0);
        let rock = if much <= 0.0 { (t * 2.0).sin() * 4.0 } else { 0.0 };
        let feet = if much > 0.0 { stride(hip, TRACK, t * 13.0, 1.0, much) } else { [(x + 16.0 + rock, TRACK - 4.0), (x - 14.0, TRACK - 4.0)] };
        let pump = (t * 13.0).cos() * 26.0 * much;
        Body { hip, neck, head: add(neck, (4.0, -18.0)), hands: [add(neck, (-pump + 8.0, 34.0)), add(neck, (pump, 34.0))], feet, face: 1.0 }
    } else {
        // In the air: the back turns down over the bar, then the legs flick up.
        let u = span(t, OFF, DOWN);
        let over = 0.52;
        let hip = if u < over {
            let v = u / over;
            (lerp(takeoff.0, BAR_X, v), lerp(takeoff.1, top, 1.0 - (1.0 - v) * (1.0 - v)))
        } else {
            let v = (u - over) / (1.0 - over);
            (lerp(BAR_X, land.0, v), lerp(top, land.1, v * v))
        };
        // The way the trunk points: straight up, then forward and past level.
        let turn = lerp(-FRAC_PI_2, 0.25, ease(u / 0.55)) + 0.45 * ease((u - 0.6) / 0.4);
        let neck = add(hip, (turn.cos() * 52.0, turn.sin() * 52.0));
        let head = add(neck, ((turn + 0.45).cos() * 18.0, (turn + 0.45).sin() * 18.0));
        let flick = ease((u - 0.56) / 0.2);
        let trail = lerp(1.62, 2.4, ease(u / 0.4));
        let angle = lerp(trail, PI + 1.25, flick);
        let reach = lerp(62.0, 50.0, ease((u - 0.2) / 0.3) * (1.0 - flick));
        let foot = add(hip, (angle.cos() * reach, angle.sin() * reach));
        // Settled on the mat, on their back.
        let rest = ease((t - DOWN) / 0.35);
        let lie_neck = (land.0 + 52.0, land.1 + 2.0);
        let hip = if t > DOWN { (hip.0 + rest * 8.0, hip.1 - (rest * PI).sin() * 16.0) } else { hip };
        let neck = lerp2(neck, lie_neck, rest);
        let head = lerp2(head, (lie_neck.0 + 18.0, lie_neck.1 - 3.0), rest);
        let foot = lerp2(foot, (land.0 - 46.0, land.1 - 34.0), rest);
        let arm = lerp2(add(neck, (-18.0, 30.0)), add(neck, (10.0, -46.0)), if t > DOWN + 0.5 && clears { ease((t - DOWN - 0.5) / 0.3) } else { 0.0 });
        Body { hip, neck, head, hands: [arm, add(arm, (-10.0, 6.0))], feet: [foot, add(foot, (10.0, 8.0))], face: 1.0 }
    };
    // After landing from a good jump they stand up pleased.
    pen.shadow(body.hip.0.min(590.0), TRACK + 3.0, 34.0, 0.35);
    person(&mut pen, &body, kit, 1.05);
    pen.seg((BAR_X - 2.0, dropped - tilt), (BAR_X + 26.0, dropped + tilt - 6.0), 3.6, WHITE, 1.0);
    pen.seg((BAR_X + 5.0, dropped - tilt * 0.5 - 1.5), (BAR_X + 16.0, dropped + tilt * 0.5 - 4.0), 3.7, RED, 1.0);
    pen.seg((BAR_X - 2.0, TRACK + 6.0), (BAR_X - 2.0, TRACK - 214.0), 3.5, WHITE, 1.0);
    pen.disc((BAR_X - 2.0, bar_y + 4.0), 5.0, DARK, 1.0);
    if t > DOWN {
        pen.burst((land.0 + 20.0, 404.0), t - DOWN, 60.0, WHITE);
    }

    // The card of heights: O cleared, X missed.
    let heights = (0..if t > DOWN { n + 1 } else { n }).map(|i| jumps(game, i).0).collect::<std::collections::BTreeSet<_>>().len();
    pen.board(20.0, 14.0, 230.0, 46.0 + heights.min(5) as f32 * 28.0);
    pen.word("HIGH JUMP", 20.0, 135.0, 24.0, GOLD);
    let judged = if t > DOWN { n + 1 } else { n };
    let mut rows: Vec<(i32, String)> = Vec::new();
    for i in 0..judged {
        let (h, _, ok) = jumps(game, i);
        if rows.last().is_none_or(|r| r.0 != h) {
            rows.push((h, String::new()));
        }
        if let Some(row) = rows.last_mut() {
            row.1.push(if ok { 'O' } else { 'X' });
        }
    }
    for (line, (h, marks)) in rows.iter().rev().take(5).rev().enumerate() {
        let y = 56.0 + line as f32 * 28.0;
        pen.word(&format!("{}.{:02}", h / 100, h % 100), 20.0, 80.0, y, WHITE);
        for (i, mark) in marks.chars().enumerate() {
            pen.word(&mark.to_string(), 22.0, 160.0 + i as f32 * 26.0, y - 1.0, if mark == 'O' { GREEN } else { RED });
        }
    }
    pen.board(670.0, 14.0, 270.0, 80.0);
    pen.word("BAR AT", 16.0, 805.0, 22.0, DIM);
    pen.word(&format!("{}.{:02} m", cm / 100, cm % 100), 36.0, 805.0, 44.0, WHITE);
    if t > DOWN {
        pen.word(if clears { "CLEAR!" } else { "DOWN IT COMES" }, 36.0, 480.0, 130.0, if clears { GOLD } else { hex(0x8a1c1c) });
    }
    dim_ends(canvas, age, long);
}

// ---------------------------------------------------------------- ski-jump

const SKI_SLOT: f32 = 9.0;
const JUMPERS: i32 = 6;
const NAMES: [&str; 8] = ["AALTO", "BRENN", "CORVA", "DUNIC", "ELSTAD", "FUKAI", "GRAU", "HOLM"];

/// The inrun, as far below the take-off (y grows downwards).
fn inrun(x: f32) -> f32 {
    if x > -220.0 {
        // The bend that flattens out to the table.
        -(x * x) * 0.0016 + x * 0.05
    } else {
        (x + 220.0) * 0.72 - 88.44
    }
}

/// The landing hill, falling steeply and then levelling out.
fn hill(x: f32) -> f32 {
    if x < 560.0 {
        46.0 + x * 0.56
    } else {
        let d = (x - 560.0).min(360.0);
        46.0 + 560.0 * 0.56 + d * 0.56 - d * d * 0.00075 + (x - 920.0).max(0.0) * 0.02
    }
}

/// How far a jump goes, in stage lengths, and its style points.
fn leap_of(game: i32, n: i32) -> (f32, f32) {
    let s = game.wrapping_mul(43).wrapping_add(n);
    (400.0 + luck(s, 1) * 250.0, 48.0 + (luck(s, 2) * 18.0).floor() * 0.5)
}

fn points(game: i32, n: i32) -> (f32, f32) {
    let (far, style) = leap_of(game, n);
    let metres = (far / 5.0 * 2.0).round() / 2.0;
    (metres, style + 60.0 + (metres - 105.0) * 1.8)
}

pub(crate) fn ski_jump(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    ground(canvas, back, hex(0x26497e), hex(0xd9e8f5), |pen| {
        for i in 0..80 {
            pen.disc((luck(i, 1) * 1400.0 - 220.0, luck(i, 2) * 200.0), 1.2, WHITE, 0.5);
        }
    });
    let long = SKI_SLOT * JUMPERS as f32 + 3.0;
    let (game, age) = round(time, long);
    let n = ((age / SKI_SLOT) as i32).min(JUMPERS - 1);
    let t = age - n as f32 * SKI_SLOT;
    let (far, _) = leap_of(game, n);
    const OFF: f32 = 2.6;
    const LAND: f32 = 5.3;
    // Where the skier's feet are, and the slope of their skis.
    let (feet, slope) = if t < OFF {
        let u = span(t, 0.5, OFF);
        let x = lerp(-640.0, 0.0, u * u);
        ((x, inrun(x)), ((inrun(x.min(-2.0) + 2.0) - inrun(x.min(-2.0) - 2.0)) / 4.0).atan())
    } else if t < LAND {
        let u = span(t, OFF, LAND);
        let end = hill(far);
        let y = end * (0.35 * u + 0.65 * u * u) - 62.0 * 4.0 * u * (1.0 - u);
        let tilt = lerp(-0.16, 0.5, ease((u - 0.55) / 0.45));
        ((far * u, y), lerp(0.02, tilt, ease(u * 5.0)))
    } else {
        // Sliding out and slowing on the flat.
        let s = t - LAND;
        let glide = far + 430.0 * s - 70.0 * s * s;
        let x = glide.min(far + 640.0);
        ((x, hill(x)), ((hill(x + 2.0) - hill(x - 2.0)) / 4.0).atan())
    };
    // The camera follows, settling after the landing.
    let cam = (feet.0.clamp(-500.0, 950.0), feet.1.clamp(-260.0, 440.0));
    let to = |x: f32, y: f32| (x - cam.0 + 430.0, y - cam.1 + 300.0);
    let mut pen = Pen::new(canvas);
    let (l, r) = pen.edges();
    let (_, bottom) = pen.ends();
    // Far peaks and pines, moving slower than the hill.
    for (depth, colour, base) in [(0.12, hex(0x8fa9cc), 300.0), (0.3, hex(0x6c8ab3), 380.0)] {
        let shift = cam.0 * depth;
        let step = 190.0;
        let first = ((l + shift) / step).floor() as i32 - 1;
        for i in first..first + ((r - l) / step) as i32 + 4 {
            let x = i as f32 * step - shift;
            let peak = base - 110.0 - luck(i, (depth * 100.0) as i32) * 90.0 - cam.1 * depth * 0.4;
            let foot = base - cam.1 * depth * 0.4 + 60.0;
            pen.poly(&[(x - 170.0, foot), (x, peak), (x + 170.0, foot)], colour, 1.0);
            pen.poly(&[(x - 36.0, peak + 34.0), (x, peak), (x + 36.0, peak + 34.0), (x + 8.0, peak + 25.0), (x - 12.0, peak + 38.0)], WHITE, 0.9);
            pen.rect(x - 96.0, foot - 1.0, 192.0, bottom - foot + 1.0, colour, 1.0);
        }
    }
    // The hill, drawn in slices.
    let mut x = ((l - 430.0 + cam.0) / 24.0).floor() * 24.0;
    while to(x, 0.0).0 < r {
        let surface = |x: f32| if x < 0.0 { inrun(x) + 6.0 } else { hill(x) };
        if x < 0.0 {
            // The tower's track on its frame, over snow below.
            let (a, b) = (to(x, surface(x)), to((x + 24.0).min(0.0), surface((x + 24.0).min(-0.1))));
            let floor = to(x, 130.0).1;
            // A leg and a brace at every fourth slice.
            if (x / 24.0).round() as i32 % 4 == 0 {
                let c = to(x + 96.0, 0.0).0.min(to(0.0, 0.0).0);
                let next = to(x, surface((x + 96.0).min(-0.1))).1;
                pen.seg((a.0, a.1), (a.0, floor), 3.5, hex(0x4a5a78), 1.0);
                pen.seg((a.0, a.1 + 10.0), (c, floor), 1.6, hex(0x4a5a78), 1.0);
                pen.seg((a.0, floor), (c, next.min(floor) + 10.0), 1.6, hex(0x4a5a78), 1.0);
            }
            pen.poly(&[a, b, (b.0, b.1 + 14.0), (a.0, a.1 + 14.0)], hex(0xf4f8ff), 1.0);
            pen.seg((a.0, a.1 + 14.0), (b.0, b.1 + 14.0), 3.0, RED, 1.0);
            pen.poly(&[(a.0, floor), (a.0 + 24.5, floor), (a.0 + 24.5, bottom), (a.0, bottom)], hex(0xe3eefa), 1.0);
        } else {
            let (a, b) = (to(x, surface(x)), to(x + 24.5, surface(x + 24.5)));
            pen.poly(&[a, b, (b.0, bottom.max(b.1)), (a.0, bottom.max(a.1))], hex(0xf2f7fd), 1.0);
            pen.seg(a, b, 2.0, hex(0xb8cbe4), 1.0);
        }
        x += 24.0;
    }
    // Distance lines on the landing hill, and pines beyond it.
    for m in 0..6 {
        let x = 400.0 + m as f32 * 50.0;
        let p = to(x, hill(x));
        let colour = if m == 4 { RED } else { BLUE };
        pen.seg(p, (p.0 - 9.0, p.1 + 18.0), 2.5, colour, 1.0);
        pen.word(&format!("{}", 80 + m * 10), 17.0, p.0 - 4.0, p.1 + 24.0, hex(0x33507e));
    }
    for i in 0..26 {
        let x = -300.0 + i as f32 * 74.0 + luck(i, 8) * 30.0;
        let p = to(x, if x < 0.0 { 130.0 } else { hill(x) } + 90.0 + luck(i, 9) * 60.0);
        let tall = 46.0 + luck(i, 10) * 30.0;
        for k in 0..3 {
            let y = p.1 - k as f32 * tall * 0.26;
            let wide = tall * 0.34 * (1.0 - k as f32 * 0.22);
            pen.poly(&[(p.0 - wide, y), (p.0, y - tall * 0.5), (p.0 + wide, y)], hex(0x1f4a43), 1.0);
        }
    }
    // The skier.
    let air = (OFF..LAND).contains(&t);
    let flight = ease(span(t, OFF, OFF + 0.35)) * (1.0 - ease(span(t, LAND - 0.4, LAND)));
    let tele = ease(span(t, LAND - 0.25, LAND + 0.05)) * (1.0 - ease(span(t, LAND + 0.8, LAND + 1.3)));
    let crouch = 1.0 - ease(span(t, OFF - 0.22, OFF + 0.1));
    let crouch = crouch * if t < OFF + 0.2 { 1.0 } else { 0.0 };
    let along = (slope.cos(), slope.sin());
    let normal = (slope.sin(), -slope.cos());
    let at = |f: f32, u: f32| {
        let base = to(feet.0, feet.1);
        (base.0 + along.0 * f + normal.0 * u, base.1 + along.1 * f + normal.1 * u - 5.0)
    };
    // Trunk: tucked, stretched over the skis in flight, upright on landing.
    let pick = |tuck: f32, fly: f32, stand: f32, land: f32| {
        let base = lerp(stand, tuck, crouch);
        lerp(lerp(base, fly, flight), land, tele)
    };
    let hip = at(pick(-14.0, 20.0, 0.0, 0.0), pick(28.0, 50.0, 60.0, 40.0));
    let neck = at(pick(24.0, 70.0, 12.0, 8.0), pick(40.0, 66.0, 110.0, 88.0));
    let head = at(pick(42.0, 86.0, 16.0, 12.0), pick(42.0, 70.0, 128.0, 106.0));
    let mut hands = [
        at(pick(-6.0, 26.0, 26.0, 44.0), pick(22.0, 44.0, 70.0, 74.0)),
        at(pick(-10.0, 18.0, -18.0, -36.0), pick(24.0, 48.0, 72.0, 76.0)),
    ];
    let cheer = ease(span(t, LAND + 1.2, LAND + 1.6));
    hands = [lerp2(hands[0], add(neck, (22.0, -46.0)), cheer), lerp2(hands[1], add(neck, (-22.0, -46.0)), cheer)];
    let boots = [at(pick(4.0, 0.0, 6.0, 30.0), 3.0), at(pick(-4.0, -4.0, -6.0, -28.0), 3.0)];
    // Skis, opening into a V in the air.
    for (i, boot) in boots.iter().enumerate().rev() {
        let spread = if i == 0 { -0.16 } else { 0.1 } * flight;
        let a = slope + spread;
        let tip = add(*boot, (a.cos() * 62.0, a.sin() * 62.0));
        let tail = add(*boot, (-a.cos() * 46.0, -a.sin() * 46.0));
        let colour = if i == 0 { GOLD } else { hex(0xb8871c) };
        pen.seg(tail, tip, 2.8, colour, 1.0);
        pen.seg(tip, add(tip, (a.cos() * 8.0 + a.sin() * 6.0, a.sin() * 8.0 - a.cos() * 6.0)), 2.4, colour, 1.0);
    }
    let suit = [RED, BLUE, hex(0x8e44c8), hex(0x119966), hex(0xe07018), hex(0x1b2a4a)][n.rem_euclid(6) as usize];
    person(&mut pen, &Body { hip, neck, head, hands, feet: boots, face: 1.0 }, Kit { shirt: suit, shorts: suit.map(|v| v * 0.7), skin: hex(0xd99a6c) }, 1.0);
    pen.disc((head.0 - 1.0, head.1 - 3.0), 10.5, suit, 1.0);
    pen.seg((head.0 + 2.0, head.1), (head.0 + 9.0, head.1), 3.0, DARK, 1.0);
    // Snow kicked up, and snow falling.
    if t > LAND {
        for i in 0..24 {
            let age = (t - LAND) * 2.0 - luck(i, 20);
            if (0.0..1.0).contains(&age) && t < LAND + 2.5 {
                let base = to(feet.0, feet.1);
                pen.disc((base.0 - age * 90.0 - luck(i, 21) * 40.0, base.1 - age * (1.0 - age) * 90.0 * luck(i, 22)), 3.0 + age * 5.0, WHITE, 1.0 - age);
            }
        }
    }
    if air {
        for i in 0..9 {
            let y = 80.0 + luck(i, 30) * 340.0;
            let x = r - (age * 700.0 + luck(i, 31) * 900.0).rem_euclid(r - l);
            pen.seg((x, y), (x + 50.0, y - 6.0), 1.0, WHITE, 0.5 * flight);
        }
    }
    for i in 0..60 {
        let y = (luck(i, 40) * 540.0 + age * (22.0 + luck(i, 41) * 30.0)).rem_euclid(540.0);
        let x = l + (luck(i, 42) * (r - l) - cam.0 * 0.4 + (age + i as f32).sin() * 10.0).rem_euclid(r - l);
        pen.disc((x, y), 1.5 + luck(i, 43), WHITE, 0.7);
    }
    // The standings.
    let done = if t > LAND + 0.6 { n + 1 } else { n };
    let mut order: Vec<(f32, f32, i32)> = (0..done).map(|i| (points(game, i).1, points(game, i).0, i)).collect();
    order.sort_by(|a, b| b.0.total_cmp(&a.0));
    pen.board(668.0, 14.0, 278.0, 44.0 + done as f32 * 26.0);
    pen.word("SKI JUMP", 20.0, 807.0, 22.0, GOLD);
    let name = |i: i32| NAMES[(game.rem_euclid(8) + i) as usize % 8];
    for (place, &(score, metres, i)) in order.iter().enumerate() {
        let y = 52.0 + place as f32 * 26.0;
        let colour = if i == n { GOLD } else { WHITE };
        pen.word(name(i), 17.0, 720.0, y, colour);
        pen.word(&format!("{metres:.1}m"), 17.0, 815.0, y, DIM);
        pen.word(&format!("{score:.1}"), 17.0, 905.0, y, colour);
    }
    pen.board(20.0, 14.0, 230.0, 76.0);
    pen.word(&format!("JUMPER {}", n + 1), 15.0, 135.0, 22.0, DIM);
    pen.word(name(n), 32.0, 135.0, 46.0, WHITE);
    if t > LAND + 0.3 {
        pen.word(&format!("{:.1} m", points(game, n).0), 52.0, 430.0, 110.0, hex(0x102a52));
    }
    dim_ends(canvas, age, long);
}

// ---------------------------------------------------------------- growing pictures

const RATE: f32 = 30.0;

/// A small random number source, so that every round differs.
struct Dice(u32);

impl Dice {
    fn new(round: i64) -> Self {
        let mut dice = Dice((round as u32).wrapping_add(11).wrapping_mul(2_654_435_761) | 1);
        (0..8).for_each(|_| {
            dice.next();
        });
        dice
    }

    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }

    fn range(&mut self, from: f32, to: f32) -> f32 {
        from + (to - from) * self.next()
    }

    fn below(&mut self, limit: usize) -> usize {
        ((self.next() * limit as f32) as usize).min(limit.saturating_sub(1))
    }
}

trait Piece: Default {
    const SECONDS: f32;
    /// Readies the state and lays the clean paper.
    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice);
    /// One thirtieth of a second more.
    fn step(&mut self, paper: &mut Canvas, dice: &mut Dice, frame: u32);
    /// What moves over the paper without staying on it.
    fn over(&self, _canvas: &mut Canvas, _time: f32) {}
    fn ground(&self) -> Rgb;
}

struct Show<T: Piece> {
    piece: T,
    paper: Canvas,
    dice: Dice,
    round: Option<i64>,
    frames: u32,
}

impl<T: Piece + 'static> Show<T> {
    fn boxed() -> Box<dyn Scene> {
        Box::new(Self { piece: T::default(), paper: Canvas::default(), dice: Dice(1), round: None, frames: 0 })
    }
}

impl<T: Piece> Scene for Show<T> {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.paper.set_size(canvas.width, canvas.height);
        self.round = None;
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        if (self.paper.width, self.paper.height) != (canvas.width, canvas.height) {
            self.paper.set_size(canvas.width, canvas.height);
            self.round = None;
        }
        let time = if time.is_finite() { time } else { 0.0 };
        let round = (time / T::SECONDS).floor() as i64;
        let into = time.rem_euclid(T::SECONDS).clamp(0.0, T::SECONDS);
        let want = (into * RATE) as u32;
        // A new round, or time gone backwards, begins on clean paper.
        if self.round != Some(round) || want + 30 < self.frames {
            self.round = Some(round);
            self.piece = T::default();
            self.dice = Dice::new(round);
            self.frames = 0;
            self.piece.start(&mut self.paper, &mut self.dice);
        }
        // Keep pace with the clock, without a long catch-up after a pause.
        for _ in 0..want.saturating_sub(self.frames).min(4) {
            self.frames += 1;
            self.piece.step(&mut self.paper, &mut self.dice, self.frames);
        }
        self.frames = self.frames.max(want);
        canvas.pixels.copy_from_slice(&self.paper.pixels);
        self.piece.over(canvas, into);
        let shown = (into / 0.6).min((T::SECONDS - into) / 2.5).clamp(0.0, 1.0);
        if shown < 1.0 {
            let ground = self.piece.ground().map(|v| (v * 255.0) as i32);
            let keep = (shown * 256.0) as i32;
            for pixel in canvas.pixels.as_chunks_mut::<4>().0 {
                for (byte, g) in pixel.iter_mut().zip(ground) {
                    *byte = (g + (((i32::from(*byte) - g) * keep) >> 8)) as u8;
                }
            }
        }
    }
}

/// Speckles a paper so that it is not flat.
fn grain(paper: &mut Canvas, colour: Rgb, much: f32, scale: f32) {
    let (w, h) = (paper.width as f32, paper.height as f32);
    paper.paint(|x, y| {
        let (px, py) = (x * w, y * h);
        let n = noise(px / scale, py / scale) + noise(px * 0.9, py * 0.9) - 1.0;
        let lamp = 1.0 - (x - 0.5).powi(2) * 0.3 - (y - 0.45).powi(2) * 0.4;
        colour.map(|v| (v + n * much) * lamp)
    });
}

// ---------------------------------------------------------------- zen-garden

const SAND_COLOUR: Rgb = hex(0xd9cbac);

/// A line for the rake to follow, and the stone it keeps clear of when straight.
struct Stroke {
    points: Vec<P>,
}

#[derive(Default)]
struct Zen {
    strokes: Vec<Stroke>,
    stones: Vec<(P, f32)>,
    /// For each stone, how far its rings reach.
    reach: Vec<f32>,
    stroke: usize,
    far: usize,
    speed: usize,
}

const TINE: f32 = 11.0;

impl Zen {
    fn stone(paper: &mut Canvas, (x, y): P, r: f32, seed: i32) {
        paper.shadow(x + r * 0.35, y + r * 0.45, r * 1.5, r * 1.0, 0.45);
        let reach = (r * 1.4) as i32;
        let base = mix(hex(0x55585c), hex(0x6e675c), luck(seed, 1));
        for py in -reach..=reach {
            for px in -reach..=reach {
                let (dx, dy) = (px as f32 / r, py as f32 / (r * 0.78));
                let turn = dy.atan2(dx);
                let lumpy = 1.0 + (noise(turn * 2.2 + seed as f32 * 7.0, 0.5) - 0.5) * 0.35;
                let out = dx.hypot(dy) / lumpy;
                let cover = ((1.0 - out) * r * 0.8 + 0.5).clamp(0.0, 1.0);
                if cover > 0.0 {
                    let up = (1.0 - out * out).max(0.0).sqrt();
                    let lit = (-dx * 0.45 - dy * 0.6 + up * 0.65).max(0.0);
                    let speck = (noise(px as f32 * 0.35 + seed as f32, py as f32 * 0.35) - 0.5) * 0.18;
                    let mut colour = base.map(|v| v * (0.45 + lit * 0.9) + speck);
                    // Moss on the upper side.
                    let moss = (noise(px as f32 * 0.09 + seed as f32 * 3.0, py as f32 * 0.09) - 0.52 - dy * 0.12) * 4.0;
                    colour = mix(colour, hex(0x6f8a3c).map(|v| v * (0.55 + lit * 0.7) + speck), moss.clamp(0.0, 0.9));
                    paper.blend(x as i32 + px, y as i32 + py, colour, cover);
                }
            }
        }
    }
}

impl Piece for Zen {
    const SECONDS: f32 = 40.0;

    fn ground(&self) -> Rgb {
        SAND_COLOUR
    }

    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice) {
        grain(paper, SAND_COLOUR, 0.07, 3.0);
        let (w, h) = (paper.width as f32, paper.height as f32);
        let count = ((w / h * 1.8).round() as usize).clamp(2, 9);
        for i in 0..count {
            let r = dice.range(24.0, 48.0);
            let x = (i as f32 + dice.range(0.3, 0.7)) / count as f32 * w;
            let y = h * if i % 2 == 0 { dice.range(0.28, 0.42) } else { dice.range(0.56, 0.74) };
            let gap = (w / count as f32 * 0.62).max(r + 30.0);
            let rings = (((gap - r - 14.0) / (TINE * 5.0)) as usize).clamp(1, 2);
            self.stones.push(((x, y), r));
            self.reach.push(r + 16.0 + rings as f32 * TINE * 5.0);
        }
        // Rings round each stone first, then long waves between them.
        for (i, &(c, _)) in self.stones.iter().enumerate() {
            let turn = dice.range(0.0, TAU);
            let points = (0..=200).map(|k| {
                let a = turn + k as f32 / 200.0 * TAU;
                let r = (self.reach[i] + self.stones[i].1 + 16.0) / 2.0;
                (c.0 + a.cos() * r, c.1 + a.sin() * r)
            });
            self.strokes.push(Stroke { points: points.collect() });
        }
        let band = TINE * 5.0 + 1.0;
        let phase = dice.range(0.0, TAU);
        let wave = dice.range(5.0, 16.0);
        let mut row = 0;
        let mut y = band * 0.5;
        while y < h + band * 0.5 {
            let points = (0..=(w / 4.0) as usize + 8).map(|k| {
                let x = if row % 2 == 0 { k as f32 * 4.0 - 16.0 } else { w + 16.0 - k as f32 * 4.0 };
                (x, y + (x / 120.0 + phase).sin() * wave)
            });
            self.strokes.push(Stroke { points: points.collect() });
            row += 1;
            y += band;
        }
        let total: usize = self.strokes.iter().map(|s| s.points.len()).sum();
        self.speed = (total / (30 * RATE as usize)).clamp(3, 14);
        for (i, &(c, r)) in self.stones.iter().enumerate() {
            Zen::stone(paper, c, r, i as i32 + (dice.next() * 100.0) as i32);
        }
    }

    fn step(&mut self, paper: &mut Canvas, _dice: &mut Dice, _frame: u32) {
        let rings = self.stones.len();
        for _ in 0..self.speed {
            let Some(stroke) = self.strokes.get(self.stroke) else { return };
            if self.far + 1 >= stroke.points.len() {
                self.stroke += 1;
                self.far = 0;
                continue;
            }
            let (a, b) = (stroke.points[self.far], stroke.points[self.far + 1]);
            self.far += 1;
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let long = dx.hypot(dy).max(0.001);
            let (nx, ny) = (-dy / long, dx / long);
            for k in -2..=2 {
                let off = k as f32 * TINE;
                let p = (a.0 + nx * off, a.1 + ny * off);
                let q = (b.0 + nx * off, b.1 + ny * off);
                // Straight strokes stop at the rings; rings stop at earlier rings.
                let ringed = self.stroke.min(rings);
                let clear = self.stones[..ringed].iter().enumerate().all(|(i, s)| (q.0 - s.0 .0).hypot(q.1 - s.0 .1) > self.reach[i] + 3.0);
                let on_stone = self.stones.iter().any(|s| (q.0 - s.0 .0).hypot(q.1 - s.0 .1) < s.1 + 12.0);
                if !clear || on_stone {
                    continue;
                }
                // A groove: shade on one side, light on the other.
                capsule(paper, (p.0, p.1 - 1.6), (q.0, q.1 - 1.6), 2.6, hex(0xa8946f), 0.7);
                capsule(paper, (p.0, p.1 + 2.4), (q.0, q.1 + 2.4), 2.0, hex(0xf6edd6), 0.75);
            }
        }
    }

    fn over(&self, canvas: &mut Canvas, time: f32) {
        // A leaf or two drifting across the garden.
        let (w, h) = (canvas.width as f32, canvas.height as f32);
        for i in 0..3 {
            let p = ((time * (14.0 + i as f32 * 5.0) + hash(i, 61) * w).rem_euclid(w + 60.0) - 30.0, hash(i, 62) * h + (time * 0.8 + i as f32).sin() * 18.0);
            let a = time * 0.9 + i as f32 * 2.0;
            let (ax, ay) = (a.cos() * 9.0, a.sin() * 9.0);
            canvas.shadow(p.0 + 6.0, p.1 + 9.0, 12.0, 7.0, 0.2);
            canvas.polygon(&[(p.0 - ax, p.1 - ay), (p.0 - ay * 0.5, p.1 + ax * 0.5), (p.0 + ax, p.1 + ay), (p.0 + ay * 0.5, p.1 - ax * 0.5)], hex(0xb8452e), 1.0);
        }
        // The rake.
        let Some(stroke) = self.strokes.get(self.stroke) else { return };
        let Some(&b) = stroke.points.get(self.far) else { return };
        let a = stroke.points[self.far.saturating_sub(1)];
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = dx.hypot(dy).max(0.001);
        let (nx, ny) = (-dy / long, dx / long);
        let end = |k: f32| (b.0 + nx * TINE * k, b.1 + ny * TINE * k);
        let handle = (b.0 + 60.0, b.1 + 130.0);
        canvas.shadow(b.0 + 8.0, b.1 + 10.0, 34.0, 18.0, 0.25);
        capsule(canvas, b, handle, 4.0, hex(0x7a5532), 1.0);
        capsule(canvas, end(-2.4), end(2.4), 6.0, hex(0x8c6239), 1.0);
        for k in -2..=2 {
            let p = end(k as f32);
            capsule(canvas, p, (p.0 + dx / long * 8.0, p.1 + dy / long * 8.0), 2.6, hex(0x5a3d22), 1.0);
        }
    }
}

pub(crate) fn zen_garden_scene() -> Box<dyn Scene> {
    Show::<Zen>::boxed()
}

// ---------------------------------------------------------------- climbing-vine

struct Shoot {
    at: P,
    heading: f32,
    wide: f32,
    age: u32,
    life: u32,
    seed: f32,
    start: u32,
}

struct Leaf {
    at: P,
    angle: f32,
    long: f32,
    grown: u32,
    colour: Rgb,
}

struct Bloom {
    at: P,
    big: f32,
    turn: f32,
    grown: u32,
    colour: Rgb,
}

#[derive(Default)]
struct Vine {
    shoots: Vec<Shoot>,
    leaves: Vec<Leaf>,
    blooms: Vec<Bloom>,
    palette: usize,
    top: f32,
}

const WALL: Rgb = hex(0x14262b);
const PETALS: [[Rgb; 2]; 4] = [
    [hex(0x8f6fe8), hex(0xc9b4ff)],
    [hex(0xe8557c), hex(0xffb3c4)],
    [hex(0xf0a020), hex(0xffe08a)],
    [hex(0xdfe6ff), hex(0x8fb4f0)],
];

impl Piece for Vine {
    const SECONDS: f32 = 34.0;

    fn ground(&self) -> Rgb {
        WALL
    }

    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice) {
        grain(paper, WALL, 0.035, 14.0);
        let (w, h) = (paper.width as f32, paper.height as f32);
        self.top = h * 0.05;
        self.palette = dice.below(PETALS.len());
        // A wooden lattice.
        let gap = 96.0;
        let mut x = -h;
        while x < w + h {
            for (a, b) in [((x, 0.0), (x + h, h)), ((x + h, 0.0), (x, h))] {
                // In short lengths, which is far quicker on a slant.
                let pieces = (h / 24.0).ceil() as i32;
                let at = |k: i32| lerp2(a, b, k as f32 / pieces as f32);
                for k in 0..pieces {
                    let (p, q) = (at(k), at(k + 1));
                    capsule(paper, (p.0 + 4.0, p.1 + 5.0), (q.0 + 4.0, q.1 + 5.0), 3.5, hex(0x081214), 0.3);
                }
                for k in 0..pieces {
                    let (p, q) = (at(k), at(k + 1));
                    capsule(paper, p, q, 3.0, hex(0x3d342c), 1.0);
                    capsule(paper, (p.0 - 1.0, p.1), (q.0 - 1.0, q.1), 0.8, hex(0x6b5a48), 0.8);
                }
            }
            x += gap;
        }
        let count = ((w / 130.0).round() as usize).clamp(3, 16);
        for i in 0..count {
            let x = (i as f32 + dice.range(0.25, 0.75)) / count as f32 * w;
            self.shoots.push(Shoot { at: (x, h + 6.0), heading: -FRAC_PI_2 + dice.range(-0.3, 0.3), wide: 5.5, age: 0, life: dice.range(360.0, 540.0) as u32, seed: dice.range(0.0, 90.0), start: dice.below(240) as u32 });
        }
    }

    fn step(&mut self, paper: &mut Canvas, dice: &mut Dice, frame: u32) {
        let w = paper.width as f32;
        let mut born = Vec::new();
        for s in &mut self.shoots {
            if frame < s.start || s.age >= s.life || s.at.1 < self.top {
                continue;
            }
            s.age += 1;
            let wander = (noise(s.age as f32 * 0.025 + s.seed, s.seed) - 0.5) * 3.2;
            let mut aim = -FRAC_PI_2 + wander;
            if s.at.0 < 30.0 {
                aim = -0.6;
            } else if s.at.0 > w - 30.0 {
                aim = -2.5;
            }
            s.heading += (aim - s.heading) * 0.08;
            let next = (s.at.0 + s.heading.cos() * 1.55, s.at.1 + s.heading.sin() * 1.55);
            let wide = (s.wide * (1.0 - s.age as f32 / s.life as f32 * 0.75)).max(1.1);
            capsule(paper, s.at, next, wide, hex(0x3f6b2e), 1.0);
            capsule(paper, (s.at.0 - wide * 0.4, s.at.1), (next.0 - wide * 0.4, next.1), wide * 0.35, hex(0x8db354), 0.8);
            s.at = next;
            if s.age % 17 == 5 {
                let side = if (s.age / 17) % 2 == 0 { 1.0 } else { -1.0 };
                let green = mix(hex(0x2f7d3a), hex(0x86b83c), dice.next());
                self.leaves.push(Leaf { at: s.at, angle: s.heading + side * dice.range(0.8, 1.5), long: dice.range(20.0, 34.0), grown: 0, colour: green });
            }
            if s.age % 61 == 40 {
                let side = if dice.next() > 0.5 { 1.0 } else { -1.0 };
                let a = s.heading + side * FRAC_PI_2;
                let tip = (s.at.0 + a.cos() * 22.0, s.at.1 + a.sin() * 22.0);
                capsule(paper, s.at, tip, 1.4, hex(0x55823a), 1.0);
                self.blooms.push(Bloom { at: tip, big: dice.range(12.0, 21.0), turn: dice.range(0.0, TAU), grown: 0, colour: PETALS[self.palette][dice.below(2)] });
            }
            if s.age % 97 == 66 {
                // A curling tendril.
                let (mut p, mut a) = (s.at, s.heading + 1.4);
                for k in 0..46 {
                    a += 0.04 + k as f32 * 0.008;
                    let q = (p.0 + a.cos() * (2.4 - k as f32 * 0.035), p.1 + a.sin() * (2.4 - k as f32 * 0.035));
                    capsule(paper, p, q, 0.8, hex(0x9cc25e), 1.0);
                    p = q;
                }
            }
            if s.age % 120 == 80 && s.wide > 3.0 {
                let side = if dice.next() > 0.5 { 1.0 } else { -1.0 };
                born.push(Shoot { at: s.at, heading: s.heading + side * 1.1, wide: s.wide * 0.65, age: 0, life: dice.range(150.0, 300.0) as u32, seed: dice.range(0.0, 90.0), start: frame });
            }
        }
        if self.shoots.len() < 48 {
            self.shoots.append(&mut born);
        }
        for leaf in &mut self.leaves {
            leaf.grown += 1;
            if leaf.grown.is_multiple_of(3) || leaf.grown == 30 {
                let k = ease(leaf.grown as f32 / 30.0);
                let long = leaf.long * k;
                let (c, s) = (leaf.angle.cos(), leaf.angle.sin());
                let at = |u: f32, v: f32| (leaf.at.0 + c * u * long - s * v * long, leaf.at.1 + s * u * long + c * v * long);
                let upper = [at(0.0, 0.0), at(0.2, 0.3), at(0.5, 0.34), at(0.8, 0.18), at(1.05, 0.0)];
                let lower = [at(0.0, 0.0), at(0.2, -0.3), at(0.5, -0.34), at(0.8, -0.18), at(1.05, 0.0)];
                paper.polygon(&upper, leaf.colour, 1.0);
                paper.polygon(&lower, leaf.colour.map(|v| v * 0.75), 1.0);
                capsule(paper, at(0.0, 0.0), at(0.9, 0.0), 0.7, hex(0xc4dc80), 0.8);
            }
        }
        self.leaves.retain(|l| l.grown < 30);
        for b in &mut self.blooms {
            b.grown += 1;
            if b.grown.is_multiple_of(3) {
                let k = ease(b.grown as f32 / 60.0);
                let r = b.big * (0.25 + 0.75 * k);
                for i in 0..5 {
                    let a = b.turn + i as f32 / 5.0 * TAU + k * 0.5;
                    let c = (b.at.0 + a.cos() * r * 0.55, b.at.1 + a.sin() * r * 0.55);
                    paper.dot(c.0, c.1, r * 0.48, b.colour.map(|v| v * 0.72), 1.0);
                    paper.dot(c.0 + a.cos() * r * 0.06, c.1 + a.sin() * r * 0.06, r * 0.36, b.colour, 1.0);
                }
                paper.dot(b.at.0, b.at.1, r * 0.3, hex(0xffd54a), 1.0);
                paper.dot(b.at.0 - r * 0.08, b.at.1 - r * 0.08, r * 0.12, WHITE, 0.8);
            }
        }
        self.blooms.retain(|b| b.grown < 60);
    }

    fn over(&self, canvas: &mut Canvas, time: f32) {
        for s in &self.shoots {
            if s.age > 0 && s.age < s.life && s.at.1 >= self.top {
                canvas.glow(s.at.0, s.at.1, 14.0, hex(0xd8ff9a), 0.6);
            }
        }
        let (w, h) = (canvas.width as f32, canvas.height as f32);
        for i in 0..14 {
            let x = hash(i, 71) * w + (time * 0.5 + i as f32).sin() * 30.0;
            let y = hash(i, 72) * h + (time * 0.7 + i as f32 * 3.0).cos() * 24.0;
            let on = (0.5 + 0.5 * (time * 1.7 + i as f32 * 2.3).sin()).powi(2);
            canvas.glow(x, y, 9.0, hex(0xffef9a), on);
        }
    }
}

pub(crate) fn climbing_vine_scene() -> Box<dyn Scene> {
    Show::<Vine>::boxed()
}

// ---------------------------------------------------------------- star-chart

const NIGHT: Rgb = hex(0x0d1b3a);

struct Figure {
    stars: Vec<(P, f32)>,
    links: Vec<(usize, usize)>,
    name: String,
    centre: P,
    under: f32,
    start: u32,
}

#[derive(Default)]
struct Chart {
    figures: Vec<Figure>,
}

/// Frames for one star to appear and one line to be drawn.
const STAR_EVERY: u32 = 5;
const LINK_LONG: u32 = 10;

impl Piece for Chart {
    const SECONDS: f32 = 38.0;

    fn ground(&self) -> Rgb {
        NIGHT
    }

    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice) {
        grain(paper, NIGHT, 0.03, 40.0);
        let (w, h) = (paper.width as f32, paper.height as f32);
        let brass = hex(0x8c7a4e);
        // Declination circles and hour lines from the pole.
        let pole = (w / 2.0, h * 0.5);
        let far = (w / 2.0).hypot(h / 2.0);
        let mut r = 90.0;
        while r < far {
            let steps = (r * 0.7) as usize;
            for k in 0..steps {
                let a = k as f32 / steps as f32 * TAU;
                paper.dot(pole.0 + a.cos() * r, pole.1 + a.sin() * r, 0.7, brass, 0.5);
            }
            r += 90.0;
        }
        for k in 0..24 {
            let a = k as f32 / 24.0 * TAU;
            paper.line((pole.0 + a.cos() * 40.0, pole.1 + a.sin() * 40.0), (pole.0 + a.cos() * far, pole.1 + a.sin() * far), 0.5, brass, 0.22);
        }
        for i in 0..(w * h / 700.0) as usize {
            // A soft milky band from corner to corner.
            let x = dice.range(0.0, w);
            let spread = dice.range(-1.0, 1.0);
            let y = h * (0.85 - x / w * 0.7) + spread * spread * spread * h * 0.45 + dice.range(-30.0, 30.0);
            let (x, y) = if i % 3 == 0 { (x, dice.range(0.0, h)) } else { (x, y) };
            paper.dot(x, y, dice.range(0.3, 1.1), WHITE, dice.range(0.15, 0.6));
        }
        for side in [8.0, 16.0] {
            for (a, b) in [((side, side), (w - side, side)), ((side, h - side), (w - side, h - side)), ((side, side), (side, h - side)), ((w - side, side), (w - side, h - side))] {
                capsule(paper, a, b, if side < 10.0 { 2.0 } else { 0.8 }, brass, 0.9);
            }
        }
        // Constellations on a loose grid.
        let rows = 2;
        let columns = ((w / (h / rows as f32) * 0.85).round() as usize).clamp(2, 14);
        let cell = (w / columns as f32, (h - 60.0) / rows as f32);
        let mut order: Vec<usize> = (0..columns * rows).collect();
        for i in (1..order.len()).rev() {
            order.swap(i, dice.below(i + 1));
        }
        const HEADS: [&str; 10] = ["Vel", "Or", "Cas", "Lyn", "Aqu", "Mer", "Tau", "Sel", "Nor", "Pha"];
        const TAILS: [&str; 10] = ["ara", "ion", "or", "ella", "ix", "idae", "una", "antis", "eus", "ora"];
        for (n, &at) in order.iter().enumerate() {
            let centre = (30.0 + (at % columns) as f32 * ((w - 60.0) / columns as f32) + (w - 60.0) / columns as f32 / 2.0, 30.0 + (at / columns) as f32 * cell.1 + cell.1 * 0.46);
            let reach = (cell.0 * 0.4).min(cell.1 * 0.36);
            let want = 5 + dice.below(4);
            let mut stars: Vec<(P, f32)> = Vec::new();
            for _ in 0..200 {
                let p = (centre.0 + dice.range(-reach, reach), centre.1 + dice.range(-reach, reach));
                if stars.len() < want && stars.iter().all(|s| (s.0 .0 - p.0).hypot(s.0 .1 - p.1) > reach * 0.42) {
                    stars.push((p, dice.range(1.8, 4.4)));
                }
            }
            // Join each star to the nearest already joined.
            let mut links = Vec::new();
            let mut joined = vec![0];
            while joined.len() < stars.len() {
                let apart = |&(a, b): &(usize, usize)| (stars[a].0 .0 - stars[b].0 .0).hypot(stars[a].0 .1 - stars[b].0 .1);
                let best = joined
                    .iter()
                    .flat_map(|&a| (0..stars.len()).filter(|b| !joined.contains(b)).map(move |b| (a, b)))
                    .min_by(|x, y| apart(x).total_cmp(&apart(y)));
                let Some(link) = best else { break };
                links.push(link);
                joined.push(link.1);
            }
            let name = format!("{}{}", HEADS[dice.below(10)], TAILS[dice.below(10)]).to_uppercase();
            let under = stars.iter().map(|s| s.0 .1).fold(0.0, f32::max) + 16.0;
            self.figures.push(Figure { stars, links, name, centre, under, start: 8 + n as u32 * (560 / (columns * rows) as u32) });
        }
    }

    fn step(&mut self, paper: &mut Canvas, _dice: &mut Dice, frame: u32) {
        for f in &self.figures {
            let Some(age) = frame.checked_sub(f.start) else { continue };
            // Stars first.
            if age % STAR_EVERY == 0 {
                if let Some(&(p, r)) = f.stars.get((age / STAR_EVERY) as usize) {
                    paper.glow(p.0, p.1, r * 6.0, hex(0x9fc0ff), 0.55);
                    for (dx, dy) in [(1.0, 0.0), (0.0, 1.0)] {
                        paper.line((p.0 - dx * r * 3.0, p.1 - dy * r * 3.0), (p.0 + dx * r * 3.0, p.1 + dy * r * 3.0), 0.5, WHITE, 0.45);
                    }
                    paper.dot(p.0, p.1, r, hex(0xfff6dd), 1.0);
                }
            }
            let Some(drawing) = age.checked_sub(f.stars.len() as u32 * STAR_EVERY) else { continue };
            let i = (drawing / LINK_LONG) as usize;
            if let Some(&(a, b)) = f.links.get(i) {
                let u = |k: u32| ease(k as f32 / LINK_LONG as f32);
                let (from, to) = (f.stars[a].0, f.stars[b].0);
                let long = (to.0 - from.0).hypot(to.1 - from.1).max(1.0);
                // Keep clear of the two stars.
                let gap = 8.0 / long;
                let k = drawing % LINK_LONG;
                let at = |v: f32| lerp2(from, to, lerp(gap, 1.0 - gap, v));
                capsule(paper, at(u(k)), at(u(k + 1)), 0.9, hex(0xd9b96a), 0.9);
            } else if drawing == f.links.len() as u32 * LINK_LONG {
                caption(paper, &f.name, 17, f.centre.0, f.under.min(paper.height as f32 - 40.0), hex(0xe4cd8c));
            }
        }
    }

    fn over(&self, canvas: &mut Canvas, time: f32) {
        let now = (time * RATE) as u32;
        for (n, f) in self.figures.iter().enumerate() {
            for (i, &(p, r)) in f.stars.iter().enumerate() {
                if now >= f.start + i as u32 * STAR_EVERY {
                    let fresh = 1.0 - (now - f.start - i as u32 * STAR_EVERY) as f32 / 20.0;
                    let twinkle = (0.5 + 0.5 * (time * 1.6 + (n * 7 + i) as f32).sin()).powi(3);
                    canvas.glow(p.0, p.1, r * 5.0, WHITE, twinkle * 0.45 + fresh.max(0.0));
                }
            }
        }
        // A shooting star now and then.
        let (w, h) = (canvas.width as f32, canvas.height as f32);
        let k = (time / 6.0) as i32;
        let u = time.rem_euclid(6.0) / 0.9;
        if u < 1.0 {
            let from = (hash(k, 81) * w, hash(k, 82) * h * 0.5);
            for i in 0..14 {
                let v = u - i as f32 * 0.02;
                if v > 0.0 {
                    canvas.dot(from.0 + v * 260.0, from.1 + v * 120.0, 2.0 - i as f32 * 0.12, WHITE, (1.0 - u) * (1.0 - i as f32 / 14.0));
                }
            }
        }
    }
}

pub(crate) fn star_chart_scene() -> Box<dyn Scene> {
    Show::<Chart>::boxed()
}

// ---------------------------------------------------------------- paper-quilling

const CARD: Rgb = hex(0xf2ece0);
const STRIPS: [[Rgb; 4]; 3] = [
    [hex(0xd1495b), hex(0xedae49), hex(0x30638e), hex(0x8e5aa8)],
    [hex(0xe76f51), hex(0xf4a261), hex(0x9b2948), hex(0x1d6f87)],
    [hex(0x3d5a98), hex(0x6a4c93), hex(0xc9517a), hex(0xe09f3e)],
];

/// One strip of paper, as a line to be laid down bit by bit.
struct Strip {
    points: Vec<P>,
    colour: Rgb,
    start: u32,
    frames: u32,
    wide: f32,
    laid: usize,
}

#[derive(Default)]
struct Quill {
    strips: Vec<Strip>,
}

/// A coil shaped like a drop from `base` towards `angle`.
fn drop_coil(base: P, angle: f32, long: f32, fat: f32, turns: f32) -> Vec<P> {
    let (c, s) = (angle.cos(), angle.sin());
    let n = (turns * 48.0) as usize;
    (0..=n)
        .map(|i| {
            let u = i as f32 / n as f32;
            let a = u * turns * TAU + PI;
            let shrink = 1.0 - u * 0.78;
            // Inner loops sit towards the round end.
            let middle = long * (0.5 + 0.2 * u);
            let x = middle + a.cos() * long * 0.5 * shrink;
            let pinch = (x / long).clamp(0.0, 1.0).sqrt();
            let y = a.sin() * fat * shrink * pinch * 1.15;
            (base.0 + c * x - s * y, base.1 + s * x + c * y)
        })
        .collect()
}

/// A round coil winding inwards.
fn coil(at: P, r: f32, turns: f32, from: f32, way: f32) -> Vec<P> {
    let n = (turns * 40.0) as usize;
    (0..=n)
        .map(|i| {
            let u = i as f32 / n as f32;
            let a = from + way * u * turns * TAU;
            let k = r * (1.0 - u * 0.8);
            (at.0 + a.cos() * k, at.1 + a.sin() * k)
        })
        .collect()
}

impl Quill {
    fn lay(&mut self, points: Vec<P>, colour: Rgb, start: u32, frames: u32, wide: f32) {
        self.strips.push(Strip { points, colour, start, frames: frames.max(1), wide, laid: 0 });
    }
}

impl Piece for Quill {
    const SECONDS: f32 = 36.0;

    fn ground(&self) -> Rgb {
        CARD
    }

    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice) {
        grain(paper, CARD, 0.045, 2.5);
        let (w, h) = (paper.width as f32, paper.height as f32);
        let inks = STRIPS[dice.below(STRIPS.len())];
        // Big flowers across the middle, smaller ones round them.
        let big = ((w / 330.0).round() as usize).clamp(1, 11);
        let mut blooms: Vec<(P, f32)> = Vec::new();
        for i in 0..big {
            let x = (i as f32 + 0.5) / big as f32 * w + dice.range(-25.0, 25.0);
            let y = h * 0.5 + if i % 2 == 0 { -1.0 } else { 1.0 } * dice.range(20.0, 60.0);
            let r = dice.range(100.0, 125.0).min(w * 0.38);
            blooms.push(((if big == 1 { w / 2.0 } else { x }, y), r));
        }
        for _ in 0..600 {
            let p = (dice.range(50.0, (w - 50.0).max(51.0)), dice.range(60.0, h - 60.0));
            let r = dice.range(38.0, 66.0);
            if blooms.len() < big * 4 && blooms.iter().all(|b| (b.0 .0 - p.0).hypot(b.0 .1 - p.1) > b.1 + r + 6.0) {
                blooms.push((p, r));
            }
        }
        // Green scrolls and leaves go down first, under the flowers.
        let greens = [hex(0x3f7d4e), hex(0x6a994e), hex(0x2f6f68)];
        for (n, &(c, r)) in blooms.clone().iter().enumerate() {
            for k in 0..3 {
                let a = dice.range(0.0, TAU) + k as f32 * TAU / 3.0;
                let root = (c.0 + a.cos() * r * 0.7, c.1 + a.sin() * r * 0.7);
                let start = 5 + (n as u32 * 17) % 240 + k as u32 * 14;
                if k < 2 {
                    self.lay(drop_coil(root, a, r * 0.85, r * 0.26, 3.6), greens[dice.below(3)], start, 80, 2.6);
                } else {
                    // A stem that curls at its end.
                    let way = if dice.next() > 0.5 { 1.0 } else { -1.0 };
                    let (mut p, mut h_) = (root, a);
                    let mut points = vec![p];
                    for i in 0..90 {
                        h_ += way * (0.008 + (i as f32 / 90.0).powi(3) * 0.3);
                        p = (p.0 + h_.cos() * r / 62.0, p.1 + h_.sin() * r / 62.0);
                        points.push(p);
                    }
                    self.lay(points, greens[dice.below(3)], start, 60, 2.4);
                }
            }
        }
        let count = blooms.len().max(1) as u32;
        for (n, &(c, r)) in blooms.iter().enumerate() {
            let start = 30 + n as u32 * (600 / count).min(90);
            let petals = 6 + dice.below(4);
            let first = dice.below(4);
            let turn = dice.range(0.0, TAU);
            let wide = if r > 80.0 { 3.0 } else { 2.3 };
            for i in 0..petals {
                let a = turn + i as f32 / petals as f32 * TAU;
                let base = (c.0 + a.cos() * r * 0.18, c.1 + a.sin() * r * 0.18);
                let fat = (r * PI / petals as f32 * 0.8).min(r * 0.3);
                self.lay(drop_coil(base, a, r * 0.82, fat, if r > 80.0 { 5.2 } else { 3.8 }), inks[first], start + i as u32 * 8, 110, wide);
            }
            // Little coils between the tips.
            for i in 0..petals {
                let a = turn + (i as f32 + 0.5) / petals as f32 * TAU;
                let at = (c.0 + a.cos() * r * 0.82, c.1 + a.sin() * r * 0.82);
                self.lay(coil(at, r * 0.11, 2.6, a + PI, 1.0), inks[(first + 2) % 4], start + 110 + i as u32 * 4, 30, wide * 0.8);
            }
            self.lay(coil(c, r * 0.24, 5.0, 0.0, 1.0), inks[(first + 1) % 4], start + petals as u32 * 8 + 40, 60, wide);
        }
        // Small beads of coil in the bare places.
        for i in 0..(w / 22.0) as u32 {
            let p = (dice.range(20.0, w - 20.0), dice.range(20.0, h - 20.0));
            if blooms.iter().all(|b| (b.0 .0 - p.0).hypot(b.0 .1 - p.1) > b.1 + 20.0) {
                self.lay(coil(p, dice.range(7.0, 13.0), 2.8, dice.range(0.0, TAU), 1.0), inks[dice.below(4)], 420 + (i * 13) % 400, 26, 2.0);
            }
        }
    }

    fn step(&mut self, paper: &mut Canvas, _dice: &mut Dice, frame: u32) {
        for s in &mut self.strips {
            if frame < s.start || s.laid + 1 >= s.points.len() {
                continue;
            }
            let u = ((frame - s.start) as f32 / s.frames as f32).min(1.0);
            let want = (ease(u) * (s.points.len() - 1) as f32).ceil() as usize;
            for i in s.laid..want.min(s.points.len() - 1) {
                let (a, b) = (s.points[i], s.points[i + 1]);
                // The strip stands on edge: shadow, side, then bright top.
                capsule(paper, (a.0 + 3.0, a.1 + 4.0), (b.0 + 3.0, b.1 + 4.0), s.wide * 0.9, hex(0x6b5a48), 0.2);
                capsule(paper, a, b, s.wide, s.colour.map(|v| v * 0.72), 1.0);
                capsule(paper, (a.0 - 0.7, a.1 - 1.0), (b.0 - 0.7, b.1 - 1.0), s.wide * 0.55, mix(s.colour, WHITE, 0.22), 1.0);
            }
            s.laid = want.min(s.points.len() - 1);
        }
    }

    fn over(&self, canvas: &mut Canvas, _time: f32) {
        // The quilling needle at each strip still being wound.
        let mut shown = 0;
        for s in &self.strips {
            if s.laid > 0 && s.laid + 1 < s.points.len() && shown < 6 {
                let p = s.points[s.laid];
                canvas.glow(p.0, p.1, 12.0, WHITE, 0.8);
                canvas.dot(p.0, p.1, s.wide + 0.6, mix(s.colour, WHITE, 0.5), 1.0);
                shown += 1;
            }
        }
    }
}

pub(crate) fn paper_quilling_scene() -> Box<dyn Scene> {
    Show::<Quill>::boxed()
}

// ---------------------------------------------------------------- river-meander

const PLAIN: Rgb = hex(0xefe6d2);
const BANDS: [[Rgb; 5]; 2] = [
    [hex(0xc96f4a), hex(0xe3a857), hex(0xd8c78f), hex(0x8fae8b), hex(0x5e8c8a)],
    [hex(0x9c5b72), hex(0xd4877a), hex(0xe9c58b), hex(0xa3b18a), hex(0x6d7f9c)],
];
const WATER: Rgb = hex(0x1f5f8b);

#[derive(Default)]
struct River {
    line: Vec<P>,
    wide: f32,
    bands: usize,
    steps: u32,
    size: P,
}

impl River {
    /// Each bend pushes outwards, a little downstream of where it turns most.
    fn flow(&mut self) {
        let n = self.line.len();
        if n < 8 {
            return;
        }
        let mut bend = vec![0.0f32; n];
        for i in 1..n - 1 {
            let (a, b, c) = (self.line[i - 1], self.line[i], self.line[i + 1]);
            let u = (b.0 - a.0, b.1 - a.1);
            let v = (c.0 - b.0, c.1 - b.1);
            bend[i] = (u.0 * v.1 - u.1 * v.0).atan2(u.0 * v.0 + u.1 * v.1);
        }
        let mut moved = self.line.clone();
        let mut memory = 0.0;
        let (w, h) = self.size;
        for i in 1..n - 1 {
            memory = memory * 0.82 + bend[i] * 0.18;
            let push = (memory * 2.5 - bend[i]).clamp(-0.6, 0.6);
            let (a, c) = (self.line[i - 1], self.line[i + 1]);
            let (tx, ty) = (c.0 - a.0, c.1 - a.1);
            let long = tx.hypot(ty).max(0.001);
            let p = self.line[i];
            // Slower near the edges of the map.
            let room = |y: f32| ((y - h * 0.06) / (h * 0.16)).clamp(0.0, 1.0);
            let outward = (ty / long * push, -tx / long * push);
            let ease_off = if (outward.1 < 0.0 && p.1 < h / 2.0) || (outward.1 > 0.0 && p.1 > h / 2.0) { room(p.1).min(room(h - p.1)) } else { 1.0 };
            let ends = (p.0 / 80.0).min((w - p.0) / 80.0).clamp(0.0, 1.0);
            let k = 4.2 * ease_off * ends;
            moved[i] = (p.0 + outward.0 * k + ((a.0 + c.0) / 2.0 - p.0) * 0.12, p.1 + outward.1 * k + ((a.1 + c.1) / 2.0 - p.1) * 0.12);
        }
        self.line = moved;
        self.steps += 1;
        if self.steps.is_multiple_of(3) {
            self.resample();
        }
    }

    fn resample(&mut self) {
        let mut out = vec![self.line[0]];
        let mut last = self.line[0];
        for &p in &self.line[1..] {
            let mut gap = (p.0 - last.0).hypot(p.1 - last.1);
            while gap > 7.0 && out.len() < 3000 {
                last = lerp2(last, p, 7.0 / gap);
                out.push(last);
                gap -= 7.0;
            }
        }
        if let Some(&end) = self.line.last() {
            out.push(end);
        }
        self.line = out;
    }

    /// Where the river meets itself the loop is cut off and left as a lake.
    fn cut(&mut self, paper: &mut Canvas) {
        let reach = self.wide * 2.2;
        let skip = (reach * 2.4 / 7.0) as usize;
        let mut i = 0;
        while i < self.line.len() {
            let a = self.line[i];
            let far = (i + skip..self.line.len().min(i + 400)).rev().find(|&j| {
                let b = self.line[j];
                (a.0 - b.0).abs() < reach && (a.1 - b.1).abs() < reach && (a.0 - b.0).hypot(a.1 - b.1) < reach
            });
            if let Some(j) = far {
                for pair in self.line[i..=j].windows(2) {
                    capsule(paper, pair[0], pair[1], self.wide * 0.85, hex(0x33566b), 1.0);
                }
                for pair in self.line[i..=j].windows(2) {
                    capsule(paper, pair[0], pair[1], self.wide * 0.5, hex(0x7fb2bd), 1.0);
                }
                self.line.drain(i + 1..j);
            }
            i += 1;
        }
    }

    fn band(&self, paper: &mut Canvas) {
        let k = (self.steps / 30) as usize;
        let inks = BANDS[self.bands];
        let t = k as f32 * 0.45;
        let colour = mix(inks[t as usize % 5], inks[(t as usize + 1) % 5], t.fract());
        for pair in self.line.windows(2) {
            capsule(paper, pair[0], pair[1], self.wide, colour, 0.92);
        }
        for pair in self.line.windows(2) {
            capsule(paper, pair[0], pair[1], 0.8, hex(0x4a3b2c), 0.45);
        }
    }

    fn advance(&mut self, paper: &mut Canvas) {
        self.flow();
        if self.steps.is_multiple_of(4) {
            self.cut(paper);
        }
        if self.steps.is_multiple_of(30) {
            self.band(paper);
        }
    }
}

impl Piece for River {
    const SECONDS: f32 = 45.0;

    fn ground(&self) -> Rgb {
        PLAIN
    }

    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice) {
        grain(paper, PLAIN, 0.04, 30.0);
        let (w, h) = (paper.width as f32, paper.height as f32);
        // A faint survey grid.
        let mut x = 45.0;
        while x < w {
            paper.rect(x, 0.0, 1.0, h, hex(0x8a7a60), 0.2);
            x += 90.0;
        }
        for y in (45..h as usize).step_by(90) {
            paper.rect(0.0, y as f32, w, 1.0, hex(0x8a7a60), 0.2);
        }
        self.size = (w, h);
        self.wide = 11.0;
        self.bands = dice.below(BANDS.len());
        let seed = dice.range(0.0, 500.0);
        self.line = (0..=(w / 7.0) as usize + 2)
            .map(|i| {
                let x = i as f32 * 7.0 - 7.0;
                let swell = (noise(x / 90.0 + seed, seed) - 0.5) * 110.0 + (noise(x / 35.0, seed + 9.0) - 0.5) * 24.0;
                (x, h / 2.0 + swell)
            })
            .collect();
        // The river has a past before the picture opens.
        for _ in 0..60 {
            self.advance(paper);
        }
    }

    fn step(&mut self, paper: &mut Canvas, _dice: &mut Dice, frame: u32) {
        self.advance(paper);
        // Hurry through the early years, a little in each frame.
        if frame <= 90 {
            self.advance(paper);
            self.advance(paper);
        }
    }

    fn over(&self, canvas: &mut Canvas, time: f32) {
        // Every other point is near enough, and twice as quick.
        let mut course: Vec<P> = self.line.iter().step_by(2).copied().collect();
        course.extend(self.line.last());
        for pair in course.windows(2) {
            capsule(canvas, pair[0], pair[1], self.wide + 1.8, hex(0x16364d), 1.0);
        }
        for pair in course.windows(2) {
            capsule(canvas, pair[0], pair[1], self.wide - 0.6, WATER, 1.0);
        }
        // Glints carried downstream.
        let n = self.line.len();
        for k in 0..n / 9 {
            let at = (k as f32 * 9.0 + time * 9.0).rem_euclid((n - 1).max(1) as f32);
            let i = (at as usize).min(n.saturating_sub(2));
            let off = (hash(k as i32, 91) - 0.5) * self.wide;
            let p = lerp2(self.line[i], self.line[i + 1], at.fract());
            let q = lerp2(self.line[i], self.line[i + 1], (at.fract() + 0.7).min(1.0));
            capsule(canvas, (p.0, p.1 + off), (q.0, q.1 + off), 1.1, hex(0xbfe4ee), 0.8);
        }
    }
}

pub(crate) fn river_meander_scene() -> Box<dyn Scene> {
    Show::<River>::boxed()
}
