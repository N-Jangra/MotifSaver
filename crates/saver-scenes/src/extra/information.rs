//! More scenes that tell you something true.

use crate::anim::{caption, mono, size};
use crate::art::{mix, Backdrop};
use crate::draw::{rainbow, Rgb};
use crate::{hash, Canvas};
use chrono::{Datelike, Local, NaiveDate, Timelike, Utc};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

thread_local! {
    /// Set while preview pictures are made, so that they show made-up figures
    /// and not those of the computer they were made on.
    pub(crate) static SAMPLE: Cell<bool> = const { Cell::new(false) };
    static KEPT: RefCell<HashMap<&'static str, (i64, String)>> = RefCell::default();
}

pub(crate) fn night(canvas: &mut Canvas, back: &mut Backdrop, time: f32) {
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.06, 0.06, 0.16], [0.01, 0.01, 0.04], y));
        canvas.vignette(0.6);
    });
    let (w, h) = size(canvas);
    // Two soft lights wandering far behind.
    for (i, colour) in [[0.25, 0.2, 0.7], [0.05, 0.4, 0.55]].into_iter().enumerate() {
        let a = time * 0.11 + i as f32 * PI;
        canvas.glow(w * (0.5 + 0.36 * a.cos()), h * (0.5 + 0.3 * (a * 1.3).sin()), h * 0.3, colour, 0.16);
    }
    canvas.dust(time);
}

/// From 0 to 1 over the first moments of a scene, slowing as it arrives.
pub(crate) fn arrive(time: f32) -> f32 {
    1.0 - (1.0 - (time / 1.8).clamp(0.0, 1.0)).powi(3)
}

/// What `read` gives, asked again only after `seconds`.
pub(crate) fn every(name: &'static str, seconds: i64, read: impl FnOnce() -> String) -> String {
    let now = Utc::now().timestamp();
    KEPT.with_borrow_mut(|kept| {
        if let Some((at, text)) = kept.get(name) {
            if now - at < seconds {
                return text.clone();
            }
        }
        let text = read();
        kept.insert(name, (now, text.clone()));
        text
    })
}

pub(crate) fn file(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default()
}

/// A ring filled clockwise from the top.
fn ring(canvas: &mut Canvas, x: f32, y: f32, radius: f32, wide: f32, part: f32, colour: Rgb) {
    let steps = (radius * TAU / (wide * 0.35).max(1.0)).ceil() as i32;
    let at = |t: f32| {
        let a = t * TAU - PI / 2.0;
        (x + a.cos() * radius, y + a.sin() * radius)
    };
    for i in 0..steps {
        let p = at(i as f32 / steps as f32);
        canvas.dot(p.0, p.1, wide, [0.13, 0.14, 0.23], 1.0);
    }
    let part = part.clamp(0.0, 1.0);
    let filled = (steps as f32 * part) as i32;
    for i in 0..=filled {
        let t = (i as f32 / steps as f32).min(part);
        let p = at(t);
        // Deeper at the start, brightening towards the tip.
        let along = if part > 0.0 { t / part } else { 0.0 };
        canvas.dot(p.0, p.1, wide, mix(colour.map(|v| v * 0.4), colour, along), 1.0);
    }
    if part > 0.0 {
        let tip = at(part);
        canvas.glow(tip.0, tip.1, wide * 4.0, colour, 0.7);
        canvas.dot(tip.0, tip.1, wide * 0.55, [1.0; 3], 0.95);
    }
}

/// One large figure in a ring, with a line above and below.
fn gauge(canvas: &mut Canvas, time: f32, title: &str, part: f32, figure: &str, note: &str, colour: Rgb) {
    let (w, h) = size(canvas);
    let radius = (h * 0.3).min(w * 0.36);
    let (x, y) = (w / 2.0, h * 0.5);
    let shown = arrive(time);
    canvas.glow(x, y, radius * 1.5, colour, 0.13 + 0.05 * (time * 1.3).sin());
    // Sixty ticks outside the ring, lit one after another by a passing wave.
    for i in 0..60 {
        let a = i as f32 / 60.0 * TAU - PI / 2.0;
        let lit = (1.0 - (time * 0.25 - i as f32 / 60.0).rem_euclid(1.0) * 5.0).max(0.0);
        let far = if i % 5 == 0 { 1.21 } else { 1.17 };
        let from = (x + a.cos() * radius * 1.13, y + a.sin() * radius * 1.13);
        let to = (x + a.cos() * radius * far, y + a.sin() * radius * far);
        canvas.line(from, to, 1.0, mix([0.3, 0.33, 0.5], colour, lit), 0.5 + lit * 0.5);
    }
    ring(canvas, x, y, radius, radius * 0.065, part * shown, colour);
    caption(canvas, title, (h * 0.065) as u32, x, h * 0.04, [0.72, 0.78, 0.95]);
    let big = (radius * 0.42).min(radius * 2.6 / figure.chars().count().max(1) as f32);
    caption(canvas, figure, big as u32, x, y - big * 0.62, [1.0; 3]);
    caption(canvas, note, (h * 0.045) as u32, x, h * 0.9, [0.65, 0.72, 0.9]);
}

