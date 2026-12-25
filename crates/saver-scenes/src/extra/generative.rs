//! Pictures that draw themselves, in the manner of the old computer art savers.

use crate::anim::size;
use crate::art::{mix, noise, Backdrop};
use crate::draw::{rainbow, Rgb};
use crate::{hash, pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;
use std::f32::consts::{PI, TAU};

/// A small random number source, so that every round differs.
struct Dice(u32);

impl Dice {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }

    fn below(&mut self, limit: usize) -> usize {
        ((self.next() * limit as f32) as usize).min(limit.saturating_sub(1))
    }
}

/// Something with a place, a velocity and a colour.
#[derive(Clone, Copy, Default)]
struct Mover {
    at: (f32, f32),
    speed: (f32, f32),
    colour: Rgb,
    age: u32,
}

#[derive(Default)]
struct State {
    movers: Vec<Mover>,
    cells: Vec<u16>,
    reach: f32,
    fields: Vec<[f32; 2]>,
}

/// Draws one more step; `frame` is 0 on a clean canvas.
type Step = fn(&mut State, &mut Canvas, &mut Dice, u32);

struct Grow {
    step: Step,
    seconds: f32,
    state: State,
    dice: Dice,
    round: Option<u32>,
    frames: u32,
}

impl Grow {
    fn boxed(step: Step, seconds: f32) -> Box<dyn Scene> {
        Box::new(Self { step, seconds, state: State::default(), dice: Dice(1), round: None, frames: 0 })
    }
}

impl Scene for Grow {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.round = None;
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let round = (time / self.seconds) as u32;
        let into = ((time.rem_euclid(self.seconds)) * 30.0) as u32;
        if self.round != Some(round) {
            self.round = Some(round);
            self.state = State::default();
            self.dice = Dice(0x9e37_79b9 ^ (round + 1).wrapping_mul(2_654_435_761) | 1);
            self.frames = 0;
            (self.step)(&mut self.state, canvas, &mut self.dice, 0);
        }
        // Keep pace with the clock, without a long catch-up after a pause.
        for _ in 0..into.saturating_sub(self.frames).min(6) {
            self.frames += 1;
            (self.step)(&mut self.state, canvas, &mut self.dice, self.frames);
        }
        self.frames = self.frames.max(into);
    }
}

/// A line and its mirror image.
fn mirrored(canvas: &mut Canvas, from: (f32, f32), to: (f32, f32), wide: f32, colour: Rgb, alpha: f32) {
    let w = canvas.width as f32;
    canvas.line(from, to, wide, colour, alpha);
    canvas.line((w - from.0, from.1), (w - to.0, to.1), wide, colour, alpha);
}

fn horizon(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.0; 3]);
        state.movers = vec![Mover::default(); 140];
    }
    for mover in &mut state.movers {
        if mover.age == 0 {
            let lean = (dice.next() - 0.5) * 2.0;
            let hue = 0.72 + dice.next() * 0.2 + frame as f32 * 0.0002;
            *mover = Mover {
                at: (w / 2.0, h / 2.0),
                speed: (lean * 7.0, (dice.next() - 0.5) * 3.0),
                colour: mix(rainbow(hue), [0.8; 3], 0.45),
                age: 40 + dice.below(120) as u32,
            };
        }
        let from = mover.at;
        mover.speed.0 += (dice.next() - 0.5) * 0.9;
        mover.speed.1 += (dice.next() - 0.5) * 0.9;
        mover.at = (from.0 + mover.speed.0, from.1 + mover.speed.1);
        mover.age -= 1;
        mirrored(canvas, from, mover.at, 0.45, mover.colour, 0.2);
    }
}

fn ring(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.0; 3]);
        state.movers = vec![Mover::default(); 160];
    }
    for (i, mover) in state.movers.iter_mut().enumerate() {
        if mover.age == 0 {
            let a = dice.next() * TAU;
            let white = (frame / 90 + i as u32).is_multiple_of(2);
            *mover = Mover {
                at: (w / 2.0 + a.cos() * h * 0.18, h / 2.0 + a.sin() * h * 0.18),
                speed: (a.cos() * 1.4, a.sin() * 1.4),
                colour: if white { [0.95; 3] } else { mix(rainbow(a / TAU), [0.0; 3], 0.55) },
                age: 30 + dice.below(110) as u32,
            };
        }
        let from = mover.at;
        mover.speed.0 += (dice.next() - 0.5) * 0.8;
        mover.speed.1 += (dice.next() - 0.5) * 0.8;
        mover.at = (from.0 + mover.speed.0, from.1 + mover.speed.1);
        mover.age -= 1;
        mirrored(canvas, from, mover.at, 0.45, mover.colour, 0.3);
    }
}

/// Cracks that grow straight and branch at right angles from one another.
fn substrate(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = (canvas.width as usize, canvas.height as usize);
    let start = |state: &State, dice: &mut Dice| -> Mover {
        // A new crack leaves an old one at a right angle.
        for _ in 0..200 {
            let at = dice.below(w * h);
            if state.cells[at] != 0 {
                let way = f32::from(state.cells[at] - 1).to_radians() + if dice.next() < 0.5 { PI / 2.0 } else { -PI / 2.0 };
                let step = (way.cos(), way.sin());
                return Mover { at: ((at % w) as f32 + step.0 * 1.6, (at / w) as f32 + step.1 * 1.6), speed: step, colour: rainbow(dice.next() * 0.2 + 0.02), age: 1 };
            }
        }
        let way = dice.next() * TAU;
        Mover { at: (dice.next() * w as f32, dice.next() * h as f32), speed: (way.cos(), way.sin()), colour: rainbow(dice.next()), age: 1 }
    };
    if frame == 0 {
        canvas.clear([0.95, 0.93, 0.87]);
        state.cells = vec![0; w * h];
        state.movers = (0..6).map(|_| start(state, dice)).collect();
    }
    for i in 0..state.movers.len() {
        for _ in 0..3 {
            let mut m = state.movers[i];
            m.at = (m.at.0 + m.speed.0, m.at.1 + m.speed.1);
            let (x, y) = (m.at.0.floor() as i32, m.at.1.floor() as i32);
            let outside = x < 0 || y < 0 || x >= w as i32 || y >= h as i32;
            if outside || state.cells[y as usize * w + x as usize] != 0 {
                m = start(state, dice);
                if state.movers.len() < 40 {
                    let other = start(state, dice);
                    state.movers.push(other);
                }
            } else {
                let degrees = m.speed.1.atan2(m.speed.0).to_degrees().rem_euclid(360.0);
                state.cells[y as usize * w + x as usize] = degrees as u16 + 1;
                // A wash of colour to one side of the crack.
                let far = 6.0 + 26.0 * hash(i as i32, (frame / 40) as i32);
                let side = dice.next() * far;
                canvas.blend((m.at.0 - m.speed.1 * side) as i32, (m.at.1 + m.speed.0 * side) as i32, m.colour, 0.2);
                canvas.blend(x, y, [0.1, 0.08, 0.08], 0.95);
            }
            state.movers[i] = m;
        }
    }
}

