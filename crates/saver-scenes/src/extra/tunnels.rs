//! Flights down tunnels.

use super::space::{seen, Faces};
use crate::anim::size;
use crate::art::{cloud, mix, Backdrop};
use crate::draw::{rainbow, Rgb};
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

/// The shape of a tunnel's cross-section: how far out a point is.
type Across = fn(f32, f32) -> f32;

fn round(x: f32, y: f32) -> f32 {
    x.hypot(y)
}

fn square(x: f32, y: f32) -> f32 {
    x.abs().max(y.abs())
}

fn hexagon(x: f32, y: f32) -> f32 {
    y.abs().max(x.abs() * 0.866 + y.abs() * 0.5)
}

/// Colours a wall from the distance along it and the way round it, both
/// growing as the flight goes on, with how near the point is from 0 to 1.
fn bore(time: f32, canvas: &mut Canvas, shape: Across, speed: f32, wall: impl Fn(f32, f32, f32) -> Rgb) {
    let wide = canvas.width as f32 / canvas.height as f32;
    // The far end swings as if the tunnel bends.
    let bend = ((time * 0.31).sin() * 0.3, (time * 0.23).cos() * 0.2);
    canvas.paint(|x, y| {
        let (mut x, mut y) = ((x - 0.5) * wide, y - 0.5);
        let far = 1.0 - shape(x, y).min(1.0);
        x -= bend.0 * far * far;
        y -= bend.1 * far * far;
        let out = shape(x, y).max(0.004);
        let deep = 0.32 / out + time * speed;
        let round = y.atan2(x) / TAU + 0.5;
        wall(deep, round, (out * 2.2).min(1.0))
    });
}

pub(crate) fn stone(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 1.4, |deep, turn, near| {
        let row = (deep * 3.0).floor();
        let along = turn * 28.0 + if row as i32 % 2 == 0 { 0.0 } else { 0.5 };
        let mortar = (along.fract() < 0.06) || (deep * 3.0).fract() < 0.1;
        let shade = 0.75 + 0.35 * hash(row as i32, along.floor() as i32 % 28) + 0.25 * (cloud(turn * 90.0, deep * 9.0) - 0.5);
        let brick = [0.62, 0.55, 0.45].map(|v| v * shade * if mortar { 0.6 } else { 1.0 });
        // A pale light waits at the far end.
        mix([0.72, 0.7, 0.66], brick, (near * 1.5).min(1.0))
    });
}

pub(crate) fn checker(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 1.6, |deep, turn, near| {
        let odd = ((deep * 4.0).floor() + (turn * 20.0 + time * 0.3).floor()) as i64 % 2 == 0;
        let colour = if odd { rainbow(deep * 0.06) } else { [0.05; 3] };
        colour.map(|v| v * near)
    });
}

pub(crate) fn hex(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, hexagon, 1.2, |deep, turn, near| {
        let edge = ((deep * 2.5).fract() - 0.5).abs().max(((turn * 6.0).fract() - 0.5).abs());
        let glow = ((edge - 0.4) * 10.0).clamp(0.0, 1.0);
        mix([0.01, 0.03, 0.08], rainbow(0.5 + (deep * 2.5).floor() * 0.04), glow).map(|v| v * near)
    });
}

pub(crate) fn magma(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 0.9, |deep, turn, near| {
        // Sampled round a circle so that the wall has no seam.
        let a = turn * TAU;
        let rough = cloud(a.cos() * 3.0 + deep * 2.0, a.sin() * 3.0 + deep * 2.0);
        let crack = (1.0 - (rough - 0.5).abs() * 7.0).clamp(0.0, 1.0);
        let rock = [0.16, 0.08, 0.06].map(|v| v * (0.5 + rough));
        let hot = [1.0, 0.35 + 0.3 * (deep * 3.0 - time * 2.0).sin().abs(), 0.05];
        mix(rock.map(|v| v * near), hot, crack * (0.35 + 0.65 * near))
    });
}

