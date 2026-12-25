//! Smoothly shaded solids and soft light.

use crate::anim::size;
use crate::art::{mix, Backdrop};
use crate::draw::Rgb;
use crate::Canvas;
use std::cell::RefCell;
use std::f32::consts::{PI, TAU};

type P3 = [f32; 3];

/// A soft cycle of colours; `shift` picks which part of the wheel is favoured.
fn palette(t: f32, shift: P3) -> Rgb {
    shift.map(|s| 0.56 + 0.42 * (TAU * (t + s)).cos())
}

const OPAL: P3 = [0.0, 0.67, 0.33];
const DUSK: P3 = [0.05, 0.8, 0.55];

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A dark backdrop with a pool of colour in the middle.
fn studio(canvas: &mut Canvas, back: &mut Backdrop, tint: Rgb) {
    back.lay(canvas, 1, |canvas| {
        let aspect = canvas.width as f32 / canvas.height as f32;
        canvas.paint(|x, y| {
            let far = ((x - 0.5) * aspect).hypot(y - 0.48);
            let light = (1.0 - far / 0.95).max(0.0).powi(2);
            // A little grain stops the fade showing bands.
            let grain = (crate::hash((x * 4096.0) as i32, (y * 4096.0) as i32) - 0.5) / 255.0;
            mix([0.008, 0.01, 0.025], tint, light).map(|v| v + grain)
        });
    });
}

/// Turns a point about the upright axis and then tips it towards the viewer.
fn turn(p: P3, yaw: f32, pitch: f32) -> P3 {
    let (s, c) = yaw.sin_cos();
    let (x, z) = (p[0] * c - p[2] * s, p[0] * s + p[2] * c);
    let (s, c) = pitch.sin_cos();
    [x, p[1] * c - z * s, p[1] * s + z * c]
}

/// Where a point falls on the screen, and how much it is magnified.
fn project(canvas: &Canvas, p: P3, scale: f32) -> (f32, f32, f32) {
    let (w, h) = size(canvas);
    let near = 5.0 / (5.0 - p[2].min(3.5));
    let unit = w.min(h) * scale;
    (w / 2.0 + p[0] * near * unit, h / 2.0 - p[1] * near * unit, near)
}

#[derive(Clone, Copy)]
struct Vertex {
    x: f32,
    y: f32,
    z: f32,
    colour: Rgb,
}

#[derive(Default)]
struct Samples {
    depth: Vec<f32>,
    colour: Vec<[u8; 3]>,
}

thread_local! {
    static SAMPLES: RefCell<Samples> = RefCell::default();
}

fn sub(a: P3, b: P3) -> P3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn unit(a: P3) -> P3 {
    let long = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-9);
    a.map(|v| v / long)
}

fn shade(normal: P3, hue: f32, depth: f32, shift: P3) -> Rgb {
    let mut n = unit(normal);
    if n[2] < 0.0 {
        n = n.map(|v| -v);
    }
    let key = (n[0] * -0.5 + n[1] * 0.62 + n[2] * 0.6).max(0.0);
    let fill = (n[0] * 0.75 - n[1] * 0.45 + n[2] * 0.2).max(0.0);
    let rim = (1.0 - n[2]).powi(3);
    // Half way between the key light and the eye.
    let half = (n[0] * -0.28 + n[1] * 0.35 + n[2] * 0.894).max(0.0);
    let shine = half.powi(48) * 0.65;
    // The colour slides a little with the angle, as on mother of pearl.
    let base = palette(hue + n[2] * 0.16, shift);
    let side = palette(hue + 0.33, shift);
    let near = (0.86 + depth * 0.14).clamp(0.55, 1.1);
    [0, 1, 2].map(|i| (base[i] * (0.13 + 0.82 * key) + side[i] * (fill * 0.3 + rim * 0.75)) * near + shine)
}

