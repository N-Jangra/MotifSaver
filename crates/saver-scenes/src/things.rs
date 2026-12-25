//! Skies, water and solids. Each frame depends only on the time.

use crate::art::{cloud, mix, Backdrop};
use crate::draw::{fold, rainbow, Rgb};
use crate::{hash, pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;
use std::f32::consts::TAU;

macro_rules! scene {
    ($(#[$doc:meta])* $name:ident, $rows:expr, $draw:ident) => {
        $(#[$doc])*
        pub struct $name;

        impl Scene for $name {
            fn settings(&self) -> AsciiSettings {
                pixel_look()
            }

            fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
                canvas.fit_rows(width, height, $rows);
            }

            fn draw(&mut self, time: f32, canvas: &mut Canvas) {
                $draw(time, canvas);
            }
        }
    };
}

scene!(/** Flying down a chequered tube. */ Tunnel, 270, tunnel);
scene!(Bubbles, 540, bubbles);
scene!(Aquarium, 540, aquarium);
scene!(/** Wire solids tumbling. */ Solids, 540, solids);
scene!(Balls, 540, balls);
scene!(Sunset, 270, sunset);
scene!(Leaves, 540, leaves);
scene!(Lissajous, 540, lissajous);
scene!(Spirograph, 540, spirograph);
scene!(Kaleidoscope, 270, kaleidoscope);
scene!(Hexagons, 540, hexagons);

macro_rules! backed {
    ($(#[$doc:meta])* $name:ident, $back:ident, $draw:ident) => {
        $(#[$doc])*
        #[derive(Default)]
        pub struct $name {
            backdrop: Backdrop,
        }

        impl Scene for $name {
            fn settings(&self) -> AsciiSettings {
                pixel_look()
            }

            fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
                canvas.fit_rows(width, height, 540);
            }

            fn draw(&mut self, time: f32, canvas: &mut Canvas) {
                self.backdrop.lay(canvas, 1, $back);
                $draw(time, canvas);
            }
        }
    };
}

backed!(/** A spiral galaxy turning. */ Galaxy, deep_space, galaxy);
backed!(Fireworks, evening, fireworks);
backed!(Mountains, dusk, mountains);

fn size(canvas: &Canvas) -> (f32, f32) {
    (canvas.width as f32, canvas.height as f32)
}

fn deep_space(canvas: &mut Canvas) {
    let aspect = canvas.width as f32 / canvas.height as f32;
    let (w, h) = size(canvas);
    canvas.paint(|x, y| {
        let far = ((x - 0.5) * aspect).hypot((y - 0.5) * 1.8);
        let gas = cloud(x * 9.0, y * 7.0);
        let near = (1.0 - far).max(0.0);
        [
            0.01 + near * near * 0.14 * gas * 2.0,
            0.005 + near * 0.03,
            0.045 + near * 0.2 * gas + (gas - 0.55).max(0.0) * 0.3,
        ]
    });
    for i in 0..700 {
        let colour = mix([0.6, 0.75, 1.0], [1.0, 0.85, 0.65], hash(i, 7));
        canvas.dot(hash(i, 1) * w, hash(i, 2) * h, 0.3 + hash(i, 8) * 0.8, colour, 0.2 + hash(i, 9) * 0.7);
    }
}

fn galaxy(time: f32, canvas: &mut Canvas) {
    let (w, h) = size(canvas);
    let place = |out: f32, angle: f32| {
        let (sin, cos) = angle.sin_cos();
        let reach = out * h * 0.78;
        let (x, y) = (cos * reach, sin * reach * 0.48);
        // The disc is tipped a little to one side.
        (w / 2.0 + x * 0.96 - y * 0.28, h / 2.0 + x * 0.28 + y * 0.96)
    };
    // Inner stars go round faster than outer ones.
    let angle = |arm: i32, out: f32, scatter: f32| {
        arm as f32 * TAU / 3.0 + out * 5.5 + scatter + time * 0.12 / (0.25 + out)
    };
    // Clouds of gas along the arms.
    for i in 0..240 {
        let out = 0.08 + hash(i, 13) * 0.9;
        let (x, y) = place(out, angle(i % 3, out, (hash(i, 14) - 0.5) * 0.45));
        let colour = match i % 4 {
            0 => [1.0, 0.25, 0.6],
            1 => [0.55, 0.3, 1.0],
            _ => [0.15, 0.45, 1.0],
        };
        canvas.glow(x, y, h * (0.035 + 0.04 * hash(i, 15)), colour, 0.3);
    }
    canvas.glow(w / 2.0, h / 2.0, h * 0.3, [1.0, 0.6, 0.35], 0.8);
    canvas.glow(w / 2.0, h / 2.0, h * 0.13, [1.0, 0.9, 0.65], 1.0);
    for i in 0..5200 {
        let out = hash(i, 3).powf(1.4);
        let scatter = (hash(i, 4) - 0.5) * (0.95 - out * 0.5);
        let (x, y) = place(out, angle(i % 3, out, scatter));
        let colour = if hash(i, 10) > 0.93 {
            [1.0, 0.45, 0.7]
        } else {
            mix([1.0, 0.86, 0.55], [0.55, 0.75, 1.0], out * 1.5)
        };
        canvas.dot(x, y, 0.5 + hash(i, 5) * 1.2, colour, 0.4 + hash(i, 6) * 0.6);
        if i % 90 == 0 {
            let twinkle = 0.5 + 0.5 * (time * 2.0 + i as f32).sin();
            canvas.glow(x, y, 9.0, [0.85, 0.92, 1.0], twinkle);
        }
    }
}

fn evening(canvas: &mut Canvas) {
    let (w, h) = size(canvas);
    canvas.paint(|_, y| mix([0.015, 0.01, 0.09], [0.22, 0.08, 0.28], (y - 0.25) * 1.4));
    for i in 0..300 {
        canvas.dot(hash(i, 1) * w, hash(i, 2) * h * 0.65, 0.4 + hash(i, 4) * 0.6, [0.85, 0.88, 1.0], 0.15 + 0.5 * hash(i, 3));
    }
}

fn fireworks(time: f32, canvas: &mut Canvas) {
    const EVERY: f32 = 0.42;
    const RISE: f32 = 0.9;
    const BURN: f32 = 2.2;
    let (w, h) = size(canvas);
    let shore = h * 0.82;
    let latest = (time / EVERY) as i32;
    let mut lit: Rgb = [0.0; 3];
    for n in latest - 8..=latest {
        // A few are already in the air when the scene starts.
        let age = time - n as f32 * EVERY;
        let x = w * (0.1 + 0.8 * hash(n, 1));
        let top = h * (0.14 + 0.36 * hash(n, 2));
        let colour = rainbow(hash(n, 3));
        let second = rainbow(hash(n, 3) + 0.35);
        if age < RISE {
            let y = shore + (top - shore) * (1.0 - (1.0 - age / RISE).powi(2));
            for k in 0..10 {
                canvas.glow(x + (hash(n, k) - 0.5) * 4.0, y + k as f32 * 6.0, 6.0 - k as f32 * 0.4, [1.0, 0.78, 0.4], 1.0 - k as f32 * 0.1);
            }
        } else if age < RISE + BURN {
            let burnt = (age - RISE) / BURN;
            let spread = h * (0.2 + 0.16 * hash(n, 4)) * (1.0 - (1.0 - burnt).powi(3));
            let fade = 1.0 - burnt * burnt;
            let flare = (1.0 - burnt * 3.0).max(0.0);
            canvas.glow(x, top, h * 0.3, colour, flare * 0.55 + (0.2 - burnt * 0.2));
            canvas.glow(x, top, h * 0.05, [1.0; 3], flare);
            for i in 0..3 {
                lit[i] += colour[i] * flare * 0.5;
            }
            for spark in 0..150 {
                let inner = spark % 3 == 0;
                let angle = hash(spark, n + 50) * TAU;
                let far = spread * if inner { 0.5 } else { 0.82 + 0.18 * hash(n + 9, spark) };
                let fall = burnt * burnt * h * 0.14;
                let at = |far: f32, drop: f32| (x + angle.cos() * far, top + angle.sin() * far + drop);
                let tint = mix(if inner { second } else { colour }, [1.0; 3], flare);
                canvas.line(at(far * 0.78, fall * 0.6), at(far, fall), 0.9, tint, fade);
                let (px, py) = at(far, fall);
                // The last sparks crackle.
                if burnt < 0.6 || hash(spark, (time * 14.0) as i32) > 0.5 {
                    canvas.dot(px, py, 1.7 * fade, mix(tint, [1.0; 3], 0.5), fade);
                    // Their light on the water.
                    canvas.rect(px - 2.0, shore + (shore - py) * 0.22, 4.0, 2.0, tint, fade * 0.45);
                }
            }
        }
    }
    // A skyline against the glow, with the water in front of it.
    let mut x = 0.0;
    let mut i = 0;
    while x < w {
        i += 1;
        let wide = 24.0 + hash(i, 20) * 46.0;
        let tall = h * (0.04 + 0.13 * hash(i, 21));
        let wall = [0.02, 0.015, 0.05].map(|c| c + 0.06);
        canvas.rect(x, shore - tall, wide - 2.0, tall, mix(wall, lit, 0.16), 1.0);
        for row in 0..(tall / 13.0) as i32 {
            for column in 0..((wide - 8.0) / 10.0) as i32 {
                if hash(i * 77 + row, column) > 0.6 {
                    canvas.rect(x + 4.0 + column as f32 * 10.0, shore - tall + 5.0 + row as f32 * 13.0, 4.0, 6.0, [1.0, 0.82, 0.45], 0.85);
                }
            }
        }
        x += wide;
    }
    canvas.rect(0.0, shore, w, 2.0, [0.9, 0.7, 0.5], 0.5);
}

/// The evening sky and moon behind the mountains.
fn dusk(canvas: &mut Canvas) {
    let (w, h) = size(canvas);
    canvas.paint(|x, y| {
        let sky = if y < 0.32 {
            mix([0.03, 0.04, 0.2], [0.3, 0.14, 0.45], y / 0.32)
        } else {
            mix([0.3, 0.14, 0.45], [1.0, 0.52, 0.38], (y - 0.32) / 0.3)
        };
        let wisp = (cloud(x * 4.0, y * 18.0) - 0.52).max(0.0) * 2.0;
        mix(sky, [1.0, 0.62, 0.6], wisp * (1.0 - (y - 0.3).abs() * 3.0).max(0.0))
    });
    canvas.glow(w * 0.76, h * 0.2, h * 0.24, [1.0, 0.85, 0.75], 0.45);
    canvas.sphere_with(w * 0.76, h * 0.2, h * 0.065, (-0.4, -0.3), |dx, dy| {
        mix([1.1, 1.05, 0.92], [0.75, 0.72, 0.7], (cloud(dx * 4.0, dy * 4.0) - 0.45) * 4.0)
    });
}

fn mountains(time: f32, canvas: &mut Canvas) {
    let (w, h) = size(canvas);
    for i in 0..170 {
        let twinkle = 0.45 + 0.45 * (time * 1.7 + i as f32 * 3.0).sin();
        canvas.dot(hash(i, 1) * w, hash(i, 2) * h * 0.34, 0.4 + hash(i, 3) * 0.8, [1.0; 3], twinkle);
    }
    let pass = time % 7.0;
    if pass < 0.7 {
        let from = w * (0.2 + 0.5 * hash((time / 7.0) as i32, 4));
        let at = |t: f32| (from + t * w * 0.3, h * 0.04 + t * h * 0.22);
        canvas.line(at((pass - 0.15).max(0.0)), at(pass), 1.2, [1.0; 3], 1.0 - pass);
    }
    // Far ranges move slowly, near ones fast, and are darker.
    let lake = h * 0.8;
    let layers: [(f32, f32, f32, Rgb, bool); 3] = [
        (4.0, 250.0, 0.42, [0.45, 0.33, 0.6], true),
        (11.0, 170.0, 0.54, [0.24, 0.18, 0.42], true),
        (30.0, 120.0, 0.68, [0.08, 0.08, 0.2], false),
    ];
    for (layer, (speed, wide, base, rock, snow)) in layers.into_iter().enumerate() {
        for x in 0..canvas.width as i32 {
            let along = (x as f32 + time * speed) / wide;
            let (peak, part) = (along.floor() as i32, along.fract());
            let height = |p: i32| hash(p, layer as i32 + 20);
            let ridge = height(peak) * (1.0 - part) + height(peak + 1) * part;
            let rough = cloud((x as f32 + time * speed) / 26.0, layer as f32 * 9.0);
            let top = h * (base - ridge * 0.24 - rough * 0.05);
            let x = x as f32;
            canvas.rect(x, top, 1.0, lake - top, rock, 1.0);
            let line = h * (base - 0.16);
            if snow && top < line {
                let cap = (line - top) * (0.5 + rough * 0.7);
                canvas.rect(x, top, 1.0, cap, [0.92, 0.85, 0.98], 0.92);
            }
            // Pines along the nearest ridge.
            if layer == 2 {
                let tree = (x + time * speed) / 11.0;
                let tall = 12.0 + hash(tree as i32, 30) * 22.0;
                let shape = 1.0 - (tree.fract() - 0.5).abs() * 2.0;
                canvas.rect(x, top - tall * shape, 1.0, tall * shape + 2.0, [0.03, 0.06, 0.12], 1.0);
            }
        }
    }
    // The lake holds the sky's colours, broken by ripples.
    for y in lake as i32..h as i32 {
        let deep = (y as f32 - lake) / (h - lake);
        let ripple = (y as f32 * 0.9 - time * 3.0).sin() * 6.0 * deep;
        canvas.rect(0.0, y as f32, w, 1.0, mix([0.45, 0.27, 0.48], [0.04, 0.05, 0.16], deep * 1.2), 1.0);
        let shine = w * 0.76 + ripple * 3.0;
        let half = h * 0.05 * (1.0 - deep * 0.6) + ripple;
        if y % 4 < 2 {
            canvas.rect(shine - half, y as f32, half * 2.0, 1.0, [1.0, 0.85, 0.75], 0.55);
        }
    }
    canvas.rect(0.0, lake, w, 2.0, [1.0, 0.75, 0.65], 0.45);
}

fn tunnel(time: f32, canvas: &mut Canvas) {
    let aspect = canvas.width as f32 / canvas.height as f32;
    canvas.paint(|x, y| {
        let x = (x - 0.5) * aspect + 0.08 * (time * 0.7).sin();
        let y = y - 0.5 + 0.08 * (time * 0.9).cos();
        let radius = x.hypot(y).max(0.002);
        let depth = 0.35 / radius + time * 1.6;
        let turn = y.atan2(x) / TAU * 16.0 + time * 0.8;
        let square = ((depth * 2.0).floor() + turn.floor()) as i32 & 1;
        let shade = (radius * 2.6).min(1.0) * if square == 0 { 1.0 } else { 0.18 };
        rainbow(depth * 0.06).map(|c| c * shade)
    });
}

fn bubbles(time: f32, canvas: &mut Canvas) {
    let (w, h) = size(canvas);
    canvas.paint(|_, y| [0.0, 0.05 + 0.08 * (1.0 - y), 0.14 + 0.18 * (1.0 - y)]);
    for i in 0..45 {
        let radius = 8.0 + hash(i, 1).powi(2) * 46.0;
        let span = h + radius * 2.0;
        let y = span - (hash(i, 2) * span + time * (18.0 + radius * 1.3)).rem_euclid(span) - radius;
        let x = hash(i, 3) * w + (time * 0.8 + i as f32).sin() * radius * 0.6;
        let colour = rainbow(0.5 + hash(i, 4) * 0.25);
        let around = |k: usize| {
            let (sin, cos) = (k as f32 / 40.0 * TAU).sin_cos();
            (x + cos * radius, y + sin * radius)
        };
        for k in 0..40 {
            canvas.line(around(k), around(k + 1), 0.8, colour, 0.55);
        }
        canvas.dot(x - radius * 0.38, y - radius * 0.38, radius * 0.16, [1.0; 3], 0.7);
    }
}

/// A filled ellipse.
fn oval(canvas: &mut Canvas, x: f32, y: f32, rx: f32, ry: f32, colour: Rgb) {
    let rows = ry.ceil() as i32;
    for row in -rows..=rows {
        let half = rx * (1.0 - (row as f32 / ry).powi(2)).max(0.0).sqrt();
        for column in (-half) as i32..=half as i32 {
            canvas.blend(x as i32 + column, y as i32 + row, colour, 1.0);
        }
    }
}

fn aquarium(time: f32, canvas: &mut Canvas) {
    let (w, h) = size(canvas);
    canvas.paint(|_, y| [0.0, 0.22 - 0.18 * y, 0.4 - 0.27 * y]);
    for weed in 0..16 {
        let base = hash(weed, 1) * w;
        let tall = h * (0.18 + 0.3 * hash(weed, 2));
        let at = |k: usize| {
            let up = k as f32 / 10.0;
            let sway = (time * 0.9 + weed as f32 + up * 3.0).sin() * 22.0 * up;
            (base + sway, h - tall * up)
        };
        for k in 0..10 {
            let colour = [0.05, 0.35 + 0.25 * hash(weed, 3), 0.2];
            canvas.line(at(k), at(k + 1), 6.0 - k as f32 * 0.45, colour, 0.95);
        }
    }
    oval(canvas, w / 2.0, h * 1.04, w * 0.7, h * 0.09, [0.45, 0.38, 0.22]);
    for fish in 0..11 {
        let long = 24.0 + hash(fish, 4) * 40.0;
        let span = w + long * 6.0;
        let along = (hash(fish, 5) * span + time * (35.0 + hash(fish, 6) * 60.0)).rem_euclid(span);
        let face = if fish % 2 == 0 { 1.0 } else { -1.0 };
        let x = if face > 0.0 { along - long * 3.0 } else { w + long * 3.0 - along };
        let y = h * (0.12 + 0.68 * hash(fish, 7)) + (time * 1.3 + fish as f32 * 2.0).sin() * 14.0;
        let colour = rainbow(hash(fish, 8));
        let wag = (time * 7.0 + fish as f32).sin() * long * 0.16;
        let tail = x - face * long * 1.35;
        for k in -6..=6 {
            let tip = y + k as f32 / 6.0 * long * 0.45 + wag;
            canvas.line((x - face * long * 0.8, y), (tail, tip), 2.0, colour.map(|c| c * 0.7), 1.0);
        }
        oval(canvas, x, y, long, long * 0.48, colour);
        oval(canvas, x, y + long * 0.14, long * 0.75, long * 0.22, colour.map(|c| c * 0.5 + 0.45));
        canvas.dot(x + face * long * 0.55, y - long * 0.1, long * 0.12, [1.0; 3], 1.0);
        canvas.dot(x + face * long * 0.58, y - long * 0.1, long * 0.06, [0.0; 3], 1.0);
    }
    for i in 0..30 {
        let y = h - (hash(i, 9) * h + time * (30.0 + hash(i, 10) * 40.0)).rem_euclid(h);
        let x = w * hash(i / 6, 11) + (time * 2.0 + i as f32).sin() * 8.0;
        canvas.dot(x, y, 2.0 + hash(i, 12) * 4.0, [0.7, 0.9, 1.0], 0.35);
    }
}

fn solids(time: f32, canvas: &mut Canvas) {
    let (w, h) = size(canvas);
    canvas.clear([0.0; 3]);
    let golden = (1.0 + 5f32.sqrt()) / 2.0;
    let corners = |kind: i32| -> Vec<[f32; 3]> {
        let signs = [-1.0f32, 1.0];
        let mut points = Vec::new();
        for a in signs {
            for b in signs {
                match kind {
                    0 => signs.iter().for_each(|&c| points.push([a, b, c])),
                    1 => points.extend([[0.0, a, b * golden], [a, b * golden, 0.0], [b * golden, 0.0, a]]),
                    _ => {}
                }
            }
            if kind == 2 {
                points.extend([[a, 0.0, 0.0], [0.0, a, 0.0], [0.0, 0.0, a]]);
            }
        }
        points
    };
    // A cube, an icosahedron and an octahedron, turn about.
    let points = corners((time / 8.0) as i32 % 3);
    let apart = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>();
    let edge = points[1..].iter().map(|&p| apart(points[0], p)).fold(f32::MAX, f32::min);
    let longest = points.iter().map(|&p| apart(p, [0.0; 3])).fold(0.0, f32::max).sqrt();
    let place = |p: [f32; 3]| {
        let (a, b) = ((time * 0.7).sin_cos(), (time * 0.47).sin_cos());
        let [x, y, z] = p.map(|v| v / longest);
        let (x, z) = (x * a.1 - z * a.0, x * a.0 + z * a.1);
        let (y, z) = (y * b.1 - z * b.0, y * b.0 + z * b.1);
        let near = 2.6 / (2.6 + z);
        (w / 2.0 + x * near * h * 0.34, h / 2.0 + y * near * h * 0.34)
    };
    for (i, &p) in points.iter().enumerate() {
        for &q in &points[i + 1..] {
            if apart(p, q) < edge * 1.01 {
                canvas.line(place(p), place(q), 2.2, rainbow(time * 0.05 + i as f32 * 0.03), 1.0);
            }
        }
        let (x, y) = place(p);
        canvas.glow(x, y, 16.0, [1.0; 3], 0.7);
    }
}

fn balls(time: f32, canvas: &mut Canvas) {
    let (w, h) = size(canvas);
    canvas.clear([0.0; 3]);
    for i in 0..14 {
        let radius = 16.0 + hash(i, 1) * 34.0;
        let colour = rainbow(i as f32 / 14.0);
        let at = |t: f32| {
            let x = fold(hash(i, 2) * w * 2.0 + t * (60.0 + hash(i, 3) * 130.0), w - radius * 2.0);
            let y = fold(hash(i, 4) * h * 2.0 + t * (50.0 + hash(i, 5) * 110.0), h - radius * 2.0);
            (x + radius, y + radius)
        };
        for tail in (1..6).rev() {
            let (x, y) = at(time - tail as f32 * 0.05);
            canvas.dot(x, y, radius * (1.0 - tail as f32 * 0.1), colour, 0.1);
        }
        let (x, y) = at(time);
        canvas.dot(x, y, radius, colour, 0.9);
        canvas.glow(x - radius * 0.3, y - radius * 0.3, radius * 0.7, [1.0; 3], 0.8);
    }
}

fn sunset(time: f32, canvas: &mut Canvas) {
    let aspect = canvas.width as f32 / canvas.height as f32;
    canvas.paint(|x, y| {
        let sun = ((x - 0.5) * aspect).hypot(y - 0.55);
        if y < 0.62 {
            let low = y / 0.62;
            // Bands of cloud cross the sun.
            if sun < 0.19 && !(y > 0.47 && (y * 55.0 - time * 0.6).sin() > 0.45) {
                return [1.0, 0.95 - (y - 0.36) * 1.9, 0.35];
            }
            let glow = (0.4 - sun).max(0.0);
            [0.08 + 0.85 * low * low + glow, 0.04 + 0.3 * low * low + glow * 0.5, 0.25 + 0.1 * low]
        } else {
            let deep = (y - 0.62) / 0.38;
            let ripple = (y * 180.0 / (0.3 + deep) - time * 2.5 + (x * 23.0 + time).sin() * 2.0).sin();
            let shine = ((0.13 + deep * 0.12 - ((x - 0.5) * aspect).abs()) * 8.0).clamp(0.0, 1.0);
            let lit = shine * ripple.max(0.0);
            [0.12 - 0.08 * deep + lit, 0.05 + lit * 0.6, 0.18 - 0.08 * deep + lit * 0.2]
        }
    });
}

fn leaves(time: f32, canvas: &mut Canvas) {
    let (w, h) = size(canvas);
    canvas.paint(|_, y| [0.09 + 0.1 * y, 0.05 + 0.04 * y, 0.08]);
    for i in 0..70 {
        let long = 9.0 + hash(i, 1) * 20.0;
        let span = h + long * 4.0;
        let y = (hash(i, 2) * span + time * (25.0 + long * 2.5)).rem_euclid(span) - long * 2.0;
        let sway = (time * (0.6 + hash(i, 3)) + i as f32).sin();
        let x = (hash(i, 4) * w + time * 18.0 + sway * 45.0).rem_euclid(w);
        let angle = sway * 1.2 + i as f32;
        let (dx, dy) = (angle.cos() * long, angle.sin() * long);
        let colour = rainbow(0.0 + hash(i, 5) * 0.14).map(|c| c * 0.85);
        for k in -5..=5 {
            let part = k as f32 / 5.0;
            let thick = (1.0 - part * part) * long * 0.38;
            canvas.dot(x + dx * part, y + dy * part, thick, colour, 0.95);
        }
        canvas.line((x - dx * 1.4, y - dy * 1.4), (x + dx, y + dy), 0.7, [0.3, 0.14, 0.05], 0.9);
    }
}

fn curve(canvas: &mut Canvas, points: u32, at: impl Fn(f32) -> (f32, f32), colour: impl Fn(f32) -> Rgb) {
    let mut last = at(0.0);
    for i in 1..=points {
        let t = i as f32 / points as f32;
        let next = at(t);
        canvas.line(last, next, 1.3, colour(t), 0.9);
        last = next;
    }
}

fn lissajous(time: f32, canvas: &mut Canvas) {
    let (w, h) = size(canvas);
    canvas.clear([0.0; 3]);
    for ring in 0..3 {
        let turn = time * 0.25 + ring as f32 * 0.5;
        let (a, b) = (3.0 + ring as f32, 2.0 + ring as f32);
        let reach = 0.44 - ring as f32 * 0.09;
        curve(
            canvas,
            500,
            |t| (w / 2.0 + w * reach * (a * t * TAU + turn).sin(), h / 2.0 + h * reach * (b * t * TAU).sin()),
            |t| rainbow(t * 0.3 + ring as f32 * 0.33 + time * 0.03),
        );
    }
}

fn spirograph(time: f32, canvas: &mut Canvas) {
    let (w, h) = size(canvas);
    canvas.clear([0.0; 3]);
    const DRAWN: f32 = 14.0;
    let figure = (time / DRAWN) as i32;
    // Drawn a little more each moment, then another figure.
    let shown = ((time % DRAWN) / (DRAWN - 3.0)).min(1.0);
    let small = [0.32, 0.45, 0.57, 0.65, 0.27][figure.rem_euclid(5) as usize];
    let pen = 0.55 + 0.4 * hash(figure, 3);
    let at = |t: f32| {
        let angle = t * shown.max(0.03) * TAU * 27.0;
        let gear = angle * (1.0 - small) / small;
        let x = (1.0 - small) * angle.cos() + small * pen * gear.cos();
        let y = (1.0 - small) * angle.sin() - small * pen * gear.sin();
        (w / 2.0 + x * h * 0.46, h / 2.0 + y * h * 0.46)
    };
    curve(canvas, 2400, at, |t| rainbow(t + figure as f32 * 0.2));
}

fn kaleidoscope(time: f32, canvas: &mut Canvas) {
    let aspect = canvas.width as f32 / canvas.height as f32;
    canvas.paint(|x, y| {
        let (x, y) = ((x - 0.5) * aspect, y - 0.5);
        let radius = x.hypot(y);
        let slice = TAU / 8.0;
        let angle = ((y.atan2(x) + time * 0.12).rem_euclid(slice) - slice / 2.0).abs();
        let (u, v) = (radius * angle.cos() * 9.0, radius * angle.sin() * 9.0);
        let wave = (u * 2.0 - time).sin() + (v * 3.0 + time * 0.7).sin() + (u + v * 2.0 + time * 0.4).sin();
        let shade = 0.25 + 0.75 * (wave * 2.2).sin().abs();
        rainbow(wave * 0.18 + radius - time * 0.04).map(|c| c * shade)
    });
}

fn hexagons(time: f32, canvas: &mut Canvas) {
    let (w, h) = size(canvas);
    canvas.clear([0.0, 0.01, 0.03]);
    const SIDE: f32 = 34.0;
    let (wide, tall) = (SIDE * 3f32.sqrt(), SIDE * 1.5);
    for row in 0..=(h / tall) as i32 + 1 {
        for column in 0..=(w / wide) as i32 + 1 {
            let x = column as f32 * wide + if row % 2 == 0 { 0.0 } else { wide / 2.0 };
            let y = row as f32 * tall;
            let far = (x - w / 2.0).hypot(y - h / 2.0);
            let pulse = 0.5 + 0.5 * (far * 0.02 - time * 2.2).sin();
            let reach = SIDE * (0.35 + 0.55 * pulse);
            let colour = rainbow(far / h * 0.5 + time * 0.04).map(|c| c * (0.25 + 0.75 * pulse));
            let corner = |k: i32| {
                let (sin, cos) = ((k as f32 + 0.5) / 6.0 * TAU).sin_cos();
                (x + cos * reach, y + sin * reach)
            };
            for k in 0..6 {
                canvas.line(corner(k), corner(k + 1), 1.2, colour, 1.0);
            }
        }
    }
}

/// A log fire.
#[derive(Default)]
pub struct Fire {
    backdrop: Backdrop,
}

impl Scene for Fire {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 288);
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let (w, h) = size(canvas);
        self.backdrop.lay(canvas, 1, |canvas| {
            canvas.paint(|x, y| {
                let near = (1.0 - ((x - 0.5) * 1.4).hypot(y - 0.85) * 1.3).max(0.0);
                [0.015 + near * near * 0.4, 0.008 + near * near * 0.1, 0.02]
            });
        });
        let flicker = cloud(time * 3.0, 0.5);
        canvas.glow(w / 2.0, h * 0.86, h * (0.75 + flicker * 0.2), [1.0, 0.4, 0.05], 0.35);
        let base = h * 0.87;
        let reach = w * 0.27;
        for y in (h * 0.12) as i32..base as i32 + 6 {
            let up = ((base - y as f32) / (h * 0.68)).max(0.0);
            for x in (w / 2.0 - reach) as i32..(w / 2.0 + reach) as i32 {
                let across = (x as f32 - w / 2.0) / reach;
                let (u, v) = (x as f32 / h * 7.0, y as f32 / h * 4.0 + time * 3.2);
                // The noise bends the noise, which makes tongues of flame.
                let bend = cloud(u * 0.7 + 4.0, v * 0.6 + time) - 0.5;
                let body = cloud(u + bend * 2.2, v);
                let heat = (body * 1.9 - up * 1.25 - across * across * (0.9 + up) + 0.12).clamp(0.0, 1.0);
                if heat > 0.03 {
                    let colour = [(heat * 2.6).min(1.0), ((heat - 0.22) * 1.9).clamp(0.0, 1.0), ((heat - 0.62) * 2.4).clamp(0.0, 1.0)];
                    // Flames thin out into the embers rather than ending in a line.
                    let foot = ((base + 6.0 - y as f32) / (h * 0.09)).clamp(0.0, 1.0);
                    let side = ((1.0 - across.abs()) * 3.0).min(1.0);
                    canvas.blend(x, y, colour, (heat * 3.0).min(1.0) * foot * side);
                }
            }
        }
        for (from, to) in [((-0.2, 0.95), (0.13, 0.855)), ((0.2, 0.95), (-0.13, 0.855)), ((-0.17, 0.875), (0.17, 0.93))] {
            let at = |p: (f32, f32)| (w / 2.0 + p.0 * w * 0.8, h * p.1);
            canvas.line(at(from), at(to), h * 0.033, [0.2, 0.09, 0.04], 1.0);
            canvas.line(at(from), at(to), h * 0.012, [0.34, 0.15, 0.06], 1.0);
            canvas.sphere(at(from).0, at(from).1, h * 0.033, [0.62, 0.36, 0.17], (1.0, -1.0));
        }
        for i in 0..70 {
            let x = w / 2.0 + (hash(i, 1) - 0.5) * reach * 1.3;
            let glow = cloud(time * 2.0 + i as f32, 3.0);
            canvas.glow(x, base + 8.0 + hash(i, 2) * h * 0.07, 7.0, [1.0, 0.35, 0.05], glow);
        }
        for i in 0..55 {
            let age = (hash(i, 3) + time * (0.25 + hash(i, 4) * 0.3)).fract();
            let sway = (time * 2.0 + i as f32).sin() * 14.0 * age;
            let x = w / 2.0 + (hash(i, 5) - 0.5) * reach * (0.7 + age) + sway;
            canvas.glow(x, base - age * h * 0.8, 4.0, [1.0, 0.7, 0.25], 1.0 - age);
        }
    }
}
