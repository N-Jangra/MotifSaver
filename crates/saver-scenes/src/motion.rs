//! The abstract scenes: balls, pendulums and lines.

use crate::anim::{size, sky};
use crate::art::Backdrop;
use crate::draw::{fold, rainbow, Rgb};
use crate::{hash, pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;
use std::collections::VecDeque;
use std::f32::consts::{PI, TAU};

fn night(canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.05, 0.03, 0.11], [0.0, 0.01, 0.04]);
}

/// Seconds since the last frame, never a leap after a stall.
fn step(last: &mut Option<f32>, time: f32) -> f32 {
    let passed = time - last.replace(time).unwrap_or(time);
    passed.clamp(0.0, 0.1)
}

fn ball(canvas: &mut Canvas, x: f32, y: f32, radius: f32, colour: Rgb) {
    canvas.sphere(x, y, radius, colour, (-1.0, -1.0));
}

#[derive(Clone, Copy)]
struct Body {
    at: (f32, f32),
    before: (f32, f32),
    radius: f32,
    hue: f32,
}

/// Balls dropping until the screen is full, then falling out through the floor.
#[derive(Default)]
pub(crate) struct BallPit {
    balls: Vec<Body>,
    made: i32,
    size: (u32, u32),
    last: Option<f32>,
    due: f32,
    /// How long it has been full.
    full: f32,
    open: bool,
}

impl BallPit {
    fn tick(&mut self, width: f32, height: f32, dt: f32) {
        let base = width.min(height) / 24.0;
        // Enough to cover most of the screen.
        let room = (width * height * 0.9 / (PI * base * base * 1.04)) as usize;
        if !self.open && self.balls.len() < room {
            self.due += dt * room as f32 / 22.0;
            while self.due >= 1.0 {
                self.due -= 1.0;
                self.made += 1;
                let radius = base * (0.75 + 0.55 * hash(self.made, 1));
                let at = (radius + (width - radius * 2.0).max(0.0) * hash(self.made, 2), -radius);
                let push = (hash(self.made, 3) - 0.5) * 3.0;
                self.balls.push(Body { at, before: (at.0 - push, at.1), radius, hue: hash(self.made, 4) });
            }
        } else if !self.open {
            self.full += dt;
            self.open = self.full > 5.0;
        }

        const PARTS: usize = 4;
        let part = dt / PARTS as f32;
        for _ in 0..PARTS {
            for b in &mut self.balls {
                let speed = ((b.at.0 - b.before.0) * 0.998, (b.at.1 - b.before.1) * 0.998);
                b.before = b.at;
                b.at.0 += speed.0;
                b.at.1 += speed.1 + height * 1.6 * part * part;
            }
            for i in 1..self.balls.len() {
                let (done, rest) = self.balls.split_at_mut(i);
                let a = &mut rest[0];
                for b in done {
                    let (dx, dy) = (a.at.0 - b.at.0, a.at.1 - b.at.1);
                    let near = a.radius + b.radius;
                    let apart = dx * dx + dy * dy;
                    if apart < near * near && apart > 0.0001 {
                        let apart = apart.sqrt();
                        let push = (near - apart) / apart * 0.42;
                        a.at.0 += dx * push;
                        a.at.1 += dy * push;
                        b.at.0 -= dx * push;
                        b.at.1 -= dy * push;
                    }
                }
            }
            let open = self.open;
            for b in &mut self.balls {
                let right = (width - b.radius).max(b.radius);
                if b.at.0 < b.radius || b.at.0 > right {
                    let speed = b.at.0 - b.before.0;
                    b.at.0 = b.at.0.clamp(b.radius, right);
                    b.before.0 = b.at.0 + speed * 0.5;
                }
                let floor = height - b.radius;
                if !open && b.at.1 > floor {
                    let speed = b.at.1 - b.before.1;
                    b.at.1 = floor;
                    b.before.1 = floor + speed * 0.4;
                }
            }
        }
        self.balls.retain(|b| b.at.1 < height + b.radius * 2.0);
        if self.open && self.balls.is_empty() {
            (self.open, self.full) = (false, 0.0);
        }
    }
}

