//! Solid things turning in space.

use super::space::{add, seen, turned, Faces, Point};
use crate::anim::{size, sky};
use crate::art::{Backdrop};
use crate::draw::rainbow;
use crate::{hash, Canvas};
use std::f32::consts::TAU;

/// Red and blue pictures for glasses with a red left and blue right lens.
pub(crate) fn anaglyph(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0; 3]);
    let (w, h) = size(canvas);
    for i in 0..150 {
        let a = hash(i, 1) * TAU;
        let b = (hash(i, 2) * 2.0 - 1.0).asin();
        let p = turned([a.cos() * b.cos() * 2.0, b.sin() * 2.0, a.sin() * b.cos() * 2.0], time * 0.4, 0.4);
        let z = p[2] + 4.5;
        let (x, y) = seen(canvas, [p[0], p[1], z]);
        // Nearer dots are set farther apart and drawn larger.
        let apart = h * 0.09 / z - h * 0.012;
        let r = h * 0.026 / z;
        for (side, colour) in [(apart, [1.0, 0.0, 0.0]), (-apart, [0.0, 0.0, 1.0])] {
            // Light adds, so where the two meet shows both.
            for row in -r.ceil() as i32..=r.ceil() as i32 {
                for column in -r.ceil() as i32..=r.ceil() as i32 {
                    let (px, py) = ((x + side) as i32 + column, y as i32 + row);
                    if ((column * column + row * row) as f32) > r * r || px < 0 || py < 0 || px >= w as i32 || py >= h as i32 {
                        continue;
                    }
                    let at = ((py as u32 * canvas.width + px as u32) * 4) as usize;
                    let channel = if colour[0] > 0.0 { 0 } else { 2 };
                    canvas.pixels[at + channel] = 255;
                }
            }
        }
    }
}

pub(crate) fn cube_wave(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.05, 0.06, 0.14], [0.0, 0.0, 0.03]);
    let mut faces = Faces::default();
    for x in -5..=5 {
        for z in -5..=5 {
            let high = 0.5 + 0.4 * ((x as f32).hypot(z as f32) * 0.9 - time * 2.4).sin();
            let spin = time * 0.2;
            let at = add(turned([x as f32 * 0.55, high / 2.0 - 0.6, z as f32 * 0.55], spin, 0.0), [0.0; 3]);
            let at = add(turned(at, 0.0, -0.6), [0.0, -0.1, 6.0]);
            faces.cube(at, [0.23, high / 2.0, 0.23], spin, -0.6, rainbow(0.5 + high * 0.35));
        }
    }
    faces.paint(canvas, 14.0);
}

pub(crate) fn icosahedron(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.07, 0.03, 0.12], [0.01, 0.0, 0.03]);
    use std::f32::consts::GOLDEN_RATIO as G;
    let points: [Point; 12] = [[-1.0, G, 0.0], [1.0, G, 0.0], [-1.0, -G, 0.0], [1.0, -G, 0.0], [0.0, -1.0, G], [0.0, 1.0, G], [0.0, -1.0, -G], [0.0, 1.0, -G], [G, 0.0, -1.0], [G, 0.0, 1.0], [-G, 0.0, -1.0], [-G, 0.0, 1.0]];
    let sides = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]];
    let mut faces = Faces::default();
    let burst = 0.25 * (time * 0.8).sin().max(0.0);
    for (n, side) in sides.iter().enumerate() {
        let corners = side.map(|i| points[i]);
        let middle: Point = std::array::from_fn(|k| (corners[0][k] + corners[1][k] + corners[2][k]) / 3.0);
        let placed = corners.map(|c| add(turned(std::array::from_fn(|k| c[k] + middle[k] * burst), time * 0.5, time * 0.31), [0.0, 0.0, 6.0]));
        faces.add(&placed, rainbow(n as f32 / 20.0 + time * 0.04));
    }
    faces.paint(canvas, 16.0);
}

pub(crate) fn torus(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.02, 0.08, 0.12], [0.0, 0.01, 0.03]);
    let mut faces = Faces::default();
    let at = |i: usize, j: usize| {
        let (u, v) = (i as f32 / 48.0 * TAU, j as f32 / 18.0 * TAU);
        let out = 1.6 + 0.65 * v.cos();
        add(turned([out * u.cos(), 0.65 * v.sin(), out * u.sin()], time * 0.4, 0.9 + time * 0.23), [0.0, 0.0, 5.0])
    };
    for i in 0..48 {
        for j in 0..18 {
            let colour = if (i / 3 + j / 3) % 2 == 0 { [1.0, 0.7, 0.2] } else { [0.8, 0.2, 0.35] };
            faces.add(&[at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], colour);
        }
    }
    faces.paint(canvas, 12.0);
}

pub(crate) fn mountains(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.1, 0.02, 0.2], [0.9, 0.4, 0.3]);
    let mut faces = Faces::default();
    let gone = time * 1.6;
    let first = gone.floor();
    let height = |x: i32, row: f32| {
        let valley = (x as f32 / 4.0).abs().min(1.0);
        crate::art::noise(x as f32 * 0.45 + 40.0, row * 0.45) * 2.6 * valley - 1.4
    };
    for n in 0..22 {
        let row = first + n as f32;
        let z = row - gone + 0.6;
        for x in -14..14 {
            let corner = |dx: i32, dz: f32| [(x + dx) as f32 * 0.8, height(x + dx, row + dz), z + dz];
            let high = height(x, row);
            let colour = if high > 0.3 { [0.95, 0.95, 1.0] } else if high > -0.9 { [0.45, 0.35, 0.5] } else { [0.2, 0.45, 0.35] };
            faces.add(&[corner(0, 0.0), corner(1, 0.0), corner(1, 1.0), corner(0, 1.0)], colour);
        }
    }
    faces.paint(canvas, 26.0);
}

pub(crate) fn cube_swarm(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.0, 0.02, 0.07], [0.0, 0.0, 0.01]);
    let mut faces = Faces::default();
    for i in 0..90 {
        let z = 18.0 * (1.0 - (hash(i, 1) + time * 0.07).fract()) + 0.8;
        let at = [(hash(i, 2) - 0.5) * 12.0, (hash(i, 3) - 0.5) * 7.0, z];
        faces.cube(at, [0.28; 3], time * (hash(i, 4) - 0.5) * 3.0, time * (hash(i, 5) - 0.5) * 3.0, rainbow(hash(i, 6)));
    }
    faces.paint(canvas, 20.0);
}

pub(crate) fn sponge(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.1, 0.1, 0.16], [0.02, 0.02, 0.05]);
    let mut faces = Faces::default();
    let (spin, tip) = (time * 0.35, 0.45 + 0.25 * (time * 0.2).sin());
    // A Menger sponge: the middle of each face and of the whole is left out.
    for n in 0..729 {
        let place = [n % 9, n / 9 % 9, n / 81];
        let kept = [1, 3].iter().all(|&s| place.iter().filter(|&&p| p / s % 3 == 1).count() < 2);
        if kept {
            let p = place.map(|p| (p as f32 - 4.0) * 0.3);
            faces.cube(add(turned(p, spin, tip), [0.0, 0.0, 6.0]), [0.15; 3], spin, tip, rainbow(0.08 + place[1] as f32 * 0.02 + time * 0.02));
        }
    }
    faces.paint(canvas, 15.0);
}