/// Bevelled bars laid down in patches of one colour.
fn abstractile(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    const CELL: usize = 12;
    let (columns, rows) = (canvas.width as usize / CELL + 1, canvas.height as usize / CELL + 1);
    if frame == 0 {
        canvas.clear([0.04; 3]);
        state.cells = vec![0; columns * rows];
    }
    let turn = dice.next() * 6.0;
    for _ in 0..24 {
        // The first free square at or after a random one.
        let from = dice.below(columns * rows);
        let Some(at) = (0..columns * rows).map(|k| (from + k) % (columns * rows)).find(|&k| state.cells[k] == 0) else { return };
        let (x, y) = (at % columns, at / columns);
        let patch = noise(x as f32 * 0.09 + turn.floor() * 0.001, y as f32 * 0.09);
        let flat = noise(x as f32 * 0.16 + 31.0, y as f32 * 0.16) > 0.5;
        let want = 2 + dice.below(4);
        let mut long = 0;
        while long < want {
            let (cx, cy) = if flat { (x + long, y) } else { (x, y + long) };
            if cx >= columns || cy >= rows || state.cells[cy * columns + cx] != 0 {
                break;
            }
            state.cells[cy * columns + cx] = 1;
            long += 1;
        }
        let colours = [[0.45, 0.45, 0.45], [1.0, 0.58, 0.22], [0.3, 0.55, 0.1], [0.2, 0.55, 0.85], [0.7, 0.95, 0.95], [0.45, 0.45, 0.45], [0.5, 0.15, 0.8]];
        let colour = colours[((patch * 19.0) as usize) % colours.len()];
        let (wide, tall) = if flat { (long, 1) } else { (1, long) };
        let (px, py) = ((x * CELL) as f32, (y * CELL) as f32);
        let (wide, tall) = ((wide * CELL) as f32 - 1.0, (tall * CELL) as f32 - 1.0);
        canvas.rect(px, py, wide, tall, colour.map(|v| v * 0.62), 1.0);
        let half = CELL as f32 / 2.0 - 0.5;
        let lit = colour.map(|v| (v * 1.12).min(1.0));
        canvas.polygon(&[(px, py), (px + wide, py), (px + wide - half, py + half.min(tall / 2.0)), (px + half.min(wide / 2.0), py + half.min(tall / 2.0)), (px + half.min(wide / 2.0), py + tall - half), (px, py + tall)], lit, 1.0);
    }
}

/// Walkers wandering out from the middle, each leaving its path.
fn roots(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.0; 3]);
    }
    if frame.is_multiple_of(4) && state.movers.len() < 90 {
        let a = dice.next() * TAU;
        let speed = 0.5 + dice.next() * 1.3;
        state.movers.push(Mover { at: (w / 2.0, h / 2.0), speed: (a.cos() * speed, a.sin() * speed), colour: rainbow(0.5 + dice.next() * 0.35).map(|v| v * (0.35 + 0.65 * dice.0 as f32 / u32::MAX as f32)), age: 0 });
    }
    for m in &mut state.movers {
        let from = m.at;
        if from.0 < 0.0 || from.0 > w || from.1 < 0.0 || from.1 > h {
            continue;
        }
        m.at = (from.0 + m.speed.0 + dice.next() * 1.6 - 0.8, from.1 + m.speed.1 + dice.next() * 1.6 - 0.8);
        canvas.line(from, m.at, 1.6, m.colour, 1.0);
        canvas.dot(m.at.0, m.at.1, 2.4, m.colour, 1.0);
    }
}

/// Unseen circles drift; where two cross, a faint mark is left.
fn aggregate(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.97, 0.96, 0.93]);
        state.movers = (0..36)
            .map(|i| {
                let a = dice.next() * TAU;
                Mover { at: (dice.next() * w, dice.next() * h), speed: (a.cos(), a.sin()), colour: mix(rainbow(0.55 + 0.4 * dice.next()), [0.0; 3], 0.5), age: 30 + (i * 7) % 60 }
            })
            .collect();
    }
    for m in &mut state.movers {
        m.at = ((m.at.0 + m.speed.0).rem_euclid(w), (m.at.1 + m.speed.1).rem_euclid(h));
    }
    for i in 0..state.movers.len() {
        for j in i + 1..state.movers.len() {
            let (a, b) = (state.movers[i], state.movers[j]);
            let (dx, dy) = (b.at.0 - a.at.0, b.at.1 - a.at.1);
            let far = dx.hypot(dy);
            let (ra, rb) = (a.age as f32, b.age as f32);
            if far >= ra + rb || far <= (ra - rb).abs() || far < 1.0 {
                continue;
            }
            let along = (ra * ra - rb * rb + far * far) / (2.0 * far);
            let off = (ra * ra - along * along).max(0.0).sqrt();
            for side in [-off, off] {
                let x = a.at.0 + (dx * along - dy * side) / far;
                let y = a.at.1 + (dy * along + dx * side) / far;
                canvas.dot(x, y, 0.9, a.colour, 0.28);
            }
        }
    }
}

/// Particles carried by a slowly varying wind.
fn silk(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.02, 0.02, 0.04]);
        state.reach = dice.next() * 40.0;
        state.movers = vec![Mover::default(); 420];
    }
    for m in &mut state.movers {
        if m.age == 0 {
            let at = (dice.next() * w, dice.next() * h);
            *m = Mover { at, speed: (0.0, 0.0), colour: rainbow(at.0 / w * 0.5 + state.reach * 0.1), age: 30 + dice.below(90) as u32 };
        }
        let from = m.at;
        let a = noise(from.0 * 0.006 + state.reach, from.1 * 0.006) * TAU * 2.0;
        m.at = (from.0 + a.cos() * 2.2, from.1 + a.sin() * 2.2);
        m.age -= 1;
        canvas.line(from, m.at, 0.5, m.colour, 0.22);
    }
}