impl Scene for BallPit {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        if self.size != (canvas.width, canvas.height) {
            *self = Self { size: (canvas.width, canvas.height), ..Self::default() };
        }
        let (w, h) = size(canvas);
        let dt = step(&mut self.last, time);
        self.tick(w, h, dt);
        canvas.clear([0.02, 0.02, 0.07]);
        for b in &self.balls {
            ball(canvas, b.at.0, b.at.1, b.radius, rainbow(b.hue));
        }
    }
}

#[derive(Clone, Copy)]
struct Cell {
    at: (f32, f32),
    heading: f32,
    radius: f32,
    hue: f32,
    /// Seconds before it can split again.
    rest: f32,
}

/// One big ball that becomes two at each wall, until there is a crowd.
#[derive(Default)]
pub(crate) struct Split {
    cells: Vec<Cell>,
    size: (u32, u32),
    last: Option<f32>,
    round: i32,
    crowded: f32,
}

impl Scene for Split {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let (w, h) = size(canvas);
        let unit = w.min(h);
        let smallest = unit * 0.028;
        if self.size != (canvas.width, canvas.height) || self.cells.is_empty() || self.crowded > 9.0 {
            self.size = (canvas.width, canvas.height);
            self.round += 1;
            self.crowded = 0.0;
            self.cells = vec![Cell {
                at: (w / 2.0, h / 2.0),
                heading: hash(self.round, 7) * TAU,
                radius: unit * 0.17,
                hue: hash(self.round, 8),
                rest: 0.0,
            }];
            canvas.clear([0.0; 3]);
        }
        let dt = step(&mut self.last, time);
        if self.cells.iter().all(|c| c.radius * 0.707 < smallest) {
            self.crowded += dt;
        }
        let mut born = Vec::new();
        for c in &mut self.cells {
            c.rest -= dt;
            let (mut vx, mut vy) = (c.heading.cos(), c.heading.sin());
            c.at.0 += vx * unit * 0.42 * dt;
            c.at.1 += vy * unit * 0.42 * dt;
            let mut hit = false;
            for (place, speed, room) in [(&mut c.at.0, &mut vx, w), (&mut c.at.1, &mut vy, h)] {
                let far = (room - c.radius).max(c.radius);
                if (*place < c.radius && *speed < 0.0) || (*place > far && *speed > 0.0) {
                    *speed = -*speed;
                    hit = true;
                }
                *place = place.clamp(c.radius, far);
            }
            c.heading = vy.atan2(vx);
            if hit && c.rest <= 0.0 && c.radius * 0.707 >= smallest {
                c.radius *= 0.707;
                c.rest = 0.5;
                born.push(Cell { heading: c.heading + 0.5, hue: c.hue + 0.09, ..*c });
                c.heading -= 0.5;
                c.hue -= 0.04;
            }
        }
        self.cells.extend(born);
        canvas.darken(0.8);
        for c in &self.cells {
            canvas.glow(c.at.0, c.at.1, c.radius * 1.7, rainbow(c.hue), 0.25);
            ball(canvas, c.at.0, c.at.1, c.radius, rainbow(c.hue));
        }
    }
}

/// Angles and turning speeds of three equal weights on equal rods.
type Swing = [f32; 6];

