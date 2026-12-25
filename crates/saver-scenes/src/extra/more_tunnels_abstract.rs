//! Five more flights and five more patterns.

use super::space::{seen, Point};
use crate::anim::{size, sky};
use crate::art::{cloud, mix, noise, Backdrop};
use crate::draw::{rainbow, Rgb};
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

/// The time wrapped to an hour, so that counting with it never overflows.
fn clock(time: f32) -> f32 {
    if time.is_finite() { time.rem_euclid(3600.0) } else { 0.0 }
}

/// The things passing by, farthest first: their number and their distance.
fn passing(gone: f32, count: i32, gap: f32, near: f32) -> impl Iterator<Item = (i32, f32)> {
    let first = (gone / gap).floor() as i32 + 1;
    (0..count).rev().map(move |n| {
        let number = first + n;
        (number, number as f32 * gap - gone + near)
    })
}

/// Each pixel as a point measured in screen heights from the middle.
fn per_pixel(canvas: &mut Canvas, colour: impl Fn(f32, f32) -> Rgb) {
    let wide = canvas.width as f32 / canvas.height as f32;
    canvas.paint(|x, y| colour((x - 0.5) * wide, y - 0.5));
}

/// How much of a pixel lies inside a shape, from the distance inside its
/// edge and the size of a pixel.
fn cover(inside: f32, pixel: f32) -> f32 {
    (inside / pixel.max(1e-6) + 0.5).clamp(0.0, 1.0)
}

/// A colour from a loop of colours, `t` going once round from 0 to 1.
fn blend_loop(colours: &[Rgb], t: f32) -> Rgb {
    let t = t.rem_euclid(1.0) * colours.len() as f32;
    let i = t as usize % colours.len();
    mix(colours[i], colours[(i + 1) % colours.len()], t.fract())
}

/// An arched walk hung with wisteria.
pub(crate) fn wisteria_walk(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let time = clock(time);
    const HAZE: Rgb = [0.98, 0.78, 0.72];
    sky(canvas, back, [0.24, 0.2, 0.46], [1.0, 0.8, 0.66]);
    let (w, h) = size(canvas);
    canvas.glow(w * 0.5, h * 0.52, h * 0.5, [1.0, 0.93, 0.76], 0.95);
    // The lawn, and the path narrowing into the distance.
    let turf = (h * 0.46 / 40.0).max(1.0);
    for i in 0..40 {
        let y = h * 0.54 + i as f32 * turf;
        canvas.rect(0.0, y, w, turf + 1.0, mix([0.62, 0.52, 0.45], [0.09, 0.2, 0.17], (i as f32 / 16.0).sqrt()), 1.0);
    }
    canvas.polygon(&[(w * 0.5 - h * 0.02, h * 0.54), (w * 0.5 + h * 0.02, h * 0.54), (w * 0.5 + h * 0.95, h), (w * 0.5 - h * 0.95, h)], [0.55, 0.43, 0.42], 1.0);
    let fog = |colour: Rgb, z: f32| mix(colour, HAZE, ((z - 1.5) / 13.0).clamp(0.0, 0.92));
    let gone = time * 0.75;
    let sway = (time * 0.23).sin() * 0.14;
    for (n, z) in passing(gone, 16, 0.85, 0.2) {
        let fade = ((13.6 - z) / 1.5).clamp(0.0, 1.0) * ((z - 0.45) / 0.35).clamp(0.0, 1.0);
        if fade <= 0.0 {
            continue;
        }
        let at = |x: f32, y: f32, z: f32| -> Point { [x - sway, y, z] };
        let scale = h * 1.1 / z;
        // Flat stones set into the path.
        for k in 0..3 {
            let x = (k as f32 - 1.0) * 0.42 + (hash(n, k) - 0.5) * 0.14;
            let p = seen(canvas, at(x, -0.93, z + hash(n, k + 3) * 0.3));
            canvas.ellipse(p.0, p.1, 0.17 * scale, 0.035 * scale, fog([0.74, 0.62, 0.58], z), fade);
        }
        // Flowers in the grass at either side.
        for k in 0..16 {
            let seed = n.wrapping_mul(53).wrapping_add(k);
            let side = if k % 2 == 0 { -1.0 } else { 1.0 };
            let p = seen(canvas, at(side * (1.5 + 1.6 * hash(seed, 6)), -0.93 + 0.05 * hash(seed, 8), z + hash(seed, 7) * 0.8));
            let petal = mix([0.95, 0.6, 0.8], [0.66, 0.5, 0.95], hash(seed, 9));
            canvas.ellipse(p.0, p.1 + 0.02 * scale, 0.07 * scale, 0.03 * scale, fog([0.2, 0.38, 0.22], z), fade);
            canvas.dot(p.0, p.1, (0.022 * scale).max(0.6), fog(petal, z), fade);
        }
        let wood = fog([0.24, 0.13, 0.12], z);
        let thick = (0.04 * scale).min(h * 0.03);
        let mut last = seen(canvas, at(-1.35, -0.95, z));
        for i in 0..=16 {
            let p = if i == 0 || i == 16 {
                seen(canvas, at(if i == 0 { -1.35 } else { 1.35 }, 0.1, z))
            } else {
                let a = PI - i as f32 / 16.0 * PI;
                seen(canvas, at(a.cos() * 1.35, 0.1 + a.sin() * 0.95, z))
            };
            canvas.line(last, p, thick * 0.5, wood, fade);
            last = p;
        }
        canvas.line(last, seen(canvas, at(1.35, -0.95, z)), thick * 0.5, wood, fade);
        // Leaves along the arch, then the blossom hanging from them.
        for i in 0..17 {
            let a = 0.12 + i as f32 / 16.0 * (PI - 0.24);
            let p = seen(canvas, at(a.cos() * 1.35, 0.1 + a.sin() * 0.95, z));
            let green = [0.24, 0.42, 0.24].map(|c| c * (0.8 + 0.5 * hash(n, 40 + i)));
            canvas.ellipse(p.0, p.1, 0.13 * scale, 0.075 * scale, fog(green, z), fade);
        }
        for i in 0..11 {
            let seed = n.wrapping_mul(31).wrapping_add(i);
            let a = 0.14 + (i as f32 + hash(seed, 1) * 0.5) / 11.0 * (PI - 0.28);
            let (x, y) = (a.cos() * 1.3, 0.08 + a.sin() * 0.93);
            let long = (0.22 + 0.4 * hash(seed, 2)) * (0.75 + 0.25 * a.sin());
            let tint = mix([0.55, 0.36, 0.86], [0.93, 0.52, 0.82], hash(seed, 3));
            let swing = (time * 1.1 + seed as f32 * 1.7).sin() * 0.04;
            for k in 0..11 {
                let t = k as f32 / 10.0;
                let wide = 0.075 * (1.0 - t * 0.75);
                for side in [-1.0f32, 1.0] {
                    let off = side * wide * (0.35 + 0.5 * hash(seed, 10 + k));
                    let p = seen(canvas, at(x + off + swing * t * t, y - long * t - 0.016 * side, z));
                    let shade = mix(tint, [1.0, 0.9, 1.0], t * 0.35 + if side < 0.0 { 0.18 } else { 0.0 });
                    canvas.dot(p.0, p.1, (wide * 0.6 * scale).max(0.6), fog(shade, z), fade);
                }
            }
        }
    }
    // Petals drifting down.
    for i in 0..60 {
        let near = hash(i, 3);
        let x = (hash(i, 1) * w + (time * 0.7 + i as f32).sin() * h * 0.05).rem_euclid(w);
        let y = (hash(i, 2) * h + time * h * (0.03 + 0.05 * near)).rem_euclid(h);
        let tall = h * (0.004 + 0.006 * near);
        canvas.ellipse(x, y, tall * (0.6 + 0.8 * (time * 2.0 + i as f32).sin().abs()), tall, [0.96, 0.76, 0.96], 0.85);
    }
}