/// Wandering points stick where they first touch the growth.
fn coral(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    const C: i32 = 240;
    const R: i32 = 135;
    let (w, h) = size(canvas);
    let cell = (w / C as f32).min(h / R as f32);
    let (left, top) = ((w - cell * C as f32) / 2.0, (h - cell * R as f32) / 2.0);
    if frame == 0 {
        canvas.clear([0.01, 0.02, 0.05]);
        state.cells = vec![0; (C * R) as usize];
        state.cells[(R / 2 * C + C / 2) as usize] = 1;
        state.reach = 2.0;
    }
    for _ in 0..14 {
        if state.reach > R as f32 * 0.47 {
            return;
        }
        let a = dice.next() * TAU;
        let out = state.reach + 3.0;
        let (mut x, mut y) = (C / 2 + (a.cos() * out) as i32, R / 2 + (a.sin() * out) as i32);
        for _ in 0..3000 {
            let touching = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| {
                let (nx, ny) = (x + dx, y + dy);
                nx >= 0 && ny >= 0 && nx < C && ny < R && state.cells[(ny * C + nx) as usize] != 0
            });
            if touching && x >= 0 && y >= 0 && x < C && y < R {
                state.cells[(y * C + x) as usize] = 1;
                let far = ((x - C / 2) as f32).hypot((y - R / 2) as f32);
                state.reach = state.reach.max(far);
                canvas.dot(left + (x as f32 + 0.5) * cell, top + (y as f32 + 0.5) * cell, cell * 0.75, rainbow(far / R as f32 * 1.6 + 0.45), 1.0);
                break;
            }
            let (dx, dy) = [(1, 0), (-1, 0), (0, 1), (0, -1)][dice.below(4)];
            (x, y) = (x + dx, y + dy);
            if ((x - C / 2) as f32).hypot((y - R / 2) as f32) > out + 8.0 {
                break;
            }
        }
    }
}

/// Barry Martin's "hopalong" points.
fn hopalong(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.0; 3]);
        let a = -10.0 + dice.next() * 20.0;
        let (b, c) = (dice.next() * 2.0 + 0.1, dice.next() * 6.0);
        state.movers = vec![Mover { at: (0.0, 0.0), speed: (a, b), colour: [c, 0.0, 0.0], age: 0 }];
        state.reach = 1.0;
        // Run once ahead to learn how far it spreads.
        let mut p = (0.0f32, 0.0f32);
        for _ in 0..40_000 {
            p = (p.1 - p.0.signum() * (b * p.0 - c).abs().sqrt(), a - p.0);
            state.reach = state.reach.max(p.0.abs()).max((p.1 - a / 2.0).abs());
        }
    }
    let Some(m) = state.movers.first_mut() else { return };
    let ((a, b), c) = (m.speed, m.colour[0]);
    let scale = h * 0.47 / state.reach;
    let colour = rainbow(frame as f32 * 0.003);
    for _ in 0..260 {
        let p = m.at;
        m.at = (p.1 - p.0.signum() * (b * p.0 - c).abs().sqrt(), a - p.0);
        canvas.blend((w / 2.0 + (m.at.0 - a / 2.0) * scale) as i32, (h / 2.0 + (m.at.1 - a / 2.0) * scale) as i32, colour, 0.75);
    }
}

/// Rings of strands that cross over one another, turning slowly.
pub(crate) fn braid(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0; 3]);
    let (w, h) = size(canvas);
    const STRANDS: usize = 12;
    const PLACES: usize = 36;
    let turn = (time / 24.0) as i32;
    let spin = time * 0.12;
    let radius = |lane: usize| h * (0.14 + 0.028 * lane as f32);
    // Which pair of lanes swaps at each place round the ring.
    let swaps: Vec<usize> = (0..PLACES).map(|p| (hash(turn, p as i32) * (STRANDS - 1) as f32) as usize).collect();
    for lane in 0..STRANDS {
        let mut now = lane;
        for (place, &swap) in swaps.iter().enumerate() {
            let next = if now == swap { now + 1 } else if now == swap + 1 { now - 1 } else { now };
            let at = |part: f32| {
                let angle = (place as f32 + part) / PLACES as f32 * TAU + spin;
                let ease = (1.0 - (part * PI).cos()) / 2.0;
                let r = radius(now) + (radius(next) - radius(now)) * ease;
                (w / 2.0 + angle.cos() * r, h / 2.0 + angle.sin() * r)
            };
            for i in 0..10 {
                let part = i as f32 / 10.0;
                // The strand going inwards passes under, so it breaks.
                if next < now && (4..6).contains(&i) {
                    continue;
                }
                canvas.line(at(part), at(part + 0.1), 1.4, rainbow(lane as f32 / STRANDS as f32 + place as f32 / PLACES as f32), 1.0);
            }
            now = next;
        }
    }
}

pub(crate) fn horizon_scene() -> Box<dyn Scene> { Grow::boxed(horizon, 40.0) }
pub(crate) fn ring_scene() -> Box<dyn Scene> { Grow::boxed(ring, 40.0) }
pub(crate) fn substrate_scene() -> Box<dyn Scene> { Grow::boxed(substrate, 60.0) }
pub(crate) fn abstractile_scene() -> Box<dyn Scene> { Grow::boxed(abstractile, 20.0) }
pub(crate) fn roots_scene() -> Box<dyn Scene> { Grow::boxed(roots, 18.0) }
pub(crate) fn aggregate_scene() -> Box<dyn Scene> { Grow::boxed(aggregate, 60.0) }
pub(crate) fn silk_scene() -> Box<dyn Scene> { Grow::boxed(silk, 30.0) }
pub(crate) fn coral_scene() -> Box<dyn Scene> { Grow::boxed(coral, 60.0) }
pub(crate) fn hopalong_scene() -> Box<dyn Scene> { Grow::boxed(hopalong, 25.0) }

/// A grid of squares filling the canvas: columns, rows and the square's size.
const GRID: (usize, usize) = (160, 90);

fn square(canvas: &mut Canvas, at: usize, colour: Rgb) {
    let (w, h) = size(canvas);
    let cell = (w / GRID.0 as f32).max(h / GRID.1 as f32);
    canvas.rect((at % GRID.0) as f32 * cell, (at / GRID.0) as f32 * cell, cell.ceil(), cell.ceil(), colour, 1.0);
}

/// The four squares beside one, the grid joining at its edges.
fn beside(at: usize) -> [usize; 4] {
    let (x, y, w, h) = (at % GRID.0, at / GRID.0, GRID.0, GRID.1);
    [y * w + (x + 1) % w, y * w + (x + w - 1) % w, (y + 1) % h * w + x, (y + h - 1) % h * w + x]
}