fn swing_rate(s: Swing) -> Swing {
    let (angle, speed) = (&s[..3], &s[3..]);
    // The equations of motion, as a 3 by 3 system for the accelerations.
    let mut rows = [[0.0f32; 4]; 3];
    for i in 0..3 {
        rows[i][3] = -((3 - i) as f32) * 9.8 * angle[i].sin();
        for j in 0..3 {
            let weight = (3 - i.max(j)) as f32;
            rows[i][j] = weight * (angle[i] - angle[j]).cos();
            rows[i][3] -= weight * (angle[i] - angle[j]).sin() * speed[j] * speed[j];
        }
    }
    for column in 0..3 {
        for row in column + 1..3 {
            let factor = rows[row][column] / rows[column][column];
            for k in column..4 {
                rows[row][k] -= factor * rows[column][k];
            }
        }
    }
    let mut turn = [0.0f32; 3];
    for i in (0..3).rev() {
        let known: f32 = (i + 1..3).map(|j| rows[i][j] * turn[j]).sum();
        turn[i] = (rows[i][3] - known) / rows[i][i];
    }
    [speed[0], speed[1], speed[2], turn[0], turn[1], turn[2]]
}

fn swing_on(s: Swing, dt: f32) -> Swing {
    let along = |k: Swing, by: f32| std::array::from_fn(|i| s[i] + k[i] * by);
    let a = swing_rate(s);
    let b = swing_rate(along(a, dt / 2.0));
    let c = swing_rate(along(b, dt / 2.0));
    let d = swing_rate(along(c, dt));
    std::array::from_fn(|i| s[i] + dt / 6.0 * (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i]))
}

/// Three weights on three rods, swinging without ever repeating.
#[derive(Default)]
pub(crate) struct TriplePendulum {
    state: Swing,
    trail: VecDeque<(f32, f32)>,
    last: Option<f32>,
    age: f32,
    round: i32,
}

impl Scene for TriplePendulum {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.trail.clear();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        if self.round == 0 || self.age > 80.0 {
            self.round += 1;
            self.age = 0.0;
            self.state = [0.0; 6];
            for i in 0..3 {
                self.state[i] = 1.9 + hash(self.round, i as i32) * 1.2;
            }
            self.trail.clear();
        }
        let dt = step(&mut self.last, time);
        self.age += dt;
        let (w, h) = size(canvas);
        let rod = w.min(h) * 0.155;
        let pivot = (w / 2.0, h / 2.0);
        let places = |s: &Swing| {
            let mut at = pivot;
            std::array::from_fn::<_, 3, _>(|i| {
                at = (at.0 + s[i].sin() * rod, at.1 + s[i].cos() * rod);
                at
            })
        };
        let parts = (dt * 480.0).ceil() as usize;
        for part in 0..parts {
            self.state = swing_on(self.state, dt / parts as f32);
            if part % 4 == 0 {
                self.trail.push_back(places(&self.state)[2]);
            }
        }
        while self.trail.len() > 500 {
            self.trail.pop_front();
        }
        canvas.clear([0.02, 0.01, 0.06]);
        let many = self.trail.len().max(1) as f32;
        for (i, pair) in self.trail.iter().zip(self.trail.iter().skip(1)).enumerate() {
            let fresh = i as f32 / many;
            canvas.line(*pair.0, *pair.1, 0.5 + fresh * 1.8, rainbow(fresh * 0.7 + time * 0.04), fresh);
        }
        let joints = places(&self.state);
        let mut from = pivot;
        for at in joints {
            canvas.line(from, at, 2.2, [0.75, 0.78, 0.92], 0.9);
            from = at;
        }
        canvas.dot(pivot.0, pivot.1, 6.0, [0.8, 0.8, 0.9], 1.0);
        for (i, at) in joints.iter().enumerate() {
            ball(canvas, at.0, at.1, rod * 0.13, rainbow(0.55 + i as f32 * 0.2));
        }
    }
}

/// Short lines drifting along an invisible, slowly changing current.
#[derive(Default)]
pub(crate) struct FlowLines {
    points: Vec<(f32, f32, i32)>,
    size: (u32, u32),
    last: Option<f32>,
    born: i32,
}

