//! Five more shapes and five more outdoor scenes.

use crate::anim::size;
use crate::art::{cloud, mix, noise, Backdrop};
use crate::draw::{rainbow, Rgb};
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

type Point = (f32, f32);
type P3 = [f32; 3];

const WHITE: Rgb = [1.0; 3];

/// The time, kept finite and small enough to stay smooth.
fn safe(time: f32) -> f32 {
    if time.is_finite() { time.rem_euclid(36_000.0) } else { 0.0 }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A filled shape with smoothed edges.
fn fill(canvas: &mut Canvas, corners: &[Point], colour: Rgb, alpha: f32) {
    let (mut low, mut high) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
    for c in corners {
        low = (low.0.min(c.0), low.1.min(c.1));
        high = (high.0.max(c.0), high.1.max(c.1));
    }
    let left = low.0.floor().max(0.0) as i32;
    let right = high.0.ceil().min(canvas.width as f32) as i32;
    let top = low.1.floor().max(0.0) as i32;
    let bottom = high.1.ceil().min(canvas.height as f32) as i32;
    if right <= left || bottom <= top {
        return;
    }
    let mut cover = vec![0.0f32; (right - left) as usize];
    let mut crossings = Vec::with_capacity(8);
    for row in top..bottom {
        cover.fill(0.0);
        for part in 0..4 {
            let y = row as f32 + (part as f32 + 0.5) / 4.0;
            crossings.clear();
            for (i, &a) in corners.iter().enumerate() {
                let b = corners[(i + 1) % corners.len()];
                if (a.1 <= y) != (b.1 <= y) {
                    crossings.push(a.0 + (y - a.1) / (b.1 - a.1) * (b.0 - a.0));
                }
            }
            crossings.sort_by(f32::total_cmp);
            for &[from, to] in crossings.as_chunks::<2>().0 {
                let (from, to) = (from.max(left as f32), to.min(right as f32));
                for px in from.floor() as i32..to.ceil() as i32 {
                    cover[(px - left) as usize] += (to.min(px as f32 + 1.0) - from.max(px as f32)).clamp(0.0, 1.0) * 0.25;
                }
            }
        }
        for (i, &c) in cover.iter().enumerate() {
            if c > 0.0 {
                canvas.blend(left + i as i32, row, colour, alpha * c.min(1.0));
            }
        }
    }
}

/// A stroke along the points, its half width given for each step from 0 to 1.
fn stroke(canvas: &mut Canvas, points: &[Point], wide: impl Fn(f32) -> f32, colour: Rgb, alpha: f32) {
    let last = points.len() - 1;
    let mut left = Vec::with_capacity(points.len() * 2);
    let mut right = Vec::with_capacity(points.len());
    for (i, &p) in points.iter().enumerate() {
        let (a, b) = (points[i.saturating_sub(1)], points[(i + 1).min(last)]);
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let long = dx.hypot(dy).max(0.001);
        let wide = wide(i as f32 / last.max(1) as f32);
        left.push((p.0 - dy / long * wide, p.1 + dx / long * wide));
        right.push((p.0 + dy / long * wide, p.1 - dx / long * wide));
    }
    left.extend(right.into_iter().rev());
    fill(canvas, &left, colour, alpha);
}

fn curve<const N: usize>(a: Point, bend: Point, b: Point) -> [Point; N] {
    std::array::from_fn(|i| {
        let t = i as f32 / (N - 1) as f32;
        let u = 1.0 - t;
        (u * u * a.0 + 2.0 * u * t * bend.0 + t * t * b.0, u * u * a.1 + 2.0 * u * t * bend.1 + t * t * b.1)
    })
}

/// An ellipse with smooth edges, turned by `angle`.
#[allow(clippy::too_many_arguments)]
fn oval(canvas: &mut Canvas, x: f32, y: f32, wide: f32, tall: f32, angle: f32, colour: Rgb, alpha: f32) {
    let (s, c) = angle.sin_cos();
    let points: [Point; 32] = std::array::from_fn(|i| {
        let (v, u) = (i as f32 / 32.0 * TAU).sin_cos();
        (x + u * wide * c - v * tall * s, y + u * wide * s + v * tall * c)
    });
    fill(canvas, &points, colour, alpha);
}

/// A dark studio with a pool of colour, grained so the fade shows no bands.
fn studio(canvas: &mut Canvas, back: &mut Backdrop, tint: Rgb) {
    back.lay(canvas, 1, |canvas| {
        let aspect = canvas.width as f32 / canvas.height as f32;
        canvas.paint(|x, y| {
            let far = ((x - 0.5) * aspect).hypot(y - 0.48);
            let light = (1.0 - far / 0.95).max(0.0).powi(2);
            let grain = (hash((x * 4096.0) as i32, (y * 4096.0) as i32) - 0.5) / 255.0;
            mix([0.008, 0.01, 0.025], tint, light).map(|v| v + grain)
        });
    });
}

/// A four-pointed glint.
fn glint(canvas: &mut Canvas, x: f32, y: f32, long: f32, colour: Rgb, strength: f32) {
    if strength <= 0.01 {
        return;
    }
    canvas.glow(x, y, long * 0.55, colour, strength * 0.8);
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        fill(canvas, &[(x + dy * long * 0.06, y + dx * long * 0.06), (x + dx * long, y + dy * long), (x - dy * long * 0.06, y - dx * long * 0.06)], WHITE, strength);
    }
}

/// Turns about the upright axis, then tips towards the viewer.
fn turn(p: P3, yaw: f32, pitch: f32) -> P3 {
    let (s, c) = yaw.sin_cos();
    let (x, z) = (p[0] * c - p[2] * s, p[0] * s + p[2] * c);
    let (s, c) = pitch.sin_cos();
    [x, p[1] * c - z * s, p[1] * s + z * c]
}

