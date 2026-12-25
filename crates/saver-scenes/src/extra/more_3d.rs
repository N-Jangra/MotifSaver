//! Lit scenes in three dimensions: meshes with a depth buffer, smoothed edges
//! and soft shadows, and one black hole traced ray by ray.

use crate::anim::size;
use crate::art::{cloud, mix, noise, Backdrop};
use crate::draw::Rgb;
use crate::{hash, Canvas};
use std::cell::RefCell;
use std::f32::consts::{PI, TAU};

type V = [f32; 3];

fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V, k: f32) -> V {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V) -> V {
    mul(a, 1.0 / dot(a, a).sqrt().max(1e-9))
}
fn lerp(a: V, b: V, t: f32) -> V {
    add(a, mul(sub(b, a), t))
}
/// Turned about the upright axis.
fn yaw(p: V, a: f32) -> V {
    let (s, c) = a.sin_cos();
    [p[0] * c + p[2] * s, p[1], p[2] * c - p[0] * s]
}
/// Turned in the plane of the screen.
fn roll(p: V, a: f32) -> V {
    let (s, c) = a.sin_cos();
    [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]]
}
fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The time folded into one period; exact even for very large times.
fn wrap(time: f32, period: f64) -> f32 {
    if time.is_finite() {
        (f64::from(time).rem_euclid(period)) as f32
    } else {
        0.0
    }
}
/// The angle reached at `speed` radians a second.
fn angle(time: f32, speed: f32) -> f32 {
    if time.is_finite() {
        (f64::from(time) * f64::from(speed)).rem_euclid(std::f64::consts::TAU) as f32
    } else {
        0.0
    }
}

#[derive(Clone, Copy)]
struct Mat {
    colour: Rgb,
    shine: f32,
    /// How much of the colour is its own light.
    own: f32,
}

fn matte(colour: Rgb) -> Mat {
    Mat { colour, shine: 0.12, own: 0.0 }
}
fn gloss(colour: Rgb) -> Mat {
    Mat { colour, shine: 0.75, own: 0.0 }
}
fn lit(colour: Rgb, own: f32) -> Mat {
    Mat { colour, shine: 0.1, own }
}

#[derive(Clone, Copy)]
struct Corner {
    /// Across, up and forward, as the camera has it.
    at: V,
    colour: Rgb,
}

#[derive(Default)]
struct Buffers {
    depth: Vec<f32>,
    colour: Vec<[u8; 3]>,
    floor: Vec<bool>,
    shadow: Vec<u8>,
    blur: Vec<u8>,
}

thread_local! {
    static BUFFERS: RefCell<Buffers> = RefCell::default();
}

/// A triangle already placed on the screen, waiting to be filled in.
struct Placed {
    flat: [(f32, f32); 3],
    /// One over the depth of each corner.
    iz: [f32; 3],
    colour: [V; 3],
    glass: f32,
    on_floor: bool,
}

struct World {
    buf: Buffers,
    waiting: Vec<Placed>,
    wide: usize,
    tall: usize,
    /// Samples to a pixel, each way.
    ss: usize,
    eye: V,
    right: V,
    up: V,
    ahead: V,
    focal: f32,
    light: V,
    fog: Rgb,
    fog_from: f32,
    fog_to: f32,
    /// The height shadows fall on, if they do.
    ground: Option<f32>,
    casting: bool,
    on_floor: bool,
    /// Above 0, faces are see-through and do not hide what follows.
    glass: f32,
}

const NEAR: f32 = 0.15;

impl World {
    fn new(canvas: &Canvas, eye: V, target: V, zoom: f32) -> Self {
        let pixels = (canvas.width * canvas.height) as usize;
        let ss = if pixels <= 700_000 { 2 } else { 1 };
        let (wide, tall) = (canvas.width as usize * ss, canvas.height as usize * ss);
        let mut buf = BUFFERS.take();
        buf.depth.clear();
        buf.depth.resize(wide * tall, 0.0);
        buf.colour.resize(wide * tall, [0; 3]);
        buf.floor.clear();
        buf.floor.resize(wide * tall, false);
        buf.shadow.clear();
        buf.shadow.resize(pixels, 0);
        let ahead = unit(sub(target, eye));
        let right = unit(cross([0.0, 1.0, 0.0], ahead));
        let up = cross(ahead, right);
        World {
            buf,
            waiting: Vec::new(),
            wide,
            tall,
            ss,
            eye,
            right,
            up,
            ahead,
            focal: zoom * (tall as f32).min(wide as f32 * 0.66),
            light: unit([-0.5, 0.8, -0.45]),
            fog: [0.0; 3],
            fog_from: 1e6,
            fog_to: 2e6,
            ground: None,
            casting: true,
            on_floor: false,
            glass: 0.0,
        }
    }

    /// Takes the backdrop into the samples, so that glass can lie over it.
    fn backed(&mut self, canvas: &Canvas) {
        for (at, (depth, colour)) in self.buf.depth.iter_mut().zip(&mut self.buf.colour).enumerate() {
            let p = &canvas.pixels[(at / self.wide / self.ss * canvas.width as usize + at % self.wide / self.ss) * 4..];
            (*depth, *colour) = (1e-9, [p[0], p[1], p[2]]);
        }
    }

    fn view(&self, p: V) -> V {
        let d = sub(p, self.eye);
        [dot(d, self.right), dot(d, self.up), dot(d, self.ahead)]
    }

    /// Where a point of the camera's own space falls, in samples.
    fn flat(&self, v: V) -> (f32, f32) {
        let z = v[2].max(NEAR);
        (self.wide as f32 / 2.0 + v[0] * self.focal / z, self.tall as f32 / 2.0 - v[1] * self.focal / z)
    }

    /// Where a point shows on the canvas, how large a unit is there, and
    /// whether nothing stands in front of it.
    fn spot(&mut self, p: V) -> Option<(f32, f32, f32, bool)> {
        let v = self.view(p);
        if !(v[2] > NEAR) {
            return None;
        }
        self.flush();
        let (x, y) = self.flat(v);
        let shows = x < 0.0 || y < 0.0 || x >= self.wide as f32 || y >= self.tall as f32 || self.buf.depth[y as usize * self.wide + x as usize] < 1.04 / v[2];
        let s = self.ss as f32;
        Some((x / s, y / s, self.focal / v[2] / s, shows))
    }

    fn shade(&self, p: V, mut n: V, m: Mat) -> Rgb {
        let to_eye = unit(sub(self.eye, p));
        if dot(n, to_eye) < 0.0 {
            n = mul(n, -1.0);
        }
        let key = dot(n, self.light).max(0.0);
        let half = unit(add(self.light, to_eye));
        let mut spark = dot(n, half).max(0.0);
        for _ in 0..5 {
            spark *= spark;
        }
        let spark = spark * m.shine;
        let rim = (1.0 - dot(n, to_eye).max(0.0)).powi(3) * (0.12 + m.shine * 0.22);
        let sky = 0.5 + 0.5 * n[1];
        let warm = [1.04, 0.98, 0.9];
        let cool = [0.24, 0.29, 0.42];
        let fog = ((dot(sub(p, self.eye), self.ahead) - self.fog_from) / (self.fog_to - self.fog_from)).clamp(0.0, 1.0);
        std::array::from_fn(|i| {
            let day = m.colour[i] * (cool[i] * (0.55 + 0.75 * sky) + warm[i] * 0.82 * key) + spark + rim * cool[i] * 1.6;
            let c = day + (m.colour[i] - day) * m.own;
            (c + (self.fog[i] - c) * fog).clamp(0.0, 1.0) * 255.0
        })
    }

    fn corner(&self, p: V, n: V, m: Mat) -> Corner {
        Corner { at: self.view(p), colour: self.shade(p, n, m) }
    }

    fn cast(&mut self, points: [V; 3]) {
        let Some(floor) = self.ground else { return };
        if !self.casting || self.glass > 0.0 {
            return;
        }
        let s = self.ss as f32;
        let flat = points.map(|p| {
            let down = (p[1] - floor).max(0.0) / self.light[1].max(0.2);
            let v = self.view(sub(p, mul(self.light, down)));
            let (x, y) = self.flat(v);
            (x / s, y / s, v[2])
        });
        if flat.iter().any(|f| !(f.2 > NEAR)) {
            return;
        }
        let (w, h) = (self.wide / self.ss, self.tall / self.ss);
        let shadow = &mut self.buf.shadow;
        fill(w, h, flat.map(|f| (f.0, f.1)), |at, _| shadow[at] = 255);
    }

    fn raster(&mut self, c: [Corner; 3]) {
        self.waiting.push(Placed {
            flat: c.map(|c| self.flat(c.at)),
            iz: c.map(|c| 1.0 / c.at[2]),
            colour: c.map(|c| c.colour),
            glass: self.glass,
            on_floor: self.on_floor,
        });
    }

    /// Fills the waiting triangles, a band of rows to each thread. Every band
    /// takes them in the order they came.
    fn flush(&mut self) {
        let waiting = std::mem::take(&mut self.waiting);
        let (wide, rows) = (self.wide, self.tall.div_ceil(threads()).max(1));
        let buf = &mut self.buf;
        let bands = buf.depth.chunks_mut(rows * wide).zip(buf.colour.chunks_mut(rows * wide)).zip(buf.floor.chunks_mut(rows * wide));
        std::thread::scope(|scope| {
            for (n, ((depth, colour), floor)) in bands.enumerate() {
                let waiting = &waiting;
                scope.spawn(move || {
                    let (top, tall) = ((n * rows) as f32, depth.len() / wide);
                    for t in waiting {
                        let flat = t.flat.map(|(x, y)| (x, y - top));
                        if flat.iter().all(|p| p.1 < 0.0) || flat.iter().all(|p| p.1 > tall as f32) {
                            continue;
                        }
                        fill(wide, tall, flat, |at, w| {
                            let z = t.iz[0] * w[0] + t.iz[1] * w[1] + t.iz[2] * w[2];
                            if z <= depth[at] {
                                return;
                            }
                            let new: [f32; 3] = std::array::from_fn(|k| t.colour[0][k] * w[0] + t.colour[1][k] * w[1] + t.colour[2][k] * w[2]);
                            if t.glass > 0.0 {
                                if depth[at] > 0.0 {
                                    let old = colour[at];
                                    colour[at] = std::array::from_fn(|k| (f32::from(old[k]) * (1.0 - t.glass) + new[k] * t.glass) as u8);
                                }
                            } else {
                                depth[at] = z;
                                colour[at] = new.map(|v| v as u8);
                                floor[at] = t.on_floor;
                            }
                        });
                    }
                });
            }
        });
    }

    /// A triangle cut off where it comes too close to the camera.
    fn clipped(&mut self, c: [Corner; 3]) {
        if c.iter().any(|c| !c.at.iter().all(|v| v.is_finite())) {
            return;
        }
        if c.iter().all(|c| c.at[2] >= NEAR) {
            self.raster(c);
            return;
        }
        let mut out = Vec::with_capacity(4);
        for i in 0..3 {
            let (a, b) = (c[i], c[(i + 1) % 3]);
            if a.at[2] >= NEAR {
                out.push(a);
            }
            if (a.at[2] >= NEAR) != (b.at[2] >= NEAR) {
                let t = (NEAR - a.at[2]) / (b.at[2] - a.at[2]);
                out.push(Corner { at: lerp(a.at, b.at, t), colour: lerp(a.colour, b.colour, t) });
            }
        }
        for i in 2..out.len() {
            self.raster([out[0], out[i - 1], out[i]]);
        }
    }

    fn tri(&mut self, p: [V; 3], m: Mat) {
        let n = unit(cross(sub(p[1], p[0]), sub(p[2], p[0])));
        self.cast(p);
        let c = p.map(|q| self.corner(q, n, m));
        self.clipped(c);
    }

    fn quad(&mut self, p: [V; 4], m: Mat) {
        self.tri([p[0], p[1], p[2]], m);
        self.tri([p[0], p[2], p[3]], m);
    }

    /// A box with its own three half-edges.
    fn solid(&mut self, c: V, x: V, y: V, z: V, m: Mat) {
        let at = |a: f32, b: f32, d: f32| add(c, add(mul(x, a), add(mul(y, b), mul(z, d))));
        for (axis, side) in [(0, -1.0), (0, 1.0), (1, -1.0), (1, 1.0), (2, -1.0), (2, 1.0)] {
            let f = |a: f32, b: f32| match axis {
                0 => at(side, a, b),
                1 => at(a, side, b),
                _ => at(a, b, side),
            };
            self.quad([f(-1.0, -1.0), f(1.0, -1.0), f(1.0, 1.0), f(-1.0, 1.0)], m);
        }
    }

