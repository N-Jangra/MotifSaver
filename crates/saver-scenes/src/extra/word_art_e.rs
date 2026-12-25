//! More subjects for the ASCII animations: animals, a rocket and a ship.

use crate::art::mix;
use crate::draw::Rgb;
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

type Point = (f32, f32);

const BLACK: Rgb = [0.0; 3];

/// Time that is always finite and small enough to stay smooth.
fn safe(time: f32) -> f32 {
    if time.is_finite() {
        time.rem_euclid(3600.0)
    } else {
        0.0
    }
}

/// A closed curve through the points, filled.
fn blob(canvas: &mut Canvas, points: &[Point], colour: Rgb) {
    let n = points.len();
    let mut outline = Vec::with_capacity(n * 8);
    for i in 0..n {
        let [a, b, c, d] = [n - 1, 0, 1, 2].map(|k| points[(i + k) % n]);
        for step in 0..8 {
            let t = step as f32 / 8.0;
            let at = |a: f32, b: f32, c: f32, d: f32| {
                0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * b - a - 3.0 * c + d) * t * t * t)
            };
            outline.push((at(a.0, b.0, c.0, d.0), at(a.1, b.1, c.1, d.1)));
        }
    }
    canvas.polygon(&outline, colour, 1.0);
}

/// A round stroke that narrows or widens from one end to the other.
fn limb(canvas: &mut Canvas, from: Point, to: Point, wide: f32, end: f32, colour: Rgb) {
    let steps = ((to.0 - from.0).hypot(to.1 - from.1) / 2.0).clamp(1.0, 200.0) as i32;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        canvas.dot(from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t, wide + (end - wide) * t, colour, 1.0);
    }
}

/// A curve that bends towards `pull`, narrowing as it goes.
fn sweep(canvas: &mut Canvas, from: Point, pull: Point, to: Point, wide: f32, end: f32, colour: Rgb) {
    let at = |t: f32| {
        let u = 1.0 - t;
        (u * u * from.0 + 2.0 * u * t * pull.0 + t * t * to.0, u * u * from.1 + 2.0 * u * t * pull.1 + t * t * to.1)
    };
    for i in 0..12 {
        let (a, b) = (i as f32 / 12.0, (i + 1) as f32 / 12.0);
        limb(canvas, at(a), at(b), wide + (end - wide) * a, wide + (end - wide) * b, colour);
    }
}

/// A curved, pointed lock of hair, filled as one shape so it is quick.
fn lock(canvas: &mut Canvas, from: Point, pull: Point, to: Point, wide: f32, colour: Rgb) {
    let side = |sign: f32, i: usize| {
        let t = i as f32 / 10.0;
        let u = 1.0 - t;
        let x = u * u * from.0 + 2.0 * u * t * pull.0 + t * t * to.0;
        let y = u * u * from.1 + 2.0 * u * t * pull.1 + t * t * to.1;
        let dx = u * (pull.0 - from.0) + t * (to.0 - pull.0);
        let dy = u * (pull.1 - from.1) + t * (to.1 - pull.1);
        let out = (wide * u + 1.0) * sign / dx.hypot(dy).max(0.001);
        (x - dy * out, y + dx * out)
    };
    let outline: Vec<Point> = (0..=10).map(|i| side(1.0, i)).chain((0..=10).rev().map(|i| side(-1.0, i))).collect();
    canvas.polygon(&outline, colour, 1.0);
}

fn stars(canvas: &mut Canvas, t: f32, count: i32, seed: i32) {
    for i in 0..count {
        let lit = 0.55 + 0.45 * (t * 2.0 + i as f32 * 1.7).sin();
        canvas.dot(hash(i, seed) * 384.0, hash(i, seed + 1) * 216.0, 1.8, [0.7, 0.8, 1.0].map(|c| c * lit), 1.0);
    }
}

/// How far an eye is open: it shuts now and then.
fn blink(t: f32) -> f32 {
    let at = t.rem_euclid(4.3);
    if at < 0.25 {
        (at / 0.125 - 1.0).abs().max(0.15)
    } else {
        1.0
    }
}

pub(crate) fn lion(time: f32, canvas: &mut Canvas) {
    let t = safe(time);
    canvas.clear(BLACK);
    stars(canvas, t, 30, 61);
    let breath = (t * 1.4).sin() * 1.5;
    let (cx, cy) = (192.0, 108.0 + breath);
    // The mane: rings of flowing locks, dark outside and golden inside.
    let rings: [(i32, f32, f32, Rgb, Rgb); 3] = [
        (26, 108.0, 19.0, [0.62, 0.12, 0.02], [0.85, 0.24, 0.02]),
        (22, 89.0, 17.0, [0.95, 0.36, 0.02], [1.0, 0.5, 0.03]),
        (19, 70.0, 15.0, [1.0, 0.62, 0.05], [0.8, 0.3, 0.02]),
    ];
    for (ring, (count, long, wide, one, two)) in rings.into_iter().enumerate() {
        for i in 0..count {
            let a = (i as f32 + ring as f32 * 0.5) / count as f32 * TAU;
            let wave = (t * 1.8 + i as f32 * 1.3 + ring as f32).sin();
            let base = (cx + a.cos() * 30.0, cy + a.sin() * 26.0);
            let tip = (cx + (a + wave * 0.05).cos() * long * 1.22, cy + (a + wave * 0.05).sin() * (long + wave * 4.0));
            let pull = (cx + (a + 0.3).cos() * long * 0.85, cy + (a + 0.3).sin() * long * 0.7);
            lock(canvas, base, pull, tip, wide, if i % 2 == 0 { one } else { two });
        }
    }
    let p = |x: f32, y: f32| (cx + x, cy + y);
    // Ears.
    for s in [-1.0, 1.0] {
        canvas.dot(cx + s * 40.0, cy - 47.0, 18.0, [1.0, 0.7, 0.2], 1.0);
        canvas.dot(cx + s * 40.0, cy - 46.0, 9.0, [0.75, 0.2, 0.12], 1.0);
    }
    // Face.
    blob(canvas, &[p(0.0, -54.0), p(34.0, -46.0), p(50.0, -12.0), p(42.0, 26.0), p(22.0, 58.0), p(0.0, 68.0), p(-22.0, 58.0), p(-42.0, 26.0), p(-50.0, -12.0), p(-34.0, -46.0)], [1.0, 0.76, 0.25]);
    blob(canvas, &[p(0.0, -50.0), p(12.0, -30.0), p(8.0, 6.0), p(0.0, 14.0), p(-8.0, 6.0), p(-12.0, -30.0)], [1.0, 0.88, 0.42]);
    // Eyes under heavy brows.
    let open = blink(t);
    for s in [-1.0, 1.0] {
        canvas.ellipse(cx + s * 23.0, cy - 12.0, 13.0, 9.0 * open, [0.35, 1.0, 0.45], 1.0);
        canvas.ellipse(cx + s * 22.0, cy - 12.0, 4.0, 8.0 * open, BLACK, 1.0);
        canvas.dot(cx + s * 22.0 + 3.0, cy - 15.0, 2.2 * open, [1.0, 1.0, 1.0], 1.0);
        limb(canvas, p(s * 40.0, -24.0), p(s * 10.0, -17.0), 4.5, 3.0, [0.6, 0.2, 0.02]);
        limb(canvas, p(s * 11.0, -10.0), p(s * 9.0, 18.0), 2.5, 3.0, [0.75, 0.35, 0.03]);
    }
    // Muzzle, nose, mouth and whiskers.
    for s in [-1.0, 1.0] {
        canvas.ellipse(cx + s * 17.0, cy + 34.0, 20.0, 16.0, [1.0, 0.95, 0.75], 1.0);
    }
    canvas.ellipse(cx, cy + 53.0, 16.0, 10.0, [1.0, 0.9, 0.65], 1.0);
    canvas.polygon(&[p(-16.0, 17.0), p(16.0, 17.0), p(4.0, 31.0), p(-4.0, 31.0)], [0.8, 0.15, 0.2], 1.0);
    canvas.line(p(0.0, 30.0), p(0.0, 42.0), 2.5, BLACK, 1.0);
    for s in [-1.0, 1.0] {
        sweep(canvas, p(0.0, 42.0), p(s * 10.0, 50.0), p(s * 22.0, 43.0), 2.5, 2.0, BLACK);
        for i in 0..3 {
            let y = 30.0 + i as f32 * 6.0;
            canvas.dot(cx + s * (15.0 + i as f32 * 3.0), cy + y, 2.0, [0.7, 0.35, 0.1], 1.0);
            let lift = (t * 1.4 + i as f32).sin() * 2.0;
            sweep(canvas, p(s * 28.0, y), p(s * 55.0, y - 4.0), p(s * 84.0, y + i as f32 * 7.0 - 4.0 + lift), 2.2, 1.6, [1.0, 1.0, 0.95]);
        }
    }
}

