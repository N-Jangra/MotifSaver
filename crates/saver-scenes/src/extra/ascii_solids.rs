//! Smooth shapes shaded with characters, drawn the way the donut is.

use super::space::{turned, Point};
use crate::anim::{letter, size};
use crate::art::{mix, Backdrop};
use crate::draw::Rgb;
use crate::Canvas;
use std::f32::consts::{PI, TAU};

const COLS: usize = 90;
const ROWS: usize = 50;

/// Draws one or more surfaces, turned by `yaw` and then tipped by `pitch`. Each gives a point for `u` and `v`
/// from 0 to 1, no farther than about `reach` from the middle.
fn surface((yaw, pitch): (f32, f32), canvas: &mut Canvas, reach: f32, parts: usize, dark: Rgb, light: Rgb, at: impl Fn(usize, f32, f32) -> Point) {
    canvas.clear([0.02, 0.01, 0.05]);
    let (w, h) = size(canvas);
    let cell = (h / ROWS as f32).min(w / COLS as f32);
    let mut depth = vec![0.0f32; COLS * ROWS];
    let mut shade = vec![0.0f32; COLS * ROWS];
    let (across, down) = (360, 150);
    for part in 0..parts {
        for i in 0..across {
            let u = i as f32 / across as f32;
            for j in 0..down {
                let v = j as f32 / down as f32;
                let p = turned(at(part, u, v), yaw, pitch);
                let near = 1.0 / (p[2] / reach + 3.2);
                let spread = ROWS as f32 * 1.3 * near / reach;
                let x = (COLS as f32 / 2.0 + p[0] * spread) as i32;
                let y = (ROWS as f32 / 2.0 + p[1] * spread) as i32;
                if x < 0 || y < 0 || x >= COLS as i32 || y >= ROWS as i32 {
                    continue;
                }
                let spot = y as usize * COLS + x as usize;
                if near <= depth[spot] {
                    continue;
                }
                depth[spot] = near;
                // Which way the surface faces, from two points close by.
                let a = turned(at(part, u + 0.002, v), yaw, pitch);
                let b = turned(at(part, u, v + 0.002), yaw, pitch);
                let (a, b) = ([a[0] - p[0], a[1] - p[1], a[2] - p[2]], [b[0] - p[0], b[1] - p[1], b[2] - p[2]]);
                let n = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
                let long = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt().max(1e-9);
                // Both sides are lit, so face the normal to the viewer.
                let flip = if n[2] > 0.0 { -1.0 } else { 1.0 };
                // The light comes from above, to the left, in front.
                let lit = flip * (-0.45 * n[0] - 0.6 * n[1] - 0.66 * n[2]) / long;
                shade[spot] = lit.clamp(0.0, 1.0);
            }
        }
    }
    let (left, top) = (w / 2.0 - COLS as f32 * cell / 2.0, h / 2.0 - ROWS as f32 * cell / 2.0);
    for (spot, &lit) in shade.iter().enumerate().filter(|(spot, _)| depth[*spot] > 0.0) {
        let c = b".,-~:;=!*#$@"[(lit * 11.0) as usize] as char;
        let (x, y) = ((spot % COLS) as f32, (spot / COLS) as f32);
        letter(canvas, c, (cell * 1.35) as u32, left + (x + 0.5) * cell, top + (y + 0.5) * cell, mix(dark, light, 0.25 + 0.75 * lit));
    }
}

fn tumble(time: f32) -> (f32, f32) {
    (time * 0.5, time * 0.31)
}

/// A point on a ball, with `u` around and `v` from pole to pole.
fn ball(u: f32, v: f32, radius: f32) -> Point {
    let (s, c) = (u * TAU).sin_cos();
    let (sl, cl) = (v * PI - PI / 2.0).sin_cos();
    [cl * c * radius, sl * radius, cl * s * radius]
}

pub(crate) fn sphere(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    surface(tumble(time), canvas, 1.3, 1, [0.1, 0.2, 0.55], [0.6, 1.0, 1.0], |_, u, v| {
        let bump = 0.14 * (u * TAU * 5.0 + time * 2.0).sin() * (v * PI * 6.0).sin() * (v * PI).sin();
        ball(u, v, 1.1 + bump)
    });
}

