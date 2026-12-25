use crate::config::Config;
use crate::draw::{font, rainbow, text, Mask, Rgb};
use crate::{hash, pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;

/// Where something bouncing between 0 and `room` is after travelling `distance`.
fn bounce(distance: f32, room: f32) -> (f32, i32) {
    if room <= 0.0 {
        return (0.0, 0);
    }
    let along = distance.rem_euclid(room * 2.0);
    let place = if along > room { room * 2.0 - along } else { along };
    (place, (distance / room) as i32)
}

/// Your text, or a picture, bouncing about and changing colour at each wall.
#[derive(Default)]
pub struct Logo {
    text: String,
    picture: Option<image::RgbaImage>,
    mask: Mask,
}

impl Scene for Logo {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn configure(&mut self, config: &Config) {
        self.text = config.logo_text.clone();
        self.picture = config
            .logo_path()
            .and_then(|path| image::open(path).ok())
            .map(|picture| picture.thumbnail(260, 180).to_rgba8());
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        let words = if self.text.is_empty() { "MotifSaver" } else { &self.text };
        if let Some(font) = font() {
            // Long text is made smaller so that it still has room to move.
            let size = (canvas.width as f32 * 1.2 / words.chars().count().max(1) as f32).min(90.0);
            self.mask = text(font, words, size);
        }
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        canvas.clear([0.0; 3]);
        let (width, height) = match &self.picture {
            Some(picture) => (picture.width() as usize, picture.height() as usize),
            None => (self.mask.width, self.mask.height),
        };
        let (x, across) = bounce(time * 83.0, canvas.width as f32 - width as f32);
        let (y, down) = bounce(time * 57.0 + 40.0, canvas.height as f32 - height as f32);
        let (x, y) = (x as i32, y as i32);
        match &self.picture {
            Some(picture) => {
                for (px, py, pixel) in picture.enumerate_pixels() {
                    let [r, g, b, a] = pixel.0.map(|v| f32::from(v) / 255.0);
                    canvas.blend(x + px as i32, y + py as i32, [r, g, b], a);
                }
            }
            None => canvas.stamp(&self.mask, x, y, rainbow((across + down) as f32 * 0.137 + 0.55)),
        }
    }
}

const STEP: i32 = 18;

#[derive(Clone, Copy)]
struct Pipe {
    x: i32,
    y: i32,
    direction: (i32, i32),
    colour: Rgb,
}

/// Pipes growing across the screen until it is full, then starting again.
#[derive(Default)]
pub struct Pipes {
    pipes: Vec<Pipe>,
    steps: u32,
    drawn_until: f32,
    clears: i32,
}

impl Pipes {
    fn step(&mut self, canvas: &mut Canvas) {
        let (columns, rows) = (canvas.width as i32 / STEP, canvas.height as i32 / STEP);
        if self.steps >= (columns * rows).max(1) as u32 / 3 || self.pipes.is_empty() {
            canvas.clear([0.0; 3]);
            self.clears += 1;
            self.steps = 0;
            self.pipes = (0..4)
                .map(|i| Pipe {
                    x: (hash(i, self.clears) * columns as f32) as i32,
                    y: (hash(i + 9, self.clears) * rows as f32) as i32,
                    direction: (1, 0),
                    colour: rainbow(hash(i + 31, self.clears)),
                })
                .collect();
        }
        self.steps += 1;
        for (i, pipe) in self.pipes.iter_mut().enumerate() {
            let chance = hash(self.steps as i32, i as i32 * 131 + self.clears);
            if chance < 0.22 {
                // A quarter turn one way or the other.
                let (dx, dy) = pipe.direction;
                pipe.direction = if chance < 0.11 { (dy, -dx) } else { (-dy, dx) };
                let joint = ((pipe.x * STEP + STEP / 2) as f32, (pipe.y * STEP + STEP / 2) as f32);
                canvas.dot(joint.0, joint.1, 6.5, pipe.colour, 1.0);
            }
            let from = (pipe.x, pipe.y);
            pipe.x = (pipe.x + pipe.direction.0).rem_euclid(columns.max(1));
            pipe.y = (pipe.y + pipe.direction.1).rem_euclid(rows.max(1));
            // Leaving one side and arriving at the other is not drawn across.
            if (pipe.x - from.0).abs() + (pipe.y - from.1).abs() == 1 {
                let centre = |(x, y): (i32, i32)| {
                    ((x * STEP + STEP / 2) as f32, (y * STEP + STEP / 2) as f32)
                };
                let (a, b) = (centre(from), centre((pipe.x, pipe.y)));
                canvas.line(a, b, 4.5, pipe.colour.map(|c| c * 0.6), 1.0);
                canvas.line(a, b, 1.5, pipe.colour, 1.0);
            }
        }
    }
}

impl Scene for Pipes {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        canvas.clear([0.0; 3]);
        self.pipes.clear();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        const PER_SECOND: f32 = 14.0;
        // After a stall, do not try to catch up all at once.
        self.drawn_until = self.drawn_until.max(time - 1.0);
        while self.drawn_until <= time {
            self.step(canvas);
            self.drawn_until += 1.0 / PER_SECOND;
        }
    }
}

