//! More ways to show your own words, date and sayings.

use crate::anim::{caption, letter, size, sky};
use crate::art::{mix, Backdrop};
use crate::config::Config;
use crate::draw::{font, rainbow, text, Rgb};
use crate::{hash, pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;
use chrono::{Local, NaiveDate};
use std::f32::consts::TAU;

/// What the settings say, ready to draw.
pub(crate) struct Words {
    pub(crate) logo: String,
    pub(crate) message: Vec<String>,
    pub(crate) countdown: String,
    pub(crate) quotes: Vec<String>,
}

impl Words {
    fn from(config: &Config) -> Self {
        let logo = config.logo_text.trim();
        let mut message: Vec<String> = config.message.split('|').take(4).map(|l| l.trim().to_string()).collect();
        if config.message.trim().is_empty() {
            message = vec!["Back soon".into()];
        }
        let quotes: Vec<String> = config.quotes.split(';').map(str::trim).filter(|q| !q.is_empty()).map(String::from).collect();
        Self {
            logo: if logo.is_empty() { "MotifSaver".into() } else { logo.into() },
            message,
            countdown: config.countdown.clone(),
            quotes: if quotes.is_empty() { vec!["Take a break.".into()] } else { quotes },
        }
    }
}

pub(crate) type Draw = fn(f32, &mut Canvas, &mut Backdrop, &Words);

pub(crate) struct Yours {
    draw: Draw,
    words: Words,
    backdrop: Backdrop,
}

impl Yours {
    pub(crate) fn boxed(draw: Draw) -> Box<dyn Scene> {
        Box::new(Self { draw, words: Words::from(&Config::default()), backdrop: Backdrop::default() })
    }
}

impl Scene for Yours {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn configure(&mut self, config: &Config) {
        self.words = Words::from(config);
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.backdrop = Backdrop::default();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        (self.draw)(time, canvas, &mut self.backdrop, &self.words);
    }
}

/// A character size at which the whole line fits across.
fn fitted(canvas: &Canvas, line: &str, largest: f32) -> f32 {
    (canvas.width as f32 * 0.9 / (line.chars().count().max(1) as f32 * 0.62)).min(largest)
}

/// Each character of a line with where its middle goes.
fn spread(canvas: &Canvas, line: &str, size: f32) -> Vec<(char, f32)> {
    let many = line.chars().count() as f32;
    let left = (canvas.width as f32 - many * size * 0.62) / 2.0;
    line.chars().enumerate().map(|(i, c)| (c, left + (i as f32 + 0.5) * size * 0.62)).collect()
}

/// Lines centred as a block.
fn block(canvas: &mut Canvas, lines: &[String], largest: f32, colour: Rgb) {
    let (w, h) = size(canvas);
    let widest = lines.iter().max_by_key(|l| l.chars().count()).cloned().unwrap_or_default();
    let big = fitted(canvas, &widest, largest);
    let top = (h - lines.len() as f32 * big * 1.35) / 2.0;
    for (i, line) in lines.iter().enumerate() {
        caption(canvas, line, big as u32, w / 2.0, top + i as f32 * big * 1.35, colour);
    }
}

fn name_wave(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.06, 0.03, 0.14], [0.01, 0.01, 0.04]);
    let h = canvas.height as f32;
    let big = fitted(canvas, &words.logo, h * 0.26);
    for (i, (c, x)) in spread(canvas, &words.logo, big).into_iter().enumerate() {
        let y = h / 2.0 + (time * 2.6 - i as f32 * 0.55).sin() * h * 0.11;
        letter(canvas, c, big as u32, x, y, rainbow(i as f32 * 0.06 - time * 0.12));
    }
}