/// Griffeath's cyclic automaton: each colour is eaten by the next one.
fn demon(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    const KINDS: u16 = 14;
    if frame == 0 {
        state.cells = (0..GRID.0 * GRID.1).map(|_| dice.below(KINDS as usize) as u16).collect();
    }
    if frame.is_multiple_of(2) {
        let old = state.cells.clone();
        for (at, cell) in state.cells.iter_mut().enumerate() {
            let next = (old[at] + 1) % KINDS;
            if beside(at).iter().any(|&n| old[n] == next) {
                *cell = next;
            }
            square(canvas, at, rainbow(f32::from(*cell) / f32::from(KINDS)));
        }
    }
}

/// Colonies spreading over a dish until they meet.
fn petri(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    if frame == 0 {
        canvas.clear([0.03, 0.04, 0.05]);
        state.cells = vec![0; GRID.0 * GRID.1];
        for colony in 1..=9 {
            let at = dice.below(GRID.0 * GRID.1);
            state.cells[at] = colony;
        }
    }
    let old = state.cells.clone();
    for (at, cell) in state.cells.iter_mut().enumerate() {
        if *cell == 0 && dice.next() < 0.18 {
            let from = old[beside(at)[dice.below(4)]];
            if from != 0 {
                *cell = from;
                square(canvas, at, rainbow(f32::from(from) / 9.0).map(|v| v * (0.55 + 0.45 * dice.next())));
            }
        }
    }
}

/// Conway's game, with each living square coloured by its age.
fn cloud_life(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    if frame == 0 {
        canvas.clear([0.01, 0.01, 0.03]);
        state.cells = (0..GRID.0 * GRID.1).map(|_| u16::from(dice.next() < 0.3)).collect();
    }
    if !frame.is_multiple_of(3) {
        return;
    }
    let old = state.cells.clone();
    let (w, h) = GRID;
    canvas.darken(0.72);
    for (at, cell) in state.cells.iter_mut().enumerate() {
        let (x, y) = (at % w, at / w);
        let mut near = 0;
        for (dx, dy) in [(w - 1, h - 1), (0, h - 1), (1, h - 1), (w - 1, 0), (1, 0), (w - 1, 1), (0, 1), (1, 1)] {
            near += u16::from(old[(y + dy) % h * w + (x + dx) % w] > 0);
        }
        let lives = near == 3 || (near == 2 && old[at] > 0);
        *cell = if lives { (old[at] + 1).min(60) } else { 0 };
        if lives {
            square(canvas, at, rainbow(0.55 + f32::from(*cell) / 90.0));
        }
    }
    // A fresh patch now and then keeps the dish from settling.
    if frame.is_multiple_of(90) {
        let corner = dice.below(w * h);
        for k in 0..144 {
            if dice.next() < 0.4 {
                state.cells[(corner + k % 12 + k / 12 * w) % (w * h)] = 1;
            }
        }
    }
}

/// Gray and Scott's two chemicals, one feeding on the other.
fn reaction(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let many = GRID.0 * GRID.1;
    if frame == 0 {
        state.fields = vec![[1.0, 0.0]; many];
        for _ in 0..14 {
            let at = dice.below(many);
            for k in 0..36 {
                state.fields[(at + k % 6 + k / 6 * GRID.0) % many] = [0.5, 0.5];
            }
        }
    }
    for _ in 0..10 {
        let old = state.fields.clone();
        for (at, cell) in state.fields.iter_mut().enumerate() {
            let near = beside(at);
            let spread: [f32; 2] = std::array::from_fn(|k| near.iter().map(|&n| old[n][k]).sum::<f32>() / 4.0 - old[at][k]);
            let [a, b] = old[at];
            let eaten = a * b * b;
            *cell = [a + 0.8 * spread[0] - eaten + 0.037 * (1.0 - a), b + 0.4 * spread[1] + eaten - 0.097 * b];
        }
    }
    for (at, &[_, b]) in state.fields.iter().enumerate() {
        square(canvas, at, mix([0.02, 0.05, 0.14], rainbow(0.4 + b), b * 4.0));
    }
}

/// Lines that wind tightly in squares, never crossing.
fn squiral(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = GRID;
    if frame == 0 {
        canvas.clear([0.0; 3]);
        state.cells = vec![0; w * h];
        state.movers = vec![Mover::default(); 8];
    }
    let ahead = |at: usize, way: usize| beside(at)[[0, 2, 1, 3][way]];
    for m in &mut state.movers {
        for _ in 0..3 {
            let at = m.at.0 as usize;
            let way = m.age as usize % 4;
            // Turn one way when it can, else straight on, else the other way.
            let free = [1, 0, 3].iter().map(|t| (way + t) % 4).find(|&d| m.speed.0 > 0.0 && state.cells[ahead(at, d)] == 0);
            match free {
                Some(d) => {
                    let next = ahead(at, d);
                    let (w_px, h_px) = size(canvas);
                    let cell = (w_px / GRID.0 as f32).max(h_px / GRID.1 as f32);
                    let middle = |k: usize| (((k % GRID.0) as f32 + 0.5) * cell, ((k / GRID.0) as f32 + 0.5) * cell);
                    // No line is drawn across the screen where the grid joins.
                    let (from, to) = (middle(at), middle(next));
                    if (from.0 - to.0).abs() + (from.1 - to.1).abs() < cell * 1.5 {
                        canvas.line(from, to, cell * 0.2, m.colour, 1.0);
                    }
                    (m.at.0, m.age) = (next as f32, d as u32);
                    state.cells[next] = 1;
                }
                None => *m = Mover { at: (dice.below(w * h) as f32, 0.0), speed: (1.0, 0.0), colour: rainbow(dice.next()), age: dice.below(4) as u32 },
            }
        }
    }
}

/// A walk and its reflections, like an ink blot.
fn blot(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.94, 0.91, 0.83]);
        state.movers = (0..6).map(|i| Mover { at: (w / 2.0 - h * 0.05, h * (0.2 + 0.12 * i as f32)), colour: mix(rainbow(dice.next()), [0.0; 3], 0.75), ..Mover::default() }).collect();
    }
    for m in &mut state.movers {
        for _ in 0..30 {
            // Each walk is drawn gently back towards where it began.
            let home = (w / 2.0 - h * 0.14, h * 0.5);
            m.at.0 = (m.at.0 + (dice.next() - 0.5) * 9.0 - (m.at.0 - home.0) * 0.0012).min(w / 2.0);
            m.at.1 += (dice.next() - 0.5) * 9.0 - (m.at.1 - home.1) * 0.0012;
            for x in [m.at.0, w - m.at.0] {
                canvas.dot(x, m.at.1, 2.6, m.colour, 0.35);
            }
        }
    }
}