    fn block(&mut self, c: V, half: V, turn: f32, m: Mat) {
        self.solid(c, yaw([half[0], 0.0, 0.0], turn), [0.0, half[1], 0.0], yaw([0.0, 0.0, half[2]], turn), m);
    }

    /// A smooth surface `at(u, v)`, with u and v from 0 to 1.
    fn surface(&mut self, across: usize, down: usize, at: impl Fn(f32, f32) -> V, mat: impl Fn(f32, f32) -> Mat) {
        let row = across + 1;
        let mut points = Vec::with_capacity(row * (down + 1));
        for j in 0..=down {
            for i in 0..=across {
                points.push(at(i as f32 / across as f32, j as f32 / down as f32));
            }
        }
        let same = |a: V, b: V| dot(sub(a, b), sub(a, b)) < 1e-6;
        let round = (0..=down).all(|j| same(points[j * row], points[j * row + across]));
        let beside = |i: usize, n: usize, closed: bool| match i {
            0 => (if closed { n - 1 } else { 0 }, 1),
            i if i == n => (n - 1, if closed { 1 } else { n }),
            i => (i - 1, i + 1),
        };
        let mut corners = Vec::with_capacity(points.len());
        for j in 0..=down {
            for i in 0..=across {
                let (l, r) = beside(i, across, round);
                let (a, b) = beside(j, down, false);
                let level = j.clamp(1, down.max(2) - 1).min(down) * row;
                let n = unit(cross(sub(points[level + r], points[level + l]), sub(points[b * row + i], points[a * row + i])));
                let m = mat(i as f32 / across as f32, j as f32 / down as f32);
                corners.push(self.corner(points[j * row + i], n, m));
            }
        }
        for j in 0..down {
            for i in 0..across {
                let k = j * row + i;
                for t in [[k, k + 1, k + row + 1], [k, k + row + 1, k + row]] {
                    self.cast(t.map(|i| points[i]));
                    self.clipped(t.map(|i| corners[i]));
                }
            }
        }
    }

    fn ball(&mut self, c: V, r: f32, m: Mat) {
        let size = self.focal * r / self.view(c)[2].max(NEAR) / self.ss as f32;
        let around = ((size * 1.2) as usize).clamp(10, 56);
        self.surface(around, around / 2 + 2, |u, v| {
            let (a, b) = (u * TAU, (v - 0.5) * PI);
            add(c, mul([b.cos() * a.cos(), b.sin(), b.cos() * a.sin()], r))
        }, |_, _| m);
    }

    /// A round tube through the points, `radius(i)` thick.
    fn tube(&mut self, path: &[V], sides: usize, radius: impl Fn(usize) -> f32, mat: impl Fn(usize) -> Mat) {
        let n = path.len();
        if n < 2 {
            return;
        }
        let rings: Vec<Vec<(V, V)>> = (0..n)
            .map(|i| {
                let along = unit(sub(path[(i + 1).min(n - 1)], path[i.saturating_sub(1)]));
                let other = if along[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
                let a = unit(cross(along, other));
                let b = cross(along, a);
                (0..sides)
                    .map(|k| {
                        let (s, c) = (k as f32 / sides as f32 * TAU).sin_cos();
                        let out = add(mul(a, c), mul(b, s));
                        (add(path[i], mul(out, radius(i))), out)
                    })
                    .collect()
            })
            .collect();
        for i in 0..n - 1 {
            let (m, next) = (mat(i), mat(i + 1));
            for k in 0..sides {
                let l = (k + 1) % sides;
                let p = [rings[i][k], rings[i][l], rings[i + 1][l], rings[i + 1][k]];
                let c = [self.corner(p[0].0, p[0].1, m), self.corner(p[1].0, p[1].1, m), self.corner(p[2].0, p[2].1, next), self.corner(p[3].0, p[3].1, next)];
                for t in [[0, 1, 2], [0, 2, 3]] {
                    self.cast(t.map(|i| p[i].0));
                    self.clipped(t.map(|i| c[i]));
                }
            }
        }
    }

    fn rod(&mut self, a: V, b: V, r: f32, m: Mat) {
        self.tube(&[a, b], 8, |_| r, |_| m);
    }

    /// A flat round face looking up (or down).
    fn disc(&mut self, c: V, r: f32, m: Mat) {
        for k in 0..48 {
            let at = |k: usize| {
                let a = k as f32 / 48.0 * TAU;
                add(c, [a.cos() * r, 0.0, a.sin() * r])
            };
            self.tri([c, at(k), at(k + 1)], m);
        }
    }

    fn drum(&mut self, c: V, r: f32, half: f32, m: Mat) {
        self.surface(48, 1, |u, v| add(c, [(u * TAU).cos() * r, half - v * half * 2.0, (u * TAU).sin() * r]), |_, _| m);
        self.disc(add(c, [0.0, half, 0.0]), r, m);
    }

    /// A floor of squares that takes the shadows.
    fn floor(&mut self, y: f32, reach: f32, tile: f32, colour: impl Fn(i32, i32) -> Rgb) {
        self.ground = Some(y);
        self.on_floor = true;
        let casting = std::mem::replace(&mut self.casting, false);
        let n = (reach / tile) as i32;
        for i in -n..n {
            for j in -n..n {
                let at = |a: i32, b: i32| [a as f32 * tile, y, b as f32 * tile];
                self.quad([at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], matte(colour(i, j)));
            }
        }
        self.on_floor = false;
        self.casting = casting;
    }

    /// Softens the shadows and lays the samples over what is on the canvas.
    fn finish(mut self, canvas: &mut Canvas) {
        self.flush();
        let (w, h, s, wide) = (canvas.width as usize, canvas.height as usize, self.ss, self.wide);
        let shaded = self.ground.is_some();
        if shaded {
            let b = &mut self.buf;
            b.blur.clear();
            b.blur.resize(w * h, 0);
            let r = (h / 90).max(2);
            box_blur(&b.shadow, &mut b.blur, w, h, 1, w, r);
            box_blur(&b.blur, &mut b.shadow, h, w, w, 1, r);
        }
        let buf = &self.buf;
        let rows = h.div_ceil(threads()).max(1);
        std::thread::scope(|scope| {
            for (n, band) in canvas.pixels.chunks_mut(rows * w * 4).enumerate() {
                scope.spawn(move || {
                    for (i, out) in band.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                        let (x, y) = (i % w, n * rows + i / w);
                        let dim = if shaded { 256 - u32::from(buf.shadow[y * w + x]) * 110 / 255 } else { 256 };
                        let (mut sum, mut hits) = ([0u32; 3], 0u32);
                        for dy in 0..s {
                            for dx in 0..s {
                                let at = (y * s + dy) * wide + x * s + dx;
                                if buf.depth[at] > 0.0 {
                                    hits += 1;
                                    let keep = if buf.floor[at] { dim } else { 256 };
                                    for k in 0..3 {
                                        sum[k] += (u32::from(buf.colour[at][k]) * keep) >> 8;
                                    }
                                }
                            }
                        }
                        if hits > 0 {
                            let all = (s * s) as u32;
                            for k in 0..3 {
                                out[k] = ((sum[k] + u32::from(out[k]) * (all - hits)) / all) as u8;
                            }
                        }
                    }
                });
            }
        });
        BUFFERS.set(self.buf);
    }
}

fn threads() -> usize {
    static THREADS: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    *THREADS.get_or_init(|| std::thread::available_parallelism().map_or(1, |n| n.get()).min(8))
}

/// Averages `from` along lines of `long` cells, `step` apart.
fn box_blur(from: &[u8], to: &mut [u8], long: usize, lines: usize, step: usize, next: usize, r: usize) {
    for line in 0..lines {
        let at = |i: usize| line * next + i * step;
        let mut sum: u32 = (0..=r.min(long - 1)).map(|i| u32::from(from[at(i)])).sum();
        for i in 0..long {
            to[at(i)] = (sum / (2 * r as u32 + 1)) as u8;
            if i + r + 1 < long {
                sum += u32::from(from[at(i + r + 1)]);
            }
            if i >= r {
                sum -= u32::from(from[at(i - r)]);
            }
        }
    }
}

