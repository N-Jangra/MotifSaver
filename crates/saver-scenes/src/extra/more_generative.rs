//! Ten more pictures that grow by themselves. Each is painted onto its own
//! paper, faded out when its time is up, and begun again differently.

use crate::art::{cloud, mix, noise};
use crate::draw::Rgb;
use crate::{hash, pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;
use std::f32::consts::{PI, TAU};

const RATE: f32 = 30.0;
const FADE_IN: f32 = 0.5;
const FADE_OUT: f32 = 2.5;

/// A small random number source, so that every round differs.
struct Dice(u32);

impl Dice {
    fn new(round: i64) -> Self {
        let mut dice = Dice((round as u32).wrapping_add(7).wrapping_mul(2_654_435_761) | 1);
        (0..8).for_each(|_| {
            dice.next();
        });
        dice
    }

    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / (1 << 24) as f32
    }

    fn range(&mut self, from: f32, to: f32) -> f32 {
        from + (to - from) * self.next()
    }

    fn below(&mut self, limit: usize) -> usize {
        ((self.next() * limit as f32) as usize).min(limit.saturating_sub(1))
    }
}

/// One kind of picture.
trait Piece: Default {
    const ROWS: u32;
    const SECONDS: f32;
    /// Readies the state and lays the clean paper.
    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice);
    /// One thirtieth of a second more.
    fn step(&mut self, paper: &mut Canvas, dice: &mut Dice, frame: u32);
    /// What moves over the paper without staying on it.
    fn over(&self, _canvas: &mut Canvas) {}
    /// The colour the picture fades to and from.
    fn ground(&self) -> Rgb;
}

struct Show<P: Piece> {
    piece: P,
    paper: Canvas,
    dice: Dice,
    round: Option<i64>,
    frames: u32,
}

impl<P: Piece + 'static> Show<P> {
    fn boxed() -> Box<dyn Scene> {
        Box::new(Self { piece: P::default(), paper: Canvas::default(), dice: Dice(1), round: None, frames: 0 })
    }
}

impl<P: Piece> Scene for Show<P> {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, P::ROWS);
        self.paper.set_size(canvas.width, canvas.height);
        self.round = None;
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        if (self.paper.width, self.paper.height) != (canvas.width, canvas.height) {
            self.paper.set_size(canvas.width, canvas.height);
            self.round = None;
        }
        let time = if time.is_finite() { time } else { 0.0 };
        let round = (time / P::SECONDS).floor() as i64;
        let into = time.rem_euclid(P::SECONDS);
        let want = (into * RATE) as u32;
        if self.round != Some(round) {
            self.round = Some(round);
            self.piece = P::default();
            self.dice = Dice::new(round);
            self.frames = 0;
            self.piece.start(&mut self.paper, &mut self.dice);
        }
        // Keep pace with the clock, without a long catch-up after a pause.
        for _ in 0..want.saturating_sub(self.frames).min(6) {
            self.frames += 1;
            self.piece.step(&mut self.paper, &mut self.dice, self.frames);
        }
        self.frames = self.frames.max(want);
        canvas.pixels.copy_from_slice(&self.paper.pixels);
        self.piece.over(canvas);
        let shown = (into / FADE_IN).min((P::SECONDS - into) / FADE_OUT).clamp(0.0, 1.0);
        if shown < 1.0 {
            fade(canvas, self.piece.ground(), shown);
        }
    }
}

/// Leaves `shown` of the picture, the rest being the ground colour.
fn fade(canvas: &mut Canvas, ground: Rgb, shown: f32) {
    let keep = (shown * 256.0) as i32;
    let ground = ground.map(|v| (v * 255.0) as i32);
    for pixel in canvas.pixels.as_chunks_mut::<4>().0 {
        for (byte, g) in pixel.iter_mut().zip(ground) {
            *byte = (g + (((i32::from(*byte) - g) * keep) >> 8)) as u8;
        }
    }
}

fn dims(canvas: &Canvas) -> (f32, f32) {
    (canvas.width as f32, canvas.height as f32)
}