fn dot3(a: P3, b: P3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normal(a: P3, b: P3, c: P3) -> P3 {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
    let long = dot3(n, n).sqrt().max(1e-9);
    n.map(|v| v / long)
}

/// A point in perspective: `unit` pixels to one length at the middle.
fn project(p: P3, centre: Point, unit: f32) -> Point {
    let near = 6.0 / (6.0 - p[2].min(4.0));
    (centre.0 + p[0] * near * unit, centre.1 - p[1] * near * unit)
}

/// The side length that fits both ways round.
fn fit(canvas: &Canvas) -> f32 {
    let (w, h) = size(canvas);
    h.min(w * 1.1)
}

// ---------------------------------------------------------------- Shapes

pub(crate) fn ribbon_sphere(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let time = safe(time);
    let (w, h) = size(canvas);
    studio(canvas, back, [0.09, 0.06, 0.17]);
    let u = fit(canvas);
    let centre = (w / 2.0, h * 0.48);
    canvas.shadow(w / 2.0, h * 0.91, u * 0.3, u * 0.035, 0.5);
    canvas.glow(centre.0, centre.1, u * 0.34, [0.95, 0.65, 0.4], 0.22 + 0.05 * (time * 1.3).sin());
    const STEPS: usize = 150;
    const BANDS: usize = 6;
    let twist = 1.5 + 0.9 * (time * 0.23).sin();
    let mut quads: Vec<(f32, [Point; 4], Rgb)> = Vec::with_capacity(STEPS * BANDS);
    for band in 0..BANDS {
        let start = band as f32 / BANDS as f32 * TAU;
        let at = |i: usize, side: f32| -> P3 {
            let lat = (i as f32 / STEPS as f32 - 0.5) * PI * 0.94;
            let width = 0.31 * (0.82 + 0.18 * (time * 0.9 + lat * 3.0 + start).sin());
            let lon = start + lat * twist + side * width;
            let p = [lat.cos() * lon.cos(), lat.sin(), lat.cos() * lon.sin()];
            turn(p, time * 0.34, 0.42 + 0.14 * (time * 0.17).sin())
        };
        let mut last = [at(0, -1.0), at(0, 1.0)];
        for i in 1..=STEPS {
            let next = [at(i, -1.0), at(i, 1.0)];
            let p = [last[0], last[1], next[1], next[0]];
            last = next;
            let mid: P3 = std::array::from_fn(|k| (p[0][k] + p[2][k]) / 2.0);
            let long = dot3(mid, mid).sqrt().max(1e-6);
            let out = mid.map(|v| v / long);
            let inside = out[2] < 0.0;
            let n = if inside { out.map(|v| -v) } else { out };
            let light = dot3(n, [-0.45, 0.6, 0.66]).max(0.0);
            let shine = dot3(n, [-0.25, 0.34, 0.9]).max(0.0).powi(36) * if inside { 0.15 } else { 0.75 };
            let hue = band as f32 / BANDS as f32 * 0.55 + 0.5 + i as f32 / STEPS as f32 * 0.18 + time * 0.012;
            let base = mix(rainbow(hue), WHITE, 0.2);
            let rim = (1.0 - n[2].abs()).powi(3) * 0.35;
            let depth = 0.72 + 0.28 * mid[2];
            let colour = if inside {
                base.map(|c| c * (0.12 + 0.3 * light) * (0.8 + 0.2 * depth) + shine)
            } else {
                base.map(|c| c * (0.2 + 0.82 * light) * depth + rim + shine)
            };
            let q = p.map(|p| project(p, centre, u * 0.34));
            // Grown a little along the band, so that no seams show.
            let grow = |a: Point, b: Point| {
                let (dx, dy) = (a.0 - b.0, a.1 - b.1);
                let long = dx.hypot(dy).max(0.001);
                (a.0 + dx / long * 0.45, a.1 + dy / long * 0.45)
            };
            quads.push((mid[2], [grow(q[0], q[3]), grow(q[1], q[2]), grow(q[2], q[1]), grow(q[3], q[0])], colour));
        }
    }
    quads.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (_, q, colour) in quads {
        fill(canvas, &q, colour, 1.0);
    }
}

/// The corners of a round brilliant cut, and its faces.
fn brilliant() -> (Vec<P3>, Vec<Vec<usize>>) {
    let ring = |n: usize, radius: f32, y: f32, shift: f32| {
        (0..n).map(move |i| {
            let a = (i as f32 + shift) / n as f32 * TAU;
            [a.cos() * radius, y, a.sin() * radius]
        })
    };
    let mut points: Vec<P3> = Vec::new();
    points.extend(ring(8, 0.55, 0.47, 0.0)); // table 0..8
    points.extend(ring(8, 0.8, 0.31, 0.5)); // star 8..16
    points.extend(ring(16, 1.0, 0.09, 0.0)); // girdle top 16..32
    points.extend(ring(16, 1.0, 0.02, 0.0)); // girdle foot 32..48
    points.extend(ring(8, 0.42, -0.6, 0.5)); // pavilion 48..56
    points.push([0.0, -0.95, 0.0]); // culet 56
    let mut faces = vec![(0..8).collect::<Vec<_>>()];
    for i in 0..8 {
        let next = (i + 1) % 8;
        let before = (i + 7) % 8;
        let g = |k: usize| 16 + k % 16;
        faces.push(vec![i, 8 + i, next]);
        faces.push(vec![i, 8 + before, g(2 * i), 8 + i]);
        faces.push(vec![8 + i, g(2 * i), g(2 * i + 1)]);
        faces.push(vec![8 + i, g(2 * i + 1), g(2 * i + 2)]);
        let low = 48 + i;
        let prior = 48 + before;
        faces.push(vec![g(2 * i) + 16, low, 56, prior]);
        faces.push(vec![g(2 * i) + 16, g(2 * i + 1) + 16, low]);
        faces.push(vec![g(2 * i + 1) + 16, g(2 * i + 2) + 16, low]);
    }
    for i in 0..16 {
        let next = (i + 1) % 16;
        faces.push(vec![16 + i, 32 + i, 32 + next, 16 + next]);
    }
    (points, faces)
}

pub(crate) fn cut_gem(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let time = safe(time);
    let (w, h) = size(canvas);
    studio(canvas, back, [0.05, 0.1, 0.19]);
    let u = fit(canvas);
    let bob = (time * 0.8).sin() * u * 0.018;
    let centre = (w / 2.0, h * 0.43 + bob);
    canvas.shadow(w / 2.0, h * 0.87, u * 0.27 - bob, u * 0.04, 0.55);
    // Coloured light thrown onto the floor.
    for i in 0..7 {
        let a = time * 0.3 + i as f32 * TAU / 7.0;
        let colour = mix(rainbow(i as f32 / 7.0), WHITE, 0.25);
        oval(canvas, w / 2.0 + a.cos() * u * 0.3, h * 0.87 + a.sin() * u * 0.05, u * 0.05, u * 0.006, 0.0, colour, 0.18 + 0.14 * (time * 1.1 + i as f32 * 2.0).sin());
    }
    canvas.glow(centre.0, centre.1, u * 0.52, [0.35, 0.6, 1.0], 0.2);
    let (points, faces) = brilliant();
    let yaw = time * 0.32;
    let pitch = 0.46 + 0.1 * (time * 0.41).sin();
    let turned: Vec<P3> = points.iter().map(|&p| turn(p, yaw, pitch)).collect();
    let middle = turn([0.0, -0.1, 0.0], yaw, pitch);
    let shown: Vec<Point> = turned.iter().map(|&p| project(p, centre, u * 0.33)).collect();
    let mut glints = Vec::new();
    for front in [false, true] {
        for (index, face) in faces.iter().enumerate() {
            let mut n = normal(turned[face[0]], turned[face[1]], turned[face[2]]);
            let p = turned[face[0]];
            if dot3(n, [p[0] - middle[0], p[1] - middle[1], p[2] - middle[2]]) < 0.0 {
                n = n.map(|v| -v);
            }
            if (n[2] > 0.0) != front {
                continue;
            }
            // The view bounced off the face picks up bands of light and dark.
            let r = [2.0 * n[2] * n[0], 2.0 * n[2] * n[1], 2.0 * n[2] * n[2] - 1.0];
            let band = (r[0] * 5.0 + r[1] * 3.0 + time * 0.5 + index as f32 * 0.9).sin() * (r[1] * 6.0 - r[2] * 2.0 + index as f32 * 2.3).sin();
            let bright = smooth(band * 0.8 + 0.5);
            let fire = rainbow(r[0] * 0.9 + r[1] * 0.6 + index as f32 * 0.137 + time * 0.05);
            let mut colour = mix([0.03, 0.09, 0.24], [0.68, 0.88, 1.0], bright);
            colour = mix(colour, fire, (hash(index as i32, 4) - 0.35).max(0.0) * 1.1);
            let flash = dot3(n, [-0.35, 0.5, 0.79]).max(0.0).powi(24);
            colour = colour.map(|c| c + flash * 0.8);
            let shape: Vec<Point> = face.iter().map(|&i| shown[i]).collect();
            fill(canvas, &shape, colour, if front { 0.7 } else { 1.0 });
            if front {
                for (k, &a) in shape.iter().enumerate() {
                    canvas.line(a, shape[(k + 1) % shape.len()], 0.35, [0.85, 0.95, 1.0], 0.28 + 0.4 * flash);
                }
            }
        }
    }
    for i in 0..16 {
        let k = if i < 8 { i } else { 8 + i };
        let pulse = (time * 1.7 + i as f32 * 2.4).sin().max(0.0).powi(12);
        if turned[k][2] > 0.1 {
            glints.push((shown[k], pulse));
        }
    }
    for (p, pulse) in glints {
        glint(canvas, p.0, p.1, u * 0.09 * pulse, [0.75, 0.88, 1.0], pulse);
    }
    for i in 0..45 {
        let x = hash(i, 71) * w;
        let y = (hash(i, 72) * h - time * (4.0 + hash(i, 73) * 8.0)).rem_euclid(h);
        let twinkle = (time * (0.7 + hash(i, 74)) + i as f32).sin().max(0.0).powi(4);
        glint(canvas, x, y, u * 0.016 * (0.4 + hash(i, 75)), [0.6, 0.75, 1.0], twinkle * 0.6);
    }
}

pub(crate) fn pendulum_wave(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let time = safe(time);
    let (w, h) = size(canvas);
    studio(canvas, back, [0.07, 0.1, 0.17]);
    let u = h.min(w * 0.8);
    const MANY: usize = 22;
    // The camera looks along the beam, a little from one side and above.
    let view = |p: P3| -> (Point, f32) {
        let p = turn(p, -0.5, 0.2);
        let near = 4.2 / (4.2 - p[2].min(3.0));
        ((w * 0.5 + p[0] * near * u * 0.43, h * 0.47 - p[1] * near * u * 0.43), near)
    };
    let place = |i: usize, t: f32| -> (P3, P3) {
        let z = 1.15 - i as f32 / (MANY - 1) as f32 * 2.5;
        // Each makes one swing more than its neighbour in every round.
        let swing = 0.56 * (TAU * (24 + i) as f32 * (t / 60.0).fract()).cos();
        let long = 1.55 * (24.0 / (24 + i) as f32).powf(0.9);
        ([0.0, 0.85, z], [swing.sin() * long, 0.85 - swing.cos() * long, z])
    };
    let floor = -1.02;
    let (rail_a, rail_b) = (view([0.0, 0.85, 1.3]).0, view([0.0, 0.85, -1.5]).0);
    for z in [1.3, -1.5] {
        for side in [-0.95, 0.95] {
            stroke(canvas, &[view([0.0, 0.85, z]).0, view([side, floor, z]).0], |_| u * 0.006, [0.2, 0.23, 0.32], 1.0);
        }
    }
    for i in (0..MANY).rev() {
        let (pivot, bob) = place(i, time);
        let colour = mix(rainbow(i as f32 / MANY as f32 * 0.85), WHITE, 0.12);
        let (shade, near) = view([bob[0], floor, bob[2]]);
        oval(canvas, shade.0, shade.1, u * 0.032 * near, u * 0.008 * near, 0.0, colour, 0.2);
        let (from, _) = view(pivot);
        let (to, near) = view(bob);
        canvas.line(from, to, 0.45, [0.6, 0.66, 0.8], 0.45);
        for ghost in (1..7).rev() {
            let (p, near) = view(place(i, (time - ghost as f32 * 0.03).max(0.0)).1);
            canvas.dot(p.0, p.1, u * 0.02 * near * (1.0 - ghost as f32 / 10.0), colour, 0.1);
        }
        let radius = u * 0.027 * near;
        canvas.glow(to.0, to.1, radius * 2.6, colour, 0.32);
        canvas.sphere(to.0, to.1, radius, colour, (-1.0, -1.2));
    }
    stroke(canvas, &[rail_a, rail_b], |t| u * (0.012 - 0.005 * t), [0.5, 0.55, 0.68], 1.0);
    canvas.line(rail_a, rail_b, 0.6, [0.85, 0.9, 1.0], 0.7);
}

pub(crate) fn twist_stack(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let time = safe(time);
    let (w, h) = size(canvas);
    studio(canvas, back, [0.14, 0.07, 0.13]);
    let u = h.min(w * 1.3);
    const SLABS: usize = 26;
    let centre = (w / 2.0, h * 0.515);
    canvas.shadow(w / 2.0, h * 0.89, u * 0.34, u * 0.07, 0.65);
    let pitch = 0.44;
    for i in 0..SLABS {
        let t = i as f32 / (SLABS - 1) as f32;
        let wave = time * 0.9 - t * 2.6;
        let yaw = time * 0.25 + wave.sin() * 1.15;
        let half = 0.66 - 0.2 * (PI * t).sin() + 0.035 * (wave * 2.0).sin();
        let low = -1.08 + t * 2.1;
        let high = low + 0.056;
        // A square with rounded corners.
        let outline: [Point; 28] = std::array::from_fn(|k| {
            let (corner, step) = (k / 7, (k % 7) as f32 / 6.0);
            let a = (corner as f32 + step) * PI / 2.0;
            let (sx, sz) = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][corner];
            let inner = half * 0.7;
            (sx * inner + a.cos() * half * 0.3, sz * inner + a.sin() * half * 0.3)
        });
        let at = |k: usize, y: f32| turn([outline[k % 28].0, y, outline[k % 28].1], yaw, pitch);
        let hue = 0.92 + t * 0.62 + time * 0.015;
        let base = mix(rainbow(hue), WHITE, 0.24);
        for k in 0..28 {
            let n = normal(at(k, low), at(k + 1, low), at(k, high));
            let n = if n[2] < 0.0 { n.map(|v| -v) } else { n };
            let q = [at(k, low), at(k + 1, low), at(k + 1, high), at(k, high)];
            let mid: P3 = std::array::from_fn(|a| (q[0][a] + q[1][a]) / 2.0);
            let axis = turn([0.0, low, 0.0], yaw, pitch);
            let out = [mid[0] - axis[0], mid[1] - axis[1], mid[2] - axis[2]];
            let facing = normal(at(k, low), at(k + 1, low), at(k, high));
            let facing = if dot3(facing, out) < 0.0 { facing.map(|v| -v) } else { facing };
            if facing[2] <= 0.0 {
                continue;
            }
            let light = dot3(n, [-0.6, 0.35, 0.72]).max(0.0);
            let shine = dot3(n, [-0.33, 0.2, 0.92]).max(0.0).powi(30) * 0.45;
            let colour = base.map(|c| c * (0.16 + 0.7 * light) + shine);
            let mut shape = q.map(|p| project(p, centre, u * 0.34));
            shape[1].0 += (shape[1].0 - shape[0].0).signum() * 0.4;
            shape[2].0 += (shape[2].0 - shape[3].0).signum() * 0.4;
            fill(canvas, &shape, colour, 1.0);
        }
        let top: [Point; 28] = std::array::from_fn(|k| project(at(k, high), centre, u * 0.34));
        fill(canvas, &top, base.map(|c| c * 0.9 + 0.05), 1.0);
        let inner: [Point; 28] = std::array::from_fn(|k| {
            let p = [outline[k].0 * 0.86, high, outline[k].1 * 0.86];
            project(turn(p, yaw, pitch), centre, u * 0.34)
        });
        fill(canvas, &inner, base.map(|c| c * 0.74), 1.0);
        for k in 0..28 {
            canvas.line(top[k], top[(k + 1) % 28], 0.3, WHITE, 0.35);
        }
    }
}