/// Draws a surface given by `at(u, v)`, both from 0 to 1, smoothly shaded and
/// with smoothed edges. `colour` gives the hue at each point.
#[allow(clippy::too_many_arguments)]
fn surface(
    canvas: &mut Canvas,
    (across, down): (usize, usize),
    scale: f32,
    shift: P3,
    at: impl Fn(f32, f32) -> P3,
    colour: impl Fn(f32, f32) -> f32,
) {
    let row = across + 1;
    let mut points = Vec::with_capacity(row * (down + 1));
    for j in 0..=down {
        for i in 0..=across {
            points.push(at(i as f32 / across as f32, j as f32 / down as f32));
        }
    }
    // Whether the far edge of the surface meets the near one.
    let meet = |a: P3, b: P3| sub(a, b).iter().all(|d| d.abs() < 1e-3);
    let round = (0..=down).all(|j| meet(points[j * row], points[j * row + across]));
    let over = (0..=across).all(|i| meet(points[i], points[down * row + i]));
    // The points either side of `i` in a line of `n` steps.
    let beside = |i: usize, n: usize, closed: bool| match i {
        0 => (if closed { n - 1 } else { 0 }, 1),
        i if i == n => (n - 1, if closed { 1 } else { n }),
        i => (i - 1, i + 1),
    };
    let mut grid = Vec::with_capacity(points.len());
    for j in 0..=down {
        for i in 0..=across {
            let (left, right) = beside(i, across, round);
            let (above, below) = beside(j, down, over);
            // Kept off the very ends, where a sphere closes to a point.
            let level = j.clamp(1, down - 1) * row;
            let a = sub(points[level + right], points[level + left]);
            let b = sub(points[below * row + i], points[above * row + i]);
            let normal = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
            let p = points[j * row + i];
            let seen = project(canvas, p, scale);
            let hue = colour(i as f32 / across as f32, j as f32 / down as f32);
            let colour = shade(normal, hue, p[2], shift).map(|c| c.clamp(0.0, 1.0) * 255.0);
            grid.push(Vertex { x: seen.0 * 2.0, y: seen.1 * 2.0, z: p[2], colour });
        }
    }
    let (wide, tall) = (canvas.width as f32 * 2.0, canvas.height as f32 * 2.0);
    let (mut low, mut high) = ((wide, tall), (0.0f32, 0.0f32));
    for v in &grid {
        low = (low.0.min(v.x), low.1.min(v.y));
        high = (high.0.max(v.x), high.1.max(v.y));
    }
    // The box holding the shape, on even pixels, at twice the detail.
    let left = (low.0.clamp(0.0, wide) as usize) & !1;
    let top = (low.1.clamp(0.0, tall) as usize) & !1;
    let right = ((high.0 + 2.0).clamp(0.0, wide) as usize) & !1;
    let bottom = ((high.1 + 2.0).clamp(0.0, tall) as usize) & !1;
    if right <= left || bottom <= top {
        return;
    }
    let (bw, bh) = (right - left, bottom - top);
    SAMPLES.with_borrow_mut(|samples| {
        samples.depth.clear();
        samples.depth.resize(bw * bh, f32::MIN);
        samples.colour.resize(bw * bh, [0; 3]);
        let mut triangle = |a: Vertex, b: Vertex, c: Vertex| {
            let area = (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x);
            if area.abs() < 1e-6 {
                return;
            }
            let x0 = (a.x.min(b.x).min(c.x) - left as f32).max(0.0) as usize;
            let y0 = (a.y.min(b.y).min(c.y) - top as f32).max(0.0) as usize;
            let x1 = ((a.x.max(b.x).max(c.x) - left as f32).ceil().max(0.0) as usize).min(bw - 1);
            let y1 = ((a.y.max(b.y).max(c.y) - top as f32).ceil().max(0.0) as usize).min(bh - 1);
            // Each weight changes by the same step from one sample to the next.
            let (step_a, step_b) = ((b.y - c.y) / area, (c.y - a.y) / area);
            for y in y0..=y1 {
                let (px, py) = ((x0 + left) as f32 + 0.5, (y + top) as f32 + 0.5);
                let mut wa = ((b.x - px) * (c.y - py) - (b.y - py) * (c.x - px)) / area;
                let mut wb = ((c.x - px) * (a.y - py) - (c.y - py) * (a.x - px)) / area;
                for x in x0..=x1 {
                    let wc = 1.0 - wa - wb;
                    if wa >= -1e-4 && wb >= -1e-4 && wc >= -1e-4 {
                        let z = a.z * wa + b.z * wb + c.z * wc;
                        let at = y * bw + x;
                        if z > samples.depth[at] {
                            samples.depth[at] = z;
                            samples.colour[at] = [0, 1, 2].map(|k| (a.colour[k] * wa + b.colour[k] * wb + c.colour[k] * wc) as u8);
                        }
                    }
                    wa += step_a;
                    wb += step_b;
                }
            }
        };
        for j in 0..down {
            for i in 0..across {
                let k = j * row + i;
                triangle(grid[k], grid[k + 1], grid[k + row]);
                triangle(grid[k + 1], grid[k + row + 1], grid[k + row]);
            }
        }
        for y in (0..bh).step_by(2) {
            for x in (0..bw).step_by(2) {
                let (mut sum, mut hits) = ([0.0f32; 3], 0);
                for at in [y * bw + x, y * bw + x + 1, (y + 1) * bw + x, (y + 1) * bw + x + 1] {
                    if samples.depth[at] > f32::MIN {
                        hits += 1;
                        for (s, c) in sum.iter_mut().zip(samples.colour[at]) {
                            *s += f32::from(c) / 255.0;
                        }
                    }
                }
                if hits > 0 {
                    let colour = sum.map(|s| s / hits as f32);
                    canvas.blend(((left + x) / 2) as i32, ((top + y) / 2) as i32, colour, hits as f32 / 4.0);
                }
            }
        }
    });
}