/// A round hall of stained glass with light beyond.
pub(crate) fn glass_nave(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let time = clock(time);
    let pixel = 1.0 / canvas.height as f32;
    let bend = ((time * 0.19).sin() * 0.18, (time * 0.15).cos() * 0.1);
    const JEWELS: [Rgb; 6] = [[0.9, 0.1, 0.2], [0.08, 0.3, 0.92], [0.05, 0.68, 0.42], [1.0, 0.68, 0.08], [0.55, 0.14, 0.78], [0.05, 0.66, 0.85]];
    per_pixel(canvas, |x, y| {
        let far = (1.0 - x.hypot(y) * 1.5).max(0.0);
        let (x, y) = (x - bend.0 * far * far, y - bend.1 * far * far);
        let r = x.hypot(y).max(0.012);
        let deep = 0.55 / r + time * 0.55;
        let turn = (y.atan2(x) / TAU + 0.5 + time * 0.008).rem_euclid(1.0);
        let bay = deep.floor() as i32;
        let window = (turn * 14.0).floor() as i32 % 14;
        // Across the window from -1 to 1, and along it from far to near.
        let u = (turn * 14.0).fract() * 2.0 - 1.0;
        let v = deep.fract();
        let (pu, pv) = (pixel / r * 14.0 / PI, pixel * 0.55 / (r * r));
        // A pointed arch whose tip is at the far end.
        let half = if v > 0.62 { 0.82 * (1.0 - ((v - 0.62) / 0.33).powi(2)).max(0.0) } else { 0.82 };
        let glazed = cover(half - u.abs(), pu) * cover(v - 0.08, pv) * cover(0.95 - v, pv);
        // Small panes held in lead.
        let row = (v * 6.0 + u.abs() * 1.2).floor() as i32;
        let pick = (hash(window * 17 + row * 3 + i32::from(u > 0.0), bay) * 5.99) as usize;
        let theme = (window + bay).rem_euclid(6) as usize;
        let tint = JEWELS[if row % 3 == 0 { theme } else { pick }];
        let glow = 0.82 + 0.28 * (time * 0.9 + bay as f32 * 1.3 + window as f32 * 0.9 + row as f32).sin();
        let mut pane = tint.map(|c| c * glow + 0.1 * (1.0 - u.abs()));
        let across = (v * 6.0 + u.abs() * 1.2).fract();
        let lead = (1.0 - cover(across.min(1.0 - across) - 0.055, pv * 6.0 + pu * 1.2)).max(1.0 - cover(u.abs() - 0.045, pu));
        let fine = (1.0 - (pv * 6.0 - 0.15) * 2.5).clamp(0.0, 1.0);
        pane = mix(pane, [0.05, 0.03, 0.05], lead * fine);
        // The round window at the foot of each arch.
        let rose = (u * PI / 14.0 * r).hypot((v - 0.55) * r * r / 0.55);
        let size = r * 0.12;
        pane = mix(pane, [0.06, 0.04, 0.05], cover(size * 1.25 - rose, pixel) * fine);
        pane = mix(pane, JEWELS[(theme + 3) % 6].map(|c| c * 1.1 + 0.15), cover(size - rose, pixel) * fine);
        let stone = [0.2, 0.15, 0.15].map(|c| c * (1.0 + 0.5 * (1.0 - cover(u.abs() - 0.9, pu)) - 0.4 * (1.0 - cover(v - 0.03, pv))));
        let mut colour = mix(stone, pane, glazed);
        // Where the detail is finer than a pixel it melts together.
        colour = mix(colour, [0.45, 0.28, 0.38], (pv - 0.14) * 4.0);
        let lit = colour.map(|c| c * (0.45 + 0.6 * (r * 3.0).min(1.0)));
        mix([1.0, 0.92, 0.78], lit, ((r - 0.02) * 5.5).clamp(0.0, 1.0))
    });
    let (w, h) = size(canvas);
    canvas.glow(w / 2.0 + bend.0 * h, h * (0.5 + bend.1), h * 0.22, [1.0, 0.88, 0.66], 0.6);
}