/// Lays a soft disc of light with a bright rim, adding to what is there.
#[allow(clippy::too_many_arguments)]
fn halo(canvas: &mut Canvas, x: f32, y: f32, radius: f32, colour: Rgb, body: f32, rim: f32) {
    let reach = radius + 5.0;
    let top = (y - reach).floor().max(0.0) as i32;
    let bottom = (y + reach).ceil().min(canvas.height as f32) as i32;
    for py in top..bottom {
        let dy = py as f32 - y;
        let half = (reach * reach - dy * dy).max(0.0).sqrt();
        let from = (x - half).floor().max(0.0) as i32;
        let to = (x + half).ceil().min(canvas.width as f32) as i32;
        for px in from..to {
            let far = (px as f32 - x).hypot(dy);
            let inside = (radius - far + 0.5).clamp(0.0, 1.0);
            let near = (far - radius).abs();
            let edge = (1.6 - near).clamp(0.0, 1.0) + (1.0 - near / 5.0).max(0.0).powi(2) * 0.35;
            let amount = inside * body * (0.35 + 0.65 * (far / radius.max(1.0)).powi(3)) + edge * rim;
            let at = (py as u32 * canvas.width + px as u32) as usize * 4;
            for (byte, c) in canvas.pixels[at..at + 3].iter_mut().zip(colour) {
                // Light added this way never burns out to flat white.
                let old = f32::from(*byte);
                *byte = (old + (255.0 - old) * (c * amount).clamp(0.0, 1.0)) as u8;
            }
        }
    }
}

pub(crate) fn circle_bloom(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let time = safe(time);
    let (w, h) = size(canvas);
    studio(canvas, back, [0.07, 0.04, 0.14]);
    let u = w.min(h) * 0.94;
    let (cx, cy) = (w / 2.0, h / 2.0);
    let breath = 0.5 - 0.5 * (time * 0.55 + 0.9).cos();
    // Count, distance out, radius, turning speed, hue.
    for (ring, &(many, out, radius, speed, hue)) in [(12, 0.31, 0.135, 0.07, 0.52), (8, 0.21, 0.135, -0.11, 0.66), (6, 0.115, 0.115, 0.16, 0.86)].iter().enumerate() {
        let lag = 0.5 - 0.5 * (time * 0.55 + 0.9 - ring as f32 * 0.55).cos();
        for i in 0..many {
            let a = i as f32 / many as f32 * TAU + time * speed;
            let far = u * out * (0.45 + 0.75 * lag);
            let r = u * radius * (0.72 + 0.34 * lag);
            let swirl = (a * 2.0 - time * 0.7).sin() * 0.05;
            let colour = rainbow(hue + swirl + time * 0.01);
            let colour = mix(colour, WHITE, 0.12);
            halo(canvas, cx + a.cos() * far, cy + a.sin() * far, r, colour, 0.11, 0.38);
        }
    }
    halo(canvas, cx, cy, u * (0.035 + 0.045 * breath), [1.0, 0.75, 0.45], 0.45, 0.6);
    canvas.glow(cx, cy, u * (0.07 + 0.07 * breath), [1.0, 0.9, 0.7], 0.65);
    for i in 0..36 {
        let a = i as f32 / 36.0 * TAU - time * 0.09;
        let far = u * (0.455 + 0.012 * (time * 1.2 + i as f32 * PI / 3.0).sin()) * (0.9 + 0.1 * breath);
        let shine = 0.55 + 0.45 * (time * 2.0 - i as f32 * PI / 6.0).sin();
        let (x, y) = (cx + a.cos() * far, cy + a.sin() * far);
        canvas.glow(x, y, u * 0.018, rainbow(0.55 + i as f32 / 72.0), shine * 0.8);
        canvas.dot(x, y, u * 0.003, WHITE, 0.25 + 0.7 * shine);
    }
}

// ---------------------------------------------------------------- Nature

/// One tail feather from the bird out to its eye.
#[allow(clippy::too_many_arguments)]
fn plume(canvas: &mut Canvas, root: Point, angle: f32, long: f32, u: f32, time: f32, phase: f32, tone: f32) {
    let sway = (time * 1.3 + phase).sin() * 0.012;
    let (s, c) = (angle + sway).sin_cos();
    let tip = (root.0 + c * long, root.1 + s * long);
    let bend = (root.0 + c * long * 0.5, root.1 + s * long * 0.5 - c.abs() * long * 0.04);
    let shaft: [Point; 15] = curve(root, bend, tip);
    let green = mix([0.02, 0.2, 0.19], [0.1, 0.55, 0.32], tone);
    for i in 3..14 {
        let p = shaft[i];
        let (dx, dy) = (shaft[i + 1].0 - shaft[i - 1].0, shaft[i + 1].1 - shaft[i - 1].1);
        let heading = dy.atan2(dx);
        for side in [-1.0f32, 1.0] {
            let a = heading + side * (0.62 + 0.06 * (time * 2.0 + phase + i as f32).sin());
            let reach = u * 0.052 * (0.5 + i as f32 / 20.0);
            let shimmer = 0.5 + 0.5 * (time * 1.6 - i as f32 * 0.5 + phase).sin();
            let colour = mix(green, [0.32, 0.62, 0.3], shimmer * 0.45);
            canvas.line(p, (p.0 + a.cos() * reach, p.1 + a.sin() * reach), 0.55, colour, 0.75);
        }
    }
    stroke(canvas, &shaft, |t| u * (0.0032 - 0.0018 * t), [0.55, 0.62, 0.3], 0.9);
    // The eye.
    let a = angle + sway;
    let e = |along: f32| (tip.0 + c * along * u, tip.1 + s * along * u);
    let shift = 0.5 + 0.5 * (time * 1.1 + phase * 1.7).sin();
    for (along, wide, tall, colour) in [
        (0.0, 0.052, 0.038, mix([0.12, 0.45, 0.26], [0.2, 0.58, 0.3], shift)),
        (0.002, 0.041, 0.031, mix([0.72, 0.55, 0.16], [0.95, 0.76, 0.24], shift)),
        (-0.001, 0.03, 0.024, [0.45, 0.24, 0.1]),
        (-0.003, 0.023, 0.019, mix([0.0, 0.62, 0.7], [0.1, 0.8, 0.75], shift)),
        (-0.008, 0.013, 0.012, [0.07, 0.06, 0.3]),
    ] {
        let p = e(along);
        oval(canvas, p.0, p.1, u * wide, u * tall, a, colour, 1.0);
    }
}