/// Adds light to a pixel, so that overlapping glows grow brighter.
fn add(canvas: &mut Canvas, x: i32, y: i32, colour: Rgb, amount: f32) {
    if x < 0 || y < 0 || x >= canvas.width as i32 || y >= canvas.height as i32 {
        return;
    }
    let at = (y as u32 * canvas.width + x as u32) as usize * 4;
    for (byte, c) in canvas.pixels[at..at + 3].iter_mut().zip(colour) {
        *byte = byte.saturating_add((c * amount * 255.0).clamp(0.0, 255.0) as u8);
    }
}

/// A point of light: a bright core inside a faint halo.
fn spark(canvas: &mut Canvas, x: f32, y: f32, radius: f32, colour: Rgb, strength: f32) {
    let reach = radius * 3.0 + 1.0;
    for py in (y - reach).floor() as i32..=(y + reach).ceil() as i32 {
        for px in (x - reach).floor() as i32..=(x + reach).ceil() as i32 {
            let far = (px as f32 - x).hypot(py as f32 - y);
            let core = (radius + 0.5 - far).clamp(0.0, 1.0);
            let halo = (1.0 - far / reach).max(0.0).powi(2) * 0.28;
            add(canvas, px, py, colour, (core + halo) * strength);
        }
    }
}

thread_local! {
    static STROKE: RefCell<Vec<(f32, f32)>> = RefCell::default();
}

/// A smooth glowing stroke through `points`. Each pixel is lit once, by its
/// distance from the whole line, so that the joints do not show.
fn beam(canvas: &mut Canvas, points: &[(f32, f32)], wide: f32, halo: f32, colour: Rgb, strength: f32) {
    let (w, h) = (canvas.width as usize, canvas.height as usize);
    let reach = wide + halo + 1.0;
    STROKE.with_borrow_mut(|light| {
        // How much of the core and of the halo reaches each pixel.
        let (mut low, mut high) = ((w as f32, h as f32), (0.0f32, 0.0f32));
        for p in points {
            low = (low.0.min(p.0 - reach), low.1.min(p.1 - reach));
            high = (high.0.max(p.0 + reach), high.1.max(p.1 + reach));
        }
        let (x0, y0) = (low.0.max(0.0) as usize, low.1.max(0.0) as usize);
        let bw = ((high.0.max(0.0) as usize + 1).min(w)).saturating_sub(x0);
        let bh = ((high.1.max(0.0) as usize + 1).min(h)).saturating_sub(y0);
        light.clear();
        light.resize(bw * bh, (0.0, 0.0));
        for pair in points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            // A time too large to reckon with gives no position at all.
            if ![a.0, a.1, dx, dy].iter().all(|v| v.is_finite()) {
                continue;
            }
            let long = (dx * dx + dy * dy).max(1e-6);
            let top = (a.1.min(b.1) - reach).max(0.0) as usize;
            let bottom = ((a.1.max(b.1) + reach).max(0.0) as usize).min(h.saturating_sub(1));
            let left = (a.0.min(b.0) - reach).max(0.0) as usize;
            let right = ((a.0.max(b.0) + reach).max(0.0) as usize).min(w.saturating_sub(1));
            for y in top..=bottom {
                for x in left..=right {
                    let (px, py) = (x as f32 - a.0, y as f32 - a.1);
                    let t = ((px * dx + py * dy) / long).clamp(0.0, 1.0);
                    let far = (px - dx * t).hypot(py - dy * t);
                    let cell = &mut light[(y - y0) * bw + x - x0];
                    cell.0 = cell.0.max((wide + 0.5 - far).clamp(0.0, 1.0));
                    cell.1 = cell.1.max((1.0 - far / reach).max(0.0));
                }
            }
        }
        for (i, &(core, soft)) in light.iter().enumerate() {
            if soft > 0.0 {
                let amount = (core + soft * soft * soft * 0.45) * strength;
                add(canvas, (x0 + i % bw) as i32, (y0 + i / bw) as i32, colour, amount);
            }
        }
    });
}

