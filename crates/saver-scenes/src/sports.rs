//! Sports and flying.

use crate::anim::{bone, caption, joint, keys, lerp, smooth, Athlete, SKIN};
use crate::art::{cloud, mix, Backdrop};
use crate::draw::{font, text, Mask, Rgb};
use crate::games::steps;
use crate::{hash, pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;
use std::f32::consts::{PI, TAU};

/// A line of words that is drawn again only when it changes.
#[derive(Default)]
struct Words(Option<(String, Mask)>);

impl Words {
    fn show(&mut self, canvas: &mut Canvas, line: &str, size: f32, y: f32, colour: [f32; 3]) {
        if self.0.as_ref().is_none_or(|w| w.0 != line) {
            self.0 = font().map(|f| (line.into(), text(f, line, size)));
        }
        if let Some((_, mask)) = &self.0 {
            let x = (canvas.width as i32 - mask.width as i32) / 2;
            let pad = mask.height as f32 * 0.35;
            let (left, wide) = (x as f32 - pad, mask.width as f32 + pad * 2.0);
            canvas.rect(left, y - 2.0, wide, mask.height as f32, [0.0; 3], 0.55);
            canvas.rect(left, y - 2.0 + mask.height as f32, wide, 3.0, colour, 0.8);
            canvas.stamp(mask, x + 2, y as i32 + 2, [0.0; 3]);
            canvas.stamp(mask, x, y as i32, colour);
        }
    }
}

macro_rules! shown {
    () => {
        fn settings(&self) -> AsciiSettings {
            pixel_look()
        }
    };
}

/// Pool: a cue ball, racks of coloured balls and six pockets.
#[derive(Default)]
pub struct Billiards {
    size: (f32, f32),
    /// Position and velocity; the first is the cue ball.
    balls: Vec<([f32; 2], [f32; 2])>,
    shots: i32,
    potted: u32,
    words: Words,
    backdrop: Backdrop,
    /// The shot being lined up: its direction, strength and time left.
    aiming: Option<(f32, f32, f32)>,
    done: f32,
}

impl Billiards {
    fn rack(&mut self) {
        let (w, h) = self.size;
        let gap = h * 0.052;
        self.balls = vec![([w * 0.27, h / 2.0], [0.0; 2])];
        for column in 0..5 {
            for k in 0..=column {
                let x = w * 0.62 + column as f32 * gap * 0.9;
                let y = h / 2.0 + (k as f32 - column as f32 / 2.0) * gap * 1.05;
                self.balls.push(([x, y], [0.0; 2]));
            }
        }
    }

    fn pockets(&self) -> [[f32; 2]; 6] {
        let (w, h) = self.size;
        let (l, r, t, b) = (w * 0.07, w * 0.93, h * 0.13, h * 0.91);
        [[l, t], [w / 2.0, t], [r, t], [l, b], [w / 2.0, b], [r, b]]
    }

    fn shoot(&mut self) {
        self.shots += 1;
        if self.balls.len() < 2 {
            self.rack();
        }
        let target = 1 + (hash(self.shots, 1) * (self.balls.len() - 1) as f32) as usize % (self.balls.len() - 1);
        let (cue, aim) = (self.balls[0].0, self.balls[target].0);
        let angle = (aim[1] - cue[1]).atan2(aim[0] - cue[0]) + (hash(self.shots, 2) - 0.5) * 0.06;
        let power = self.size.1 * (1.6 + hash(self.shots, 3));
        self.aiming = Some((angle, power, 0.9));
    }

    fn step(&mut self, seconds: f32) {
        let (w, h) = self.size;
        let radius = h * 0.024;
        if let Some((angle, power, left)) = self.aiming {
            if left > seconds {
                self.aiming = Some((angle, power, left - seconds));
            } else {
                self.aiming = None;
                self.balls[0].1 = [angle.cos() * power, angle.sin() * power];
            }
            return;
        }
        if self.balls.iter().all(|b| b.1[0].hypot(b.1[1]) < 4.0) {
            self.shoot();
        }
        for (at, speed) in &mut self.balls {
            for i in 0..2 {
                at[i] += speed[i] * seconds;
                speed[i] *= 1.0 - 0.7 * seconds;
            }
            let drag = 18.0 * seconds;
            let now = speed[0].hypot(speed[1]);
            let keep = if now > drag { (now - drag) / now } else { 0.0 };
            *speed = [speed[0] * keep, speed[1] * keep];
            for (i, low, high) in [(0, w * 0.07 + radius, w * 0.93 - radius), (1, h * 0.13 + radius, h * 0.91 - radius)] {
                if at[i] < low || at[i] > high {
                    at[i] = at[i].clamp(low, high);
                    speed[i] = -speed[i] * 0.9;
                }
            }
        }
        for a in 0..self.balls.len() {
            for b in a + 1..self.balls.len() {
                let dx = self.balls[b].0[0] - self.balls[a].0[0];
                let dy = self.balls[b].0[1] - self.balls[a].0[1];
                let apart = dx.hypot(dy);
                if apart >= radius * 2.0 || apart < 0.001 {
                    continue;
                }
                let (nx, ny) = (dx / apart, dy / apart);
                let push = (radius * 2.0 - apart) / 2.0;
                let closing = (self.balls[a].1[0] - self.balls[b].1[0]) * nx
                    + (self.balls[a].1[1] - self.balls[b].1[1]) * ny;
                for (i, sign) in [(a, -1.0), (b, 1.0)] {
                    self.balls[i].0[0] += sign * nx * push;
                    self.balls[i].0[1] += sign * ny * push;
                    if closing > 0.0 {
                        self.balls[i].1[0] += sign * nx * closing * 0.96;
                        self.balls[i].1[1] += sign * ny * closing * 0.96;
                    }
                }
            }
        }
        let pockets = self.pockets();
        let inside = |at: [f32; 2]| pockets.iter().any(|p| (at[0] - p[0]).hypot(at[1] - p[1]) < radius * 2.1);
        if inside(self.balls[0].0) {
            self.balls[0] = ([w * 0.27, h / 2.0], [0.0; 2]);
        }
        let before = self.balls.len();
        let mut first = true;
        self.balls.retain(|b| std::mem::take(&mut first) || !inside(b.0));
        self.potted += (before - self.balls.len()) as u32;
    }
}

impl Scene for Billiards {
    shown!();

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.size = (canvas.width as f32, canvas.height as f32);
        self.words = Words::default();
        self.rack();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        for _ in 0..steps(&mut self.done, time, 240.0) {
            self.step(1.0 / 240.0);
        }
        let (w, h) = self.size;
        let pockets = self.pockets();
        self.backdrop.lay(canvas, 1, |canvas| table(canvas, w, h, &pockets));
        let radius = h * 0.024;
        for (at, _) in &self.balls {
            canvas.shadow(at[0] + 7.0, at[1] + 8.0, radius * 1.2, radius * 1.1, 0.45);
        }
        for (i, (at, _)) in self.balls.iter().enumerate() {
            let (colour, striped) = if i == 0 {
                ([0.97, 0.96, 0.9], false)
            } else {
                const PAINT: [Rgb; 7] = [
                    [0.98, 0.78, 0.05], [0.1, 0.3, 0.85], [0.88, 0.12, 0.1], [0.45, 0.15, 0.6],
                    [1.0, 0.45, 0.05], [0.05, 0.55, 0.25], [0.55, 0.08, 0.12],
                ];
                if i == 8 { ([0.06; 3], false) } else { (PAINT[(i - 1) % 7], i > 8) }
            };
            canvas.sphere_with(at[0], at[1], radius, (-1.0, -1.0), |dx, dy| {
                if striped && dy.abs() > 0.5 {
                    [0.95; 3]
                } else if i > 0 && dx.hypot(dy) < 0.34 {
                    [0.96; 3]
                } else {
                    colour
                }
            });
        }
        if let Some((angle, _, left)) = self.aiming {
            let cue = self.balls[0].0;
            // Drawn back, then struck.
            let back = radius * 1.8 + h * 0.07 * (left / 0.9 * std::f32::consts::PI).sin().max(0.0);
            let at = |far: f32| (cue[0] - angle.cos() * far, cue[1] - angle.sin() * far);
            canvas.line(at(back), at(back + h * 0.55), 5.0, [0.86, 0.66, 0.4], 1.0);
            canvas.line(at(back + h * 0.36), at(back + h * 0.55), 6.0, [0.25, 0.12, 0.08], 1.0);
            canvas.line(at(back), at(back + 8.0), 5.0, [0.35, 0.6, 0.9], 1.0);
            for dot in 1..9 {
                let (x, y) = at(-radius * 2.0 * dot as f32);
                canvas.dot(x, y, 2.5, [1.0; 3], 0.55 - dot as f32 * 0.055);
            }
        }
        let line = format!("Potted {}", self.potted);
        self.words.show(canvas, &line, h * 0.05, 6.0, [1.0, 0.86, 0.45]);
    }
}

