//! Games that play themselves.

use crate::draw::{fold, font, rainbow, text, Mask};
use crate::{hash, pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;
use std::collections::VecDeque;

/// Fixed steps up to `time`, without catching up after a stall.
pub(crate) fn steps(done: &mut f32, time: f32, per_second: f32) -> u32 {
    *done = done.max(time - 0.5);
    let mut count = 0;
    while *done <= time {
        *done += 1.0 / per_second;
        count += 1;
    }
    count
}

const WIN: u32 = 11;

#[derive(Default)]
pub struct Pong {
    size: (f32, f32),
    ball: (f32, f32),
    velocity: (f32, f32),
    paddles: [f32; 2],
    /// Where each player is heading.
    aims: [f32; 2],
    score: [u32; 2],
    shown: Option<[Mask; 2]>,
    banner: Option<Mask>,
    trail: VecDeque<(f32, f32)>,
    /// Seconds left before the ball moves.
    wait: f32,
    serves: i32,
    hits: i32,
    done: f32,
}

impl Pong {
    /// Paddle height, ball radius, and the top and bottom walls.
    fn court(&self) -> (f32, f32, f32, f32) {
        let h = self.size.1;
        (h * 0.17, h * 0.014, h * 0.03, h * 0.97)
    }

    fn face(&self, side: usize) -> f32 {
        self.size.0 * if side == 0 { 0.05 } else { 0.95 }
    }

    /// Decides where the player the ball is heading for should stand.
    fn think(&mut self) {
        let side = usize::from(self.velocity.0 > 0.0);
        let (paddle, radius, top, bottom) = self.court();
        let seconds = (self.face(side) - self.ball.0) / self.velocity.0;
        let room = bottom - top - radius * 2.0;
        let lands = top + radius + fold(self.ball.1 - top - radius + self.velocity.1 * seconds, room);
        // Off the middle to angle the return, and now and then too far off to reach it.
        self.hits += 1;
        self.aims[side] = lands + (hash(self.hits, 9) - 0.5) * paddle * 1.3;
        self.aims[1 - side] = self.size.1 / 2.0;
    }

    fn serve(&mut self) {
        self.serves += 1;
        let (w, h) = self.size;
        let side = if self.serves % 2 == 0 { 1.0 } else { -1.0 };
        self.ball = (w / 2.0, h * (0.3 + 0.4 * hash(self.serves, 1)));
        self.velocity = (w * 0.42 * side, h * (hash(self.serves, 2) - 0.5) * 0.9);
        self.trail.clear();
        self.wait = 0.8;
        self.think();
    }

    fn step(&mut self, seconds: f32) {
        let (w, h) = self.size;
        let (paddle, radius, top, bottom) = self.court();
        let reach = h * 0.95 * seconds;
        for (at, aim) in self.paddles.iter_mut().zip(self.aims) {
            *at = (*at + (aim - *at).clamp(-reach, reach)).clamp(top + paddle / 2.0, bottom - paddle / 2.0);
        }
        if self.wait > 0.0 {
            self.wait -= seconds;
            if self.wait <= 0.0 && self.banner.take().is_some() {
                self.score = [0; 2];
                self.shown = None;
            }
            return;
        }
        self.ball.0 += self.velocity.0 * seconds;
        self.ball.1 += self.velocity.1 * seconds;
        if self.ball.1 < top + radius {
            self.ball.1 = top + radius;
            self.velocity.1 = self.velocity.1.abs();
        } else if self.ball.1 > bottom - radius {
            self.ball.1 = bottom - radius;
            self.velocity.1 = -self.velocity.1.abs();
        }
        let side = usize::from(self.velocity.0 > 0.0);
        let face = self.face(side);
        let toward = if side == 0 { -1.0 } else { 1.0 };
        // Only as the ball crosses the face, never from behind it.
        let gap = (face - self.ball.0) * toward - radius;
        let off = self.ball.1 - self.paddles[side];
        if gap <= 0.0 && gap > -radius * 2.0 && off.abs() < paddle / 2.0 + radius {
            let speed = (self.velocity.0.hypot(self.velocity.1) * 1.05).min(w * 0.95);
            let angle = (off / (paddle / 2.0 + radius)) * 0.9;
            self.ball.0 = face - toward * radius;
            self.velocity = (-toward * speed * angle.cos(), speed * angle.sin());
            self.think();
        }
        if self.ball.0 < -radius || self.ball.0 > w + radius {
            let scorer = usize::from(self.ball.0 < 0.0);
            self.score[scorer] += 1;
            self.shown = None;
            self.serve();
            if self.score[scorer] >= WIN {
                let name = if scorer == 0 { "Left wins" } else { "Right wins" };
                self.banner = font().map(|f| text(f, name, h * 0.12));
                self.wait = 3.0;
            }
        }
    }
}

impl Scene for Pong {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.size = (canvas.width as f32, canvas.height as f32);
        self.paddles = [self.size.1 / 2.0; 2];
        self.shown = None;
        self.serve();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        for _ in 0..steps(&mut self.done, time, 240.0) {
            self.step(1.0 / 240.0);
        }
        self.trail.push_front(self.ball);
        self.trail.truncate(12);
        let (w, h) = self.size;
        let (paddle, radius, top, bottom) = self.court();
        canvas.clear([0.01, 0.02, 0.05]);
        for y in [top - 4.0, bottom] {
            canvas.rect(0.0, y, w, 4.0, [0.35, 0.45, 0.65], 1.0);
        }
        for dash in 0..15 {
            let y = top + (dash as f32 + 0.25) * (bottom - top) / 15.0;
            canvas.rect(w / 2.0 - 3.0, y, 6.0, (bottom - top) / 30.0, [0.3, 0.38, 0.55], 1.0);
        }
        if self.shown.is_none() {
            self.shown = font().map(|f| self.score.map(|s| text(f, &s.to_string(), h * 0.2)));
        }
        if let Some(score) = &self.shown {
            for (mask, at) in score.iter().zip([0.34, 0.66]) {
                canvas.stamp(mask, (w * at) as i32 - mask.width as i32 / 2, (h * 0.07) as i32, [0.4, 0.5, 0.72]);
            }
        }
        let colours = [[0.25, 0.8, 1.0], [1.0, 0.45, 0.6]];
        for (side, colour) in colours.into_iter().enumerate() {
            let x = self.face(side) - if side == 0 { w * 0.012 } else { 0.0 };
            let y = self.paddles[side] - paddle / 2.0;
            canvas.glow(x + w * 0.006, self.paddles[side], paddle * 0.7, colour, 0.35);
            canvas.rect(x, y, w * 0.012, paddle, colour, 1.0);
        }
        if let Some(banner) = &self.banner {
            canvas.stamp(banner, (w as i32 - banner.width as i32) / 2, (h * 0.45) as i32, [1.0, 0.85, 0.3]);
            return;
        }
        for (i, &(x, y)) in self.trail.iter().enumerate().skip(1) {
            let fade = 1.0 - i as f32 / 12.0;
            canvas.dot(x, y, radius * fade, [0.6, 0.8, 1.0], fade * 0.5);
        }
        canvas.glow(self.ball.0, self.ball.1, radius * 4.0, [0.6, 0.85, 1.0], 0.6);
        canvas.dot(self.ball.0, self.ball.1, radius, [1.0; 3], 1.0);
    }
}