pub(crate) fn twist(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 1.1, |deep, turn, near| {
        let band = turn * 8.0 + deep * 1.3;
        let soft = 0.5 + 0.5 * (band * TAU).sin();
        mix(rainbow(band.floor() / 8.0 + time * 0.03), [0.02; 3], 1.0 - soft).map(|v| v * near)
    });
}

pub(crate) fn corridor(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, square, 1.3, |deep, turn, near| {
        let along = ((deep * 3.0).fract() - 0.5).abs();
        let across = ((turn * 32.0).fract() - 0.5).abs();
        let line = ((along.max(across) - 0.43) * 16.0).clamp(0.0, 1.0);
        let door = (deep * 0.375).fract() < 0.03;
        let colour = if door { [0.1, 1.0, 0.95] } else { [1.0, 0.15, 0.75] };
        mix([0.04, 0.0, 0.09], colour, if door { 1.0 } else { line }).map(|v| v * near)
    });
}

pub(crate) fn blocks(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0; 3]);
    let mut faces = Faces::default();
    let centre = |z: f32| (((z + time * 2.0) * 0.12).sin() * z * 0.09, ((z + time * 2.0) * 0.09).cos() * z * 0.06);
    let first = (time * 2.0 / 0.9).floor() as i64;
    let hue = (time * 0.012 + 0.36).fract();
    for ring in 0..24 {
        let number = first + ring;
        let z = number as f32 * 0.9 - time * 2.0 + 0.4;
        let (cx, cy) = centre(z);
        for i in 0..14 {
            let a = (i as f32 + 0.5 * (number % 2) as f32) / 14.0 * TAU + time * 0.15;
            let shade = 0.55 + 0.45 * hash(number as i32, i);
            // Each plate lies along the wall, turned to face the middle.
            let (s, c) = a.sin_cos();
            let at = |side: f32, along: f32| [cx + c * 2.0 - s * side, cy + s * 2.0 + c * side, z + along];
            faces.add(&[at(-0.36, -0.34), at(0.36, -0.34), at(0.36, 0.34), at(-0.36, 0.34)], rainbow(hue).map(|v| (v * 0.6 + 0.12) * shade * 1.2));
        }
    }
    faces.paint(canvas, 24.0);
}

pub(crate) fn wire(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0, 0.0, 0.02]);
    const SIDES: usize = 16;
    let centre = |z: f32| (((z + time * 3.0) * 0.17).sin() * z * 0.12, ((z + time * 3.0) * 0.13).cos() * z * 0.08);
    let offset = 1.0 - (time * 3.0).rem_euclid(1.0);
    let ring = |n: usize| {
        let z = n as f32 + offset;
        let (cx, cy) = centre(z);
        std::array::from_fn::<_, SIDES, _>(|i| {
            let a = i as f32 / SIDES as f32 * TAU;
            [cx + a.cos() * 1.5, cy + a.sin() * 1.5, z]
        })
    };
    for n in (0..30).rev() {
        let (near, far) = (ring(n), ring(n + 1));
        let fade = 1.0 - n as f32 / 30.0;
        let colour = rainbow(0.3 + n as f32 * 0.012);
        for i in 0..SIDES {
            let a = seen(canvas, near[i]);
            canvas.line(a, seen(canvas, near[(i + 1) % SIDES]), 0.8, colour, fade);
            canvas.line(a, seen(canvas, far[i]), 0.6, colour, fade * 0.7);
        }
    }
}