fn table(canvas: &mut Canvas, w: f32, h: f32, pockets: &[[f32; 2]; 6]) {
    canvas.paint(|x, y| mix([0.16, 0.07, 0.1], [0.02, 0.01, 0.03], (x - 0.5).hypot(y - 0.5) * 1.6));
    canvas.shadow(w / 2.0, h * 0.55, w * 0.55, h * 0.5, 0.6);
    // Wood with a grain, then a brass edge.
    for y in (h * 0.075) as i32..(h * 0.965) as i32 {
        for x in (w * 0.035) as i32..(w * 0.965) as i32 {
            let grain = cloud(x as f32 * 0.012, y as f32 * 0.16);
            canvas.blend(x, y, mix([0.23, 0.09, 0.03], [0.55, 0.27, 0.11], grain), 1.0);
        }
    }
    canvas.rect(w * 0.035, h * 0.075, w * 0.93, 4.0, [1.0, 0.75, 0.45], 0.5);
    canvas.rect(w * 0.058, h * 0.112, w * 0.884, h * 0.816, [0.02, 0.28, 0.2], 1.0);
    // Felt, brightest under the lamp.
    for y in (h * 0.13) as i32..(h * 0.91) as i32 {
        for x in (w * 0.07) as i32..(w * 0.93) as i32 {
            let far = ((x as f32 / w - 0.5) * 1.5).hypot(y as f32 / h - 0.52);
            let felt = mix([0.08, 0.66, 0.45], [0.01, 0.3, 0.24], far * 1.5);
            canvas.blend(x, y, felt.map(|c| c + (hash(x, y) - 0.5) * 0.035), 1.0);
        }
    }
    for i in 0..3 {
        for x in [0.285, 0.5, 0.715] {
            canvas.dot(w * x, h * [0.094, 0.52, 0.946][i], if i == 1 { 0.0 } else { 4.0 }, [0.95, 0.9, 0.75], 1.0);
        }
    }
    canvas.line((w * 0.27, h * 0.13), (w * 0.27, h * 0.91), 0.8, [0.8, 1.0, 0.9], 0.25);
    for p in pockets {
        canvas.dot(p[0], p[1], h * 0.053, [0.8, 0.6, 0.25], 1.0);
        canvas.dot(p[0], p[1], h * 0.044, [0.05, 0.03, 0.02], 1.0);
        canvas.glow(p[0], p[1] - 4.0, h * 0.04, [0.0; 3], 1.0);
    }
}

/// How many of the earlier tries in this round went in.
fn tally(round: i32, tries: i32, went_in: impl Fn(i32) -> bool) -> usize {
    (0..tries).filter(|&n| went_in(round * 10 + n)).count()
}

/// Five penalty kicks against a diving keeper, marked up at the side.
#[derive(Default)]
pub struct Penalty {
    backdrop: Backdrop,
}

const KICKS: i32 = 5;
/// How long a kick takes, and how long the result of a round is shown.
const KICK: f32 = 3.8;
const RESULT: f32 = 3.0;
/// When the boot meets the ball, and how long it is in the air.
const STRIKE: f32 = 1.45;
const FLIGHT: f32 = 0.55;

/// What becomes of a kick: the side it goes to, the keeper's guess, whether
/// it goes wide of the frame, each side being -1, 0 or 1.
fn kick_of(kick: i32) -> (i32, i32, bool) {
    let aim = (hash(kick, 1) * 3.0).min(2.0) as i32 - 1;
    let dive = if hash(kick, 4) < 0.25 { aim } else { (hash(kick, 2) * 3.0).min(2.0) as i32 - 1 };
    (aim, dive, aim != dive && hash(kick, 5) < 0.12)
}