const fn hex(v: u32) -> Rgb {
    [((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0]
}

/// A colour part of the way along a list of colours, joined end to end.
fn along(colours: &[Rgb], t: f32) -> Rgb {
    let t = t.rem_euclid(1.0) * colours.len() as f32;
    let i = t as usize % colours.len();
    mix(colours[i], colours[(i + 1) % colours.len()], t.fract())
}

// ---------------------------------------------------------------- flow field

const FLOW_PAPER: Rgb = hex(0xf1e9da);
const FLOW_INKS: [[Rgb; 5]; 3] = [
    [hex(0x1d3557), hex(0x2a9d8f), hex(0xe9c46a), hex(0xf4a261), hex(0xc8553d)],
    [hex(0x22223b), hex(0x4a4e69), hex(0x9a8c98), hex(0xbc4749), hex(0xd9a441)],
    [hex(0x003049), hex(0x2f6690), hex(0x81b29a), hex(0xf2a65a), hex(0x9e2a2b)],
];

struct Stream {
    at: (f32, f32),
    radius: f32,
    colour: Rgb,
    id: u32,
    way: f32,
    length: u32,
}

/// Ribbons following one current, never crossing.
#[derive(Default)]
struct Flow {
    streams: Vec<Stream>,
    taken: Vec<u32>,
    columns: i32,
    rows: i32,
    cell: f32,
    seed: f32,
    inks: usize,
    next: u32,
}

impl Flow {
    /// Whether a disc is free of every other ribbon.
    fn free(&self, at: (f32, f32), radius: f32, id: u32) -> bool {
        let reach = (radius / self.cell).ceil() as i32;
        let (cx, cy) = ((at.0 / self.cell) as i32, (at.1 / self.cell) as i32);
        (-reach..=reach).all(|dy| {
            (-reach..=reach).all(|dx| {
                let (x, y) = (cx + dx, cy + dy);
                if x < 0 || y < 0 || x >= self.columns || y >= self.rows || ((dx * dx + dy * dy) as f32).sqrt() * self.cell > radius {
                    return true;
                }
                let owner = self.taken[(y * self.columns + x) as usize];
                owner == 0 || owner == id
            })
        })
    }

    fn mark(&mut self, at: (f32, f32), radius: f32, id: u32) {
        let reach = (radius / self.cell).ceil() as i32;
        let (cx, cy) = ((at.0 / self.cell) as i32, (at.1 / self.cell) as i32);
        for dy in -reach..=reach {
            for dx in -reach..=reach {
                let (x, y) = (cx + dx, cy + dy);
                if x >= 0 && y >= 0 && x < self.columns && y < self.rows && ((dx * dx + dy * dy) as f32).sqrt() * self.cell <= radius {
                    self.taken[(y * self.columns + x) as usize] = id;
                }
            }
        }
    }
}

impl Piece for Flow {
    const ROWS: u32 = 540;
    const SECONDS: f32 = 40.0;

    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice) {
        paper.clear(FLOW_PAPER);
        self.cell = 3.0;
        self.columns = (paper.width as f32 / self.cell) as i32 + 1;
        self.rows = (paper.height as f32 / self.cell) as i32 + 1;
        self.taken = vec![0; (self.columns * self.rows) as usize];
        self.seed = dice.range(0.0, 200.0);
        self.inks = dice.below(FLOW_INKS.len());
    }

    fn step(&mut self, paper: &mut Canvas, dice: &mut Dice, _frame: u32) {
        let (w, h) = dims(paper);
        let gap = 3.5;
        for _ in 0..400 {
            if self.streams.len() >= 36 {
                break;
            }
            // Wide ribbons first, then finer ones in what room is left.
            let room = (1.0 - self.next as f32 / 500.0).max(0.0);
            let radius = 2.0 + dice.next().powi(3) * 11.0 * room + 2.0 * room;
            let at = (dice.range(0.0, w), dice.range(0.0, h));
            let id = self.next + 1;
            if !self.free(at, radius + gap + 4.0, id) {
                continue;
            }
            self.next = id;
            let band = noise(at.0 / h * 2.2 + self.seed, at.1 / h * 2.2) * 2.4 + dice.next() * 0.35;
            let colour = FLOW_INKS[self.inks][(band * 5.0) as usize % 5];
            for way in [1.0, -1.0] {
                self.streams.push(Stream { at, radius, colour, id, way, length: 0 });
            }
        }
        let mut streams = std::mem::take(&mut self.streams);
        streams.retain_mut(|s| {
            for _ in 0..2 {
                let angle = noise(s.at.0 / h * 1.7 + self.seed, s.at.1 / h * 1.7 + self.seed) * TAU * 1.6;
                let next = (s.at.0 + angle.cos() * 2.2 * s.way, s.at.1 + angle.sin() * 2.2 * s.way);
                let outside = next.0 < -20.0 || next.1 < -20.0 || next.0 > w + 20.0 || next.1 > h + 20.0;
                if outside || s.length > 180 || !self.free(next, s.radius + gap, s.id) {
                    return false;
                }
                paper.line(s.at, next, s.radius, s.colour, 1.0);
                self.mark(next, s.radius, s.id);
                s.at = next;
                s.length += 1;
            }
            true
        });
        self.streams = streams;
    }

    fn ground(&self) -> Rgb {
        FLOW_PAPER
    }
}

// ---------------------------------------------------------------- watercolour

const WASH_PAPER: Rgb = hex(0xf6f1e7);
const PIGMENTS: [[Rgb; 4]; 4] = [
    [hex(0x1f6f8b), hex(0x99bbad), hex(0xe4a11b), hex(0xc94c4c)],
    [hex(0x5b4b8a), hex(0xd1618a), hex(0xf29e6d), hex(0x3a7ca5)],
    [hex(0x2d6a4f), hex(0x95b85c), hex(0xe9b44c), hex(0x457b9d)],
    [hex(0x274c77), hex(0x6096ba), hex(0xbc4b32), hex(0xdd9e59)],
];

/// Blots of thin paint, laid one transparent coat on another.
#[derive(Default)]
struct Wash {
    shape: Vec<(f32, f32)>,
    colour: Rgb,
    pigments: usize,
    blots: u32,
}

/// Roughens an outline by moving the middle of every side, again and again.
fn roughen(shape: &[(f32, f32)], depth: u32, amount: f32, dice: &mut Dice) -> Vec<(f32, f32)> {
    let mut shape = shape.to_vec();
    for _ in 0..depth {
        let mut next = Vec::with_capacity(shape.len() * 2);
        for (i, &a) in shape.iter().enumerate() {
            let b = shape[(i + 1) % shape.len()];
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            // Roughly bell shaped, so that most moves are small.
            let out = (dice.next() + dice.next() + dice.next() - 1.5) * amount;
            let slide = 0.5 + (dice.next() - 0.5) * 0.5;
            next.push(a);
            next.push((a.0 + dx * slide + dy * out, a.1 + dy * slide - dx * out));
        }
        shape = next;
    }
    shape
}

impl Piece for Wash {
    const ROWS: u32 = 360;
    const SECONDS: f32 = 42.0;

    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice) {
        self.pigments = dice.below(PIGMENTS.len());
        let seed = dice.next() * 90.0;
        // The tooth of the paper.
        paper.paint(|x, y| {
            let grain = cloud(x * 260.0 + seed, y * 150.0) - 0.5;
            WASH_PAPER.map(|v| v + grain * 0.07)
        });
    }

    fn step(&mut self, paper: &mut Canvas, dice: &mut Dice, frame: u32) {
        const COATS: u32 = 26;
        let (w, h) = dims(paper);
        let coat = (frame - 1) % COATS;
        if self.blots >= 30 && coat == 0 {
            self.shape.clear();
            return;
        }
        if coat == 0 {
            // Places spread evenly along a winding sequence.
            let k = self.blots as f32;
            let x = (0.5 + k * 0.754_877_7 + dice.range(-0.06, 0.06)).rem_euclid(1.0) * 0.86 + 0.07;
            let y = (0.5 + k * 0.569_840_3 + dice.range(-0.06, 0.06)).rem_euclid(1.0) * 0.76 + 0.12;
            let at = if self.blots == 0 { (w * 0.5, h * 0.5) } else { (x * w, y * h) };
            let radius = h.min(w) * dice.range(0.1, 0.23);
            let corners: Vec<_> = (0..9)
                .map(|i| {
                    let a = i as f32 / 9.0 * TAU;
                    let r = radius * dice.range(0.75, 1.2);
                    (at.0 + a.cos() * r, at.1 + a.sin() * r)
                })
                .collect();
            self.shape = roughen(&corners, 3, 0.45, dice);
            self.colour = PIGMENTS[self.pigments][(self.blots as usize + dice.below(2)) % 4];
            self.blots += 1;
        }
        if self.shape.is_empty() {
            return;
        }
        let layer = roughen(&self.shape, 2, 0.55, dice);
        paper.polygon(&layer, self.colour, 0.033);
        // A few flecks thrown off the brush.
        for _ in 0..2 {
            let p = layer[dice.below(layer.len())];
            let (dx, dy) = (dice.range(-14.0, 14.0), dice.range(-14.0, 14.0));
            paper.dot(p.0 + dx, p.1 + dy, dice.range(0.4, 1.8), self.colour, 0.35);
        }
    }

    fn ground(&self) -> Rgb {
        WASH_PAPER
    }
}