pub(crate) fn binary_clock(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let now = Local::now();
    let parts = [now.hour(), now.minute(), now.second()];
    let gap = (w / 8.5).min(h / 6.5);
    let left = w / 2.0 - gap * 2.8;
    let top = h / 2.0 - gap * 1.6;
    for (group, (value, name)) in parts.iter().zip(["hours", "minutes", "seconds"]).enumerate() {
        let colour = rainbow(group as f32 / 3.0 + 0.45);
        let first = left + group as f32 * 2.3 * gap;
        caption(canvas, name, (gap * 0.24) as u32, first + gap * 0.5, top - gap * 0.95, colour.map(|v| v * 0.8));
        for (i, digit) in [value / 10, value % 10].into_iter().enumerate() {
            let x = first + i as f32 * gap;
            for bit in 0..4 {
                let y = top + (3 - bit) as f32 * gap;
                if digit >> bit & 1 == 1 {
                    let breathe = (time * 2.2 - (group * 2 + i) as f32 * 0.5 + bit as f32 * 0.4).sin();
                    canvas.glow(x, y, gap * (0.72 + 0.06 * breathe), colour, 0.6 + 0.15 * breathe);
                    canvas.sphere(x, y, gap * 0.31, colour, (-1.0, -1.0));
                } else {
                    canvas.dot(x, y, gap * 0.31, [0.16, 0.18, 0.3], 0.9);
                    canvas.dot(x, y, gap * 0.25, [0.06, 0.07, 0.14], 1.0);
                }
            }
            caption(canvas, &digit.to_string(), (gap * 0.4) as u32, x, top + gap * 3.55, [0.8, 0.85, 1.0]);
        }
    }
}

const HOURS: [&str; 12] = ["TWELVE", "ONE", "TWO", "THREE", "FOUR", "FIVE", "SIX", "SEVEN", "EIGHT", "NINE", "TEN", "ELEVEN"];

/// The time to the nearest five minutes before, in words.
pub(crate) fn in_words(hour: u32, minute: u32) -> String {
    let past = minute / 5 * 5;
    let name = |h: u32| HOURS[(h % 12) as usize];
    let phrase = |m: u32| match m {
        5 => "FIVE",
        10 => "TEN",
        15 => "QUARTER",
        20 => "TWENTY",
        25 => "TWENTY FIVE",
        _ => "HALF",
    };
    match past {
        0 => format!("IT IS|{}|O'CLOCK", name(hour)),
        1..=30 => format!("IT IS|{} PAST|{}", phrase(past), name(hour)),
        _ => format!("IT IS|{} TO|{}", phrase(60 - past), name(hour + 1)),
    }
}

pub(crate) fn word_clock(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let now = Local::now();
    let words = in_words(now.hour(), now.minute());
    let big = (h * 0.14).min(w / 11.0);
    for (i, line) in words.split('|').enumerate() {
        let colour = if i == 0 { [0.55, 0.62, 0.8] } else { rainbow(time * 0.02 + 0.5 + i as f32 * 0.07) };
        // Each line rises into place, one after the other.
        let shown = arrive(time - i as f32 * 0.35);
        let y = h * 0.22 + i as f32 * big * 1.45 + (1.0 - shown) * big * 0.6;
        if i > 0 {
            canvas.glow(w / 2.0, y + big * 0.55, big * 2.0, colour, 0.12 * shown);
        }
        caption(canvas, line, big as u32, w / 2.0, y, colour.map(|v| v * shown));
    }
    // One dot for each minute past the five.
    for i in 0..4 {
        let on = i < now.minute() % 5;
        let x = w / 2.0 + (i as f32 - 1.5) * 34.0;
        if on {
            canvas.glow(x, h * 0.86, 20.0, [0.5, 0.7, 1.0], 0.6 + 0.25 * (time * 2.5 + i as f32).sin());
        }
        canvas.dot(x, h * 0.86, if on { 7.0 } else { 4.0 }, if on { [1.0; 3] } else { [0.3, 0.32, 0.45] }, 1.0);
    }
}