pub(crate) fn elephant(time: f32, canvas: &mut Canvas) {
    let t = safe(time);
    canvas.clear(BLACK);
    stars(canvas, t, 40, 63);
    canvas.dot(345.0, 36.0, 22.0, [1.0, 0.75, 0.25], 1.0);
    // Grass.
    canvas.rect(0.0, 203.0, 384.0, 13.0, [0.1, 0.55, 0.2], 1.0);
    for i in 0..60 {
        let x = i as f32 * 6.6;
        canvas.line((x, 206.0), (x + (t * 1.5 + x * 0.05).sin() * 3.0, 192.0 + hash(i, 4) * 8.0), 1.6, [0.2, 0.85, 0.3], 1.0);
    }
    let bob = (t * 1.3).sin() * 2.0;
    let p = |x: f32, y: f32| (x, y + bob);
    let skin = [0.42, 0.48, 0.9];
    let far = [0.24, 0.27, 0.62];
    // Far legs.
    for x in [168.0, 276.0] {
        limb(canvas, p(x, 130.0), (x, 190.0), 17.0, 16.0, far);
    }
    // Tail.
    let swish = (t * 2.0).sin() * 10.0;
    sweep(canvas, p(326.0, 80.0), p(358.0, 100.0), p(350.0 + swish, 150.0), 6.0, 3.0, skin);
    canvas.ellipse(350.0 + swish, 156.0 + bob, 7.0, 12.0, [0.75, 0.4, 0.9], 1.0);
    // Body.
    blob(canvas, &[p(132.0, 60.0), p(200.0, 34.0), p(282.0, 38.0), p(330.0, 74.0), p(332.0, 130.0), p(300.0, 160.0), p(220.0, 162.0), p(140.0, 146.0)], skin);
    // Near legs with toes.
    for x in [138.0, 305.0] {
        limb(canvas, p(x, 128.0), (x, 190.0), 21.0, 19.0, skin);
        for k in -1..=1 {
            canvas.ellipse(x + k as f32 * 13.0, 202.0, 5.5, 6.0, [1.0, 0.92, 0.8], 1.0);
        }
    }
    // A bright blanket.
    blob(canvas, &[p(194.0, 34.0), p(268.0, 34.0), p(282.0, 112.0), p(230.0, 126.0), p(182.0, 112.0)], [1.0, 0.75, 0.05]);
    blob(canvas, &[p(202.0, 42.0), p(260.0, 42.0), p(270.0, 102.0), p(230.0, 113.0), p(192.0, 102.0)], [0.9, 0.1, 0.35]);
    canvas.polygon(&[p(230.0, 52.0), p(254.0, 76.0), p(230.0, 100.0), p(208.0, 76.0)], [0.1, 0.85, 0.85], 1.0);
    canvas.dot(230.0, 76.0 + bob, 9.0, [1.0, 0.9, 0.2], 1.0);
    for i in 0..7 {
        let x = 188.0 + i as f32 * 14.5;
        let y = 113.0 + (PI * i as f32 / 6.0).sin() * 12.0 + bob;
        canvas.line((x, y), (x + (t * 3.0 + i as f32).sin() * 2.0, y + 14.0), 2.5, [0.2, 1.0, 0.5], 1.0);
    }
    // Trunk: lifts and curls.
    let lift = (t * 0.9).sin();
    let mid = p(36.0 - lift * 8.0, 130.0);
    let end = p(46.0 - lift * 22.0, 172.0 - lift.max(0.0) * 50.0);
    sweep(canvas, p(92.0, 70.0), p(30.0, 66.0), mid, 27.0, 14.0, skin);
    sweep(canvas, mid, p(mid.0, end.1 + 24.0 - bob), end, 14.0, 8.0, skin);
    for i in 0..5 {
        let y = 100.0 + i as f32 * 10.0;
        canvas.line(p(40.0 + i as f32 * 0.6, y), p(58.0 - i as f32 * 1.5, y + 4.0), 1.8, far, 1.0);
    }
    // Head.
    blob(canvas, &[p(88.0, 44.0), p(130.0, 34.0), p(164.0, 60.0), p(160.0, 112.0), p(122.0, 130.0), p(86.0, 108.0), p(68.0, 72.0)], skin);
    // Tusk.
    sweep(canvas, p(98.0, 112.0), p(84.0, 160.0), p(46.0 + lift * 2.0, 138.0), 8.0, 2.0, [1.0, 0.97, 0.82]);
    // Eye.
    canvas.ellipse(98.0, 74.0 + bob, 8.0, 8.0 * blink(t), [1.0, 1.0, 1.0], 1.0);
    canvas.dot(96.0, 74.0 + bob, 4.5 * blink(t), BLACK, 1.0);
    // Ear, flapping.
    let flap = (t * 1.7).sin() * 11.0;
    let ear = [p(126.0, 52.0), p(168.0 + flap * 0.5, 36.0), p(202.0 + flap, 66.0), p(198.0 + flap, 116.0), p(166.0 + flap * 0.6, 148.0), p(140.0, 116.0)];
    blob(canvas, &ear.map(|(x, y)| (164.0 + (x - 164.0) * 1.1, 92.0 + (y - 92.0) * 1.1)), far);
    blob(canvas, &ear, [0.55, 0.55, 1.0]);
    blob(canvas, &ear.map(|(x, y)| (166.0 + (x - 166.0) * 0.62, 94.0 + (y - 94.0) * 0.66)), [0.95, 0.45, 0.75]);
}