pub(crate) fn rings(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.01, 0.0, 0.03]);
    let (_, h) = size(canvas);
    for n in (0..18).rev() {
        let number = (time * 1.6).floor() as i32 + n;
        let z = number as f32 - time * 1.6 + 0.35;
        let at = ((number as f32 * 0.55).sin() * z * 0.11, (number as f32 * 0.4).cos() * z * 0.08);
        let colour = rainbow(number as f32 * 0.07);
        let bright = (1.0 - z / 18.0).clamp(0.0, 1.0);
        for i in 0..90 {
            let a = i as f32 / 90.0 * TAU;
            let p = seen(canvas, [at.0 + a.cos() * 1.1, at.1 + a.sin() * 1.1, z]);
            canvas.dot(p.0, p.1, (h * 0.012 / z).min(9.0), colour, bright);
        }
    }
}

pub(crate) fn warp(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0, 0.0, 0.03]);
    let (w, h) = size(canvas);
    canvas.glow(w / 2.0, h / 2.0, h * 0.3, [0.4, 0.6, 1.0], 0.7);
    for i in 0..520 {
        let a = hash(i, 1) * TAU + time * 0.12;
        let radius = 0.8 + hash(i, 2) * 0.9;
        let z = 16.0 * (1.0 - (hash(i, 3) + time * 0.28).fract()) + 0.3;
        let at = |z: f32| seen(canvas, [(a + z * PI * 0.01).cos() * radius, (a + z * PI * 0.01).sin() * radius, z]);
        let (from, to) = (at(z + 0.7), at(z));
        canvas.line(from, to, (1.6 / z).clamp(0.5, 2.4), mix(rainbow(0.55 + hash(i, 4) * 0.25), [1.0; 3], 0.4), (1.0 - z / 16.0).max(0.0));
    }
}

fn triangle(x: f32, y: f32) -> f32 {
    (y).max(x.abs() * 0.866 - y * 0.5) * 1.5
}

fn star(x: f32, y: f32) -> f32 {
    x.hypot(y) * (1.0 + 0.28 * (y.atan2(x) * 5.0).cos())
}

pub(crate) fn triangles(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, triangle, 1.2, |deep, turn, near| {
        let band = (deep * 3.0).fract();
        let lit = if band < 0.18 { 1.0 } else { 0.12 + 0.1 * ((turn * 24.0).fract() - 0.5).abs() };
        rainbow(0.08 + (deep * 3.0).floor() * 0.045).map(|v| v * lit * near)
    });
}

pub(crate) fn starry(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, star, 1.0, |deep, turn, near| {
        let odd = ((deep * 3.0).floor() + (turn * 10.0).floor()) as i64 % 2 == 0;
        let colour = if odd { [1.0, 0.82, 0.25] } else { [0.45, 0.1, 0.5] };
        colour.map(|v| v * near)
    });
}

pub(crate) fn ice(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 0.8, |deep, turn, near| {
        let a = turn * TAU;
        let rough = cloud(a.cos() * 4.0 + deep * 3.0, a.sin() * 4.0 + deep * 3.0);
        let facet = ((rough * 8.0).floor() / 8.0).clamp(0.0, 1.0);
        let wall = mix([0.05, 0.2, 0.45], [0.85, 0.97, 1.0], facet * 1.4 - 0.2);
        mix([0.9, 0.97, 1.0], wall, (near * 1.6).min(1.0))
    });
}

pub(crate) fn traces(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 1.1, |deep, turn, near| {
        let (column, along) = ((turn * 40.0).floor() as i32, deep * 4.0);
        let lane = ((turn * 40.0).fract() - 0.5).abs() < 0.16;
        let on = hash(column, (along * 0.5).floor() as i32) > 0.45;
        let pad = ((turn * 40.0).fract() - 0.5).abs() < 0.34 && (along.fract() - 0.5).abs() < 0.14 && hash(column, along.floor() as i32) > 0.8;
        let colour = if pad { [1.0, 0.8, 0.3] } else if lane && on { [0.2, 0.95, 0.5] } else { [0.01, 0.12, 0.08] };
        colour.map(|v| v * near)
    });
}