/// Calls `paint` with each cell a triangle covers and the weight of each corner.
fn fill(wide: usize, tall: usize, p: [(f32, f32); 3], mut paint: impl FnMut(usize, [f32; 3])) {
    let [a, b, c] = p;
    let area = (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    if !(area.abs() > 1e-6) || !area.is_finite() {
        return;
    }
    let low = a.1.min(b.1).min(c.1).max(0.0) as usize;
    let high = (a.1.max(b.1).max(c.1).ceil().max(0.0) as usize).min(tall);
    let (step_a, step_b) = ((b.1 - c.1) / area, (c.1 - a.1) / area);
    for y in low..high {
        let py = y as f32 + 0.5;
        // The stretch of this row between the edges that cross it.
        let (mut from, mut to) = (f32::MAX, f32::MIN);
        for (p, q) in [(a, b), (b, c), (c, a)] {
            if (p.1 <= py) != (q.1 <= py) {
                let x = p.0 + (py - p.1) / (q.1 - p.1) * (q.0 - p.0);
                from = from.min(x);
                to = to.max(x);
            }
        }
        if from > to {
            continue;
        }
        let x0 = (from - 0.5).ceil().max(0.0) as usize;
        let x1 = ((to - 0.5).floor() + 1.0).clamp(0.0, wide as f32) as usize;
        let px = x0 as f32 + 0.5;
        let mut wa = ((b.0 - px) * (c.1 - py) - (b.1 - py) * (c.0 - px)) / area;
        let mut wb = ((c.0 - px) * (a.1 - py) - (c.1 - py) * (a.0 - px)) / area;
        for x in x0..x1 {
            paint(y * wide + x, [wa, wb, 1.0 - wa - wb]);
            wa += step_a;
            wb += step_b;
        }
    }
}

/// A backdrop fading from top to bottom, with a soft pool of light.
fn room(canvas: &mut Canvas, back: &mut Backdrop, top: Rgb, bottom: Rgb, pool: Rgb) {
    back.lay(canvas, 1, |canvas| {
        let aspect = canvas.width as f32 / canvas.height as f32;
        canvas.paint(|x, y| {
            let light = (1.0 - ((x - 0.5) * aspect).hypot(y - 0.45) / 0.9).max(0.0).powi(2);
            let grain = (hash((x * 4096.0) as i32, (y * 4096.0) as i32) - 0.5) / 200.0;
            mix(mix(top, bottom, y), pool, light).map(|v| v + grain)
        });
    });
}

fn stars(canvas: &mut Canvas, count: i32, depth: f32) {
    let (w, h) = size(canvas);
    for i in 0..count {
        let bright = hash(i, 13);
        canvas.dot(hash(i, 11) * w, hash(i, 12) * h * depth, 0.3 + bright * bright, [0.85, 0.9, 1.0], 0.25 + bright * 0.6);
    }
}

fn wood(shade: f32) -> Mat {
    Mat { colour: mul([0.56, 0.33, 0.17], shade), shine: 0.3, own: 0.0 }
}
const BRASS: Mat = Mat { colour: [0.85, 0.64, 0.25], shine: 0.9, own: 0.0 };
const STEEL: Mat = Mat { colour: [0.62, 0.66, 0.72], shine: 0.9, own: 0.0 };

// ---------------------------------------------------------------- hourglass

pub(crate) fn hourglass(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    room(canvas, back, [0.09, 0.07, 0.12], [0.02, 0.015, 0.03], [0.34, 0.2, 0.14]);
    let t = wrap(time, 22.0);
    // Twenty seconds to run through, then two to turn over.
    let gone = (t / 20.0).min(1.0);
    let flip = ease((t - 20.0) / 2.0) * PI;
    let mut world = World::new(canvas, [0.0, 1.3, -7.6], [0.0, -0.05, 0.0], 1.8);
    world.backed(canvas);
    let turn = angle(time, 0.15);
    let place = |p: V| yaw(roll(p, flip), (turn).sin() * 0.45);
    let profile = |y: f32| 0.07 + 0.93 * ((y.abs() / 1.5).min(1.0) * PI * 0.62).sin().max(0.0).powf(1.25);
    world.floor(-1.95, 12.0, 0.75, |i, j| if (i + j) & 1 == 0 { [0.2, 0.12, 0.09] } else { [0.17, 0.1, 0.075] });
    for side in [-1.0f32, 1.0] {
        for (y, r, high) in [(1.62, 1.2, 0.1), (1.74, 1.05, 0.04)] {
            let c = place([0.0, side * y, 0.0]);
            let up = place([0.0, 1.0, 0.0]);
            let (a, b) = (place([1.0, 0.0, 0.0]), place([0.0, 0.0, 1.0]));
            let rim = |u: f32, lift: f32, r: f32| add(c, add(mul(up, lift), add(mul(a, (u * TAU).cos() * r), mul(b, (u * TAU).sin() * r))));
            world.surface(64, 6, |u, v| match (v * 6.0).round() as i32 {
                0 => rim(u, -high, 0.0),
                1 => rim(u, -high, r - 0.04),
                2 => rim(u, -high, r),
                3 => rim(u, 0.0, r + 0.02),
                4 => rim(u, high, r),
                5 => rim(u, high, r - 0.04),
                _ => rim(u, high, 0.0),
            }, |_, _| wood(if y > 1.7 { 0.85 } else { 1.05 }));
        }
    }
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU + 0.5;
        let path: Vec<V> = (0..=16).map(|i| {
            let y = -1.55 + i as f32 / 16.0 * 3.1;
            place([a.cos() * 1.05, y, a.sin() * 1.05])
        }).collect();
        world.tube(&path, 10, |i| 0.055 + 0.035 * (i as f32 / 16.0 * PI * 3.0).sin().abs(), |_| BRASS);
    }
    // The sand: what is left above, and the heap below.
    let sand = |u: f32, v: f32| {
        let n = noise(u * 90.0, v * 60.0);
        lit(mul([0.95, 0.7, 0.34], 0.86 + 0.28 * n), 0.45)
    };
    let top = 1.05 * (1.0 - gone).powf(0.6);
    let around = |u: f32, r: f32, y: f32| place([(u * TAU).cos() * r, y, (u * TAU).sin() * r]);
    if top > 0.01 {
        world.surface(56, 16, |u, v| around(u, profile(v * top) * 0.93, v * top), sand);
        let dip = (top * 0.35).min(0.22) * ease(gone * 8.0);
        world.surface(56, 8, |u, v| around(u, profile(top) * 0.93 * (1.0 - v), top - dip * v), sand);
    }
    let heap = 1.0 - (1.0 - gone).powf(1.7);
    if heap > 0.004 {
        let level = -1.5 + 0.55 * heap;
        let cone = 0.55 * (gone * PI).sin().max(0.0).powf(0.7);
        world.surface(56, 8, |u, v| around(u, profile(-1.5 + v * (level + 1.5)) * 0.93, -1.5 + v * (level + 1.5)), sand);
        world.surface(56, 10, |u, v| around(u, profile(level) * 0.93 * (1.0 - v), level + cone * v.powf(1.3)), sand);
        if gone < 1.0 {
            let tip = level + cone;
            world.rod([0.0, 0.02, 0.0], [0.0, tip, 0.0], 0.018, lit([1.0, 0.76, 0.36], 0.35));
            for i in 0..26 {
                let fall = (angle(time, 7.0) / TAU + hash(i, 4)).fract();
                let spread = 0.01 + 0.05 * fall * hash(i, 5);
                let a = hash(i, 6) * TAU;
                world.ball([a.cos() * spread, -fall * (-tip).max(0.0), a.sin() * spread], 0.014, lit([1.0, 0.8, 0.42], 0.4));
            }
        }
    }
    // The glass goes over everything, brightest at its edges.
    world.glass = 0.12;
    for part in [-1.0f32, 1.0] {
        world.surface(64, 32, |u, v| around(u, profile(v * 1.52), part * v * 1.52), |_, _| lit([0.62, 0.78, 0.95], 0.55));
    }
    world.glass = 0.55;
    for (from, to, x) in [(0.3f32, 1.25, 0.62f32), (-1.25, -0.3, 0.62)] {
        let line: Vec<V> = (0..=20).map(|i| {
            let y = from + (to - from) * i as f32 / 20.0;
            let r = profile(y) * 1.01;
            let a = -2.2f32 + x * 0.1;
            place([a.cos() * r, y, a.sin() * r])
        }).collect();
        world.tube(&line, 6, |i| 0.022 * (i as f32 / 20.0 * PI).sin(), |_| lit([1.0, 0.98, 0.95], 1.0));
    }
    world.finish(canvas);
}

// ---------------------------------------------------------------- marble run

pub(crate) fn marble_run(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    room(canvas, back, [0.1, 0.19, 0.27], [0.02, 0.04, 0.07], [0.24, 0.36, 0.42]);
    let orbit = angle(time, 0.12);
    let mut world = World::new(canvas, [orbit.sin() * 7.6, 3.6, -orbit.cos() * 7.6], [0.0, -0.05, 0.0], 1.72);
    world.floor(-2.0, 9.0, 0.6, |i, j| if (i + j) & 1 == 0 { [0.2, 0.3, 0.36] } else { [0.17, 0.26, 0.32] });
    const TURNS: f32 = 3.25;
    let track = |s: f32, out: f32, lift: f32| {
        let a = s * TAU * TURNS;
        let r = 1.55 + 0.25 * s + out;
        [a.cos() * r, 1.75 - 3.45 * s + lift, a.sin() * r]
    };
    for (out, lift) in [(-0.2, 0.0), (0.2, 0.0), (0.3, 0.3)] {
        let path: Vec<V> = (0..=260).map(|i| track(i as f32 / 260.0, out, lift)).collect();
        world.tube(&path, 7, |_| if lift > 0.0 { 0.028 } else { 0.048 }, |_| if lift > 0.0 { BRASS } else { wood(1.15) });
    }
    for i in 0..=52 {
        let s = i as f32 / 52.0;
        world.rod(track(s, -0.24, -0.06), track(s, 0.24, -0.06), 0.028, wood(0.8));
        world.rod(track(s, 0.23, 0.0), track(s, 0.3, 0.3), 0.018, BRASS);
        if i % 4 == 0 {
            let p = track(s, -0.24, -0.08);
            world.rod([0.0, p[1] - 0.45, 0.0], p, 0.03, STEEL);
        }
    }
    world.drum([0.0, -0.1, 0.0], 0.16, 1.9, wood(0.9));
    world.drum([0.0, -1.9, 0.0], 1.0, 0.1, wood(0.7));
    world.ball([0.0, 2.05, 0.0], 0.28, BRASS);
    world.drum(track(0.0, 0.0, -0.1), 0.36, 0.08, wood(0.75));
    world.drum(track(1.0, 0.0, -0.22), 0.45, 0.1, wood(0.75));
    const COLOURS: [Rgb; 6] = [[0.93, 0.15, 0.18], [0.1, 0.45, 0.95], [1.0, 0.72, 0.08], [0.1, 0.72, 0.38], [0.65, 0.22, 0.85], [0.95, 0.95, 0.98]];
    for i in 0..11 {
        // Marbles gather pace on the way down.
        let u = (wrap(time, 13.0) / 13.0 + i as f32 / 11.0 + hash(i, 8) * 0.04).fract();
        let s = 0.45 * u + 0.55 * u * u;
        let mut p = track(s, 0.0, 0.17);
        let pop = ease(u * 25.0) * ease((1.0 - u) * 25.0);
        p[1] -= (1.0 - pop) * 0.12;
        let base = COLOURS[i as usize % 6];
        let spin = s * 120.0 + i as f32;
        let across = unit([p[0], 0.0, p[2]]);
        let along = [-across[2], 0.0, across[0]];
        let r = 0.19 * (0.4 + 0.6 * pop);
        world.surface(28, 18, |a, b| {
            let (a, b) = (a * TAU, (b - 0.5) * PI);
            add(p, mul([b.cos() * a.cos(), b.sin(), b.cos() * a.sin()], r))
        }, |a, b| {
            let (a, b) = (a * TAU, (b - 0.5) * PI);
            let n = [b.cos() * a.cos(), b.sin(), b.cos() * a.sin()];
            // A band round each shows it rolling.
            let band = dot(n, add(mul(across, spin.cos()), mul(along, spin.sin()))).abs() < 0.18;
            gloss(if band { mix(base, [1.0; 3], 0.7) } else { base })
        });
    }
    world.finish(canvas);
}

// ---------------------------------------------------------------- pin art

/// The height, 0 to 1, of the thing pressed into the pins.
fn pressed(which: usize, x: f32, y: f32, t: f32) -> f32 {
    let r = x.hypot(y);
    match which {
        0 => (1.0 - (r / 0.82).powi(2)).max(0.0).sqrt(),
        1 => 0.5 + 0.42 * (r * 11.0 - t * 3.0).sin() * (1.0 - r * 0.45).max(0.0),
        2 => (1.0 - ((r - 0.58) / 0.27).powi(2)).max(0.0).sqrt() * 0.85 + (1.0 - (r / 0.2).powi(2)).max(0.0).sqrt() * 0.7,
        3 => {
            // A heart that beats.
            let k = 1.5 + 0.08 * (t * 4.0).sin().max(0.0);
            let (x, y) = (x * k, -y * k + 0.12);
            let f = (x * x + y * y - 1.0).powi(3) - x * x * y * y * y;
            (-f * 3.0).clamp(0.0, 1.0).powf(0.4)
        }
        _ => {
            let (a, b) = (x + 0.25 * t.sin(), y);
            (1.0 - a.abs().max(b.abs()) / 0.8).max(0.0) * 1.15
        }
    }
}

pub(crate) fn pin_art(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    room(canvas, back, [0.07, 0.08, 0.11], [0.01, 0.01, 0.02], [0.16, 0.18, 0.28]);
    let sway = angle(time, 0.23).sin() * 0.45;
    // The pins stand out of a flat board that is seen from above and in front.
    let mut world = World::new(canvas, [sway.sin() * 8.6, 6.4, -sway.cos() * 6.0], [0.0, -0.1, -0.1], 1.68);
    world.light = unit([-0.75, 0.55, -0.25]);
    let beat = wrap(time, 30.0) / 6.0;
    let now = beat as usize % 5;
    let blend = ease((beat.fract() - 0.72) / 0.28);
    let t = angle(time, 1.0);
    world.block([0.0, -0.16, 0.0], [3.1, 0.14, 2.2], 0.0, matte([0.05, 0.06, 0.09]));
    const ACROSS: i32 = 42;
    const DOWN: i32 = 29;
    const SIDES: usize = 6;
    for j in 0..DOWN {
        for i in 0..ACROSS {
            let x = (i as f32 - (ACROSS - 1) as f32 / 2.0) * 0.142 + if j % 2 == 0 { 0.033 } else { -0.033 };
            let z = (j as f32 - (DOWN - 1) as f32 / 2.0) * 0.143;
            let (u, v) = (x / 2.0, -z / 2.0);
            let a = pressed(now, u, v, t);
            let b = pressed((now + 1) % 5, u, v, t);
            let h = (a + (b - a) * blend).clamp(0.0, 1.2);
            let top = 0.1 + h * 1.25;
            let cool = mix([0.32, 0.38, 0.55], [0.55, 0.85, 1.0], h * 1.6);
            let colour = mix(cool, [1.0, 0.72, 0.5], h * 1.8 - 0.8);
            let m = Mat { colour, shine: 0.7, own: 0.0 };
            let out: [V; SIDES] = std::array::from_fn(|k| {
                let a = k as f32 / SIDES as f32 * TAU;
                [a.cos(), 0.0, a.sin()]
            });
            let middle = [x, top, z];
            let side: [Rgb; SIDES] = std::array::from_fn(|k| world.shade(middle, out[k], m));
            let brim: [Rgb; SIDES] = std::array::from_fn(|k| world.shade(middle, unit(add(out[k], [0.0, 0.8, 0.0])), m));
            let crown = world.corner([x, top + 0.035, z], [0.0, 1.0, 0.0], m);
            let low: [V; SIDES] = std::array::from_fn(|k| world.view(add([x, 0.0, z], mul(out[k], 0.054))));
            let high: [V; SIDES] = std::array::from_fn(|k| world.view(add(middle, mul(out[k], 0.061))));
            for k in 0..SIDES {
                // Shaft, darker at its foot, then a rounded head.
                let l = (k + 1) % SIDES;
                let a = Corner { at: low[k], colour: mul(side[k], 0.22) };
                let b = Corner { at: low[l], colour: mul(side[l], 0.22) };
                let c = Corner { at: high[l], colour: side[l] };
                let d = Corner { at: high[k], colour: side[k] };
                world.clipped([a, b, c]);
                world.clipped([a, c, d]);
                world.clipped([Corner { at: high[k], colour: brim[k] }, Corner { at: high[l], colour: brim[l] }, crown]);
            }
        }
    }
    // A frame round the board.
    for (c, half) in [([0.0, 0.0, 2.3], [3.25, 0.2, 0.1]), ([0.0, 0.0, -2.3], [3.25, 0.2, 0.1]), ([3.15, 0.0, 0.0], [0.1, 0.2, 2.2]), ([-3.15, 0.0, 0.0], [0.1, 0.2, 2.2])] {
        world.block(c, half, 0.0, STEEL);
    }
    world.finish(canvas);
}