/// Worms that steer in slow curves and leave their tracks.
fn vermiculate(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.0; 3]);
        state.movers = (0..24).map(|i| Mover { at: (dice.next() * w, dice.next() * h), speed: (dice.next() * TAU, 0.0), colour: rainbow(i as f32 / 24.0), age: 0 }).collect();
    }
    for m in &mut state.movers {
        // The first figure of `speed` is the heading, the second its turning.
        m.speed.1 = (m.speed.1 + (dice.next() - 0.5) * 0.05).clamp(-0.14, 0.14);
        m.speed.0 += m.speed.1;
        let from = m.at;
        let to = (from.0 + m.speed.0.cos() * 2.6, from.1 + m.speed.0.sin() * 2.6);
        canvas.line(from, to, 2.0, m.colour, 1.0);
        m.at = (to.0.rem_euclid(w), to.1.rem_euclid(h));
    }
}

/// Lines growing from cell to neighbouring cell of a honeycomb.
fn hex_trail(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    const C: i32 = 34;
    const R: i32 = 22;
    let (w, _) = size(canvas);
    let step = w / (C as f32 - 2.0);
    let place = |x: i32, y: i32| ((x as f32 + 0.5 * (y & 1) as f32 - 1.0) * step, (y as f32 - 0.5) * step * 0.866);
    if frame == 0 {
        canvas.clear([0.01, 0.02, 0.04]);
        state.cells = vec![0; (C * R) as usize];
    }
    if !frame.is_multiple_of(2) {
        return;
    }
    // Start a new trail when every one has been walled in.
    if state.movers.is_empty() || frame.is_multiple_of(40) {
        let at = dice.below((C * R) as usize);
        if state.cells[at] == 0 {
            state.cells[at] = 1;
            state.movers.push(Mover { at: ((at as i32 % C) as f32, (at as i32 / C) as f32), colour: rainbow(dice.next()), ..Mover::default() });
        }
    }
    let mut grown = Vec::new();
    for m in &state.movers {
        let (x, y) = (m.at.0 as i32, m.at.1 as i32);
        let odd = y & 1;
        let near = [(x + 1, y), (x - 1, y), (x + odd, y + 1), (x + odd - 1, y + 1), (x + odd, y - 1), (x + odd - 1, y - 1)];
        let open: Vec<_> = near.into_iter().filter(|&(a, b)| a >= 0 && b >= 0 && a < C && b < R && state.cells[(b * C + a) as usize] == 0).collect();
        if open.is_empty() {
            continue;
        }
        let (a, b) = open[dice.below(open.len())];
        state.cells[(b * C + a) as usize] = 1;
        canvas.line(place(x, y), place(a, b), step * 0.14, m.colour, 1.0);
        grown.push(Mover { at: (a as f32, b as f32), ..*m });
        if grown.len() < 5 && dice.next() < 0.1 {
            grown.push(Mover { at: (x as f32, y as f32), ..*m });
        }
    }
    state.movers = grown;
}

/// Barnsley's fern, one dot at a time.
fn fern(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.0, 0.02, 0.02]);
        state.movers = vec![Mover::default()];
    }
    let Some(m) = state.movers.first_mut() else { return };
    let scale = h * 0.092;
    for _ in 0..350 {
        let (x, y) = m.at;
        let pick = dice.next();
        m.at = if pick < 0.01 {
            (0.0, 0.16 * y)
        } else if pick < 0.86 {
            (0.85 * x + 0.04 * y, -0.04 * x + 0.85 * y + 1.6)
        } else if pick < 0.93 {
            (0.2 * x - 0.26 * y, 0.23 * x + 0.22 * y + 1.6)
        } else {
            (-0.15 * x + 0.28 * y, 0.26 * x + 0.24 * y + 0.44)
        };
        canvas.blend((w / 2.0 + m.at.0 * scale) as i32, (h * 0.96 - m.at.1 * scale) as i32, [0.25, 0.9, 0.4], 0.7);
    }
}

pub(crate) fn demon_scene() -> Box<dyn Scene> { Grow::boxed(demon, 45.0) }
pub(crate) fn petri_scene() -> Box<dyn Scene> { Grow::boxed(petri, 20.0) }
pub(crate) fn cloud_life_scene() -> Box<dyn Scene> { Grow::boxed(cloud_life, 60.0) }
pub(crate) fn reaction_scene() -> Box<dyn Scene> { Grow::boxed(reaction, 45.0) }
pub(crate) fn squiral_scene() -> Box<dyn Scene> { Grow::boxed(squiral, 30.0) }
pub(crate) fn blot_scene() -> Box<dyn Scene> { Grow::boxed(blot, 15.0) }
pub(crate) fn vermiculate_scene() -> Box<dyn Scene> { Grow::boxed(vermiculate, 30.0) }
pub(crate) fn hex_trail_scene() -> Box<dyn Scene> { Grow::boxed(hex_trail, 30.0) }
pub(crate) fn fern_scene() -> Box<dyn Scene> { Grow::boxed(fern, 30.0) }

/// A grid cell's middle and size, for drawings made on `GRID`.
fn middle_of(canvas: &Canvas, at: usize) -> ((f32, f32), f32) {
    let (w, h) = size(canvas);
    let cell = (w / GRID.0 as f32).max(h / GRID.1 as f32);
    ((((at % GRID.0) as f32 + 0.5) * cell, ((at / GRID.0) as f32 + 0.5) * cell), cell)
}

/// A maze dug by going on until stuck, then backing up.
fn maze_carver(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    const C: usize = 64;
    const R: usize = 36;
    let cell = (w / C as f32).min(h / R as f32);
    let place = |at: usize| (((at % C) as f32 + 0.5) * cell, ((at / C) as f32 + 0.5) * cell);
    if frame == 0 {
        canvas.clear([0.05, 0.05, 0.12]);
        state.cells = vec![0; C * R];
        let start = dice.below(C * R);
        state.cells[start] = 1;
        state.movers = vec![Mover { age: start as u32, ..Mover::default() }];
    }
    for _ in 0..4 {
        let Some(top) = state.movers.last() else { return };
        let at = top.age as usize;
        let (x, y) = (at % C, at / C);
        let near: Vec<usize> = [(x + 1 < C).then(|| at + 1), (x > 0).then(|| at - 1), (y + 1 < R).then(|| at + C), (y > 0).then(|| at - C)].into_iter().flatten().filter(|&n| state.cells[n] == 0).collect();
        if near.is_empty() {
            state.movers.pop();
            canvas.dot(place(at).0, place(at).1, cell * 0.14, rainbow(0.55), 1.0);
            continue;
        }
        let next = near[dice.below(near.len())];
        state.cells[next] = 1;
        canvas.line(place(at), place(next), cell * 0.3, rainbow(state.movers.len() as f32 / 600.0 + 0.45), 1.0);
        state.movers.push(Mover { age: next as u32, ..Mover::default() });
    }
}