/// A soft shadow on an unseen floor under a solid.
fn floor(canvas: &mut Canvas, wide: f32) {
    let (w, h) = size(canvas);
    let unit = w.min(h);
    canvas.shadow(w / 2.0, h * 0.91, unit * wide, unit * 0.035, 0.3);
}

pub(crate) fn pearl_torus(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    studio(canvas, back, [0.12, 0.08, 0.22]);
    floor(canvas, 0.34);
    let pitch = 0.85 + (time * 0.37).sin() * 0.55;
    let roll = time * 0.29;
    surface(
        canvas,
        (144, 56),
        0.29,
        OPAL,
        |u, v| {
            let (a, b) = (u * TAU, v * TAU);
            let r = 1.0 + 0.44 * b.cos();
            let p = [r * a.cos(), 0.44 * b.sin(), r * a.sin()];
            let p = turn(p, time * 0.53, pitch);
            let (s, c) = (roll.sin() * 0.45).sin_cos();
            [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]]
        },
        |u, v| (u * TAU).sin() * 0.22 + (v * TAU).cos() * 0.08 + time * 0.045,
    );
}

pub(crate) fn twisted_torus(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    studio(canvas, back, [0.04, 0.13, 0.19]);
    floor(canvas, 0.36);
    surface(
        canvas,
        (200, 72),
        0.27,
        DUSK,
        |u, v| {
            let (a, b) = (u * TAU, v * TAU);
            // A three-cornered section that turns as it goes round.
            let c = b + a + time * 0.7;
            let thick = 0.45 * (1.0 + 0.2 * (3.0 * b).cos());
            let r = 1.05 + thick * c.cos();
            turn([r * a.cos(), thick * c.sin(), r * a.sin()], time * 0.21, 0.98 + (time * 0.29).sin() * 0.22)
        },
        |u, v| v + (u * TAU).sin() * 0.1 + time * 0.03,
    );
}

pub(crate) fn liquid_orb(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    studio(canvas, back, [0.15, 0.06, 0.18]);
    floor(canvas, 0.28);
    let swell = |p: P3| {
        (p[0] * 2.7 + time * 1.1).sin() * (p[1] * 2.3 - time * 0.8).sin() * 0.6
            + (p[2] * 3.1 + p[1] * 1.7 + time * 0.9).sin() * 0.4
    };
    let ball = |u: f32, v: f32| {
        let (a, b) = (u * TAU, (v - 0.5) * PI);
        [b.cos() * a.cos(), b.sin(), b.cos() * a.sin()]
    };
    surface(
        canvas,
        (128, 80),
        0.31,
        OPAL,
        |u, v| {
            let p = ball(u, v);
            let r = 1.0 + 0.23 * swell(p);
            turn(p.map(|c| c * r), time * 0.25, 0.3)
        },
        |u, v| swell(ball(u, v)) * 0.24 + ball(u, v)[1] * 0.12 + time * 0.04,
    );
}