/// Fields of colour flowing through each other.
#[derive(Default)]
pub struct Plasma;

impl Scene for Plasma {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 270);
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let t = time * 0.35;
        canvas.paint(|x, y| {
            let value = (x * 9.0 + t).sin()
                + (y * 7.0 - t * 1.3).sin()
                + ((x + y) * 6.0 + t * 0.7).sin()
                + ((x - 0.5).hypot(y - 0.5) * 16.0 - t * 1.7).sin();
            rainbow(value * 0.14 + t * 0.08).map(|c| c * 0.85)
        });
    }
}

/// A slow dive into the edge of the Mandelbrot set, and back out.
#[derive(Default)]
pub struct Fractal;

impl Scene for Fractal {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 216);
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        const LIMIT: u32 = 90;
        let aspect = f64::from(canvas.width) / f64::from(canvas.height);
        // 0 to 1 and back, so that the zoom never jumps.
        let dive = 0.5 - 0.5 * (f64::from(time) * 0.07).cos();
        let span = 2.8 * (-dive * 9.0).exp();
        canvas.paint(|x, y| {
            let cr = -0.743_643_887 + (f64::from(x) - 0.5) * span * aspect;
            let ci = 0.131_825_904 + (f64::from(y) - 0.5) * span;
            let (mut r, mut i, mut n) = (0.0f64, 0.0f64, 0);
            while n < LIMIT && r * r + i * i < 16.0 {
                (r, i) = (r * r - i * i + cr, 2.0 * r * i + ci);
                n += 1;
            }
            if n == LIMIT {
                return [0.0, 0.0, 0.03];
            }
            // The fraction smooths the steps between iteration counts.
            let smooth = f64::from(n) + 1.0 - (r * r + i * i).ln().ln() / std::f64::consts::LN_2;
            rainbow(smooth as f32 * 0.022 + 0.6).map(|c| c * (smooth as f32 / 12.0).min(1.0))
        });
    }
}

const CELL: i32 = 6;

/// Conway's Game of Life. New cells are bright; dead ones fade.
#[derive(Default)]
pub struct Life {
    cells: Vec<bool>,
    columns: i32,
    rows: i32,
    next: f32,
    generation: i32,
}

impl Life {
    fn seed(&mut self) {
        let (columns, generation) = (self.columns.max(1), self.generation);
        self.cells = (0..self.columns * self.rows)
            .map(|i| hash(i % columns + generation * 17, i / columns) > 0.72)
            .collect();
    }

    fn advance(&mut self) {
        self.generation += 1;
        let (columns, rows) = (self.columns, self.rows);
        let alive = |x: i32, y: i32| {
            self.cells[(y.rem_euclid(rows) * columns + x.rem_euclid(columns)) as usize]
        };
        let next: Vec<bool> = (0..columns * rows)
            .map(|i| {
                let (x, y) = (i % columns, i / columns);
                let around = (-1..=1)
                    .flat_map(|dy| (-1..=1).map(move |dx| (dx, dy)))
                    .filter(|&(dx, dy)| (dx, dy) != (0, 0) && alive(x + dx, y + dy))
                    .count();
                around == 3 || (around == 2 && alive(x, y))
            })
            .collect();
        self.cells = next;
        // Small boards settle into still shapes, so begin again now and then.
        if self.generation % 900 == 0 {
            self.seed();
        }
    }
}

impl Scene for Life {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        canvas.clear([0.0; 3]);
        (self.columns, self.rows) = (canvas.width as i32 / CELL, canvas.height as i32 / CELL);
        self.seed();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        if time < self.next {
            return;
        }
        self.next = (self.next + 0.1).max(time);
        canvas.darken(0.72);
        for (i, _) in self.cells.iter().enumerate().filter(|(_, alive)| **alive) {
            let (x, y) = (i as i32 % self.columns, i as i32 / self.columns);
            let colour = rainbow(0.42 + 0.15 * x as f32 / self.columns as f32);
            for py in 0..CELL - 1 {
                for px in 0..CELL - 1 {
                    canvas.blend(x * CELL + px, y * CELL + py, colour, 1.0);
                }
            }
        }
        self.advance();
    }
}