pub(crate) fn honeycomb(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 1.0, |deep, turn, near| {
        // Two offset lattices; the nearer middle owns the point.
        let (u, v) = (turn * 16.0, deep * 4.0 / 1.732);
        let cell = |dx: f32| (u - (u - dx).round() - dx, (v - (v - dx).round() - dx) * 1.732);
        let (a, b) = (cell(0.0), cell(0.5));
        let p = if a.0.hypot(a.1) < b.0.hypot(b.1) { a } else { b };
        let edge = p.0.abs().max(p.0.abs() * 0.5 + p.1.abs() * 0.866);
        let wall = if edge > 0.42 { [0.25, 0.12, 0.02] } else { mix([1.0, 0.75, 0.15], [0.7, 0.4, 0.02], edge * 2.0) };
        wall.map(|v| v * near)
    });
}

pub(crate) fn spectrum(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 1.3, |deep, _, near| {
        let ring = deep * 2.0;
        let soft = 0.35 + 0.65 * (ring.fract() * PI).sin();
        rainbow(ring.floor() / 12.0).map(|v| v * soft * near)
    });
}

pub(crate) fn data(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 0.7, |deep, turn, near| {
        let column = (turn * 72.0).floor() as i32;
        // Each column carries blocks at its own pace.
        let along = deep * 7.0 + time * (1.0 + 4.0 * hash(column, 1));
        let bright = 1.0 - (along * 0.12 + hash(column, 2)).fract();
        let block = along.fract() > 0.2 && ((turn * 72.0).fract() - 0.5).abs() < 0.33 && hash(column, along.floor() as i32) > 0.35;
        let colour = if block { [0.2, 0.95, 0.75] } else { [0.0, 0.04, 0.08] };
        colour.map(|v| v * near * if block { bright } else { 1.0 })
    });
}

/// Square frames turning, one behind the next.
pub(crate) fn gates(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.01, 0.0, 0.03]);
    let (_, h) = size(canvas);
    for n in (0..24).rev() {
        let number = (time * 2.0).floor() as i32 + n;
        let z = number as f32 - time * 2.0 + 0.4;
        let a = number as f32 * 0.17 + time * 0.3;
        let corner = |i: usize| {
            let a = a + i as f32 * PI / 2.0;
            seen(canvas, [a.cos() * 1.5, a.sin() * 1.5, z])
        };
        let corners = [corner(0), corner(1), corner(2), corner(3)];
        for i in 0..4 {
            canvas.line(corners[i], corners[(i + 1) % 4], (h * 0.008 / z).clamp(0.5, 6.0), rainbow(number as f32 * 0.04), (1.0 - z / 24.0).clamp(0.0, 1.0));
        }
    }
}

/// Two strands of lamps winding round the line of flight.
pub(crate) fn helix_run(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0, 0.01, 0.03]);
    let (_, h) = size(canvas);
    for n in (0..220).rev() {
        let number = (time * 14.0).floor() as i32 + n;
        let z = (number as f32 - time * 14.0) * 0.11 + 0.35;
        for strand in 0..3 {
            let a = number as f32 * 0.14 + strand as f32 * TAU / 3.0;
            let p = seen(canvas, [a.cos() * 1.2, a.sin() * 1.2, z]);
            canvas.dot(p.0, p.1, (h * 0.034 / z).clamp(1.6, 30.0), rainbow(strand as f32 / 3.0 + 0.05), (1.0 - z / 24.0).clamp(0.0, 1.0));
        }
    }
}