pub(crate) fn day_progress(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let now = Local::now();
    let gone = now.num_seconds_from_midnight() as f32 / 86_400.0;
    let left = 86_400 - now.num_seconds_from_midnight().min(86_399);
    let note = format!("{} h {} min left", left / 3600, left / 60 % 60);
    gauge(canvas, time, "TODAY", gone, &format!("{:.1}%", gone * 100.0), &note, rainbow(gone * 0.7 + 0.1));
}

pub(crate) fn days_in_year(year: i32) -> u32 {
    NaiveDate::from_ymd_opt(year, 12, 31).map_or(365, |d| d.ordinal())
}

pub(crate) fn year_progress(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let now = Local::now();
    let days = days_in_year(now.year());
    let gone = (now.ordinal0() as f32 + now.num_seconds_from_midnight() as f32 / 86_400.0) / days as f32;
    let note = format!("day {} of {days}, week {}", now.ordinal(), now.iso_week().week());
    gauge(canvas, time, &now.year().to_string(), gone, &format!("{:.1}%", gone * 100.0), &note, [0.3, 0.85, 0.6]);
}

/// How far through its month the moon is: 0 new, 0.5 full.
pub(crate) fn moon_age(unix: i64) -> f32 {
    // A new moon fell at 18:14 UTC on 6 January 2000.
    const NEW: i64 = 947_182_440;
    const MONTH: f64 = 29.530_588_853 * 86_400.0;
    ((unix - NEW) as f64 / MONTH).rem_euclid(1.0) as f32
}

pub(crate) fn moon(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    for i in 0..160 {
        canvas.dot(hash(i, 1) * w, hash(i, 2) * h, 0.9, [0.85, 0.9, 1.0], 0.45 + 0.4 * (time * 2.0 + i as f32).sin());
    }
    // Now and then a star falls.
    let fall = (time / 7.0).fract() * 4.0;
    if fall < 1.0 {
        let turn = (time / 7.0) as i32;
        let from = (w * (0.1 + 0.6 * hash(turn, 5)), h * (0.05 + 0.25 * hash(turn, 6)));
        let at = (from.0 + fall * w * 0.25, from.1 + fall * h * 0.18);
        canvas.line((at.0 - w * 0.05, at.1 - h * 0.036), at, 1.0, [0.9, 0.95, 1.0], (fall * PI).sin() * 0.8);
    }
    let age = moon_age(Utc::now().timestamp());
    let (x, y, r) = (w / 2.0, h * 0.45, (h * 0.3).min(w * 0.36));
    let lit_part = (1.0 - (age * TAU).cos()) / 2.0;
    canvas.glow(x, y, r * 1.7, [0.7, 0.75, 0.95], 0.2 + 0.3 * lit_part + 0.04 * time.sin());
    // As seen from the north: it fills from the right and empties from the right.
    let edge = (age * TAU).cos();
    for py in -r as i32..=r as i32 {
        let half = (r * r - (py * py) as f32).max(0.0).sqrt();
        for px in -half as i32..=half as i32 {
            let across = px as f32 / half.max(1.0);
            // Softened over a few pixels where day meets night.
            let past = if age < 0.5 { across - edge } else { -edge - across };
            let lit = (past * half / 5.0 + 0.5).clamp(0.0, 1.0);
            let (u, v) = (px as f32 / r, py as f32 / r);
            let grain = crate::art::cloud(u * 4.0 + 9.0, v * 4.0);
            let face = mix([0.11, 0.12, 0.19], [0.96, 0.95, 0.88], lit);
            let round = 0.78 + 0.22 * (1.0 - u * u - v * v).max(0.0).sqrt();
            let cover = (r - (px as f32).hypot(py as f32) + 0.5).clamp(0.0, 1.0);
            canvas.blend(x as i32 + px, y as i32 + py, face.map(|c| c * (0.55 + grain * 0.65) * round), cover);
        }
    }
    let name = match (age * 8.0 + 0.5) as u32 % 8 {
        0 => "New moon",
        1 => "Waxing crescent",
        2 => "First quarter",
        3 => "Waxing gibbous",
        4 => "Full moon",
        5 => "Waning gibbous",
        6 => "Last quarter",
        _ => "Waning crescent",
    };
    caption(canvas, name, (h * 0.07) as u32, x, h * 0.81, [1.0; 3]);
    caption(canvas, &format!("{:.0}% lit", lit_part * 100.0), (h * 0.045) as u32, x, h * 0.91, [0.65, 0.7, 0.85]);
}