pub(crate) fn tiger(time: f32, canvas: &mut Canvas) {
    let t = safe(time);
    canvas.clear(BLACK);
    // Jungle leaves swaying at the sides.
    for i in 0..16 {
        let left = i % 2 == 0;
        let x = if left { -5.0 } else { 389.0 };
        let y = 10.0 + (i / 2) as f32 * 30.0;
        let way = if left { 1.0 } else { -1.0 };
        let sway = (t * 1.2 + i as f32).sin() * 8.0;
        let green = mix([0.02, 0.4, 0.2], [0.2, 0.85, 0.3], hash(i, 9));
        sweep(canvas, (x, y + 20.0), (x + way * 30.0, y - 24.0), (x + way * 76.0, y + sway), 10.0, 1.0, green);
    }
    let cx = 192.0;
    let cy = 108.0 + (t * 1.5).sin() * 2.0;
    let p = |x: f32, y: f32| (cx + x, cy + y);
    let orange = [1.0, 0.48, 0.02];
    let white = [1.0, 0.96, 0.9];
    for s in [-1.0, 1.0] {
        let twitch = (t * 2.3 + s).sin().max(0.0).powi(8) * 5.0;
        canvas.dot(cx + s * (70.0 + twitch), cy - 72.0, 30.0, orange, 1.0);
        canvas.dot(cx + s * (70.0 + twitch), cy - 72.0, 18.0, white, 1.0);
        canvas.dot(cx + s * (68.0 + twitch), cy - 68.0, 10.0, [1.0, 0.4, 0.45], 1.0);
    }
    // Head with ruffs of white fur.
    for s in [-1.0, 1.0] {
        blob(canvas, &[p(s * 60.0, -10.0), p(s * 100.0, 10.0), p(s * 92.0, 30.0), p(s * 118.0, 48.0), p(s * 86.0, 56.0), p(s * 96.0, 78.0), p(s * 58.0, 76.0), p(s * 30.0, 70.0)], white);
    }
    blob(canvas, &[p(0.0, -90.0), p(54.0, -78.0), p(86.0, -36.0), p(90.0, 16.0), p(68.0, 64.0), p(30.0, 96.0), p(0.0, 104.0), p(-30.0, 96.0), p(-68.0, 64.0), p(-90.0, 16.0), p(-86.0, -36.0), p(-54.0, -78.0)], orange);
    for s in [-1.0f32, 1.0] {
        // White above the eyes and round the mouth.
        blob(canvas, &[p(s * 16.0, -42.0), p(s * 38.0, -52.0), p(s * 60.0, -36.0), p(s * 40.0, -34.0)], white);
        blob(canvas, &[p(s * 2.0, 34.0), p(s * 30.0, 28.0), p(s * 60.0, 52.0), p(s * 40.0, 84.0), p(s * 2.0, 100.0)], white);
        // Stripes.
        let stripes: [(Point, Point, Point); 7] = [
            ((14.0, -88.0), (10.0, -68.0), (20.0, -52.0)),
            ((52.0, -80.0), (38.0, -66.0), (36.0, -58.0)),
            ((86.0, -42.0), (62.0, -46.0), (50.0, -54.0)),
            ((92.0, -12.0), (70.0, -10.0), (54.0, -22.0)),
            ((92.0, 14.0), (70.0, 14.0), (58.0, 4.0)),
            ((84.0, 42.0), (66.0, 36.0), (56.0, 24.0)),
            ((66.0, 70.0), (58.0, 60.0), (52.0, 48.0)),
        ];
        for (a, b, c) in stripes {
            sweep(canvas, p(s * a.0, a.1), p(s * b.0, b.1), p(s * c.0, c.1), 6.5, 1.5, BLACK);
        }
    }
    // Forehead marks.
    for (y, w) in [(-66.0, 16.0), (-52.0, 12.0), (-38.0, 8.0)] {
        limb(canvas, p(-w, y - 3.0), p(0.0, y), 1.5, 4.0, BLACK);
        limb(canvas, p(0.0, y), p(w, y - 3.0), 4.0, 1.5, BLACK);
    }
    limb(canvas, p(0.0, -84.0), p(0.0, -40.0), 4.0, 2.5, BLACK);
    let open = blink(t);
    let look = (t * 0.7).sin() * 3.0;
    for s in [-1.0, 1.0] {
        canvas.ellipse(cx + s * 37.0, cy - 16.0, 21.0, 14.0 * open, BLACK, 1.0);
        canvas.ellipse(cx + s * 37.0, cy - 16.0, 16.0, 11.0 * open, [0.8, 1.0, 0.1], 1.0);
        canvas.ellipse(cx + s * 37.0 + look, cy - 16.0, 5.0, 10.0 * open, BLACK, 1.0);
        canvas.dot(cx + s * 37.0 + look + 4.0, cy - 20.0, 2.5 * open, [1.0, 1.0, 1.0], 1.0);
        limb(canvas, p(s * 16.0, -4.0), p(s * 14.0, 30.0), 3.5, 3.0, [0.7, 0.22, 0.0]);
    }
    canvas.polygon(&[p(-22.0, 27.0), p(22.0, 27.0), p(7.0, 45.0), p(-7.0, 45.0)], [1.0, 0.3, 0.45], 1.0);
    canvas.line(p(0.0, 44.0), p(0.0, 60.0), 2.5, BLACK, 1.0);
    // Jaw with fangs, opening now and then.
    let roar = 8.0 + (t * 0.8).sin().max(0.0).powi(3) * 12.0;
    blob(canvas, &[p(-30.0, 63.0), p(0.0, 58.0), p(30.0, 63.0), p(16.0, 66.0 + roar), p(0.0, 70.0 + roar), p(-16.0, 66.0 + roar)], [0.5, 0.02, 0.06]);
    canvas.ellipse(cx, cy + 63.0 + roar, 12.0, 5.0, [1.0, 0.35, 0.45], 1.0);
    for s in [-1.0, 1.0] {
        canvas.polygon(&[p(s * 24.0, 61.0), p(s * 11.0, 61.0), p(s * 18.0, 77.0)], [1.0, 1.0, 1.0], 1.0);
        for i in 0..3 {
            let y = 48.0 + i as f32 * 8.0;
            canvas.dot(cx + s * (22.0 + i as f32 * 4.0), cy + y, 2.3, BLACK, 1.0);
            sweep(canvas, p(s * 38.0, y), p(s * 80.0, y - 2.0), p(s * 124.0, y + i as f32 * 8.0 + (t * 1.5 + i as f32).sin() * 2.0), 2.2, 1.5, [0.9, 0.95, 1.0]);
        }
    }
}