fn neon_sign(time: f32, canvas: &mut Canvas, _: &mut Backdrop, words: &Words) {
    canvas.clear([0.04, 0.02, 0.06]);
    let (w, h) = size(canvas);
    for row in 0..(h / 26.0) as i32 + 1 {
        for column in -1..(w / 60.0) as i32 + 1 {
            let x = column as f32 * 60.0 + if row % 2 == 0 { 0.0 } else { 30.0 };
            canvas.rect(x + 2.0, row as f32 * 26.0 + 2.0, 56.0, 22.0, [0.09, 0.05, 0.08], 1.0);
        }
    }
    let flicker = if (time * 7.0).sin() > 0.985 { 0.35 } else { 0.92 + 0.08 * (time * 2.0).sin() };
    let colour = rainbow(0.86 + time * 0.015);
    canvas.glow(w / 2.0, h / 2.0, h * 0.55, colour, 0.4 * flicker);
    let (wide, tall) = (w * 0.47, h * 0.34);
    let corners = [(w / 2.0 - wide, h / 2.0 - tall), (w / 2.0 + wide, h / 2.0 - tall), (w / 2.0 + wide, h / 2.0 + tall), (w / 2.0 - wide, h / 2.0 + tall)];
    for i in 0..4 {
        canvas.line(corners[i], corners[(i + 1) % 4], 7.0, colour, 0.3 * flicker);
        canvas.line(corners[i], corners[(i + 1) % 4], 2.5, mix(colour, [1.0; 3], 0.5), flicker);
    }
    block(canvas, &words.message, h * 0.16, mix(colour, [1.0; 3], 0.6).map(|v| v * flicker));
}

fn typewriter(time: f32, canvas: &mut Canvas, _: &mut Backdrop, words: &Words) {
    canvas.clear([0.93, 0.9, 0.82]);
    let (w, h) = size(canvas);
    let widest = words.message.iter().max_by_key(|l| l.chars().count()).cloned().unwrap_or_default();
    let big = fitted(canvas, &widest, h * 0.12);
    let total: usize = words.message.iter().map(|l| l.chars().count()).sum();
    let mut keys = (time.rem_euclid(total as f32 * 0.25 + 5.0) / 0.25) as usize;
    let left = (w - widest.chars().count() as f32 * big * 0.62) / 2.0;
    let mut y = (h - words.message.len() as f32 * big * 1.5) / 2.0;
    let mut cursor = (left, y);
    for line in &words.message {
        let typed: String = line.chars().take(keys).collect();
        keys = keys.saturating_sub(line.chars().count());
        crate::anim::mono(canvas, &typed, big as u32, left, y, [0.14, 0.12, 0.12]);
        if !typed.is_empty() {
            cursor = (left + typed.chars().count() as f32 * big * 0.62, y);
        }
        y += big * 1.5;
    }
    if (time * 2.0) as i32 % 2 == 0 {
        canvas.rect(cursor.0 + 4.0, cursor.1 + big * 0.1, big * 0.5, big, [0.7, 0.15, 0.1], 1.0);
    }
}

fn ticker(time: f32, canvas: &mut Canvas, _: &mut Backdrop, words: &Words) {
    canvas.clear([0.02; 3]);
    let (w, h) = size(canvas);
    let line = words.message.join("  *  ") + "  *  ";
    let big = h * 0.22;
    let long = line.chars().count() as f32 * big * 0.62;
    canvas.rect(0.0, h * 0.34, w, h * 0.32, [0.09, 0.07, 0.03], 1.0);
    let mut x = -(time * h * 0.3).rem_euclid(long);
    while x < w {
        crate::anim::mono(canvas, &line, big as u32, x, h * 0.36, [1.0, 0.7, 0.1]);
        x += long;
    }
    // Lines across make it look like a board of lamps.
    for row in 0..(h * 0.32 / 7.0) as i32 {
        canvas.rect(0.0, h * 0.34 + row as f32 * 7.0, w, 2.0, [0.02; 3], 0.75);
    }
}

