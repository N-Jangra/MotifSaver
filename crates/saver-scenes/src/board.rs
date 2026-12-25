//! Board games between two computer players.

use crate::art::{mix, Backdrop};
use crate::draw::{font, text, Mask};
use crate::games::steps;
use crate::{hash, pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;

const RED: [f32; 3] = [1.0, 0.36, 0.36];
const YELLOW: [f32; 3] = [1.0, 0.84, 0.25];

/// What every board game keeps: the pace, the count of wins and the words.
#[derive(Default)]
struct Table {
    done: f32,
    moves: i32,
    games: i32,
    wins: [u32; 2],
    /// Moves to wait while the result is shown.
    rest: u32,
    words: Option<(String, Mask)>,
}

impl Table {
    /// A repeatable choice below `count`.
    fn pick(&mut self, count: usize) -> usize {
        self.moves += 1;
        (hash(self.moves, self.games * 31) * count as f32) as usize % count.max(1)
    }

    /// Writes a line across the top.
    fn say(&mut self, canvas: &mut Canvas, line: String) {
        if self.words.as_ref().is_none_or(|w| w.0 != line) {
            self.words = font().map(|f| (line.clone(), text(f, &line, 36.0)));
        }
        if let Some((_, mask)) = &self.words {
            canvas.stamp(mask, (canvas.width as i32 - mask.width as i32) / 2, 8, [0.85, 0.9, 1.0]);
        }
    }

    fn score(&self, names: [&str; 2]) -> String {
        format!("{} {}   -   {} {}", names[0], self.wins[0], self.wins[1], names[1])
    }
}

/// The left, top and cell size of a board centred under the words.
fn board(canvas: &Canvas, columns: usize, rows: usize) -> (f32, f32, f32) {
    let cell = ((canvas.height as f32 - 70.0) / rows as f32).min(canvas.width as f32 * 0.94 / columns as f32);
    let left = (canvas.width as f32 - cell * columns as f32) / 2.0;
    (left, 60.0 + (canvas.height as f32 - 70.0 - cell * rows as f32) / 2.0, cell)
}

/// Whether `who` has `length` in a row on a board `wide` across.
fn line(cells: &[u8], wide: usize, who: u8, length: usize) -> Option<Vec<usize>> {
    let tall = cells.len() / wide;
    for start in 0..cells.len() {
        for (dx, dy) in [(1i32, 0i32), (0, 1), (1, 1), (-1, 1)] {
            let run: Vec<usize> = (0..length as i32)
                .map_while(|k| {
                    let x = (start % wide) as i32 + dx * k;
                    let y = (start / wide) as i32 + dy * k;
                    (x >= 0 && (x as usize) < wide && (y as usize) < tall)
                        .then(|| y as usize * wide + x as usize)
                })
                .filter(|&at| cells[at] == who)
                .collect();
            if run.len() == length {
                return Some(run);
            }
        }
    }
    None
}

/// A move that wins at once for `who`, among `open`.
fn winning(cells: &[u8], wide: usize, who: u8, length: usize, open: &[usize]) -> Option<usize> {
    open.iter().copied().find(|&at| {
        let mut after = cells.to_vec();
        after[at] = who;
        line(&after, wide, who, length).is_some()
    })
}

/// Noughts and crosses, or four in a row when `falling`.
pub struct Rows {
    wide: usize,
    tall: usize,
    length: usize,
    cells: Vec<u8>,
    table: Table,
    won: Vec<usize>,
}

impl Rows {
    pub fn noughts() -> Self {
        Self::new(3, 3, 3)
    }

    pub fn four() -> Self {
        Self::new(7, 6, 4)
    }

    fn new(wide: usize, tall: usize, length: usize) -> Self {
        Self { wide, tall, length, cells: vec![0; wide * tall], table: Table::default(), won: Vec::new() }
    }

    fn play(&mut self) {
        if self.table.rest > 0 {
            self.table.rest -= 1;
            if self.table.rest == 0 {
                self.cells.fill(0);
                self.won.clear();
                self.table.games += 1;
            }
            return;
        }
        let falling = self.length == 4;
        let open: Vec<usize> = if falling {
            (0..self.wide)
                .filter_map(|x| (0..self.tall).rev().map(|y| y * self.wide + x).find(|&at| self.cells[at] == 0))
                .collect()
        } else {
            (0..self.cells.len()).filter(|&at| self.cells[at] == 0).collect()
        };
        let filled = self.cells.iter().filter(|&&c| c != 0).count();
        let who = 1 + ((filled + self.table.games as usize) % 2) as u8;
        // Takes a win, usually blocks the other, and otherwise guesses.
        let choice = winning(&self.cells, self.wide, who, self.length, &open)
            .or_else(|| {
                winning(&self.cells, self.wide, 3 - who, self.length, &open).filter(|_| self.table.pick(8) > 0)
            })
            .or_else(|| open.get(self.table.pick(open.len())).copied());
        let Some(at) = choice else {
            self.table.rest = 4;
            return;
        };
        self.cells[at] = who;
        if let Some(run) = line(&self.cells, self.wide, who, self.length) {
            self.won = run;
            self.table.wins[usize::from(who - 1)] += 1;
            self.table.rest = 5;
        } else if filled + 1 == self.cells.len() {
            self.table.rest = 4;
        }
    }
}

impl Scene for Rows {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.table.words = None;
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        for _ in 0..steps(&mut self.table.done, time, 1.6) {
            self.play();
        }
        canvas.clear([0.02, 0.03, 0.08]);
        let (left, top, cell) = board(canvas, self.wide, self.tall);
        let falling = self.length == 4;
        if falling {
            canvas.rect(left, top, cell * self.wide as f32, cell * self.tall as f32, [0.1, 0.25, 0.75], 1.0);
        } else {
            for i in 1..3 {
                let at = i as f32 * cell;
                canvas.rect(left + at - 4.0, top, 8.0, cell * 3.0, [0.4, 0.5, 0.75], 1.0);
                canvas.rect(left, top + at - 4.0, cell * 3.0, 8.0, [0.4, 0.5, 0.75], 1.0);
            }
        }
        for (at, &who) in self.cells.iter().enumerate() {
            let x = left + ((at % self.wide) as f32 + 0.5) * cell;
            let y = top + ((at / self.wide) as f32 + 0.5) * cell;
            if self.won.contains(&at) {
                canvas.glow(x, y, cell * 0.75, [1.0; 3], 0.9);
            }
            let colour = if who == 1 { RED } else { YELLOW };
            if falling {
                let colour = if who == 0 { [0.02, 0.03, 0.08] } else { colour };
                canvas.dot(x, y, cell * 0.4, colour, 1.0);
            } else if who == 1 {
                let r = cell * 0.27;
                canvas.line((x - r, y - r), (x + r, y + r), 8.0, colour, 1.0);
                canvas.line((x - r, y + r), (x + r, y - r), 8.0, colour, 1.0);
            } else if who == 2 {
                for i in 0..80 {
                    let (sin, cos) = (i as f32 / 80.0 * std::f32::consts::TAU).sin_cos();
                    canvas.dot(x + cos * cell * 0.3, y + sin * cell * 0.3, 8.0, colour, 1.0);
                }
            }
        }
        let names = if falling { ["Red", "Yellow"] } else { ["Crosses", "Noughts"] };
        let words = self.table.score(names);
        self.table.say(canvas, words);
    }
}