pub(crate) fn peacock(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let time = safe(time);
    let (w, h) = size(canvas);
    let u = h.min(w * 0.78);
    let ground = h * 0.87;
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|x, y| {
            let sky = mix([0.05, 0.08, 0.17], [0.55, 0.36, 0.34], (y / 0.87).powf(1.8));
            let leaves = cloud(x * w / h * 6.0, y * 6.0);
            mix(sky, [0.05, 0.13, 0.13], smooth((leaves - 0.48) * 5.0) * 0.55)
        });
        canvas.glow(w * 0.5, h * 0.5, u * 0.7, [0.95, 0.6, 0.42], 0.25);
        canvas.paint_below(ground, |t| mix([0.14, 0.2, 0.12], [0.03, 0.07, 0.05], t));
        for i in 0..900 {
            let x = hash(i, 81) * w;
            let y = ground + hash(i, 82).powf(1.4) * (h - ground);
            let long = h * (0.008 + 0.022 * hash(i, 83));
            canvas.line((x, y), (x + (hash(i, 84) - 0.5) * long, y - long), 0.5, mix([0.12, 0.24, 0.12], [0.34, 0.4, 0.18], hash(i, 85)), 0.7);
        }
        canvas.vignette(0.4);
    });
    let root = (w * 0.5, ground - u * 0.2);
    let spread = 0.93 + 0.07 * (time * 0.45).sin();
    for (layer, &(many, long, tone)) in [(23, 0.6, 0.15), (19, 0.47, 0.55), (15, 0.34, 0.35), (11, 0.22, 0.75)].iter().enumerate() {
        for i in 0..many {
            let t = i as f32 / (many - 1) as f32 - 0.5;
            let angle = -PI / 2.0 + t * PI * 1.22 * spread;
            let reach = u * long * (1.0 - t * t * 0.28);
            plume(canvas, root, angle, reach, u, time, i as f32 * 0.7 + layer as f32 * 2.0, tone);
        }
    }
    // Legs, body, neck and head.
    let breathe = (time * 1.5).sin() * u * 0.003;
    canvas.shadow(w * 0.5, ground + u * 0.045, u * 0.17, u * 0.028, 0.6);
    for side in [-1.0f32, 1.0] {
        let knee = (w * 0.5 + side * u * 0.032, ground - u * 0.035);
        let foot = (w * 0.5 + side * u * 0.045, ground + u * 0.04);
        stroke(canvas, &[(w * 0.5 + side * u * 0.025, ground - u * 0.09), knee, foot], |_| u * 0.006, [0.55, 0.47, 0.38], 1.0);
        for toe in [-1.0, 0.0, 1.0] {
            canvas.line(foot, (foot.0 + toe * u * 0.026, foot.1 + u * 0.012), u * 0.0035, [0.55, 0.47, 0.38], 1.0);
        }
    }
    let body = (w * 0.5, ground - u * 0.135 + breathe);
    oval(canvas, body.0, body.1, u * 0.082, u * 0.105, 0.0, [0.03, 0.14, 0.45], 1.0);
    oval(canvas, body.0, body.1 - u * 0.012, u * 0.063, u * 0.082, 0.0, [0.05, 0.25, 0.68], 1.0);
    let look = (time * 0.6).sin();
    let head = (w * 0.5 + look * u * 0.022, ground - u * 0.37 + breathe + (time * 1.2).sin() * u * 0.004);
    let neck: [Point; 14] = curve((body.0, body.1 - u * 0.03), (w * 0.5 - look * u * 0.03, ground - u * 0.27), head);
    stroke(canvas, &neck, |t| u * (0.05 - 0.031 * t.powf(0.6)), [0.04, 0.22, 0.66], 1.0);
    stroke(canvas, &neck, |t| u * (0.022 - 0.014 * t), [0.08, 0.45, 0.82], 0.8);
    for k in 0..4 {
        for j in 0..=k + 1 {
            let x = body.0 + (j as f32 - (k + 1) as f32 / 2.0) * u * 0.027;
            let y = body.1 - u * 0.045 + k as f32 * u * 0.028;
            canvas.dot(x, y, u * 0.0075, [0.1, 0.55, 0.62], 0.6);
        }
    }
    for k in 0..5 {
        let a = -PI / 2.0 + (k as f32 - 2.0) * 0.34 + (time * 2.0 + k as f32).sin() * 0.04;
        let end = (head.0 + a.cos() * u * 0.075, head.1 + a.sin() * u * 0.075);
        canvas.line((head.0, head.1 - u * 0.015), end, 0.6, [0.35, 0.65, 0.6], 1.0);
        canvas.dot(end.0, end.1, u * 0.0085, [0.05, 0.6, 0.72], 1.0);
        canvas.dot(end.0, end.1, u * 0.004, [0.08, 0.12, 0.45], 1.0);
    }
    oval(canvas, head.0, head.1, u * 0.031, u * 0.036, 0.0, [0.05, 0.27, 0.7], 1.0);
    let blink = if (time + 1.3).rem_euclid(4.6) < 0.14 { 0.15 } else { 1.0 };
    for side in [-1.0f32, 1.0] {
        let eye = (head.0 + side * u * 0.017, head.1 - u * 0.005);
        oval(canvas, eye.0, eye.1, u * 0.012, u * 0.009, side * 0.25, [0.95, 0.96, 0.92], 1.0);
        oval(canvas, eye.0, eye.1, u * 0.0058, u * 0.0062 * blink, 0.0, [0.02, 0.02, 0.05], 1.0);
    }
    fill(canvas, &[(head.0 - u * 0.012, head.1 + u * 0.008), (head.0 + u * 0.012, head.1 + u * 0.008), (head.0, head.1 + u * 0.04)], [0.86, 0.72, 0.46], 1.0);
    // Petals of light drifting past.
    for i in 0..26 {
        let x = (hash(i, 91) * w + (time * 0.5 + i as f32).sin() * h * 0.04).rem_euclid(w);
        let y = (hash(i, 92) * h - time * h * (0.008 + 0.012 * hash(i, 93))).rem_euclid(h);
        let shine = 0.5 + 0.5 * (time * 1.3 + i as f32 * 2.0).sin();
        canvas.glow(x, y, h * 0.012, [1.0, 0.85, 0.5], shine * 0.8);
    }
}

impl Canvas {
    /// Fills from the row `top` downwards, shaded by how far down each row is.
    fn paint_below(&mut self, top: f32, colour: impl Fn(f32) -> Rgb) {
        let (w, h) = size(self);
        for row in top.max(0.0) as i32..h as i32 {
            let t = (row as f32 - top) / (h - top).max(1.0);
            self.rect(0.0, row as f32, w, 1.0, colour(t), 1.0);
        }
    }
}

/// A trumpet flower facing the given way.
fn trumpet(canvas: &mut Canvas, at: Point, angle: f32, u: f32, colour: Rgb) {
    let (s, c) = angle.sin_cos();
    let p = |along: f32, across: f32| (at.0 + (c * along - s * across) * u, at.1 + (s * along + c * across) * u);
    let dark = colour.map(|v| v * 0.6);
    // The far petals, the tube, then the near petals.
    for k in [-2.0f32, -1.0, 0.0, 1.0, 2.0] {
        let q = p(0.0 - 0.004 * k.abs(), k * 0.028);
        oval(canvas, q.0, q.1, u * 0.038, u * 0.021, angle + k * 0.42, mix(colour, WHITE, 0.2), 1.0);
    }
    fill(canvas, &[p(-0.14, -0.009), p(-0.07, -0.017), p(0.0, -0.052), p(0.012, 0.0), p(0.0, 0.052), p(-0.07, 0.017), p(-0.14, 0.009)], colour, 1.0);
    let mouth = p(0.004, 0.0);
    oval(canvas, mouth.0, mouth.1, u * 0.017, u * 0.044, angle, dark, 1.0);
    for k in [-1.0f32, 0.0, 1.0] {
        let end = p(0.062, k * 0.022 + 0.008);
        canvas.line(mouth, end, 0.7, [1.0, 0.86, 0.5], 1.0);
        canvas.dot(end.0, end.1, u * 0.0058, [1.0, 0.8, 0.2], 1.0);
    }
    stroke(canvas, &[p(-0.125, 0.0), p(-0.165, 0.0)], |_| u * 0.014, [0.2, 0.42, 0.18], 1.0);
}