/// A rally seen from the side of the court.
pub struct Tennis;

impl Scene for Tennis {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        const SHOT: f32 = 1.5;
        let (w, h) = (canvas.width as f32, canvas.height as f32);
        let ground = h * 0.82;
        canvas.clear([0.02, 0.05, 0.1]);
        for y in ground as i32..h as i32 {
            for x in 0..w as i32 {
                canvas.blend(x, y, [0.55, 0.25, 0.14], 1.0);
            }
        }
        canvas.line((w * 0.06, ground), (w * 0.94, ground), 2.0, [0.95; 3], 1.0);
        let net = ground - h * 0.14;
        for i in 0..6 {
            let y = net + (ground - net) * i as f32 / 6.0;
            canvas.line((w * 0.493, y), (w * 0.507, y), 0.6, [0.8; 3], 0.6);
        }
        canvas.line((w / 2.0, net), (w / 2.0, ground), 3.0, [0.9; 3], 1.0);

        let shot = (time / SHOT) as i32;
        let along = time / SHOT - shot as f32;
        // Where the ball is struck in shot `n`, from the side it starts on.
        let struck = |n: i32| {
            let inset = 0.12 + 0.1 * hash(n, 3);
            w * if n % 2 == 0 { inset } else { 1.0 - inset }
        };
        let (from, to) = (struck(shot), struck(shot + 1));
        let racket = ground - h * 0.16;
        let lift = h * (0.3 + 0.25 * hash(shot, 7));
        let ball = |t: f32| (from + (to - from) * t, racket - lift * 4.0 * t * (1.0 - t));

        for side in 0..2 {
            // The hitter drifts back to the middle of their half; the other runs to meet the ball.
            let hitting = shot % 2 == side;
            let home = w * if side == 0 { 0.2 } else { 0.8 };
            let (start, end) = if hitting { (from, home) } else { (home, to) };
            let ease = along * along * (3.0 - 2.0 * along);
            let face = if side == 0 { 1.0 } else { -1.0 };
            let x = start + (end - start) * ease - face * 26.0;
            let swing = if hitting { (1.0 - along * 4.0).max(0.0) } else { 0.0 };
            let colour = if side == 0 { [0.3, 0.75, 1.0] } else { [1.0, 0.75, 0.25] };
            let stride = (x * 0.12).sin() * 12.0;
            let hip = (x, ground - h * 0.09);
            let neck = (x, ground - h * 0.19);
            canvas.line(hip, (x - 9.0 - stride, ground - 4.0), 4.0, colour, 1.0);
            canvas.line(hip, (x + 9.0 + stride, ground - 4.0), 4.0, colour, 1.0);
            canvas.line(hip, neck, 5.0, colour, 1.0);
            canvas.dot(x, neck.1 - 16.0, 12.0, colour, 1.0);
            let hand = (x + face * 22.0, racket + swing * 20.0);
            canvas.line(neck, hand, 3.5, colour, 1.0);
            canvas.dot(hand.0 + face * 9.0, hand.1 - 9.0 - swing * 14.0, 10.0, [0.85; 3], 0.85);
        }
        for tail in (1..7).rev() {
            let (x, y) = ball((along - tail as f32 * 0.018).max(0.0));
            canvas.dot(x, y, 7.0 - tail as f32 * 0.6, [0.8, 1.0, 0.2], 0.25);
        }
        let (x, y) = ball(along);
        canvas.dot(x, y, 8.0, [0.85, 1.0, 0.2], 1.0);
    }
}