/// Reversi: discs caught between two of a colour turn over.
#[derive(Default)]
pub struct Reversi {
    cells: [[u8; 8]; 8],
    turn: u8,
    table: Table,
}

impl Reversi {
    fn caught(&self, x: i32, y: i32, who: u8) -> Vec<(usize, usize)> {
        let mut all = Vec::new();
        if self.cells[y as usize][x as usize] != 0 {
            return all;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (-1, -1), (1, -1), (-1, 1)] {
            let mut run = Vec::new();
            let (mut cx, mut cy) = (x + dx, y + dy);
            while (0..8).contains(&cx) && (0..8).contains(&cy) {
                let there = self.cells[cy as usize][cx as usize];
                if there == 3 - who {
                    run.push((cx as usize, cy as usize));
                } else {
                    if there == who {
                        all.append(&mut run);
                    }
                    break;
                }
                (cx, cy) = (cx + dx, cy + dy);
            }
        }
        all
    }

    fn start(&mut self) {
        self.cells = [[0; 8]; 8];
        (self.cells[3][3], self.cells[4][4], self.cells[3][4], self.cells[4][3]) = (1, 1, 2, 2);
        self.turn = 1;
        self.table.games += 1;
    }

    fn count(&self, who: u8) -> usize {
        self.cells.iter().flatten().filter(|&&c| c == who).count()
    }