/// Pipes that grow by right-angled steps through a box.
pub(crate) fn plumbing(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.01, 0.01, 0.02], [0.0; 3]);
    let (_, h) = size(canvas);
    let turn = (time / 30.0) as i32;
    let grown = (time.rem_euclid(30.0) * 9.0) as i32 + 6;
    let spin = time * 0.08;
    let mut balls = Vec::new();
    for pipe in 0..6 {
        let mut p = [0, 0, 0].map(|_: i32| 0);
        for (k, v) in p.iter_mut().enumerate() {
            *v = (hash(turn * 31 + pipe, k as i32) * 9.0) as i32 - 4;
        }
        let mut way = 0;
        for step in 0..grown.min(120) {
            if hash(turn * 97 + pipe, step) < 0.3 || step == 0 {
                way = (hash(turn * 57 + pipe, step + 999) * 6.0) as usize % 6;
            }
            let axis = way / 2;
            let mut by = if way % 2 == 0 { 1 } else { -1 };
            if (p[axis] + by).abs() > 4 {
                by = -by;
                way ^= 1;
            }
            let from = p;
            p[axis] += by;
            for part in 0..4 {
                let q: Point = std::array::from_fn(|k| (from[k] as f32 + (p[k] - from[k]) as f32 * part as f32 / 4.0) * 0.45);
                balls.push((add(turned(q, spin, 0.35), [0.0, 0.0, 6.0]), pipe));
            }
        }
    }
    balls.sort_by(|a, b| b.0[2].total_cmp(&a.0[2]));
    for (p, pipe) in balls {
        let (x, y) = seen(canvas, p);
        let near = (1.6 - p[2] / 7.0).clamp(0.35, 1.0);
        canvas.sphere(x, y, h * 0.09 / p[2], rainbow(pipe as f32 / 6.0).map(|v| v * near), (-1.0, -1.0));
    }
}

pub(crate) fn molecule(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.03, 0.07, 0.1], [0.0, 0.01, 0.02]);
    let (_, h) = size(canvas);
    // Methane: a carbon with four hydrogens at the corners of a tetrahedron.
    const R: f32 = 1.5 / 1.732;
    let place = |p: Point| add(turned(p, time * 0.6, time * 0.37), [0.0, 0.0, 6.0]);
    let carbon = place([0.0; 3]);
    let mut atoms = vec![(carbon, 0.62, [0.35, 0.37, 0.4])];
    for p in [[R, R, R], [R, -R, -R], [-R, R, -R], [-R, -R, R]] {
        atoms.push((place(p), 0.38, [0.92, 0.93, 0.95]));
    }
    atoms.sort_by(|a, b| b.0[2].total_cmp(&a.0[2]));
    let middle = seen(canvas, carbon);
    for (at, radius, colour) in atoms {
        let flat = seen(canvas, at);
        let behind = at[2] > carbon[2];
        if !behind && radius < 0.5 {
            canvas.line(middle, flat, h * 0.014, [0.6, 0.65, 0.7], 1.0);
        }
        canvas.sphere(flat.0, flat.1, h * radius * 1.1 / at[2], colour, (-1.0, -1.0));
        if behind && radius < 0.5 {
            // Its bond runs forward to the carbon, which is painted after.
            canvas.line(flat, middle, h * 0.014, [0.6, 0.65, 0.7], 1.0);
        }
    }
    crate::anim::caption(canvas, "CH4  methane", (h * 0.05) as u32, canvas.width as f32 / 2.0, h * 0.89, [0.75, 0.8, 0.9]);
}

pub(crate) fn ripple_sheet(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.02, 0.03, 0.1], [0.0, 0.0, 0.03]);
    let mut faces = Faces::default();
    let at = |i: i32, j: i32| {
        let (x, z) = (i as f32 * 0.16, j as f32 * 0.16);
        let y = 0.35 * (x.hypot(z) * 3.2 - time * 3.0).sin() / (1.0 + x.hypot(z) * 0.5);
        add(turned(turned([x, y, z], time * 0.18, 0.0), 0.0, -0.65), [0.0, 0.0, 6.0])
    };
    for i in -18..18 {
        for j in -18..18 {
            let colour = rainbow(0.55 + (i as f32).hypot(j as f32) * 0.012);
            faces.add(&[at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], colour);
        }
    }
    faces.paint(canvas, 16.0);
}

/// The peg each disc is on after `moves` moves of the tower puzzle, the
/// smallest disc first.
pub(crate) fn tower(discs: u32, moves: u32) -> Vec<u32> {
    (0..discs)
        .map(|k| {
            let times = (moves + (1 << k)) >> (k + 1);
            let way = if (discs - k) % 2 == 1 { 2 } else { 1 };
            times * way % 3
        })
        .collect()
}

pub(crate) fn hanoi(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.12, 0.1, 0.18], [0.02, 0.02, 0.05]);
    const DISCS: u32 = 6;
    let all = (1 << DISCS) - 1;
    let at = time.rem_euclid((all + 4) as f32 * 0.8) / 0.8;
    let moves = (at as u32).min(all);
    let part = if moves < all { at.fract() } else { 0.0 };
    let (before, after) = (tower(DISCS, moves), tower(DISCS, (moves + 1).min(all)));
    let mut faces = Faces::default();
    let place = |p: Point| add(turned(p, 0.0, -0.35), [0.0, -0.3, 6.5]);
    let peg_x = |peg: u32| (peg as f32 - 1.0) * 2.1;
    // How many larger discs lie under one on its peg.
    let level = |pegs: &[u32], k: usize| pegs[k + 1..].iter().filter(|&&p| p == pegs[k]).count() as f32;
    let mut order: Vec<(f32, f32, u32)> = Vec::new();
    for k in 0..DISCS as usize {
        let (from, to) = (before[k], after[k]);
        let low = |pegs: &[u32]| -0.9 + level(pegs, k) * 0.28;
        let (x, y) = if from == to {
            (peg_x(from), low(&before))
        } else {
            // Up, across and down.
            let across = ((part - 0.3) / 0.4).clamp(0.0, 1.0);
            let lift = (part / 0.3).min(1.0).min((1.0 - part) / 0.3);
            let base = if part < 0.5 { low(&before) } else { low(&after) };
            (peg_x(from) + (peg_x(to) - peg_x(from)) * across, base + (1.4 - base) * lift.clamp(0.0, 1.0))
        };
        order.push((x, y, k as u32));
    }
    faces.cube(place([0.0, -1.2, 0.0]), [3.2, 0.12, 1.0], 0.0, -0.35, [0.45, 0.3, 0.2]);
    faces.paint(canvas, 18.0);
    for peg in 0..3 {
        let mut post = Faces::default();
        post.cube(place([peg_x(peg), -0.1, 0.0]), [0.06, 1.0, 0.06], 0.0, -0.35, [0.8, 0.75, 0.65]);
        post.paint(canvas, 18.0);
    }
    // Lower discs first, so that those above cover them.
    order.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (x, y, k) in order {
        let mut disc = Faces::default();
        let r = 0.3 + 0.12 * k as f32;
        let rim = |i: usize, up: f32| {
            let a = i as f32 / 20.0 * TAU;
            place([x + a.cos() * r, y + up, a.sin() * r])
        };
        let colour = rainbow(k as f32 / DISCS as f32);
        for i in 0..20 {
            disc.add(&[rim(i, -0.12), rim(i + 1, -0.12), rim(i + 1, 0.12), rim(i, 0.12)], colour);
            disc.add(&[place([x, y + 0.13, 0.0]), rim(i, 0.12), rim(i + 1, 0.12)], colour);
        }
        disc.paint(canvas, 18.0);
    }
}