// ---------------------------------------------------------------- floating isle

pub(crate) fn voxel_island(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|x, y| {
            let sky = mix([0.2, 0.45, 0.82], [0.98, 0.83, 0.72], y * 1.15);
            let puff = ((cloud(x * 6.0, y * 14.0) - 0.52) * 3.0).clamp(0.0, 1.0) * (1.0 - (y - 0.72).abs() * 2.2).max(0.0);
            mix(sky, [1.0, 0.95, 0.92], puff)
        });
    });
    let turn = angle(time, 0.17);
    let bob = angle(time, 0.7).sin() * 0.12;
    let mut world = World::new(canvas, [0.0, 6.6, -13.0], [0.0, -0.55, 0.0], 1.9);
    const S: f32 = 0.34;
    const N: i32 = 11;
    let height = |x: i32, z: i32| -> Option<(i32, i32)> {
        let r = (x as f32).hypot(z as f32) + noise(x as f32 * 0.35 + 7.0, z as f32 * 0.35) * 4.0;
        if r > 11.2 {
            return None;
        }
        let hill = (1.0 - ((x as f32 + 3.5).hypot(z as f32 - 2.5)) / 6.5).max(0.0);
        let top = (hill * 7.0 + noise(x as f32 * 0.4, z as f32 * 0.4) * 1.3) as i32;
        let deep = ((1.0 - r / 11.5) * 13.0 + hash(x, z) * 2.5) as i32 + 1;
        Some((top, deep))
    };
    let river = |x: i32, z: i32| x == 2 + ((z as f32 * 0.6).sin() * 1.4).round() as i32 && z < 3;
    let put = |p: V| add(yaw(p, turn), [0.0, bob, 0.0]);
    let cube = |world: &mut World, c: V, half: f32, m: Mat| {
        world.block(put(c), [half; 3], turn, m);
    };
    for x in -N..=N {
        for z in -N..=N {
            let Some((top, deep)) = height(x, z) else { continue };
            let water = river(x, z);
            for y in -deep..=top {
                // Only cubes with a face in the open.
                let open = y == top || y == -deep || [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|&(a, b)| height(x + a, z + b).is_none_or(|(t, d)| y > t || y < -d));
                if !open {
                    continue;
                }
                let n = 0.9 + 0.2 * hash(x * 31 + y, z);
                let colour = if y == top && water {
                    let glint = (angle(time, 4.0) + z as f32 * 1.4).sin() * 0.08;
                    [0.2 + glint, 0.62 + glint, 0.92 + glint]
                } else if y == top && top > 4 {
                    [0.96, 0.97, 1.0]
                } else if y == top {
                    mul([0.38, 0.72, 0.24], n)
                } else if y >= top - 2 {
                    mul([0.55, 0.36, 0.22], n)
                } else {
                    mul([0.45, 0.43, 0.47], n)
                };
                cube(&mut world, [x as f32 * S, y as f32 * S, z as f32 * S], S / 2.0, matte(colour));
            }
            let clear = !(2..=6).contains(&x) || !(-6..=-1).contains(&z);
            if top <= 4 && !water && clear && hash(x + 50, z + 90) > 0.93 {
                let base = [x as f32 * S, (top as f32 + 1.0) * S, z as f32 * S];
                cube(&mut world, base, S * 0.18, wood(0.8));
                for (k, half) in [(1.0, 0.55), (2.0, 0.42), (2.9, 0.22)] {
                    cube(&mut world, add(base, [0.0, k * S * 0.75, 0.0]), S * half, matte(mul([0.14, 0.5, 0.27], 0.9 + 0.3 * hash(x, z))));
                }
            }
        }
    }
    // A cottage with a smoking chimney.
    let base = height(4, -3).map_or(0, |h| h.0) as f32 * S + S / 2.0;
    let house = [4.0 * S, base, -3.5 * S];
    world.block(put(add(house, [0.0, 0.32, 0.0])), [0.55, 0.32, 0.42], turn, lit([0.96, 0.9, 0.76], 0.35));
    let roof = |x: f32, y: f32, z: f32| put(add(house, [x, y, z]));
    for side in [-1.0f32, 1.0] {
        world.quad([roof(-0.68, 0.6, side * 0.54), roof(0.68, 0.6, side * 0.54), roof(0.68, 1.12, 0.0), roof(-0.68, 1.12, 0.0)], matte([0.82, 0.27, 0.2]));
        world.tri([roof(side * 0.55, 0.64, -0.42), roof(side * 0.55, 0.64, 0.42), roof(side * 0.55, 1.06, 0.0)], lit([0.96, 0.9, 0.76], 0.35));
        world.block(roof(side * 0.3, 0.34, -0.425), [0.1, 0.11, 0.01], turn, lit([1.0, 0.82, 0.35], 0.9));
    }
    world.block(roof(0.0, 0.18, -0.425), [0.09, 0.18, 0.012], turn, wood(0.7));
    world.block(roof(0.32, 1.05, 0.0), [0.08, 0.25, 0.08], turn, matte([0.5, 0.3, 0.26]));
    for i in 0..7 {
        let u = (wrap(time, 4.0) / 4.0 + i as f32 / 7.0).fract();
        world.casting = false;
        world.ball(roof(0.32 + u * u * 1.5, 1.35 + u * 1.4, 0.0), 0.03 + 0.11 * (u * PI).sin(), lit(mix([0.92; 3], [0.85, 0.82, 0.85], u), 0.6));
    }
    // The river pours off the edge.
    let edge = (-N..3).find(|&z| river(2 + ((z as f32 * 0.6).sin() * 1.4).round() as i32, z) && height(2 + ((z as f32 * 0.6).sin() * 1.4).round() as i32, z).is_some());
    if let Some(z) = edge {
        let x = 2 + ((z as f32 * 0.6).sin() * 1.4).round() as i32;
        let top = height(x, z).map_or(0, |h| h.0);
        for i in 0..90 {
            let u = (wrap(time, 2.4) / 2.4 + hash(i, 21)).fract();
            let p = [x as f32 * S + (hash(i, 22) - 0.5) * S, (top as f32 + 0.4) * S - u * u * 4.6, (z as f32 - 0.55) * S - u.sqrt() * 0.35 + (hash(i, 23) - 0.5) * 0.12];
            cube(&mut world, p, 0.075 * (1.0 - u * 0.7), lit(mix([0.3, 0.7, 0.95], [0.92, 0.97, 1.0], u), 0.55));
        }
    }
    // Loose rocks drifting beneath.
    for i in 0..9 {
        let a = hash(i, 31) * TAU;
        let r = 1.2 + hash(i, 32) * 3.2;
        let y = -3.2 - hash(i, 33) * 1.6 + (angle(time, 0.6) + i as f32).sin() * 0.18;
        cube(&mut world, [a.cos() * r, y, a.sin() * r], 0.07 + hash(i, 34) * 0.14, matte([0.48, 0.42, 0.46]));
    }
    world.finish(canvas);
}

// ---------------------------------------------------------------- big wheel

pub(crate) fn ferris_wheel(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| {
            if y < 0.5 {
                mix([0.04, 0.04, 0.16], [0.3, 0.13, 0.36], y / 0.5)
            } else {
                mix([0.3, 0.13, 0.36], [0.98, 0.5, 0.32], (y - 0.5) / 0.35)
            }
        });
        stars(canvas, 120, 0.45);
    });
    let sway = angle(time, 0.13).sin();
    let mut world = World::new(canvas, [sway * 4.5 - 2.5, 0.4, -12.0], [0.0, 0.05, 0.0], 1.7);
    world.fog = [0.55, 0.25, 0.38];
    (world.fog_from, world.fog_to) = (14.0, 60.0);
    // A town against the sunset.
    world.casting = false;
    for i in 0..60 {
        let x = (i as f32 - 30.0) * 1.0 + hash(i, 41);
        let z = 14.0 + hash(i, 42) * 8.0;
        let tall = 0.4 + hash(i, 43) * hash(i, 44) * 3.0;
        world.block([x, -3.6 + tall, z], [0.45, tall, 0.4], 0.0, lit([0.07, 0.04, 0.13], 0.85));
        for k in 0..(tall * 4.0) as i32 {
            if hash(i, k + 50) > 0.55 {
                world.block([x + (hash(k, i) - 0.5) * 0.6, -3.5 + k as f32 * 0.45, z - 0.42], [0.06, 0.07, 0.01], 0.0, lit([1.0, 0.75, 0.35], 1.0));
            }
        }
    }
    world.floor(-3.6, 30.0, 2.0, |i, j| if (i + j) & 1 == 0 { [0.13, 0.08, 0.17] } else { [0.11, 0.07, 0.15] });
    world.casting = true;
    let hub = [0.0, 0.35, 0.0];
    let turn = angle(time, 0.19);
    const CARS: usize = 14;
    let rim = |a: f32, r: f32, z: f32| add(hub, [a.cos() * r, a.sin() * r, z]);
    for z in [-0.42f32, 0.42] {
        for r in [3.05f32, 2.55] {
            let path: Vec<V> = (0..=96).map(|i| rim(i as f32 / 96.0 * TAU, r, z)).collect();
            world.tube(&path, 8, |_| 0.05, |_| STEEL);
        }
        for i in 0..CARS * 2 {
            let a = turn + i as f32 / (CARS * 2) as f32 * TAU;
            world.rod(rim(a, 0.0, z), rim(a, 3.05, z), 0.022, matte([0.8, 0.78, 0.86]));
            world.rod(rim(a, 2.55, z), rim(a + TAU / (CARS * 2) as f32, 3.05, z), 0.018, STEEL);
        }
        // The stand.
        for x in [-1.7f32, 1.7] {
            world.rod([x, -3.6, z * 3.6], add(hub, [0.0, 0.0, z * 1.6]), 0.11, matte([0.86, 0.84, 0.92]));
        }
        world.rod([-0.95, -1.9, z * 2.6], [0.95, -1.9, z * 2.6], 0.06, STEEL);
    }
    world.rod(add(hub, [0.0, 0.0, -0.8]), add(hub, [0.0, 0.0, 0.8]), 0.2, BRASS);
    world.ball(add(hub, [0.0, 0.0, -0.85]), 0.3, BRASS);
    const PAINT: [Rgb; 7] = [[0.95, 0.2, 0.25], [1.0, 0.62, 0.1], [0.98, 0.86, 0.25], [0.2, 0.75, 0.45], [0.15, 0.65, 0.92], [0.4, 0.35, 0.95], [0.92, 0.3, 0.7]];
    for i in 0..CARS {
        let a = turn + i as f32 / CARS as f32 * TAU;
        let pin = rim(a, 3.05, 0.0);
        world.rod(add(pin, [0.0, 0.0, -0.42]), add(pin, [0.0, 0.0, 0.42]), 0.03, STEEL);
        let swing = (angle(time, 1.4) + i as f32 * 1.7).sin() * 0.06;
        let hang = |p: V| add(pin, roll(p, swing));
        let paint = gloss(PAINT[i % 7]);
        world.surface(24, 6, |u, v| {
            let r = 0.4 * (v * PI / 2.0).sin();
            hang([(u * TAU).cos() * r, -0.3 + 0.17 * (v * PI / 2.0).cos(), (u * TAU).sin() * r])
        }, |_, _| paint);
        for k in 0..4 {
            let a = k as f32 / 4.0 * TAU + PI / 4.0;
            world.rod(hang([a.cos() * 0.34, -0.3, a.sin() * 0.34]), hang([a.cos() * 0.34, -0.66, a.sin() * 0.34]), 0.018, STEEL);
        }
        world.drum(hang([0.0, -0.53, 0.0]), 0.2, 0.09, lit([1.0, 0.83, 0.5], 0.85));
        world.surface(24, 4, |u, v| {
            let r = 0.39 - 0.1 * v * v;
            hang([(u * TAU).cos() * r, -0.62 - 0.25 * v, (u * TAU).sin() * r])
        }, |_, _| paint);
        world.disc(hang([0.0, -0.87, 0.0]), 0.29, paint);
    }
    let lamps: Vec<(V, Rgb, f32)> = (0..56)
        .map(|i| {
            let a = turn + i as f32 / 56.0 * TAU;
            let chase = 0.45 + 0.55 * (angle(time, 3.0) - i as f32 * TAU / 8.0).sin().max(0.0);
            (rim(a, 3.07, -0.5), crate::draw::rainbow(i as f32 / 56.0 + angle(time, 0.3) / TAU), chase)
        })
        .collect();
    let glows: Vec<_> = lamps.iter().filter_map(|&(p, c, k)| world.spot(p).map(|s| (s, c, k))).collect();
    world.finish(canvas);
    for ((x, y, unit, shows), colour, strength) in glows {
        if shows {
            canvas.glow(x, y, unit * 0.24, colour, strength);
            canvas.dot(x, y, unit * 0.035, mix(colour, [1.0; 3], 0.7), 1.0);
        }
    }
}