/// A ride down a water slide, in and out of the open air.
pub(crate) fn water_slide(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let time = clock(time);
    let pixel = 1.0 / canvas.height as f32;
    let swing = (time * 0.43).sin() + 0.5 * (time * 0.71).sin();
    let bend = (swing * 0.2, (time * 0.33).cos() * 0.07 + 0.02);
    let bank = swing * 0.3;
    let gone = time * 2.6;
    per_pixel(canvas, |x, y| {
        let (sx, sy) = (x, y);
        let far = (1.0 - x.hypot(y) * 1.4).max(0.0);
        let (x, y) = (x - bend.0 * far * far, y - bend.1 * far * far);
        let r = x.hypot(y).max(0.015);
        let deep = 0.6 / r + gone;
        // Zero straight down, rising both ways to the top.
        let a = (x.atan2(y) + bank).sin().atan2((x.atan2(y) + bank).cos());
        let side = a.abs();
        let (pd, pa) = (pixel * 0.6 / (r * r), pixel / r);
        let piece = (deep / 1.6).floor() as i32;
        let colours = [[1.0, 0.46, 0.08], [1.0, 0.78, 0.08], [0.95, 0.2, 0.45], [0.1, 0.72, 0.75]];
        let run = (deep / 12.8).floor() as i32;
        let base = colours[run.rem_euclid(4) as usize];
        let stripe = colours[(run + 1).rem_euclid(4) as usize];
        let fine = (1.0 - (pd - 0.1) * 3.0).clamp(0.0, 1.0);
        let joint = (deep / 1.6).fract();
        let ring = (1.0 - cover(joint.min(1.0 - joint) * 1.6 - 0.07, pd)) * fine;
        let mut wall = if piece.rem_euclid(2) == 0 { base } else { mix(base, [1.0; 3], 0.16) };
        wall = mix(wall, stripe, cover(0.09 - (side - 1.6).abs(), pa));
        let gloss = (1.0 - (side - 1.15).abs() * 3.5).max(0.0);
        wall = mix(wall.map(|c| c * (0.66 + 0.34 * (side * 0.8).sin().max(0.0))), [1.0; 3], gloss * gloss * 0.45);
        wall = mix(wall, [1.0, 0.97, 0.9], ring);
        // Water runs along the bottom, streaked with foam.
        let flow = deep + time * 1.4;
        let streak = noise(a * 9.0, flow * 1.3) * 0.65 + noise(a * 21.0 + 5.0, flow * 3.1) * 0.35;
        let water = mix([0.05, 0.62, 0.86], [0.42, 0.9, 0.96], (a * 7.0 + noise(a * 3.0, flow) * 4.0).sin() * 0.5 + 0.5);
        let water = mix(water, [1.0; 3], ((streak - 0.6) * 4.0).clamp(0.0, 1.0) * fine);
        let level = 0.82 + 0.07 * (flow * 2.0 + a * 3.0).sin() * fine;
        let edge = cover(level - side, pa);
        let mut colour = mix(wall, water, edge);
        colour = mix(colour, [0.95, 1.0, 1.0], (1.0 - (side - level).abs() / (0.07 + pa)).max(0.0) * 0.8);
        let shade = 0.55 + 0.45 * (r * 2.0).min(1.0);
        colour = colour.map(|c| c * shade);
        // Open stretches show the sky overhead.
        let along = (deep / 12.8).fract() * 12.8;
        let open = cover(along - 4.8, pd) * cover(12.8 - along, pd);
        let gap = cover(side - 1.95, pa) * open;
        let heaven = |sx: f32, sy: f32| {
            let puff = ((cloud(sx * 3.0 + time * 0.05, sy * 6.0) - 0.48) * 3.5).clamp(0.0, 1.0);
            mix(mix([0.12, 0.45, 0.9], [0.62, 0.85, 1.0], sy + 0.6), [1.0; 3], puff)
        };
        if gap > 0.0 {
            colour = mix(colour, heaven(sx, sy), gap);
        }
        // The rim of the open wall.
        colour = mix(colour, [1.0, 0.98, 0.92], cover(0.07 - (side - 1.93).abs(), pa) * open * fine);
        mix(heaven(sx, sy).map(|c| c * 0.5 + 0.5), colour, ((r - 0.02) * 7.0).clamp(0.0, 1.0))
    });
    // Spray thrown up past the rider.
    let (w, h) = size(canvas);
    for i in 0..70 {
        let phase = (time * (0.7 + 0.5 * hash(i, 4)) + hash(i, 5)).fract();
        let a = (hash(i, 1) - 0.5) * 2.6 - bank;
        let out = 0.14 + phase * phase * 0.75;
        let (px, py) = (w / 2.0 + a.sin() * out * h * 1.2, h / 2.0 + a.cos() * out * h * 0.8);
        canvas.dot(px, py, h * (0.002 + 0.008 * phase * hash(i, 2)), [0.9, 0.98, 1.0], (phase * 4.0).min(1.0) * (1.0 - phase) * 0.9);
    }
}