pub(crate) fn wolf(time: f32, canvas: &mut Canvas) {
    let t = safe(time);
    canvas.clear(BLACK);
    stars(canvas, t, 70, 65);
    // A great moon.
    canvas.glow(292.0, 70.0, 100.0, [0.9, 0.75, 0.3], 0.4);
    canvas.dot(292.0, 70.0, 62.0, [1.0, 0.88, 0.45], 1.0);
    for (x, y, r) in [(312.0, 48.0, 12.0), (324.0, 86.0, 9.0), (284.0, 104.0, 7.0), (268.0, 42.0, 6.0)] {
        canvas.dot(x, y, r, [0.95, 0.7, 0.25], 1.0);
    }
    // The cliff.
    canvas.polygon(&[(0.0, 216.0), (0.0, 196.0), (70.0, 184.0), (140.0, 188.0), (246.0, 180.0), (266.0, 190.0), (250.0, 200.0), (270.0, 216.0)], [0.35, 0.12, 0.55], 1.0);
    canvas.line((2.0, 196.0), (70.0, 184.0), 3.0, [0.75, 0.35, 0.9], 1.0);
    canvas.line((70.0, 184.0), (140.0, 188.0), 3.0, [0.75, 0.35, 0.9], 1.0);
    canvas.line((140.0, 188.0), (246.0, 180.0), 3.0, [0.75, 0.35, 0.9], 1.0);
    // Pines.
    for (x, h) in [(300.0, 76.0), (336.0, 104.0), (370.0, 66.0), (20.0, 62.0)] {
        for k in 0..4 {
            let y = 216.0 - h + k as f32 * h * 0.2;
            let w = 10.0 + k as f32 * 6.0;
            canvas.polygon(&[(x, y - 8.0), (x - w, y + h * 0.28), (x + w, y + h * 0.28)], [0.02, 0.45, 0.4], 1.0);
        }
    }
    // The wolf, sitting, head thrown back.
    let howl = (t * 1.1).sin();
    let lift = howl * 3.0;
    let fur = [0.45, 0.58, 0.85];
    let light = [0.92, 0.96, 1.0];
    let shade = [0.18, 0.25, 0.6];
    let swish = (t * 1.6).sin() * 7.0;
    // Tail, curled along the rock.
    sweep(canvas, (96.0, 170.0), (44.0, 202.0), (18.0, 148.0 + swish), 19.0, 3.0, shade);
    sweep(canvas, (92.0, 168.0), (50.0, 190.0), (22.0, 148.0 + swish), 9.0, 1.0, fur);
    // Far foreleg.
    limb(canvas, (176.0, 126.0), (194.0, 182.0), 9.0, 6.0, shade);
    limb(canvas, (194.0, 182.0), (206.0, 182.0), 6.0, 5.0, shade);
    // Body: a sloping back and a deep chest.
    blob(canvas, &[(88.0, 172.0), (100.0, 134.0), (128.0, 108.0), (144.0, 80.0 - lift), (154.0, 56.0 - lift), (184.0, 66.0 - lift), (182.0, 94.0), (192.0, 118.0), (178.0, 142.0), (148.0, 158.0), (132.0, 186.0), (100.0, 188.0)], fur);
    // Dark saddle along the back.
    sweep(canvas, (150.0, 68.0 - lift), (134.0, 118.0), (98.0, 156.0), 8.0, 4.0, shade);
    // Chest ruff.
    for i in 0..5 {
        let y = 82.0 + i as f32 * 14.0;
        let x = 180.0 + (PI * i as f32 / 4.0).sin() * 9.0;
        canvas.polygon(&[(x - 22.0, y - 12.0), (x + 7.0, y + 6.0), (x - 8.0, y + 8.0), (x - 6.0, y + 20.0), (x - 26.0, y + 6.0)], light, 1.0);
    }
    // Haunch, set off by a dark edge.
    canvas.ellipse(120.0, 160.0, 38.0, 31.0, shade, 1.0);
    canvas.ellipse(122.0, 159.0, 31.0, 25.0, fur, 1.0);
    limb(canvas, (120.0, 183.0), (160.0, 183.0), 7.5, 6.0, light);
    // Near foreleg.
    limb(canvas, (162.0, 122.0), (166.0, 180.0), 13.0, 9.0, shade);
    limb(canvas, (163.0, 122.0), (167.0, 180.0), 9.0, 6.0, light);
    limb(canvas, (167.0, 182.0), (182.0, 182.0), 6.5, 5.5, light);
    // Head, muzzle to the sky, jaws apart.
    let p = |x: f32, y: f32| (x, y - lift);
    let gape = 8.0 + howl.max(0.0) * 9.0;
    canvas.dot(170.0, 58.0 - lift, 24.0, fur, 1.0);
    canvas.polygon(&[p(180.0, 48.0), p(214.0, 12.0), p(216.0 + gape, 14.0 + gape), p(190.0, 62.0)], [0.75, 0.05, 0.12], 1.0);
    // Upper jaw and lower jaw.
    blob(canvas, &[p(156.0, 40.0), p(182.0, 30.0), p(212.0, 2.0), p(222.0, 8.0), p(204.0, 28.0), p(180.0, 56.0)], fur);
    blob(canvas, &[p(182.0, 58.0), p(200.0 + gape * 0.6, 34.0 + gape * 0.6), p(214.0 + gape, 18.0 + gape), p(216.0 + gape, 28.0 + gape), p(200.0, 56.0 + gape * 0.5), p(182.0, 76.0)], light);
    canvas.dot(217.0, 6.0 - lift, 6.5, [0.6, 0.25, 0.95], 1.0);
    // A tall pricked ear and the far one behind.
    canvas.polygon(&[p(166.0, 40.0), p(150.0, 4.0), p(186.0, 32.0)], shade, 1.0);
    canvas.polygon(&[p(148.0, 52.0), p(116.0, 18.0), p(170.0, 36.0)], fur, 1.0);
    canvas.polygon(&[p(148.0, 45.0), p(127.0, 26.0), p(161.0, 39.0)], [0.95, 0.5, 0.75], 1.0);
    // Cheek fur and a closed eye.
    canvas.polygon(&[p(158.0, 62.0), p(186.0, 70.0), p(158.0, 74.0), p(166.0, 82.0), p(146.0, 74.0)], light, 1.0);
    sweep(canvas, p(167.0, 45.0), p(178.0, 52.0), p(184.0, 39.0), 2.8, 2.0, BLACK);
    // The howl rising.
    for i in 0..3 {
        let at = (t * 0.6 + i as f32 / 3.0).fract();
        let r = 10.0 + at * 44.0;
        for k in 0..=16 {
            let a = -1.0 + k as f32 / 16.0 * 1.3;
            canvas.dot(226.0 + a.cos() * r, 14.0 + a.sin() * r, 2.3, [0.3, 1.0, 0.95], 1.0 - at);
        }
    }
}

pub(crate) fn owl(time: f32, canvas: &mut Canvas) {
    let t = safe(time);
    canvas.clear(BLACK);
    stars(canvas, t, 60, 67);
    // A crescent behind.
    canvas.dot(52.0, 46.0, 28.0, [1.0, 0.9, 0.5], 1.0);
    canvas.dot(66.0, 38.0, 25.0, BLACK, 1.0);
    let cx = 192.0;
    let bob = (t * 1.5).sin() * 2.0;
    let p = |x: f32, y: f32| (cx + x, y + bob);
    let ruffle = (t * 1.1).sin().max(0.0).powi(6) * 14.0;
    // Wings.
    for s in [-1.0, 1.0] {
        for i in 0..5 {
            let k = i as f32;
            let colour = if i % 2 == 0 { [0.55, 0.22, 0.75] } else { [0.3, 0.35, 0.95] };
            sweep(canvas, p(s * 46.0, 80.0 + k * 5.0), p(s * (108.0 - k * 9.0 + ruffle), 110.0 + k * 8.0), p(s * (76.0 - k * 11.0 + ruffle), 172.0 + k * 6.0), 17.0, 2.0, colour);
        }
    }
    // Body.
    blob(canvas, &[p(0.0, 64.0), p(52.0, 82.0), p(66.0, 130.0), p(46.0, 172.0), p(0.0, 188.0), p(-46.0, 172.0), p(-66.0, 130.0), p(-52.0, 82.0)], [0.85, 0.42, 0.1]);
    blob(canvas, &[p(0.0, 92.0), p(36.0, 106.0), p(42.0, 144.0), p(24.0, 174.0), p(0.0, 180.0), p(-24.0, 174.0), p(-42.0, 144.0), p(-36.0, 106.0)], [1.0, 0.86, 0.55]);
    for row in 0..5 {
        let count = [3, 4, 4, 3, 2][row];
        for i in 0..count {
            let x = (i as f32 - (count - 1) as f32 / 2.0) * 19.0;
            let y = 112.0 + row as f32 * 14.0;
            canvas.line(p(x - 6.0, y - 4.0), p(x, y + 3.0), 2.4, [0.8, 0.3, 0.05], 1.0);
            canvas.line(p(x, y + 3.0), p(x + 6.0, y - 4.0), 2.4, [0.8, 0.3, 0.05], 1.0);
        }
    }
    // Head and ear tufts.
    for s in [-1.0, 1.0] {
        canvas.polygon(&[p(s * 30.0, 30.0), p(s * 78.0, 0.0), p(s * 66.0, 50.0)], [0.9, 0.45, 0.1], 1.0);
        canvas.polygon(&[p(s * 44.0, 30.0), p(s * 68.0, 12.0), p(s * 62.0, 40.0)], [1.0, 0.75, 0.3], 1.0);
    }
    canvas.ellipse(cx, 62.0 + bob, 70.0, 46.0, [0.9, 0.45, 0.1], 1.0);
    let open = blink(t);
    let look = (t * 0.6).sin() * 5.0;
    for s in [-1.0, 1.0] {
        let x = cx + s * 31.0;
        canvas.dot(x, 62.0 + bob, 34.0, [1.0, 0.9, 0.65], 1.0);
        canvas.ellipse(x, 62.0 + bob, 25.0, 25.0 * open, [1.0, 0.72, 0.0], 1.0);
        canvas.ellipse(x + look, 62.0 + bob, 13.0, 13.0 * open, BLACK, 1.0);
        canvas.dot(x + look + 6.0, 56.0 + bob, 4.5 * open, [1.0, 1.0, 1.0], 1.0);
        sweep(canvas, p(s * 66.0, 40.0), p(s * 30.0, 22.0), p(0.0, 48.0), 3.0, 6.0, [0.6, 0.2, 0.05]);
    }
    canvas.polygon(&[p(-11.0, 70.0), p(11.0, 70.0), p(0.0, 98.0)], [1.0, 0.5, 0.0], 1.0);
    canvas.line(p(0.0, 72.0), p(0.0, 88.0), 2.5, [1.0, 0.85, 0.2], 1.0);
    // Branch with leaves, and feet gripping it.
    sweep(canvas, (30.0, 198.0), (190.0, 180.0), (372.0, 190.0), 10.0, 5.0, [0.55, 0.28, 0.12]);
    for (i, (x, y)) in [(44.0, 190.0), (78.0, 201.0), (96.0, 185.0), (292.0, 198.0), (326.0, 181.0), (362.0, 197.0)].into_iter().enumerate() {
        let sway = (t * 1.4 + i as f32).sin() * 4.0;
        canvas.ellipse(x + sway, y, 15.0, 7.0, [0.1, 0.8, 0.35], 1.0);
    }
    for s in [-1.0, 1.0] {
        for k in -1..=1 {
            let x = cx + s * 24.0 + k as f32 * 10.0;
            limb(canvas, (x, 182.0 + bob), (x, 196.0), 4.5, 3.5, [1.0, 0.7, 0.05]);
        }
    }
}