const CITIES: [(&str, &str); 6] = [
    ("San Francisco", "America/Los_Angeles"),
    ("New York", "America/New_York"),
    ("London", "Europe/London"),
    ("Delhi", "Asia/Kolkata"),
    ("Tokyo", "Asia/Tokyo"),
    ("Sydney", "Australia/Sydney"),
];

/// The hour and minute in a time zone, from the system's own zone rules.
fn there(zone: &str) -> String {
    let asked = std::process::Command::new("date").env("TZ", zone).arg("+%H %M %a").output();
    asked.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default()
}

pub(crate) fn world_clock(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let cell = (w / 3.0).min(h * 0.75);
    for (i, (city, zone)) in CITIES.iter().enumerate() {
        let x = w / 2.0 + ((i % 3) as f32 - 1.0) * cell;
        let y = h * (0.27 + 0.48 * (i / 3) as f32);
        let answer = every(city, 10, || there(zone));
        let mut fields = answer.split_whitespace();
        let hour: u32 = fields.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        let minute: u32 = fields.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        let day = fields.next().unwrap_or("");
        let light = (6..18).contains(&hour);
        let r = h * 0.14;
        let sky_glow = if light { [1.0, 0.8, 0.4] } else { [0.3, 0.4, 0.9] };
        canvas.glow(x, y, r * 1.45, sky_glow, 0.25 + 0.07 * (time * 1.4 + i as f32).sin());
        canvas.dot(x, y, r + 3.0, sky_glow, 0.9);
        canvas.dot(x, y, r, if light { [0.93, 0.93, 0.96] } else { [0.1, 0.12, 0.24] }, 1.0);
        let ink = if light { [0.1, 0.1, 0.18] } else { [0.9, 0.92, 1.0] };
        for k in 0..12 {
            let a = k as f32 / 12.0 * TAU;
            canvas.dot(x + a.cos() * r * 0.85, y + a.sin() * r * 0.85, 2.0, ink, 0.8);
        }
        let hand = |canvas: &mut Canvas, part: f32, long: f32, wide: f32, colour: Rgb| {
            let a = part * TAU - PI / 2.0;
            canvas.line((x, y), (x + a.cos() * r * long, y + a.sin() * r * long), wide, colour, 1.0);
        };
        hand(canvas, ((hour % 12) as f32 + minute as f32 / 60.0) / 12.0, 0.5, 3.2, ink);
        hand(canvas, minute as f32 / 60.0, 0.74, 2.0, ink);
        hand(canvas, (time / 60.0).fract(), 0.8, 0.8, [0.95, 0.3, 0.25]);
        canvas.dot(x, y, 4.0, [0.95, 0.3, 0.25], 1.0);
        caption(canvas, city, (h * 0.04) as u32, x, y + r + h * 0.02, [1.0; 3]);
        caption(canvas, &format!("{day} {hour:02}:{minute:02}"), (h * 0.033) as u32, x, y + r + h * 0.07, [0.65, 0.7, 0.85]);
    }
}

/// The first battery: charge from 0 to 100 and what it is doing.
fn battery() -> Option<(u32, String)> {
    if SAMPLE.get() {
        return Some((72, "Charging".into()));
    }
    let found = every("battery", 15, || {
        let supplies = std::fs::read_dir("/sys/class/power_supply").into_iter().flatten().flatten();
        for supply in supplies {
            let read = |name: &str| file(&supply.path().join(name).to_string_lossy()).trim().to_string();
            // A mouse or keyboard has a battery of its own, marked "Device".
            if read("type") == "Battery" && read("scope") != "Device" {
                return format!("{} {}", read("capacity"), read("status"));
            }
        }
        String::new()
    });
    let (charge, status) = found.split_once(' ')?;
    Some((charge.parse().ok()?, status.into()))
}