pub(crate) fn pyramid(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.05, 0.1, 0.18], [0.01, 0.01, 0.04]);
    let corners: [Point; 4] = [[0.0, 1.7, 0.0], [-1.6, -0.9, -0.92], [1.6, -0.9, -0.92], [0.0, -0.9, 1.85]];
    let mut faces = Faces::default();
    // Each tetrahedron is cut into four of half the size, four times over.
    let mut tips: Vec<[Point; 4]> = vec![corners];
    for _ in 0..4 {
        tips = tips.iter().flat_map(|t| (0..4).map(move |k| t.map(|p| std::array::from_fn(|i| (p[i] + t[k][i]) / 2.0)))).collect();
    }
    for t in tips {
        let p = t.map(|p| add(turned(p, time * 0.4, -0.25), [0.0, -0.1, 5.2]));
        for (n, face) in [[0, 1, 2], [0, 2, 3], [0, 3, 1], [1, 3, 2]].into_iter().enumerate() {
            faces.add(&face.map(|i| p[i]), rainbow(0.08 + n as f32 * 0.14 + time * 0.02));
        }
    }
    faces.paint(canvas, 14.0);
}

pub(crate) fn geodesic(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.02, 0.05, 0.1], [0.0, 0.0, 0.02]);
    use std::f32::consts::GOLDEN_RATIO as G;
    let points: [Point; 12] = [[-1.0, G, 0.0], [1.0, G, 0.0], [-1.0, -G, 0.0], [1.0, -G, 0.0], [0.0, -1.0, G], [0.0, 1.0, G], [0.0, -1.0, -G], [0.0, 1.0, -G], [G, 0.0, -1.0], [G, 0.0, 1.0], [-G, 0.0, -1.0], [-G, 0.0, 1.0]];
    let mut triangles: Vec<[Point; 3]> = [[0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8], [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1]].map(|t| t.map(|i: usize| points[i])).to_vec();
    let out = |p: Point| {
        let long = p.iter().map(|v| v * v).sum::<f32>().sqrt();
        p.map(|v| v / long * 1.9)
    };
    // The faces divide in turn: none, once, twice.
    for _ in 0..(time / 6.0) as u32 % 3 {
        triangles = triangles
            .iter()
            .flat_map(|&[a, b, c]| {
                let half = |p: Point, q: Point| out(std::array::from_fn(|i| (p[i] + q[i]) / 2.0));
                let (ab, bc, ca) = (half(out(a), out(b)), half(out(b), out(c)), half(out(c), out(a)));
                [[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]
            })
            .collect();
    }
    let mut edges: Vec<(Point, Point)> = Vec::new();
    for t in &triangles {
        let p = t.map(|p| add(turned(out(p), time * 0.35, 0.4), [0.0, 0.0, 5.0]));
        edges.extend([(p[0], p[1]), (p[1], p[2]), (p[2], p[0])]);
    }
    edges.sort_by(|a, b| (b.0[2] + b.1[2]).total_cmp(&(a.0[2] + a.1[2])));
    let (_, h) = size(canvas);
    for (a, b) in edges {
        let near = (3.4 - (a[2] + b[2]) / 4.0).clamp(0.2, 1.0);
        canvas.line(seen(canvas, a), seen(canvas, b), h * 0.0025, rainbow(0.45 + near * 0.15), near);
    }
}

pub(crate) fn klein(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.08, 0.04, 0.1], [0.01, 0.0, 0.03]);
    let mut faces = Faces::default();
    // The "figure eight" form of the Klein bottle.
    let at = |i: usize, j: usize| {
        let (u, v) = (i as f32 / 64.0 * TAU, j as f32 / 20.0 * TAU);
        let (s, c) = (u / 2.0).sin_cos();
        let out = 2.0 + 0.8 * (c * v.sin() - s * (2.0 * v).sin());
        let p = [out * u.cos(), 0.8 * (s * v.sin() + c * (2.0 * v).sin()), out * u.sin()];
        add(turned(p, time * 0.35, 0.75), [0.0, 0.0, 6.0])
    };
    for i in 0..64 {
        for j in 0..20 {
            faces.add(&[at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], rainbow(j as f32 / 20.0 + time * 0.03));
        }
    }
    faces.paint(canvas, 16.0);
}

pub(crate) fn fiber_lamp(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.01, 0.01, 0.04], [0.0; 3]);
    let (w, h) = size(canvas);
    let base = (w / 2.0, h * 0.76);
    let tint = rainbow(time * 0.06 + 0.15);
    canvas.glow(base.0, h * 0.95, h * 0.45, tint, 0.3);
    canvas.glow(base.0, h * 0.4, h * 0.5, tint, 0.18);
    let sway = (time * 0.6).sin() * 0.12;
    for i in 0..420 {
        // Fibres lean out all round and droop under their own weight.
        let around = hash(i, 1) * TAU + time * 0.25;
        let lean = 0.15 + hash(i, 2) * 0.85;
        let long = h * (0.55 + 0.24 * hash(i, 3));
        let colour = rainbow(hash(i, 4) * 0.35 + time * 0.06);
        let point = |t: f32| {
            let side = (lean * around.cos() + sway) * long * t;
            let up = (1.0 - lean * 0.45) * long * t - lean * long * 0.75 * t * t * t;
            (base.0 + side, base.1 - up - around.sin() * lean * long * t * 0.18)
        };
        for k in 0..12 {
            let t = k as f32 / 12.0;
            canvas.line(point(t), point(t + 1.0 / 12.0), 0.7, colour, 0.14 + 0.45 * t * t);
        }
        let tip = point(1.0);
        canvas.glow(tip.0, tip.1, 9.0, colour, 1.0);
        canvas.dot(tip.0, tip.1, 1.6, [1.0; 3], 0.9);
    }
    // The base is drawn over the foot of the fibres, lit from one side.
    for i in 0..60 {
        let t = i as f32 / 60.0;
        let half = h * (0.035 + 0.09 * t);
        let y = base.1 - h * 0.012 + t * h * 0.19;
        for k in 0..24 {
            let u = k as f32 / 23.0 * 2.0 - 1.0;
            let shine = 0.18 + 0.6 * (1.0 - (u + 0.4).abs()).max(0.0).powi(3);
            canvas.rect(base.0 + u * half - half / 23.0, y, half / 11.0, h * 0.005, [shine, shine, shine * 1.15], 1.0);
        }
    }
    canvas.ellipse(base.0, base.1 - h * 0.012, h * 0.036, h * 0.01, tint, 1.0);
}