/// Grains dropped on one spot, each pile of four spilling to its neighbours.
fn sandpile(state: &mut State, canvas: &mut Canvas, _: &mut Dice, frame: u32) {
    let many = GRID.0 * GRID.1;
    if frame == 0 {
        canvas.clear([0.02, 0.02, 0.06]);
        state.cells = vec![0; many];
    }
    state.cells[GRID.1 / 2 * GRID.0 + GRID.0 / 2] += 60;
    for _ in 0..60 {
        let mut still = true;
        for at in 0..many {
            if state.cells[at] >= 4 {
                still = false;
                state.cells[at] -= 4;
                let (x, y) = (at % GRID.0, at / GRID.0);
                if x > 0 { state.cells[at - 1] += 1; }
                if x + 1 < GRID.0 { state.cells[at + 1] += 1; }
                if y > 0 { state.cells[at - GRID.0] += 1; }
                if y + 1 < GRID.1 { state.cells[at + GRID.0] += 1; }
            }
        }
        if still {
            break;
        }
    }
    let colours = [[0.02, 0.02, 0.06], [0.15, 0.3, 0.75], [0.95, 0.7, 0.2], [0.85, 0.2, 0.35]];
    for at in 0..many {
        square(canvas, at, colours[(state.cells[at] as usize).min(3)]);
    }
}

/// Ants that follow a longer rule than Langton's: right, right, left, left.
fn turmite(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let many = GRID.0 * GRID.1;
    if frame == 0 {
        canvas.clear([0.0; 3]);
        state.cells = vec![0; many];
        state.movers = (0..3).map(|_| Mover { at: (dice.below(many) as f32, 0.0), age: dice.below(4) as u32, ..Mover::default() }).collect();
    }
    for m in &mut state.movers {
        for _ in 0..60 {
            let at = m.at.0 as usize;
            let kind = state.cells[at];
            m.age = (m.age + if kind < 2 { 1 } else { 3 }) % 4;
            state.cells[at] = (kind + 1) % 4;
            square(canvas, at, [[0.0; 3], [0.2, 0.8, 0.6], [0.95, 0.75, 0.2], [0.8, 0.25, 0.75]][state.cells[at] as usize]);
            m.at.0 = beside(at)[[3, 0, 2, 1][m.age as usize]] as f32;
        }
    }
}

/// Trees grow, lightning strikes and fire runs through them.
fn forest_fire(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let many = GRID.0 * GRID.1;
    if frame == 0 {
        state.cells = (0..many).map(|_| u16::from(dice.next() < 0.5)).collect();
    }
    if !frame.is_multiple_of(3) {
        return;
    }
    let old = state.cells.clone();
    for (at, cell) in state.cells.iter_mut().enumerate() {
        *cell = match old[at] {
            0 => u16::from(dice.next() < 0.006),
            1 if beside(at).iter().any(|&n| old[n] == 2) || dice.next() < 0.00002 => 2,
            1 => 1,
            _ => 0,
        };
        let colour = [[0.1, 0.07, 0.05], [0.1, 0.5, 0.18], [1.0, 0.6, 0.1]][*cell as usize];
        square(canvas, at, colour);
    }
}

/// Canvases of black lines and blocks of red, blue and yellow.
fn mondrian(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.94, 0.93, 0.88]);
        state.fields = vec![[0.0, 0.0], [w, h]];
    }
    if !frame.is_multiple_of(12) || state.fields.len() > 56 {
        return;
    }
    // Split the largest block that is left.
    let area = |k: usize| (state.fields[k * 2 + 1][0] - state.fields[k * 2][0]) * (state.fields[k * 2 + 1][1] - state.fields[k * 2][1]);
    let Some(k) = (0..state.fields.len() / 2).max_by(|&a, &b| area(a).total_cmp(&area(b))) else { return };
    let (low, high) = (state.fields[k * 2], state.fields[k * 2 + 1]);
    let axis = usize::from(high[0] - low[0] < high[1] - low[1]);
    let cut = low[axis] + (high[axis] - low[axis]) * (0.3 + 0.4 * dice.next());
    let (mut first, mut second) = (high, low);
    (first[axis], second[axis]) = (cut, cut);
    state.fields[k * 2 + 1] = first;
    state.fields.extend([second, high]);
    for (a, b) in [(low, first), (second, high)] {
        let pick = dice.below(9);
        let colour = [[0.85, 0.12, 0.1], [0.08, 0.22, 0.65], [0.97, 0.8, 0.1]].get(pick).copied().unwrap_or([0.94, 0.93, 0.88]);
        canvas.rect(a[0], a[1], b[0] - a[0], b[1] - a[1], [0.06; 3], 1.0);
        canvas.rect(a[0] + 4.0, a[1] + 4.0, b[0] - a[0] - 8.0, b[1] - a[1] - 8.0, colour, 1.0);
    }
}

/// Forked bolts that leave a fading glow.
fn lightning(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.03, 0.02, 0.08]);
    }
    canvas.darken(0.95);
    if frame % 16 != 1 {
        return;
    }
    state.movers = vec![Mover { at: (w * (0.15 + 0.7 * dice.next()), 0.0), age: 40, ..Mover::default() }];
    while let Some(mut m) = state.movers.pop() {
        while m.age > 0 && m.at.1 < h {
            let to = (m.at.0 + (dice.next() - 0.5) * 46.0 + m.speed.0, m.at.1 + 8.0 + dice.next() * 18.0);
            canvas.line(m.at, to, 1.0 + m.age as f32 * 0.07, [0.85, 0.87, 1.0], 1.0);
            (m.at, m.age) = (to, m.age - 1);
            if dice.next() < 0.09 && state.movers.len() < 12 {
                state.movers.push(Mover { speed: ((dice.next() - 0.5) * 30.0, 0.0), age: m.age / 2, ..m });
            }
        }
    }
}

/// A tree that forks again and again, season after season.
fn branching(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.03, 0.05, 0.1]);
        state.movers = vec![Mover { at: (w / 2.0, h), speed: (-std::f32::consts::FRAC_PI_2, h * 0.24), age: 0, ..Mover::default() }];
    }
    if !frame.is_multiple_of(14) {
        return;
    }
    let mut next = Vec::new();
    // `speed` holds the heading and the length of the coming branch.
    for m in &state.movers {
        let to = (m.at.0 + m.speed.0.cos() * m.speed.1, m.at.1 + m.speed.0.sin() * m.speed.1);
        let wide = (6.0 - m.age as f32 * 0.7).max(0.7);
        canvas.line(m.at, to, wide, mix([0.5, 0.32, 0.2], [0.35, 0.75, 0.3], m.age as f32 / 8.0), 1.0);
        if m.age >= 8 {
            canvas.dot(to.0, to.1, 3.0, rainbow(0.9 + dice.next() * 0.1), 0.9);
            continue;
        }
        for side in [-1.0, 1.0] {
            let lean = m.speed.0 + side * (0.25 + dice.next() * 0.35);
            next.push(Mover { at: to, speed: (lean, m.speed.1 * (0.68 + dice.next() * 0.14)), age: m.age + 1, ..*m });
        }
    }
    state.movers = next;
}