// ---------------------------------------------------------------- guilloche

const NIGHT: Rgb = hex(0x070a14);
const FOILS: [[Rgb; 3]; 4] = [
    [hex(0xf2c265), hex(0xfff0c2), hex(0xd9844a)],
    [hex(0x4fd6c4), hex(0xc4fff1), hex(0x4a86d9)],
    [hex(0xe879a8), hex(0xffd6e7), hex(0x9a6ee8)],
    [hex(0x8fd16a), hex(0xeeffc9), hex(0x36a69a)],
];

struct Band {
    radius: f32,
    swing: f32,
    lobes: f32,
    strands: u32,
    colour: Rgb,
}

/// The lace of engine turning, as on a bank note.
#[derive(Default)]
struct Lace {
    bands: Vec<Band>,
}

const SWEEP: u32 = 70;

impl Lace {
    fn point(band: &Band, centre: (f32, f32), angle: f32, strand: u32) -> (f32, f32) {
        let phase = strand as f32 / band.strands as f32 * TAU;
        let r = band.radius + band.swing * (band.lobes * angle + phase).sin() + band.swing * 0.22 * (band.lobes * 2.0 * angle - phase).sin();
        (centre.0 + angle.cos() * r, centre.1 + angle.sin() * r)
    }
}

impl Piece for Lace {
    const ROWS: u32 = 540;
    const SECONDS: f32 = 26.0;

    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice) {
        let (w, h) = dims(paper);
        paper.paint(|x, y| {
            let far = ((x - 0.5) * w / h).hypot(y - 0.5);
            mix(hex(0x111a30), NIGHT, far * 1.5)
        });
        let foil = FOILS[dice.below(FOILS.len())];
        let outer = w.min(h) * 0.47;
        // From the rim inwards, each band a share of the radius.
        let mut edge = outer;
        for (i, share) in [0.11, 0.2, 0.08, 0.17, 0.1, 0.1].into_iter().enumerate() {
            let swing = outer * share * 0.5;
            let lobes = (dice.range(7.0, 15.0) + if i < 2 { 14.0 } else { 0.0 }).floor().max(5.0);
            self.bands.push(Band { radius: edge - swing, swing: swing / 1.15, lobes, strands: 7 + dice.below(6) as u32, colour: foil[(i + dice.below(2)) % 3] });
            edge -= swing * 2.0 + outer * 0.012;
        }
    }

    fn step(&mut self, paper: &mut Canvas, _dice: &mut Dice, frame: u32) {
        let (w, h) = dims(paper);
        let centre = (w / 2.0, h / 2.0);
        // Each band begins a little after the one outside it.
        for (i, band) in self.bands.iter().enumerate() {
            let Some(at) = frame.checked_sub(i as u32 * 34 + 1).filter(|&at| at < SWEEP) else { continue };
            const PARTS: u32 = 14;
            let angle = |k: u32| {
                let t = (at * PARTS + k) as f32 / (SWEEP * PARTS) as f32;
                t * TAU * if i % 2 == 0 { 1.0 } else { -1.0 } - PI / 2.0
            };
            for strand in 0..band.strands {
                for k in 0..PARTS {
                    let (from, to) = (Self::point(band, centre, angle(k), strand), Self::point(band, centre, angle(k + 1), strand));
                    paper.line(from, to, 0.35, band.colour, 0.52);
                }
            }
            for edge in [band.radius - band.swing * 1.2, band.radius + band.swing * 1.2] {
                for k in 0..PARTS {
                    let p = |k| (centre.0 + angle(k).cos() * edge, centre.1 + angle(k).sin() * edge);
                    paper.line(p(k), p(k + 1), 0.3, band.colour, 0.34);
                }
            }
        }
    }

    fn ground(&self) -> Rgb {
        NIGHT
    }
}

// ---------------------------------------------------------------- wood rings

const BARK_GROUND: Rgb = hex(0x120d0b);
const AROUND: usize = 480;

/// The end of a log, grown a year at a time.
#[derive(Default)]
struct Timber {
    radius: Vec<f32>,
    centre: (f32, f32),
    seed: f32,
    limit: f32,
    /// How far through the present year.
    season: f32,
    year: u32,
}

impl Timber {
    fn point(&self, i: usize, more: f32) -> (f32, f32) {
        let a = (i % AROUND) as f32 / AROUND as f32 * TAU;
        let r = self.radius[i % AROUND] + more;
        (self.centre.0 + a.cos() * r, self.centre.1 + a.sin() * r)
    }
}

impl Piece for Timber {
    const ROWS: u32 = 540;
    const SECONDS: f32 = 34.0;

    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice) {
        let (w, h) = dims(paper);
        paper.clear(BARK_GROUND);
        self.centre = (w * dice.range(0.44, 0.56), h * dice.range(0.44, 0.56));
        self.seed = dice.range(0.0, 500.0);
        self.limit = w.min(h) * 0.46;
        self.radius = vec![2.0; AROUND];
        paper.dot(self.centre.0, self.centre.1, 3.0, hex(0x6b3f22), 1.0);
    }

    fn step(&mut self, paper: &mut Canvas, _dice: &mut Dice, _frame: u32) {
        let mean = self.radius.iter().sum::<f32>() / AROUND as f32;
        if mean >= self.limit {
            return;
        }
        let lasting = 9.0 + hash(self.year as i32, 5) * 9.0;
        let before = self.season;
        self.season += 1.0 / lasting;
        // Pale spring wood, darkening to a thin summer line.
        let dark = ((before - 0.55) / 0.45).clamp(0.0, 1.0).powi(2);
        let heart = (mean / self.limit).clamp(0.0, 1.0);
        let pale = mix(hex(0xb9733f), hex(0xe8bd83), heart * 1.3 - 0.2);
        let tone = mix(pale, hex(0x6e3a1c), dark);
        let old: Vec<(f32, f32)> = (0..=AROUND).map(|i| self.point(i, -0.8)).collect();
        for i in 0..AROUND {
            let a = i as f32 / AROUND as f32 * TAU;
            let lopsided = noise(a.cos() * 1.3 + self.seed, a.sin() * 1.3 + self.year as f32 * 0.09);
            let fine = noise(a.cos() * 9.0 + self.seed, a.sin() * 9.0 + self.year as f32 * 0.3);
            self.radius[i] += 0.76 * (0.3 + lopsided * 1.25 + fine * 0.22);
        }
        // Keep neighbours together so the rings stay smooth.
        let was = self.radius.clone();
        for (i, r) in self.radius.iter_mut().enumerate() {
            *r = was[(i + AROUND - 1) % AROUND] * 0.2 + was[i] * 0.6 + was[(i + 1) % AROUND] * 0.2;
        }
        for i in 0..AROUND {
            let grain = (hash(i as i32 / 2, 9) - 0.5) * 0.07;
            paper.polygon(&[old[i], old[i + 1], self.point(i + 1, 0.6), self.point(i, 0.6)], tone.map(|v| v + grain), 1.0);
            paper.line(self.point(i, 0.0), self.point(i + 1, 0.0), 0.7, tone.map(|v| v + grain), 0.85);
        }
        if self.season >= 1.0 {
            self.season = 0.0;
            self.year += 1;
        }
    }

    fn over(&self, canvas: &mut Canvas) {
        // The bark, always just outside the newest wood.
        for i in 0..AROUND {
            let rough = noise(i as f32 * 0.21, self.seed) * 7.0;
            canvas.line(self.point(i, 3.0), self.point(i + 1, 3.0), 2.6, hex(0xc9a36d), 0.9);
            canvas.line(self.point(i, 7.0 + rough), self.point(i + 1, 7.0 + rough), 3.4, mix(hex(0x3a2418), hex(0x6a452b), hash(i as i32 / 3, 2)), 1.0);
        }
    }

    fn ground(&self) -> Rgb {
        BARK_GROUND
    }
}