pub(crate) fn battery_gauge(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    match battery() {
        Some((charge, status)) => {
            let colour = mix([1.0, 0.25, 0.2], [0.3, 0.95, 0.45], charge as f32 / 60.0);
            gauge(canvas, time, "BATTERY", charge as f32 / 100.0, &format!("{charge}%"), &status, colour);
        }
        None => gauge(canvas, time, "BATTERY", 0.0, "--", "No battery in this computer", [0.5; 3]),
    }
}

/// Gigabytes used and in all, from `/proc/meminfo`.
pub(crate) fn memory_of(meminfo: &str) -> Option<(f32, f32)> {
    let value = |key: &str| {
        let line = meminfo.lines().find(|l| l.starts_with(key))?;
        line.split_whitespace().nth(1)?.parse::<f32>().ok()
    };
    let (total, free) = (value("MemTotal:")?, value("MemAvailable:")?);
    Some(((total - free) / 1_048_576.0, total / 1_048_576.0))
}

pub(crate) fn memory_gauge(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let text = if SAMPLE.get() {
        "MemTotal: 16777216 kB\nMemAvailable: 9437184 kB".to_string()
    } else {
        every("memory", 2, || file("/proc/meminfo"))
    };
    let (used, total) = memory_of(&text).unwrap_or((0.0, 1.0));
    let note = format!("{used:.1} of {total:.1} GB in use");
    gauge(canvas, time, "MEMORY", used / total, &format!("{:.0}%", used / total * 100.0), &note, [0.45, 0.6, 1.0]);
}

/// Running work over the last minute, five and fifteen, against the cores.
pub(crate) fn load(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let text = if SAMPLE.get() { "1.84 1.20 0.95".to_string() } else { every("load", 3, || file("/proc/loadavg")) };
    let cores = if SAMPLE.get() { 8 } else { std::thread::available_parallelism().map_or(1, |n| n.get()) };
    let loads: Vec<f32> = text.split_whitespace().take(3).filter_map(|v| v.parse().ok()).collect();
    caption(canvas, "PROCESSOR LOAD", (h * 0.065) as u32, w / 2.0, h * 0.06, [0.72, 0.78, 0.95]);
    let wide = w * 0.6;
    let left = (w - wide) / 2.0;
    for (i, name) in ["1 minute", "5 minutes", "15 minutes"].iter().enumerate() {
        let value = loads.get(i).copied().unwrap_or(0.0);
        let part = value / cores as f32;
        let y = h * (0.25 + i as f32 * 0.2);
        mono(canvas, &format!("{name:<11}{value:>6.2}"), (h * 0.045) as u32, left, y, [1.0; 3]);
        let (top, tall) = (y + h * 0.07, h * 0.05);
        canvas.pill(left, top, wide, tall, [0.13, 0.14, 0.24], [0.13, 0.14, 0.24]);
        let colour = mix([0.3, 0.9, 0.6], [1.0, 0.3, 0.2], part);
        let long = (wide * part.min(1.0) * arrive(time - i as f32 * 0.2)).max(tall);
        canvas.pill(left, top, long, tall, colour.map(|v| v * 0.4), colour);
        canvas.glow(left + long - tall / 2.0, top + tall / 2.0, tall * 1.6, colour, 0.5 + 0.2 * (time * 2.0 + i as f32).sin());
        let glint = (time * 0.35 + i as f32 * 0.2).fract() * long;
        canvas.glow(left + glint, top + tall / 2.0, tall * 0.8, [1.0; 3], 0.45);
    }
    caption(canvas, &format!("a full bar is all {cores} cores busy"), (h * 0.042) as u32, w / 2.0, h * 0.9, [0.65, 0.72, 0.9]);
}