pub(crate) fn hummingbird(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let time = safe(time);
    let (w, h) = size(canvas);
    let u = h.min(w * 0.85);
    let flowers: [(Point, f32, Rgb); 3] = [
        ((w * 0.5 + u * 0.3, h * 0.4), PI + 0.28, [0.92, 0.18, 0.36]),
        ((w * 0.5 + u * 0.37, h * 0.68), PI - 0.12, [0.98, 0.42, 0.18]),
        ((w * 0.5 + u * 0.42, h * 0.19), PI + 0.55, [0.85, 0.22, 0.62]),
    ];
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|x, y| {
            let n = cloud(x * w / h * 3.0, y * 3.0);
            mix(mix([0.04, 0.15, 0.15], [0.33, 0.52, 0.28], smooth((n - 0.3) * 2.0)), [0.02, 0.07, 0.09], y * y)
        });
        // Out-of-focus spots of light.
        for i in 0..55 {
            let (x, y) = (hash(i, 101) * w, hash(i, 102) * h);
            let r = h * (0.015 + 0.06 * hash(i, 103).powi(2));
            let colour = mix([0.55, 0.78, 0.38], [0.98, 0.85, 0.55], hash(i, 104));
            canvas.dot(x, y, r, colour, 0.05 + 0.09 * hash(i, 105));
        }
        // The vine the flowers grow from.
        let base = (w * 0.5 + u * 0.6, h * 1.05);
        let top = (w * 0.5 + u * 0.47, -h * 0.05);
        let vine: [Point; 30] = curve(base, (w * 0.5 + u * 0.68, h * 0.4), top);
        stroke(canvas, &vine, |t| u * (0.018 - 0.01 * t), [0.1, 0.26, 0.11], 1.0);
        for &(at, angle, _) in &flowers {
            let (s, c) = angle.sin_cos();
            let neck = (at.0 - c * u * 0.16, at.1 - s * u * 0.16);
            let join = vine.iter().copied().min_by(|a, b| (a.1 - neck.1 - u * 0.05).abs().total_cmp(&(b.1 - neck.1 - u * 0.05).abs())).unwrap_or(base);
            let stem: [Point; 12] = curve(join, ((join.0 + neck.0) / 2.0, neck.1 - u * 0.03), neck);
            stroke(canvas, &stem, |_| u * 0.006, [0.14, 0.32, 0.13], 1.0);
        }
        for i in 0..22 {
            let p = vine[(i * 29 / 22).min(29)];
            let side = if i % 2 == 0 { -1.0 } else { 1.0 };
            let a = side * (0.5 + hash(i as i32, 107)) + if side < 0.0 { PI } else { 0.0 };
            let long = u * (0.05 + 0.04 * hash(i as i32, 108));
            let mid = (p.0 + a.cos() * long, p.1 + a.sin() * long);
            let green = mix([0.08, 0.27, 0.13], [0.28, 0.5, 0.2], hash(i as i32, 109));
            oval(canvas, mid.0, mid.1, long, long * 0.45, a, green, 1.0);
            canvas.line(p, (mid.0 + a.cos() * long * 0.8, mid.1 + a.sin() * long * 0.8), 0.6, [0.45, 0.66, 0.3], 0.7);
        }
    });
    for &(at, angle, colour) in &flowers {
        trumpet(canvas, at, angle + (time * 0.9 + at.1).sin() * 0.035, u, colour);
    }
    // Feeds at one flower, backs off, and darts to the next.
    let turn = time / 5.0;
    let (visit, part) = (turn.floor() as i32, turn.fract());
    let beak = 0.2;
    let big = u * 1.28;
    let feeding = |n: i32| {
        let (at, angle, _) = flowers[[0, 1, 0, 2][n.rem_euclid(4) as usize]];
        let (s, c) = angle.sin_cos();
        // The bill meets the flower's mouth.
        (at.0 + c * big * beak, at.1 + s * big * beak)
    };
    let (from, to) = (feeding(visit), feeding(visit + 1));
    let go = smooth((part - 0.68) / 0.32);
    let back_off = (PI * go).sin() * u * 0.13;
    let hover = ((time * 2.3).sin() * u * 0.008, (time * 3.1).cos() * u * 0.009);
    let pos = (
        from.0 + (to.0 - from.0) * go - back_off + hover.0,
        from.1 + (to.1 - from.1) * go + hover.1,
    );
    let aim = {
        let angle = |n: i32| flowers[[0, 1, 0, 2][n.rem_euclid(4) as usize]].1 - PI;
        angle(visit) + (angle(visit + 1) - angle(visit)) * go
    };
    let (s, c) = aim.sin_cos();
    // The bird's own frame: x towards the bill, y downwards.
    let p = |x: f32, y: f32| (pos.0 + (c * x - s * y) * big, pos.1 + (s * x + c * y) * big);
    let flap = time * 38.0;
    let wing = |canvas: &mut Canvas, far: bool| {
        let shoulder = p(0.0, -0.025);
        for ghost in 0..7 {
            let beat = (flap - ghost as f32 * 0.5).sin();
            let a = aim - PI / 2.0 - 0.55 + beat * 1.05 - if far { -0.35 } else { 0.25 };
            let long = big * if far { 0.17 } else { 0.2 };
            let (ws, wc) = a.sin_cos();
            let q = |along: f32, across: f32| (shoulder.0 + wc * along * long - ws * across * long, shoulder.1 + ws * along * long + wc * across * long);
            let colour = if far { [0.34, 0.5, 0.52] } else { [0.72, 0.86, 0.84] };
            let alpha = if ghost == 0 { 0.62 } else { 0.22 - ghost as f32 * 0.025 };
            fill(canvas, &[q(0.0, 0.05), q(0.3, 0.13), q(0.62, 0.11), q(1.0, 0.0), q(0.68, -0.08), q(0.35, -0.2), q(0.08, -0.16)], colour, alpha);
        }
    };
    wing(canvas, true);
    // Tail.
    for k in [-2.0f32, -1.0, 0.0, 1.0, 2.0] {
        let spread = k * (0.016 + 0.005 * (time * 3.0).sin());
        let colour = if k == 0.0 { [0.05, 0.34, 0.3] } else { [0.05, 0.16, 0.22] };
        fill(canvas, &[p(-0.075, 0.018), p(-0.2, 0.06 + spread), p(-0.19, 0.078 + spread), p(-0.065, 0.045)], colour, 1.0);
    }
    fill(canvas, &[p(0.062, -0.048), p(0.04, -0.064), p(0.01, -0.052), p(-0.045, -0.025), p(-0.11, 0.03), p(-0.075, 0.052), p(-0.015, 0.058), p(0.04, 0.032), p(0.075, -0.012)], [0.04, 0.55, 0.38], 1.0);
    let belly = p(-0.008, 0.028);
    oval(canvas, belly.0, belly.1, big * 0.062, big * 0.026, aim - 0.25, [0.86, 0.9, 0.82], 1.0);
    let throat = p(0.048, 0.001);
    oval(canvas, throat.0, throat.1, big * 0.03, big * 0.022, aim - 0.6, [0.9, 0.08, 0.24], 1.0);
    for i in 0..40 {
        let (x, y) = (-0.055 + hash(i, 111) * 0.11, -0.04 + hash(i, 112) * 0.045 - (hash(i, 111) - 0.5) * 0.025);
        let q = p(x, y);
        let shine = (time * 2.4 + i as f32).sin() * 0.5 + 0.5;
        canvas.dot(q.0, q.1, big * 0.0045, mix([0.0, 0.42, 0.45], [0.5, 0.95, 0.55], shine), 0.65);
    }
    // Bill and eye.
    fill(canvas, &[p(0.07, -0.034), p(beak - 0.005, 0.0), p(0.07, -0.018)], [0.1, 0.08, 0.08], 1.0);
    let eye = p(0.048, -0.032);
    canvas.dot(eye.0, eye.1, big * 0.0095, [0.02, 0.02, 0.03], 1.0);
    canvas.dot(eye.0 + big * 0.003, eye.1 - big * 0.003, big * 0.003, WHITE, 1.0);
    wing(canvas, false);
    // Pollen in the air.
    for i in 0..45 {
        let x = (hash(i, 121) * w + time * h * 0.012 + (time * 0.7 + i as f32).sin() * h * 0.02).rem_euclid(w);
        let y = (hash(i, 122) * h + (time * 0.5 + i as f32 * 2.0).sin() * h * 0.03).rem_euclid(h);
        let shine = 0.5 + 0.5 * (time * 1.5 + i as f32).sin();
        canvas.dot(x, y, 0.5 + hash(i, 123) * 1.2, [1.0, 0.92, 0.6], shine * 0.7);
    }
}