fn name_rain(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.0, 0.05, 0.1], [0.0, 0.01, 0.03]);
    let h = canvas.height as f32;
    let big = fitted(canvas, &words.logo, h * 0.2);
    let letters = spread(canvas, &words.logo, big);
    let many = letters.len() as f32;
    let age = time.rem_euclid(many * 0.25 + 7.0);
    for (i, (c, x)) in letters.into_iter().enumerate() {
        // Each drops into place in turn, and all fall away together.
        let fallen = ((age - i as f32 * 0.25) / 1.0).clamp(0.0, 1.0);
        let leaving = (age - many * 0.25 - 5.5).max(0.0);
        let bounce = if fallen < 0.7 { (fallen / 0.7).powi(2) } else { 1.0 - ((fallen - 0.7) / 0.3 * std::f32::consts::PI).sin() * 0.08 };
        let y = -big + (h / 2.0 + big) * bounce + leaving * leaving * h * (0.6 + hash(i as i32, 2));
        letter(canvas, c, big as u32, x, y, rainbow(i as f32 / many * 0.5 + 0.35));
    }
}

fn name_orbit(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.02, 0.02, 0.08], [0.0, 0.0, 0.02]);
    let (w, h) = size(canvas);
    for i in 0..150 {
        canvas.dot(hash(i, 1) * w, hash(i, 2) * h, 0.9, [0.8, 0.85, 1.0], 0.5);
    }
    let round = format!("{} * ", words.logo);
    let many = round.chars().count().max(1);
    let repeats = (36 / many).max(1);
    let (cx, cy) = (w / 2.0, h / 2.0);
    let around = |i: usize| {
        let a = i as f32 / (many * repeats) as f32 * TAU + time * 0.5;
        (a.sin(), a.cos())
    };
    let ring = (w * 0.4).min(h * 0.75);
    let paint = |canvas: &mut Canvas, front: bool| {
        for (i, c) in round.chars().cycle().take(many * repeats).enumerate() {
            let (side, depth) = around(i);
            if (depth >= 0.0) == front {
                let big = h * (0.07 + 0.04 * depth);
                let bright = 0.6 + 0.4 * depth;
                letter(canvas, c, big as u32, cx + side * ring, cy + depth * h * 0.14, [0.5, 0.9, 1.0].map(|v| v * bright));
            }
        }
    };
    paint(canvas, false);
    canvas.sphere(cx, cy, h * 0.17, [0.9, 0.55, 0.25], (-1.0, -1.0));
    paint(canvas, true);
}

/// The days left until the date in the setting, or until the new year.
pub(crate) fn days_left(setting: &str, today: NaiveDate) -> (i64, String) {
    let (date, name) = setting.trim().split_once(' ').unwrap_or((setting.trim(), ""));
    match NaiveDate::parse_from_str(date, "%Y-%m-%d") {
        Ok(then) => {
            let name = if name.trim().is_empty() { date } else { name.trim() };
            ((then - today).num_days().max(0), name.to_string())
        }
        Err(_) => {
            let year = chrono::Datelike::year(&today) + 1;
            let then = NaiveDate::from_ymd_opt(year, 1, 1).unwrap_or(today);
            ((then - today).num_days(), "the new year".into())
        }
    }
}

fn countdown_ring(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.1, 0.03, 0.1], [0.02, 0.01, 0.04]);
    let (w, h) = size(canvas);
    let (days, name) = days_left(&words.countdown, Local::now().date_naive());
    let (x, y, r) = (w / 2.0, h * 0.46, (h * 0.33).min(w * 0.36));
    // One mark for each of the last hundred days.
    for i in 0..100 {
        let a = i as f32 / 100.0 * TAU - TAU / 4.0;
        let on = (i as i64) < days;
        let beat = 0.5 + 0.5 * (time * 2.0 - i as f32 * 0.6).sin();
        let colour = if on { rainbow(0.02 + i as f32 / 300.0) } else { [0.2, 0.16, 0.26] };
        canvas.dot(x + a.cos() * r, y + a.sin() * r, 3.5 + if on { beat * 3.0 } else { 0.0 }, colour, 1.0);
    }
    caption(canvas, &days.to_string(), (r * 0.55) as u32, x, y - r * 0.42, [1.0; 3]);
    caption(canvas, if days == 1 { "day" } else { "days" }, (r * 0.18) as u32, x, y + r * 0.22, [0.75, 0.7, 0.85]);
    let until = format!("until {name}");
    caption(canvas, &until, fitted(canvas, &until, h * 0.07) as u32, x, h * 0.87, [1.0, 0.8, 0.5]);
}