// ---------------------------------------------------------------- folding line

const DEEP: Rgb = hex(0x06101a);
const CORALS: [[Rgb; 3]; 3] = [
    [hex(0xff6b6b), hex(0xffd166), hex(0x9d4edd)],
    [hex(0x2ec4b6), hex(0xcbf3f0), hex(0x3a86ff)],
    [hex(0xf72585), hex(0x4cc9f0), hex(0xb8f2a0)],
];

/// A loop that lengthens and has to fold to fit, leaving its old shapes.
#[derive(Default)]
struct Fold {
    nodes: Vec<(f32, f32)>,
    colours: usize,
    frames: u32,
}

impl Fold {
    fn colour(&self) -> Rgb {
        along(&CORALS[self.colours], self.frames as f32 / 420.0)
    }

    fn grow(&mut self, (w, h): (f32, f32), dice: &mut Dice) {
        let near = (w.min(h) / 46.0).max(3.0);
        let edge = near * 0.55;
        let columns = (w / near) as i32 + 1;
        let rows = (h / near) as i32 + 1;
        let place = |p: (f32, f32)| (((p.0 / near) as i32).clamp(0, columns - 1), ((p.1 / near) as i32).clamp(0, rows - 1));
        let mut grid: Vec<Vec<u32>> = vec![Vec::new(); (columns * rows) as usize];
        for (i, &p) in self.nodes.iter().enumerate() {
            let (x, y) = place(p);
            grid[(y * columns + x) as usize].push(i as u32);
        }
        let n = self.nodes.len();
        let old = self.nodes.clone();
        for (i, node) in self.nodes.iter_mut().enumerate() {
            let p = old[i];
            let (a, b) = (old[(i + n - 1) % n], old[(i + 1) % n]);
            let mut push = ((a.0 + b.0) / 2.0 - p.0, (a.1 + b.1) / 2.0 - p.1);
            push = (push.0 * 0.45, push.1 * 0.45);
            let (cx, cy) = place(p);
            for y in (cy - 1).max(0)..=(cy + 1).min(rows - 1) {
                for x in (cx - 1).max(0)..=(cx + 1).min(columns - 1) {
                    for &j in &grid[(y * columns + x) as usize] {
                        let q = old[j as usize];
                        let (dx, dy) = (p.0 - q.0, p.1 - q.1);
                        let far = dx.hypot(dy);
                        if far > 0.01 && far < near {
                            let f = (1.0 - far / near) * 0.42 / far;
                            push.0 += dx * f;
                            push.1 += dy * f;
                        }
                    }
                }
            }
            let long = push.0.hypot(push.1);
            let hold = if long > 1.1 { 1.1 / long } else { 1.0 };
            // Stay inside an oval that nearly fills the screen.
            let (mut x, mut y) = (p.0 + push.0 * hold, p.1 + push.1 * hold);
            let out = ((x - w / 2.0) / (w * 0.46)).hypot((y - h / 2.0) / (h * 0.45));
            if out > 1.0 {
                x = w / 2.0 + (x - w / 2.0) / out;
                y = h / 2.0 + (y - h / 2.0) / out;
            }
            *node = (x, y);
        }
        let mut next = Vec::with_capacity(n + 16);
        for i in 0..n {
            let (a, b) = (self.nodes[i], self.nodes[(i + 1) % n]);
            next.push(a);
            let long = (b.0 - a.0).hypot(b.1 - a.1);
            if n < 4200 && (long > edge * 1.5 || dice.next() < 0.006) {
                next.push(((a.0 + b.0) / 2.0 + dice.range(-0.2, 0.2), (a.1 + b.1) / 2.0 + dice.range(-0.2, 0.2)));
            }
        }
        self.nodes = next;
    }

    fn trace(&self, canvas: &mut Canvas, wide: f32, colour: Rgb, alpha: f32) {
        for (i, &a) in self.nodes.iter().enumerate() {
            canvas.line(a, self.nodes[(i + 1) % self.nodes.len()], wide, colour, alpha);
        }
    }
}

impl Piece for Fold {
    const ROWS: u32 = 540;
    const SECONDS: f32 = 40.0;

    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice) {
        let (w, h) = dims(paper);
        paper.clear(DEEP);
        self.colours = dice.below(CORALS.len());
        let r = w.min(h) * 0.17;
        self.nodes = (0..90)
            .map(|i| {
                let a = i as f32 / 90.0 * TAU;
                (w / 2.0 + a.cos() * r, h / 2.0 + a.sin() * r)
            })
            .collect();
    }

    fn step(&mut self, paper: &mut Canvas, dice: &mut Dice, frame: u32) {
        self.frames = frame;
        let size = dims(paper);
        for _ in 0..2 {
            self.grow(size, dice);
        }
        if frame % 12 == 1 {
            // Older outlines sink into the deep.
            fade(paper, DEEP, 0.95);
            self.trace(paper, 0.4, self.colour(), 0.4);
        }
    }

    fn over(&self, canvas: &mut Canvas) {
        let colour = self.colour();
        self.trace(canvas, 2.6, colour, 0.12);
        self.trace(canvas, 0.9, mix(colour, [1.0; 3], 0.35), 0.95);
    }

    fn ground(&self) -> Rgb {
        DEEP
    }
}

// ---------------------------------------------------------------- leaf veins