const CELL: i32 = 20;

#[derive(Default)]
pub struct Snake {
    body: VecDeque<(i32, i32)>,
    food: (i32, i32),
    grid: (i32, i32),
    meals: i32,
    games: i32,
    done: f32,
}

impl Snake {
    fn feed(&mut self) {
        self.meals += 1;
        for attempt in 0.. {
            let at = (
                (hash(self.meals, attempt) * (self.grid.0 - 1) as f32) as i32,
                (hash(attempt + 77, self.meals) * (self.grid.1 - 1) as f32) as i32,
            );
            if !self.body.contains(&at) || attempt > 40 {
                self.food = at;
                return;
            }
        }
    }

    fn start(&mut self) {
        self.games += 1;
        let (x, y) = (self.grid.0 / 2, self.grid.1 / 2);
        self.body = (0..4).map(|i| (x - i, y)).collect();
        self.feed();
    }

    fn step(&mut self) {
        let Some(&head) = self.body.front() else { return self.start() };
        let next = [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .into_iter()
            .map(|(dx, dy)| (head.0 + dx, head.1 + dy))
            .filter(|&(x, y)| x >= 0 && y >= 0 && x < self.grid.0 && y < self.grid.1)
            .filter(|at| !self.body.contains(at))
            .min_by_key(|&(x, y)| (x - self.food.0).abs() + (y - self.food.1).abs());
        let Some(next) = next else { return self.start() };
        self.body.push_front(next);
        if next == self.food {
            self.feed();
        } else {
            self.body.pop_back();
        }
    }
}

impl Scene for Snake {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.grid = ((canvas.width as i32 / CELL).max(6), (canvas.height as i32 / CELL).max(2));
        self.start();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        for _ in 0..steps(&mut self.done, time, 16.0) {
            self.step();
        }
        canvas.clear([0.0; 3]);
        let centre = |(x, y): (i32, i32)| {
            ((x * CELL + CELL / 2) as f32, (y * CELL + CELL / 2) as f32)
        };
        let (fx, fy) = centre(self.food);
        canvas.glow(fx, fy, 30.0, [1.0, 0.2, 0.2], 0.7);
        canvas.dot(fx, fy, 7.0, [1.0, 0.3, 0.25], 1.0);
        let length = self.body.len() as f32;
        for (i, pair) in self.body.iter().zip(self.body.iter().skip(1)).enumerate().rev() {
            let fade = 1.0 - 0.6 * i as f32 / length;
            let colour = [0.15 * fade, 0.95 * fade, 0.4 * fade];
            canvas.line(centre(*pair.0), centre(*pair.1), 8.0, colour, 1.0);
        }
        if let Some(&head) = self.body.front() {
            let (x, y) = centre(head);
            canvas.dot(x, y, 10.0, [0.5, 1.0, 0.6], 1.0);
            canvas.dot(x, y, 2.5, [0.0; 3], 1.0);
        }
    }
}

const COLUMNS: usize = 14;
const ROWS: usize = 7;

#[derive(Clone, Copy)]
struct Shard {
    at: (f32, f32),
    velocity: (f32, f32),
    colour: [f32; 3],
    life: f32,
}

/// A wall of bricks that a paddle and ball knock down, one layout after another.
#[derive(Default)]
pub struct Bricks {
    size: (f32, f32),
    ball: (f32, f32),
    velocity: (f32, f32),
    paddle: f32,
    /// Hits each brick still needs.
    wall: [[u8; COLUMNS]; ROWS],
    shards: Vec<Shard>,
    trail: VecDeque<(f32, f32)>,
    level: i32,
    score: u32,
    bounces: i32,
    shown: Option<(u32, Mask)>,
    done: f32,
}

impl Bricks {
    /// Left, top, width and height of a brick.
    fn brick(&self, column: usize, row: usize) -> (f32, f32, f32, f32) {
        let (w, h) = self.size;
        let (wide, tall) = (w * 0.94 / COLUMNS as f32, h * 0.052);
        (w * 0.03 + wide * column as f32 + 3.0, h * 0.11 + tall * row as f32 + 3.0, wide - 6.0, tall - 6.0)
    }

    fn build(&mut self) {
        self.level += 1;
        let kind = self.level % 4;
        for (row, line) in self.wall.iter_mut().enumerate() {
            for (column, hits) in line.iter_mut().enumerate() {
                let from_middle = (column as i32 * 2 + 1 - COLUMNS as i32).unsigned_abs() as usize / 2;
                let filled = match kind {
                    1 => true,
                    2 => from_middle <= row,
                    3 => (row + column) % 2 == 0,
                    _ => column % 3 != 2,
                };
                *hits = if !filled { 0 } else if row < 2 { 2 } else { 1 };
            }
        }
        self.launch();
    }

    fn launch(&mut self) {
        let (w, h) = self.size;
        self.paddle = w / 2.0;
        self.ball = (w / 2.0, h * 0.86);
        self.velocity = (h * 0.45, -h * 0.85);
        self.trail.clear();
    }