fn octa(faces: &mut Faces, size_now: f32, spin: f32, tip: f32, colour: crate::draw::Rgb, gap: f32) {
    for k in 0..8 {
        let sign = |bit: usize| if k >> bit & 1 == 1 { 1.0 } else { -1.0 };
        let (x, y, z) = (sign(0), sign(1), sign(2));
        // Each face stands a little out from the middle, leaving a window.
        let corners = [[x * size_now, 0.0, 0.0], [0.0, y * size_now, 0.0], [0.0, 0.0, z * size_now]];
        let middle = [x * size_now / 3.0, y * size_now / 3.0, z * size_now / 3.0];
        let placed = corners.map(|c| add(turned(std::array::from_fn(|i| middle[i] + (c[i] - middle[i]) * gap + middle[i] * 0.1), spin, tip), [0.0, 0.0, 6.0]));
        faces.add(&placed, colour);
    }
}

pub(crate) fn octahedra(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.06, 0.02, 0.1], [0.0, 0.0, 0.03]);
    let mut faces = Faces::default();
    for (i, (size_now, speed)) in [(2.2, 0.3), (1.35, -0.5), (0.7, 0.9)].into_iter().enumerate() {
        octa(&mut faces, size_now, time * speed, time * speed * 0.7, rainbow(i as f32 * 0.3 + time * 0.02), if i < 2 { 0.55 } else { 1.0 });
    }
    faces.paint(canvas, 16.0);
}

pub(crate) fn gyroscope(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.03, 0.05, 0.1], [0.0, 0.0, 0.02]);
    let mut faces = Faces::default();
    for (n, (radius, colour)) in [(2.1, [0.9, 0.75, 0.3]), (1.65, [0.75, 0.78, 0.85]), (1.2, [0.85, 0.45, 0.25])].into_iter().enumerate() {
        let at = |i: usize, r: f32, depth: f32| {
            let a = i as f32 / 40.0 * TAU;
            let mut p = [a.cos() * r, a.sin() * r, depth];
            // Each ring swings within the one outside it.
            for k in 0..=n {
                p = if k % 2 == 0 { turned(p, 0.0, time * (0.4 + 0.25 * k as f32)) } else { turned(p, time * (0.5 + 0.2 * k as f32), 0.0) };
            }
            add(turned(p, 0.5, -0.3), [0.0, 0.0, 6.0])
        };
        for i in 0..40 {
            faces.add(&[at(i, radius, -0.09), at(i + 1, radius, -0.09), at(i + 1, radius, 0.09), at(i, radius, 0.09)], colour);
            faces.add(&[at(i, radius - 0.16, 0.0), at(i + 1, radius - 0.16, 0.0), at(i + 1, radius, 0.0), at(i, radius, 0.0)], colour);
        }
    }
    faces.cube([0.0, 0.0, 6.0], [0.42; 3], time * 2.2, time * 1.7, [0.35, 0.6, 1.0]);
    faces.paint(canvas, 16.0);
}

pub(crate) fn solar_system(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.0, 0.0, 0.03], [0.0; 3]);
    let (w, h) = size(canvas);
    for i in 0..200 {
        canvas.dot(hash(i, 71) * w, hash(i, 72) * h, 0.8, [0.9; 3], 0.6);
    }
    // Years of the eight planets in Earth years; sizes are not to scale.
    const PLANETS: [(f32, f32, [f32; 3]); 8] = [(0.241, 0.010, [0.6, 0.56, 0.52]), (0.615, 0.016, [0.95, 0.8, 0.5]), (1.0, 0.017, [0.25, 0.55, 0.95]), (1.881, 0.013, [0.9, 0.4, 0.2]), (11.86, 0.042, [0.85, 0.7, 0.55]), (29.46, 0.035, [0.93, 0.83, 0.55]), (84.0, 0.025, [0.55, 0.85, 0.9]), (164.8, 0.024, [0.3, 0.45, 0.9])];
    let spot = |ring: usize, a: f32| {
        let r = 0.8 + ring as f32 * 0.52;
        add(turned([a.cos() * r, 0.0, a.sin() * r], 0.0, -0.52), [0.0, 0.0, 7.4])
    };
    let mut bodies = vec![([0.0, 0.0, 7.4], 0.07, [1.0, 0.8, 0.25], 9)];
    for (i, (year, big, colour)) in PLANETS.into_iter().enumerate() {
        for k in 0..100 {
            let a = seen(canvas, spot(i, k as f32 / 100.0 * TAU));
            canvas.line(a, seen(canvas, spot(i, (k + 1) as f32 / 100.0 * TAU)), 0.5, [0.35, 0.4, 0.6], 0.5);
        }
        bodies.push((spot(i, time / year * 0.8 + i as f32 * 2.1), big, colour, i));
    }
    bodies.sort_by(|a, b| b.0[2].total_cmp(&a.0[2]));
    for (p, big, colour, i) in bodies {
        let (x, y) = seen(canvas, p);
        let r = h * big * 7.4 / p[2];
        if i == 9 {
            canvas.glow(x, y, r * 2.4, colour, 0.8);
        }
        canvas.sphere(x, y, r, colour, (-1.0, -1.0));
        if i == 5 {
            for k in 0..60 {
                let a = k as f32 / 60.0 * TAU;
                canvas.dot(x + a.cos() * r * 1.8, y + a.sin() * r * 0.55, 1.2, [0.85, 0.78, 0.6], 0.9);
            }
        }
    }
}

/// The spots of a die face, on a grid from -1 to 1.
pub(crate) fn pips(value: u32) -> Vec<(f32, f32)> {
    let mut spots = Vec::new();
    if value % 2 == 1 {
        spots.push((0.0, 0.0));
    }
    if value >= 2 {
        spots.extend([(-0.5, -0.5), (0.5, 0.5)]);
    }
    if value >= 4 {
        spots.extend([(-0.5, 0.5), (0.5, -0.5)]);
    }
    if value == 6 {
        spots.extend([(-0.5, 0.0), (0.5, 0.0)]);
    }
    spots
}