pub(crate) fn heart(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let beat = 1.0 + 0.07 * (time * 4.0).sin().max(0.0).powi(4);
    surface(((time * 0.8).sin() * 0.7, 0.15), canvas, 1.3, 1, [0.4, 0.02, 0.15], [1.0, 0.55, 0.6], |_, u, v| {
        // The flat outline of a heart, puffed out to the front and back.
        let t = u * TAU;
        let wide = t.sin().powi(3);
        let tall = (13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos()) / 16.0;
        let (out, front) = (v * PI).sin_cos();
        [wide * out * 1.2 * beat, -(tall + 0.15) * out * 1.15 * beat, front * 0.5 * beat]
    });
}

pub(crate) fn knot(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let path = |t: f32| {
        let r = 2.0 + (3.0 * t).cos();
        [r * (2.0 * t).cos(), r * (2.0 * t).sin(), -(3.0 * t).sin()]
    };
    surface(tumble(time), canvas, 3.3, 1, [0.1, 0.35, 0.3], [0.9, 1.0, 0.45], |_, u, v| {
        let t = u * TAU;
        let (p, q) = (path(t), path(t + 0.01));
        let along = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
        // Two directions square to the path, for the round of the tube.
        let side = [along[1], -along[0], 0.0];
        let long = side[0].hypot(side[1]).max(1e-9);
        let side = [side[0] / long, side[1] / long, 0.0];
        let up = [-along[2] * side[1], along[2] * side[0], along[0] * side[1] - along[1] * side[0]];
        let tall = (up[0] * up[0] + up[1] * up[1] + up[2] * up[2]).sqrt().max(1e-9);
        let (s, c) = (v * TAU).sin_cos();
        std::array::from_fn(|k| p[k] + 0.45 * (c * side[k] + s * up[k] / tall))
    });
}

pub(crate) fn mobius(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    surface(tumble(time), canvas, 1.8, 1, [0.35, 0.1, 0.5], [1.0, 0.75, 0.95], |_, u, v| {
        let (a, across) = (u * TAU, (v - 0.5) * 1.1);
        let r = 1.3 + across * (a / 2.0).cos();
        [r * a.cos(), across * (a / 2.0).sin(), r * a.sin()]
    });
}

pub(crate) fn shell(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    surface((time * 0.6, -0.35), canvas, 1.8, 1, [0.4, 0.18, 0.08], [1.0, 0.9, 0.7], |_, u, v| {
        let turn = u * TAU * 3.0;
        let grow = (u * 2.6).exp() / 13.5;
        let (s, c) = (v * TAU).sin_cos();
        let r = grow * (1.0 + 0.75 * c);
        [r * turn.cos(), grow * (0.75 * s - 1.9) + 1.1, r * turn.sin()]
    });
}

pub(crate) fn vase(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    surface((time * 0.6, -0.4), canvas, 1.7, 1, [0.05, 0.2, 0.45], [0.75, 0.95, 1.0], |_, u, v| {
        let (s, c) = (u * TAU).sin_cos();
        let r = 0.65 + 0.35 * (v * TAU * 1.2 + 0.6 + time * 0.8).sin() + 0.04 * (u * TAU * 8.0).sin();
        [r * c, (v - 0.5) * 2.6, r * s]
    });
}

pub(crate) fn rings(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    surface(tumble(time), canvas, 2.3, 2, [0.45, 0.2, 0.05], [1.0, 0.9, 0.4], |part, u, v| {
        let (s, c) = (u * TAU).sin_cos();
        let (st, ct) = (v * TAU).sin_cos();
        let r = 1.2 + 0.32 * ct;
        // The second ring passes through the first.
        if part == 0 {
            [r * c - 0.6, r * s, 0.32 * st]
        } else {
            [r * c + 0.6, 0.32 * st, r * s]
        }
    });
}

pub(crate) fn planet(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    surface((time * 0.5, 0.4 + 0.15 * (time * 0.3).sin()), canvas, 2.1, 2, [0.25, 0.12, 0.4], [1.0, 0.8, 0.55], |part, u, v| {
        if part == 0 {
            ball(u, v, 1.0)
        } else {
            let (s, c) = (u * TAU).sin_cos();
            let r = 1.45 + v * 0.6;
            [r * c, 0.0, r * s]
        }
    });
}