const LEAF_NIGHT: Rgb = hex(0x08110d);
/// Blade, rim and vein colours.
const LEAVES: [[Rgb; 3]; 3] = [
    [hex(0x1f5c36), hex(0x3f8c4f), hex(0xdcefa8)],
    [hex(0x8a3b17), hex(0xc4641f), hex(0xffdf9a)],
    [hex(0x6b1f33), hex(0xa63a3f), hex(0xffc7a8)],
];

struct Vein {
    at: (f32, f32),
    parent: usize,
    weight: u32,
    born: u32,
}

/// Veins reaching out to feed every part of a leaf.
#[derive(Default)]
struct Leaf {
    veins: Vec<Vein>,
    wants: Vec<(f32, f32)>,
    kind: usize,
    frame: u32,
    height: f32,
}

impl Piece for Leaf {
    const ROWS: u32 = 540;
    const SECONDS: f32 = 28.0;

    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice) {
        let (w, h) = dims(paper);
        self.height = h;
        self.kind = dice.below(LEAVES.len());
        let [blade, rim, _] = LEAVES[self.kind];
        paper.paint(|x, y| mix(hex(0x14241c), LEAF_NIGHT, ((x - 0.5).hypot(y - 0.5)) * 1.6));
        let long = (w * 0.82).min(h * 1.7);
        let wide = (long * dice.range(0.27, 0.32)).min(h * 0.45);
        let left = (w - long) / 2.0;
        let bend = dice.range(-0.07, 0.07) * long;
        let middle = |t: f32| h / 2.0 + (t * PI).sin() * bend;
        let half = |t: f32| wide * (t.powf(0.7) * PI).sin().max(0.0).powf(0.85) * (1.0 - 0.12 * t);
        const PARTS: usize = 90;
        let mut outline = Vec::with_capacity(PARTS * 2);
        for side in [-1.0f32, 1.0] {
            for k in 0..PARTS {
                let t = k as f32 / PARTS as f32;
                let t = if side < 0.0 { t } else { 1.0 - t };
                let tooth = 1.0 + 0.035 * (t * 26.0).fract();
                outline.push((left + t * long, middle(t) + side * half(t) * tooth));
            }
        }
        paper.line((left - long * 0.09, middle(0.0) + h * 0.05), (left, middle(0.0)), h * 0.008, rim, 1.0);
        paper.polygon(&outline, blade, 1.0);
        for (i, &a) in outline.iter().enumerate() {
            paper.line(a, outline[(i + 1) % outline.len()], 1.1, rim, 1.0);
        }
        // Softly mottle the blade.
        let seed = dice.range(0.0, 99.0);
        let width = paper.width;
        for (i, pixel) in paper.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let (x, y) = ((i as u32 % width) as f32, (i as u32 / width) as f32);
            let shade = 0.82 + cloud(x / h * 9.0 + seed, y / h * 9.0) * 0.36;
            for v in &mut pixel[..3] {
                *v = (f32::from(*v) * shade).min(255.0) as u8;
            }
        }
        while self.wants.len() < 2200 {
            let t = dice.range(0.03, 0.97);
            let s = dice.range(-0.93, 0.93);
            // Fewer are kept where the leaf is narrow.
            if dice.next() * wide < half(t) {
                self.wants.push((left + t * long, middle(t) + s * half(t)));
            }
        }
        // The midrib and its side veins are laid out; growth fills between.
        let step = h / 130.0;
        let count = (long * 0.9 / step) as usize;
        for k in 0..=count {
            let t = k as f32 * step / long;
            self.veins.push(Vein { at: (left + t * long, middle(t)), parent: k.saturating_sub(1), weight: 1, born: k as u32 });
        }
        for pair in 0..7 {
            for side in [-1.0f32, 1.0] {
                let t = 0.07 + pair as f32 * 0.11 + if side > 0.0 { 0.04 } else { 0.0 };
                let mut from = ((t * long / step) as usize).min(count);
                let mut at = self.veins[from].at;
                let mut born = self.veins[from].born;
                let mut angle = dice.range(0.85, 1.05);
                loop {
                    at = (at.0 + angle.cos() * step, at.1 + side * angle.sin() * step);
                    let t = (at.0 - left) / long;
                    if t > 0.96 || (at.1 - middle(t)).abs() > half(t) * 0.82 {
                        break;
                    }
                    born += 2;
                    self.veins.push(Vein { at, parent: from, weight: 1, born });
                    from = self.veins.len() - 1;
                    angle = (angle - 0.018).max(0.3);
                }
            }
        }
        for i in (1..self.veins.len()).rev() {
            let (parent, weight) = (self.veins[i].parent, self.veins[i].weight);
            self.veins[parent].weight += weight;
        }
    }

    fn step(&mut self, _paper: &mut Canvas, dice: &mut Dice, frame: u32) {
        self.frame = frame;
        if frame % 3 != 0 || self.wants.is_empty() || self.veins.len() > 5000 {
            return;
        }
        let stride = self.height / 130.0;
        let reach = stride * 14.0;
        // Only veins already shown may sprout.
        let mut pull = vec![(0.0f32, 0.0f32); self.veins.len()];
        for &want in &self.wants {
            let mut best = (reach, None);
            for (i, v) in self.veins.iter().enumerate().filter(|(_, v)| v.born <= frame) {
                let far = (want.0 - v.at.0).hypot(want.1 - v.at.1);
                if far < best.0 {
                    best = (far, Some(i));
                }
            }
            if let (far, Some(i)) = best {
                let at = self.veins[i].at;
                pull[i].0 += (want.0 - at.0) / far.max(0.01);
                pull[i].1 += (want.1 - at.1) / far.max(0.01);
            }
        }
        let before = self.veins.len();
        for (i, p) in pull.into_iter().enumerate() {
            let long = p.0.hypot(p.1);
            if long < 0.01 {
                continue;
            }
            // Veins lean towards the tip of the leaf.
            let way = (p.0 / long + 0.35 + dice.range(-0.15, 0.15), p.1 / long + dice.range(-0.15, 0.15));
            let norm = way.0.hypot(way.1).max(0.01);
            let from = self.veins[i].at;
            let at = (from.0 + way.0 / norm * stride, from.1 + way.1 / norm * stride);
            if self.veins.iter().any(|v| (v.at.0 - at.0).abs() < stride * 0.4 && (v.at.1 - at.1).abs() < stride * 0.4) {
                continue;
            }
            self.veins.push(Vein { at, parent: i, weight: 1, born: frame });
        }
        let veins = &self.veins;
        let near = stride * 1.8;
        self.wants.retain(|w| !veins.iter().any(|v| (v.at.0 - w.0).hypot(v.at.1 - w.1) < near));
        // Each new twig thickens everything it hangs from.
        for i in before..self.veins.len() {
            let mut at = i;
            while at > 0 {
                at = self.veins[at].parent;
                self.veins[at].weight += 1;
            }
        }
    }

    fn over(&self, canvas: &mut Canvas) {
        let vein = LEAVES[self.kind][2];
        for v in self.veins.iter().skip(1).filter(|v| v.born <= self.frame) {
            let wide = ((v.weight as f32).powf(0.4) * 0.3).min(self.height / 120.0);
            let fresh = 1.0 - ((self.frame - v.born) as f32 / 24.0).min(1.0);
            canvas.line(self.veins[v.parent].at, v.at, wide, mix(vein, [1.0; 3], fresh), 0.78);
        }
    }

    fn ground(&self) -> Rgb {
        LEAF_NIGHT
    }
}