pub(crate) fn dice(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.05, 0.2, 0.12], [0.01, 0.07, 0.05]);
    let (_, h) = size(canvas);
    // Opposite faces add up to seven.
    let sides: [(Point, Point, Point, u32); 6] = [
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1),
        ([0.0, 0.0, -1.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6),
        ([1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0], 2),
        ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0], 5),
        ([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0], 3),
        ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 4),
    ];
    for (n, x) in [-1.5f32, 1.5].into_iter().enumerate() {
        let (spin, tip) = (time * (0.9 + 0.3 * n as f32) + n as f32, time * (0.6 - 0.25 * n as f32));
        let place = |p: Point| add(turned(p, spin, tip), [x, (time * 1.7 + n as f32 * 2.0).sin() * 0.35, 6.0]);
        // A cube's faces can be drawn alone: those turned away are skipped.
        for (normal, right, up, value) in sides {
            let middle = place(normal);
            let centre = place([0.0; 3]);
            let out: Point = std::array::from_fn(|i| middle[i] - centre[i]);
            if out.iter().zip(middle).map(|(a, b)| a * b).sum::<f32>() >= 0.0 {
                continue;
            }
            let at = |a: f32, b: f32| place(std::array::from_fn(|i| normal[i] + right[i] * a + up[i] * b));
            let light = 0.45 + 0.55 * (out[1] * 0.6 - out[2] * 0.72 - out[0] * 0.35).abs();
            let flat: Vec<_> = [at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)].iter().map(|&p| seen(canvas, p)).collect();
            canvas.polygon(&flat, [0.96, 0.94, 0.88].map(|v| v * light), 1.0);
            for i in 0..4 {
                canvas.line(flat[i], flat[(i + 1) % 4], h * 0.004, [0.4, 0.38, 0.34], 1.0);
            }
            for (a, b) in pips(value) {
                let spot: Vec<_> = (0..14).map(|k| {
                    let t = k as f32 / 14.0 * TAU;
                    seen(canvas, at(a + t.cos() * 0.17, b + t.sin() * 0.17))
                }).collect();
                canvas.polygon(&spot, if value == 1 { [0.85, 0.1, 0.1] } else { [0.07; 3] }, 1.0);
            }
        }
    }
}

pub(crate) fn city_flight(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.02, 0.02, 0.12], [0.35, 0.12, 0.3]);
    let mut faces = Faces::default();
    let gone = time * 2.2;
    for n in 0..16 {
        let row = gone.floor() as i32 + n;
        let z = row as f32 - gone + 0.8;
        for x in -7..=7 {
            if x == 0 {
                continue;
            }
            let tall = 0.3 + 1.6 * hash(x, row) * hash(row, x + 40);
            faces.cube([x as f32 * 0.9, -2.2 + tall, z * 1.4], [0.32, tall, 0.45], 0.0, 0.0, rainbow(0.55 + 0.3 * hash(x + 9, row)).map(|v| v * 0.7 + 0.15));
        }
    }
    faces.paint(canvas, 24.0);
}

pub(crate) fn spring(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.1, 0.09, 0.12], [0.02, 0.02, 0.03]);
    let mut faces = Faces::default();
    let stretch = 1.0 + 0.45 * (time * 2.6).sin();
    let at = |i: usize, j: usize| {
        let (u, v) = (i as f32 / 240.0, j as f32 / 8.0 * TAU);
        let turn = u * 7.0 * TAU;
        let out = 1.0 + 0.14 * v.cos();
        let p = [out * turn.cos(), 2.0 - u * 3.2 * stretch + 0.14 * v.sin(), out * turn.sin()];
        add(turned(p, time * 0.3, -0.25), [0.0, 0.0, 6.5])
    };
    for i in 0..240 {
        for j in 0..8 {
            faces.add(&[at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], [0.7, 0.78, 0.9]);
        }
    }
    let end = 2.0 - 3.2 * stretch - 0.45;
    faces.cube(add(turned([0.0, end, 0.0], time * 0.3, -0.25), [0.0, 0.0, 6.5]), [0.55, 0.4, 0.55], time * 0.3, -0.25, [0.95, 0.4, 0.2]);
    faces.paint(canvas, 16.0);
}

pub(crate) fn point_sphere(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.0, 0.02, 0.06], [0.0; 3]);
    let (_, h) = size(canvas);
    // Points spread evenly by the golden angle, breathing in waves.
    let mut points: Vec<(Point, f32)> = (0..900)
        .map(|i| {
            let y = 1.0 - 2.0 * (i as f32 + 0.5) / 900.0;
            let a = i as f32 * 2.399_963;
            let wave = (y * 7.0 - time * 2.5).sin();
            let r = (2.0 + 0.22 * wave) * 1.0;
            let flat = (1.0 - y * y).sqrt();
            (add(turned([a.cos() * flat * r, y * r, a.sin() * flat * r], time * 0.35, 0.35), [0.0, 0.0, 6.0]), wave)
        })
        .collect();
    points.sort_by(|a, b| b.0[2].total_cmp(&a.0[2]));
    for (p, wave) in points {
        let (x, y) = seen(canvas, p);
        let near = (2.2 - p[2] / 4.5).clamp(0.2, 1.0);
        canvas.dot(x, y, h * 0.035 / p[2], rainbow(0.55 + wave * 0.12).map(|v| v * near), 1.0);
    }
}

/// A cube of little cubes, one slice turning a quarter at a time.
pub(crate) fn twisty_cube(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.12, 0.12, 0.18], [0.02, 0.02, 0.05]);
    let mut faces = Faces::default();
    let turn = (time / 1.6) as i32;
    let part = ((time / 1.6).fract() * 1.4).min(1.0);
    let angle = part * part * (3.0 - 2.0 * part) * TAU / 4.0;
    let (axis, slice) = ((hash(turn, 81) * 3.0) as usize % 3, (hash(turn, 82) * 3.0) as i32 % 3 - 1);
    let colours = [[0.9, 0.12, 0.1], [1.0, 0.5, 0.05], [0.95, 0.95, 0.95], [1.0, 0.85, 0.1], [0.1, 0.65, 0.25], [0.1, 0.3, 0.85]];
    for x in -1..=1 {
        for y in -1..=1 {
            for z in -1..=1 {
                let here = [x, y, z];
                // Every sticker sits on the outside of its little cube.
                for (side, &sticker) in colours.iter().enumerate() {
                    let (dir, sign) = (side / 2, if side % 2 == 0 { 1 } else { -1 });
                    let outer = here[dir] == sign;
                    let (u, v) = ((dir + 1) % 3, (dir + 2) % 3);
                    let corner = |a: f32, b: f32, lift: f32| {
                        let mut p = [x as f32, y as f32, z as f32];
                        p[dir] += sign as f32 * lift;
                        p[u] += a;
                        p[v] += b;
                        if here[axis] == slice {
                            let (i, j) = ((axis + 1) % 3, (axis + 2) % 3);
                            let (s, c) = angle.sin_cos();
                            (p[i], p[j]) = (p[i] * c - p[j] * s, p[i] * s + p[j] * c);
                        }
                        let p = [p[0] * 0.72, p[1] * 0.72, p[2] * 0.72];
                        add(turned(p, time * 0.3, 0.55), [0.0, 0.0, 7.0])
                    };
                    faces.add(&[corner(-0.49, -0.49, 0.48), corner(0.49, -0.49, 0.48), corner(0.49, 0.49, 0.48), corner(-0.49, 0.49, 0.48)], [0.06; 3]);
                    if outer {
                        faces.add(&[corner(-0.4, -0.4, 0.52), corner(0.4, -0.4, 0.52), corner(0.4, 0.4, 0.52), corner(-0.4, 0.4, 0.52)], sticker);
                    }
                }
            }
        }
    }
    faces.paint(canvas, 18.0);
}