pub(crate) fn disk_gauge(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let text = if SAMPLE.get() {
        "500000000 190000000 310000000".to_string()
    } else {
        every("disk", 60, || {
            let asked = std::process::Command::new("df").args(["-k", "--output=size,used,avail", "/"]).output();
            asked.map(|o| String::from_utf8_lossy(&o.stdout).lines().nth(1).unwrap_or("").to_string()).unwrap_or_default()
        })
    };
    let v: Vec<f32> = text.split_whitespace().filter_map(|v| v.parse().ok()).collect();
    let (used, free) = (v.get(1).copied().unwrap_or(0.0), v.get(2).copied().unwrap_or(1.0));
    // As `df` counts it: the space set aside for the system is left out.
    let part = used / (used + free).max(1.0);
    let gb = |kib: f32| kib * 1024.0 / 1e9;
    let note = format!("{:.0} GB free, {:.0} GB used", gb(free), gb(used));
    gauge(canvas, time, "DISK", part, &format!("{:.0}%", part * 100.0), &note, [1.0, 0.65, 0.2]);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_figures_are_right() {
        assert_eq!(in_words(12, 0), "IT IS|TWELVE|O'CLOCK");
        assert_eq!(in_words(15, 17), "IT IS|QUARTER PAST|THREE");
        assert_eq!(in_words(11, 58), "IT IS|FIVE TO|TWELVE");
        assert_eq!((days_in_year(2026), days_in_year(2028)), (365, 366));
        // Full moon of 3 January 2026, 10:03 UTC.
        assert!((moon_age(1_767_434_580) - 0.5).abs() < 0.03);
        let (used, total) = memory_of("MemTotal: 2097152 kB\nMemAvailable: 1048576 kB").unwrap();
        assert_eq!((used, total), (1.0, 2.0));
    }
}

fn part_of_day() -> f32 {
    Local::now().num_seconds_from_midnight() as f32 / 86_400.0
}

pub(crate) fn week_progress(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let now = Local::now();
    let gone = (now.weekday().num_days_from_monday() as f32 + part_of_day()) / 7.0;
    let note = format!("{}, week {}", now.format("%A"), now.iso_week().week());
    gauge(canvas, time, "THIS WEEK", gone, &format!("{:.1}%", gone * 100.0), &note, [0.95, 0.55, 0.35]);
}

pub(crate) fn days_in_month(year: i32, month: u32) -> u32 {
    let next = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    NaiveDate::from_ymd_opt(next.0, next.1, 1).and_then(|d| d.pred_opt()).map_or(30, |d| d.day())
}

pub(crate) fn month_progress(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let now = Local::now();
    let days = days_in_month(now.year(), now.month());
    let gone = (now.day0() as f32 + part_of_day()) / days as f32;
    let note = format!("day {} of {days}", now.day());
    gauge(canvas, time, &now.format("%B").to_string().to_uppercase(), gone, &format!("{:.1}%", gone * 100.0), &note, [0.85, 0.45, 0.9]);
}

pub(crate) fn hour_progress(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let now = Local::now();
    let gone = (now.minute() * 60 + now.second()) as f32 / 3600.0;
    let note = format!("{} minutes to {:02}:00", 60 - now.minute(), (now.hour() + 1) % 24);
    gauge(canvas, time, "THIS HOUR", gone, &format!("{:02}:{:02}", now.minute(), now.second()), &note, [0.35, 0.75, 1.0]);
}

pub(crate) fn unix_time(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let now = Utc::now().timestamp();
    let green = [0.4, 1.0, 0.65];
    caption(canvas, "UNIX TIME", (h * 0.065) as u32, w / 2.0, h * 0.16, [0.65, 0.75, 0.95]);
    let big = (w / 8.0).min(h * 0.2);
    canvas.glow(w / 2.0, h * 0.34 + big * 0.55, big * 2.2, green, 0.14 + 0.06 * (time * TAU).sin());
    caption(canvas, &now.to_string(), big as u32, w / 2.0, h * 0.34, green);
    caption(canvas, "seconds since 1 January 1970, UTC", (h * 0.04) as u32, w / 2.0, h * 0.6, [0.65, 0.75, 0.95]);
    for bit in 0..32 {
        let on = now >> (31 - bit) & 1 == 1;
        let x = w * 0.1 + bit as f32 * w * 0.8 / 31.0;
        let wave = (time * 3.0 - bit as f32 * 0.3).sin();
        let y = h * 0.76 + wave * h * 0.012;
        if on {
            canvas.glow(x, y, w * 0.022, green, 0.55 + 0.25 * wave);
        }
        canvas.dot(x, y, w * 0.008, if on { green } else { [0.15, 0.2, 0.3] }, 1.0);
    }
}

/// Days, hours and minutes, from a count of seconds.
pub(crate) fn lasted(seconds: u64) -> String {
    format!("{}d {:02}h {:02}m", seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60)
}