    /// Sends the ball from the paddle towards one of the bricks left.
    fn aim(&mut self) {
        self.bounces += 1;
        let left: Vec<(usize, usize)> = (0..ROWS)
            .flat_map(|row| (0..COLUMNS).map(move |column| (column, row)))
            .filter(|&(column, row)| self.wall[row][column] > 0)
            .collect();
        let Some(&(column, row)) = left.get((hash(self.bounces, 3) * left.len() as f32) as usize % left.len().max(1)) else {
            return;
        };
        let (x, y, wide, tall) = self.brick(column, row);
        let lean = (x + wide / 2.0 - self.ball.0).atan2(self.ball.1 - y - tall / 2.0);
        let angle = (lean + (hash(self.bounces, 4) - 0.5) * 0.12).clamp(-1.05, 1.05);
        let speed = self.size.1 * (0.95 + 0.04 * (self.level % 5) as f32);
        self.velocity = (speed * angle.sin(), -speed * angle.cos());
    }

    fn step(&mut self, seconds: f32) {
        let (w, h) = self.size;
        let radius = h * 0.014;
        let line = h * 0.91;
        self.ball.0 += self.velocity.0 * seconds;
        self.ball.1 += self.velocity.1 * seconds;
        if self.ball.0 < radius {
            (self.ball.0, self.velocity.0) = (radius, self.velocity.0.abs());
        } else if self.ball.0 > w - radius {
            (self.ball.0, self.velocity.0) = (w - radius, -self.velocity.0.abs());
        }
        if self.ball.1 < radius {
            (self.ball.1, self.velocity.1) = (radius, self.velocity.1.abs());
        }
        // The paddle goes to where the ball will come down.
        let lands = if self.velocity.1 > 0.0 {
            let after = self.velocity.0 * (line - self.ball.1) / self.velocity.1;
            radius + fold(self.ball.0 - radius + after, w - radius * 2.0)
        } else {
            self.ball.0
        };
        let reach = w * 0.9 * seconds;
        self.paddle = (self.paddle + (lands - self.paddle).clamp(-reach, reach)).clamp(w * 0.07, w * 0.93);
        if self.velocity.1 > 0.0 && self.ball.1 + radius >= line {
            if (self.ball.0 - self.paddle).abs() < w * 0.07 + radius {
                self.ball.1 = line - radius;
                self.aim();
            } else if self.ball.1 > h + radius {
                self.launch();
            }
        }
        'hit: for row in 0..ROWS {
            for column in 0..COLUMNS {
                if self.wall[row][column] == 0 {
                    continue;
                }
                let (x, y, wide, tall) = self.brick(column, row);
                let near = (self.ball.0.clamp(x, x + wide), self.ball.1.clamp(y, y + tall));
                let (dx, dy) = (self.ball.0 - near.0, self.ball.1 - near.1);
                if dx.hypot(dy) > radius {
                    continue;
                }
                // Turn away from the side that was struck.
                if dx.abs() > dy.abs() {
                    self.velocity.0 = self.velocity.0.abs() * dx.signum();
                } else {
                    self.velocity.1 = self.velocity.1.abs() * if dy < 0.0 { -1.0 } else { 1.0 };
                }
                self.wall[row][column] -= 1;
                self.score += 10;
                if self.wall[row][column] == 0 {
                    for i in 0..10 {
                        self.shards.push(Shard {
                            at: (x + wide * hash(i, self.score as i32), y + tall / 2.0),
                            velocity: ((hash(i, 7) - 0.5) * h * 0.5, -hash(i, column as i32) * h * 0.3),
                            colour: rainbow(row as f32 / ROWS as f32),
                            life: 1.0,
                        });
                    }
                }
                break 'hit;
            }
        }
        for shard in &mut self.shards {
            shard.velocity.1 += h * 1.2 * seconds;
            shard.at.0 += shard.velocity.0 * seconds;
            shard.at.1 += shard.velocity.1 * seconds;
            shard.life -= seconds * 1.3;
        }
        self.shards.retain(|s| s.life > 0.0);
        if self.wall.iter().flatten().all(|&hits| hits == 0) {
            self.build();
        }
    }
}

impl Scene for Bricks {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.size = (canvas.width as f32, canvas.height as f32);
        self.level = 0;
        self.score = 0;
        self.shown = None;
        self.build();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        for _ in 0..steps(&mut self.done, time, 240.0) {
            self.step(1.0 / 240.0);
        }
        self.trail.push_front(self.ball);
        self.trail.truncate(10);
        let (w, h) = self.size;
        let radius = h * 0.014;
        canvas.clear([0.02, 0.02, 0.06]);
        for row in 0..ROWS {
            for column in 0..COLUMNS {
                let hits = self.wall[row][column];
                if hits == 0 {
                    continue;
                }
                let (x, y, wide, tall) = self.brick(column, row);
                let colour = rainbow(row as f32 / ROWS as f32).map(|c| 0.15 + c * 0.75);
                canvas.rect(x, y, wide, tall, colour, 1.0);
                canvas.rect(x, y, wide, 4.0, [1.0; 3], 0.45);
                canvas.rect(x, y + tall - 4.0, wide, 4.0, [0.0; 3], 0.4);
                if hits > 1 {
                    canvas.rect(x + 5.0, y + 7.0, wide - 10.0, tall - 14.0, [1.0; 3], 0.25);
                }
            }
        }
        for shard in &self.shards {
            canvas.rect(shard.at.0, shard.at.1, 6.0, 6.0, shard.colour, shard.life);
        }
        if self.shown.as_ref().is_none_or(|s| s.0 != self.score) {
            self.shown = font().map(|f| {
                let words = format!("Level {}   {}", self.level, self.score);
                (self.score, text(f, &words, h * 0.045))
            });
        }
        if let Some((_, mask)) = &self.shown {
            canvas.stamp(mask, (w * 0.03) as i32, (h * 0.025) as i32, [0.65, 0.72, 0.9]);
        }
        let (left, y) = (self.paddle - w * 0.07, h * 0.91);
        canvas.glow(self.paddle, y + 8.0, w * 0.08, [0.3, 0.7, 1.0], 0.35);
        canvas.rect(left, y, w * 0.14, h * 0.025, [0.75, 0.85, 1.0], 1.0);
        canvas.rect(left, y, w * 0.14, 3.0, [1.0; 3], 0.8);
        for (i, &(x, y)) in self.trail.iter().enumerate().skip(1) {
            let fade = 1.0 - i as f32 / 10.0;
            canvas.dot(x, y, radius * fade, [1.0, 0.8, 0.4], fade * 0.5);
        }
        canvas.glow(self.ball.0, self.ball.1, radius * 3.5, [1.0, 0.8, 0.4], 0.6);
        canvas.dot(self.ball.0, self.ball.1, radius, [1.0; 3], 1.0);
    }
}