// ---------------------------------------------------------------- mobile

pub(crate) fn kinetic_mobile(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    room(canvas, back, [0.86, 0.83, 0.77], [0.66, 0.63, 0.6], [0.97, 0.95, 0.9]);
    let mut world = World::new(canvas, [0.0, 2.0, -10.5], [0.0, -0.15, 0.0], 2.05);
    world.fog = [0.74, 0.71, 0.67];
    (world.fog_from, world.fog_to) = (12.0, 26.0);
    world.light = unit([-0.35, 0.85, -0.25]);
    world.floor(-2.9, 24.0, 2.0, |_, _| [0.8, 0.76, 0.7]);
    const COLOURS: [Rgb; 6] = [[0.9, 0.14, 0.1], [0.98, 0.72, 0.05], [0.08, 0.27, 0.7], [0.07, 0.07, 0.09], [0.93, 0.93, 0.9], [0.95, 0.4, 0.08]];
    let wire = matte([0.1, 0.09, 0.09]);
    let mut at = [0.0, 2.55, 0.0];
    world.casting = false;
    world.rod([0.0, 6.0, 0.0], at, 0.014, wire);
    world.casting = true;
    // Each arm hangs a shape at one end and the rest of the tree at the other.
    for level in 0..6 {
        let k = level as f32;
        let way = if level % 2 == 0 { 1.0 } else { -1.0 };
        let a = (angle(time, 0.16 + k * 0.045) + k * 2.1).sin() * 0.95 * way;
        let long = 3.3 - k * 0.3;
        let tilt = (angle(time, 0.8) + k * 2.0).sin() * 0.05;
        let dir = [a.cos(), tilt, a.sin()];
        let near = add(at, mul(dir, -long * 0.62 * way));
        let far = add(at, mul(dir, long * 0.38 * way));
        let arm: Vec<V> = (0..=16)
            .map(|i| {
                let u = i as f32 / 16.0;
                let mut p = lerp(near, far, u);
                p[1] += (u * PI).sin() * 0.16;
                p
            })
            .collect();
        world.tube(&arm, 6, |_| 0.022, |_| wire);
        world.ball(add(at, [0.0, 0.16, 0.0]), 0.05, wire);
        let hang = add(near, [0.0, -0.5 - 0.06 * k, 0.0]);
        world.rod(near, hang, 0.01, wire);
        // A flat shape that turns as it hangs.
        let spin = angle(time, 0.5 + 0.11 * k) * -way + k;
        let across = [spin.cos(), 0.0, spin.sin()];
        let r = 0.52 - k * 0.035;
        let colour = COLOURS[level];
        let outline = |i: usize| {
            let t = i as f32 / 40.0 * TAU;
            let (x, y) = match level % 3 {
                0 => (t.cos() * r, t.sin() * r),
                1 => (t.cos() * r * 1.25, t.sin() * r * 0.62 * (1.0 + 0.45 * t.cos())),
                _ => (t.cos().powi(3) * r * 1.3, t.sin().powi(3) * r * 1.3),
            };
            add(hang, add(mul(across, x), [0.0, y - r * 0.8, 0.0]))
        };
        let thick = mul([-across[2], 0.0, across[0]], 0.025);
        let middle = add(hang, [0.0, -r * 0.8, 0.0]);
        for i in 0..40 {
            for side in [-1.0f32, 1.0] {
                world.tri([add(middle, mul(thick, side)), add(outline(i), mul(thick, side)), add(outline(i + 1), mul(thick, side))], gloss(colour));
            }
            world.quad([add(outline(i), thick), add(outline(i + 1), thick), sub(outline(i + 1), thick), sub(outline(i), thick)], gloss(colour));
        }
        let drop = add(far, [0.0, -0.62, 0.0]);
        world.rod(far, drop, 0.01, wire);
        at = drop;
    }
    world.ball(add(at, [0.0, -0.2, 0.0]), 0.26, gloss(COLOURS[0]));
    world.finish(canvas);
}

// ---------------------------------------------------------------- pendulum wave

pub(crate) fn pendulum_wave(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    room(canvas, back, [0.06, 0.05, 0.13], [0.01, 0.01, 0.03], [0.2, 0.14, 0.34]);
    let drift = angle(time, 0.11).sin();
    let mut world = World::new(canvas, [-6.4 + drift * 0.8, 2.7, -6.8], [0.45, -0.5, 0.2], 1.52);
    world.fog = [0.03, 0.02, 0.07];
    (world.fog_from, world.fog_to) = (8.0, 22.0);
    world.floor(-2.6, 14.0, 0.8, |i, j| if (i + j) & 1 == 0 { [0.2, 0.17, 0.3] } else { [0.15, 0.13, 0.24] });
    // All come back into line every 48 seconds.
    let t = wrap(time, 48.0);
    const N: usize = 18;
    for x in [-1.0f32, 1.0] {
        world.rod([x, 2.3, -3.2], [x, 2.3, 3.4], 0.07, wood(1.0));
    }
    for z in [-3.2f32, 3.4] {
        world.rod([-1.0, 2.3, z], [1.0, 2.3, z], 0.07, wood(1.0));
        for x in [-1.0f32, 1.0] {
            world.rod([x, 2.3, z], [x * 1.25, -2.6, z], 0.08, wood(0.8));
        }
    }
    for i in 0..N {
        let z = -2.8 + i as f32 * 0.34;
        let cycles = (27 + i) as f32;
        let long = 3.9 * (27.0 / cycles).powi(2);
        let a = 0.55 * (t / 48.0 * cycles * TAU).cos();
        let bob = [a.sin() * long, 2.3 - a.cos() * long, z];
        for x in [-1.0f32, 1.0] {
            world.rod([x, 2.3, z], bob, 0.008, lit([0.6, 0.62, 0.75], 0.5));
        }
        let colour = crate::draw::rainbow(i as f32 / N as f32 * 0.85 + 0.55);
        world.ball(bob, 0.165, Mat { colour: mix(colour, [1.0; 3], 0.12), shine: 0.9, own: 0.18 });
    }
    world.finish(canvas);
}

// ---------------------------------------------------------------- potter

pub(crate) fn potters_wheel(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    room(canvas, back, [0.2, 0.13, 0.1], [0.05, 0.035, 0.03], [0.5, 0.33, 0.2]);
    let mut world = World::new(canvas, [0.0, 2.7, -8.0], [0.0, -0.05, 0.0], 2.1);
    world.floor(-2.4, 14.0, 1.0, |i, _| if i & 1 == 0 { [0.33, 0.2, 0.12] } else { [0.29, 0.17, 0.1] });
    let spin = angle(time, 3.6);
    // Radius at six heights, and how tall, for each form the clay takes.
    const FORMS: [([f32; 6], f32); 5] = [
        ([0.95, 1.15, 1.1, 0.95, 0.72, 0.35], 1.1),
        ([0.7, 1.05, 1.15, 0.8, 0.42, 0.62], 2.4),
        ([0.75, 0.55, 0.62, 0.9, 1.15, 1.35], 1.6),
        ([0.55, 1.2, 1.3, 1.05, 0.55, 0.45], 1.9),
        ([0.6, 0.5, 0.42, 0.48, 0.55, 0.85], 2.9),
    ];
    let beat = wrap(time, 35.0) / 7.0;
    let now = beat as usize % 5;
    let blend = ease((beat.fract() - 0.3) / 0.7);
    let (a, b) = (FORMS[now], FORMS[(now + 1) % 5]);
    let radii: [f32; 6] = std::array::from_fn(|i| a.0[i] + (b.0[i] - a.0[i]) * blend);
    let tall = a.1 + (b.1 - a.1) * blend;
    let base = -0.95;
    let radius = |v: f32| {
        let x = v.clamp(0.0, 1.0) * 5.0;
        let i = (x as usize).min(4);
        let p = |k: i32| radii[(i as i32 + k).clamp(0, 5) as usize];
        let t = x - i as f32;
        let (a, b, c, d) = (p(-1), p(0), p(1), p(2));
        0.5 * (2.0 * b + (c - a) * t + (2.0 * a - 5.0 * b + 4.0 * c - d) * t * t + (3.0 * (b - c) + d - a) * t * t * t)
    };
    let clay = |u: f32, v: f32, inside: bool| {
        let ring = (v * tall * 38.0).sin() * 0.025;
        let streak = noise((u * TAU - spin).cos() * 5.0 + v * 3.0, (u * TAU - spin).sin() * 5.0 + v * 22.0) - 0.5;
        let c = mul([0.78, 0.4, 0.24], 1.0 + ring + streak * 0.22 - if inside { 0.25 + (1.0 - v) * 0.4 } else { 0.0 });
        Mat { colour: c, shine: 0.45, own: 0.0 }
    };
    let wob = angle(time, 3.6);
    let at = |u: f32, v: f32, r: f32| {
        let lean = 0.012 * v * tall;
        [(u * TAU).cos() * r + wob.cos() * lean, base + v * tall, (u * TAU).sin() * r + wob.sin() * lean]
    };
    world.surface(72, 60, |u, v| at(u, v, radius(v)), |u, v| clay(u, v, false));
    world.surface(72, 30, |u, v| at(u, 1.0 - v * 0.93, (radius(1.0 - v * 0.93) - 0.12).max(0.02)), |u, v| clay(u, 1.0 - v, true));
    world.surface(72, 6, |u, v| {
        let a = v * PI;
        let r = radius(1.0) - 0.06 + 0.06 * a.cos();
        let mut p = at(u, 1.0, r);
        p[1] += 0.06 * a.sin();
        p
    }, |u, _| clay(u, 0.98, false));
    world.disc(at(0.0, 0.07, 0.0).map(|v| v), (radius(0.07) - 0.1).max(0.02), matte([0.3, 0.14, 0.09]));
    // The wheel head, with marks that show it turning.
    world.drum([0.0, base - 0.13, 0.0], 1.75, 0.12, STEEL);
    for k in 0..6 {
        let a = spin + k as f32 / 6.0 * TAU;
        world.block([a.cos() * 1.55, base - 0.005, a.sin() * 1.55], [0.09, 0.008, 0.025], -a, matte([0.2, 0.2, 0.24]));
    }
    world.drum([0.0, base - 0.45, 0.0], 0.35, 0.2, matte([0.2, 0.2, 0.24]));
    world.drum([0.0, -2.0, 0.0], 2.2, 0.4, matte([0.22, 0.35, 0.4]));
    // The wire tool that trims the side.
    let v = 0.5 + 0.34 * angle(time, 0.9).sin();
    let r = radius(v);
    let tip = [-r - 0.04, base + v * tall, -0.15];
    world.rod(tip, add(tip, [-0.55, 0.12, -0.15]), 0.03, STEEL);
    world.rod(add(tip, [-0.55, 0.12, -0.15]), add(tip, [-1.7, 0.42, -0.5]), 0.1, wood(1.2));
    for i in 0..24 {
        // Shavings flying off.
        let u = (wrap(time, 1.3) / 1.3 + hash(i, 61)).fract();
        let p = add(tip, [-u * (0.3 + hash(i, 62)), u * 0.5 - u * u * 1.8, -u * (hash(i, 63) - 0.2)]);
        world.ball(p, 0.032 * (1.0 - u), clay(0.0, v, false));
    }
    world.finish(canvas);
}