/// A burrow through the earth, lit by the mushrooms growing in it.
pub(crate) fn mushroom_burrow(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let time = clock(time);
    let pixel = 1.0 / canvas.height as f32;
    let bend = ((time * 0.27).sin() * 0.17, (time * 0.2).cos() * 0.09);
    let gone = time * 0.8;
    per_pixel(canvas, |x, y| {
        let far = (1.0 - x.hypot(y) * 1.5).max(0.0);
        let (x, y) = (x - bend.0 * far * far, y - bend.1 * far * far);
        let r = x.hypot(y).max(0.02);
        let a = y.atan2(x);
        let (s, c) = a.sin_cos();
        let deep = 0.55 / r + gone;
        let rough = cloud(c * 2.6 + deep * 1.3, s * 2.6 + deep * 0.9);
        let pd = pixel * 0.55 / (r * r);
        let detail = (1.0 - pd * 4.0).clamp(0.0, 1.0);
        let mut colour = mix([0.14, 0.07, 0.07], [0.52, 0.29, 0.17], (rough - 0.25) * 1.9);
        // Pebbles in the soil.
        let grit = noise(c * 9.0 + deep * 5.0, s * 9.0 - deep * 4.0);
        colour = mix(colour, [0.62, 0.48, 0.38], ((grit - 0.72) * 6.0).clamp(0.0, 1.0) * detail);
        // Roots winding along the wall.
        let wander = noise(deep * 1.4, 3.0) * 1.6;
        let root = ((a * 5.0 + wander * 3.0).sin()).abs();
        let thick = 0.04 + 0.09 * noise(deep * 2.0, (a * 2.0).cos() * 3.0);
        colour = mix(colour, [0.13, 0.07, 0.05], cover(thick + 0.1 - root, pixel * 5.0 / r) * detail * 0.8);
        colour = mix(colour, mix([0.48, 0.31, 0.19], [0.24, 0.14, 0.09], root / thick), cover(thick - root, pixel * 5.0 / r) * detail);
        let near = (r * 2.4).min(1.0);
        mix([0.05, 0.2, 0.22], colour.map(|v| v * (0.35 + 0.8 * near)), ((r - 0.03) * 4.5).clamp(0.0, 1.0))
    });
    let (w, h) = size(canvas);
    let centre = (w / 2.0 + bend.0 * h, h * (0.5 + bend.1));
    canvas.glow(centre.0, centre.1, h * 0.2, [0.3, 0.95, 0.8], 0.55);
    let caps = [[0.2, 0.95, 0.85], [1.0, 0.42, 0.62], [1.0, 0.72, 0.2], [0.68, 0.5, 1.0]];
    for (n, z) in passing(gone, 24, 0.34, 0.15) {
        let fade = ((8.0 - z) / 2.0).clamp(0.0, 1.0) * ((z - 0.4) / 0.3).clamp(0.0, 1.0);
        if fade <= 0.0 {
            continue;
        }
        // Where the wall is at this depth, following its bend.
        let lean = (1.0 - 0.55 / z * 1.5).max(0.0).powi(2);
        let middle = (w / 2.0 + bend.0 * lean * h, h / 2.0 + bend.1 * lean * h);
        let a = PI * 0.5 + (hash(n, 1) - 0.5) * 4.4;
        let (s, c) = a.sin_cos();
        let wall = 0.55 / z * h;
        let colour = caps[(hash(n, 2) * 3.99) as usize];
        for k in 0..3 {
            let big = (h * 0.125 / z).min(h * 0.11) * (1.0 - 0.26 * k as f32) * (0.8 + 0.5 * hash(n, 3));
            let spread = (k as f32 * 0.16) * if k == 2 { -1.0 } else { 1.0 };
            let (s2, c2) = (a + spread).sin_cos();
            let foot = (middle.0 + c2 * wall * 1.04, middle.1 + s2 * wall * 1.04);
            // Stems lean out from the wall and turn upwards.
            let top = (foot.0 - c * big * 0.9, foot.1 - s * big * 0.5 - big * 1.1);
            let pulse = 0.8 + 0.2 * (time * 1.6 + n as f32 + k as f32 * 2.0).sin();
            canvas.glow(top.0, top.1, big * 3.2, colour, 0.45 * pulse * fade);
            canvas.line(foot, top, big * 0.2, [0.86, 0.8, 0.68], fade);
            let dome: Vec<_> = (0..=14)
                .map(|i| {
                    let t = PI + i as f32 / 14.0 * PI;
                    (top.0 + t.cos() * big, top.1 + t.sin() * big * 0.85)
                })
                .collect();
            canvas.polygon(&dome, colour.map(|v| v * (0.72 + 0.28 * pulse)), fade);
            canvas.ellipse(top.0, top.1, big, big * 0.2, mix(colour, [1.0; 3], 0.55), fade);
            for d in 0..3 {
                canvas.dot(top.0 + (d as f32 - 1.0) * big * 0.45, top.1 - big * (0.42 + 0.22 * f32::from(u8::from(d == 1))), big * 0.11, [1.0, 0.97, 0.9], fade * 0.9);
            }
        }
    }
    // Spores floating by.
    for (n, z) in passing(time * 1.1, 60, 0.1, 0.4) {
        let x = (hash(n, 1) - 0.5) * 1.8 + (time * 0.9 + n as f32).sin() * 0.08;
        let y = (hash(n, 2) - 0.5) * 1.4 + (time * 0.7 + n as f32 * 2.0).cos() * 0.06;
        let p = seen(canvas, [x, y, z]);
        canvas.glow(p.0, p.1, (h * 0.016 / z).clamp(2.0, h * 0.025), [0.75, 1.0, 0.7], (1.0 - z / 6.5).clamp(0.0, 1.0) * ((z - 0.4) * 3.0).clamp(0.0, 1.0));
    }
}