impl Scene for FlowLines {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let (w, h) = size(canvas);
        if self.size != (canvas.width, canvas.height) {
            self.size = (canvas.width, canvas.height);
            self.points.clear();
            canvas.clear([0.0; 3]);
        }
        let dt = step(&mut self.last, time);
        let place = |n: i32| (hash(n, 11) * w, hash(n, 12) * h);
        while self.points.len() < (w * h / 700.0) as usize {
            self.born += 1;
            let at = place(self.born);
            self.points.push((at.0, at.1, (hash(self.born, 13) * 200.0) as i32));
        }
        canvas.darken(0.955);
        for p in &mut self.points {
            let angle = ((p.0 / h * 4.1 + time * 0.11).sin() + (p.1 / h * 5.3 - time * 0.07).cos()) * PI;
            let to = (p.0 + angle.cos() * h * 0.14 * dt, p.1 + angle.sin() * h * 0.14 * dt);
            canvas.line((p.0, p.1), to, 0.7, rainbow(angle / TAU * 0.5 + p.0 / w * 0.5), 0.8);
            (p.0, p.1) = to;
            p.2 -= 1;
            if p.2 < 0 || p.0 < 0.0 || p.1 < 0.0 || p.0 > w || p.1 > h {
                self.born += 1;
                let at = place(self.born);
                *p = (at.0, at.1, 120 + (hash(self.born, 13) * 180.0) as i32);
            }
        }
    }
}

/// Balls crossing the screen, lighting the edge wherever they strike it.
pub(crate) fn ricochet(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    let radius = w.min(h) * 0.035;
    let (room_x, room_y) = ((w - radius * 2.0).max(1.0), (h - radius * 2.0).max(1.0));
    for i in 0..9 {
        let colour = rainbow(i as f32 / 9.0);
        let speed = (h * (0.27 + 0.2 * hash(i, 1)), h * (0.21 + 0.22 * hash(i, 2)));
        let gone = |t: f32| (hash(i, 3) * room_x * 2.0 + speed.0 * t, hash(i, 4) * room_y * 2.0 + speed.1 * t);
        let at = |t: f32| (radius + fold(gone(t).0, room_x), radius + fold(gone(t).1, room_y));
        for k in (1..24).rev() {
            let past = at(time - k as f32 * 0.022);
            let fresh = 1.0 - k as f32 / 24.0;
            canvas.dot(past.0, past.1, radius * fresh, colour, fresh * 0.35);
        }
        let now = at(time);
        let (gx, gy) = gone(time);
        // Time since the last strike on a side wall, and on top or bottom.
        let (since_x, since_y) = (gx.rem_euclid(room_x) / speed.0, gy.rem_euclid(room_y) / speed.1);
        if since_x < 0.45 {
            let edge = if now.0 < w / 2.0 { 0.0 } else { w };
            canvas.glow(edge, now.1, radius * 6.0, colour, 1.0 - since_x / 0.45);
        }
        if since_y < 0.45 {
            let edge = if now.1 < h / 2.0 { 0.0 } else { h };
            canvas.glow(now.0, edge, radius * 6.0, colour, 1.0 - since_y / 0.45);
        }
        ball(canvas, now.0, now.1, radius, colour);
    }
}

/// Newton's cradle: two weights leave one side as two arrive at the other.
pub(crate) fn cradle(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    let radius = (w / 16.0).min(h * 0.07);
    let long = h * 0.55;
    let top = h * 0.14;
    canvas.rect(w / 2.0 - radius * 8.0, top - 10.0, radius * 16.0, 10.0, [0.45, 0.45, 0.62], 1.0);
    let swing = (time * 2.6).sin();
    // One, two or three at a time, changing while the row is at rest.
    let moving = 1 + ((time * 2.6 / TAU) as i32 / 4) % 3;
    for i in 0..5 {
        let lifted = (swing > 0.0 && i >= 5 - moving) || (swing < 0.0 && i < moving);
        let angle = if lifted { swing * 0.75 } else { 0.0 };
        let from = (w / 2.0 + (i - 2) as f32 * radius * 2.0, top);
        let to = (from.0 + angle.sin() * long, from.1 + angle.cos() * long);
        canvas.line(from, to, 1.0, [0.7, 0.72, 0.9], 0.8);
        canvas.glow(to.0, to.1, radius * 2.0, rainbow(i as f32 / 5.0), 0.3);
        ball(canvas, to.0, to.1, radius - 0.5, rainbow(i as f32 / 5.0));
    }
}