// ---------------------------------------------------------------- satellite

pub(crate) fn satellite(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|x, y| {
            let haze = (cloud(x * 5.0 + 3.0, y * 5.0) - 0.45).max(0.0) * (1.0 - (x * 0.8 + y - 0.8).abs() * 1.8).max(0.0);
            [0.004 + haze * 0.2, 0.006 + haze * 0.12, 0.02 + haze * 0.32]
        });
        stars(canvas, 420, 1.0);
    });
    let mut world = World::new(canvas, [0.0, 0.0, -9.0], [0.0, 0.0, 0.0], 2.0);
    world.light = unit([-0.75, 0.45, -0.5]);
    let spin = angle(time, 0.05);
    let drift = angle(time, 0.07);
    // The planet below, large and off to one side.
    let centre = [3.8, -9.4, 9.0];
    const R: f32 = 9.6;
    let dir = |u: f32, v: f32| {
        let (a, b) = (u * TAU, (v - 0.5) * PI);
        [b.cos() * a.cos(), b.sin(), b.cos() * a.sin()]
    };
    // Its axis is tipped so that the near side passes by.
    let tipped = |u: f32, v: f32| roll(dir(u, v), 1.2);
    let eye = world.eye;
    world.surface(240, 140, |u, v| add(centre, mul(tipped(u, v), R)), |u, v| {
        let n = tipped(u, v);
        if dot(n, sub(eye, add(centre, mul(n, R)))) < -1.5 {
            return matte([0.02, 0.05, 0.12]);
        }
        let p = dir((u + spin / TAU).fract(), v);
        let lumps = |p: V, k: f32| {
            (cloud(p[0] * k + 11.0, p[1] * k + 3.0) + cloud(p[1] * k + 29.0, p[2] * k + 17.0) + cloud(p[2] * k + 47.0, p[0] * k + 5.0)) / 3.0
        };
        let land = 0.5 + (lumps(p, 3.4) - 0.5) * 1.7;
        let q = dir((u + spin * 1.4 / TAU).fract(), v);
        let white = ((lumps([q[0], q[1] * 1.8, q[2]], 4.6) - 0.54) * 5.0).clamp(0.0, 0.9);
        let ground = if land > 0.54 {
            mix([0.1, 0.4, 0.17], [0.66, 0.52, 0.3], (land - 0.54) * 7.0)
        } else {
            mix([0.02, 0.1, 0.34], [0.04, 0.34, 0.62], (land - 0.4) * 7.0)
        };
        Mat { colour: mix(ground, [0.97, 0.98, 1.0], white), shine: 0.12, own: 0.05 }
    });
    // Its air, a thin blue ring of light round the edge.
    let air = world.spot(centre).map(|s| {
        let far = dot(sub(centre, world.eye), sub(centre, world.eye)).sqrt();
        (s.0, s.1, s.2 * R / (1.0 - (R / far).powi(2)).max(0.05).sqrt())
    });
    // The craft.
    let turn = 0.6 + drift.sin() * 0.55;
    let tip = 0.28 + angle(time, 0.11).sin() * 0.18;
    let pos = [-1.0 + drift.cos() * 0.3, 0.45 + angle(time, 0.23).sin() * 0.18, 0.4];
    let put = |p: V| add(pos, yaw(roll(p, tip), turn));
    let way = |p: V| yaw(roll(p, tip), turn);
    let gold = Mat { colour: [0.95, 0.68, 0.2], shine: 0.95, own: 0.08 };
    world.solid(pos, way([0.5, 0.0, 0.0]), way([0.0, 0.6, 0.0]), way([0.0, 0.0, 0.5]), gold);
    for y in [-0.62f32, 0.62] {
        world.solid(put([0.0, y, 0.0]), way([0.54, 0.0, 0.0]), way([0.0, 0.05, 0.0]), way([0.0, 0.0, 0.54]), STEEL);
    }
    let face = angle(time, 0.3).sin() * 0.7 - 0.5;
    for side in [-1.0f32, 1.0] {
        world.rod(put([side * 0.5, 0.0, 0.0]), put([side * 1.0, 0.0, 0.0]), 0.06, STEEL);
        let (s, c) = face.sin_cos();
        let v = [0.0, c, s];
        let out = [0.0, -s, c];
        for i in 0..6 {
            for j in 0..4 {
                let cx = side * (1.2 + i as f32 * 0.4);
                let cy = (j as f32 - 1.5) * 0.34;
                let middle = add([cx, 0.0, 0.0], mul(v, cy));
                let cell = |a: f32, b: f32, d: f32| put(add(add(middle, mul(out, d)), add([a, 0.0, 0.0], mul(v, b))));
                let shade = 0.85 + 0.3 * hash(i + if side > 0.0 { 9 } else { 0 }, j);
                for d in [-0.012f32, 0.012] {
                    world.quad([cell(-0.185, -0.155, d), cell(0.185, -0.155, d), cell(0.185, 0.155, d), cell(-0.185, 0.155, d)], Mat { colour: mul([0.12, 0.24, 0.72], shade), shine: 0.9, own: 0.12 });
                }
            }
        }
        for b in [-0.69f32, 0.0, 0.69] {
            world.rod(put(add([side * 0.99, 0.0, 0.0], mul(v, b))), put(add([side * 3.4, 0.0, 0.0], mul(v, b))), 0.022, STEEL);
        }
    }
    // A dish on a short mast, facing the planet.
    world.rod(put([0.0, -0.65, 0.0]), put([0.0, -0.95, -0.2]), 0.05, STEEL);
    world.surface(40, 8, |u, v| put([(u * TAU).cos() * v * 0.55, -1.2 + v * v * 0.28, -0.3 + (u * TAU).sin() * v * 0.55]), |_, v| gloss(if v > 0.93 { [0.95, 0.7, 0.3] } else { [0.88, 0.9, 0.95] }));
    world.rod(put([0.0, -1.2, -0.3]), put([0.0, -0.82, -0.3]), 0.02, STEEL);
    world.rod(put([0.2, 0.65, 0.2]), put([0.45, 1.5, 0.3]), 0.018, STEEL);
    let lamp = world.spot(put([0.45, 1.5, 0.3]));
    world.finish(canvas);
    if let Some((x, y, r)) = air {
        let (w, h) = (canvas.width as i32, canvas.height as i32);
        for py in ((y - r * 1.07) as i32).max(0)..h {
            for px in ((x - r * 1.07) as i32).max(0)..((x + r * 1.07) as i32).min(w) {
                let out = (px as f32 - x).hypot(py as f32 - y) / r;
                let glow = if out > 1.0 { (1.0 - (out - 1.0) / 0.05).max(0.0).powi(2) * 0.8 } else { (1.0 - (1.0 - out) / 0.05).max(0.0).powi(2) * 0.55 };
                if glow > 0.0 {
                    canvas.blend(px, py, [0.35, 0.65, 1.0], glow);
                }
            }
        }
    }
    if let Some((x, y, unit, _)) = lamp {
        let on = if wrap(time, 1.6) < 0.25 { 1.0 } else { 0.15 };
        canvas.glow(x, y, unit * 0.35, [1.0, 0.25, 0.2], on);
    }
}

// ---------------------------------------------------------------- jelly

pub(crate) fn jelly_cube(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    room(canvas, back, [0.99, 0.79, 0.7], [0.86, 0.55, 0.55], [1.0, 0.9, 0.8]);
    let orbit = angle(time, 0.21);
    let mut world = World::new(canvas, [orbit.sin() * 2.6, 3.2, -8.2], [0.0, 0.05, 0.0], 2.05);
    world.fog = [0.92, 0.65, 0.6];
    (world.fog_from, world.fog_to) = (11.0, 24.0);
    world.floor(-1.45, 16.0, 0.9, |i, j| if (i + j) & 1 == 0 { [0.95, 0.9, 0.86] } else { [0.42, 0.72, 0.72] });
    world.drum([0.0, -1.34, 0.0], 2.3, 0.07, gloss([0.93, 0.95, 0.98]));
    // A hop every three seconds, then a wobble that dies away.
    let hop = wrap(time, 9.0);
    let which = (hop / 3.0) as i32;
    let t = hop % 3.0;
    const AIR: f32 = 0.9;
    let high = if t < AIR { 4.0 * 1.3 * (t / AIR) * (1.0 - t / AIR) } else { 0.0 };
    let since = (t - AIR).max(0.0);
    let wobble = if t < AIR { 0.1 * (t / AIR * PI).sin() } else { -0.34 * (-since * 2.3).exp() * (since * 13.0).cos() * ease((3.0 - t) * 3.0) };
    let shear = if t < AIR { 0.0 } else { 0.22 * (-since * 1.7).exp() * (since * 10.0).sin() * ease((3.0 - t) * 3.0) };
    let turn = which as f32 * TAU / 6.0 + ease(t / AIR) * TAU / 6.0 + 0.5;
    const COLOURS: [Rgb; 3] = [[0.93, 0.1, 0.27], [0.36, 0.77, 0.12], [1.0, 0.55, 0.03]];
    let colour = COLOURS[which as usize % 3];
    let (tall, wide) = (1.0 + wobble, 1.0 - wobble * 0.55);
    let deform = |p: V| {
        let y = (p[1] + 0.9) * tall;
        let k = y / 1.8;
        let bulge = 1.0 + 0.09 * (k.clamp(0.0, 1.0) * PI).sin() * (-wobble).max(0.0) * 3.0;
        let q = [p[0] * wide * bulge + shear * k * k, y, p[2] * wide * bulge + shear * 0.5 * k * k];
        add(yaw(q, turn), [0.0, -1.26 + high, 0.0])
    };
    // A cube with rounded edges, face by face.
    for face in 0..6 {
        let point = |u: f32, v: f32| {
            let (a, b) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
            let s = if face % 2 == 0 { 1.0 } else { -1.0 };
            let p = match face / 2 {
                0 => [s, a, b],
                1 => [a, s, b],
                _ => [a, b, s],
            };
            // Finer steps near the edges, where it curves.
            let p = p.map(|c: f32| (c * PI / 2.0).sin() * 0.45 + c * 0.55).map(|c| c * 0.9);
            let core = p.map(|c| c.clamp(-0.55, 0.55));
            add(core, mul(unit(sub(p, core)), 0.35))
        };
        world.surface(28, 28, |u, v| deform(point(u, v)), |u, v| {
            let p = point(u, v);
            // Light gathers low down, as it does inside jelly.
            let inner = (1.0 - (p[1] + 0.9) / 1.8) * 0.5;
            Mat { colour: mix(colour, mix(colour, [1.0, 0.95, 0.6], 0.6), inner), shine: 0.95, own: 0.15 + inner * 0.4 }
        });
    }
    // A cherry that rides on top.
    let lift = if t >= AIR { (0.45 * (-since * 1.5).exp() * (since * 6.0).sin()).max(0.0) } else { 0.0 };
    let top = add(deform([0.0, 0.9, 0.0]), [0.0, 0.26 + lift, 0.0]);
    world.ball(top, 0.3, gloss([0.75, 0.02, 0.1]));
    let stem: Vec<V> = (0..=10).map(|i| {
        let u = i as f32 / 10.0;
        add(top, [u * u * 0.4 + shear * u, 0.24 + u * 0.5, 0.0])
    }).collect();
    world.tube(&stem, 6, |_| 0.028, |_| matte([0.3, 0.45, 0.1]));
    world.finish(canvas);
}

// ---------------------------------------------------------------- paper cranes