/// Two mallets and a puck, with friction and a goal at each end.
#[derive(Default)]
pub struct Hockey {
    size: (f32, f32),
    puck: (f32, f32),
    velocity: (f32, f32),
    mallets: [(f32, f32); 2],
    score: [u32; 2],
    shown: Option<Mask>,
    faceoffs: i32,
    done: f32,
}

impl Hockey {
    fn faceoff(&mut self) {
        self.faceoffs += 1;
        let (w, h) = self.size;
        let side = if self.faceoffs % 2 == 0 { 1.0 } else { -1.0 };
        self.puck = (w / 2.0, h * (0.3 + 0.4 * hash(self.faceoffs, 1)));
        self.velocity = (h * 0.5 * side, h * (hash(self.faceoffs, 2) - 0.5));
        self.mallets = [(w * 0.1, h / 2.0), (w * 0.9, h / 2.0)];
        self.shown = None;
    }

    fn step(&mut self, time: f32, seconds: f32) {
        let (w, h) = self.size;
        let (small, big) = (h * 0.035, h * 0.065);
        self.velocity.0 *= 1.0 - 0.12 * seconds;
        self.velocity.1 *= 1.0 - 0.12 * seconds;
        self.puck.0 += self.velocity.0 * seconds;
        self.puck.1 += self.velocity.1 * seconds;
        for side in 0..2 {
            let home = w * if side == 0 { 0.08 } else { 0.92 };
            let mine = (self.puck.0 < w / 2.0) == (side == 0);
            // Attack from behind the puck; otherwise guard the goal.
            let behind = if side == 0 { -small } else { small };
            let aim = if mine {
                (self.puck.0 + behind, self.puck.1 + (time * 5.0 + side as f32 * 2.0).sin() * small)
            } else {
                (home, h / 2.0 + (self.puck.1 - h / 2.0) * 0.6)
            };
            let at = &mut self.mallets[side];
            let (dx, dy) = (aim.0 - at.0, aim.1 - at.1);
            let far = dx.hypot(dy);
            let go = (h * 0.85 * seconds).min(far) / far.max(0.001);
            at.0 += dx * go;
            at.1 = (at.1 + dy * go).clamp(big, h - big);
            let (dx, dy) = (self.puck.0 - at.0, self.puck.1 - at.1);
            let apart = dx.hypot(dy).max(0.001);
            if apart < small + big {
                let (nx, ny) = (dx / apart, dy / apart);
                self.puck = (at.0 + nx * (small + big), at.1 + ny * (small + big));
                let speed = h * (0.9 + 0.7 * hash(self.faceoffs, (time * 10.0) as i32));
                self.velocity = (nx * speed, ny * speed);
            }
        }
        if self.puck.1 < small || self.puck.1 > h - small {
            self.puck.1 = self.puck.1.clamp(small, h - small);
            self.velocity.1 = -self.velocity.1;
        }
        if self.puck.0 < small || self.puck.0 > w - small {
            if (self.puck.1 - h / 2.0).abs() < h * 0.17 {
                self.score[usize::from(self.puck.0 < w / 2.0)] += 1;
                if self.score.iter().any(|&s| s > 9) {
                    self.score = [0; 2];
                }
                self.faceoff();
            } else {
                self.puck.0 = self.puck.0.clamp(small, w - small);
                self.velocity.0 = -self.velocity.0;
            }
        }
        // A puck left in a corner is put back.
        if self.velocity.0.hypot(self.velocity.1) < h * 0.08 {
            self.faceoff();
        }
    }
}