/// Circles that swell until they meet another.
fn packing(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.04, 0.03, 0.07]);
    }
    let mut placed = 0;
    for _ in 0..600 {
        if placed == 3 {
            break;
        }
        let (x, y) = (dice.next() * w, dice.next() * h);
        let room = state.movers.iter().map(|m| (x - m.at.0).hypot(y - m.at.1) - m.speed.0).fold(h * 0.16, f32::min) - 2.0;
        if room >= 3.0 {
            state.movers.push(Mover { at: (x, y), speed: (room, 0.0), ..Mover::default() });
            canvas.dot(x, y, room, rainbow(room.ln() * 0.21 + 0.4), 1.0);
            canvas.dot(x, y, room * 0.55, [0.04, 0.03, 0.07], 0.45);
            placed += 1;
        }
    }
}

/// A pen on a wheel rolling inside a ring, one drawing laid on another.
fn spiro(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.02, 0.02, 0.05]);
    }
    if frame.is_multiple_of(90) {
        let wheel = 0.18 + dice.next() * 0.55;
        state.movers = vec![Mover { speed: (wheel, 0.25 + dice.next() * 0.75), colour: rainbow(dice.next()), age: frame, ..Mover::default() }];
    }
    let Some(m) = state.movers.first() else { return };
    let (wheel, pen) = m.speed;
    let at = |t: f32| {
        let (out, roll) = (1.0 - wheel, (1.0 - wheel) / wheel * t);
        let reach = h * 0.46 / (out + pen * wheel).max(1.0);
        (w / 2.0 + (out * t.cos() + pen * wheel * roll.cos()) * reach, h / 2.0 + (out * t.sin() - pen * wheel * roll.sin()) * reach)
    };
    let from = (frame - m.age) as f32 * 0.55;
    for i in 0..10 {
        canvas.line(at(from + i as f32 * 0.055), at(from + (i + 1) as f32 * 0.055), 0.6, m.colour, 0.8);
    }
}

/// Paint flicked and dribbled over a canvas.
fn drip(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.9, 0.86, 0.76]);
    }
    if frame.is_multiple_of(24) {
        let colours = [[0.05; 3], [0.75, 0.12, 0.1], [0.1, 0.25, 0.55], [0.95, 0.7, 0.1], [0.96; 3], [0.15, 0.45, 0.35]];
        let a = dice.next() * TAU;
        state.movers = vec![Mover { at: (dice.next() * w, dice.next() * h), speed: (a.cos() * 9.0, a.sin() * 9.0), colour: colours[dice.below(6)], ..Mover::default() }];
    }
    let Some(m) = state.movers.first_mut() else { return };
    for _ in 0..9 {
        let from = m.at;
        m.speed = (m.speed.0 * 0.96 + (dice.next() - 0.5) * 5.0, m.speed.1 * 0.96 + (dice.next() - 0.5) * 5.0);
        m.at = (from.0 + m.speed.0, from.1 + m.speed.1);
        // Slow strokes pool thicker than fast ones.
        canvas.line(from, m.at, (5.0 - m.speed.0.hypot(m.speed.1) * 0.35).max(0.8), m.colour, 0.95);
        if dice.next() < 0.12 {
            canvas.dot(from.0 + (dice.next() - 0.5) * 60.0, from.1 + (dice.next() - 0.5) * 60.0, 1.0 + dice.next() * 4.0, m.colour, 0.9);
        }
    }
}

/// The attractors of Peter de Jong and Clifford Pickover.
fn attractor(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32, clifford: bool) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.0; 3]);
        // Figures known to spread into a full shape, shaken a little.
        let sets: [[f32; 4]; 3] = if clifford {
            [[-1.4, 1.6, 1.0, 0.7], [1.7, 1.7, 0.6, 1.2], [-1.7, 1.3, -0.1, -1.21]]
        } else {
            [[1.4, -2.3, 2.4, -2.1], [-2.0, -2.0, -1.2, 2.0], [2.01, -2.53, 1.61, -0.33]]
        };
        let pick = sets[dice.below(3)].map(|v| v + (dice.next() - 0.5) * 0.08);
        state.fields = vec![[pick[0], pick[1]], [pick[2], pick[3]]];
        state.movers = vec![Mover { at: (0.1, 0.1), ..Mover::default() }];
    }
    let &[[a, b], [c, d]] = state.fields.as_slice() else { return };
    let Some(m) = state.movers.first_mut() else { return };
    let reach = if clifford { h * 0.46 / (1.0 + c.abs().max(d.abs())) } else { h * 0.23 };
    for _ in 0..1100 {
        let (x, y) = m.at;
        m.at = if clifford { ((a * y).sin() + c * (a * x).cos(), (b * x).sin() + d * (b * y).cos()) } else { ((a * y).sin() - (b * x).cos(), (c * x).sin() - (d * y).cos()) };
        let hue = if clifford { 0.55 + y * 0.12 } else { 0.05 + x * 0.14 };
        canvas.blend((w / 2.0 + m.at.0 * reach) as i32, (h / 2.0 + m.at.1 * reach) as i32, rainbow(hue), 0.22);
    }
}

fn de_jong(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    attractor(state, canvas, dice, frame, false);
}

fn clifford(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    attractor(state, canvas, dice, frame, true);
}

/// Ice feathering out with six-fold symmetry.
fn frost(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    if frame == 0 {
        canvas.clear([0.01, 0.04, 0.1]);
        state.movers = vec![Mover { speed: (0.0, 0.0), age: 44, ..Mover::default() }];
    }
    if !frame.is_multiple_of(3) {
        return;
    }
    let mut next = Vec::new();
    for m in &state.movers {
        let to = (m.at.0 + m.speed.0.cos() * 6.0, m.at.1 + m.speed.0.sin() * 6.0);
        // One twig drawn twelve times, turned and mirrored.
        for k in 0..6 {
            for side in [1.0, -1.0] {
                let turn = |p: (f32, f32)| {
                    let (s, c) = (k as f32 * TAU / 6.0).sin_cos();
                    (w / 2.0 + (p.0 * c - p.1 * side * s) * h / 600.0, h / 2.0 + (p.0 * s + p.1 * side * c) * h / 600.0)
                };
                canvas.line(turn(m.at), turn(to), 0.5 + m.age as f32 * 0.03, [0.75, 0.92, 1.0], 0.9);
            }
        }
        if m.age > 1 {
            next.push(Mover { at: to, age: m.age - 1, ..*m });
            if dice.next() < 0.16 && next.len() < 40 {
                next.push(Mover { at: to, speed: (m.speed.0 + PI / 3.0, 0.0), age: m.age / 2, ..*m });
            }
        }
    }
    state.movers = next;
}