pub(crate) fn origami_cranes(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|x, y| {
            let sky = mix([0.13, 0.2, 0.42], [0.98, 0.72, 0.6], y * 1.25);
            let sun = (1.0 - ((x - 0.72) * 1.78).hypot(y - 0.56) / 0.16).clamp(0.0, 1.0);
            let mut c = mix(sky, [1.0, 0.93, 0.78], (sun * 12.0).min(1.0));
            for k in 0..3 {
                let k = k as f32;
                let ridge = 0.66 + k * 0.1 + (cloud(x * (4.0 + k) + k * 9.0, k) - 0.5) * 0.3;
                if y > ridge {
                    let far = [[0.55, 0.38, 0.55], [0.36, 0.25, 0.46], [0.17, 0.14, 0.32]][k as usize];
                    c = mix(far, [0.9, 0.65, 0.65], (1.0 - (y - ridge) * 7.0) * 0.35);
                }
            }
            c
        });
    });
    let mut world = World::new(canvas, [0.0, 2.8, -10.0], [0.0, 0.35, 0.0], 1.85);
    world.light = unit([0.45, 0.65, -0.5]);
    world.fog = [0.82, 0.6, 0.65];
    (world.fog_from, world.fog_to) = (10.0, 30.0);
    const PAPER: [Rgb; 7] = [[0.95, 0.18, 0.2], [0.98, 0.96, 0.9], [1.0, 0.68, 0.12], [0.2, 0.62, 0.78], [0.97, 0.96, 0.92], [0.92, 0.38, 0.55], [0.45, 0.7, 0.3]];
    for i in 0..7 {
        // Each crosses from the left, climbing and dipping.
        let depth = [0.0, 3.6, -1.2, 6.5, 1.4, 4.8, -1.8][i as usize];
        let span = 12.4 + depth * 1.1;
        let across = (wrap(time, 34.0) / 34.0 * 2.0 + i as f32 * 3.0 / 7.0 + 0.08).fract();
        let x = (across - 0.5) * span;
        let y = [0.2, 1.7, -0.9, 1.0, 1.5, -0.4, 0.9][i as usize] + (angle(time, 0.9) + i as f32 * 2.0).sin() * 0.25;
        let flap = (angle(time, 4.4) + i as f32 * 2.3).sin();
        let climb = (angle(time, 0.9) + i as f32 * 2.0).cos() * 0.13;
        let turn = -0.42 + (angle(time, 0.5) + i as f32).sin() * 0.15;
        let big = 1.05;
        let put = |p: V| add([x, y - flap * 0.1, depth], mul(yaw(roll(p, climb), turn), big));
        let paper = PAPER[i as usize % 7];
        let m = |k: f32| Mat { colour: mul(paper, k), shine: 0.08, own: 0.28 };
        let front = put([0.45, 0.0, 0.0]);
        let rear = put([-0.45, 0.0, 0.0]);
        let belly = put([0.0, -0.32, 0.0]);
        for side in [-1.0f32, 1.0] {
            let flank = put([0.0, 0.02, side * 0.18]);
            world.tri([front, flank, belly], m(0.92));
            world.tri([rear, belly, flank], m(0.8));
            world.tri([front, rear, flank], m(1.0));
            // The wing, creased along the middle.
            let lift = flap * 0.55 + 0.22;
            let tip = put([-0.55, lift.sin() * 1.75, side * (0.18 + lift.cos() * 1.75)]);
            let crease = put([0.02, 0.02 + (lift * 1.3).sin() * 0.8, side * (0.18 + (lift * 1.3).cos() * 0.8)]);
            world.tri([put([0.55, 0.0, side * 0.1]), tip, crease], m(if side < 0.0 { 1.12 } else { 0.9 }));
            world.tri([put([-0.55, 0.0, side * 0.1]), crease, tip], m(if side < 0.0 { 0.88 } else { 0.7 }));
        }
        // Neck, head and tail are narrow folds.
        let neck = put([1.12, 0.6, 0.0]);
        world.tri([front, neck, put([0.18, -0.16, 0.0])], m(0.97));
        world.tri([neck, put([1.45, 0.4, 0.0]), put([1.04, 0.45, 0.0])], m(0.82));
        world.tri([rear, put([-1.3, 0.75, 0.0]), put([-0.18, -0.16, 0.0])], m(0.9));
    }
    world.finish(canvas);
    // Petals carried on the same wind.
    let (w, h) = size(canvas);
    for i in 0..45 {
        let u = (wrap(time, 20.0) / 20.0 * (1.0 + (i % 3) as f32) + hash(i, 77)).fract();
        let y = hash(i, 78) * h + (angle(time, 1.0) + i as f32).sin() * h * 0.03;
        canvas.ellipse(u * (w + 20.0) - 10.0, y, h * 0.008, h * 0.004, [1.0, 0.82, 0.84], 0.8);
    }
}

// ---------------------------------------------------------------- chess

/// A turned piece: its outline as (radius, height) from the foot up.
fn turned_piece(world: &mut World, at: V, shape: &[(f32, f32)], m: Mat) {
    for pair in shape.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        world.surface(22, 1, |u, v| {
            let r = a.0 + (b.0 - a.0) * v;
            add(at, [(u * TAU).cos() * r, a.1 + (b.1 - a.1) * v, (u * TAU).sin() * r])
        }, |_, _| m);
    }
}

fn chessman(world: &mut World, kind: u8, at: V, white: bool) {
    let m = gloss(if white { [0.94, 0.85, 0.66] } else { [0.23, 0.12, 0.11] });
    let foot = [(0.34, 0.0), (0.34, 0.1), (0.24, 0.17)];
    let body = |world: &mut World, rest: &[(f32, f32)]| {
        let mut shape = foot.to_vec();
        shape.extend_from_slice(rest);
        turned_piece(world, at, &shape, m);
    };
    match kind {
        b'p' => {
            body(world, &[(0.11, 0.45), (0.2, 0.5), (0.08, 0.55)]);
            world.ball(add(at, [0.0, 0.65, 0.0]), 0.16, m);
        }
        b'r' => body(world, &[(0.18, 0.62), (0.27, 0.66), (0.27, 0.86), (0.18, 0.86), (0.17, 0.78), (0.0, 0.78)]),
        b'b' => {
            body(world, &[(0.1, 0.66), (0.22, 0.72), (0.1, 0.76), (0.18, 0.92), (0.13, 1.08), (0.0, 1.17)]);
            world.ball(add(at, [0.0, 1.2, 0.0]), 0.055, m);
        }
        b'q' => {
            body(world, &[(0.11, 0.9), (0.24, 0.96), (0.13, 1.0), (0.24, 1.24), (0.1, 1.2), (0.0, 1.3)]);
            world.ball(add(at, [0.0, 1.34, 0.0]), 0.08, m);
        }
        b'k' => {
            body(world, &[(0.13, 0.95), (0.25, 1.02), (0.14, 1.06), (0.21, 1.3), (0.0, 1.34)]);
            world.block(add(at, [0.0, 1.48, 0.0]), [0.035, 0.16, 0.035], 0.0, m);
            world.block(add(at, [0.0, 1.5, 0.0]), [0.11, 0.035, 0.035], 0.0, m);
        }
        _ => {
            body(world, &[(0.2, 0.26), (0.0, 0.28)]);
            // The horse's head, facing the other side.
            let way = if white { 1.0 } else { -1.0 };
            let neck: Vec<V> = [(-0.04, 0.2), (-0.14, 0.46), (-0.11, 0.72), (0.04, 0.86), (0.22, 0.76), (0.33, 0.66)].iter().map(|&(z, y)| add(at, [0.0, y, z * way])).collect();
            world.tube(&neck, 12, |i| [0.21, 0.17, 0.15, 0.15, 0.11, 0.085][i], |_| m);
            for x in [-0.08f32, 0.08] {
                world.tube(&[add(at, [x, 0.9, 0.0]), add(at, [x * 1.3, 1.1, -0.04 * way])], 8, |i| if i == 0 { 0.06 } else { 0.005 }, |_| m);
            }
        }
    }
}

pub(crate) fn chess_opening(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    room(canvas, back, [0.07, 0.1, 0.11], [0.01, 0.015, 0.02], [0.18, 0.28, 0.27]);
    let orbit = angle(time, 0.09).sin() * 1.1 + 0.75;
    let mut world = World::new(canvas, [orbit.sin() * 9.6, 6.6, -orbit.cos() * 9.6], [0.0, -0.45, 0.0], 1.8);
    world.light = unit([(orbit - 0.5).sin(), 1.1, -(orbit - 0.5).cos()]);
    // The squares take the shadows of the pieces.
    world.floor(-0.001, 4.0, 1.0, |i, j| if (i + j) & 1 == 0 { [0.36, 0.2, 0.12] } else { [0.9, 0.76, 0.52] });
    world.casting = false;
    for (c, half) in [([0.0, -0.21, 4.2], [4.4, 0.2, 0.2]), ([0.0, -0.21, -4.2], [4.4, 0.2, 0.2]), ([4.2, -0.21, 0.0], [0.2, 0.2, 4.0]), ([-4.2, -0.21, 0.0], [0.2, 0.2, 4.0])] {
        world.block(c, half, 0.0, wood(0.65));
    }
    world.casting = true;
    let mut board = [(0u8, false); 64];
    for (x, &kind) in b"rnbqkbnr".iter().enumerate() {
        board[x] = (kind, true);
        board[8 + x] = (b'p', true);
        board[48 + x] = (b'p', false);
        board[56 + x] = (kind, false);
    }
    // A well-worn opening: from and to, as file and rank.
    const MOVES: [&[u8; 4]; 14] = [b"e2e4", b"e7e5", b"g1f3", b"b8c6", b"f1b5", b"a7a6", b"b5a4", b"g8f6", b"e1g1", b"f8e7", b"f1e1", b"b7b5", b"a4b3", b"d7d6"];
    let beat = wrap(time, (MOVES.len() as f64 + 2.0) * 1.7) / 1.7;
    let done = (beat as usize).min(MOVES.len());
    let square = |a: u8, b: u8| (b - b'1') as usize * 8 + (a - b'a') as usize;
    let place = |s: usize| [(s % 8) as f32 - 3.5, 0.0, (s / 8) as f32 - 3.5];
    for mv in &MOVES[..done] {
        let (from, to) = (square(mv[0], mv[1]), square(mv[2], mv[3]));
        board[to] = std::mem::take(&mut board[from]);
        if mv == &b"e1g1" {
            board[square(b'f', b'1')] = std::mem::take(&mut board[square(b'h', b'1')]);
        }
    }
    let moving = MOVES.get(done).map(|mv| (square(mv[0], mv[1]), square(mv[2], mv[3]), ease(beat.fract() * 1.8 - 0.4)));
    for s in 0..64 {
        let (kind, white) = board[s];
        if kind == 0 {
            continue;
        }
        let mut p = place(s);
        if let Some((from, to, k)) = moving {
            if s == from {
                p = lerp(place(from), place(to), k);
                p[1] += (k * PI).sin() * if kind == b'n' { 1.5 } else { 0.55 };
            }
        }
        chessman(&mut world, kind, p, white);
    }
    if let Some((from, to, k)) = moving {
        for s in [from, to] {
            let p = place(s);
            let glow = lit(mix([0.3, 0.6, 0.4], [0.45, 1.0, 0.75], (k * PI).sin()), 0.9);
            for (dx, dz, hx, hz) in [(0.0, 0.46, 0.5, 0.04), (0.0, -0.46, 0.5, 0.04), (0.46, 0.0, 0.04, 0.42), (-0.46, 0.0, 0.04, 0.42)] {
                world.block([p[0] + dx, 0.006, p[2] + dz], [hx, 0.006, hz], 0.0, glow);
            }
        }
    }
    world.finish(canvas);
}

// ---------------------------------------------------------------- xylophone