pub(crate) fn uptime(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let text = if SAMPLE.get() { "273900.0 0".to_string() } else { every("uptime", 5, || file("/proc/uptime")) };
    let seconds = text.split_whitespace().next().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0) as u64;
    let gone = (seconds % 86_400) as f32 / 86_400.0;
    gauge(canvas, time, "AWAKE SINCE START", gone, &lasted(seconds), "one turn of the ring is a day", [1.0, 0.8, 0.3]);
}

pub(crate) fn roman(mut n: u32) -> String {
    if n == 0 {
        return "N".into();
    }
    let mut out = String::new();
    for (value, letters) in [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while n >= value {
            out.push_str(letters);
            n -= value;
        }
    }
    out
}

pub(crate) fn roman_clock(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let now = Local::now();
    let gold = [0.98, 0.84, 0.52];
    let line = format!("{} : {} : {}", roman(now.hour()), roman(now.minute()), roman(now.second()));
    let big = (w * 0.9 / (line.len() as f32 * 0.62)).min(h * 0.17);
    canvas.glow(w / 2.0, h * 0.36 + big * 0.55, h * 0.4, gold, 0.1 + 0.03 * time.sin());
    caption(canvas, &line, big as u32, w / 2.0, h * 0.36, gold);
    for y in [h * 0.27, h * 0.57] {
        // A rule with a bead at its middle and a gleam running along it.
        canvas.line((w * 0.18, y), (w * 0.82, y), 1.2, gold, 0.45);
        canvas.dot(w / 2.0, y, 6.0, gold, 1.0);
        canvas.glow(w * (0.18 + 0.64 * (time * 0.2 + y / h).fract()), y, h * 0.035, [1.0, 0.95, 0.75], 0.8);
    }
    let date = format!("{}  {}  {}", roman(now.day()), roman(now.month()), roman(now.year().max(0) as u32));
    caption(canvas, &date, (h * 0.06) as u32, w / 2.0, h * 0.66, [0.7, 0.75, 0.9]);
}

pub(crate) fn colour_clock(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let (w, h) = size(canvas);
    let now = Local::now();
    let code = format!("#{:02}{:02}{:02}", now.hour(), now.minute(), now.second());
    let part = |v: u32| v as f32 / 255.0;
    // The figures of the time, read as a colour in base sixteen.
    let digits = |v: u32| part(v / 10 * 16 + v % 10);
    let colour = [digits(now.hour()), digits(now.minute()), digits(now.second())];
    canvas.paint(|_, y| mix(colour.map(|v| v * 1.15), colour.map(|v| v * 0.55), y));
    // Slow bubbles of the same colour, a little lighter.
    for i in 0..18 {
        let r = h * (0.03 + 0.09 * hash(i, 3));
        let x = hash(i, 1) * w + (time * 0.3 + i as f32).sin() * h * 0.04;
        let y = (hash(i, 2) * h - time * (6.0 + 14.0 * hash(i, 4))).rem_euclid(h + r * 2.0) - r;
        canvas.dot(x, y, r, mix(colour, [1.0; 3], 0.35), 0.13);
    }
    caption(canvas, &code, (h * 0.18).min(w * 0.2) as u32, w / 2.0, h * 0.38, [1.0; 3]);
    let seconds = (now.second() as f32 + now.nanosecond() as f32 / 1e9) / 60.0;
    canvas.rect(w * 0.25, h * 0.68, w * 0.5, 4.0, [1.0; 3], 0.25);
    canvas.rect(w * 0.25, h * 0.68, w * 0.5 * seconds, 4.0, [1.0; 3], 0.9);
    canvas.dot(w * (0.25 + 0.5 * seconds), h * 0.68 + 2.0, 8.0, [1.0; 3], 1.0);
}

pub(crate) fn ring_clock(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let now = Local::now();
    let second = (now.second() as f32 + now.nanosecond() as f32 / 1e9) / 60.0;
    let minute = (now.minute() as f32 + second) / 60.0;
    let hour = ((now.hour() % 12) as f32 + minute) / 12.0;
    let shown = arrive(time);
    for (i, (part, colour)) in [(hour, [1.0, 0.4, 0.5]), (minute, [0.4, 0.95, 0.6]), (second, [0.4, 0.7, 1.0])].into_iter().enumerate() {
        ring(canvas, w / 2.0, h / 2.0, h * (0.4 - 0.08 * i as f32), h * 0.022, part * shown, colour);
    }
    caption(canvas, &now.format("%H:%M").to_string(), (h * 0.09) as u32, w / 2.0, h * 0.445, [1.0; 3]);
}