pub(crate) fn cube_spiral(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.07, 0.03, 0.09], [0.0, 0.0, 0.02]);
    let mut faces = Faces::default();
    for i in 0..110 {
        let out = (i as f32 / 110.0 + time * 0.03).fract();
        let a = out * TAU * 4.0 + time * 0.5;
        let r = 0.25 + out * 2.4;
        let at = turned([a.cos() * r, out * 2.6 - 1.3, a.sin() * r], 0.0, -0.75);
        let side = 0.06 + out * 0.17;
        faces.cube(add(at, [0.0, 0.0, 5.6]), [side; 3], a, -0.75, rainbow(out + time * 0.02));
    }
    faces.paint(canvas, 16.0);
}

pub(crate) fn shards(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.02, 0.04, 0.09], [0.0; 3]);
    let mut faces = Faces::default();
    for i in 0..320 {
        let height = (hash(i, 91) + time * 0.06).fract();
        let r = 0.3 + height * height * 2.4 + hash(i, 92) * 0.3;
        let a = hash(i, 93) * TAU + time * (2.2 - height * 1.5);
        let middle = [a.cos() * r, height * 4.0 - 2.0, a.sin() * r];
        let corners: [Point; 3] = std::array::from_fn(|k| {
            let spin = time * (1.0 + hash(i, 94) * 3.0) + k as f32 * 2.1;
            let local = [spin.cos() * 0.2, spin.sin() * 0.2, (spin * 0.7).sin() * 0.14];
            add(turned(add(middle, local), 0.0, -0.3), [0.0, 0.0, 6.0])
        });
        faces.add(&corners, rainbow(0.52 + height * 0.3));
    }
    faces.paint(canvas, 16.0);
}

/// Flying through an endless scaffold of small cubes.
pub(crate) fn cube_flight(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.02, 0.03, 0.09], [0.0, 0.0, 0.02]);
    let mut faces = Faces::default();
    let roll = time * 0.12;
    let gone = (time * 1.6).rem_euclid(2.0);
    for x in -3..=3 {
        for y in -3..=3 {
            for z in 0..9 {
                // The middle lane is kept clear for the eye.
                if x == 0 && y == 0 {
                    continue;
                }
                let p = [x as f32 * 1.7, y as f32 * 1.7, z as f32 * 2.0 - gone + 0.8];
                let (s, c) = roll.sin_cos();
                let at = [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]];
                faces.cube(at, [0.17; 3], 0.0, 0.0, rainbow(0.5 + (x * x + y * y) as f32 * 0.035));
            }
        }
    }
    faces.paint(canvas, 19.0);
}

/// Rings linked through one another into a turning loop.
pub(crate) fn chain(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.1, 0.08, 0.06], [0.02, 0.01, 0.01]);
    const LINKS: usize = 18;
    let mut faces = Faces::default();
    for link in 0..LINKS {
        let round = link as f32 / LINKS as f32 * TAU + time * 0.3;
        let at = |i: usize, j: usize| {
            let (u, v) = (i as f32 / 18.0 * TAU, j as f32 / 7.0 * TAU);
            let r = 0.5 + 0.11 * v.cos();
            let (along, across, thick) = (r * u.cos(), r * u.sin(), 0.11 * v.sin());
            // Every other link stands at right angles to its neighbours.
            let local = if link % 2 == 0 { [along, across, thick] } else { [along, thick, across] };
            let (s, c) = (round + TAU / 4.0).sin_cos();
            let p = [local[0] * c - local[2] * s + round.cos() * 2.1, local[1], local[0] * s + local[2] * c + round.sin() * 2.1];
            add(turned(p, 0.0, -0.62), [0.0, 0.0, 5.6])
        };
        for i in 0..18 {
            for j in 0..7 {
                faces.add(&[at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], if link % 2 == 0 { [1.0, 0.8, 0.3] } else { [0.85, 0.87, 0.95] });
            }
        }
    }
    faces.paint(canvas, 16.0);
}

/// A banded planet with its ring of ice and a moon going round.
pub(crate) fn saturn(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.0, 0.0, 0.03], [0.02, 0.01, 0.05]);
    let (w, h) = size(canvas);
    for i in 0..220 {
        canvas.dot(hash(i, 101) * w, hash(i, 102) * h, 0.8, [0.9; 3], 0.55);
    }
    let place = |p: Point| add(turned(p, 0.0, -0.36), [0.0, 0.0, 6.0]);
    let mut faces = Faces::default();
    let ball = |i: usize, j: usize| {
        let (a, b) = (i as f32 / 36.0 * TAU + time * 0.25, j as f32 / 20.0 * std::f32::consts::PI);
        place([1.35 * b.sin() * a.cos(), 1.28 * b.cos(), 1.35 * b.sin() * a.sin()])
    };
    for i in 0..36 {
        for j in 0..20 {
            let band: [f32; 3] = [[0.93f32, 0.82, 0.6], [0.8, 0.65, 0.45], [0.97, 0.9, 0.72], [0.72, 0.55, 0.4]][(hash(j as i32, 5) * 3.99) as usize];
            let storm = if j == 12 && i < 4 { 1.2 } else { 1.0 };
            faces.add(&[ball(i, j), ball(i + 1, j), ball(i + 1, j + 1), ball(i, j + 1)], band.map(|c| (c * storm).min(1.0)));
        }
    }
    let rim = |i: usize, r: f32| {
        let a = i as f32 / 72.0 * TAU + time * 0.4;
        place([a.cos() * r, 0.0, a.sin() * r])
    };
    for (band, (inner, outer)) in [(1.75f32, 1.98f32), (2.02, 2.42), (2.52, 2.72)].into_iter().enumerate() {
        for i in 0..72 {
            let shade: f32 = 0.75 + 0.35 * hash(i as i32, band as i32);
            faces.add(&[rim(i, inner), rim(i + 1, inner), rim(i + 1, outer), rim(i, outer)], [0.85, 0.78, 0.68].map(|c| (c * shade).min(1.0)));
        }
    }
    let a = time * 0.55;
    let moon = place([a.cos() * 3.3, 0.1, a.sin() * 3.3]);
    let spot = seen(canvas, moon);
    let behind = moon[2] > 6.0;
    let draw_moon = |canvas: &mut Canvas| canvas.sphere(spot.0, spot.1, h * 0.17 / moon[2], [0.75, 0.75, 0.8], (-1.0, -1.0));
    if behind {
        draw_moon(canvas);
    }
    faces.paint(canvas, 26.0);
    if !behind {
        draw_moon(canvas);
    }
}

pub(crate) fn pyramids(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.25, 0.35, 0.65], [0.98, 0.65, 0.35]);
    let (w, h) = size(canvas);
    canvas.glow(w * 0.7, h * 0.3, h * 0.25, [1.0, 0.85, 0.5], 0.9);
    canvas.rect(0.0, h * 0.5, w, h * 0.5, [0.8, 0.6, 0.35], 1.0);
    let mut faces = Faces::default();
    let gone = time * 1.2;
    for n in 0..14 {
        let row = gone.floor() as i32 + n;
        let z = (row as f32 - gone) * 2.2 + 1.5;
        for side in [-1.0f32, 1.0] {
            let x = side * (2.0 + 3.5 * hash(row, side as i32 + 3));
            let big = 0.6 + 1.1 * hash(row, side as i32 + 7);
            let base = [[x - big, -1.4, z - big], [x + big, -1.4, z - big], [x + big, -1.4, z + big], [x - big, -1.4, z + big]];
            let tip = [x, -1.4 + big * 1.25, z];
            for i in 0..4 {
                faces.add(&[base[i], base[(i + 1) % 4], tip], [0.95, 0.75, 0.42]);
            }
        }
    }
    faces.paint(canvas, 46.0);
}