/// Doors of curved blades that open one after another.
pub(crate) fn iris_gates(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    const BLADES: f32 = 8.0;
    const GAP: f32 = 1.1;
    let time = clock(time);
    let pixel = 1.0 / canvas.height as f32;
    let gone = time * 0.85;
    let first = (gone / GAP).floor() as i32 + 1;
    let drift = ((time * 0.29).sin() * 0.09, (time * 0.22).cos() * 0.06);
    // Each door: its distance, how wide it stands open, its turn and colour.
    let gates: [(f32, f32, f32, Rgb, i32); 8] = std::array::from_fn(|i| {
        let number = first + i as i32;
        let z = number as f32 * GAP - gone;
        let near = (1.0 - (z - 0.3) / 4.0).clamp(0.0, 1.0);
        let open = 0.16 + 0.95 * near * near * (3.0 - 2.0 * near);
        let turn = number as f32 * 0.37 + open * 1.9 * if number % 2 == 0 { 1.0 } else { -1.0 };
        (z, open, turn, rainbow(number as f32 * 0.137 + 0.5), number)
    });
    per_pixel(canvas, |x, y| {
        let r0 = x.hypot(y);
        let angle = y.atan2(x);
        let mut colour = [0.0f32; 3];
        let mut left = 1.0;
        for &(z, open, turn, tint, number) in &gates {
            let lean = (z / 9.0).min(1.0);
            let (dx, dy) = (x - drift.0 * lean, y - drift.1 * lean);
            let (r, a) = if lean > 0.0 { (dx.hypot(dy), dy.atan2(dx)) } else { (r0, angle) };
            // The point of this door that the pixel looks at.
            let out = r * z / 0.72;
            let step = TAU / BLADES;
            let sector = (a + turn).rem_euclid(step) - step / 2.0;
            let edge = out * (sector.cos() * 0.75 + 0.25) - open;
            let soft = pixel * z / 0.72;
            let solid = cover(edge, soft);
            if solid <= 0.0 {
                continue;
            }
            // Blades overlap in a swirl out from the opening.
            let swirl = (a + turn - edge * 1.5).rem_euclid(TAU) / step;
            let across = swirl.fract();
            let mut face = mix([0.1, 0.11, 0.17], [0.34, 0.36, 0.46], across);
            face = mix(face, tint.map(|c| c * 0.55), 0.22);
            let seam = (1.0 - across.min(1.0 - across) * step * out / (soft * 2.0 + 0.008)).max(0.0);
            face = mix(face, [0.02, 0.02, 0.05], seam * cover(edge - 0.05, soft));
            // The lit rim, and the light it throws on the blades.
            let pulse = 0.85 + 0.15 * (time * 2.0 + number as f32).sin();
            let rim = cover(0.04 - edge, soft);
            let halo = (1.0 - edge / 0.3).clamp(0.0, 1.0).powi(2) * pulse;
            face = std::array::from_fn(|k| face[k] + tint[k] * halo * 0.75);
            face = mix(face, mix(tint, [1.0; 3], 0.45), rim);
            // A ring of small lamps, and the frame of the passage.
            let lamp = ((a / TAU * 24.0).rem_euclid(1.0) - 0.5).abs() * TAU / 24.0 * out;
            let spot = lamp.hypot(out - 1.22);
            face = mix(face, mix(tint, [1.0; 3], 0.6), cover(0.028 - spot, soft));
            // A second, wider ring of lamps.
            let lamp = ((a / TAU * 24.0 + 0.5).rem_euclid(1.0) - 0.5).abs() * TAU / 24.0 * out;
            face = mix(face, mix(tint, [1.0; 3], 0.4), cover(0.035 - lamp.hypot(out - 1.72), soft));
            face = mix(face, tint.map(|c| c * 0.7), cover(0.012 - (out - 1.47).abs(), soft));
            let near = (1.0 - z / 9.5).clamp(0.0, 1.0).powf(0.7);
            for k in 0..3 {
                colour[k] += face[k] * near * solid * left;
            }
            left *= 1.0 - solid;
            if left < 0.01 {
                break;
            }
        }
        let end = mix([0.75, 0.9, 1.0], [0.03, 0.05, 0.14], (r0 * 7.0).min(1.0));
        std::array::from_fn(|k| colour[k] + end[k] * left)
    });
}