/// The middle joint of a two-part leg, bent forward (`bend` 1) or back (-1).
fn joint(hip: Point, foot: Point, upper: f32, lower: f32, bend: f32) -> (Point, Point) {
    let (dx, dy) = (foot.0 - hip.0, foot.1 - hip.1);
    let far = dx.hypot(dy).max(0.001);
    let reach = far.clamp((upper - lower).abs() + 0.5, upper + lower - 0.5);
    let along = (upper * upper - lower * lower + reach * reach) / (2.0 * reach);
    let out = (upper * upper - along * along).max(0.0).sqrt() * bend;
    let (ux, uy) = (dx / far, dy / far);
    let middle = (hip.0 + ux * along + uy * out, hip.1 + uy * along - ux * out);
    (middle, (hip.0 + ux * reach, hip.1 + uy * reach))
}

pub(crate) fn horse(time: f32, canvas: &mut Canvas) {
    let t = safe(time);
    canvas.clear(BLACK);
    // A low sun and racing ground.
    canvas.dot(318.0, 58.0, 34.0, [1.0, 0.35, 0.3], 1.0);
    for i in 0..4 {
        canvas.rect(280.0, 62.0 + i as f32 * 9.0, 80.0, 2.0 + i as f32, BLACK, 1.0);
    }
    stars(canvas, t, 24, 69);
    canvas.rect(0.0, 200.0, 384.0, 4.0, [0.65, 0.25, 0.75], 1.0);
    for i in 0..22 {
        let x = 424.0 - (t * (150.0 + hash(i, 2) * 60.0) + hash(i, 1) * 440.0).rem_euclid(440.0);
        canvas.line((x, 206.0 + hash(i, 3) * 8.0), (x + 16.0, 206.0 + hash(i, 3) * 8.0), 1.7, [0.4, 0.2, 0.7], 1.0);
    }
    let stride = t * 1.55;
    let rise = (stride * TAU + 0.6).sin() * 6.0;
    let pitch = (stride * TAU - 0.5).sin() * 5.0;
    let shoulder = (232.0, 108.0 + rise + pitch);
    let hip = (128.0, 108.0 + rise - pitch);
    let coat = [1.0, 0.55, 0.1];
    let shade = [0.6, 0.24, 0.04];
    let dark = [0.85, 0.08, 0.12];
    // A hoof's path: back along the ground, then lifted and thrown forward.
    let hoof = |root: f32, phase: f32| {
        let at = (stride + phase).fract();
        const DOWN: f32 = 0.36;
        if at < DOWN {
            (root + 34.0 - at / DOWN * 68.0, 196.0)
        } else {
            let u = (at - DOWN) / (1.0 - DOWN);
            let ease = 0.5 - (u * PI).cos() * 0.5;
            (root - 34.0 + ease * 68.0, 196.0 - (u * PI).sin() * 44.0)
        }
    };
    let leg = |canvas: &mut Canvas, fore: bool, phase: f32, colour: Rgb| {
        let root = if fore { shoulder } else { hip };
        let foot = hoof(root.0 + if fore { 8.0 } else { -4.0 }, phase);
        // The ankle sits just above and behind the hoof, and trails in the air.
        let lifted = ((196.0 - foot.1) / 44.0).clamp(0.0, 1.0);
        let ankle = (foot.0 - 4.0 + lifted * if fore { -5.0 } else { -9.0 }, foot.1 - 13.0 + lifted * 4.0);
        let (knee, ankle) = joint(root, ankle, 47.0, 45.0, if fore { 1.0 } else { -1.0 });
        let toe = (ankle.0 + foot.0 - (ankle.0 + 4.0) + 6.0 - lifted * 10.0, ankle.1 + 12.0 - lifted * 3.0);
        limb(canvas, root, knee, if fore { 13.0 } else { 17.0 }, 7.0, colour);
        limb(canvas, knee, ankle, 6.5, 4.8, colour);
        canvas.dot(knee.0, knee.1, 7.5, colour, 1.0);
        limb(canvas, ankle, toe, 4.8, 4.5, colour);
        limb(canvas, toe, (toe.0 + 4.0, toe.1 + 3.0), 5.5, 6.0, [1.0, 0.9, 0.7]);
    };
    // Far legs.
    leg(canvas, false, 0.88, shade);
    leg(canvas, true, 0.43, shade);
    // Tail streaming.
    for i in 0..6 {
        let k = i as f32;
        let wave = (t * 7.0 - k * 0.6).sin() * 8.0;
        sweep(canvas, (116.0, hip.1 - 18.0 + k), (80.0 - k * 3.0, hip.1 - 44.0 + k * 9.0), (34.0 + k * 6.0, hip.1 - 14.0 + k * 9.0 + wave), 8.0, 1.5, if i % 2 == 0 { dark } else { [1.0, 0.25, 0.05] });
    }
    // Body.
    let m = (shoulder.1 + hip.1) / 2.0;
    canvas.dot(hip.0 + 4.0, hip.1, 29.0, coat, 1.0);
    canvas.dot(shoulder.0 - 4.0, shoulder.1 + 1.0, 28.0, coat, 1.0);
    blob(canvas, &[(110.0, hip.1 - 16.0), (140.0, hip.1 - 28.0), (182.0, m - 19.0), (226.0, shoulder.1 - 29.0), (256.0, shoulder.1 - 8.0), (240.0, shoulder.1 + 24.0), (186.0, m + 28.0), (136.0, hip.1 + 22.0)], coat);
    // Neck and head.
    let nod = (stride * TAU + 1.6).sin() * 6.0;
    let poll = (288.0, shoulder.1 - 62.0 + nod);
    let muzzle = (338.0, shoulder.1 - 34.0 + nod * 1.3);
    blob(canvas, &[(212.0, shoulder.1 - 26.0), (250.0, shoulder.1 - 52.0 + nod * 0.6), (poll.0 - 6.0, poll.1 - 10.0), (poll.0 + 14.0, poll.1 + 4.0), (276.0, shoulder.1 - 26.0 + nod * 0.6), (256.0, shoulder.1 + 8.0), (232.0, shoulder.1 + 6.0)], coat);
    limb(canvas, (poll.0 + 2.0, poll.1 + 2.0), muzzle, 16.0, 9.0, coat);
    canvas.dot(muzzle.0, muzzle.1, 8.5, [1.0, 0.85, 0.65], 1.0);
    canvas.dot(muzzle.0 + 3.0, muzzle.1, 2.6, BLACK, 1.0);
    canvas.line((poll.0 + 16.0, poll.1 + 6.0), (muzzle.0 - 6.0, muzzle.1 - 5.0), 3.0, [1.0, 0.95, 0.85], 1.0);
    canvas.polygon(&[(poll.0 - 9.0, poll.1 - 6.0), (poll.0 - 6.0, poll.1 - 32.0), (poll.0 + 7.0, poll.1 - 8.0)], coat, 1.0);
    canvas.dot(poll.0 + 7.0, poll.1 + 1.0, 4.5, BLACK, 1.0);
    canvas.dot(poll.0 + 8.0, poll.1, 1.8, [1.0, 1.0, 1.0], 1.0);
    // Mane streaming back.
    for i in 0..9 {
        let k = i as f32 / 8.0;
        let base = (poll.0 - k * 62.0, poll.1 - 7.0 + k * (shoulder.1 - 20.0 - poll.1));
        let wave = (t * 8.0 - k * 5.0).sin() * 6.0;
        sweep(canvas, base, (base.0 - 22.0, base.1 - 16.0), (base.0 - 48.0, base.1 - 2.0 + wave), 6.5, 1.0, if i % 2 == 0 { dark } else { [1.0, 0.25, 0.05] });
    }
    // Near legs.
    leg(canvas, false, 0.0, coat);
    leg(canvas, true, 0.55, coat);
}