/// A carousel with horses rising and falling.
pub(crate) fn carousel(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.04, 0.03, 0.12], [0.2, 0.08, 0.18]);
    let (_, h) = size(canvas);
    let place = |p: Point| add(turned(p, 0.0, -0.3), [0.0, -0.15, 7.0]);
    let at = |a: f32, r: f32, y: f32| place([a.cos() * r, y, a.sin() * r]);
    let mut floor = Faces::default();
    let mut roof = Faces::default();
    for i in 0..24 {
        let (a, b) = (i as f32 / 24.0 * TAU + time * 0.5, (i + 1) as f32 / 24.0 * TAU + time * 0.5);
        let stripe = if i % 2 == 0 { [0.95, 0.15, 0.2] } else { [0.98, 0.93, 0.85] };
        floor.add(&[place([0.0, -1.3, 0.0]), at(a, 2.6, -1.3), at(b, 2.6, -1.3)], if i % 2 == 0 { [0.6, 0.4, 0.25] } else { [0.5, 0.32, 0.2] });
        floor.add(&[at(a, 2.6, -1.3), at(b, 2.6, -1.3), at(b, 2.6, -1.55), at(a, 2.6, -1.55)], [0.95, 0.75, 0.3]);
        roof.add(&[place([0.0, 2.2, 0.0]), at(a, 2.7, 1.25), at(b, 2.7, 1.25)], stripe);
        roof.add(&[at(a, 2.7, 1.25), at(b, 2.7, 1.25), at(b, 2.7, 1.02), at(a, 2.7, 1.02)], stripe);
    }
    floor.paint(canvas, 18.0);
    let mut riders: Vec<(Point, f32, usize)> = (0..8)
        .map(|i| {
            let a = i as f32 / 8.0 * TAU + time * 0.5;
            (at(a, 2.0, -0.35 + 0.35 * (time * 2.6 + i as f32 * 1.6).sin()), a, i)
        })
        .collect();
    riders.sort_by(|a, b| b.0[2].total_cmp(&a.0[2]));
    let pole = seen(canvas, place([0.0, -1.3, 0.0]));
    canvas.line(pole, seen(canvas, place([0.0, 1.2, 0.0])), h * 0.03, [0.85, 0.65, 0.3], 1.0);
    for (p, a, i) in riders {
        let (x, y) = seen(canvas, p);
        let s = h * 0.95 / p[2];
        canvas.line((x, seen(canvas, at(a, 2.0, 1.1)).1), (x, seen(canvas, at(a, 2.0, -1.3)).1), s * 0.035, [0.98, 0.85, 0.45], 1.0);
        // Which way the horse faces as it goes round.
        let face = if a.sin() > 0.0 { -1.0 } else { 1.0 };
        let colour = rainbow(i as f32 / 8.0).map(|c| c * 0.5 + 0.5);
        canvas.ellipse(x, y, s * 0.36, s * 0.17, colour, 1.0);
        canvas.line((x + face * s * 0.24, y - s * 0.05), (x + face * s * 0.44, y - s * 0.35), s * 0.09, colour, 1.0);
        canvas.ellipse(x + face * s * 0.52, y - s * 0.37, s * 0.15, s * 0.09, colour, 1.0);
        for leg in [-0.24, -0.08, 0.1, 0.26] {
            canvas.line((x + s * leg, y + s * 0.08), (x + s * (leg + 0.07 * face), y + s * 0.42), s * 0.035, colour, 1.0);
        }
        canvas.line((x - face * s * 0.34, y - s * 0.05), (x - face * s * 0.52, y + s * 0.16), s * 0.06, [0.25, 0.15, 0.1], 1.0);
    }
    roof.paint(canvas, 18.0);
    for i in 0..28 {
        let a = i as f32 / 28.0 * TAU + time * 0.5;
        if a.sin() < 0.35 {
            let (x, y) = seen(canvas, at(a, 2.72, 1.02));
            let lit = (i + (time * 6.0) as i32) % 2 == 0;
            canvas.glow(x, y, h * 0.022, [1.0, 0.9, 0.5], if lit { 1.0 } else { 0.3 });
        }
    }
}

pub(crate) fn stairs(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.06, 0.08, 0.14], [0.01, 0.01, 0.03]);
    let mut faces = Faces::default();
    let climb = (time * 1.3).fract();
    for n in -16..18 {
        let k = n as f32 - climb;
        let a = k * 0.42 + time * 0.1;
        let y = k * 0.2;
        let at = |angle: f32, r: f32, up: f32| add(turned([angle.cos() * r, y + up, angle.sin() * r], 0.0, -0.3), [0.0, 0.0, 6.4]);
        let colour = rainbow(0.55 + (n + (time * 1.3) as i32) as f32 * 0.018);
        faces.add(&[at(a, 0.3, 0.0), at(a, 2.0, 0.0), at(a + 0.4, 2.0, 0.0), at(a + 0.4, 0.3, 0.0)], colour);
        faces.add(&[at(a, 0.3, -0.17), at(a, 2.0, -0.17), at(a, 2.0, 0.0), at(a, 0.3, 0.0)], colour);
        faces.add(&[at(a, 2.0, -0.17), at(a + 0.4, 2.0, -0.17), at(a + 0.4, 2.0, 0.0), at(a, 2.0, 0.0)], colour);
        faces.add(&[at(a, 0.22, -0.2), at(a + 0.42, 0.22, -0.2), at(a + 0.42, 0.22, 0.2), at(a, 0.22, 0.2)], [0.75, 0.76, 0.82]);
    }
    faces.paint(canvas, 16.0);
}