/// Breaks a saying into lines no wider than `room` characters.
pub(crate) fn wrapped(saying: &str, room: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for part in saying.split('|') {
        let mut line = String::new();
        for word in part.split_whitespace() {
            if !line.is_empty() && line.chars().count() + word.chars().count() + 1 > room {
                lines.push(std::mem::take(&mut line));
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        lines.push(line);
    }
    lines
}

fn quote_cards(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    let which = (time / 10.0) as usize % words.quotes.len();
    sky(canvas, back, [0.12, 0.3, 0.35], [0.03, 0.08, 0.14]);
    let (w, h) = size(canvas);
    let age = (time / 10.0).fract();
    // The card slides in, rests and slides away.
    let shift = if age < 0.08 { (1.0 - age / 0.08).powi(2) } else if age > 0.92 { -((age - 0.92) / 0.08).powi(2) } else { 0.0 } * w;
    let (cw, ch) = (w * 0.82, h * 0.62);
    let (x, y) = ((w - cw) / 2.0 + shift, (h - ch) / 2.0 + (time * 1.3).sin() * 4.0);
    canvas.rect(x + 10.0, y + 12.0, cw, ch, [0.0; 3], 0.35);
    canvas.rect(x, y, cw, ch, [0.97, 0.95, 0.9], 1.0);
    canvas.rect(x, y, cw, 12.0, rainbow(which as f32 * 0.23), 1.0);
    // How long this one has left.
    canvas.rect(x, y + ch - 6.0, cw * age, 6.0, rainbow(which as f32 * 0.23), 0.6);
    let lines = wrapped(&words.quotes[which], ((cw / (h * 0.05)) as usize).max(10));
    let longest = lines.iter().map(|l| l.chars().count()).max().unwrap_or(1) as f32;
    let big = (cw * 0.88 / (longest * 0.62)).min(h * 0.09).min(ch * 0.7 / (lines.len() as f32 * 1.4));
    let top = y + (ch - lines.len() as f32 * big * 1.4) / 2.0;
    for (i, line) in lines.iter().enumerate() {
        caption(canvas, line, big as u32, x + cw / 2.0, top + i as f32 * big * 1.4, [0.13, 0.12, 0.2]);
    }
}

fn balloons(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.35, 0.62, 0.95], [0.85, 0.93, 1.0]);
    let (w, h) = size(canvas);
    for i in 0..24 {
        let r = h * (0.035 + 0.03 * hash(i, 1));
        let y = h + r * 2.0 - (hash(i, 2) * (h + r * 8.0) + time * h * (0.07 + 0.08 * hash(i, 3))).rem_euclid(h + r * 8.0);
        let x = hash(i, 4) * w + (time * 0.9 + i as f32).sin() * r * 0.6;
        canvas.line((x, y + r), (x + (time * 2.0 + i as f32).sin() * 5.0, y + r * 3.2), 0.7, [0.25; 3], 0.8);
        canvas.sphere(x, y, r, rainbow(i as f32 * 0.137).map(|v| v * 0.85 + 0.1), (-1.0, -1.0));
    }
    let big = words.message.iter().map(|l| l.chars().count()).max().unwrap_or(1);
    let size_of = fitted(canvas, &"m".repeat(big), h * 0.13);
    let tall = words.message.len() as f32 * size_of * 1.35 + size_of;
    canvas.rect(w * 0.03, (h - tall) / 2.0, w * 0.94, tall, [1.0; 3], 0.82);
    block(canvas, &words.message, h * 0.13, [0.1, 0.12, 0.3]);
}