pub(crate) fn dolphin(time: f32, canvas: &mut Canvas) {
    let t = safe(time);
    canvas.clear(BLACK);
    stars(canvas, t, 24, 71);
    // Sunset behind.
    canvas.dot(192.0, 172.0, 64.0, [1.0, 0.45, 0.15], 1.0);
    canvas.dot(192.0, 172.0, 44.0, [1.0, 0.72, 0.2], 1.0);
    // The leap: up out of the water, over and back in.
    let s = ((t + 3.0) / 4.4).fract();
    let centre = (192.0 + (s - 0.5) * 150.0, 242.0 - (s * PI).sin() * 160.0);
    let tilt = (s - 0.5) * 1.9;
    let (cos, sin) = (tilt.cos(), tilt.sin());
    // Points are given along the body, facing right, with a curve to the back.
    let p = |x: f32, y: f32| {
        let y = y + x * x * 0.0021;
        (centre.0 + (x * cos - y * sin) * 1.12, centre.1 + (x * sin + y * cos) * 1.12)
    };
    let beat = (t * 5.0).sin() * 7.0;
    let skin = [0.1, 0.62, 0.95];
    let back = [0.1, 0.3, 0.8];
    // Tail flukes and far fin.
    blob(canvas, &[p(-104.0, 0.0), p(-132.0, -26.0 + beat), p(-148.0, -30.0 + beat), p(-132.0, -4.0 + beat), p(-124.0, 2.0 + beat), p(-134.0, 10.0 + beat), p(-146.0, 34.0 + beat), p(-124.0, 24.0 + beat)], back);
    blob(canvas, &[p(18.0, 20.0), p(2.0, 56.0), p(-10.0, 60.0), p(-2.0, 22.0)], back);
    // Body.
    let body = [p(128.0, 6.0), p(98.0, 2.0), p(80.0, -20.0), p(42.0, -34.0), p(-8.0, -32.0), p(-62.0, -17.0), p(-116.0, -5.0), p(-118.0, 7.0), p(-66.0, 16.0), p(-12.0, 30.0), p(40.0, 33.0), p(82.0, 22.0), p(104.0, 13.0)];
    blob(canvas, &body, skin);
    blob(canvas, &[p(128.0, 9.0), p(96.0, 10.0), p(66.0, 12.0), p(20.0, 18.0), p(-50.0, 12.0), p(-12.0, 29.0), p(40.0, 32.0), p(82.0, 21.0), p(104.0, 13.0)], [0.85, 0.98, 1.0]);
    blob(canvas, &[p(78.0, -20.0), p(42.0, -33.0), p(-8.0, -31.0), p(-62.0, -16.0), p(-112.0, -4.0), p(-40.0, -14.0), p(12.0, -16.0), p(56.0, -12.0)], back);
    // Dorsal fin, near flipper, mouth and eye.
    blob(canvas, &[p(16.0, -28.0), p(-6.0, -56.0), p(-28.0, -70.0), p(-22.0, -48.0), p(-28.0, -24.0)], back);
    blob(canvas, &[p(44.0, 18.0), p(28.0, 46.0), p(4.0, 62.0), p(16.0, 38.0), p(20.0, 20.0)], [0.15, 0.4, 0.9]);
    canvas.line(p(126.0, 7.0), p(82.0, 9.0), 2.2, [0.02, 0.15, 0.45], 1.0);
    let eye = p(72.0, -5.0);
    canvas.dot(eye.0, eye.1, 6.5, [1.0, 1.0, 1.0], 1.0);
    let pupil = p(74.0, -5.0);
    canvas.dot(pupil.0, pupil.1, 3.8, BLACK, 1.0);
    // The sea in front, row on row.
    let seas: [(f32, Rgb); 3] = [(172.0, [0.02, 0.6, 0.65]), (188.0, [0.03, 0.35, 0.8]), (203.0, [0.15, 0.12, 0.55])];
    for (row, (level, colour)) in seas.into_iter().enumerate() {
        for x in (0..384).step_by(3) {
            let x = x as f32;
            let y = level + (x * 0.045 + t * (1.4 + row as f32 * 0.5) + row as f32 * 2.0).sin() * 5.0;
            canvas.rect(x, y, 3.0, 216.0 - y, colour, 1.0);
            canvas.rect(x, y, 3.0, 3.0, [0.6, 1.0, 1.0], 1.0);
        }
    }
    // Spray where it leaves and meets the water.
    for (at, x) in [(0.2, 132.0), (0.8, 256.0)] {
        let age = (s - at) / 0.19;
        if (0.0..1.0).contains(&age) {
            for i in 0..36 {
                let vx = (hash(i, 73) - 0.5) * 120.0;
                let vy = 60.0 + hash(i, 74) * 90.0;
                canvas.dot(x + vx * age, 176.0 - vy * age + 80.0 * age * age, 3.5 - age * 1.5, [0.7, 0.95, 1.0], 1.0 - age);
            }
        }
    }
}