    fn play(&mut self) {
        if self.table.rest > 0 {
            self.table.rest -= 1;
            if self.table.rest == 0 {
                self.start();
            }
            return;
        }
        for who in [self.turn, 3 - self.turn] {
            let mut best = None;
            for y in 0..8 {
                for x in 0..8 {
                    let caught = self.caught(x, y, who);
                    if caught.is_empty() {
                        continue;
                    }
                    // Corners and edges cannot easily be taken back.
                    let edge = |v: i32| if v == 0 || v == 7 { 4 } else { 0 };
                    let worth = caught.len() + edge(x) + edge(y) + self.table.pick(4);
                    if best.as_ref().is_none_or(|b: &(usize, i32, i32, Vec<(usize, usize)>)| worth > b.0) {
                        best = Some((worth, x, y, caught));
                    }
                }
            }
            if let Some((_, x, y, caught)) = best {
                self.cells[y as usize][x as usize] = who;
                for (cx, cy) in caught {
                    self.cells[cy][cx] = who;
                }
                self.turn = 3 - who;
                return;
            }
        }
        let (dark, light) = (self.count(1), self.count(2));
        if dark != light {
            self.table.wins[usize::from(light > dark)] += 1;
        }
        self.table.rest = 8;
    }
}

impl Scene for Reversi {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.table.words = None;
        self.start();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        for _ in 0..steps(&mut self.table.done, time, 2.0) {
            self.play();
        }
        canvas.clear([0.02, 0.03, 0.05]);
        let (left, top, cell) = board(canvas, 8, 8);
        for (y, row) in self.cells.iter().enumerate() {
            for (x, &who) in row.iter().enumerate() {
                let (cx, cy) = (left + x as f32 * cell, top + y as f32 * cell);
                canvas.rect(cx + 1.0, cy + 1.0, cell - 2.0, cell - 2.0, [0.05, 0.42, 0.25], 1.0);
                if who != 0 {
                    let colour = if who == 1 { [0.06; 3] } else { [0.95; 3] };
                    canvas.dot(cx + cell / 2.0, cy + cell / 2.0, cell * 0.38, colour, 1.0);
                }
            }
        }
        let words = format!("Black {}  White {}      games {} - {}", self.count(1), self.count(2), self.table.wins[0], self.table.wins[1]);
        self.table.say(canvas, words);
    }
}

const ACROSS: usize = 6;
const DOWN: usize = 4;

/// Dots and boxes: whoever closes a box keeps it and goes again.
#[derive(Default)]
pub struct Boxes {
    /// Lines drawn, as (column, row, upright).
    lines: Vec<(usize, usize, bool)>,
    owners: [[u8; ACROSS]; DOWN],
    turn: u8,
    table: Table,
    /// Who drew each of `lines`.
    drawn_by: Vec<u8>,
    backdrop: Backdrop,
    marks: Option<[Mask; 2]>,
}

impl Boxes {
    fn sides(&self, x: usize, y: usize) -> usize {
        [(x, y, false), (x, y + 1, false), (x, y, true), (x + 1, y, true)]
            .iter()
            .filter(|side| self.lines.contains(side))
            .count()
    }

    /// The boxes a line belongs to.
    fn beside((x, y, upright): (usize, usize, bool)) -> impl Iterator<Item = (usize, usize)> {
        let before = if upright { x.checked_sub(1).map(|x| (x, y)) } else { y.checked_sub(1).map(|y| (x, y)) };
        [Some((x, y)), before].into_iter().flatten().filter(|&(x, y)| x < ACROSS && y < DOWN)
    }