/// Bytes received and sent by every interface but the loop-back one.
pub(crate) fn traffic_of(table: &str) -> (u64, u64) {
    table
        .lines()
        .filter_map(|l| l.split_once(':'))
        .filter(|(name, _)| name.trim() != "lo")
        .map(|(_, rest)| {
            let v: Vec<u64> = rest.split_whitespace().filter_map(|v| v.parse().ok()).collect();
            (v.first().copied().unwrap_or(0), v.get(8).copied().unwrap_or(0))
        })
        .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
}

pub(crate) fn network(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let text = if SAMPLE.get() {
        " eth0: 4200000000 0 0 0 0 0 0 0 310000000".to_string()
    } else {
        every("network", 2, || file("/proc/net/dev"))
    };
    let (got, sent) = traffic_of(&text);
    caption(canvas, "NETWORK SINCE START", (h * 0.065) as u32, w / 2.0, h * 0.08, [0.72, 0.78, 0.95]);
    for (i, (name, bytes, colour, way)) in [("received", got, [0.35, 0.95, 0.65], 1.0), ("sent", sent, [1.0, 0.62, 0.3], -1.0)].into_iter().enumerate() {
        let y = h * (0.26 + 0.34 * i as f32);
        caption(canvas, &format!("{:.2} GB {name}", bytes as f64 / 1e9), (h * 0.075) as u32, w / 2.0, y, colour);
        let lane = y + h * 0.17;
        canvas.line((w * 0.15, lane), (w * 0.85, lane), 1.0, colour, 0.18);
        // Packets with tails, each at its own pace.
        for k in 0..12 {
            let pace = 0.1 + 0.08 * hash(k, i as i32);
            let along = (hash(k, 7 + i as i32) + time * pace * way).rem_euclid(1.0);
            let fade = (along * PI).sin();
            let x = w * (0.15 + 0.7 * along);
            let off = (hash(k, 3) - 0.5) * h * 0.05;
            canvas.line((x - way * w * 0.035, lane + off), (x, lane + off), 1.5, colour, fade * 0.45);
            canvas.glow(x, lane + off, h * 0.025, colour, fade * 0.7);
            canvas.dot(x, lane + off, 3.5, [1.0; 3], fade);
        }
        for end in [0.13, 0.87] {
            canvas.sphere(w * end, lane, h * 0.024, colour, (-1.0, -1.0));
        }
    }
}

pub(crate) fn temperature(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let text = if SAMPLE.get() {
        "48000".to_string()
    } else {
        every("temperature", 3, || {
            let zones = std::fs::read_dir("/sys/class/thermal").into_iter().flatten().flatten();
            // The warmest of the sensors.
            zones.filter_map(|z| file(&z.path().join("temp").to_string_lossy()).trim().parse::<i64>().ok()).max().map_or_else(String::new, |v| v.to_string())
        })
    };
    match text.parse::<f32>() {
        Ok(milli) => {
            let degrees = milli / 1000.0;
            let colour = mix([0.3, 0.7, 1.0], [1.0, 0.3, 0.2], (degrees - 40.0) / 45.0);
            gauge(canvas, time, "TEMPERATURE", degrees / 100.0, &format!("{degrees:.0}\u{b0}C"), "warmest sensor; a full ring is 100", colour);
        }
        Err(_) => gauge(canvas, time, "TEMPERATURE", 0.0, "--", "No sensor to read", [0.5; 3]),
    }
}

#[cfg(test)]
mod more_tests {
    use super::*;

    #[test]
    fn the_new_figures_are_right() {
        assert_eq!((roman(0), roman(14), roman(59), roman(2026)), ("N".into(), "XIV".into(), "LIX".into(), "MMXXVI".into()));
        assert_eq!((days_in_month(2026, 2), days_in_month(2028, 2), days_in_month(2026, 12)), (28, 29, 31));
        assert_eq!(lasted(90_061), "1d 01h 01m");
        let table = "head|x\n    lo: 5 0 0 0 0 0 0 0 5\n  eth0: 100 1 0 0 0 0 0 0 40 1";
        assert_eq!(traffic_of(table), (100, 40));
    }
}