impl Scene for Hockey {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.size = (canvas.width as f32, canvas.height as f32);
        self.faceoff();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        for _ in 0..steps(&mut self.done, time, 240.0) {
            self.step(time, 1.0 / 240.0);
        }
        let (w, h) = self.size;
        canvas.clear([0.03, 0.08, 0.14]);
        let line = [0.25, 0.5, 0.7];
        canvas.rect(w / 2.0 - 3.0, 0.0, 6.0, h, line, 1.0);
        for i in 0..90 {
            let (sin, cos) = (i as f32 / 90.0 * std::f32::consts::TAU).sin_cos();
            canvas.dot(w / 2.0 + cos * h * 0.18, h / 2.0 + sin * h * 0.18, 2.5, line, 1.0);
        }
        for x in [0.0, w - 10.0] {
            canvas.rect(x, h * 0.33, 10.0, h * 0.34, [1.0, 0.8, 0.3], 1.0);
        }
        if self.shown.is_none() {
            let words = format!("{}    {}", self.score[0], self.score[1]);
            self.shown = font().map(|f| text(f, &words, h * 0.12));
        }
        if let Some(mask) = &self.shown {
            canvas.stamp(mask, (w as i32 - mask.width as i32) / 2, 10, [0.6, 0.75, 0.9]);
        }
        for (&(x, y), colour) in self.mallets.iter().zip([[0.2, 0.85, 0.5], [1.0, 0.4, 0.35]]) {
            canvas.dot(x, y, h * 0.065, colour, 1.0);
            canvas.dot(x, y, h * 0.032, colour.map(|c| c * 0.55), 1.0);
        }
        canvas.glow(self.puck.0, self.puck.1, h * 0.09, [1.0; 3], 0.4);
        canvas.dot(self.puck.0, self.puck.1, h * 0.035, [0.95; 3], 1.0);
    }
}

const LANES: f32 = 3.0;

#[derive(Clone, Copy)]
struct Traffic {
    lane: f32,
    target: f32,
    /// Distance ahead; 0 is level with the player.
    away: f32,
    id: i32,
}

/// Dodging traffic until there is a crash, then starting again.
#[derive(Default)]
pub struct Racing {
    lane: f32,
    target: f32,
    traffic: Vec<Traffic>,
    travelled: f32,
    best: u32,
    /// Seconds the game has run, and left to show that it is over.
    running: f32,
    over: f32,
    until_next: f32,
    until_look: f32,
    spawned: i32,
    looks: i32,
    score_shown: Option<(u32, u32, Mask)>,
    banner: Option<[Mask; 2]>,
    done: f32,
}

impl Racing {
    fn restart(&mut self) {
        (self.lane, self.target) = (1.0, 1.0);
        self.traffic.clear();
        (self.travelled, self.running, self.over, self.until_next) = (0.0, 0.0, 0.0, 0.5);
        self.banner = None;
    }

    fn speed(&self) -> f32 {
        0.85 + (self.running * 0.018).min(1.1)
    }

    fn clear_ahead(&self, lane: f32) -> bool {
        !self.traffic.iter().any(|c| (c.lane - lane).abs() < 0.8 && c.away > -0.12 && c.away < 0.65)
    }

    fn step(&mut self, seconds: f32) {
        if self.over > 0.0 {
            self.over -= seconds;
            if self.over <= 0.0 {
                self.restart();
            }
            return;
        }
        let speed = self.speed();
        self.running += seconds;
        self.travelled += speed * seconds * 40.0;
        self.until_next -= seconds;
        if self.until_next <= 0.0 {
            self.spawned += 1;
            let lane = (hash(self.spawned, 1) * LANES).floor().min(LANES - 1.0);
            self.traffic.push(Traffic { lane, target: lane, away: 2.6, id: self.spawned });
            self.until_next = (0.35 + hash(self.spawned, 2) * 0.55) / speed;
        }
        for car in &mut self.traffic {
            car.away -= speed * seconds;
            // Some drivers change lane without warning.
            if hash(car.id, 8) < 0.2 && car.away < 1.6 && car.away > 0.9 && car.target == car.lane {
                car.target = if car.lane >= 1.0 { car.lane - 1.0 } else { car.lane + 1.0 };
            }
            car.lane += (car.target - car.lane).clamp(-seconds * 1.2, seconds * 1.2);
        }
        self.traffic.retain(|c| c.away > -0.3);
        self.until_look -= seconds;
        if self.until_look <= 0.0 {
            self.until_look = 0.14;
            self.looks += 1;
            let free: Vec<f32> = [self.target - 1.0, self.target + 1.0]
                .into_iter()
                .filter(|l| (0.0..LANES).contains(l) && self.clear_ahead(*l))
                .collect();
            // Now and then a car goes unnoticed until it is too late.
            let threat = self.traffic.iter().any(|c| {
                (c.lane - self.target).abs() < 0.8 && c.away > 0.0 && c.away < 0.6 && hash(c.id, 9) > 0.04
            });
            let whim = hash(self.looks, 3) < 0.05;
            if (threat || whim) && !free.is_empty() {
                let pick = (hash(self.looks, 4) * free.len() as f32) as usize;
                self.target = free[pick.min(free.len() - 1)];
            }
        }
        self.lane += (self.target - self.lane).clamp(-seconds * 4.0, seconds * 4.0);
        if self.traffic.iter().any(|c| c.away.abs() < 0.07 && (c.lane - self.lane).abs() < 0.62) {
            self.over = 3.5;
            self.best = self.best.max(self.travelled as u32);
        }
    }
}