// ---------------------------------------------------------------- ink ridges

/// Sky top, sky bottom, far hills, near hills, sun.
const HOURS: [[Rgb; 5]; 4] = [
    [hex(0xf3d9b1), hex(0xfbeedc), hex(0xd9a88f), hex(0x2b2d42), hex(0xd1495b)],
    [hex(0x1b2a4a), hex(0xe0a899), hex(0xa890a8), hex(0x14182b), hex(0xffe3b0)],
    [hex(0xbfd8d2), hex(0xf4f1e4), hex(0x9dbdb5), hex(0x14333a), hex(0xe98a4a)],
    [hex(0x3d2352), hex(0xf29f67), hex(0xc4607a), hex(0x1d0f2b), hex(0xffd27a)],
];

const RIDGES: u32 = 9;
const PER_RIDGE: u32 = 36;

/// A mountain view brushed in, one range in front of another.
#[derive(Default)]
struct Ridges {
    hour: usize,
    seed: f32,
    birds: (f32, f32),
    frame: u32,
}

impl Piece for Ridges {
    const ROWS: u32 = 540;
    const SECONDS: f32 = 30.0;

    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice) {
        let (w, h) = dims(paper);
        self.hour = dice.below(HOURS.len());
        self.seed = dice.range(0.0, 300.0);
        let [top, low, _, _, sun] = HOURS[self.hour];
        paper.paint(|_, y| mix(top, low, y / 0.6));
        let at = (w * dice.range(0.25, 0.75), h * dice.range(0.19, 0.28));
        paper.glow(at.0, at.1, h * 0.36, sun, 0.45);
        paper.dot(at.0, at.1, h * 0.085, sun, 1.0);
        self.birds = (at.0, at.1);
    }

    fn step(&mut self, paper: &mut Canvas, _dice: &mut Dice, frame: u32) {
        self.frame = frame;
        let ridge = (frame - 1) / PER_RIDGE;
        if ridge >= RIDGES {
            return;
        }
        let (w, h) = dims(paper);
        let [_, low, far, near, _] = HOURS[self.hour];
        let k = (frame - 1) % PER_RIDGE;
        let depth = ridge as f32 / (RIDGES - 1) as f32;
        let ink = mix(far, near, depth.powf(1.2));
        let mist = mix(ink, low, 0.6 - depth * 0.35);
        let base = h * (0.38 + depth * 0.52);
        let rough = h * (0.25 - depth * 0.1);
        let crest = |x: f32| {
            let u = x / h * (2.4 + depth) + self.seed + ridge as f32 * 17.3;
            let peak = 1.0 - (noise(u * 0.9, 0.5) * 2.0 - 1.0).abs();
            base - (peak * 0.6 + cloud(u * 1.6, 3.5) * 0.75 - 0.55) * rough + (noise(u * 24.0, 7.0) - 0.5) * 3.0
        };
        let from = (k as f32 / PER_RIDGE as f32 * w) as u32;
        let to = ((k + 1) as f32 / PER_RIDGE as f32 * w) as u32;
        for x in from..to {
            let top = crest(x as f32);
            for y in top.floor().max(0.0) as u32..paper.height {
                let down = ((y as f32 - top) / (h * 0.2)).clamp(0.0, 1.0);
                let grain = (noise(x as f32 * 0.05 + ridge as f32 * 40.0, y as f32 * 0.22) - 0.5) * 0.05;
                let colour = mix(ink, mist, down * down * (3.0 - 2.0 * down)).map(|v| v + grain);
                paper.blend(x as i32, y as i32, colour, (y as f32 - top + 0.5).clamp(0.0, 1.0));
            }
        }
    }

    fn over(&self, canvas: &mut Canvas) {
        let (w, h) = dims(canvas);
        let ink = HOURS[self.hour][3];
        let t = self.frame as f32 / RATE;
        // A small skein of birds crossing before the sun.
        for i in 0..7 {
            let back = ((i + 1) / 2) as f32;
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let x = (self.birds.0 - w * 0.2 + t * h * 0.025 - back * h * 0.032).rem_euclid(w + 60.0) - 30.0;
            let y = self.birds.1 + side * back * h * 0.016 + (t * 0.7 + i as f32).sin() * 3.0;
            let flap = (t * 5.0 + i as f32 * 1.7).sin() * h * 0.007;
            canvas.line((x - h * 0.012, y - flap), (x, y), 0.7, ink, 0.9);
            canvas.line((x, y), (x + h * 0.012, y - flap), 0.7, ink, 0.9);
        }
    }

    fn ground(&self) -> Rgb {
        HOURS[self.hour][1]
    }
}

// ---------------------------------------------------------------- penrose

const SLATE: Rgb = hex(0x0d0f16);
/// Two tile colours, then the lines between them.
const GLAZES: [[Rgb; 3]; 5] = [
    [hex(0x2a9d8f), hex(0xe9c46a), hex(0x10232b)],
    [hex(0x3d5a80), hex(0xee6c4d), hex(0x101827)],
    [hex(0x7b2cbf), hex(0xff9e9d), hex(0x1a0b2b)],
    [hex(0x1f4e3d), hex(0xa7c957), hex(0x0b1710)],
    [hex(0x264653), hex(0xd8e2dc), hex(0x0e181d)],
];

struct Tile {
    thick: bool,
    corners: [(f32, f32); 3],
    far: f32,
}

/// A tiling that never repeats, spreading from the middle and reglazed.
#[derive(Default)]
struct Penrose {
    tiles: Vec<Tile>,
    first: usize,
    done: usize,
    wave: u32,
    frame: u32,
    reach: f32,
}

const WAVE: u32 = 270;