pub(crate) fn supershape(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    studio(canvas, back, [0.06, 0.09, 0.22]);
    floor(canvas, 0.3);
    // Lobes around, lobes up and down, and two powers that set their depth.
    const FORMS: [[f32; 4]; 5] =
        [[5.0, 4.0, 0.9, 1.7], [7.0, 6.0, 1.3, 2.4], [4.0, 4.0, 2.6, 4.5], [8.0, 4.0, 1.1, 2.2], [3.0, 6.0, 1.0, 1.5]];
    let beat = (time as f64 / 7.0).rem_euclid(FORMS.len() as f64) as f32;
    let radius = |a: f32, lobes: f32, form: [f32; 4]| {
        let t = lobes * a / 4.0;
        let sum = t.cos().abs().powf(form[3]) + t.sin().abs().powf(form[3]);
        sum.max(1e-6).powf(-1.0 / form[2])
    };
    // Kept to much the same size whatever the form.
    let sized = |form: [f32; 4]| {
        let widest = |lobes: f32| (0..=96).map(|i| radius(i as f32 / 96.0 * PI, lobes, form)).fold(1e-3, f32::max);
        (form, widest(form[0]), widest(form[1]))
    };
    let from = sized(FORMS[beat as usize % FORMS.len()]);
    let to = sized(FORMS[(beat as usize + 1) % FORMS.len()]);
    let blend = ease(beat.fract() * 2.5 - 1.5);
    let shape = |a: f32, b: f32, (f, around, up): ([f32; 4], f32, f32)| {
        let (r1, r2) = (radius(a, f[0], f) / around, radius(b, f[1], f) / up);
        [r1 * a.cos() * r2 * b.cos(), r2 * b.sin(), r1 * a.sin() * r2 * b.cos()].map(|c| c * 1.12)
    };
    surface(
        canvas,
        (240, 140),
        0.33,
        DUSK,
        |u, v| {
            let (a, b) = (u * TAU - PI, (v - 0.5) * PI);
            let (p, q) = (shape(a, b, from), shape(a, b, to));
            turn([0, 1, 2].map(|i| p[i] + (q[i] - p[i]) * blend), time * 0.4, 0.5 + (time * 0.23).sin() * 0.3)
        },
        |u, v| (v - 0.5) * 0.45 + (u * TAU).sin() * 0.08 + time * 0.035,
    );
}

pub(crate) fn satin_knot(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    studio(canvas, back, [0.18, 0.07, 0.1]);
    floor(canvas, 0.34);
    let path = |t: f32| [t.sin() + 2.0 * (2.0 * t).sin(), t.cos() - 2.0 * (2.0 * t).cos(), -(3.0 * t).sin()].map(|c| c * 0.46);
    surface(
        canvas,
        (260, 28),
        0.27,
        DUSK,
        |u, v| {
            let (t, b) = (u * TAU, v * TAU);
            let p = path(t);
            let ahead = unit(sub(path(t + 0.01), path(t - 0.01)));
            let side = unit([ahead[1], -ahead[0], 0.0]);
            let up = [ahead[1] * side[2] - ahead[2] * side[1], ahead[2] * side[0] - ahead[0] * side[2], ahead[0] * side[1] - ahead[1] * side[0]];
            let q = [0, 1, 2].map(|i| p[i] + 0.24 * (side[i] * b.cos() + up[i] * b.sin()));
            turn(q, (time * 0.33).sin() * 0.9, (time * 0.24).sin() * 0.45)
        },
        |u, _| (u * TAU * 2.0 - time * 0.6).sin() * 0.2 + time * 0.03,
    );
}

pub(crate) fn pearl_shell(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    studio(canvas, back, [0.16, 0.11, 0.09]);
    floor(canvas, 0.34);
    surface(
        canvas,
        (420, 40),
        0.3,
        [0.0, 0.88, 0.76],
        |u, v| {
            // Three and a half whorls, each larger than the last.
            let a = u * TAU * 3.5;
            let grow = ((u - 1.0) * 2.7).exp();
            let b = v * TAU;
            let ridge = 1.0 + 0.045 * (a * 14.0).sin().max(0.0);
            let tube = 0.62 * grow * ridge;
            let r = 0.95 * grow + tube * b.cos();
            let p = [r * a.cos(), r * a.sin(), tube * b.sin() * 1.1];
            // Set the middle of the shell at the middle of the screen.
            let p = [p[0] - 0.22, p[1] + 0.2, p[2]];
            turn(p, (time * 0.35).sin() * 0.75, (time * 0.27).cos() * 0.35)
        },
        |u, v| u * 0.55 + (v * TAU).cos() * 0.08 + time * 0.035,
    );
}