fn scored(kick: i32) -> bool {
    let (aim, dive, wide) = kick_of(kick);
    aim != dive && !wide
}

impl Scene for Penalty {
    shown!();

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.backdrop = Backdrop::default();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let (w, h) = (canvas.width as f32, canvas.height as f32);
        let long = KICK * KICKS as f32 + RESULT;
        let round = (time / long).floor() as i32;
        let within = time.rem_euclid(long);
        let number = ((within / KICK) as i32).min(KICKS - 1);
        // The last kick stays as it ended while the result is up.
        let t = within - number as f32 * KICK;
        let first = round.wrapping_mul(KICKS);
        let kick = first.wrapping_add(number);
        let (aim, dive, wide) = kick_of(kick);
        // The board takes the right hand edge; the goal the rest.
        let board = (h * 0.24).min(w * 0.3);
        let room = w - board - 16.0;
        let half = (room * 0.45).min(h * 0.5);
        let cx = (w / 2.0).min(room - half - 6.0);
        let u = h.min(half * 2.0);
        // A narrow screen gets a lower goal, keeping its shape.
        let foot = h * 0.62;
        let top = foot - (h * 0.42).min(half * 1.1);
        self.backdrop.lay(canvas, 1, |canvas| pitch(canvas, w, h, cx, half, top));
        // Heights in the goal, given as if it filled a wide screen.
        let in_goal = |y: f32| top + (y - 0.2) / 0.42 * (foot - top);
        let flight = ((t - STRIKE) / FLIGHT).clamp(0.0, 1.0);
        let after = (t - STRIKE - FLIGHT).max(0.0);

        // Where the ball is bound.
        let side = aim as f32;
        let height = if aim == 0 { 0.31 + 0.07 * hash(kick, 3) } else { 0.29 + 0.22 * hash(kick, 3) };
        let mut end = (cx + side * half * 0.68, in_goal(height));
        if wide {
            end = if aim == 0 { (cx + half * 0.1, top - h * 0.09) } else { (cx + side * half * 1.17, in_goal(0.26)) };
        }
        // The keeper: how far over, and where the hips go.
        let tall = (foot - top) * 0.72;
        let way = dive as f32;
        let dived = smooth((t - STRIKE - 0.02) / (FLIGHT - 0.04));
        let crouch = smooth((t - STRIKE + 0.5) / 0.3) * (1.0 - dived);
        let turn = way * 1.2 * dived;
        let reach = tall * 0.66;
        let target = if dive == aim && !wide {
            end
        } else {
            (cx + way * half * 0.66, in_goal(if dive == 0 { 0.3 } else { 0.34 + 0.2 * hash(kick, 6) }))
        };
        let stand = (cx + (t * 5.0).sin() * u * 0.008 * (1.0 - smooth((t - 0.9) / 0.3)), foot - tall * (0.44 - 0.09 * crouch));
        let full = (target.0 - (way * 1.2f32).sin() * reach, target.1 + (way * 1.2f32).cos() * reach);
        let mut hips = lerp(stand, full, dived);
        // Down to the ground again afterwards.
        let drop = smooth((after - 0.1) / 0.55);
        let turn = turn + way * 0.3 * drop;
        hips.0 += way * tall * 0.1 * drop;
        hips.1 += (foot - tall * if dive == 0 { 0.4 } else { 0.1 } - hips.1) * drop;
        let (sin, cos) = turn.sin_cos();
        // Across and up from the hips, turned with the dive.
        let body = |x: f32, y: f32| (hips.0 + (x * cos + y * sin) * tall, hips.1 + (x * sin - y * cos) * tall);
        let (skin, shirt, dark) = (SKIN, [1.0, 0.82, 0.05], [0.08, 0.08, 0.12]);
        canvas.shadow(hips.0, foot + 4.0, tall * 0.3, tall * 0.05, 0.55);
        for leg in [-1.0f32, 1.0] {
            let trailing = if leg == way { 0.0 } else { 1.0 };
            let ankle = if dive == 0 {
                body(leg * (0.15 + 0.05 * crouch), -0.42 + 0.07 * crouch)
            } else {
                lerp(body(leg * 0.17, -0.42 + 0.09 * crouch), body(leg * 0.1 - way * 0.06 * trailing, -0.4 + 0.12 * trailing), dived)
            };
            let ankle = (ankle.0, ankle.1.min(foot - 5.0));
            let (knee, ankle) = joint(body(leg * 0.06, 0.0), ankle, tall * 0.23, tall * 0.22, leg);
            bone(canvas, body(leg * 0.06, 0.0), knee, tall * 0.055, tall * 0.038, dark);
            bone(canvas, knee, ankle, tall * 0.036, tall * 0.022, skin);
            bone(canvas, lerp(knee, ankle, 0.35), ankle, tall * 0.03, tall * 0.025, [0.95, 0.5, 0.1]);
            canvas.dot(ankle.0 + leg * tall * 0.02, ankle.1 + tall * 0.015, tall * 0.033, dark, 1.0);
        }
        bone(canvas, body(0.0, 0.01), body(0.0, 0.27), tall * 0.075, tall * 0.11, shirt);
        let stretch = smooth((t - STRIKE) / 0.3);
        let mut gloves = [(0.0, 0.0); 2];
        for (glove, arm) in gloves.iter_mut().zip([-1.0f32, 1.0]) {
            let ready = body(arm * 0.27, 0.14 - 0.06 * crouch);
            let up = body(arm * 0.055, 0.66);
            let hand = lerp(ready, up, stretch);
            let shoulder = body(arm * 0.11, 0.28);
            let (elbow, hand) = joint(shoulder, hand, tall * 0.2, tall * 0.2, -arm);
            bone(canvas, shoulder, elbow, tall * 0.045, tall * 0.033, shirt);
            bone(canvas, elbow, hand, tall * 0.032, tall * 0.025, shirt.map(|c| c * 0.85));
            *glove = hand;
        }
        let head = body(0.0, 0.41);
        canvas.sphere(head.0, head.1, tall * 0.09, skin, (-1.0, -1.0));
        canvas.ellipse(head.0 + sin * tall * 0.05, head.1 - cos * tall * 0.055, tall * 0.085, tall * 0.045, [0.25, 0.13, 0.05], 1.0);
        for dot in [-1.0, 1.0] {
            canvas.dot(head.0 + dot * tall * 0.03, head.1, tall * 0.012, dark, 1.0);
        }