/// The swirling colours of a soap film.
pub(crate) fn soap_film(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let time = clock(time);
    let t = time * 0.09;
    per_pixel(canvas, |x, y| {
        let (x, y) = (x * 2.1, y * 2.1);
        // The film is stirred twice over, which makes it curl.
        let ax = noise(x + t, y - t * 0.6) + 0.5 * noise(x * 2.0 - t, y * 2.0);
        let ay = noise(x - t * 0.8 + 7.3, y + t + 2.1) + 0.5 * noise(x * 2.0, y * 2.0 + t + 5.0);
        let (u, v) = (x + ax * 1.7, y + ay * 1.7);
        let bx = noise(u * 1.2 + 3.1, v * 1.2 - t);
        let by = noise(u * 1.2 - t * 0.7, v * 1.2 + 9.2);
        let thick = noise(u * 0.8 + bx * 1.4, v * 0.8 + by * 1.4) * 1.15 + by * 0.35 + y * 0.14 + t * 0.35;
        // Interference: each colour of light cancels at its own thickness.
        let wave = |f: f32| 0.5 - 0.5 * (thick * f * TAU).cos();
        let film = [wave(1.05), wave(1.25), wave(1.5)];
        // Pearly rather than pure: each colour borrows from the others.
        let grey = (film[0] + film[1] + film[2]) / 3.0;
        let film = film.map(|c| c * 0.75 + grey * 0.25);
        let deep = mix([0.03, 0.02, 0.1], [0.12, 0.05, 0.22], bx);
        let strength = 0.45 + 0.55 * ((by - 0.15) * 1.6).clamp(0.0, 1.0);
        let sheen = (1.0 - (bx - 0.62).abs() * 7.0).max(0.0).powi(3) * 0.24;
        std::array::from_fn(|k| deep[k] + film[k] * strength * 0.82 + sheen)
    });
}

/// A soft disc of light, brighter towards its rim.
fn lens(canvas: &mut Canvas, x: f32, y: f32, radius: f32, soft: f32, colour: Rgb, strength: f32) {
    let (w, h) = (canvas.width as i32, canvas.height as i32);
    let reach = radius + soft;
    for py in ((y - reach) as i32).max(0)..=((y + reach) as i32).min(h - 1) {
        for px in ((x - reach) as i32).max(0)..=((x + reach) as i32).min(w - 1) {
            let d = (px as f32 - x).hypot(py as f32 - y);
            let inside = ((radius - d) / soft * 0.5 + 0.5).clamp(0.0, 1.0);
            if inside <= 0.0 {
                continue;
            }
            let rim = (d / radius).min(1.0).powi(6);
            let amount = inside * inside * (3.0 - 2.0 * inside) * (0.65 + 0.55 * rim) * strength;
            let at = (py * w + px) as usize * 4;
            // Added as light is, so that overlaps brighten without clipping.
            for (byte, c) in canvas.pixels[at..at + 3].iter_mut().zip(colour) {
                let old = f32::from(*byte);
                *byte = (old + (255.0 - old) * (c * amount).clamp(0.0, 1.0)) as u8;
            }
        }
    }
}