impl Penrose {
    fn paint(&self, canvas: &mut Canvas, tile: &Tile, grown: f32) {
        let [dull, bright, line] = GLAZES[(self.first + self.wave as usize) % GLAZES.len()];
        let [a, b, c] = tile.corners;
        let middle = ((a.0 + b.0 + c.0) / 3.0, (a.1 + b.1 + c.1) / 3.0);
        let shrink = |p: (f32, f32)| (middle.0 + (p.0 - middle.0) * grown, middle.1 + (p.1 - middle.1) * grown);
        let (a, b, c) = (shrink(a), shrink(b), shrink(c));
        // Each rhomb has its own shade, running across the whole floor.
        let shade = 0.82 + 0.34 * noise((b.0 + c.0) * 0.006 + self.wave as f32 * 7.0, (b.1 + c.1) * 0.006);
        let base = if tile.thick { bright } else { dull };
        canvas.polygon(&[a, b, c], base.map(|v| v * shade), 1.0);
        // The third side is the diagonal of the rhomb, so is left unruled.
        canvas.line(a, b, 0.8, line, 1.0);
        canvas.line(c, a, 0.8, line, 1.0);
    }
}

impl Piece for Penrose {
    const ROWS: u32 = 540;
    const SECONDS: f32 = 38.0;

    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice) {
        let (w, h) = dims(paper);
        paper.clear(SLATE);
        self.first = dice.below(GLAZES.len());
        let centre = (w / 2.0, h / 2.0);
        self.reach = centre.0.hypot(centre.1);
        let phi = (1.0 + 5f32.sqrt()) / 2.0;
        let big = self.reach * 1.1;
        let spoke = |k: i32| {
            let a = (2 * k - 1) as f32 * PI / 10.0;
            (centre.0 + a.cos() * big, centre.1 + a.sin() * big)
        };
        let mut triangles: Vec<(bool, [(f32, f32); 3])> = (0..10)
            .map(|i| {
                let (mut b, mut c) = (spoke(i), spoke(i + 1));
                if i % 2 == 0 {
                    std::mem::swap(&mut b, &mut c);
                }
                (false, [centre, b, c])
            })
            .collect();
        let part = |a: (f32, f32), b: (f32, f32)| (a.0 + (b.0 - a.0) / phi, a.1 + (b.1 - a.1) / phi);
        // As many halvings as give tiles of a pleasing size.
        let mut side = big;
        while side > h.min(w).max(200.0) / 11.0 {
            side /= phi;
            let mut next = Vec::with_capacity(triangles.len() * 3);
            for (thick, [a, b, c]) in triangles {
                if thick {
                    let (q, r) = (part(b, a), part(b, c));
                    next.extend([(true, [r, c, a]), (true, [q, r, b]), (false, [r, q, a])]);
                } else {
                    let p = part(a, b);
                    next.extend([(false, [c, p, b]), (true, [p, c, a])]);
                }
            }
            triangles = next;
        }
        self.tiles = triangles
            .into_iter()
            .filter(|(_, t)| {
                let xs = t.map(|p| p.0);
                let ys = t.map(|p| p.1);
                xs.iter().any(|&x| x > -side) && xs.iter().any(|&x| x < w + side) && ys.iter().any(|&y| y > -side) && ys.iter().any(|&y| y < h + side)
            })
            .map(|(thick, corners)| {
                let x = (corners[1].0 + corners[2].0) / 2.0 - centre.0;
                let y = (corners[1].1 + corners[2].1) / 2.0 - centre.1;
                Tile { thick, corners, far: x.hypot(y) }
            })
            .collect();
        self.tiles.sort_by(|a, b| a.far.total_cmp(&b.far));
    }

    fn step(&mut self, paper: &mut Canvas, _dice: &mut Dice, frame: u32) {
        let wave = (frame - 1) / WAVE;
        if wave != self.wave {
            self.wave = wave;
            self.done = 0;
        }
        self.frame = (frame - 1) % WAVE;
        // Tiles the front has wholly passed are set into the floor.
        let front = self.front();
        while self.done < self.tiles.len() && self.tiles[self.done].far <= front - self.reach * 0.12 {
            self.paint(paper, &self.tiles[self.done], 1.0);
            self.done += 1;
        }
    }

    fn over(&self, canvas: &mut Canvas) {
        let front = self.front();
        for tile in self.tiles[self.done..].iter().take_while(|t| t.far < front) {
            let t = ((front - tile.far) / (self.reach * 0.12)).clamp(0.0, 1.0);
            self.paint(canvas, tile, 1.0 - (1.0 - t) * (1.0 - t));
        }
    }

    fn ground(&self) -> Rgb {
        SLATE
    }
}

impl Penrose {
    fn front(&self) -> f32 {
        self.frame as f32 / (WAVE as f32 * 0.82) * self.reach * 1.14
    }
}

// ---------------------------------------------------------------- light loom

const LOOM_DARK: Rgb = hex(0x04050b);
const LIGHTS: [[Rgb; 4]; 3] = [
    [hex(0x35c3ff), hex(0x7a5cff), hex(0xff5c9d), hex(0x6dffcf)],
    [hex(0xffb347), hex(0xff5f57), hex(0xffe98a), hex(0xd94fd0)],
    [hex(0x4dffa1), hex(0x2fd4ff), hex(0xc2ff5c), hex(0x4f7bff)],
];

/// Fine threads strung between two wandering points, in four mirrors.
#[derive(Default)]
struct Loom {
    turns: [f32; 4],
    phases: [f32; 4],
    lights: usize,
    now: f32,
    size: (f32, f32),
}

impl Loom {
    fn ends(&self, t: f32) -> [(f32, f32); 2] {
        let (rx, ry) = (self.size.0 * 0.45, self.size.1 * 0.45);
        let [a, b, c, d] = self.turns;
        let [p, q, r, s] = self.phases;
        [
            (rx * (a * t + p).sin() * (0.72 + 0.28 * (t * 0.31 + q).cos()), ry * (b * t + q).sin()),
            (rx * (c * t + r).sin(), ry * (d * t + s).sin() * (0.72 + 0.28 * (t * 0.23 + p).cos())),
        ]
    }
}