/// Four pistons on a crankshaft, each a half turn from the next but one.
pub(crate) fn pistons(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.12, 0.13, 0.17], [0.03, 0.03, 0.05]);
    let (_, h) = size(canvas);
    let turn = time * 2.4;
    let place = |p: Point| add(turned(p, 0.38, -0.2), [0.0, 0.0, 7.0]);
    let line = |canvas: &mut Canvas, a: Point, b: Point, wide: f32, colour: [f32; 3]| {
        let (p, q) = (place(a), place(b));
        // A bar with round ends: far cheaper than a thick line at this width.
        let (from, to, thick) = (seen(canvas, p), seen(canvas, q), h * wide / p[2]);
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let long = dx.hypot(dy).max(0.001);
        let (ox, oy) = (-dy / long * thick / 2.0, dx / long * thick / 2.0);
        canvas.polygon(&[(from.0 + ox, from.1 + oy), (to.0 + ox, to.1 + oy), (to.0 - ox, to.1 - oy), (from.0 - ox, from.1 - oy)], colour, 1.0);
        canvas.dot(from.0, from.1, thick / 2.0, colour, 1.0);
        canvas.dot(to.0, to.1, thick / 2.0, colour, 1.0);
    };
    line(canvas, [-3.2, -1.5, 0.0], [3.2, -1.5, 0.0], 0.55, [0.45, 0.47, 0.55]);
    // As an in-line four: the outer pair moves against the inner pair.
    for (i, phase) in [0.0f32, 0.5, 0.5, 0.0].into_iter().enumerate().rev() {
        let x = (i as f32 - 1.5) * 1.55;
        let a = turn + phase * TAU;
        let pin = [x, -1.5 + 0.5 * a.cos(), 0.5 * a.sin()];
        // The rod keeps its length, which sets where the piston is.
        let top = pin[1] + (1.7f32 * 1.7 - pin[2] * pin[2]).sqrt();
        line(canvas, [x, -1.5, 0.0], pin, 0.42, [0.6, 0.62, 0.7]);
        line(canvas, pin, [x, top, 0.0], 0.3, [0.8, 0.82, 0.88]);
        for side in [-0.66, 0.66] {
            line(canvas, [x + side, -0.1, 0.0], [x + side, 1.75, 0.0], 0.09, [0.35, 0.37, 0.45]);
        }
        let mut head = Faces::default();
        head.cube(place([x, top + 0.3, 0.0]), [0.55, 0.36, 0.55], 0.38, -0.2, [0.85, 0.87, 0.95]);
        head.paint(canvas, 20.0);
        // The spark as a piston reaches the top, every second turn.
        if a.cos() > 0.93 && ((turn + phase * TAU) / TAU).round() as i64 % 2 == i as i64 / 2 {
            let p = place([x, 1.85, 0.0]);
            let at = seen(canvas, p);
            canvas.glow(at.0, at.1, h * 3.5 / p[2] * 0.2, [1.0, 0.65, 0.2], 1.0);
        }
    }
}

/// A clover-leaf knot made of a thick tube.
pub(crate) fn trefoil(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.08, 0.02, 0.1], [0.01, 0.0, 0.03]);
    let mut faces = Faces::default();
    let spine = |u: f32| [0.75 * (u.sin() + 2.0 * (2.0 * u).sin()), 0.75 * (u.cos() - 2.0 * (2.0 * u).cos()), -0.75 * (3.0 * u).sin()];
    let norm = |v: Point| {
        let l = v.iter().map(|a| a * a).sum::<f32>().sqrt().max(1e-5);
        v.map(|a| a / l)
    };
    let cross = |a: Point, b: Point| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let at = |i: usize, j: usize| {
        let u = (i % 150) as f32 / 150.0 * TAU;
        let (here, next) = (spine(u), spine(u + 0.01));
        let along = norm(std::array::from_fn(|k| next[k] - here[k]));
        let side = norm(cross(along, [0.0, 0.0, 1.0]));
        let up = cross(along, side);
        let v = j as f32 / 10.0 * TAU;
        let p: Point = std::array::from_fn(|k| here[k] + 0.36 * (side[k] * v.cos() + up[k] * v.sin()));
        add(turned(p, time * 0.45, time * 0.25), [0.0, 0.0, 7.0])
    };
    for i in 0..150 {
        for j in 0..10 {
            faces.add(&[at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)], rainbow(i as f32 / 150.0 - time * 0.08));
        }
    }
    faces.paint(canvas, 18.0);
}

pub(crate) fn crystals(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.03, 0.06, 0.12], [0.0, 0.01, 0.03]);
    let (w, h) = size(canvas);
    canvas.glow(w / 2.0, h * 0.62, h * 0.55, [0.25, 0.55, 0.9], 0.45);
    let mut faces = Faces::default();
    let place = |p: Point| add(turned(p, time * 0.3, -0.3), [0.0, -0.5, 6.0]);
    for i in 0..15 {
        // A six-sided prism with a point, leaning out from the middle.
        let around = i as f32 * 2.399_963;
        let out = (i as f32 / 15.0).sqrt();
        let lean = out * 0.75;
        let long = 2.6 - out * 1.5 + hash(i, 111) * 0.4;
        let thick = 0.19 + 0.08 * hash(i, 112);
        let axis = [around.cos() * lean.sin(), lean.cos(), around.sin() * lean.sin()];
        let foot = [around.cos() * out * 0.7, -0.9, around.sin() * out * 0.7];
        let ring = |k: usize, up: f32| {
            let a = k as f32 / 6.0 * TAU;
            place([foot[0] + axis[0] * up + a.cos() * thick, foot[1] + axis[1] * up, foot[2] + axis[2] * up + a.sin() * thick])
        };
        let tip = place(std::array::from_fn(|k| foot[k] + axis[k] * (long + 0.4)));
        let shine = 0.85 + 0.15 * (time * 2.0 + i as f32).sin();
        let colour = rainbow(0.48 + hash(i, 113) * 0.3).map(|c| (c * 0.7 + 0.3) * shine);
        for k in 0..6 {
            faces.add(&[ring(k, 0.0), ring(k + 1, 0.0), ring(k + 1, long), ring(k, long)], colour);
            faces.add(&[ring(k, long), ring(k + 1, long), tip], colour);
        }
    }
    faces.paint(canvas, 15.0);
}

/// Balls bouncing inside a glass box.
pub(crate) fn box_balls(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.07, 0.07, 0.11], [0.01, 0.01, 0.03]);
    let (_, h) = size(canvas);
    let place = |p: Point| add(turned(p, (time * 0.2).sin() * 0.5, -0.32), [0.0, 0.0, 7.2]);
    let corner = |i: usize| place(std::array::from_fn(|k| if i >> k & 1 == 1 { 2.0 } else { -2.0 }));
    for i in 0..5 {
        let z = -2.0 + i as f32;
        for (a, b) in [([-2.0, -2.0, z], [2.0, -2.0, z]), ([z, -2.0, -2.0], [z, -2.0, 2.0])] {
            canvas.line(seen(canvas, place(a)), seen(canvas, place(b)), 0.6, [0.35, 0.45, 0.65], 0.7);
        }
    }
    let mut balls: Vec<(Point, f32, usize)> = (0..11)
        .map(|i| {
            let n = i as i32;
            let r = 0.22 + 0.2 * hash(n, 121);
            let room = 4.0 - 2.0 * r;
            let p = std::array::from_fn(|k| crate::draw::fold(hash(n, 122 + k as i32) * 9.0 + time * (0.8 + 1.6 * hash(n, 126 + k as i32)), room) - room / 2.0);
            (place(p), r, i)
        })
        .collect();
    balls.sort_by(|a, b| b.0[2].total_cmp(&a.0[2]));
    for (p, r, i) in balls {
        let (x, y) = seen(canvas, p);
        canvas.sphere(x, y, h * 1.1 * r / p[2], rainbow(i as f32 / 11.0), (-1.0, -1.0));
    }
    for i in 0..8 {
        for bit in [1, 2, 4] {
            if i & bit == 0 {
                canvas.line(seen(canvas, corner(i)), seen(canvas, corner(i | bit)), 1.0, [0.6, 0.8, 1.0], 0.8);
            }
        }
    }
}