/// A short length of ring: its depth, its two ends and its colour.
type Piece = (f32, (f32, f32, f32), (f32, f32, f32), Rgb);

pub(crate) fn gimbal_rings(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    studio(canvas, back, [0.05, 0.08, 0.18]);
    let unit_size = canvas.width.min(canvas.height) as f32;
    let centre = project(canvas, [0.0; 3], 0.3);
    let beat = 0.5 + 0.5 * (time * 1.3).sin();
    let mut pieces: Vec<Piece> = Vec::new();
    for ring in 0..5 {
        let k = ring as f32;
        let reach = 1.38 - k * 0.22;
        let spin = time * (0.22 + k * 0.09) * if ring % 2 == 0 { 1.0 } else { -1.0 } + k * 1.1;
        let point = |i: usize| {
            let a = i as f32 / 120.0 * TAU;
            let p = [a.cos() * reach, a.sin() * reach, 0.0];
            turn(turn(p, spin, spin * 0.63 + k), time * 0.12, 0.25)
        };
        let hue = k * 0.11 + time * 0.035;
        for i in 0..120 {
            let (a, b) = (point(i), point(i + 1));
            pieces.push(((a[2] + b[2]) / 2.0, project(canvas, a, 0.3), project(canvas, b, 0.3), palette(hue, OPAL)));
        }
    }
    pieces.sort_by(|a, b| a.0.total_cmp(&b.0));
    let front = pieces.partition_point(|p| p.0 < 0.0);
    let draw = |canvas: &mut Canvas, list: &[Piece]| {
        for &(z, a, b, colour) in list {
            let lit = (0.62 + z * 0.3).clamp(0.2, 1.0);
            let wide = unit_size * 0.0055 * a.2;
            canvas.line((a.0, a.1), (b.0, b.1), wide, colour.map(|c| c * lit), 1.0);
            canvas.line((a.0, a.1), (b.0, b.1), wide * 0.3, mix(colour, [1.0; 3], 0.6).map(|c| c * lit), 1.0);
        }
    };
    draw(canvas, &pieces[..front]);
    canvas.glow(centre.0, centre.1, unit_size * (0.25 + beat * 0.04), palette(time * 0.035 + 0.55, OPAL), 0.65);
    canvas.sphere(centre.0, centre.1, unit_size * 0.075, palette(time * 0.035 + 0.55, OPAL), (-0.5, -0.6));
    draw(canvas, &pieces[front..]);
}

pub(crate) fn dot_swell(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    studio(canvas, back, [0.03, 0.09, 0.19]);
    let (w, h) = size(canvas);
    const ROWS: i32 = 56;
    // Enough columns to reach past the sides of a wide screen.
    let columns = ((w / h) * 62.0) as i32 + 8;
    for row in 0..ROWS {
        let far = 1.0 - row as f32 / (ROWS - 1) as f32;
        let depth = 1.0 + far * 3.2;
        for column in 0..=columns {
            let x = (column as f32 / columns as f32 - 0.5) * (w / h) * 3.4;
            let z = far * 6.0;
            let out = (x * 1.3).hypot(z - 2.6);
            let tall = (x * 2.1 + time * 0.9).sin() * 0.09
                + (z * 1.7 - time * 1.2 + x * 0.6).sin() * 0.11
                + (out * 3.2 - time * 2.0).sin() * 0.1 * (-out * 0.35).exp();
            let sx = w / 2.0 + x * h / depth * 1.25;
            let sy = h * 0.30 + (0.72 - tall * 1.4) * h / depth;
            if sx < -8.0 || sx > w + 8.0 || sy > h + 8.0 {
                continue;
            }
            let crest = (tall * 2.4 + 0.5).clamp(0.0, 1.0);
            let colour = mix(palette(0.62 + time * 0.02, OPAL), palette(0.95 + time * 0.02, OPAL), crest);
            let strength = (0.45 + crest * 0.75) * (1.0 - far * 0.65);
            spark(canvas, sx, sy, h * 0.0065 / depth * (1.0 + crest * 0.6), colour, strength);
        }
    }
}