        // The ball, on its spot, in the air, then wherever it ends up.
        let spot = (cx, h * 0.87);
        let size = u * 0.046 - u * 0.021 * flight;
        let mut ball = lerp(spot, end, flight);
        ball.1 -= (flight * PI).sin() * h * 0.05;
        let saved = dive == aim && !wide;
        if after > 0.0 {
            if saved {
                // Held, and brought down with the keeper.
                ball = lerp(gloves[0], gloves[1], 0.5);
            } else if wide {
                ball = (end.0 + side * half * 0.5 * after, end.1 - h * 0.12 * after + h * 0.25 * after * after);
            } else {
                // The net takes it and lets it fall.
                let fall = (after * 1.6).min(1.0);
                let floor = foot - size - 4.0;
                ball = (end.0 + side * u * 0.01 * fall, end.1 + (floor - end.1) * fall * fall - (((after - 0.62) * 4.0).clamp(0.0, 1.0) * PI).sin() * h * 0.025);
            }
        }
        let ground = spot.1 + (foot - spot.1) * flight + size;
        canvas.shadow(ball.0, ground, size * 1.3, size * 0.4, 0.5);
        let roll = flight * 14.0 * if aim == 0 { 1.0 } else { side };
        canvas.sphere_with(ball.0, ball.1, size, (-1.0, -1.0), |dx, dy| {
            let (sin, cos) = roll.sin_cos();
            let (a, b) = (dx * cos - dy * sin, dx * sin + dy * cos);
            let patch = a.hypot(b) < 0.3
                || (0..5).any(|k| {
                    let (s, c) = (k as f32 / 5.0 * TAU).sin_cos();
                    (a - c * 0.85).hypot(b - s * 0.85) < 0.24
                });
            if patch { [0.06; 3] } else { [0.98; 3] }
        });
        if saved && after > 0.0 {
            for glove in gloves {
                canvas.dot(glove.0, glove.1, tall * 0.045, [0.2, 0.9, 0.55], 1.0);
            }
        } else {
            for glove in gloves {
                canvas.sphere(glove.0, glove.1, tall * 0.052, [0.2, 0.9, 0.55], (-1.0, -1.0));
            }
        }
        if after > 0.0 && after < 0.6 && scored(kick) {
            canvas.glow(ball.0, ball.1, h * 0.14 * (1.0 - after / 0.6), [1.0, 0.95, 0.6], 0.8);
        }

        kicker(canvas, t, spot, u * 0.4);

        // The score board.
        let taken = number + i32::from(t >= STRIKE + FLIGHT);
        let goals = (0..taken).filter(|&n| scored(first.wrapping_add(n))).count();
        let (left, wide_of) = (w - board - 8.0, board);
        let middle = left + wide_of / 2.0;
        canvas.rect(left, h * 0.08, wide_of, h * 0.84, [0.02, 0.03, 0.09], 0.82);
        canvas.rect(left, h * 0.08, wide_of, 4.0, [1.0, 0.85, 0.35], 1.0);
        let text = (board * 0.17) as u32;
        caption(canvas, "SCORE", text, middle, h * 0.11, [1.0, 0.85, 0.35]);
        for n in 0..KICKS {
            let y = h * (0.24 + 0.11 * n as f32);
            if n == number && t < STRIKE + FLIGHT {
                canvas.rect(left + 6.0, y - h * 0.047, wide_of - 12.0, h * 0.094, [1.0; 3], 0.1 + 0.06 * (t * 6.0).sin());
            }
            caption(canvas, &(n + 1).to_string(), text, left + wide_of * 0.22, y - text as f32 * 0.6, [0.65, 0.7, 0.85]);
            let x = left + wide_of * 0.63;
            let r = h * 0.033;
            if n >= taken {
                canvas.dot(x, y, r * 0.3, [0.4, 0.45, 0.6], 1.0);
                continue;
            }
            // Each mark lands a little large and settles.
            let fresh = if n == number { 1.0 + 0.6 * (1.0 - smooth(after / 0.35)) } else { 1.0 };
            let r = r * fresh;
            if scored(first.wrapping_add(n)) {
                for k in 0..28 {
                    let (s1, c1) = (k as f32 / 28.0 * TAU).sin_cos();
                    let (s2, c2) = ((k + 1) as f32 / 28.0 * TAU).sin_cos();
                    canvas.line((x + c1 * r, y + s1 * r), (x + c2 * r, y + s2 * r), 3.0, [0.3, 0.95, 0.45], 1.0);
                }
            } else {
                for d in [-1.0, 1.0] {
                    canvas.line((x - r, y - r * d), (x + r, y + r * d), 3.5, [1.0, 0.32, 0.3], 1.0);
                }
            }
        }
        caption(canvas, &format!("{goals} / {KICKS}"), (board * 0.23) as u32, middle, h * 0.8, [0.97; 3]);

        let note = (h * 0.085) as u32;
        if within >= KICK * KICKS as f32 {
            canvas.rect(cx - half * 0.8, h * 0.33, half * 1.6, h * 0.17, [0.0; 3], 0.75);
            caption(canvas, &format!("{goals} of {KICKS} scored"), note.min((half * 0.17) as u32), cx, h * 0.38, [1.0, 0.9, 0.4]);
        } else if after > 0.0 {
            let (word, colour) = if saved {
                ("SAVED!", [1.0, 0.45, 0.4])
            } else if wide {
                ("MISSED!", [1.0, 0.45, 0.4])
            } else {
                ("GOAL!", [1.0, 0.9, 0.35])
            };
            caption(canvas, word, note.min((half * 0.36) as u32), cx, h * 0.045, colour);
        } else {
            caption(canvas, &format!("Kick {} of {KICKS}", number + 1), note * 2 / 3, cx, h * 0.06, [0.95; 3]);
        }
    }
}