/// Two bouncing bands of lines, each followed by its own echoes.
pub(crate) fn ribbons(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0, 0.0, 0.02]);
    let (w, h) = size(canvas);
    for band in 0..2 {
        for echo in (0..28).rev() {
            let t = time - echo as f32 * 0.09;
            let corner = |i: i32| {
                let n = band * 10 + i;
                (
                    fold(hash(n, 1) * w * 2.0 + t * h * (0.13 + 0.17 * hash(n, 2)), w),
                    fold(hash(n, 3) * h * 2.0 + t * h * (0.11 + 0.19 * hash(n, 4)), h),
                )
            };
            let colour = rainbow(band as f32 * 0.5 + time * 0.05 + echo as f32 * 0.008);
            for i in 0..4 {
                canvas.line(corner(i), corner((i + 1) % 4), 0.8, colour, 1.0 - echo as f32 / 30.0);
            }
        }
    }
}

/// Straight threads between points on a circle, which together draw curves.
pub(crate) fn string_art(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    let radius = w.min(h) * 0.47;
    const PEGS: i32 = 180;
    let factor = 2.0 + time * 0.09;
    let peg = |n: f32| {
        let angle = n / PEGS as f32 * TAU + time * 0.05;
        (w / 2.0 + angle.cos() * radius, h / 2.0 + angle.sin() * radius)
    };
    for i in 0..PEGS {
        let colour = rainbow(i as f32 / PEGS as f32 + time * 0.03);
        canvas.line(peg(i as f32), peg(i as f32 * factor), 0.5, colour, 0.55);
        let at = peg(i as f32);
        canvas.dot(at.0, at.1, 2.0, colour, 1.0);
    }
}

/// Squares inside squares, each turned a little further than the last.
pub(crate) fn squares(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.01, 0.0, 0.04]);
    let (w, h) = size(canvas);
    let widest = w.hypot(h) / 2.0;
    let twist = (time * 0.17).sin() * 0.19;
    for i in (0..36).rev() {
        // One number for size, turn and colour, so that nothing jumps when a
        // new square takes the outermost place.
        let k = i as f32 - (time * 0.8).fract();
        let out = widest * 0.91f32.powf(k);
        let angle = k * twist + time * 0.13;
        let corner = |c: i32| {
            let a = angle + c as f32 * TAU / 4.0;
            (w / 2.0 + a.cos() * out, h / 2.0 + a.sin() * out)
        };
        let colour = rainbow(k * 0.035 - time * 0.028);
        for c in 0..4 {
            canvas.line(corner(c), corner(c + 1), 1.4, colour, 0.9);
        }
    }
}

/// Spinning outlines of triangles, squares and more, bouncing about.
pub(crate) fn polygons(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    let unit = w.min(h);
    for i in 0..11 {
        let radius = unit * (0.05 + 0.07 * hash(i, 5));
        let sides = 3 + i % 5;
        let colour = rainbow(i as f32 / 11.0 + time * 0.02);
        for echo in (0..6).rev() {
            let t = time - echo as f32 * 0.11;
            let x = radius + fold(hash(i, 1) * w * 2.0 + t * h * (0.07 + 0.13 * hash(i, 2)), w - radius * 2.0);
            let y = radius + fold(hash(i, 3) * h * 2.0 + t * h * (0.06 + 0.12 * hash(i, 4)), h - radius * 2.0);
            let turn = t * (hash(i, 6) - 0.5) * 3.0;
            let corner = |c: i32| {
                let a = turn + c as f32 * TAU / sides as f32;
                (x + a.cos() * radius, y + a.sin() * radius)
            };
            for c in 0..sides {
                canvas.line(corner(c), corner(c + 1), 1.6, colour, 1.0 - echo as f32 / 6.5);
            }
        }
    }
}