impl Scene for Racing {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.score_shown = None;
        self.restart();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        for _ in 0..steps(&mut self.done, time, 120.0) {
            self.step(1.0 / 120.0);
        }
        let (w, h) = (canvas.width as f32, canvas.height as f32);
        let horizon = h * 0.34;
        canvas.clear([0.03, 0.02, 0.09]);
        for i in 0..160 {
            canvas.blend((hash(i, 1) * w) as i32, (hash(i, 2) * horizon) as i32, [0.8; 3], 0.6);
        }
        canvas.glow(w * 0.8, h * 0.13, h * 0.08, [1.0, 0.95, 0.8], 0.9);
        // How large things look, 1 being level with the player.
        let scale = |away: f32| 0.35 / (away + 0.35).max(0.05);
        let row = |size: f32| horizon + (h * 0.93 - horizon) * size;
        let across = |lane: f32, size: f32| w / 2.0 + (lane - 1.0) * w * 0.24 * size;
        for y in horizon as i32..h as i32 {
            let y = y as f32;
            let size = ((y - horizon) / (h * 0.93 - horizon)).max(0.02);
            let along = 0.35 / size + self.travelled / 40.0;
            let stripe = (along * 3.0).rem_euclid(1.0) < 0.5;
            let half = w * 0.38 * size;
            let middle = w / 2.0;
            canvas.rect(0.0, y, w, 1.0, if stripe { [0.02, 0.2, 0.12] } else { [0.02, 0.15, 0.09] }, 1.0);
            canvas.rect(middle - half * 1.08, y, half * 2.16, 1.0, if stripe { [0.85, 0.1, 0.1] } else { [0.9; 3] }, 1.0);
            canvas.rect(middle - half, y, half * 2.0, 1.0, [0.17, 0.17, 0.2], 1.0);
            if stripe {
                for side in [-0.5, 0.5] {
                    canvas.rect(across(1.0 + side, size) - size * 4.0, y, size * 8.0, 1.0, [0.9; 3], 1.0);
                }
            }
        }
        let car = |canvas: &mut Canvas, x: f32, y: f32, wide: f32, colour: [f32; 3]| {
            canvas.rect(x - wide * 0.52, y - wide * 0.16, wide * 0.2, wide * 0.18, [0.02; 3], 1.0);
            canvas.rect(x + wide * 0.32, y - wide * 0.16, wide * 0.2, wide * 0.18, [0.02; 3], 1.0);
            canvas.rect(x - wide * 0.45, y - wide * 0.36, wide * 0.9, wide * 0.28, colour, 1.0);
            canvas.rect(x - wide * 0.3, y - wide * 0.56, wide * 0.6, wide * 0.21, colour.map(|c| c * 0.6), 1.0);
            canvas.rect(x - wide * 0.4, y - wide * 0.3, wide * 0.15, wide * 0.07, [1.0, 0.2, 0.15], 1.0);
            canvas.rect(x + wide * 0.25, y - wide * 0.3, wide * 0.15, wide * 0.07, [1.0, 0.2, 0.15], 1.0);
        };
        let mut shown = self.traffic.clone();
        shown.sort_by(|a, b| b.away.total_cmp(&a.away));
        let mine = |canvas: &mut Canvas| {
            car(canvas, across(self.lane, 1.0), row(1.0), w * 0.15, [0.2, 0.55, 1.0]);
        };
        let mut drawn = false;
        for other in shown {
            if other.away < 0.0 && !drawn {
                mine(canvas);
                drawn = true;
            }
            let size = scale(other.away);
            car(canvas, across(other.lane, size), row(size), w * 0.15 * size, rainbow(hash(other.id, 6) * 0.45));
        }
        if !drawn {
            mine(canvas);
        }
        let score = self.travelled as u32;
        if self.score_shown.as_ref().is_none_or(|s| (s.0, s.1) != (score, self.best)) {
            self.score_shown = font().map(|f| {
                let words = format!("Score {score}    Best {}", self.best.max(score));
                (score, self.best, text(f, &words, h * 0.055))
            });
        }
        if let Some((.., mask)) = &self.score_shown {
            canvas.stamp(mask, 16, 10, [0.9, 0.93, 1.0]);
        }
        if self.over > 0.0 {
            canvas.glow(across(self.lane, 1.0), row(0.95), h * 0.25, [1.0, 0.55, 0.1], 0.9);
            if self.banner.is_none() {
                self.banner = font().map(|f| {
                    [text(f, "GAME OVER", h * 0.16), text(f, &format!("Score {score}"), h * 0.08)]
                });
            }
            if let Some([big, small]) = &self.banner {
                canvas.rect(0.0, h * 0.34, w, h * 0.32, [0.0; 3], 0.7);
                canvas.stamp(big, (w as i32 - big.width as i32) / 2, (h * 0.36) as i32, [1.0, 0.35, 0.3]);
                canvas.stamp(small, (w as i32 - small.width as i32) / 2, (h * 0.54) as i32, [1.0; 3]);
            }
        }
    }
}

const BLOCK: i32 = 30;

/// A maze is dug, then someone walks it from START to END.
#[derive(Default)]
pub struct Maze {
    grid: (i32, i32),
    open: Vec<bool>,
    carved: Vec<usize>,
    /// Where the walker goes, and whether it is stepping back.
    walk: Vec<(usize, bool)>,
    round: i32,
    frame: usize,
    labels: Option<[Mask; 3]>,
    done: f32,
}

impl Maze {
    fn generate(&mut self) {
        self.round += 1;
        self.frame = 0;
        let (columns, rows) = self.grid;
        let index = |x: i32, y: i32| (y * columns + x) as usize;
        self.open = vec![false; (columns * rows) as usize];
        self.carved = vec![index(1, 1)];
        self.open[index(1, 1)] = true;
        let mut stack = vec![(1, 1)];
        let mut tries = 0;
        while let Some(&(x, y)) = stack.last() {
            let ways: Vec<(i32, i32)> = [(2, 0), (-2, 0), (0, 2), (0, -2)]
                .into_iter()
                .filter(|&(dx, dy)| {
                    let (nx, ny) = (x + dx, y + dy);
                    nx > 0 && ny > 0 && nx < columns - 1 && ny < rows - 1 && !self.open[index(nx, ny)]
                })
                .collect();
            tries += 1;
            let pick = (hash(tries, self.round) * ways.len() as f32) as usize % ways.len().max(1);
            let Some(&(dx, dy)) = ways.get(pick) else {
                stack.pop();
                continue;
            };
            for cell in [index(x + dx / 2, y + dy / 2), index(x + dx, y + dy)] {
                self.open[cell] = true;
                self.carved.push(cell);
            }
            stack.push((x + dx, y + dy));
        }
        self.solve();
    }