fn big_name(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.03, 0.01, 0.08], [0.0, 0.0, 0.02]);
    let (w, h) = size(canvas);
    let Some(face) = font() else { return };
    let mut mask = text(face, &words.logo, h * 0.3);
    if mask.width as f32 > w * 0.92 {
        mask = text(face, &words.logo, h * 0.3 * w * 0.92 / mask.width as f32);
    }
    let (left, top) = ((w as i32 - mask.width as i32) / 2, (h as i32 - mask.height as i32) / 2);
    // Dots of light where the letters are.
    for y in (0..mask.height).step_by(7) {
        for x in (0..mask.width).step_by(7) {
            if mask.alpha[y * mask.width + x] > 110 {
                let wave = (x as f32 * 0.03 + y as f32 * 0.05 - time * 3.0).sin();
                canvas.dot((left + x as i32) as f32, (top + y as i32) as f32, 2.6 + wave, rainbow(x as f32 / mask.width as f32 + time * 0.08), 0.75 + wave * 0.25);
            }
        }
    }
}

pub(crate) fn name_wave_scene() -> Box<dyn Scene> { Yours::boxed(name_wave) }
pub(crate) fn neon_sign_scene() -> Box<dyn Scene> { Yours::boxed(neon_sign) }
pub(crate) fn typewriter_scene() -> Box<dyn Scene> { Yours::boxed(typewriter) }
pub(crate) fn ticker_scene() -> Box<dyn Scene> { Yours::boxed(ticker) }
pub(crate) fn name_rain_scene() -> Box<dyn Scene> { Yours::boxed(name_rain) }
pub(crate) fn name_orbit_scene() -> Box<dyn Scene> { Yours::boxed(name_orbit) }
pub(crate) fn countdown_ring_scene() -> Box<dyn Scene> { Yours::boxed(countdown_ring) }
pub(crate) fn quote_cards_scene() -> Box<dyn Scene> { Yours::boxed(quote_cards) }
pub(crate) fn balloons_scene() -> Box<dyn Scene> { Yours::boxed(balloons) }
pub(crate) fn name_lights_scene() -> Box<dyn Scene> { Yours::boxed(big_name) }

fn stars_behind(canvas: &mut Canvas, time: f32) {
    let (w, h) = size(canvas);
    for i in 0..140 {
        canvas.dot(hash(i, 21) * w, hash(i, 22) * h, 1.0, [0.85, 0.9, 1.0], 0.45 + 0.35 * (time * 2.0 + i as f32).sin());
    }
}

fn bouncing_name(time: f32, canvas: &mut Canvas, _: &mut Backdrop, words: &Words) {
    canvas.clear([0.0; 3]);
    let (w, h) = size(canvas);
    let big = fitted(canvas, &words.logo, h * 0.14).min(w * 0.6 / (words.logo.chars().count() as f32 * 0.62));
    let wide = words.logo.chars().count() as f32 * big * 0.62;
    let (run_x, run_y) = (w - wide, h - big * 1.3);
    let (tx, ty) = (time * w * 0.13, time * h * 0.17);
    let (x, y) = (crate::draw::fold(tx, run_x), crate::draw::fold(ty, run_y));
    // A new colour at every bounce.
    let bounces = (tx / run_x) as i32 + (ty / run_y) as i32;
    crate::anim::mono(canvas, &words.logo, big as u32, x, y, rainbow(bounces as f32 * 0.19));
}