pub(crate) fn solar_eclipse(time: f32, canvas: &mut Canvas, _back: &mut Backdrop) {
    let time = safe(time);
    let (w, h) = size(canvas);
    let u = h.min(w);
    let (sx, sy) = (w * 0.5, h * 0.4);
    let r = u * 0.13;
    // Totality falls eight seconds into each half minute, and lingers.
    let t = (time - 8.0 + 15.0).rem_euclid(30.0) / 15.0 - 1.0;
    let offset = t.signum() * (t.abs() * 0.1 + t.abs().powi(3) * 0.9) * r * 6.0;
    let (mx, my) = (sx + offset, sy - offset * 0.28);
    let gap = (mx - sx).hypot(my - sy) / r;
    let dark = smooth(1.0 - gap / 1.5);
    let total = smooth(1.0 - gap / 0.3);
    canvas.paint(|_, y| {
        let day = mix([0.16, 0.36, 0.68], [0.82, 0.72, 0.6], y.powf(1.5));
        let night = mix([0.008, 0.012, 0.045], [0.5, 0.2, 0.16], y.powf(3.4));
        mix(day, night, dark)
    });
    for i in 0..150 {
        let twinkle = 0.6 + 0.4 * (time * (0.8 + hash(i, 133)) + i as f32).sin();
        canvas.dot(hash(i, 131) * w, hash(i, 132) * h * 0.75, 0.3 + hash(i, 134).powi(3), [0.9, 0.93, 1.0], twinkle * total);
    }
    // The corona: streamers of pale light about the hidden sun.
    let reach = r * 3.4;
    let strength = smooth(1.0 - gap / 0.9);
    canvas.glow(sx, sy, r * 3.0, [1.0, 0.86, 0.66], 0.55 * (1.0 - total * 0.75));
    if strength > 0.01 {
        for py in (sy - reach).max(0.0) as i32..(sy + reach).min(h) as i32 {
            let dy = py as f32 - sy;
            for px in (sx - reach).max(0.0) as i32..(sx + reach).min(w) as i32 {
                let dx = px as f32 - sx;
                let far = dx.hypot(dy) / r;
                if !(0.9..3.4).contains(&far) {
                    continue;
                }
                let (cs, sn) = (dx / (far * r), dy / (far * r));
                let flow = far * 0.7 - time * 0.16;
                let ray = noise(cs * 5.0 + 9.0, sn * 5.0 + flow * 0.35) * 0.65 + noise(cs * 14.0 + 3.0, sn * 14.0 - flow) * 0.35;
                // Longer along the equator than at the poles.
                let spread = 1.0 + cs * cs * 0.9;
                let near = (1.0 - (far - 0.9) / (1.0 + spread * 0.75)).max(0.0);
                let amount = near.powi(2) * (0.25 + ray * ray * 2.2);
                canvas.blend(px, py, mix([1.0, 0.97, 0.93], [0.6, 0.7, 0.95], (far - 1.0) * 0.6), amount * strength);
            }
        }
    }
    canvas.glow(sx, sy, r * 1.35, [1.0, 0.95, 0.8], 0.8 * (1.0 - total * 0.6));
    canvas.dot(sx, sy, r, [1.0, 0.96, 0.82], 1.0);
    // Flames at the rim, and the moon over everything.
    for i in 0..5 {
        let a = hash(i, 135) * TAU;
        let big = r * (0.035 + 0.035 * hash(i, 136)) * (1.0 + 0.25 * (time * 1.7 + i as f32).sin());
        let (x, y) = (sx + a.cos() * r * 1.02, sy + a.sin() * r * 1.02);
        canvas.glow(x, y, big * 2.6, [1.0, 0.25, 0.3], total * 0.9);
        canvas.dot(x, y, big, [1.0, 0.4, 0.38], total);
    }
    let shade = mix(mix([0.16, 0.36, 0.68], [0.42, 0.52, 0.66], 0.4), [0.008, 0.01, 0.022], smooth(dark * 1.3));
    // Far from the sun the moon cannot be seen against the daylight.
    let seen = smooth((2.3 - gap) / 0.8);
    canvas.dot(mx, my, r * 1.015, shade, seen);
    for (dx, dy, big) in [(-0.3, -0.25, 0.28), (0.35, 0.15, 0.22), (-0.05, 0.45, 0.17)] {
        canvas.dot(mx + dx * r, my + dy * r, big * r, [0.2, 0.24, 0.34], 0.07 * total);
    }
    // The last bead of light: a diamond ring.
    let ring = (1.0 - (gap - 0.14).abs() / 0.11).max(0.0);
    if ring > 0.0 {
        let long = (sx - mx).hypot(sy - my).max(0.001);
        let (x, y) = (sx + (sx - mx) / long * r, sy + (sy - my) / long * r);
        canvas.glow(x, y, r * 0.9, WHITE, ring);
        glint(canvas, x, y, r * 1.1 * ring, WHITE, ring);
    }
    // Hills, pines and people watching.
    let ground = |x: f32| h * 0.86 + (noise(x / h * 2.2, 3.0) - 0.5) * h * 0.12;
    let far = |x: f32| h * 0.79 + (noise(x / h * 3.4, 8.0) - 0.5) * h * 0.14;
    let black = mix([0.07, 0.11, 0.17], [0.006, 0.008, 0.016], dark);
    for px in 0..w as i32 {
        let x = px as f32;
        canvas.rect(x, far(x), 1.0, h, mix([0.2, 0.26, 0.36], [0.07, 0.04, 0.09], dark), 1.0);
        canvas.rect(x, ground(x), 1.0, h, black, 1.0);
    }
    let many = (w / h * 24.0) as i32;
    for i in 0..many {
        let x = hash(i, 141) * w;
        if (x - w * 0.5).abs() < u * 0.22 {
            continue;
        }
        let tall = h * (0.05 + 0.11 * hash(i, 142));
        let foot = ground(x) + h * 0.015;
        for tier in 0..4 {
            let k = tier as f32 / 4.0;
            let half = tall * 0.25 * (1.0 - k * 0.65);
            let y = foot - tall * k;
            fill(canvas, &[(x - half, y), (x, y - tall * 0.42), (x + half, y)], black, 1.0);
        }
    }
    for (dx, tall) in [(-0.08, 0.085), (-0.035, 0.06), (0.09, 0.08)] {
        let x = w * 0.5 + dx * u;
        let foot = ground(x) + h * 0.008;
        let tall = tall * h;
        stroke(canvas, &[(x, foot - tall * 0.3), (x, foot - tall * 0.75)], |_| tall * 0.13, black, 1.0);
        for side in [-1.0, 1.0] {
            canvas.line((x, foot - tall * 0.35), (x + side * tall * 0.11, foot), tall * 0.055, black, 1.0);
        }
        canvas.dot(x, foot - tall * 0.92, tall * 0.12, black, 1.0);
        canvas.line((x, foot - tall * 0.66), (x + (sx - x).signum() * tall * 0.22, foot - tall * 0.9), tall * 0.045, black, 1.0);
    }
}