/// A net of lines that bulges as unseen weights pass under it.
pub(crate) fn warp_grid(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    let gap = h / 14.0;
    let (across, down) = ((w / gap) as i32 + 2, 16);
    let wells: [(f32, f32); 3] = std::array::from_fn(|i| {
        let k = i as f32;
        (w * (0.5 + 0.38 * (time * (0.31 + 0.07 * k) + k * 2.0).sin()), h * (0.5 + 0.38 * (time * (0.23 + 0.09 * k) + k).cos()))
    });
    let node = |i: i32, j: i32| {
        let (mut x, mut y) = (i as f32 * gap, j as f32 * gap);
        for well in wells {
            let (dx, dy) = (well.0 - x, well.1 - y);
            let pull = 0.75 * (-(dx * dx + dy * dy) / (h * h * 0.035)).exp();
            x += dx * pull;
            y += dy * pull;
        }
        (x, y)
    };
    for j in 0..down {
        for i in 0..across {
            let colour = rainbow((i + j) as f32 * 0.02 + time * 0.04);
            canvas.line(node(i, j), node(i + 1, j), 0.8, colour, 0.8);
            canvas.line(node(i, j), node(i, j + 1), 0.8, colour, 0.8);
        }
    }
}

/// Two sets of rings sliding over each other.
pub(crate) fn moire(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let aspect = canvas.width as f32 / canvas.height as f32;
    let centre = |k: f32| (aspect * (0.5 + 0.27 * (time * 0.37 + k).sin()), 0.5 + 0.27 * (time * 0.29 + k * 1.7).cos());
    let (a, b) = (centre(0.0), centre(3.0));
    canvas.paint(|x, y| {
        let x = x * aspect;
        let ring = |c: (f32, f32)| ((x - c.0).hypot(y - c.1) * 150.0 - time * 3.0).sin();
        let light = ring(a) * ring(b) * 0.5 + 0.5;
        rainbow(x * 0.2 + time * 0.03).map(|v| v * light * light)
    });
}

/// A spiral arm of dots that winds and unwinds.
pub(crate) fn spiral(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    for arm in 0..5 {
        for i in 0..70 {
            let out = i as f32 / 70.0;
            let angle = arm as f32 * TAU / 5.0 + out * (time * 0.21).sin() * 7.0 + time * 0.3;
            let reach = out * h * 0.48;
            let colour = rainbow(arm as f32 / 5.0 + out * 0.3);
            canvas.dot(w / 2.0 + angle.cos() * reach, h / 2.0 + angle.sin() * reach, 2.0 + out * 9.0, colour, 1.0);
        }
    }
}

/// Beams turning about the middle, with pulses running outwards.
pub(crate) fn starburst(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    let (cx, cy) = (w / 2.0, h / 2.0);
    for i in 0..48 {
        let angle = i as f32 / 48.0 * TAU + time * 0.11;
        let long = h * (0.3 + 0.19 * (time * 1.3 + i as f32 * 0.79).sin());
        let at = |r: f32| (cx + angle.cos() * r, cy + angle.sin() * r);
        let colour = rainbow(i as f32 / 48.0 + time * 0.05);
        canvas.line(at(h * 0.07), at(long), 1.1, colour, 0.75);
        let pulse = at(h * 0.07 + (time * 0.45 + hash(i, 2)).fract() * (long - h * 0.07));
        canvas.glow(pulse.0, pulse.1, 14.0, colour, 1.0);
        let end = at(long);
        canvas.dot(end.0, end.1, 4.0, colour, 1.0);
    }
}