/// Squares opened at random until a path runs from top to bottom.
fn percolation(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let many = GRID.0 * GRID.1;
    if frame == 0 {
        canvas.clear([0.05, 0.05, 0.08]);
        state.cells = vec![0; many];
    }
    // 1 is open, 2 is wet: reached by water from the top.
    for _ in 0..70 {
        let at = dice.below(many);
        if state.cells[at] == 0 && state.reach == 0.0 {
            let wet = at < GRID.0 || beside(at).iter().any(|&n| state.cells[n] == 2 && n.abs_diff(at) <= GRID.0);
            state.cells[at] = 1;
            square(canvas, at, [0.45, 0.45, 0.52]);
            let mut spread = if wet { vec![at] } else { Vec::new() };
            while let Some(p) = spread.pop() {
                if state.cells[p] != 1 {
                    continue;
                }
                state.cells[p] = 2;
                square(canvas, p, [0.15, 0.6, 1.0]);
                if p / GRID.0 == GRID.1 - 1 {
                    state.reach = 1.0;
                }
                let (x, y) = (p % GRID.0, p / GRID.0);
                spread.extend([(x > 0).then(|| p - 1), (x + 1 < GRID.0).then(|| p + 1), (y > 0).then(|| p - GRID.0), (y + 1 < GRID.1).then(|| p + GRID.0)].into_iter().flatten().filter(|&n| state.cells[n] == 1));
            }
        }
    }
}

/// Tracks and pads, as on a circuit board.
fn circuit(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    if frame == 0 {
        canvas.clear([0.01, 0.16, 0.1]);
        state.cells = vec![0; GRID.0 * GRID.1];
    }
    for _ in 0..2 {
        let mut at = dice.below(GRID.0 * GRID.1);
        let mut way = dice.below(4);
        if state.cells[at] != 0 {
            continue;
        }
        let (from, cell) = middle_of(canvas, at);
        let gold = [0.95, 0.75, 0.3];
        canvas.dot(from.0, from.1, cell * 0.45, gold, 1.0);
        state.cells[at] = 1;
        for step in 0..6 + dice.below(22) {
            if step % 5 == 4 && dice.next() < 0.6 {
                way = (way + if dice.next() < 0.5 { 1 } else { 3 }) % 4;
            }
            let next = beside(at)[[0, 2, 1, 3][way]];
            let (a, b) = (middle_of(canvas, at).0, middle_of(canvas, next).0);
            if state.cells[next] != 0 || (a.0 - b.0).abs() + (a.1 - b.1).abs() > cell * 1.5 {
                break;
            }
            canvas.line(a, b, cell * 0.16, [0.3, 0.8, 0.45], 1.0);
            state.cells[next] = 1;
            at = next;
        }
        let (end, _) = middle_of(canvas, at);
        canvas.dot(end.0, end.1, cell * 0.4, gold, 1.0);
        canvas.dot(end.0, end.1, cell * 0.16, [0.02; 3], 1.0);
    }
}

/// A floor of triangles, each tinted as it is laid.
fn mosaic(state: &mut State, canvas: &mut Canvas, dice: &mut Dice, frame: u32) {
    let (w, h) = size(canvas);
    let side = h / 10.0;
    let tall = side * 0.866;
    let (columns, rows) = ((w / side * 2.0) as usize + 3, (h / tall) as usize + 1);
    if frame == 0 {
        canvas.clear([0.03; 3]);
        state.reach = dice.next();
    }
    for _ in 0..4 {
        let (column, row) = (dice.below(columns), dice.below(rows));
        let x = (column as f32 - 1.0) * side / 2.0;
        let y = row as f32 * tall;
        let up = (column + row) % 2 == 0;
        let corners = if up { [(x, y + tall), (x + side, y + tall), (x + side / 2.0, y)] } else { [(x, y), (x + side, y), (x + side / 2.0, y + tall)] };
        let hue = state.reach + noise(x * 0.004, y * 0.004 + frame as f32 * 0.002) * 0.6;
        canvas.polygon(&corners, rainbow(hue).map(|v| v * (0.45 + 0.55 * dice.next())), 1.0);
    }
}

pub(crate) fn maze_carver_scene() -> Box<dyn Scene> { Grow::boxed(maze_carver, 45.0) }
pub(crate) fn sandpile_scene() -> Box<dyn Scene> { Grow::boxed(sandpile, 60.0) }
pub(crate) fn turmite_scene() -> Box<dyn Scene> { Grow::boxed(turmite, 40.0) }
pub(crate) fn forest_fire_scene() -> Box<dyn Scene> { Grow::boxed(forest_fire, 90.0) }
pub(crate) fn mondrian_scene() -> Box<dyn Scene> { Grow::boxed(mondrian, 20.0) }
pub(crate) fn lightning_scene() -> Box<dyn Scene> { Grow::boxed(lightning, 60.0) }
pub(crate) fn branching_scene() -> Box<dyn Scene> { Grow::boxed(branching, 12.0) }
pub(crate) fn packing_scene() -> Box<dyn Scene> { Grow::boxed(packing, 25.0) }
pub(crate) fn spiro_scene() -> Box<dyn Scene> { Grow::boxed(spiro, 30.0) }
pub(crate) fn drip_scene() -> Box<dyn Scene> { Grow::boxed(drip, 40.0) }
pub(crate) fn de_jong_scene() -> Box<dyn Scene> { Grow::boxed(de_jong, 20.0) }
pub(crate) fn clifford_scene() -> Box<dyn Scene> { Grow::boxed(clifford, 20.0) }
pub(crate) fn frost_scene() -> Box<dyn Scene> { Grow::boxed(frost, 14.0) }
pub(crate) fn percolation_scene() -> Box<dyn Scene> { Grow::boxed(percolation, 30.0) }
pub(crate) fn circuit_scene() -> Box<dyn Scene> { Grow::boxed(circuit, 30.0) }
pub(crate) fn mosaic_scene() -> Box<dyn Scene> { Grow::boxed(mosaic, 30.0) }