/// The run-up, the planted foot, the swing through the ball.
fn kicker(canvas: &mut Canvas, t: f32, ball: (f32, f32), tall: f32) {
    let ground = ball.1 + tall * 0.12;
    // Everything here is in body heights from the ball, up being positive.
    let at = |x: f32, up: f32| (ball.0 + x * tall, ground - up * tall);
    let go = ((t - 0.35) / 0.75).clamp(0.0, 1.0);
    let [hip_x, hip_up, lean] = keys(t, &[
        (0.35, [-1.15, 0.45, 0.05]),
        (1.1, [-0.42, 0.44, 0.2]),
        (1.27, [-0.26, 0.41, -0.05]),
        (STRIKE, [-0.17, 0.42, -0.12]),
        (1.7, [-0.02, 0.47, 0.1]),
        (2.2, [0.02, 0.45, 0.05]),
    ]);
    let hip = at(hip_x, hip_up);
    // Three strides up to the ball.
    let running = |offset: f32| {
        let p = (go * 2.0 + offset).rem_euclid(1.0);
        let [x, up] = keys(p, &[(0.0, [0.16, 0.0]), (0.35, [-0.16, 0.0]), (0.6, [-0.2, 0.2]), (0.85, [0.13, 0.15]), (1.0, [0.16, 0.0])]);
        let start = smooth(go / 0.12);
        at(hip_x + x * start + (offset - 0.25) * 0.14 * (1.0 - start), up * start)
    };
    let plant = smooth((t - 0.98) / 0.2);
    let far = lerp(running(0.0), at(-0.07, 0.0), plant);
    // The kicking foot: back, through, up.
    let [x, up] = keys(t, &[
        (1.08, [-0.62, 0.16]),
        (1.27, [-0.66, 0.34]),
        (1.37, [-0.34, 0.03]),
        (STRIKE, [-0.06, 0.1]),
        (1.62, [0.27, 0.36]),
        (1.85, [0.24, 0.28]),
        (2.3, [0.16, 0.0]),
    ]);
    let near = lerp(running(0.5), at(x, up), smooth((t - 0.9) / 0.2));
    let neck = (hip.0 + (lean as f32).sin() * tall * 0.3, hip.1 - (lean as f32).cos() * tall * 0.3);
    let shoulder = lerp(neck, hip, 0.08);
    let swinging = smooth((t - 1.05) / 0.2) * (1.0 - smooth((t - 1.9) / 0.4));
    let pump = (go * 2.0 * TAU).sin() * 0.14 * (go * PI).sin();
    let hand = |x: f32, down: f32, wide: (f32, f32)| {
        let run = (shoulder.0 + x * tall, shoulder.1 + down * tall);
        lerp(run, (shoulder.0 + wide.0 * tall, shoulder.1 + wide.1 * tall), swinging)
    };
    let hands = [hand(pump, 0.26, (0.27, 0.02)), hand(-pump, 0.26, (-0.27, 0.08))];
    // Pleased or not, once it is over.
    canvas.shadow(hip.0, ground + 2.0, tall * 0.26, tall * 0.045, 0.5);
    Athlete { tall, face: 1.0, hip, neck, feet: [far, near], hands, shirt: [0.9, 0.12, 0.16], shorts: [0.93; 3] }.draw(canvas);
}

fn pitch(canvas: &mut Canvas, w: f32, h: f32, cx: f32, half: f32, top: f32) {
    canvas.paint(|_, y| mix([0.01, 0.02, 0.1], [0.12, 0.16, 0.36], y * 1.6));
    // The stand, full of people.
    canvas.rect(0.0, h * 0.24, w, h * 0.34, [0.07, 0.08, 0.17], 1.0);
    for i in 0..2600 {
        let (x, y) = (hash(i, 1) * w, h * 0.25 + hash(i, 2) * h * 0.31);
        let colour = mix([0.9, 0.3, 0.3], [0.3, 0.6, 1.0], hash(i, 3));
        canvas.dot(x, y, 3.0, mix(colour, [0.95, 0.8, 0.65], hash(i, 4)), 0.55);
    }
    for x in [0.08, 0.92] {
        canvas.line((w * x, h * 0.1), (w * x, h * 0.58), 3.0, [0.35, 0.4, 0.5], 1.0);
        canvas.glow(w * x, h * 0.1, h * 0.3, [0.8, 0.9, 1.0], 0.55);
        for k in -2..=2 {
            canvas.dot(w * x + k as f32 * 13.0, h * 0.1, 5.0, [1.0; 3], 1.0);
        }
    }
    canvas.rect(0.0, h * 0.555, w, h * 0.045, [0.85, 0.12, 0.2], 1.0);
    for i in 0..24 {
        canvas.rect(i as f32 * w / 24.0, h * 0.567, w / 48.0, h * 0.02, [1.0; 3], 0.8);
    }
    // Mown stripes widening towards the viewer.
    let mut y = h * 0.6;
    let mut band = h * 0.025;
    let mut light = false;
    while y < h {
        let grass = if light { [0.16, 0.62, 0.22] } else { [0.11, 0.5, 0.18] };
        canvas.rect(0.0, y, w, band + 1.0, grass, 1.0);
        y += band;
        band *= 1.35;
        light = !light;
    }
    let white = [0.95; 3];
    let foot = h * 0.62;
    canvas.line((0.0, foot), (w, foot), 2.0, white, 0.9);
    canvas.line((cx - half * 1.18, foot), (cx - half * 1.57, h * 0.93), 2.0, white, 0.8);
    canvas.line((cx + half * 1.18, foot), (cx + half * 1.57, h * 0.93), 2.0, white, 0.8);
    canvas.line((cx - half * 1.57, h * 0.93), (cx + half * 1.57, h * 0.93), 2.5, white, 0.8);
    canvas.ellipse(cx, h * 0.905, 14.0, 5.0, white, 1.0);
    let (l, r) = (cx - half, cx + half);
    canvas.rect(l, top, r - l, foot - top, [0.0; 3], 0.45);
    for i in 0..=36 {
        let x = l + (r - l) * i as f32 / 36.0;
        canvas.line((x, top), (x, foot), 0.3, [0.85; 3], 0.3);
    }
    for i in 0..=14 {
        let y = top + (foot - top) * i as f32 / 14.0;
        canvas.line((l, y), (r, y), 0.3, [0.85; 3], 0.3);
    }
    for (a, b) in [((l, foot), (l, top)), ((l, top), (r, top)), ((r, top), (r, foot))] {
        canvas.line(a, b, 7.0, [0.72; 3], 1.0);
        canvas.line((a.0 - 2.0, a.1 - 2.0), (b.0 - 2.0, b.1 - 2.0), 3.0, [1.0; 3], 1.0);
    }
    canvas.vignette(0.35);
}