/// Ribbons of light plaiting across the screen.
pub(crate) fn weave(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    for strand in 0..7 {
        let k = strand as f32;
        let at = |step: i32| {
            let x = step as f32 / 120.0;
            let wave = (x * 7.0 + time * 0.9 + k * TAU / 7.0).sin() * 0.27 + (x * 3.0 - time * 0.5 + k).sin() * 0.14;
            (x * w, h * (0.5 + wave))
        };
        let colour = rainbow(k / 7.0 + time * 0.03);
        for step in 0..120 {
            canvas.line(at(step), at(step + 1), 2.6, colour, 0.8);
        }
    }
}

/// Planets on tilted paths around a bright middle, each leaving a tail.
pub(crate) fn orbits(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    let (cx, cy) = (w / 2.0, h / 2.0);
    canvas.glow(cx, cy, h * 0.13, [1.0, 0.8, 0.4], 1.0);
    for i in 0..9 {
        let k = i as f32;
        let (long, short) = (h * (0.1 + 0.047 * k), h * (0.05 + 0.024 * k));
        let tilt = k * 0.7 + time * 0.04;
        let speed = 1.9 / (1.0 + k * 0.45);
        let at = |t: f32| {
            let (x, y) = ((t * speed + k * 2.4).cos() * long, (t * speed + k * 2.4).sin() * short);
            (cx + x * tilt.cos() - y * tilt.sin(), cy + x * tilt.sin() + y * tilt.cos())
        };
        let colour = rainbow(k / 9.0);
        for tail in (0..30).rev() {
            let fresh = 1.0 - tail as f32 / 30.0;
            canvas.line(at(time - (tail + 1) as f32 * 0.06), at(time - tail as f32 * 0.06), 1.0 + fresh, colour, fresh * 0.8);
        }
        let now = at(time);
        ball(canvas, now.0, now.1, h * 0.012 + k, colour);
    }
}

/// Long bending creatures wandering about.
pub(crate) fn worms(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    for i in 0..7 {
        let k = i as f32;
        for part in (0..45).rev() {
            let t = time - part as f32 * 0.055;
            let x = w * (0.5 + 0.34 * (t * (0.29 + 0.05 * k) + k * 2.0).sin() + 0.12 * (t * 1.3 + k).sin());
            let y = h * (0.5 + 0.32 * (t * (0.37 + 0.03 * k) + k).cos() + 0.13 * (t * 1.1 + k * 3.0).cos());
            let thick = h * 0.022 * (1.0 - part as f32 / 55.0);
            let shade = 1.0 - part as f32 / 80.0;
            canvas.dot(x, y, thick, rainbow(k / 7.0 + part as f32 * 0.006).map(|v| v * shade), 1.0);
        }
    }
}

/// Columns of lit blocks jumping as if to music.
pub(crate) fn equalizer(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.01, 0.01, 0.03]);
    let (w, h) = size(canvas);
    let columns = ((w / h * 22.0) as i32).max(8);
    let wide = w / columns as f32;
    let cell = h / 30.0;
    for i in 0..columns {
        let k = i as f32;
        let beat = (time * 3.1 + k * 0.55).sin() * 0.5 + (time * 5.3 - k * 0.21).sin() * 0.3 + (time * 1.7 + hash(i, 3) * TAU).sin() * 0.3;
        let lit = (14.0 + beat * 13.0).clamp(1.0, 29.0) as i32;
        for row in 0..lit {
            let colour = rainbow(0.34 - row as f32 / 30.0 * 0.34);
            canvas.rect(k * wide + 2.0, h - (row + 1) as f32 * cell + 2.0, wide - 4.0, cell - 3.0, colour, 1.0);
        }
    }
}