/// Down a railway tunnel, lamps passing overhead.
pub(crate) fn rail(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.02, 0.02, 0.03]);
    let (_, h) = size(canvas);
    for n in (0..30).rev() {
        let number = (time * 4.3).floor() as i32 + n;
        let z = number as f32 - time * 4.3 + 0.6;
        let fade = (1.0 - z / 30.0).clamp(0.0, 1.0);
        let arch: [(f32, f32); 17] = std::array::from_fn(|i| {
            let a = i as f32 / 16.0 * PI;
            seen(canvas, [a.cos() * 1.8, a.sin() * 1.8 - 0.4, z])
        });
        for i in 0..16 {
            canvas.line(arch[i], arch[i + 1], (h * 0.012 / z).clamp(0.5, 9.0), [0.45, 0.4, 0.36], fade);
        }
        let (left, right) = (seen(canvas, [-0.9, -0.95, z]), seen(canvas, [0.9, -0.95, z]));
        canvas.line(left, right, (h * 0.014 / z).clamp(0.5, 11.0), [0.42, 0.26, 0.15], fade);
        for x in [-0.55, 0.55] {
            let (from, to) = (seen(canvas, [x, -0.9, z]), seen(canvas, [x, -0.9, z + 1.0]));
            canvas.line(from, to, (h * 0.006 / z).clamp(0.5, 5.0), [0.75, 0.78, 0.85], fade);
        }
        if number % 4 == 0 {
            let lamp = seen(canvas, [0.0, 1.3, z]);
            canvas.glow(lamp.0, lamp.1, (h * 0.2 / z).min(h * 0.25), [1.0, 0.8, 0.45], fade);
        }
    }
}

/// A wall sampled round a circle, so that its pattern has no seam.
fn seamless(turn: f32, deep: f32, fine: f32) -> f32 {
    let a = turn * TAU;
    cloud(a.cos() * fine + deep * 2.0, a.sin() * fine + deep * 2.0)
}

pub(crate) fn barrel(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 0.9, |deep, turn, near| {
        let stave = (turn * 26.0).floor() as i32;
        let grain = cloud(turn * 260.0, deep * 2.0 + hash(stave, 1) * 9.0);
        let wood = [0.55, 0.33, 0.16].map(|v| v * (0.6 + 0.5 * grain + 0.25 * hash(stave, 2)));
        let gap = (turn * 26.0).fract() < 0.05;
        let hoop = (deep * 0.9).fract() < 0.1;
        let colour = if hoop { [0.45, 0.46, 0.5].map(|v| v * (0.7 + 0.5 * grain)) } else if gap { [0.08, 0.04, 0.02] } else { wood };
        colour.map(|v| v * near.sqrt() * near)
    });
}

pub(crate) fn wormhole(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 1.2, |deep, turn, near| {
        let swirl = turn + deep * 0.12;
        let gas = seamless(swirl, deep * 0.7, 2.5);
        let star = hash((swirl.rem_euclid(1.0) * 220.0) as i32, (deep * 26.0) as i32) > 0.985;
        let colour = mix([0.02, 0.0, 0.09], rainbow(0.62 + gas * 0.35), (gas - 0.3) * 2.0).map(|v| v * (0.3 + near));
        let colour = if star { [1.0; 3] } else { colour };
        mix([0.85, 0.9, 1.0], colour, (near * 2.6).min(1.0))
    });
}

pub(crate) fn plasma_tube(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 0.8, |deep, turn, near| {
        let a = turn * TAU;
        let v = (a * 3.0 + time).sin() + (deep * 4.0 - time * 2.0).sin() + (a * 5.0 - deep * 3.0).sin();
        rainbow(v * 0.14 + time * 0.04).map(|c| c * near)
    });
}

pub(crate) fn zebra(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 1.0, |deep, turn, near| {
        let wave = (turn * TAU * 6.0).sin() * 0.35;
        let band = ((deep * 4.0 + wave) * PI).sin() > 0.0;
        [if band { 0.95 } else { 0.03 } * near; 3]
    });
}

pub(crate) fn lattice(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 1.1, |deep, turn, near| {
        let (u, v) = (turn * 18.0 + deep * 3.0, turn * 18.0 - deep * 3.0);
        let edge = ((u.fract().abs() - 0.5).abs()).max((v.rem_euclid(1.0) - 0.5).abs());
        let line = ((edge - 0.41) * 14.0).clamp(0.0, 1.0);
        mix([0.01, 0.01, 0.04], rainbow(0.1 + deep * 0.03), line).map(|c| c * near)
    });
}