/// Basketball shots from here and there.
#[derive(Default)]
pub struct Hoops {
    words: Words,
    backdrop: Backdrop,
}

impl Scene for Hoops {
    shown!();

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.words = Words::default();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        const EVERY: f32 = 2.6;
        let (w, h) = (canvas.width as f32, canvas.height as f32);
        let shot = (time / EVERY) as i32;
        let part = time / EVERY - shot as f32;
        let scored = |n: i32| hash(n, 5) < 0.65;
        self.backdrop.lay(canvas, 1, |canvas| gym(canvas, w, h));
        let rim = (w * 0.8, h * 0.36);
        let from = (w * (0.12 + 0.35 * hash(shot, 1)), h * 0.6);
        let man = from.0 - 28.0;
        let jump = ((part / 0.25).min(1.0) * std::f32::consts::PI).sin() * h * 0.05;
        let (skin, shirt, shorts) = ([0.72, 0.5, 0.34], [0.95, 0.75, 0.1], [0.4, 0.15, 0.65]);
        canvas.shadow(man, h * 0.9, h * 0.08, h * 0.02, 0.55);
        let hip = (man, h * 0.74 - jump);
        for side in [-1.0, 1.0] {
            let knee = (man + side * 13.0, h * 0.815 - jump);
            canvas.line(hip, knee, 11.0, shorts, 1.0);
            canvas.line(knee, (man + side * 18.0, h * 0.885 - jump), 7.0, skin, 1.0);
            canvas.ellipse(man + side * 22.0, h * 0.892 - jump, 14.0, 7.0, [0.95; 3], 1.0);
        }
        canvas.line(hip, (man, h * 0.62 - jump), 22.0, shirt, 1.0);
        canvas.sphere(man + 3.0, h * 0.552 - jump, 21.0, skin, (1.0, -1.0));
        canvas.ellipse(man + 3.0, h * 0.526 - jump, 20.0, 9.0, [0.08; 3], 1.0);
        let hand = (from.0, from.1 - jump * (1.0 - (part * 4.0).min(1.0)));
        canvas.line((man, h * 0.63 - jump), hand, 7.0, skin, 1.0);
        let flight = (part / 0.62).min(1.0);
        let after = ((part - 0.62) / 0.38).max(0.0);
        // A miss strikes the front of the rim.
        let to = if scored(shot) { (rim.0, rim.1 - 6.0) } else { (rim.0 - w * 0.045, rim.1 - 10.0) };
        let mut ball = (
            from.0 + (to.0 - from.0) * flight,
            from.1 + (to.1 - from.1) * flight - h * 0.42 * 4.0 * flight * (1.0 - flight) * 0.8,
        );
        if after > 0.0 {
            ball.0 -= if scored(shot) { 0.0 } else { after * w * 0.16 };
            ball.1 += after * after * h * 0.48;
        }
        for tail in 1..6 {
            let t = (flight - tail as f32 * 0.025).max(0.0);
            if after == 0.0 {
                let x = from.0 + (to.0 - from.0) * t;
                let y = from.1 + (to.1 - from.1) * t - h * 0.42 * 4.0 * t * (1.0 - t) * 0.8;
                canvas.dot(x, y, 18.0 - tail as f32 * 2.5, [1.0, 0.55, 0.15], 0.14);
            }
        }
        canvas.shadow(ball.0, h * 0.9, 26.0, 8.0, 0.35);
        let spin = time * 7.0;
        canvas.sphere_with(ball.0, ball.1, 23.0, (-1.0, -1.0), |dx, dy| {
            let (sin, cos) = spin.sin_cos();
            let (u, v) = (dx * cos - dy * sin, dx * sin + dy * cos);
            let seam = u.abs() < 0.06 || v.abs() < 0.06 || ((u.abs() - 0.75).hypot(v * 0.6) - 0.3).abs() < 0.05;
            if seam { [0.15, 0.06, 0.02] } else { [0.98, 0.48, 0.08] }
        });
        // The front of the rim and its net pass over the ball.
        let sway = if scored(shot) && after > 0.0 { (after * 30.0).sin() * 8.0 * (1.0 - after) } else { 0.0 };
        for i in 0..=7 {
            let x = rim.0 - w * 0.035 + w * 0.07 * i as f32 / 7.0;
            let low = (rim.0 + (x - rim.0) * 0.55 + sway, rim.1 + h * 0.11);
            let other = (rim.0 - (x - rim.0) * 0.55 + sway, rim.1 + h * 0.11);
            canvas.line((x, rim.1), low, 0.7, [0.96; 3], 0.85);
            canvas.line((x, rim.1), other, 0.4, [0.96; 3], 0.45);
        }
        canvas.line((rim.0 - w * 0.037, rim.1), (rim.0 + w * 0.037, rim.1), 4.5, [1.0, 0.36, 0.08], 1.0);
        canvas.line((rim.0 + w * 0.037, rim.1), (w * 0.865, rim.1), 5.0, [0.7, 0.2, 0.05], 1.0);
        if scored(shot) && after > 0.0 {
            canvas.glow(rim.0, rim.1 + h * 0.05, h * 0.16, [1.0, 0.8, 0.3], 0.7 * (1.0 - after));
        }
        let done = shot % 10 + i32::from(part >= 0.62);
        let word = if part < 0.62 { "Hoops" } else if scored(shot) { "IN!" } else { "MISS" };
        let line = format!("{word}  {} of {done}", tally(shot / 10, done, scored));
        self.words.show(canvas, &line, h * 0.08, 14.0, [1.0, 0.9, 0.4]);
    }
}