/// Balls dropping through pegs and piling into a bell shape.
pub(crate) fn peg_board(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back);
    let (w, h) = size(canvas);
    const ROWS: i32 = 10;
    const BALLS: i32 = 170;
    const EVERY: f32 = 0.16;
    const FALL: f32 = 0.2;
    let gap = (h * 0.052).min(w / 13.0);
    let top = h * 0.08;
    let size = gap * 0.17;
    for row in 0..ROWS {
        for peg in 0..=row {
            canvas.dot(w / 2.0 + (peg as f32 - row as f32 / 2.0) * gap, top + row as f32 * gap, 3.5, [0.7, 0.72, 0.9], 1.0);
        }
    }
    let round = BALLS as f32 * EVERY + 8.0;
    let (turn, time) = ((time / round) as i32, time.rem_euclid(round));
    let mut stacked = [0i32; ROWS as usize + 1];
    let below = top + ROWS as f32 * gap;
    for n in 0..BALLS {
        let age = time - n as f32 * EVERY;
        if age < 0.0 {
            break;
        }
        let rights = |upto: i32| (0..upto).filter(|&r| hash(n * 31 + turn * 997, r) < 0.5).count() as i32;
        let along = age / FALL;
        let row = along as i32;
        let colour = rainbow(n as f32 / BALLS as f32);
        let bin = rights(ROWS) as usize;
        let place = |r: i32| w / 2.0 + (rights(r) as f32 - r as f32 / 2.0) * gap;
        if row < ROWS {
            // A hop from one peg to the next.
            let part = along.fract();
            let x = place(row) + (place(row + 1) - place(row)) * part;
            let y = top - gap + (row as f32 + part * part) * gap;
            ball(canvas, x, y, size * 1.3, colour);
        } else {
            // Stacked five to a layer in its bin.
            let at = stacked[bin];
            stacked[bin] += 1;
            let rest = h - size - 2.0 - (at / 5) as f32 * size * 2.0;
            let fallen = below + (age - ROWS as f32 * FALL) * h * 1.3;
            ball(canvas, place(ROWS) + (at % 5 - 2) as f32 * size * 1.9, fallen.min(rest), size, colour);
        }
    }
}

/// Bars being put in order, one swap at a time, then shuffled again.
#[derive(Default)]
pub(crate) struct SortBars {
    bars: Vec<u32>,
    at: usize,
    end: usize,
    swapped: bool,
    owed: f32,
    rest: f32,
    round: i32,
    last: Option<f32>,
}

impl Scene for SortBars {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let dt = step(&mut self.last, time);
        if self.bars.is_empty() || self.rest > 3.0 {
            self.round += 1;
            self.bars = (1..=64).collect();
            for i in (1..self.bars.len()).rev() {
                let j = (hash(i as i32, self.round) * i as f32) as usize;
                self.bars.swap(i, j);
            }
            (self.at, self.end, self.swapped, self.rest) = (0, self.bars.len() - 1, false, 0.0);
        }
        self.owed += dt * 110.0;
        while self.owed >= 1.0 && self.end > 0 {
            self.owed -= 1.0;
            if self.bars[self.at] > self.bars[self.at + 1] {
                self.bars.swap(self.at, self.at + 1);
                self.swapped = true;
            }
            self.at += 1;
            if self.at >= self.end {
                self.end = if self.swapped { self.end - 1 } else { 0 };
                (self.at, self.swapped) = (0, false);
            }
        }
        if self.end == 0 {
            self.rest += dt;
        }
        canvas.clear([0.02, 0.01, 0.05]);
        let (w, h) = size(canvas);
        let wide = w / self.bars.len() as f32;
        for (i, &v) in self.bars.iter().enumerate() {
            let tall = v as f32 / 64.0 * h * 0.9;
            let marked = self.end > 0 && (i == self.at || i == self.at + 1);
            let colour = if marked { [1.0; 3] } else { rainbow(v as f32 / 80.0) };
            canvas.rect(i as f32 * wide + 1.0, h - tall, wide - 2.0, tall, colour, 1.0);
        }
    }
}