pub(crate) fn sea_tube(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 0.45, |deep, turn, near| {
        // Rippling light on the glass, and fish going by outside.
        let a = turn * TAU;
        let ripple = seamless(turn + (deep * 2.0 + time).sin() * 0.01, deep + time * 0.15, 5.0);
        let light = (1.0 - (ripple - 0.5).abs() * 6.0).clamp(0.0, 1.0);
        let water = mix([0.0, 0.14, 0.3], [0.05, 0.4, 0.55], (a.sin() * -0.5 + 0.5).clamp(0.0, 1.0));
        let cell = (deep * 1.3).floor() as i32;
        let lane = (turn * 8.0 + time * 0.2).rem_euclid(8.0);
        let body = ((lane.fract() - 0.5) * 2.4).hypot(((deep * 1.3).fract() - 0.5) * 5.0);
        let (bx, by) = ((lane.fract() - 0.5) * 2.4, ((deep * 1.3).fract() - 0.5) * 3.4);
        // A rounded body with a forked tail behind it.
        let tail = bx < -0.45 && bx > -1.05 && by.abs() < (-0.4 - bx) * 0.9;
        let fish = (body < 0.62 || tail) && hash(cell, lane as i32) > 0.72;
        let frame = (deep * 1.0).fract() < 0.04;
        let eye = fish && (bx - 0.3).hypot(by - 0.12) < 0.13;
        let colour = if frame { [0.55, 0.6, 0.65] } else if eye { [0.02; 3] } else if fish { rainbow(hash(lane as i32, cell)) } else { mix(water, [0.7, 1.0, 1.0], light * 0.55) };
        colour.map(|c| c * (0.2 + 0.8 * near))
    });
}

pub(crate) fn candy(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 1.0, |deep, turn, near| {
        let stripe = (turn * 6.0 + deep * 0.9).rem_euclid(1.0);
        let base = if stripe < 0.4 { [0.92, 0.1, 0.2] } else if stripe < 0.5 { [0.2, 0.75, 0.4] } else { [0.98, 0.95, 0.92] };
        let gloss = 1.0 + 0.25 * (turn * TAU * 2.0 - 1.0).sin().max(0.0).powi(6);
        base.map(|c| (c * gloss).min(1.0) * (0.15 + 0.85 * near))
    });
}

pub(crate) fn crystal_mine(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, hexagon, 0.7, |deep, turn, near| {
        let (u, v) = (turn * 30.0, deep * 6.0);
        let (i, j) = (u.floor() as i32, v.floor() as i32);
        // Each square is split in two facets, one catching more light.
        let upper = u.fract() + v.fract() < 1.0;
        let gem = hash(i % 30, j) > 0.86;
        let facet = 0.45 + 0.55 * hash(i % 30 * 2 + i32::from(upper), j);
        let rock = [0.22, 0.17, 0.2].map(|c| c * facet);
        let glint = if gem && (time * 3.0 + hash(j, i) * TAU).sin() > 0.93 { 0.5 } else { 0.0 };
        let colour = if gem { rainbow(0.5 + 0.35 * hash(j, i % 30)).map(|c| c * facet + glint) } else { rock };
        colour.map(|c| c * if gem { 0.35 + 0.65 * near } else { near })
    });
}

pub(crate) fn hatch(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, square, 0.9, |deep, turn, near| {
        let (u, v) = ((turn * 16.0).fract(), (deep * 2.0).fract());
        let seam = u < 0.04 || v < 0.05;
        let rivet = ((u - u.round()).abs() - 0.14).hypot((v - v.round()).abs() - 0.14) < 0.06;
        let lamp = (deep * 0.5).fract() < 0.06 && (0.3..0.7).contains(&u);
        let brushed = 0.8 + 0.3 * cloud(turn * 40.0, deep * 30.0);
        let colour = if lamp { [1.0, 0.6, 0.15] } else if seam { [0.05, 0.05, 0.07] } else if rivet { [0.75, 0.77, 0.82] } else { [0.34, 0.37, 0.42].map(|c| c * brushed) };
        colour.map(|c| c * if lamp { 0.4 + 0.6 * near } else { near })
    });
}