fn reflection(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.08, 0.05, 0.2], [0.35, 0.15, 0.25]);
    let (w, h) = size(canvas);
    canvas.glow(w * 0.75, h * 0.2, h * 0.2, [1.0, 0.8, 0.6], 0.8);
    let big = fitted(canvas, &words.logo, h * 0.2);
    caption(canvas, &words.logo, big as u32, w / 2.0, h * 0.5 - big * 1.15, [1.0, 0.92, 0.8]);
    // The water below mirrors what is above, broken by ripples.
    let line = (h * 0.5) as usize;
    let width = canvas.width as usize;
    for row in line..canvas.height as usize {
        let deep = (row - line) as f32;
        let from = line.saturating_sub(row - line + 1);
        let sway = ((deep * 0.16 - time * 3.0).sin() * (2.0 + deep * 0.035)) as i32;
        for x in 0..width {
            let sx = (x as i32 + sway).clamp(0, width as i32 - 1) as usize;
            for k in 0..3 {
                let v = f32::from(canvas.pixels[(from * width + sx) * 4 + k]) * [0.45, 0.55, 0.75][k];
                canvas.pixels[(row * width + x) * 4 + k] = v as u8;
            }
        }
    }
}

fn name_matrix(time: f32, canvas: &mut Canvas, _: &mut Backdrop, words: &Words) {
    canvas.clear([0.0, 0.02, 0.0]);
    let (w, h) = size(canvas);
    let letters: Vec<char> = words.logo.chars().filter(|c| !c.is_whitespace()).collect();
    for column in 0..(w / 16.0) as i32 {
        let speed = 6.0 + 12.0 * hash(column, 31);
        let head = (time * speed + hash(column, 32) * 60.0) % (h / 18.0 + 20.0);
        for k in 0..18 {
            let row = head as i32 - k;
            if row < 0 || letters.is_empty() {
                continue;
            }
            let c = letters[(column + row) as usize % letters.len()];
            let colour = if k == 0 { [0.85, 1.0, 0.85] } else { [0.1, 0.9 - 0.045 * k as f32, 0.25] };
            letter(canvas, c, 18, column as f32 * 16.0 + 8.0, row as f32 * 18.0, colour);
        }
    }
    let big = fitted(canvas, &words.logo, h * 0.2);
    canvas.rect(0.0, h / 2.0 - big * 0.8, w, big * 1.6, [0.0; 3], 0.75);
    caption(canvas, &words.logo, big as u32, w / 2.0, h / 2.0 - big * 0.55, [0.6, 1.0, 0.7]);
}

fn marquee_bulbs(time: f32, canvas: &mut Canvas, _: &mut Backdrop, words: &Words) {
    canvas.clear([0.2, 0.02, 0.05]);
    let (w, h) = size(canvas);
    canvas.rect(w * 0.08, h * 0.16, w * 0.84, h * 0.68, [0.97, 0.92, 0.78], 1.0);
    let (bw, bh) = (w * 0.9, h * 0.76);
    let round = 2.0 * (bw + bh);
    for i in 0..64 {
        let mut d = i as f32 / 64.0 * round;
        let (mut x, mut y) = (w * 0.05, h * 0.12);
        for (long, dx, dy) in [(bw, 1.0, 0.0), (bh, 0.0, 1.0), (bw, -1.0, 0.0), (bh, 0.0, -1.0)] {
            let go = d.min(long);
            (x, y, d) = (x + dx * go, y + dy * go, d - go);
        }
        let lit = (i + (time * 8.0) as i32) % 3 == 0;
        if lit {
            canvas.glow(x, y, h * 0.05, [1.0, 0.85, 0.4], 0.8);
        }
        canvas.dot(x, y, h * 0.015, if lit { [1.0, 0.95, 0.7] } else { [0.55, 0.4, 0.2] }, 1.0);
    }
    block(canvas, &words.message, h * 0.15, [0.5, 0.05, 0.1]);
}