/// Out-of-focus lights drifting at several depths.
pub(crate) fn bokeh_drift(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let time = clock(time);
    back.lay(canvas, 1, |canvas| {
        let wide = canvas.width as f32 / canvas.height as f32;
        canvas.paint(|x, y| {
            let base = mix([0.03, 0.04, 0.13], [0.14, 0.04, 0.16], y);
            let warm = (1.0 - ((x - 0.75) * wide).hypot(y - 0.85) * 1.1).max(0.0).powi(2);
            let cool = (1.0 - ((x - 0.18) * wide).hypot(y - 0.15) * 1.1).max(0.0).powi(2);
            [base[0] + warm * 0.2, base[1] + warm * 0.07 + cool * 0.1, base[2] + warm * 0.05 + cool * 0.15]
        });
    });
    let (w, h) = size(canvas);
    let many = ((w / h * 30.0) as i32).clamp(30, 120);
    const LIGHTS: [Rgb; 5] = [[1.0, 0.62, 0.22], [1.0, 0.3, 0.5], [0.3, 0.75, 1.0], [0.62, 0.42, 1.0], [0.3, 0.95, 0.75]];
    for layer in 0..3 {
        let depth = layer as f32 / 2.0;
        for i in 0..many * (3 - layer) / 3 {
            let seed = i + layer * 500;
            let radius = h * (0.018 + 0.03 * depth + 0.05 * hash(seed, 1) * (0.3 + depth));
            let span = h + radius * 4.0;
            let y = (hash(seed, 2) * span - time * h * (0.012 + 0.022 * depth)).rem_euclid(span) - radius * 2.0;
            let x = hash(seed, 3) * w + (time * (0.15 + 0.2 * hash(seed, 4)) + seed as f32).sin() * h * 0.05;
            let breath = 0.75 + 0.25 * (time * (0.4 + hash(seed, 5)) + seed as f32 * 2.0).sin();
            // The nearest are the most blurred.
            let soft = (radius * (0.05 + 0.3 * depth * depth)).max(1.2);
            let colour = LIGHTS[(hash(seed, 6) * 4.99) as usize];
            lens(canvas, x, y, radius, soft, colour, (0.55 - 0.22 * depth) * breath);
        }
    }
    // Sharp glints among them.
    for i in 0..40 {
        let twinkle = (time * (0.7 + hash(i, 9)) + i as f32).sin().max(0.0).powi(4);
        let (x, y) = (hash(i, 7) * w, hash(i, 8) * h);
        canvas.glow(x, y, h * 0.016, [1.0, 0.92, 0.8], twinkle);
    }
}