impl Piece for Loom {
    const ROWS: u32 = 540;
    const SECONDS: f32 = 30.0;

    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice) {
        paper.clear(LOOM_DARK);
        self.size = dims(paper);
        self.turns = [1.0, 1.7, 2.3, 1.3].map(|v| v * dice.range(0.8, 1.2));
        self.phases = [0; 4].map(|_| dice.range(0.0, TAU));
        self.lights = dice.below(LIGHTS.len());
    }

    fn step(&mut self, paper: &mut Canvas, _dice: &mut Dice, frame: u32) {
        let (cx, cy) = (self.size.0 / 2.0, self.size.1 / 2.0);
        // Old threads dim very slowly, so the cloth never clogs.
        if frame % 15 == 0 {
            fade(paper, LOOM_DARK, 0.95);
        }
        for k in 0..3 {
            let t = (frame as f32 + k as f32 / 3.0) * 0.011;
            let [a, b] = self.ends(t);
            let colour = along(&LIGHTS[self.lights], frame as f32 / 260.0);
            for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                let flip = |p: (f32, f32)| (cx + p.0 * sx, cy + p.1 * sy);
                paper.line(flip(a), flip(b), 0.25, colour, 0.27);
            }
            self.now = t;
        }
    }

    fn over(&self, canvas: &mut Canvas) {
        let (cx, cy) = (self.size.0 / 2.0, self.size.1 / 2.0);
        let [a, b] = self.ends(self.now);
        let colour = along(&LIGHTS[self.lights], self.now / 0.011 / 260.0);
        for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
            let flip = |p: (f32, f32)| (cx + p.0 * sx, cy + p.1 * sy);
            canvas.line(flip(a), flip(b), 0.6, mix(colour, [1.0; 3], 0.5), 0.6);
            for end in [flip(a), flip(b)] {
                canvas.glow(end.0, end.1, 12.0, colour, 0.9);
                canvas.dot(end.0, end.1, 1.8, [1.0; 3], 0.9);
            }
        }
    }

    fn ground(&self) -> Rgb {
        LOOM_DARK
    }
}

// ---------------------------------------------------------------- slime mould

const SOIL: Rgb = hex(0x05070d);
const GLOWS: [[Rgb; 3]; 4] = [
    [hex(0x123a6b), hex(0x22b8b0), hex(0xf4ffd6)],
    [hex(0x4a1248), hex(0xd9456b), hex(0xffe7b0)],
    [hex(0x14432a), hex(0x8fbf26), hex(0xfbffd0)],
    [hex(0x2a1a6e), hex(0x6d7dff), hex(0xe4f6ff)],
];

#[derive(Clone, Copy)]
struct Seeker {
    at: (f32, f32),
    heading: f32,
}

/// Thousands of creeping cells that follow one another's scent into a net.
#[derive(Default)]
struct Slime {
    seekers: Vec<Seeker>,
    scent: Vec<f32>,
    spare: Vec<f32>,
    glow: usize,
}

impl Piece for Slime {
    const ROWS: u32 = 360;
    const SECONDS: f32 = 32.0;

    fn start(&mut self, paper: &mut Canvas, dice: &mut Dice) {
        let (w, h) = dims(paper);
        paper.clear(SOIL);
        self.glow = dice.below(GLOWS.len());
        self.scent = vec![0.0; (paper.width * paper.height) as usize];
        self.spare = self.scent.clone();
        let count = (self.scent.len() / 8).max(400);
        // Strewn everywhere at random; order comes of its own accord.
        self.seekers = (0..count).map(|_| Seeker { at: (dice.range(0.0, w), dice.range(0.0, h)), heading: dice.range(0.0, TAU) }).collect();
    }

    fn step(&mut self, paper: &mut Canvas, dice: &mut Dice, _frame: u32) {
        let (w, h) = (paper.width as usize, paper.height as usize);
        let (fw, fh) = (w as f32, h as f32);
        for s in &mut self.seekers {
            let smell = |turn: f32| {
                let a = s.heading + turn;
                let x = (s.at.0 + a.cos() * 8.0).rem_euclid(fw) as usize;
                let y = (s.at.1 + a.sin() * 8.0).rem_euclid(fh) as usize;
                let v = self.scent[y.min(h - 1) * w + x.min(w - 1)];
                // A crowded path puts them off, so the net never knots up.
                if v > 0.8 { 1.6 - v } else { v }
            };
            let (left, ahead, right) = (smell(-0.4), smell(0.0), smell(0.4));
            if ahead < left || ahead < right {
                let way = if left > right { -1.0 } else if right > left { 1.0 } else if dice.next() < 0.5 { -1.0 } else { 1.0 };
                s.heading += way * 0.7;
            }
            s.heading += dice.range(-0.08, 0.08);
            s.at = ((s.at.0 + s.heading.cos() * 1.1).rem_euclid(fw), (s.at.1 + s.heading.sin() * 1.1).rem_euclid(fh));
            let at = (s.at.1 as usize).min(h - 1) * w + (s.at.0 as usize).min(w - 1);
            self.scent[at] = self.scent[at] + 0.2;
        }
        // The scent spreads a little and fades.
        for y in 0..h {
            let rows = [(y + h - 1) % h * w, y * w, (y + 1) % h * w];
            for x in 0..w {
                let across = [(x + w - 1) % w, x, (x + 1) % w];
                let sum: f32 = rows.iter().map(|&r| across.iter().map(|&c| self.scent[r + c]).sum::<f32>()).sum();
                self.spare[y * w + x] = sum / 9.0 * 0.82;
            }
        }
        std::mem::swap(&mut self.scent, &mut self.spare);
        let [deep, mid, high] = GLOWS[self.glow];
        for (pixel, &v) in paper.pixels.as_chunks_mut::<4>().0.iter_mut().zip(&self.scent) {
            let t = 1.0 - (-v * 2.2).exp();
            let colour = if t < 0.3 {
                mix(SOIL, deep, t / 0.3)
            } else if t < 0.65 {
                mix(deep, mid, (t - 0.3) / 0.35)
            } else {
                mix(mid, high, (t - 0.65) / 0.3)
            };
            *pixel = [(colour[0] * 255.0) as u8, (colour[1] * 255.0) as u8, (colour[2] * 255.0) as u8, 255];
        }
    }

    fn ground(&self) -> Rgb {
        SOIL
    }
}

pub(crate) fn flow_field_scene() -> Box<dyn Scene> {
    Show::<Flow>::boxed()
}

pub(crate) fn watercolour_scene() -> Box<dyn Scene> {
    Show::<Wash>::boxed()
}

pub(crate) fn guilloche_scene() -> Box<dyn Scene> {
    Show::<Lace>::boxed()
}

pub(crate) fn wood_rings_scene() -> Box<dyn Scene> {
    Show::<Timber>::boxed()
}

pub(crate) fn fold_scene() -> Box<dyn Scene> {
    Show::<Fold>::boxed()
}

pub(crate) fn leaf_veins_scene() -> Box<dyn Scene> {
    Show::<Leaf>::boxed()
}

pub(crate) fn ink_ridges_scene() -> Box<dyn Scene> {
    Show::<Ridges>::boxed()
}

pub(crate) fn penrose_scene() -> Box<dyn Scene> {
    Show::<Penrose>::boxed()
}

pub(crate) fn light_loom_scene() -> Box<dyn Scene> {
    Show::<Loom>::boxed()
}

pub(crate) fn slime_scene() -> Box<dyn Scene> {
    Show::<Slime>::boxed()
}