fn chalkboard(time: f32, canvas: &mut Canvas, _: &mut Backdrop, words: &Words) {
    canvas.clear([0.45, 0.28, 0.14]);
    let (w, h) = size(canvas);
    canvas.rect(w * 0.03, h * 0.05, w * 0.94, h * 0.87, [0.09, 0.2, 0.16], 1.0);
    for i in 0..500 {
        canvas.dot(w * (0.04 + 0.92 * hash(i, 41)), h * (0.06 + 0.84 * hash(i, 42)), 1.0, [0.8; 3], 0.12);
    }
    block(canvas, &words.message, h * 0.14, [0.93, 0.95, 0.9]);
    // A chalk line drawn under the words, again and again.
    let part = (time / 6.0).fract().min(0.8) / 0.8;
    let end = w * (0.2 + 0.6 * part);
    for i in 0..((end - w * 0.2) / 4.0) as i32 {
        let x = w * 0.2 + i as f32 * 4.0;
        canvas.dot(x, h * 0.8 + (x * 0.02).sin() * 4.0, 2.4, [1.0, 0.85, 0.4], 0.6 + 0.4 * hash(i, 43));
    }
    canvas.line((end, h * 0.8), (end + h * 0.06, h * 0.74), 6.0, [0.97; 3], 1.0);
}

fn sticky_note(time: f32, canvas: &mut Canvas, _: &mut Backdrop, words: &Words) {
    canvas.clear([0.72, 0.55, 0.36]);
    let (w, h) = size(canvas);
    for i in 0..700 {
        canvas.dot(w * hash(i, 51), h * hash(i, 52), 2.0, [0.55, 0.4, 0.25], 0.5);
    }
    let side = h * 0.72;
    let tilt = (time * 0.9).sin() * 0.035;
    let at = |x: f32, y: f32| {
        // The note hangs from its pin and swings a little.
        let (dx, dy) = (x * side, y * side);
        (w / 2.0 + dx * tilt.cos() - dy * tilt.sin(), h * 0.14 + dx * tilt.sin() + dy * tilt.cos())
    };
    let sheet = [at(-0.62, 0.0), at(0.62, 0.0), at(0.62, 1.0), at(-0.62, 1.0)];
    canvas.polygon(&sheet.map(|p| (p.0 + 10.0, p.1 + 12.0)), [0.0; 3], 0.3);
    canvas.polygon(&sheet, [1.0, 0.9, 0.4], 1.0);
    let widest = words.message.iter().map(|l| l.chars().count()).max().unwrap_or(1) as f32;
    let big = (side * 1.1 / (widest * 0.62)).min(side * 0.16);
    for (i, line) in words.message.iter().enumerate() {
        let middle = at(0.0, 0.45 + (i as f32 - (words.message.len() as f32 - 1.0) / 2.0) * big * 1.35 / side);
        caption(canvas, line, big as u32, middle.0, middle.1 - big * 0.5, [0.15, 0.15, 0.3]);
    }
    canvas.sphere(w / 2.0, h * 0.15, h * 0.028, [0.85, 0.1, 0.15], (-1.0, -1.0));
}

fn name_depth(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.02, 0.02, 0.1], [0.0, 0.0, 0.02]);
    stars_behind(canvas, time);
    let (w, h) = size(canvas);
    let big = fitted(canvas, &words.logo, h * 0.24) * 0.92;
    let (dx, dy) = ((time * 0.8).sin() * 2.6, (time * 0.6).cos() * 2.0);
    for layer in (0..16).rev() {
        let colour = if layer == 0 { [1.0, 0.95, 0.75] } else { rainbow(0.02 + layer as f32 * 0.012).map(|v| v * (0.85 - layer as f32 * 0.04)) };
        caption(canvas, &words.logo, big as u32, w / 2.0 + dx * layer as f32, h / 2.0 - big * 0.55 + dy * layer as f32, colour);
    }
}

fn quote_scroll(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.02, 0.0, 0.06], [0.05, 0.02, 0.1]);
    stars_behind(canvas, time);
    let (w, h) = size(canvas);
    let big = h * 0.07;
    let room = ((w * 0.8) / (big * 0.62)) as usize;
    let mut lines = Vec::new();
    for quote in &words.quotes {
        lines.extend(wrapped(quote, room.max(10)));
        lines.push(String::new());
    }
    let step = big * 1.5;
    let long = lines.len() as f32 * step + h;
    let risen = (time * h * 0.09).rem_euclid(long);
    for (i, line) in lines.iter().enumerate() {
        let y = h * 0.8 - risen + i as f32 * step;
        let y = if y < -step { y + long } else { y };
        if y > -step && y < h {
            caption(canvas, line, big as u32, w / 2.0, y, [1.0, 0.85, 0.35].map(|v: f32| v * (y / h * 2.5).clamp(0.15, 1.0)));
        }
    }
}