fn gym(canvas: &mut Canvas, w: f32, h: f32) {
    canvas.paint(|x, y| mix([0.16, 0.12, 0.34], [0.05, 0.03, 0.14], (x - 0.5).hypot(y - 0.35) * 1.5));
    for x in [0.18, 0.5, 0.82] {
        canvas.glow(w * x, 0.0, h * 0.5, [1.0, 0.92, 0.7], 0.3);
        canvas.ellipse(w * x, 8.0, 36.0, 9.0, [1.0, 0.95, 0.8], 1.0);
    }
    for i in 0..1400 {
        let (x, y) = (hash(i, 1) * w, h * 0.5 + hash(i, 2) * h * 0.25);
        canvas.dot(x, y, 5.0, mix([0.45, 0.2, 0.55], [0.15, 0.35, 0.6], hash(i, 3)), 0.35);
    }
    canvas.rect(0.0, h * 0.74, w, h * 0.035, [0.1, 0.55, 0.75], 1.0);
    // Boards of slightly different wood.
    let floor = h * 0.775;
    for y in floor as i32..h as i32 {
        for x in 0..canvas.width as i32 {
            let board = (y - floor as i32) / 13;
            let plank = (x + board * 71) / 190;
            let tone = hash(plank, board) * 0.6 + cloud(x as f32 * 0.02, y as f32 * 0.4) * 0.4;
            let wood = mix([0.6, 0.33, 0.13], [0.86, 0.57, 0.27], tone);
            let gap = (y - floor as i32) % 13 == 0 || (x + board * 71) % 190 == 0;
            canvas.blend(x, y, if gap { wood.map(|c| c * 0.65) } else { wood }, 1.0);
        }
    }
    for (rx, ry) in [(0.3, 0.13), (0.12, 0.055)] {
        let at = |k: i32| {
            let a = std::f32::consts::PI * (0.5 + k as f32 / 60.0);
            (w * 0.82 + a.cos() * w * rx, h * 0.885 - a.sin() * h * ry)
        };
        for k in 0..60 {
            canvas.line(at(k), at(k + 1), 1.8, [0.98; 3], 0.8);
        }
    }
    // Post, glass board and the square to aim at.
    canvas.rect(w * 0.885, h * 0.38, 16.0, h * 0.52, [0.55, 0.57, 0.65], 1.0);
    canvas.rect(w * 0.885, h * 0.38, 5.0, h * 0.52, [0.85, 0.87, 0.95], 1.0);
    canvas.rect(w * 0.885, h * 0.74, 16.0, h * 0.16, [0.85, 0.15, 0.2], 1.0);
    canvas.rect(w * 0.858, h * 0.15, w * 0.028, h * 0.28, [0.75, 0.9, 1.0], 0.5);
    canvas.rect(w * 0.858, h * 0.15, 5.0, h * 0.28, [1.0; 3], 0.95);
    canvas.rect(w * 0.861, h * 0.25, w * 0.012, h * 0.11, [1.0, 0.3, 0.2], 0.6);
    canvas.vignette(0.3);
}

/// A lander coming down on its pad, not always gently enough.
#[derive(Default)]
pub struct Lander {
    size: (f32, f32),
    at: (f32, f32),
    velocity: (f32, f32),
    pad: f32,
    burning: bool,
    /// Seconds left to show how it ended, and whether it ended well.
    rest: f32,
    landed: bool,
    flights: i32,
    wins: u32,
    words: Words,
    backdrop: Backdrop,
    done: f32,
}

impl Lander {
    fn launch(&mut self) {
        self.flights += 1;
        let (w, h) = self.size;
        self.at = (w * (0.1 + 0.8 * hash(self.flights, 1)), h * 0.12);
        self.velocity = (w * (hash(self.flights, 2) - 0.5) * 0.2, 0.0);
        self.pad = w * (0.15 + 0.7 * hash(self.flights, 3));
    }

    /// The height of the ground, which is flat under the pad.
    fn ground(&self, x: f32) -> f32 {
        let (w, h) = self.size;
        if (x - self.pad).abs() < w * 0.06 {
            return h * 0.86;
        }
        let along = x / 70.0;
        let height = |i: i32| hash(i, self.flights + 40);
        let part = along.fract();
        h * (0.93 - 0.16 * (height(along as i32) * (1.0 - part) + height(along as i32 + 1) * part))
    }

    fn step(&mut self, seconds: f32) {
        if self.rest > 0.0 {
            self.rest -= seconds;
            if self.rest <= 0.0 {
                self.launch();
            }
            return;
        }
        let (w, h) = self.size;
        let gravity = h * 0.12;
        let above = (h * 0.83 - self.at.1).max(0.0);
        // One pilot in four comes in too fast.
        let careless = if hash(self.flights, 4) < 0.25 { 3.0 } else { 1.0 };
        let wanted = (h * 0.03 + above * 0.3) * careless;
        self.burning = self.velocity.1 > wanted.min(h * 0.3);
        let thrust = if self.burning { -gravity * 2.6 } else { 0.0 };
        let steer = ((self.pad - self.at.0) * 0.8 - self.velocity.0 * 1.8).clamp(-w * 0.12, w * 0.12);
        self.velocity.0 += steer * seconds;
        self.velocity.1 += (gravity + thrust) * seconds;
        self.at.0 = (self.at.0 + self.velocity.0 * seconds).clamp(10.0, w - 10.0);
        self.at.1 += self.velocity.1 * seconds;
        if self.at.1 + 18.0 >= self.ground(self.at.0) {
            self.landed = self.velocity.1 < h * 0.08 && (self.at.0 - self.pad).abs() < w * 0.06;
            self.wins += u32::from(self.landed);
            self.rest = 3.0;
        }
    }
}