pub(crate) fn turtle(time: f32, canvas: &mut Canvas) {
    let t = safe(time);
    canvas.clear(BLACK);
    // Shafts of light and rising bubbles.
    for i in 0..6 {
        let x = 20.0 + i as f32 * 68.0 + (t * 0.5 + i as f32).sin() * 14.0;
        canvas.polygon(&[(x, 0.0), (x + 16.0, 0.0), (x - 30.0, 216.0), (x - 62.0, 216.0)], [0.0, 0.3, 0.55], 0.45);
    }
    for i in 0..30 {
        let y = 230.0 - (hash(i, 75) * 250.0 + t * (16.0 + hash(i, 76) * 20.0)).rem_euclid(250.0);
        let x = hash(i, 77) * 384.0 + (t * 2.0 + i as f32).sin() * 5.0;
        canvas.dot(x, y, 2.0 + hash(i, 78) * 3.5, [0.35, 0.8, 1.0], 1.0);
    }
    // The turtle seen from above, heading up and to the right.
    let tilt = -0.3 + (t * 0.5).sin() * 0.06;
    let (cos, sin) = (tilt.cos(), tilt.sin());
    let centre = (186.0 + (t * 0.6).sin() * 6.0, 110.0 + (t * 0.9).sin() * 5.0);
    let p = |x: f32, y: f32| (centre.0 + x * cos - y * sin, centre.1 + x * sin + y * cos);
    let stroke = (t * 1.8).sin();
    let skin = [0.45, 0.95, 0.35];
    let spot = [0.02, 0.5, 0.35];
    for side in [-1.0, 1.0] {
        let q = |x: f32, y: f32| p(x, y * side);
        // Front flipper, rowing.
        let sweep_x = stroke * 34.0;
        let front = [q(34.0, 40.0), q(70.0 + sweep_x * 0.5, 82.0), q(56.0 + sweep_x, 124.0), q(26.0 + sweep_x, 118.0), q(34.0 + sweep_x * 0.5, 86.0), q(4.0, 56.0)];
        blob(canvas, &front, skin);
        for i in 0..5 {
            let k = i as f32 / 4.0;
            let at = q(36.0 + sweep_x * k + (k * PI).sin() * 12.0, 54.0 + k * 62.0);
            canvas.dot(at.0, at.1, 7.0 - k * 3.0, spot, 1.0);
        }
        // Back flipper.
        let kick = -stroke * 10.0;
        blob(canvas, &[q(-54.0, 32.0), q(-92.0 + kick, 54.0), q(-112.0 + kick, 74.0), q(-84.0 + kick, 76.0), q(-46.0, 52.0)], skin);
    }
    blob(canvas, &[p(-78.0, -8.0), p(-112.0, 0.0), p(-78.0, 8.0)], skin);
    // Head.
    blob(canvas, &[p(68.0, -18.0), p(104.0, -26.0), p(134.0, -18.0), p(142.0, 0.0), p(134.0, 18.0), p(104.0, 26.0), p(68.0, 18.0)], skin);
    for side in [-1.0, 1.0] {
        let eye = p(118.0, side * 17.0);
        canvas.dot(eye.0, eye.1, 7.0, [1.0, 0.95, 0.3], 1.0);
        canvas.dot(eye.0, eye.1, 3.8, BLACK, 1.0);
    }
    for (x, y, r) in [(92.0, 0.0, 9.0), (110.0, -5.0, 5.0), (112.0, 8.0, 5.0)] {
        let at = p(x, y);
        canvas.dot(at.0, at.1, r, spot, 1.0);
    }
    // Shell: rim, then plates.
    let oval = |rx: f32, ry: f32| -> Vec<Point> {
        (0..36).map(|i| { let a = i as f32 / 36.0 * TAU; p(a.cos() * rx, a.sin() * ry) }).collect()
    };
    canvas.polygon(&oval(86.0, 66.0), [1.0, 0.75, 0.15], 1.0);
    canvas.polygon(&oval(74.0, 55.0), [0.45, 0.16, 0.05], 1.0);
    let plate = |canvas: &mut Canvas, x: f32, y: f32, r: f32, colour: Rgb| {
        let six = |r: f32| -> Vec<Point> {
            (0..6).map(|i| { let a = i as f32 / 6.0 * TAU; p(x + a.cos() * r, y + a.sin() * r) }).collect()
        };
        canvas.polygon(&six(r), colour, 1.0);
        canvas.polygon(&six(r * 0.55), mix(colour, [1.0, 0.95, 0.3], 0.5), 1.0);
    };
    for i in -1..=1 {
        plate(canvas, i as f32 * 40.0, 0.0, 21.0, [1.0, 0.45, 0.05]);
    }
    for side in [-1.0, 1.0] {
        for i in 0..4 {
            let x = -60.0 + i as f32 * 40.0;
            let y = side * if i == 0 || i == 3 { 24.0 } else { 36.0 };
            plate(canvas, x, y, if i == 0 || i == 3 { 14.0 } else { 18.0 }, [0.8, 0.3, 0.05]);
        }
    }
    for i in 0..22 {
        let a = i as f32 / 22.0 * TAU;
        let at = p(a.cos() * 80.0, a.sin() * 60.5);
        canvas.dot(at.0, at.1, 3.2, [0.45, 0.16, 0.05], 1.0);
    }
}

pub(crate) fn rocket(time: f32, canvas: &mut Canvas) {
    let t = safe(time);
    canvas.clear(BLACK);
    // Stars rushing past.
    for i in 0..45 {
        let y = (hash(i, 79) * 216.0 + t * (50.0 + hash(i, 80) * 90.0)).rem_euclid(216.0);
        let x = hash(i, 81) * 384.0;
        canvas.line((x, y), (x, y + 3.0 + hash(i, 80) * 9.0), 1.4, [0.6, 0.75, 1.0], 1.0);
    }
    // A ringed planet.
    canvas.dot(62.0, 58.0, 27.0, [0.7, 0.3, 0.95], 1.0);
    canvas.ellipse(62.0, 50.0, 22.0, 5.0, [1.0, 0.55, 0.85], 1.0);
    sweep(canvas, (18.0, 68.0), (62.0, 76.0), (108.0, 46.0), 3.0, 3.0, [1.0, 0.8, 0.3]);
    let cx = 192.0 + (t * 23.0).sin() * 1.2;
    let lift = (t * 1.3).sin() * 4.0;
    let p = |x: f32, y: f32| (cx + x, y + lift);
    // Flame: three tongues that flicker.
    for (wide, long, colour) in [(27.0, 74.0, [1.0, 0.18, 0.02]), (19.0, 58.0, [1.0, 0.55, 0.0]), (11.0, 40.0, [1.0, 0.95, 0.35])] {
        let flicker = (t * 17.0 + wide).sin() * 7.0 + (t * 29.0 + wide).sin() * 4.0;
        blob(canvas, &[p(-wide * 0.7, 152.0), p(wide * 0.7, 152.0), p(wide, 172.0), p(flicker * 0.3, 154.0 + long + flicker), p(-wide, 172.0)], colour);
    }
    // Smoke billowing from below.
    for i in 0..44 {
        let age = (t * 0.45 + hash(i, 82)).fract();
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let x = 192.0 + side * (14.0 + age * (80.0 + hash(i, 83) * 110.0));
        let y = 214.0 - hash(i, 84) * 18.0 - (age * PI).sin() * 14.0;
        let colour = mix([1.0, 0.6, 0.3], [0.35, 0.3, 0.6], age * 1.4);
        canvas.dot(x, y, 7.0 + age * 17.0, colour, 1.0);
        canvas.dot(x - 3.0, y - 4.0, 4.0 + age * 9.0, mix(colour, [1.0, 0.95, 0.9], 0.3), 1.0);
    }
    // Fins, body and nose.
    for side in [-1.0, 1.0] {
        blob(canvas, &[p(side * 24.0, 92.0), p(side * 52.0, 126.0), p(side * 62.0, 166.0), p(side * 44.0, 152.0), p(side * 22.0, 146.0)], [1.0, 0.12, 0.2]);
    }
    blob(canvas, &[p(0.0, 3.0), p(19.0, 24.0), p(32.0, 62.0), p(32.0, 112.0), p(22.0, 148.0), p(0.0, 150.0), p(-22.0, 148.0), p(-32.0, 112.0), p(-32.0, 62.0), p(-19.0, 24.0)], [0.92, 0.95, 1.0]);
    // A shaded side and a red nose.
    blob(canvas, &[p(14.0, 40.0), p(31.0, 70.0), p(31.0, 112.0), p(21.0, 146.0), p(12.0, 146.0), p(18.0, 100.0)], [0.4, 0.55, 0.85]);
    canvas.polygon(&[p(0.0, 2.0), p(12.0, 14.0), p(21.0, 30.0), p(25.0, 39.0), p(-25.0, 39.0), p(-21.0, 30.0), p(-12.0, 14.0)], [1.0, 0.12, 0.2], 1.0);
    canvas.dot(cx, 70.0 + lift, 19.0, [1.0, 0.7, 0.1], 1.0);
    canvas.dot(cx, 70.0 + lift, 13.0, [0.05, 0.6, 1.0], 1.0);
    canvas.dot(cx - 4.0, 66.0 + lift, 4.5, [0.85, 1.0, 1.0], 1.0);
    canvas.rect(cx - 31.0, 103.0 + lift, 62.0, 7.0, [1.0, 0.12, 0.2], 1.0);
    canvas.rect(cx - 30.0, 115.0 + lift, 60.0, 6.0, [0.1, 0.4, 1.0], 1.0);
    limb(canvas, p(0.0, 122.0), p(0.0, 162.0), 3.0, 4.5, [0.8, 0.08, 0.15]);
    canvas.rect(cx - 19.0, 148.0 + lift, 38.0, 8.0, [0.5, 0.55, 0.7], 1.0);
}