fn countdown_flip(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.1, 0.11, 0.14], [0.03, 0.03, 0.05]);
    let (w, h) = size(canvas);
    let (days, name) = days_left(&words.countdown, Local::now().date_naive());
    let figures = format!("{days:03}");
    let many = figures.len() as f32;
    let card = (h * 0.28).min(w * 0.85 / many);
    for (i, c) in figures.chars().enumerate() {
        let x = w / 2.0 + (i as f32 - (many - 1.0) / 2.0) * card * 1.08;
        canvas.rect(x - card / 2.0, h * 0.24, card, card * 1.4, [0.16, 0.17, 0.2], 1.0);
        letter(canvas, c, (card * 1.15) as u32, x, h * 0.24 + card * 0.7, [0.97, 0.95, 0.9]);
        canvas.rect(x - card / 2.0, h * 0.24 + card * 0.7 - 2.0, card, 4.0, [0.04; 3], 1.0);
        // A shine runs across the cards.
        let glint = (time * 0.3 - i as f32 * 0.12).fract();
        canvas.rect(x - card / 2.0, h * 0.24 + glint * card * 1.4, card, 5.0, [1.0; 3], 0.12);
    }
    let note = format!("{} until {name}", if days == 1 { "day" } else { "days" });
    caption(canvas, &note, fitted(canvas, &note, h * 0.07) as u32, w / 2.0, h * 0.76, [1.0, 0.8, 0.45]);
}

fn name_confetti(time: f32, canvas: &mut Canvas, back: &mut Backdrop, words: &Words) {
    sky(canvas, back, [0.1, 0.06, 0.2], [0.03, 0.02, 0.08]);
    let (w, h) = size(canvas);
    for i in 0..260 {
        let fall = (hash(i, 61) + time * (0.07 + 0.09 * hash(i, 62))).fract();
        let x = hash(i, 63) * w + (time * 2.0 + i as f32).sin() * 14.0;
        let flip = (time * 5.0 + i as f32).sin();
        canvas.rect(x, fall * (h + 20.0) - 10.0, 9.0 * flip.abs() + 2.0, 11.0, rainbow(hash(i, 64)), 0.95);
    }
    let big = fitted(canvas, &words.logo, h * 0.2);
    let beat = 1.0 + 0.04 * (time * 4.0).sin();
    caption(canvas, &words.logo, (big * beat * 0.95) as u32, w / 2.0, h / 2.0 - big * 0.55, [1.0; 3]);
}

pub(crate) fn bouncing_name_scene() -> Box<dyn Scene> { Yours::boxed(bouncing_name) }
pub(crate) fn reflection_scene() -> Box<dyn Scene> { Yours::boxed(reflection) }
pub(crate) fn name_matrix_scene() -> Box<dyn Scene> { Yours::boxed(name_matrix) }
pub(crate) fn marquee_bulbs_scene() -> Box<dyn Scene> { Yours::boxed(marquee_bulbs) }
pub(crate) fn chalkboard_scene() -> Box<dyn Scene> { Yours::boxed(chalkboard) }
pub(crate) fn sticky_note_scene() -> Box<dyn Scene> { Yours::boxed(sticky_note) }
pub(crate) fn name_depth_scene() -> Box<dyn Scene> { Yours::boxed(name_depth) }
pub(crate) fn quote_scroll_scene() -> Box<dyn Scene> { Yours::boxed(quote_scroll) }
pub(crate) fn countdown_flip_scene() -> Box<dyn Scene> { Yours::boxed(countdown_flip) }
pub(crate) fn name_confetti_scene() -> Box<dyn Scene> { Yours::boxed(name_confetti) }