    fn play(&mut self) {
        if self.table.rest > 0 {
            self.table.rest -= 1;
            if self.table.rest == 0 {
                self.lines.clear();
                self.drawn_by.clear();
                self.owners = Default::default();
                self.table.games += 1;
            }
            return;
        }
        let across = (0..=DOWN).flat_map(|y| (0..ACROSS).map(move |x| (x, y, false)));
        let upright = (0..DOWN).flat_map(|y| (0..=ACROSS).map(move |x| (x, y, true)));
        let open: Vec<_> = across.chain(upright).filter(|l| !self.lines.contains(l)).collect();
        let closing = open.iter().copied().find(|&l| Self::beside(l).any(|(x, y)| self.sides(x, y) == 3));
        let choice = closing.or_else(|| {
            let safe: Vec<_> = open
                .iter()
                .copied()
                .filter(|&l| Self::beside(l).all(|(x, y)| self.sides(x, y) < 2))
                .collect();
            let from = if safe.is_empty() { &open } else { &safe };
            from.get(self.table.pick(from.len())).copied()
        });
        let Some(chosen) = choice else { return };
        self.lines.push(chosen);
        let who = self.turn.max(1);
        self.drawn_by.push(who);
        let mut closed = false;
        for (x, y) in Self::beside(chosen) {
            if self.sides(x, y) == 4 {
                self.owners[y][x] = who;
                closed = true;
            }
        }
        self.turn = if closed { who } else { 3 - who };
        if self.owners.iter().flatten().all(|&o| o != 0) {
            let red = self.owners.iter().flatten().filter(|&&o| o == 1).count();
            if red * 2 != ACROSS * DOWN {
                self.table.wins[usize::from(red * 2 < ACROSS * DOWN)] += 1;
            }
            self.table.rest = 8;
        }
    }
}

impl Scene for Boxes {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.table.words = None;
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        for _ in 0..steps(&mut self.table.done, time, 3.0) {
            self.play();
        }
        let (_, _, fits) = board(canvas, ACROSS, DOWN);
        // Room left round the sheet of paper.
        let cell = fits * 0.9;
        let left = (canvas.width as f32 - cell * ACROSS as f32) / 2.0;
        let top = 60.0 + (canvas.height as f32 - 60.0 - cell * DOWN as f32) / 2.0;
        let (wide, tall) = (cell * ACROSS as f32, cell * DOWN as f32);
        self.backdrop.lay(canvas, 1, |canvas| {
            canvas.paint(|x, y| mix([0.2, 0.1, 0.38], [0.03, 0.09, 0.2], (x + y) / 2.0));
            canvas.shadow(left + wide / 2.0, top + tall / 2.0 + 14.0, wide * 0.68, tall * 0.72, 0.55);
            canvas.rect(left - 26.0, top - 14.0, wide + 52.0, tall + 28.0, [0.97, 0.95, 0.89], 1.0);
            // Squared paper.
            let mut x = left - 26.0;
            while x < left + wide + 26.0 {
                canvas.rect(x, top - 14.0, 1.0, tall + 28.0, [0.45, 0.65, 0.85], 0.3);
                x += 22.0;
            }
            let mut y = top - 14.0;
            while y < top + tall + 14.0 {
                canvas.rect(left - 26.0, y, wide + 52.0, 1.0, [0.45, 0.65, 0.85], 0.3);
                y += 22.0;
            }
        });
        if self.marks.is_none() {
            self.marks = font().map(|f| ["R", "Y"].map(|s| text(f, s, cell * 0.45)));
        }
        let ink = |who: u8| if who == 1 { [0.91, 0.22, 0.34] } else { [0.95, 0.62, 0.02] };
        let at = |x: usize, y: usize| (left + x as f32 * cell, top + y as f32 * cell);
        for (y, row) in self.owners.iter().enumerate() {
            for (x, &owner) in row.iter().enumerate() {
                if owner == 0 {
                    continue;
                }
                let (bx, by) = at(x, y);
                canvas.rect(bx + 7.0, by + 7.0, cell - 14.0, cell - 14.0, ink(owner), 0.78);
                canvas.rect(bx + 7.0, by + 7.0, cell - 14.0, 6.0, [1.0; 3], 0.35);
                if let Some(marks) = &self.marks {
                    let mask = &marks[usize::from(owner - 1)];
                    let mx = bx + (cell - mask.width as f32) / 2.0;
                    let my = by + (cell - mask.height as f32) / 2.0;
                    canvas.stamp(mask, mx as i32, my as i32, [1.0; 3]);
                }
            }
        }
        for (i, (&(x, y, upright), &who)) in self.lines.iter().zip(&self.drawn_by).enumerate() {
            let to = if upright { at(x, y + 1) } else { at(x + 1, y) };
            if i + 1 == self.lines.len() {
                canvas.line(at(x, y), to, 9.0, ink(who), 0.3);
            }
            canvas.line(at(x, y), to, 4.5, ink(who), 1.0);
        }
        for y in 0..=DOWN {
            for x in 0..=ACROSS {
                let (px, py) = at(x, y);
                canvas.sphere(px, py, 10.0, [0.2, 0.22, 0.4], (-1.0, -1.0));
            }
        }
        let words = self.table.score(["Red", "Yellow"]);
        self.table.say(canvas, words);
    }
}
