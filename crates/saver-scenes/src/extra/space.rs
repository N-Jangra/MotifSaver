//! Points in three dimensions, seen from a camera looking along z.

use crate::draw::Rgb;
use crate::Canvas;

pub(crate) type Point = [f32; 3];

pub(crate) fn add(a: Point, b: Point) -> Point {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Turned about the upright axis, then tipped towards the viewer.
pub(crate) fn turned(p: Point, spin: f32, tip: f32) -> Point {
    let (s, c) = spin.sin_cos();
    let (x, z) = (p[0] * c - p[2] * s, p[0] * s + p[2] * c);
    let (s, c) = tip.sin_cos();
    [x, p[1] * c - z * s, p[1] * s + z * c]
}

/// Where a point shows, with y pointing up.
pub(crate) fn seen(canvas: &Canvas, p: Point) -> (f32, f32) {
    let zoom = canvas.height as f32 * 1.1 / p[2].max(0.05);
    (canvas.width as f32 / 2.0 + p[0] * zoom, canvas.height as f32 / 2.0 - p[1] * zoom)
}

/// Flat faces, painted from the farthest to the nearest.
#[derive(Default)]
pub(crate) struct Faces(Vec<(f32, Vec<Point>, Rgb)>);

impl Faces {
    pub(crate) fn add(&mut self, corners: &[Point], colour: Rgb) {
        if corners.iter().all(|c| c[2] > 0.25) {
            let depth = corners.iter().map(|c| c.iter().map(|v| v * v).sum::<f32>()).sum::<f32>() / corners.len() as f32;
            self.0.push((depth, corners.to_vec(), colour));
        }
    }

    /// A box round `centre`, its edges turned by `spin` and `tip`.
    pub(crate) fn cube(&mut self, centre: Point, half: Point, spin: f32, tip: f32, colour: Rgb) {
        let corner = |i: usize| {
            let p = std::array::from_fn(|k| if i >> k & 1 == 1 { half[k] } else { -half[k] });
            add(centre, turned(p, spin, tip))
        };
        for face in [[0, 1, 3, 2], [4, 6, 7, 5], [0, 4, 5, 1], [2, 3, 7, 6], [0, 2, 6, 4], [1, 5, 7, 3]] {
            self.add(&face.map(corner), colour);
        }
    }

    /// Lit from above and to the left, darker with distance up to `fade`.
    pub(crate) fn paint(mut self, canvas: &mut Canvas, fade: f32) {
        self.0.sort_by(|a, b| b.0.total_cmp(&a.0));
        for (depth, corners, colour) in self.0 {
            let (u, v) = (sub(corners[1], corners[0]), sub(corners[corners.len() - 1], corners[0]));
            let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let long = n.iter().map(|v| v * v).sum::<f32>().sqrt().max(1e-6);
            let light = 0.3 + 0.7 * ((n[0] * -0.35 + n[1] * 0.6 + n[2] * -0.72) / long).abs();
            let near = (1.0 - depth.sqrt() / fade).clamp(0.05, 1.0).powf(0.6);
            let flat: Vec<_> = corners.iter().map(|&c| seen(canvas, c)).collect();
            canvas.polygon(&flat, colour.map(|v| v * light * near), 1.0);
        }
    }
}