pub(crate) fn octopus(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let time = safe(time);
    let (w, h) = size(canvas);
    let u = h.min(w * 0.85);
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|x, y| {
            let water = mix([0.06, 0.36, 0.48], [0.008, 0.04, 0.12], y.powf(0.75));
            mix(water, [0.02, 0.18, 0.26], (cloud(x * w / h * 2.0, y * 2.0) - 0.5) * 0.8)
        });
        // Sand and rocks.
        for i in 0..24 {
            let x = hash(i, 151) * w;
            let y = h * (0.94 + 0.08 * hash(i, 152));
            let big = h * (0.04 + 0.07 * hash(i, 153));
            oval(canvas, x, y, big * 1.5, big, 0.0, mix([0.02, 0.09, 0.13], [0.07, 0.16, 0.2], hash(i, 154)), 1.0);
        }
    });
    // Shafts of light from the surface.
    for i in 0..7 {
        let k = i as f32;
        let x = w * (k + 0.5) / 7.0 + (time * 0.21 + k * 2.0).sin() * h * 0.08;
        let wide = h * (0.03 + 0.04 * hash(i, 155));
        let strength = 0.04 + 0.025 * (time * 0.5 + k * 1.7).sin();
        for layer in [1.0, 0.55] {
            fill(canvas, &[(x - wide * layer * 0.4, 0.0), (x + wide * layer * 0.4, 0.0), (x + h * 0.22 + wide * layer * 1.6, h * 0.92), (x + h * 0.22 - wide * layer * 1.6, h * 0.92)], [0.5, 0.9, 0.95], strength);
        }
    }
    // Weed swaying.
    for i in 0..26 {
        let side = hash(i, 156).powi(2) * 0.27;
        let x = if i % 2 == 0 { side * w } else { (1.0 - side) * w };
        let tall = h * (0.13 + 0.3 * hash(i, 157));
        let blade: [Point; 14] = std::array::from_fn(|k| {
            let t = k as f32 / 13.0;
            (x + (time * 0.9 + t * 3.0 + i as f32).sin() * h * 0.035 * t, h - t * tall)
        });
        stroke(canvas, &blade, |t| h * 0.009 * (1.0 - t), mix([0.03, 0.2, 0.17], [0.08, 0.34, 0.22], hash(i, 158)), 0.95);
    }
    // A school of small fish passing behind.
    for i in 0..22 {
        let x = (time * h * 0.05 + hash(i, 159) * h * 0.45).rem_euclid(w + h * 0.8) - h * 0.6;
        let y = h * (0.16 + 0.12 * hash(i, 160)) + (time * 1.3 + i as f32).sin() * h * 0.012;
        let long = h * 0.014;
        oval(canvas, x, y, long, long * 0.38, 0.0, [0.5, 0.78, 0.82], 0.7);
        let wag = (time * 9.0 + i as f32).sin() * long * 0.3;
        fill(canvas, &[(x - long * 0.8, y), (x - long * 1.7, y - long * 0.45 + wag), (x - long * 1.7, y + long * 0.45 + wag)], [0.5, 0.78, 0.82], 0.7);
    }
    // It pulses as it swims, rising and sinking.
    let beat = time * 1.6;
    let pulse = beat.sin();
    let drift = (w * 0.5 + (time * 0.19).sin() * u * 0.16, h * 0.4 + (time * 0.31).sin() * u * 0.035 - (beat - 0.9).sin() * u * 0.022);
    let lean = (time * 0.19).cos() * 0.13;
    let skin = [0.93, 0.36, 0.3];
    let arm = |canvas: &mut Canvas, i: i32, far: bool| {
        let side = (i as f32 - 1.5) / 1.5;
        let root = (drift.0 + side * u * if far { 0.085 } else { 0.11 }, drift.1 + u * if far { 0.04 } else { 0.07 });
        let long = u * (if far { 0.36 } else { 0.42 } + 0.04 * hash(i, 161 + far as i32));
        let mut at = root;
        let mut heading = PI / 2.0 - side * if far { 0.5 } else { 1.05 } + lean;
        let step = long / 29.0;
        let spine: [Point; 30] = std::array::from_fn(|k| {
            let t = k as f32 / 29.0;
            let here = at;
            let wave = (time * 1.9 - t * 5.2 + i as f32 * 1.3 + if far { 2.0 } else { 0.0 }).sin();
            // The tips curl outwards and uncurl.
            let curl = -side.signum() * t.powi(3) * (0.24 + 0.1 * (time * 0.8 + i as f32 * 2.0).sin());
            heading += wave * 0.09 * (0.4 + t) + curl + side * 0.012 * (1.0 + pulse);
            at = (at.0 + heading.cos() * step, at.1 + heading.sin() * step);
            here
        });
        let tone = if far { skin.map(|v| v * 0.55) } else { skin };
        let base = u * if far { 0.027 } else { 0.036 };
        stroke(canvas, &spine, |t| base * (1.0 - t).powf(1.1) + u * 0.0035, tone, 1.0);
        canvas.dot(spine[29].0, spine[29].1, u * 0.0035, tone, 1.0);
        if far {
            return;
        }
        stroke(canvas, &spine, |t| base * 0.35 * (1.0 - t), mix(skin, [1.0, 0.72, 0.55], 0.5), 0.7);
        for k in (3..28).step_by(2) {
            let (a, b) = (spine[k - 1], spine[k + 1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let d = dx.hypot(dy).max(0.001);
            let t = k as f32 / 29.0;
            let off = (base * (1.0 - t) + u * 0.0035) * 0.6 * side.signum();
            let p = (spine[k].0 - dy / d * off, spine[k].1 + dx / d * off);
            let big = u * 0.0085 * (1.0 - t * 0.75);
            canvas.dot(p.0, p.1, big, [1.0, 0.82, 0.72], 0.95);
            canvas.dot(p.0, p.1, big * 0.4, [0.75, 0.34, 0.34], 0.95);
        }
    };
    for i in 0..4 {
        arm(canvas, i, true);
    }
    for i in 0..4 {
        arm(canvas, i, false);
    }
    // The head, a dome that swells and narrows.
    let (rx, ry) = (u * (0.142 + 0.008 * pulse), u * (0.175 - 0.009 * pulse));
    let (ls, lc) = lean.sin_cos();
    let spot = |x: f32, y: f32| (drift.0 + x * lc - y * ls, drift.1 + x * ls + y * lc);
    let dome = |scale: f32, dx: f32, dy: f32| -> Vec<Point> {
        (0..48)
            .map(|k| {
                let (s, c) = (k as f32 / 48.0 * TAU).sin_cos();
                // Wide at the crown, drawn in towards the arms.
                let narrow = 1.0 - s.max(0.0) * 0.18;
                spot(dx + c * rx * narrow * scale, dy - u * 0.06 + s * ry * scale * if s > 0.0 { 0.82 } else { 1.0 })
            })
            .collect()
    };
    fill(canvas, &dome(1.0, 0.0, 0.0), skin, 1.0);
    for k in 1..7 {
        let t = k as f32 / 7.0;
        fill(canvas, &dome(1.0 - t * 0.8, -rx * 0.28 * t, -ry * 0.34 * t), [1.0, 0.62, 0.45], 0.14);
    }
    for i in 0..26 {
        let a = hash(i, 162) * TAU;
        let d = hash(i, 163).sqrt() * 0.85;
        let p = spot(a.cos() * rx * d, -u * 0.09 + a.sin() * ry * d * 0.75);
        canvas.dot(p.0, p.1, u * (0.004 + 0.008 * hash(i, 164)), [0.78, 0.2, 0.24], 0.5);
    }
    let shine = spot(-rx * 0.42, -u * 0.06 - ry * 0.62);
    oval(canvas, shine.0, shine.1, rx * 0.22, ry * 0.09, lean - 0.6, [1.0, 0.9, 0.85], 0.6);
    let blink = if (time + 2.0).rem_euclid(5.3) < 0.16 { 0.12 } else { 1.0 };
    let glance = (time * 0.53).sin() * u * 0.008;
    for side in [-1.0, 1.0] {
        let eye = spot(side * u * 0.062, u * 0.01);
        oval(canvas, eye.0, eye.1, u * 0.042, u * 0.046, lean, skin.map(|v| v * 0.85), 1.0);
        oval(canvas, eye.0, eye.1, u * 0.033, u * 0.037 * blink, lean, [0.98, 0.97, 0.92], 1.0);
        oval(canvas, eye.0 + glance, eye.1 + u * 0.004, u * 0.019, u * 0.024 * blink, lean, [0.04, 0.05, 0.12], 1.0);
        if blink >= 1.0 {
            canvas.dot(eye.0 + glance - u * 0.007, eye.1 - u * 0.007, u * 0.007, WHITE, 1.0);
        }
        let cheek = spot(side * u * 0.098, u * 0.052);
        oval(canvas, cheek.0, cheek.1, u * 0.022, u * 0.012, lean, [1.0, 0.5, 0.55], 0.55);
    }
    let smile: [Point; 9] = curve(spot(-u * 0.022, u * 0.052), spot(0.0, u * 0.074), spot(u * 0.022, u * 0.052));
    stroke(canvas, &smile, |_| u * 0.0036, [0.42, 0.08, 0.14], 1.0);
    // Bubbles.
    for i in 0..34 {
        let speed = 0.035 + 0.05 * hash(i, 165);
        let y = (hash(i, 166) - time * speed).rem_euclid(1.1) * h;
        let x = hash(i, 167) * w + (time * 1.4 + i as f32).sin() * h * 0.012;
        let r = h * (0.003 + 0.01 * hash(i, 168).powi(2));
        canvas.dot(x, y, r, [0.6, 0.9, 1.0], 0.22);
        canvas.dot(x - r * 0.35, y - r * 0.35, r * 0.32, WHITE, 0.75);
    }
}

pub(crate) fn snow_cabin(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let time = safe(time);
    let (w, h) = size(canvas);
    let u = h.min(w * 0.8);
    let cx = w * 0.5 - u * 0.06;
    let base = h * 0.79;
    // The cabin's own measures, from its middle at ground level.
    let p = |x: f32, y: f32| (cx + x * u, base + y * u);
    let pine = |canvas: &mut Canvas, x: f32, foot: f32, tall: f32, green: Rgb, snow: Rgb| {
        canvas.line((x, foot), (x, foot - tall * 0.2), tall * 0.035, [0.08, 0.06, 0.07], 1.0);
        for tier in 0..5 {
            let k = tier as f32 / 5.0;
            let half = tall * 0.27 * (1.0 - k * 0.72);
            let y = foot - tall * (0.1 + k * 0.72);
            let tip = y - tall * 0.28;
            fill(canvas, &[(x - half, y), (x, tip), (x + half, y), (x + half * 0.4, y - tall * 0.03), (x, y + tall * 0.01), (x - half * 0.4, y - tall * 0.03)], green, 1.0);
            fill(canvas, &[(x - half * 0.72, y - tall * 0.075), (x, tip), (x + half * 0.72, y - tall * 0.075), (x + half * 0.2, y - tall * 0.11), (x - half * 0.15, y - tall * 0.075)], snow, 0.92);
        }
    };
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.02, 0.035, 0.12], [0.2, 0.28, 0.5], (y / 0.72).powf(1.5)));
        let (mx, my) = (w * 0.5 + u * 0.46, h * 0.16);
        canvas.glow(mx, my, u * 0.3, [0.6, 0.72, 0.95], 0.4);
        canvas.dot(mx, my, u * 0.052, [0.97, 0.96, 0.9], 1.0);
        for (dx, dy, r) in [(-0.3, -0.2, 0.24), (0.28, 0.25, 0.28), (-0.1, 0.45, 0.13)] {
            canvas.dot(mx + dx * u * 0.052, my + dy * u * 0.052, r * u * 0.052, [0.76, 0.78, 0.82], 0.55);
        }
        // Mountains with snow on their heads.
        let many = (w / (h * 0.34)).ceil() as i32 + 1;
        for layer in 0..2 {
            for i in 0..many {
                let seed = i + layer * 40;
                let x = (i as f32 + layer as f32 * 0.5 + (hash(seed, 178) - 0.5) * 0.5) * h * 0.34;
                let top = h * (0.27 + layer as f32 * 0.1 + hash(seed, 179) * 0.12);
                let foot = h * 0.72;
                let half = (foot - top) * (0.75 + 0.3 * hash(seed, 180));
                let far = layer == 0;
                let (rock, dim) = if far { ([0.2, 0.27, 0.46], [0.14, 0.2, 0.37]) } else { ([0.13, 0.19, 0.35], [0.085, 0.13, 0.27]) };
                let (lit, cool) = if far { ([0.62, 0.7, 0.88], [0.4, 0.49, 0.7]) } else { ([0.52, 0.61, 0.82], [0.3, 0.39, 0.62]) };
                fill(canvas, &[(x, top), (x + half, foot), (x - half, foot)], rock, 1.0);
                fill(canvas, &[(x, top), (x + half * 0.16, foot), (x - half, foot)], dim, 1.0);
                // The cap follows both slopes down and ends in a ragged edge.
                let cap = (foot - top) * 0.27;
                let edge = |t: f32| (x + half * cap / (foot - top) * t, top + cap);
                let dip = |t: f32, d: f32| {
                    let p = edge(t);
                    (p.0, top + cap * d)
                };
                fill(canvas, &[(x, top), edge(1.0), dip(0.55, 0.72), dip(0.28, 1.12), dip(0.04, 0.7), (x, top + cap * 0.6)], lit, 1.0);
                fill(canvas, &[(x, top), (x, top + cap * 0.6), dip(0.04, 0.7), dip(-0.3, 1.05), dip(-0.6, 0.74), edge(-1.0)], cool, 1.0);
            }
        }
        // Distant woods, then the snowfield.
        for i in 0..(w / h * 75.0) as i32 {
            let x = hash(i, 171) * w;
            let foot = h * (0.66 + 0.05 * hash(i, 172));
            pine(canvas, x, foot, h * (0.05 + 0.08 * hash(i, 173)), [0.05, 0.11, 0.2], [0.3, 0.4, 0.6]);
        }
        let rise = |x: f32| h * 0.68 + (noise(x / h * 1.6, 9.0) - 0.5) * h * 0.06;
        for px in 0..w as i32 {
            let top = rise(px as f32);
            for py in top as i32..h as i32 {
                let t = (py as f32 - top) / (h - top).max(1.0);
                let drift = (cloud(px as f32 / h * 3.0, py as f32 / h * 11.0) - 0.5) * 0.16;
                let colour = mix([0.56, 0.66, 0.86], [0.2, 0.28, 0.5], t + drift);
                canvas.blend(px, py, colour, (py as f32 + 1.0 - top).clamp(0.0, 1.0));
            }
        }
        // Tall pines either side.
        for (dx, dy, tall) in [(-0.55, 0.0, 0.42), (-0.41, 0.025, 0.27), (-0.7, 0.07, 0.34), (0.45, 0.0, 0.36), (0.6, 0.06, 0.47), (0.76, 0.01, 0.3), (-0.89, 0.03, 0.4), (0.93, 0.08, 0.34)] {
            let (x, y) = p(dx, dy);
            canvas.shadow(x, y, tall * u * 0.3, tall * u * 0.05, 0.3);
            pine(canvas, x, y, tall * u, [0.035, 0.12, 0.16], [0.66, 0.76, 0.93]);
        }
        // The path to the door.
        fill(canvas, &[p(-0.045, 0.0), p(0.035, 0.0), p(0.2, 0.24), p(0.02, 0.24)], [0.42, 0.5, 0.72], 0.7);
        canvas.shadow(cx, base, u * 0.36, u * 0.035, 0.4);
        // Chimney, walls of logs, and the roof under its snow.
        fill(canvas, &[p(0.1, -0.2), p(0.16, -0.2), p(0.16, -0.38), p(0.1, -0.38)], [0.24, 0.18, 0.2], 1.0);
        for row in 0..7 {
            for col in 0..2 {
                let (x, y) = p(0.101 + col as f32 * 0.03 + (row % 2) as f32 * 0.008, -0.368 + row as f32 * 0.022);
                canvas.rect(x, y, u * 0.022, u * 0.016, [0.4, 0.3, 0.3], 0.7);
            }
        }
        fill(canvas, &[p(0.088, -0.375), p(0.095, -0.4), p(0.13, -0.41), p(0.168, -0.398), p(0.172, -0.375)], [0.85, 0.9, 1.0], 1.0);
        fill(canvas, &[p(-0.24, 0.0), p(-0.24, -0.18), p(0.0, -0.32), p(0.24, -0.18), p(0.24, 0.0)], [0.27, 0.14, 0.09], 1.0);
        for row in 0..8 {
            let y = -0.012 - row as f32 * 0.024;
            canvas.line(p(-0.238, y), p(0.238, y), u * 0.0085, [0.4, 0.22, 0.12], 1.0);
            canvas.line(p(-0.238, y - 0.004), p(0.238, y - 0.004), u * 0.0018, [0.58, 0.36, 0.2], 0.8);
            for side in [-0.245, 0.245] {
                let (x, y) = p(side, y);
                canvas.dot(x, y, u * 0.0115, [0.3, 0.17, 0.1], 1.0);
                canvas.dot(x, y, u * 0.0062, [0.58, 0.4, 0.24], 1.0);
            }
        }
        for side in [-1.0f32, 1.0] {
            fill(canvas, &[p(0.0, -0.325), p(side * 0.3, -0.15), p(side * 0.29, -0.125), p(0.0, -0.29)], [0.16, 0.09, 0.09], 1.0);
            let mut snow = vec![p(0.0, -0.375), p(side * 0.308, -0.165), p(side * 0.3, -0.145)];
            // A soft edge, lumpy where the snow hangs over.
            snow.extend((0..=16).rev().map(|k| {
                let t = k as f32 / 16.0;
                p(side * 0.3 * t, -0.32 + 0.174 * t + if k % 2 == 1 { 0.012 } else { -0.004 })
            }));
            fill(canvas, &snow, if side < 0.0 { [0.76, 0.83, 0.97] } else { [0.92, 0.95, 1.0] }, 1.0);
        }
        // Window frames and door.
        for x in [-0.165, 0.105] {
            fill(canvas, &[p(x - 0.008, -0.138), p(x + 0.068, -0.138), p(x + 0.068, -0.052), p(x - 0.008, -0.052)], [0.14, 0.07, 0.05], 1.0);
        }
        fill(canvas, &[p(-0.05, 0.0), p(-0.05, -0.135), p(-0.035, -0.15), p(0.025, -0.15), p(0.04, -0.135), p(0.04, 0.0)], [0.14, 0.07, 0.05], 1.0);
        fill(canvas, &[p(-0.04, 0.0), p(-0.04, -0.13), p(-0.03, -0.14), p(0.02, -0.14), p(0.03, -0.13), p(0.03, 0.0)], [0.46, 0.17, 0.12], 1.0);
        let (kx, ky) = p(0.014, -0.065);
        canvas.dot(kx, ky, u * 0.0055, [0.95, 0.75, 0.35], 1.0);
        let (rx, ry) = p(-0.005, -0.108);
        canvas.dot(rx, ry, u * 0.018, [0.12, 0.36, 0.2], 1.0);
        canvas.dot(rx, ry, u * 0.009, [0.46, 0.17, 0.12], 1.0);
        canvas.dot(rx, ry + u * 0.015, u * 0.0055, [0.9, 0.15, 0.15], 1.0);
        fill(canvas, &[p(-0.06, -0.008), p(0.05, -0.008), p(0.065, 0.014), p(-0.075, 0.014)], [0.85, 0.9, 1.0], 1.0);
        // A snowman by the path.
        let (x, y) = p(0.34, 0.075);
        canvas.shadow(x, y, u * 0.07, u * 0.012, 0.35);
        canvas.sphere(x, y - u * 0.038, u * 0.043, [0.9, 0.94, 1.0], (-1.0, -1.0));
        canvas.sphere(x, y - u * 0.098, u * 0.03, [0.9, 0.94, 1.0], (-1.0, -1.0));
        canvas.sphere(x, y - u * 0.143, u * 0.022, [0.9, 0.94, 1.0], (-1.0, -1.0));
        for side in [-1.0f32, 1.0] {
            canvas.line((x + side * u * 0.024, y - u * 0.105), (x + side * u * 0.065, y - u * 0.135), u * 0.0028, [0.2, 0.12, 0.08], 1.0);
            canvas.dot(x + side * u * 0.007, y - u * 0.149, u * 0.0028, [0.05; 3], 1.0);
        }
        fill(canvas, &[(x, y - u * 0.143), (x - u * 0.032, y - u * 0.136), (x, y - u * 0.135)], [0.95, 0.5, 0.15], 1.0);
        stroke(canvas, &[(x - u * 0.022, y - u * 0.122), (x + u * 0.022, y - u * 0.122)], |_| u * 0.0065, [0.8, 0.15, 0.18], 1.0);
        stroke(canvas, &[(x + u * 0.015, y - u * 0.122), (x + u * 0.026, y - u * 0.085)], |_| u * 0.0065, [0.8, 0.15, 0.18], 1.0);
    });
    for i in 0..110 {
        let twinkle = (time * (0.6 + hash(i, 176)) + i as f32).sin() * 0.35 + 0.55;
        let (x, y) = (hash(i, 174) * w, hash(i, 175) * h * 0.24);
        canvas.dot(x, y, 0.3 + hash(i, 177).powi(4), [0.9, 0.93, 1.0], twinkle);
    }
    // Firelight in the windows, spilling onto the snow.
    let flicker = 0.9 + 0.06 * (time * 7.3).sin() * (time * 2.9).cos() + 0.04 * (time * 13.0).sin();
    for x in [-0.165f32, 0.105] {
        let (ax, ay) = p(x, -0.13);
        canvas.rect(ax, ay, u * 0.06, u * 0.07, [1.0, 0.72, 0.28].map(|v: f32| v * flicker), 1.0);
        canvas.glow(ax + u * 0.03, ay + u * 0.05, u * 0.045, [1.0, 0.93, 0.62], 0.7 * flicker);
        canvas.line((ax + u * 0.03, ay), (ax + u * 0.03, ay + u * 0.07), u * 0.0028, [0.2, 0.1, 0.05], 1.0);
        canvas.line((ax, ay + u * 0.035), (ax + u * 0.06, ay + u * 0.035), u * 0.0028, [0.2, 0.1, 0.05], 1.0);
        canvas.glow(ax + u * 0.03, ay + u * 0.035, u * 0.15, [1.0, 0.6, 0.2], 0.34 * flicker);
        let (sx, sy) = p(x * 1.25 + 0.03, 0.055);
        for k in [1.0, 0.65] {
            oval(canvas, sx, sy, u * 0.085 * k, u * 0.026 * k, 0.0, [1.0, 0.7, 0.32], 0.17 * flicker);
        }
    }
    // Coloured lamps along the eaves.
    for side in [-1.0f32, 1.0] {
        for k in 1..10 {
            let t = k as f32 / 10.0;
            let (x, y) = p(side * 0.29 * t, -0.29 + 0.167 * t);
            let colour = rainbow([0.0, 0.12, 0.34, 0.6][k % 4]);
            let lit = 0.6 + 0.4 * (time * 2.2 + k as f32 * 1.9 + side).sin();
            canvas.glow(x, y, u * 0.022, colour, 0.75 * lit);
            canvas.dot(x, y, u * 0.0048, mix(colour, WHITE, 0.4 * lit), 1.0);
        }
    }
    // Smoke from the chimney.
    for i in 0..16 {
        let age = (time * 0.11 + i as f32 / 16.0).fract();
        let (x, y) = p(0.13, -0.41);
        let x = x + (age * 5.0 - time * 0.5 + i as f32 * 0.3).sin() * u * 0.025 * age + age * age * u * 0.22;
        let y = y - age * u * 0.34;
        let r = u * (0.014 + age * 0.052);
        canvas.glow(x, y, r * 1.7, [0.72, 0.75, 0.88], (1.0 - age).powf(1.4) * 0.6 * (age * 8.0).min(1.0));
    }
    // Snow falling, near flakes larger and faster.
    let many = (w / h * 170.0) as i32;
    for i in 0..many {
        let near = hash(i, 181).powi(2);
        let y = (hash(i, 182) + time * (0.025 + near * 0.07)).rem_euclid(1.0) * h;
        let x = (hash(i, 183) * w + (time * (0.5 + near) + i as f32).sin() * h * 0.018 + time * h * 0.008).rem_euclid(w);
        canvas.dot(x, y, 0.5 + near * 2.6, [0.95, 0.97, 1.0], 0.45 + near * 0.45);
    }
}