impl Scene for Lander {
    shown!();

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.size = (canvas.width as f32, canvas.height as f32);
        self.words = Words::default();
        self.launch();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        for _ in 0..steps(&mut self.done, time, 120.0) {
            self.step(1.0 / 120.0);
        }
        let (w, h) = self.size;
        let heights: Vec<f32> = (0..canvas.width).map(|x| self.ground(x as f32)).collect();
        self.backdrop.lay(canvas, i64::from(self.flights), |canvas| moon(canvas, w, h, &heights));
        for i in 0..40 {
            let glint = 0.5 + 0.5 * (time * 2.5 + i as f32 * 7.0).sin();
            canvas.glow(hash(i, 8) * w, hash(i, 9) * h * 0.6, 5.0, [1.0; 3], glint);
        }
        let pad = (self.pad - w * 0.06, h * 0.86);
        canvas.rect(pad.0, pad.1, w * 0.12, 9.0, [0.55, 0.6, 0.72], 1.0);
        for k in 0..6 {
            let on = (time * 4.0) as i32 % 6 == k;
            let x = pad.0 + 8.0 + k as f32 * (w * 0.12 - 16.0) / 5.0;
            canvas.glow(x, pad.1, if on { 22.0 } else { 9.0 }, [0.3, 1.0, 0.55], 0.95);
            canvas.dot(x, pad.1, 3.0, [0.7, 1.0, 0.8], 1.0);
        }
        let (x, y) = self.at;
        if self.rest > 0.0 && !self.landed {
            let age = 3.0 - self.rest;
            canvas.glow(x, y, 60.0 + age * 90.0, [1.0, 0.5, 0.1], (1.0 - age / 1.2).max(0.0));
            for i in 0..90 {
                let (sin, cos) = (hash(i, 11) * TAU).sin_cos();
                let far = age * (30.0 + hash(i, 12) * 130.0);
                let heat = mix([1.0, 0.95, 0.5], [0.9, 0.15, 0.05], hash(i, 13) + age * 0.3);
                canvas.dot(x + cos * far, y + sin * far + age * age * 14.0, 4.0 - age, heat, (self.rest / 3.0).max(0.0));
            }
        } else {
            if self.burning && self.rest <= 0.0 {
                for i in 0..28 {
                    let along = (hash(i, 21) + time * 3.0).fract();
                    let side = (hash(i, 22) - 0.5) * 22.0 * along;
                    let heat = mix([1.0, 0.95, 0.7], [1.0, 0.25, 0.05], along);
                    canvas.glow(x + side, y + 14.0 + along * 52.0, 11.0 * (1.0 - along) + 3.0, heat, 0.9);
                }
            }
            for side in [-1.0, 1.0] {
                canvas.line((x + side * 12.0, y + 4.0), (x + side * 24.0, y + 19.0), 2.5, [0.75, 0.78, 0.85], 1.0);
                canvas.ellipse(x + side * 25.0, y + 20.0, 8.0, 3.0, [0.9, 0.75, 0.3], 1.0);
            }
            canvas.rect(x - 17.0, y - 2.0, 34.0, 13.0, [0.85, 0.66, 0.2], 1.0);
            canvas.rect(x - 17.0, y - 2.0, 34.0, 3.0, [1.0, 0.9, 0.55], 1.0);
            canvas.sphere(x, y - 11.0, 16.0, [0.86, 0.89, 0.96], (-1.0, -1.0));
            canvas.sphere(x, y - 13.0, 7.0, [0.15, 0.6, 1.0], (-1.0, -1.0));
            canvas.line((x, y - 27.0), (x, y - 36.0), 1.0, [0.8; 3], 1.0);
            canvas.glow(x, y - 37.0, 8.0, [1.0, 0.25, 0.2], 0.5 + 0.5 * (time * 6.0).sin());
        }
        let line = match (self.rest > 0.0, self.landed) {
            (true, true) => format!("LANDED!   {} of {}", self.wins, self.flights),
            (true, false) => format!("CRASHED   {} of {}", self.wins, self.flights),
            _ => format!("Speed {:.0}   landed {}", self.velocity.1.abs(), self.wins),
        };
        let colour = match (self.rest > 0.0, self.landed) {
            (true, true) => [0.4, 1.0, 0.6],
            (true, false) => [1.0, 0.4, 0.3],
            _ => [0.7, 0.85, 1.0],
        };
        self.words.show(canvas, &line, h * 0.055, 10.0, colour);
    }
}

/// The sky, a world in it, and the ground below.
fn moon(canvas: &mut Canvas, w: f32, h: f32, heights: &[f32]) {
    canvas.paint(|x, y| {
        let haze = (cloud(x * 5.0, y * 4.0) - 0.45).max(0.0) * 1.6;
        let sky = mix([0.0, 0.01, 0.06], [0.07, 0.05, 0.18], y);
        [sky[0] + haze * 0.16, sky[1] + haze * 0.05, sky[2] + haze * 0.3]
    });
    for i in 0..320 {
        canvas.dot(hash(i, 3) * w, hash(i, 4) * h * 0.85, 0.4 + hash(i, 5), [0.85, 0.9, 1.0], 0.3 + 0.6 * hash(i, 6));
    }
    let (ex, ey, er) = (w * 0.82, h * 0.26, h * 0.1);
    canvas.glow(ex, ey, er * 1.7, [0.3, 0.6, 1.0], 0.7);
    canvas.sphere_with(ex, ey, er, (-1.0, -0.4), |dx, dy| {
        if cloud(dx * 3.5 + 9.0, dy * 5.0) > 0.62 {
            [0.95; 3]
        } else if cloud(dx * 2.5 + 3.0, dy * 2.5) > 0.52 {
            [0.2, 0.65, 0.25]
        } else {
            [0.1, 0.35, 0.85]
        }
    });
    for (x, &top) in heights.iter().enumerate() {
        for y in top as i32..h as i32 {
            let deep = (y as f32 - top) / (h * 0.2);
            let grit = cloud(x as f32 * 0.05, y as f32 * 0.05);
            let rock = mix([0.62, 0.6, 0.66], [0.16, 0.15, 0.22], deep);
            canvas.blend(x as i32, y, rock.map(|c| c * (0.65 + 0.7 * grit)), 1.0);
        }
        canvas.blend(x as i32, top as i32, [0.85, 0.85, 0.92], 0.9);
    }
    for i in 0..26 {
        let x = hash(i, 31) * w;
        let top = heights[(x as usize).min(heights.len() - 1)];
        let size = 6.0 + hash(i, 32) * 20.0;
        let y = top + size + hash(i, 33) * h * 0.08;
        canvas.ellipse(x, y, size, size * 0.35, [0.08, 0.07, 0.12], 0.55);
        canvas.ellipse(x, y + 2.0, size * 0.8, size * 0.22, [0.7, 0.68, 0.76], 0.25);
    }
}