pub(crate) fn ship(time: f32, canvas: &mut Canvas) {
    let t = safe(time);
    canvas.clear(BLACK);
    stars(canvas, t, 40, 85);
    canvas.dot(338.0, 44.0, 26.0, [1.0, 0.8, 0.35], 1.0);
    let roll = (t * 0.9).sin() * 0.04;
    let heave = (t * 1.3).sin() * 4.0;
    let (cos, sin) = (roll.cos(), roll.sin());
    let p = |x: f32, y: f32| {
        let (dx, dy) = (x - 192.0, y - 170.0);
        (192.0 + dx * cos - dy * sin, 170.0 + heave + dx * sin + dy * cos)
    };
    let wood = [0.75, 0.38, 0.1];
    // Masts and bowsprit.
    for (x, top) in [(100.0, 30.0), (182.0, 6.0), (270.0, 34.0)] {
        limb(canvas, p(x, 165.0), p(x, top), 3.5, 2.5, wood);
    }
    limb(canvas, p(304.0, 152.0), p(372.0, 116.0), 3.5, 2.0, wood);
    // Square sails, full of wind, set from the top down.
    let gust = (t * 1.7).sin() * 3.0;
    let sails: [(f32, f32, f32, f32); 7] = [
        (100.0, 40.0, 26.0, 40.0),
        (100.0, 88.0, 36.0, 54.0),
        (182.0, 16.0, 24.0, 28.0),
        (182.0, 49.0, 36.0, 42.0),
        (182.0, 97.0, 47.0, 46.0),
        (270.0, 44.0, 24.0, 40.0),
        (270.0, 90.0, 32.0, 52.0),
    ];
    for (i, (x, y, half, tall)) in sails.into_iter().enumerate() {
        let full = 14.0 + gust + (t * 2.0 + i as f32).sin() * 1.5;
        blob(canvas, &[p(x - half, y), p(x, y + 3.0), p(x + half, y), p(x + half + full * 0.6, y + tall * 0.55), p(x + half - 2.0, y + tall), p(x, y + tall - 6.0 + full * 0.3), p(x - half + 2.0, y + tall), p(x - half + full * 0.7, y + tall * 0.55)], [1.0, 0.9, 0.68]);
        blob(canvas, &[p(x - half + 3.0, y + 4.0), p(x - half * 0.3, y + 7.0), p(x - half * 0.3 + full * 0.6, y + tall * 0.55), p(x - half * 0.4, y + tall - 6.0), p(x - half + 4.0, y + tall - 3.0), p(x - half + full * 0.6 + 3.0, y + tall * 0.55)], [0.95, 0.6, 0.35]);
        limb(canvas, p(x - half - 4.0, y), p(x + half + 4.0, y), 2.5, 2.5, wood);
    }
    // A red cross on the main sail.
    limb(canvas, p(194.0, 103.0), p(194.0, 134.0), 4.0, 4.0, [0.95, 0.08, 0.1]);
    limb(canvas, p(174.0, 115.0), p(214.0, 115.0), 4.0, 4.0, [0.95, 0.08, 0.1]);
    // Jib and flags.
    canvas.polygon(&[p(280.0, 40.0), p(366.0, 116.0), p(302.0, 138.0)], [0.55, 0.85, 1.0], 1.0);
    for (i, (x, top)) in [(100.0, 30.0), (182.0, 7.0), (270.0, 34.0)].into_iter().enumerate() {
        let wave = (t * 6.0 + i as f32 * 2.0).sin() * 4.0;
        canvas.polygon(&[p(x, top - 6.0), p(x - 18.0, top - 4.0 + wave), p(x - 36.0, top - wave), p(x - 18.0, top + 6.0 + wave), p(x, top + 6.0)], [1.0, 0.1, 0.25], 1.0);
    }
    // Hull with a high stern, trim and lit ports.
    canvas.polygon(&[p(46.0, 132.0), p(96.0, 138.0), p(100.0, 154.0), p(268.0, 156.0), p(272.0, 148.0), p(330.0, 142.0), p(300.0, 180.0), p(266.0, 198.0), p(96.0, 198.0), p(62.0, 178.0)], wood, 1.0);
    canvas.polygon(&[p(66.0, 176.0), p(306.0, 172.0), p(266.0, 198.0), p(96.0, 198.0)], [0.55, 0.12, 0.08], 1.0);
    for (a, b) in [((46.0, 132.0), (96.0, 138.0)), ((100.0, 154.0), (268.0, 156.0)), ((272.0, 148.0), (330.0, 142.0))] {
        limb(canvas, p(a.0, a.1), p(b.0, b.1), 3.5, 3.5, [1.0, 0.75, 0.15]);
    }
    for i in 0..7 {
        let at = p(96.0 + i as f32 * 30.0, 166.0);
        canvas.dot(at.0, at.1, 5.5, [1.0, 0.75, 0.15], 1.0);
        canvas.dot(at.0, at.1, 3.0, [1.0, 1.0, 0.6], 1.0);
    }
    // Rolling waves.
    let seas: [(f32, Rgb); 2] = [(188.0, [0.02, 0.55, 0.75]), (202.0, [0.05, 0.22, 0.75])];
    for (row, (level, colour)) in seas.into_iter().enumerate() {
        for x in (0..384).step_by(3) {
            let x = x as f32;
            let y = level + (x * 0.05 + t * (2.0 + row as f32) + row as f32 * 2.4).sin() * 6.0;
            canvas.rect(x, y, 3.0, 216.0 - y, colour, 1.0);
            canvas.rect(x, y, 3.0, 3.0, [0.7, 1.0, 1.0], 1.0);
        }
    }
}