/// The `i`th of `n` points of one of the figures the swarm takes up.
fn figure(which: usize, i: usize, n: usize) -> P3 {
    let along = (i as f32 + 0.5) / n as f32;
    // The golden angle spreads points evenly round any axis.
    let around = i as f32 * 2.399_963;
    match which {
        0 => {
            let y = 1.0 - 2.0 * along;
            let r = (1.0 - y * y).max(0.0).sqrt() * 1.2;
            [r * around.cos(), y * 1.2, r * around.sin()]
        }
        1 => {
            let a = along * TAU;
            let r = 1.05 + 0.42 * around.cos();
            [r * a.cos(), 0.42 * around.sin(), r * a.sin()]
        }
        2 => {
            // Two strands winding round each other.
            let a = along * TAU * 3.0 + (i % 2) as f32 * PI;
            let j = (i % 7) as f32 / 7.0 * TAU;
            [a.cos() * (0.65 + 0.07 * j.cos()), along * 2.7 - 1.35 + 0.07 * j.sin(), a.sin() * (0.65 + 0.07 * j.cos())]
        }
        _ => {
            let r = along.sqrt() * 1.6;
            [r * around.cos(), (r * 4.5).cos() * 0.28, r * around.sin()]
        }
    }
}

pub(crate) fn point_morph(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    studio(canvas, back, [0.1, 0.07, 0.2]);
    const N: usize = 2400;
    let beat = (time as f64 / 6.0).rem_euclid(4.0) as f32;
    let now = beat as usize % 4;
    let h = canvas.width.min(canvas.height) as f32;
    for i in 0..N {
        // Each point sets off at its own moment.
        let late = (i * 37 % 101) as f32 / 101.0;
        let blend = ease((beat.fract() - 0.55 - late * 0.15) / 0.3);
        let (a, b) = (figure(now, i, N), figure((now + 1) % 4, i, N));
        let lift = 1.0 + (blend * PI).sin() * 0.18;
        let p = [0, 1, 2].map(|k| (a[k] + (b[k] - a[k]) * blend) * lift);
        let p = turn(p, time * 0.32, 0.48);
        let seen = project(canvas, p, 0.31);
        let lit = (0.55 + p[2] * 0.36).clamp(0.14, 1.0);
        let colour = palette(i as f32 / N as f32 * 0.45 + time * 0.035, OPAL);
        spark(canvas, seen.0, seen.1, h * 0.0032 * seen.2 * seen.2, colour, lit);
    }
}

pub(crate) fn neon_bloom(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    studio(canvas, back, [0.09, 0.04, 0.17]);
    let (w, h) = size(canvas);
    let m = w.min(h);
    const LAYERS: usize = 12;
    for layer in 0..LAYERS {
        let k = layer as f32 / LAYERS as f32;
        // Each hexagon lags a little behind the one outside it.
        let spin = time * 0.16 + (time * 0.45 - k * 2.6).sin() * 0.75;
        let reach = m * (0.46 * (1.0 - k) + 0.035) * (1.0 + 0.035 * (time * 1.2 - k * 7.0).sin());
        let soft = 0.5 + 0.5 * (time * 0.3 - k).sin();
        let at = |i: usize| {
            let a = i as f32 / 96.0 * TAU;
            let corner = (a + PI / 6.0).rem_euclid(PI / 3.0) - PI / 6.0;
            // Between a hexagon and a flower.
            let flat = (PI / 6.0).cos() / corner.cos();
            let r = reach * (flat + soft * 0.07 * (1.0 + (6.0 * a).cos()));
            (w / 2.0 + (a + spin).cos() * r, h / 2.0 + (a + spin).sin() * r)
        };
        let colour = palette(k * 0.6 - time * 0.06, OPAL);
        let glint = 0.62 + 0.38 * (time * 1.6 - k * 9.0).sin().max(0.0);
        let points: Vec<_> = (0..=96).map(at).collect();
        beam(canvas, &points, m * 0.0022, m * 0.014, colour, glint * 0.85);
    }
}