pub(crate) fn sewer(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    bore(time, canvas, round, 0.6, |deep, turn, near| {
        // Below a quarter and three quarters of the way round lies water.
        let under = (turn - 0.75).abs() < 0.14;
        let colour = if under {
            let ripple = (deep * 22.0 + (turn * 90.0).sin() + time * 3.0).sin();
            mix([0.05, 0.16, 0.13], [0.3, 0.55, 0.45], (ripple - 0.6) * 2.0)
        } else {
            let row = (turn * 34.0).floor();
            let along = deep * 4.0 + if row as i32 % 2 == 0 { 0.0 } else { 0.5 };
            let mortar = (turn * 34.0).fract() < 0.1 || along.fract() < 0.05;
            let moss = seamless(turn, deep, 6.0) > 0.62;
            let brick = [0.5, 0.25, 0.17].map(|c| c * (0.7 + 0.5 * hash(row as i32, along.floor() as i32)));
            if mortar { [0.2, 0.18, 0.16] } else if moss { [0.2, 0.38, 0.14] } else { brick }
        };
        colour.map(|c| c * near)
    });
}

/// Outlines of one shape after another, each turned a little from the last.
fn frames(time: f32, canvas: &mut Canvas, corners: usize, dent: f32, twist: f32) {
    canvas.clear([0.01, 0.0, 0.03]);
    let (_, h) = size(canvas);
    let mut last: Vec<(f32, f32)> = Vec::new();
    for n in (0..26).rev() {
        let number = (time * 2.2).floor() as i32 + n;
        let z = number as f32 - time * 2.2 + 1.3;
        let turn = number as f32 * twist + time * 0.25;
        let bend = ((number as f32 * 0.21).sin() * z * 0.07, (number as f32 * 0.16).cos() * z * 0.05);
        let points: Vec<(f32, f32)> = (0..corners)
            .map(|i| {
                let a = i as f32 / corners as f32 * TAU + turn;
                let r = 1.5 * if i % 2 == 1 { 1.0 - dent } else { 1.0 };
                seen(canvas, [bend.0 + a.cos() * r, bend.1 + a.sin() * r, z])
            })
            .collect();
        let fade = (1.0 - z / 26.0).clamp(0.0, 1.0);
        let colour = rainbow(number as f32 * 0.035);
        for i in 0..corners {
            canvas.line(points[i], points[(i + 1) % corners], (h * 0.008 / z).clamp(0.6, 7.0), colour, fade);
            if let Some(&from) = last.get(i) {
                canvas.line(from, points[i], 0.6, colour, fade * 0.45);
            }
        }
        last = points;
    }
}

pub(crate) fn hex_gates(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    frames(time, canvas, 6, 0.0, 0.09);
}

pub(crate) fn star_gates(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    frames(time, canvas, 14, 0.42, -0.07);
}