pub(crate) fn xylophone(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    room(canvas, back, [0.1, 0.12, 0.3], [0.03, 0.03, 0.09], [0.32, 0.3, 0.6]);
    let drift = angle(time, 0.17).sin();
    let mut world = World::new(canvas, [drift * 3.0, 5.2, -8.2], [0.0, 0.15, 0.1], 1.95);
    world.floor(-1.1, 14.0, 0.8, |i, j| if (i + j) & 1 == 0 { [0.2, 0.2, 0.4] } else { [0.17, 0.17, 0.35] });
    const BARS: usize = 10;
    let x_of = |i: usize| (i as f32 - 4.5) * 0.68;
    // Three mallet balls, each with its own tune, two strikes a second.
    const TUNES: [[usize; 8]; 3] = [[0, 2, 1, 3, 2, 1, 3, 1], [4, 6, 5, 3, 4, 5, 6, 5], [7, 9, 8, 7, 9, 7, 8, 9]];
    let beat = wrap(time, 4.0 * 3.0) * 2.0;
    let mut struck = [0.0f32; BARS];
    let mut balls = [([0.0f32; 3], 0.0f32); 3];
    for (n, tune) in TUNES.iter().enumerate() {
        let at = beat + n as f32 / 3.0;
        let step = at as usize % 8;
        let t = at.fract();
        let (from, to) = (tune[step], tune[(step + 1) % 8]);
        // How long since this bar rang.
        let ring = (-t * 5.0).exp();
        struck[from] = struck[from].max(ring);
        let x = x_of(from) + (x_of(to) - x_of(from)) * t;
        let y = 0.26 + 4.0 * (1.5 + 0.12 * (to.abs_diff(from)) as f32) * t * (1.0 - t);
        balls[n] = ([x, y, (n as f32 - 1.0) * 0.5], ring);
    }
    for i in 0..BARS {
        let long = 2.1 - i as f32 * 0.11;
        let colour = crate::draw::rainbow(i as f32 / 11.0);
        let y = -0.1 * struck[i] * (struck[i] * 20.0).cos().abs();
        let m = Mat { colour: mix(colour, [1.0; 3], struck[i] * 0.45), shine: 0.85, own: 0.08 + struck[i] * 0.5 };
        world.block([x_of(i), y, 0.0], [0.28, 0.1, long - 0.08], 0.0, m);
        for end in [-1.0f32, 1.0] {
            world.block([x_of(i), y, end * (long - 0.04)], [0.25, 0.09, 0.04], 0.0, m);
            world.ball([x_of(i), y + 0.11, end * (long - 0.4)], 0.085, STEEL);
        }
    }
    for side in [-1.0f32, 1.0] {
        let z = |i: f32| side * (2.1 - i * 0.11 - 0.4);
        world.rod([x_of(0) - 0.6, -0.27, z(-0.9)], [x_of(9) + 0.6, -0.27, z(9.9)], 0.16, wood(1.0));
        for x in [x_of(0) - 0.3, x_of(9) + 0.3] {
            let i = if x < 0.0 { -0.4 } else { 9.4 };
            world.rod([x, -0.27, z(i)], [x, -1.1, z(i) * 1.15], 0.1, wood(0.75));
        }
    }
    const BALL: [Rgb; 3] = [[0.97, 0.97, 1.0], [1.0, 0.82, 0.3], [0.5, 0.95, 1.0]];
    let mut rings = Vec::new();
    for (n, &(p, ring)) in balls.iter().enumerate() {
        world.ball(p, 0.23, Mat { colour: BALL[n], shine: 0.95, own: 0.25 });
        if let Some(s) = world.spot(p) {
            rings.push((s, BALL[n], ring));
        }
    }
    world.finish(canvas);
    for ((x, y, unit, _), colour, ring) in rings {
        canvas.glow(x, y, unit * (0.7 + ring), colour, 0.3 + ring * 0.3);
    }
}

// ---------------------------------------------------------------- lanterns

pub(crate) fn lantern_rise(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    const SHORE: f32 = 0.72;
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|x, y| {
            let ridge = SHORE - 0.04 - cloud(x * 7.0, 3.0) * 0.14 * (0.35 + (x - 0.5).abs() * 1.6);
            if y > SHORE {
                mix([0.11, 0.09, 0.2], [0.01, 0.015, 0.05], (y - SHORE) / (1.0 - SHORE))
            } else if y > ridge {
                [0.025, 0.02, 0.06]
            } else {
                mix([0.015, 0.02, 0.08], [0.2, 0.11, 0.25], (y / SHORE).powi(2))
            }
        });
        stars(canvas, 220, 0.5);
    });
    let (w, h) = size(canvas);
    let mut world = World::new(canvas, [0.0, 0.0, -10.0], [0.0, 0.0, 0.0], 1.8);
    let mut glows = Vec::new();
    for i in 0..34 {
        let depth = hash(i, 91) * hash(i, 92) * 22.0 - 3.0;
        let far = 1.0 + (depth + 3.0) / 13.0;
        let u = (wrap(time, 70.0) / 70.0 * (2.0 + (i % 2) as f32) + i as f32 * 0.618_034).fract();
        let y = -3.0 * far + u * 8.6 * far;
        let x = (hash(i, 93) - 0.5) * 13.0 * far + (angle(time, 0.4) + i as f32).sin() * 0.35;
        let lean = (angle(time, 0.9) + i as f32 * 2.0).sin() * 0.09;
        let turn = angle(time, 0.3) + i as f32;
        let big = 0.55;
        let put = |p: V| add([x, y, depth], mul(roll(p, lean), big));
        let dim = (1.0 - depth.max(0.0) / 30.0) * (0.9 + 0.1 * (angle(time, 7.0) + i as f32 * 5.0).sin());
        world.surface(24, 12, |a, v| {
            // Narrow at the mouth, full at the shoulders.
            let r = if v > 0.8 { 0.6 * (1.0 - ((v - 0.8) / 0.2).powi(2)).max(0.0).sqrt() } else { 0.36 + 0.24 * (v / 0.8 * PI / 2.0).sin() };
            let a = a * TAU + turn;
            put([a.cos() * r, -0.75 + v * 1.5, a.sin() * r])
        }, |a, v| {
            let rib = if (a * 24.0).round() as i32 % 6 == 0 { 0.82 } else { 1.0 };
            let face = 1.0 - ((a * TAU + turn).sin() + 1.0) * 0.12;
            let colour = mix([1.0, 0.88, 0.45], [0.92, 0.28, 0.1], v * 1.05);
            lit(mul(colour, rib * face * dim), 0.95)
        });
        world.tube(&(0..=16).map(|k| {
            let a = k as f32 / 16.0 * TAU;
            put([a.cos() * 0.37, -0.76, a.sin() * 0.37])
        }).collect::<Vec<_>>(), 6, |_| 0.025, |_| wood(0.6));
        if let Some((sx, sy, unit, _)) = world.spot([x, y, depth]) {
            glows.push((sx, sy, unit * big, dim, depth));
        }
    }
    world.finish(canvas);
    let shore = h * SHORE;
    for (x, y, unit, dim, _) in glows {
        canvas.glow(x, y - unit * 0.1, unit * 1.9, [1.0, 0.52, 0.18], 0.34 * dim);
        canvas.glow(x, y + unit * 0.55, unit * 0.45, [1.0, 0.92, 0.6], 0.85 * dim);
        // Its light lying broken on the water.
        let mirror = shore + (shore - y).max(0.0) * 0.4;
        let strength = 0.55 * dim * (1.0 - (shore - y) / h).clamp(0.2, 1.0);
        for k in -5..=5 {
            let row = mirror + k as f32 * unit * 0.17;
            if row > shore && row < h {
                let shift = (angle(time, 2.0) + row * 0.21).sin() * unit * 0.22;
                let half = unit * 0.55 * (1.0 - (k as f32 / 6.0).abs());
                canvas.rect(x + shift - half, row, half * 2.0, (h / 270.0).max(1.0), [1.0, 0.55, 0.22], strength);
            }
        }
    }
    for i in 0..60 {
        let y = shore + 3.0 + hash(i, 95).powi(2) * (h - shore);
        let x = hash(i, 96) * w + (angle(time, 0.6) + i as f32).sin() * 14.0;
        canvas.rect(x, y, 6.0 + hash(i, 97) * 24.0, 1.0, [0.45, 0.42, 0.7], 0.25);
    }
}

// ---------------------------------------------------------------- black hole

/// Where the ray of one pixel crosses the disc, nearest first, and the way it
/// leaves. A radius of 0 means no crossing.
#[derive(Clone, Copy, Default)]
struct Ray {
    hits: [(f32, f32); 2],
    escape: Option<V>,
    calm: f32,
}

thread_local! {
    static LENS: RefCell<(u32, u32, Vec<Ray>)> = RefCell::default();
}

const INNER: f32 = 2.6;
const OUTER: f32 = 9.0;

/// Follows light back from the eye as gravity bends it.
fn trace(mut p: V, mut d: V) -> Ray {
    let turning = cross(p, d);
    let h2 = dot(turning, turning);
    let mut ray = Ray::default();
    let mut found = 0;
    for _ in 0..260 {
        let r2 = dot(p, p);
        let r = r2.sqrt();
        if r < 1.02 {
            return ray;
        }
        if r > 30.0 && dot(p, d) > 0.0 {
            break;
        }
        let step = (r * 0.09).max(0.04);
        d = add(d, mul(p, -1.5 * h2 / (r2 * r2 * r) * step));
        let next = add(p, mul(d, step));
        if p[1] * next[1] < 0.0 && found < 2 {
            let q = lerp(p, next, p[1] / (p[1] - next[1]));
            let out = q[0].hypot(q[2]);
            if (INNER..OUTER).contains(&out) {
                ray.hits[found] = (out, q[2].atan2(q[0]));
                found += 1;
            }
        }
        p = next;
    }
    ray.escape = Some(unit(d));
    // Stars seen close past the hole are squeezed too small to draw.
    ray.calm = ((h2.sqrt() - 4.0) / 3.0).clamp(0.0, 1.0);
    ray
}

pub(crate) fn black_hole(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let (w, h) = (canvas.width, canvas.height);
    LENS.with_borrow_mut(|(lw, lh, rays)| {
        if (*lw, *lh) != (w, h) {
            (*lw, *lh) = (w, h);
            let eye: V = [0.0, 2.7, -17.0];
            let ahead = unit(mul(eye, -1.0));
            let right = unit(cross([0.0, 1.0, 0.0], ahead));
            let up = cross(ahead, right);
            let focal = 1.45 * (h as f32).min(w as f32 * 0.6);
            *rays = (0..w * h)
                .map(|i| {
                    let x = (i % w) as f32 + 0.5 - w as f32 / 2.0;
                    let y = h as f32 / 2.0 - (i / w) as f32 - 0.5;
                    // Tipped a little, so the disc runs aslant.
                    let (x, y) = (x * 0.985 + y * 0.17, y * 0.985 - x * 0.17);
                    trace(eye, unit(add(mul(ahead, focal), add(mul(right, x), mul(up, y)))))
                })
                .collect();
        }
        let flow = wrap(time, 240.0);
        let drift = angle(time, 0.01);
        for (pixel, ray) in canvas.pixels.as_chunks_mut::<4>().0.iter_mut().zip(rays.iter()) {
            let mut light = [0.0f32; 3];
            let mut clear = 1.0;
            for &(r, a) in &ray.hits {
                if r == 0.0 {
                    break;
                }
                // Streaks that wind round faster near the middle.
                // Two layers take turns, so that the winding never grows too fine.
                let speed = 9.0 / r.powf(1.5);
                let layer = |shift: f32| {
                    let age = (flow + shift) % 8.0;
                    let (s, c) = (a + age * speed + shift).sin_cos();
                    let value = noise(r * 1.7 + c * 1.3 + shift, s * 3.0 + r * 0.4) * 0.65 + noise(r * 3.6 + s * 2.0, c * 5.0 + shift) * 0.35;
                    (value - 0.5) * (age / 8.0 * PI).sin()
                };
                let streak = (0.5 + (layer(0.0) + layer(4.0)) * 1.25).clamp(0.0, 1.0);
                let heat = ((OUTER - r) / (OUTER - INNER)).clamp(0.0, 1.0);
                let edge = ((r - INNER) / 0.35).min(1.0) * (heat * 2.4).min(1.0);
                // The side coming towards us is brighter.
                let beam = 1.0 - 0.55 * a.cos() * (INNER / r).sqrt();
                let glow = edge * (0.25 + 1.5 * streak * streak) * (0.35 + 1.5 * heat * heat) * beam;
                let tint = mix(mix([0.7, 0.14, 0.03], [1.0, 0.52, 0.12], heat * 2.0), [1.0, 0.95, 0.85], heat * 1.8 - 0.9);
                for k in 0..3 {
                    light[k] += tint[k] * glow * clear;
                }
                clear *= 1.0 - (edge * (0.55 + 0.4 * streak)).min(0.95);
            }
            if let Some(d) = ray.escape {
                let u = (d[2].atan2(d[0]) + drift) * 90.0;
                let v = d[1].clamp(-1.0, 1.0).asin() * 90.0;
                let (cu, cv) = (u.floor(), v.floor());
                let seed = hash(cu as i32, cv as i32);
                if seed > 0.965 {
                    let off = (u - cu - 0.5).hypot(v - cv - 0.5);
                    let star = (1.0 - off * 2.0).max(0.0) * (seed - 0.965) * 36.0 * ray.calm;
                    light = light.map(|c| c + star * clear);
                }
                let haze = (noise(d[0] * 4.0 + 7.0, d[1] * 9.0 + d[2] * 3.0) - 0.45).max(0.0) * 0.22 * clear;
                light = [light[0] + haze * 0.45, light[1] + haze * 0.3, light[2] + haze];
            }
            // Bright parts roll off instead of clipping.
            for k in 0..3 {
                pixel[k] = ((1.0 - (-light[k] * 1.5).exp()) * 255.0) as u8;
            }
            pixel[3] = 255;
        }
    });
}