    /// Tries each way in turn, going back from dead ends.
    fn solve(&mut self) {
        let columns = self.grid.0 as usize;
        let (start, end) = (columns + 1, self.open.len() - columns - 2);
        let mut seen = vec![false; self.open.len()];
        seen[start] = true;
        let mut path = vec![start];
        self.walk = vec![(start, false)];
        while let Some(&at) = path.last() {
            if at == end {
                break;
            }
            let next = [at + 1, at + columns, at - 1, at - columns]
                .into_iter()
                .find(|&n| self.open[n] && !seen[n]);
            match next {
                Some(next) => {
                    seen[next] = true;
                    path.push(next);
                    self.walk.push((next, false));
                }
                None => {
                    path.pop();
                    self.walk.push((at, true));
                }
            }
        }
    }
}

impl Scene for Maze {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        // An odd number each way, so that there are walls all round.
        let odd = |space: u32| ((space as i32 / BLOCK - 1) | 1).max(5);
        self.grid = (odd(canvas.width), odd(canvas.height - canvas.height / 10));
        self.labels = None;
        self.generate();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        self.frame += steps(&mut self.done, time, 30.0) as usize;
        // Digging is quick; walking is slow enough to follow.
        let digging = self.carved.len().div_ceil(8);
        let walked = self.frame.saturating_sub(digging + 30) / 2;
        if walked > self.walk.len() + 60 {
            self.generate();
        }
        let walked = self.frame.saturating_sub(self.carved.len().div_ceil(8) + 30) / 2;
        let dug = self.frame * 8;
        let (columns, rows) = self.grid;
        let left = (canvas.width as i32 - columns * BLOCK) as f32 / 2.0;
        let top = canvas.height as f32 - (rows * BLOCK) as f32 - 4.0;
        let place = |cell: usize| {
            let (x, y) = ((cell as i32 % columns) * BLOCK, (cell as i32 / columns) * BLOCK);
            (left + x as f32, top + y as f32)
        };
        canvas.clear([0.0; 3]);
        canvas.rect(left, top, (columns * BLOCK) as f32, (rows * BLOCK) as f32, [0.16, 0.2, 0.48], 1.0);
        let block = |canvas: &mut Canvas, cell: usize, colour: [f32; 3]| {
            let (x, y) = place(cell);
            canvas.rect(x, y, BLOCK as f32, BLOCK as f32, colour, 1.0);
        };
        for &cell in self.carved.iter().take(dug) {
            block(canvas, cell, [0.03, 0.03, 0.07]);
        }
        let solved = walked >= self.walk.len();
        for &(cell, back) in self.walk.iter().take(walked) {
            let (x, y) = place(cell);
            let inset = BLOCK as f32 * 0.3;
            let colour = if back { [0.45, 0.12, 0.14] } else if solved { [0.3, 1.0, 0.5] } else { [1.0, 0.82, 0.2] };
            canvas.rect(x, y, BLOCK as f32, BLOCK as f32, [0.03, 0.03, 0.07], 1.0);
            canvas.rect(x + inset, y + inset, BLOCK as f32 - inset * 2.0, BLOCK as f32 - inset * 2.0, colour, 1.0);
        }
        let start = columns as usize + 1;
        let end = self.open.len() - columns as usize - 2;
        block(canvas, start, [0.15, 0.85, 0.35]);
        block(canvas, end, [0.95, 0.2, 0.25]);
        if let Some(&(cell, _)) = self.walk.get(walked.min(self.walk.len().saturating_sub(1))) {
            let (x, y) = place(cell);
            let half = BLOCK as f32 / 2.0;
            canvas.glow(x + half, y + half, BLOCK as f32 * 1.4, [1.0; 3], 0.5);
            canvas.dot(x + half, y + half, half * 0.65, [1.0; 3], 1.0);
        }
        if self.labels.is_none() {
            self.labels = font().map(|f| ["START", "END", "Solved!"].map(|s| text(f, s, 30.0)));
        }
        if let Some([first, last, won]) = &self.labels {
            let mut label = |mask: &Mask, x: f32, y: f32, colour: [f32; 3]| {
                canvas.rect(x - 6.0, y, mask.width as f32 + 12.0, mask.height as f32, [0.0; 3], 0.85);
                canvas.stamp(mask, x as i32, y as i32, colour);
            };
            let above = top - first.height as f32;
            label(first, left + BLOCK as f32, above.max(0.0), [0.3, 1.0, 0.5]);
            let (x, y) = place(end);
            label(last, x - last.width as f32 - 14.0, y - 6.0, [1.0, 0.4, 0.4]);
            if solved {
                label(won, (canvas_width(columns) - won.width as f32) / 2.0 + left, above.max(0.0), [1.0, 0.85, 0.3]);
            }
        }
    }
}

fn canvas_width(columns: i32) -> f32 {
    (columns * BLOCK) as f32
}