/// A winding passage walled with tumbling rocks.
pub(crate) fn asteroid_tube(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.02, 0.01, 0.05]);
    let (_, h) = size(canvas);
    for n in (0..22).rev() {
        let number = (time * 3.0).floor() as i32 + n;
        let z = number as f32 - time * 3.0 + 1.6;
        let centre = ((number as f32 * 0.23).sin() * z * 0.09, (number as f32 * 0.19).cos() * z * 0.06);
        for k in 0..11 {
            let a = k as f32 / 11.0 * TAU + hash(number, k) * 0.5;
            let r = 1.6 + hash(number, k + 30) * 0.5;
            let p = seen(canvas, [centre.0 + a.cos() * r, centre.1 + a.sin() * r, z]);
            let big = h * (0.14 + 0.2 * hash(number, k + 60)) / z;
            let spin = time * (hash(number, k + 90) - 0.5) * 2.0;
            let rock: Vec<_> = (0..8).map(|i| {
                let a = i as f32 / 8.0 * TAU + spin;
                let out = big * (0.7 + 0.5 * hash(number * 13 + k, i));
                (p.0 + a.cos() * out, p.1 + a.sin() * out)
            }).collect();
            let fade = (1.0 - z / 22.0).clamp(0.05, 1.0);
            canvas.polygon(&rock, [0.5, 0.42, 0.38].map(|c| c * fade * (0.6 + 0.6 * hash(number, k + 120))), 1.0);
            // A lit edge on the side facing inward.
            canvas.dot(p.0 - a.cos() * big * 0.3, p.1 + a.sin() * big * 0.3, big * 0.35, [0.75, 0.66, 0.58], fade * 0.45);
        }
    }
}

/// A neon grid road running to a striped sun.
pub(crate) fn neon_road(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    crate::anim::sky(canvas, back, [0.05, 0.0, 0.15], [0.5, 0.05, 0.35]);
    let (w, h) = size(canvas);
    let level = h * 0.55;
    let r = h * 0.26;
    canvas.glow(w / 2.0, level, r * 2.0, [1.0, 0.3, 0.6], 0.5);
    for row in 0..(r * 1.7) as i32 {
        let y = level - r * 1.45 + row as f32;
        let dy = y - (level - r * 0.6);
        let half = (r * r - dy * dy).max(0.0).sqrt();
        let slot = y > level - r * 0.75 && ((y - time * 14.0) / 12.0).rem_euclid(1.0) < 0.3;
        if y < level && !slot {
            canvas.rect(w / 2.0 - half, y, half * 2.0, 1.0, mix([1.0, 0.9, 0.3], [1.0, 0.2, 0.55], row as f32 / (r * 1.6)), 1.0);
        }
    }
    canvas.rect(0.0, level, w, h - level, [0.04, 0.0, 0.09], 1.0);
    for i in 0..16 {
        let z = i as f32 + 1.0 - (time * 3.0).fract();
        let y = level + (h - level) / z;
        canvas.line((0.0, y), (w, y), (1.6 / z).max(0.5), [0.2, 0.9, 1.0], (1.0 - z / 17.0).clamp(0.0, 1.0));
    }
    for i in -14..=14 {
        canvas.line((w / 2.0 + i as f32 * 4.0, level), (w / 2.0 + i as f32 * h * 0.34, h), 0.9, [1.0, 0.2, 0.8], 0.85);
    }
    canvas.line((0.0, level), (w, level), 2.0, [1.0, 0.5, 0.9], 1.0);
}

/// Eight flat walls of lit panels.
pub(crate) fn octagon(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    canvas.clear([0.0; 3]);
    let mut faces = Faces::default();
    let gone = time * 2.4;
    for n in 0..22 {
        let number = gone.floor() as i32 + n;
        let z = number as f32 - gone + 0.3;
        for k in 0..8 {
            let at = |edge: f32, along: f32| {
                let a = (k as f32 + edge) / 8.0 * TAU + time * 0.12;
                [a.cos() * 1.9, a.sin() * 1.9, z + along]
            };
            let lit = hash(number, k) > 0.8;
            let pulse = 0.75 + 0.25 * (time * 4.0 + number as f32).sin();
            let colour = if lit { rainbow(0.5 + 0.1 * (number % 4) as f32).map(|c| (c * 1.6 * pulse).min(1.0)) } else { [0.3, 0.33, 0.42].map(|c| c * (0.6 + 0.6 * hash(number, k + 9))) };
            faces.add(&[at(0.04, 0.05), at(0.96, 0.05), at(0.96, 0.95), at(0.04, 0.95)], colour);
        }
    }
    faces.paint(canvas, 22.0);
}