/// Layers of cut paper rolling like waves.
pub(crate) fn paper_waves(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    const LAYERS: usize = 9;
    let time = clock(time);
    let (w, h) = (canvas.width as usize, canvas.height as usize);
    let tall = h as f32;
    const SHADES: [Rgb; 9] = [
        [0.99, 0.72, 0.52],
        [0.98, 0.55, 0.45],
        [0.91, 0.38, 0.47],
        [0.72, 0.27, 0.53],
        [0.49, 0.23, 0.56],
        [0.29, 0.22, 0.53],
        [0.14, 0.25, 0.47],
        [0.07, 0.2, 0.36],
        [0.04, 0.12, 0.24],
    ];
    let sun = (w as f32 * 0.68, tall * (0.2 + 0.015 * (time * 0.2).sin()));
    for x in 0..w {
        let u = x as f32 / tall;
        let tops: [f32; LAYERS] = std::array::from_fn(|i| {
            let k = i as f32;
            let slide = time * (0.1 + 0.035 * k) * if i % 2 == 0 { 1.0 } else { -1.0 };
            let swell = (u * (4.2 - 0.2 * k) + slide * 2.0 + k * 2.4).sin() * 0.034
                + (u * (7.9 + 0.4 * k) - slide * 1.3 + k * 5.1).sin() * 0.014
                + (noise(u * 2.0 + slide, k * 7.0) - 0.5) * 0.07;
            (0.29 + k * 0.078 + swell) * tall
        });
        for y in 0..h {
            let py = y as f32;
            let v = py / tall;
            let d = (x as f32 - sun.0).hypot(py - sun.1);
            let mut colour = mix([0.36, 0.28, 0.6], [1.0, 0.85, 0.66], v * 2.6);
            let halo = (1.0 - d / (tall * 0.45)).max(0.0);
            colour = mix(colour, [1.0, 0.9, 0.7], halo * halo * 0.8);
            colour = mix(colour, [1.0, 0.97, 0.86], cover(tall * 0.085 - d, 1.0));
            for (i, &top) in tops.iter().enumerate() {
                let over = py + 0.5 - top;
                if over <= -tall * 0.04 {
                    continue;
                }
                if over < 1.0 {
                    // The shadow the sheet casts on what is behind it.
                    let near = (1.0 + over.min(0.0) / (tall * 0.04)).clamp(0.0, 1.0);
                    colour = colour.map(|c| c * (1.0 - 0.3 * near * near));
                }
                if over > 0.0 {
                    let down = (over / (tall * 0.16)).min(1.0);
                    let grain = 1.0 + (hash(x as i32, y as i32 + i as i32 * 977) - 0.5) * 0.035;
                    let mut sheet = SHADES[i].map(|c| c * (1.08 - 0.2 * down) * grain);
                    // A pale cut edge.
                    sheet = mix(sheet, [1.0, 0.92, 0.85], (1.0 - over / (tall * 0.006)).max(0.0) * 0.5);
                    colour = mix(colour, sheet, over.min(1.0));
                }
            }
            let at = (y * w + x) * 4;
            for (byte, c) in canvas.pixels[at..at + 3].iter_mut().zip(colour) {
                *byte = (c.clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
    }
}

/// Pendulums of slightly different lengths falling in and out of step.
pub(crate) fn pendulum_wave(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    const BALLS: i32 = 21;
    let time = clock(time);
    back.lay(canvas, 1, |canvas| {
        let wide = canvas.width as f32 / canvas.height as f32;
        canvas.paint(|x, y| mix([0.09, 0.1, 0.2], [0.015, 0.015, 0.045], ((x - 0.5) * wide * 0.7).hypot(y - 0.5) * 1.7));
        let (w, h) = size(canvas);
        canvas.line((w / 2.0, h * 0.04), (w / 2.0, h * 0.96), 0.8, [0.6, 0.65, 0.9], 0.3);
    });
    let (w, h) = size(canvas);
    let room = h * 0.042;
    let reach = (w * 0.4).min(h * 0.72);
    let radius = (h * 0.0175).min(reach * 0.06);
    // All come back into line once a minute.
    let place = |i: i32, t: f32| {
        let swings = 15.0 + i as f32;
        let phase = t / 60.0 * swings * TAU;
        (w / 2.0 + reach * phase.sin(), h * 0.5 + (i - BALLS / 2) as f32 * room)
    };
    // The threads joining one ball to the next show the wave.
    for i in 0..BALLS - 1 {
        canvas.line(place(i, time), place(i + 1, time), 0.7, [0.75, 0.8, 1.0], 0.22);
    }
    for i in 0..BALLS {
        let colour = rainbow(i as f32 / BALLS as f32 * 0.85 + 0.5).map(|c| 0.2 + 0.8 * c);
        let (_, y) = place(i, time);
        canvas.line((w / 2.0 - reach, y), (w / 2.0 + reach, y), 0.5, colour, 0.1);
        let mut last = place(i, time - 0.6);
        for k in 1..=20 {
            let t = k as f32 / 20.0;
            let next = place(i, time - 0.6 * (1.0 - t));
            canvas.line(last, next, radius * (0.15 + 0.6 * t), colour, 0.12 * t);
            last = next;
        }
        canvas.glow(last.0, last.1, radius * 3.4, colour, 0.5);
        canvas.sphere(last.0, last.1, radius, colour, (-0.6, -0.8));
    }
}

/// Rings of bright arcs turning, stretching and closing.
pub(crate) fn arc_dance(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    const RINGS: usize = 11;
    let time = clock(time);
    let pixel = 1.0 / canvas.height as f32;
    const HUES: [Rgb; 4] = [[1.0, 0.28, 0.45], [1.0, 0.72, 0.2], [0.15, 0.88, 0.75], [0.35, 0.5, 1.0]];
    let gap = 0.039;
    let inner = 0.055;
    // Each ring: how many arcs, their turn, half their length, and colour.
    let rings: [(f32, f32, f32, Rgb); RINGS] = std::array::from_fn(|i| {
        let k = i as f32;
        let arcs = 1.0 + (i % 3) as f32;
        let speed = (0.25 + 0.5 * hash(i as i32, 1)) * if i % 2 == 0 { 1.0 } else { -1.0 };
        let turn = time * speed + k * 0.9 + 0.6 * (time * 0.31 + k).sin();
        let fill = 0.5 + 0.34 * (time * (0.23 + 0.03 * k) + k * 1.7).sin();
        (arcs, turn, PI / arcs * fill, blend_loop(&HUES, k / RINGS as f32 + time * 0.025))
    });
    per_pixel(canvas, |x, y| {
        let r = x.hypot(y);
        let mut colour = mix([0.075, 0.07, 0.15], [0.015, 0.015, 0.04], r * 1.4);
        let slot = ((r - inner) / gap).round();
        let heart = (1.0 - r / 0.05).max(0.0);
        colour = mix(colour, [0.9, 0.92, 1.0], heart * heart * (0.7 + 0.3 * (time * 1.3).sin()) * 2.0);
        if slot < -1.0 || slot > RINGS as f32 {
            return colour;
        }
        let a = y.atan2(x);
        // This ring, and the glow of the two beside it.
        for i in (slot as i32 - 1)..=(slot as i32 + 1) {
            if i < 0 || i >= RINGS as i32 {
                continue;
            }
            let (arcs, turn, half, tint) = rings[i as usize];
            let radius = inner + i as f32 * gap;
            if (r - radius).abs() >= gap * 1.3 {
                continue;
            }
            let period = TAU / arcs;
            let along = (a - turn + period / 2.0).rem_euclid(period) - period / 2.0;
            // The distance to the arc, with its ends rounded.
            let past = (along.abs() - half).max(0.0);
            let d = if past > 0.0 {
                let (s, c) = past.sin_cos();
                (r * c - radius).hypot(r * s)
            } else {
                (r - radius).abs()
            };
            let thick = gap * 0.29;
            let glow = (1.0 - d / (gap * 1.3)).max(0.0);
            colour = std::array::from_fn(|k| colour[k] + tint[k] * glow * glow * 0.32);
            // A faint track all the way round.
            colour = mix(colour, tint, cover(0.0012 - (r - radius).abs(), pixel) * 0.22);
            let shade = 1.0 - (d / thick).min(1.0).powi(2) * 0.25;
            let head = (along / half.max(0.01) * 0.5 + 0.5).clamp(0.0, 1.0);
            let body = mix(tint.map(|c| c * 0.55), mix(tint, [1.0; 3], 0.25), head).map(|c| c * shade);
            colour = mix(colour, body, cover(thick - d, pixel));
        }
        colour
    });
}
