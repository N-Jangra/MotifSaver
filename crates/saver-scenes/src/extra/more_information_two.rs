//! Ten more scenes that tell you something true, about the inside of this
//! computer and the time on another planet. Nothing here shows a name of a
//! person, an address or a serial number.

use crate::anim::{size, smooth};
use crate::art::{cloud, mix, Backdrop};
use crate::draw::{rainbow, Rgb};
use crate::extra::information::{arrive, every, file, night, SAMPLE};
use crate::extra::more_information::{follow, frame, graph, label, latest, missing, BLUE, DIM, GOLD, GREEN, ORANGE, TITLE};
use crate::{hash, Canvas};
use chrono::Utc;
use std::f32::consts::{PI, TAU};
use std::sync::OnceLock;

const VIOLET: Rgb = [0.75, 0.55, 1.0];
const RED: Rgb = [1.0, 0.35, 0.3];
const WHITE: Rgb = [1.0; 3];

/// The text of a small file, without the space around it.
fn word(folder: &std::path::Path, name: &str) -> String {
    file(&folder.join(name).to_string_lossy()).trim().to_string()
}

/// What is in a folder, in order of name.
fn entries(folder: &str) -> Vec<std::path::PathBuf> {
    let mut found: Vec<_> = std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).collect();
    found.sort();
    found
}

/// The made-up text for a preview picture, or else the real one.
fn sampled(made: &str, name: &'static str, seconds: i64, read: impl FnOnce() -> String) -> String {
    if SAMPLE.get() {
        made.to_string()
    } else {
        every(name, seconds, read)
    }
}

// ---- Processor caches -------------------------------------------------------

/// A size such as `48K` or `12M`, in kilobytes.
pub(crate) fn kilobytes(text: &str) -> Option<u64> {
    let text = text.trim();
    if let Some(n) = text.strip_suffix('K') {
        n.parse().ok()
    } else if let Some(n) = text.strip_suffix('M') {
        n.parse::<u64>().ok()?.checked_mul(1024)
    } else {
        text.parse::<u64>().ok().map(|bytes| bytes / 1024)
    }
}

/// Kilobytes in words, with no needless figures after the point.
pub(crate) fn amount_of(kb: u64) -> String {
    if kb < 1024 {
        return format!("{kb} KB");
    }
    let text = format!("{:.2}", kb as f64 / 1024.0);
    format!("{} MB", text.trim_end_matches('0').trim_end_matches('.'))
}

/// A line for each cache of the first core: level, kind and size.
fn caches() -> String {
    entries("/sys/devices/system/cpu/cpu0/cache")
        .iter()
        .filter(|p| p.join("level").exists())
        .map(|p| format!("{} {} {}\n", word(p, "level"), word(p, "type"), word(p, "size")))
        .collect()
}

pub(crate) fn cache_ladder(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let text = sampled("1 Data 48K\n1 Instruction 32K\n2 Unified 1280K\n3 Unified 12288K", "two-cache", 60, caches);
    let mut found: Vec<(u32, &str, u64)> = text
        .lines()
        .filter_map(|l| {
            let mut v = l.split_whitespace();
            Some((v.next()?.parse().ok()?, v.next()?, kilobytes(v.next()?)?))
        })
        .collect();
    found.sort_by_key(|c| (c.0, c.1 != "Data"));
    found.truncate(6);
    if found.is_empty() {
        return missing(canvas, time, "PROCESSOR CACHES", "this computer does not report them");
    }
    let most = found.iter().map(|c| c.2).max().unwrap_or(1).max(2) as f32;
    let row = h * 0.68 / found.len() as f32;
    for (i, (level, kind, kb)) in found.iter().enumerate() {
        let colour = [GREEN, BLUE, VIOLET, ORANGE][(*level as usize + usize::from(*level > 1 || *kind != "Data")).saturating_sub(1).min(3)];
        // On a scale of doublings, or the small ones could not be seen.
        let part = ((*kb).max(2) as f32 / 2.0).log2() / (most / 2.0).log2().max(1.0);
        // A narrow screen needs longer bars, to hold the words.
        let least = if w < h { 0.66 } else { 0.24 };
        let wide = w * (least + (0.9 - least) * part) * arrive(time - i as f32 * 0.15);
        let tall = (row * 0.74).min(h * 0.14);
        let (left, top) = (w / 2.0 - wide / 2.0, h * 0.16 + i as f32 * row);
        canvas.glow(w / 2.0, top + tall / 2.0, tall * 1.6, colour, 0.18);
        canvas.pill(left, top, wide.max(tall), tall, colour.map(|c| c * 0.2), colour.map(|c| c * 0.45));
        // Data going to and fro, more slowly the further from the core.
        for k in 0..7 {
            let along = (time * 0.6 / *level as f32 + k as f32 / 7.0 + hash(i as i32, k)).fract();
            let x = left + wide * along;
            let y = top + tall * if k % 2 == 0 { 0.13 } else { 0.87 };
            canvas.glow(x, y, tall * 0.25, colour, (along * PI).sin());
        }
        let amount = amount_of(*kb);
        let what = match *kind {
            "Data" => " data",
            "Instruction" => " instructions",
            _ => "",
        };
        label(canvas, &format!("L{level}{what}  {}", amount), (tall * 0.46).min(h * 0.055), w / 2.0, top + tall * 0.26, w * 0.9, WHITE);
    }
    frame(canvas, "PROCESSOR CACHES", "as the first core sees them, nearest at the top");
}

// ---- Fans -------------------------------------------------------------------

/// The turns a minute of every fan that reports them, one a line.
fn fans() -> String {
    let mut out = String::new();
    for chip in entries("/sys/class/hwmon") {
        for i in 1..=8 {
            if let Ok(rpm) = word(&chip, &format!("fan{i}_input")).parse::<u32>() {
                out += &format!("{rpm}\n");
            }
        }
    }
    out
}

pub(crate) fn fan_speed(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let text = sampled("2350\n3120", "two-fans", 2, fans);
    let found: Vec<u32> = text.lines().filter_map(|l| l.parse().ok()).take(6).collect();
    if found.is_empty() {
        return missing(canvas, time, "FANS", "no fan sensor is reported");
    }
    let across = if w >= h { found.len().min(3) } else { 1 + usize::from(found.len() > 3) };
    let lines = found.len().div_ceil(across);
    let (cell_w, cell_h) = (w * 0.94 / across as f32, h * 0.74 / lines as f32);
    for (i, &rpm) in found.iter().enumerate() {
        let x = w / 2.0 + ((i % across) as f32 - (across - 1) as f32 / 2.0) * cell_w;
        let y = h * 0.15 + ((i / across) as f32 + 0.43) * cell_h;
        let r = (cell_w * 0.4).min(cell_h * 0.37);
        let fast = (rpm as f32 / 5000.0).clamp(0.0, 1.0);
        let colour = mix([0.3, 0.75, 1.0], ORANGE, fast);
        canvas.glow(x, y, r * 1.6, colour, 0.12 + 0.2 * fast);
        canvas.dot(x, y, r * 1.08, colour.map(|c| c * 0.55), 1.0);
        canvas.dot(x, y, r * 1.02, [0.04, 0.05, 0.11], 1.0);
        // Slowed far down, so that the eye can follow the blades.
        let turn = if rpm == 0 { 0.0 } else { time * (0.7 + fast * 4.0) + i as f32 };
        for blade in 0..7 {
            let a = turn + blade as f32 / 7.0 * TAU;
            let at = |da: f32, far: f32| (x + (a + da).cos() * r * far, y + (a + da).sin() * r * far);
            canvas.polygon(&[at(0.0, 0.2), at(0.05, 0.62), at(0.16, 0.93), at(0.62, 0.93), at(0.66, 0.6), at(0.7, 0.2)], mix(colour, WHITE, 0.1), 0.72);
        }
        canvas.sphere(x, y, r * 0.23, [0.55, 0.62, 0.8], (-1.0, -1.0));
        // Air drawn off round the rim.
        for k in 0..10 {
            let a = k as f32 / 10.0 * TAU + time * (0.3 + fast * 2.0);
            canvas.dot(x + a.cos() * r * 1.16, y + a.sin() * r * 1.16, 1.2 + fast * 1.5, colour, if rpm == 0 { 0.15 } else { 0.7 });
        }
        let figure = if rpm == 0 { "stopped".to_string() } else { format!("{rpm} rpm") };
        label(canvas, &figure, h * 0.055, x, y + r * 1.24, cell_w * 0.9, WHITE);
    }
    let count = if found.len() == 1 { "one fan reports its speed".to_string() } else { format!("{} fans report their speed", found.len()) };
    frame(canvas, "FANS", &count);
}

// ---- Screen brightness ------------------------------------------------------

fn backlight() -> String {
    entries("/sys/class/backlight")
        .iter()
        .find_map(|p| {
            let (now, most) = (word(p, "brightness"), word(p, "max_brightness"));
            (!now.is_empty() && !most.is_empty()).then(|| format!("{now} {most}"))
        })
        .unwrap_or_default()
}

/// The brightness from 0 to 1, from "now most".
pub(crate) fn brightness_of(text: &str) -> Option<f32> {
    let (now, most) = text.split_once(' ')?;
    let (now, most) = (now.parse::<f32>().ok()?, most.parse::<f32>().ok()?);
    (most > 0.0).then(|| (now / most).clamp(0.0, 1.0))
}

pub(crate) fn screen_brightness(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let Some(part) = brightness_of(&sampled("68 100", "two-light", 2, backlight)) else {
        return missing(canvas, time, "SCREEN BRIGHTNESS", "no backlight can be adjusted here");
    };
    let shown = part * arrive(time);
    let (x, y, r) = (w / 2.0, h * 0.45, (h * 0.15).min(w * 0.2));
    canvas.glow(x, y, r * (2.0 + shown), GOLD, 0.15 + 0.4 * shown + 0.03 * (time * 1.5).sin());
    // Rays that reach further the brighter it is.
    for i in 0..32 {
        let a = i as f32 / 32.0 * TAU + time * 0.12;
        let long = r * (1.3 + (0.15 + 0.65 * shown) * (0.75 + 0.25 * (time * 2.0 + i as f32 * 2.4).sin()));
        canvas.line((x + a.cos() * r * 1.2, y + a.sin() * r * 1.2), (x + a.cos() * long, y + a.sin() * long), 1.2, GOLD, 0.25 + 0.6 * shown);
    }
    canvas.dot(x, y, r * 1.05, GOLD, 1.0);
    canvas.dot(x, y, r, mix([0.16, 0.13, 0.2], [1.0, 0.93, 0.7], shown), 1.0);
    let ink = if shown > 0.5 { [0.15, 0.1, 0.05] } else { WHITE };
    label(canvas, &format!("{:.0}%", part * 100.0), r * 0.55, x, y - r * 0.33, r * 1.7, ink);
    let (left, long, top) = (w * 0.2, w * 0.6, h * 0.81);
    canvas.pill(left, top, long, h * 0.03, DIM, DIM);
    canvas.pill(left, top, (long * shown).max(h * 0.03), h * 0.03, GOLD.map(|c| c * 0.4), GOLD);
    frame(canvas, "SCREEN BRIGHTNESS", "the backlight, as a share of its most");
}

// ---- Processor rest ---------------------------------------------------------

/// The names of the idle states, and the microseconds spent in each by all
/// cores together. The last count is the number of cores.
fn idle_states() -> (Vec<String>, Vec<u64>) {
    let (mut names, mut spent, mut cores) = (Vec::new(), Vec::new(), 0u64);
    for i in 0..1024 {
        let core = std::path::PathBuf::from(format!("/sys/devices/system/cpu/cpu{i}"));
        if !core.exists() {
            break;
        }
        let mut any = false;
        for s in 0..12 {
            let state = core.join(format!("cpuidle/state{s}"));
            let Ok(us) = word(&state, "time").parse::<u64>() else { break };
            if s == names.len() {
                names.push(word(&state, "name"));
                spent.push(0);
            }
            spent[s] += us;
            any = true;
        }
        cores += u64::from(any);
    }
    spent.push(cores);
    (names, spent)
}

/// The share of the time in each state between two readings, the time awake
/// put first.
pub(crate) fn idle_shares(before: &[u64], after: &[u64], seconds: f32) -> Vec<f32> {
    let Some((&cores, states)) = after.split_last() else { return Vec::new() };
    let room = seconds.max(0.001) * 1e6 * cores.max(1) as f32;
    let mut shares: Vec<f32> = states.iter().zip(before).map(|(a, b)| a.saturating_sub(*b) as f32 / room).collect();
    let asleep: f32 = shares.iter().sum();
    // The counts are not taken at quite one moment.
    if asleep > 1.0 {
        shares.iter_mut().for_each(|s| *s /= asleep);
    }
    shares.insert(0, (1.0 - asleep).max(0.0));
    shares
}

pub(crate) fn core_sleep(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let (names, rows, part) = if SAMPLE.get() {
        let names = ["POLL", "C1", "C1E", "C6", "C8"].map(String::from).to_vec();
        (names, vec![vec![0.18, 0.01, 0.09, 0.14, 0.23, 0.35]; 2], 1.0)
    } else {
        let names: String = every("two-idle-names", 60, || idle_states().0.join("\n"));
        let (rows, part) = follow("two-idle", || idle_states().1, idle_shares);
        (names.lines().map(String::from).collect(), rows, part)
    };
    if names.is_empty() {
        return missing(canvas, time, "PROCESSOR REST", "this computer does not report idle states");
    }
    if rows.is_empty() {
        return missing(canvas, time, "PROCESSOR REST", "taking the first reading");
    }
    let n = (names.len() + 1).min(9);
    let row = h * 0.68 / n as f32;
    for i in 0..n {
        let value = latest(&rows, i, part).clamp(0.0, 1.0);
        let colour = if i == 0 { ORANGE } else { mix([0.35, 0.85, 0.95], [0.6, 0.4, 1.0], (i - 1) as f32 / (n - 2).max(1) as f32) };
        let name = if i == 0 { "awake" } else { &names[i - 1] };
        let y = h * 0.16 + i as f32 * row;
        let tall = (row * 0.6).min(h * 0.08);
        let (left, long) = (w * 0.25, w * 0.55);
        label(canvas, name, tall * 0.75, w * 0.135, y + tall * 0.12, w * 0.2, colour);
        canvas.pill(left, y, long, tall, DIM, DIM);
        let done = (long * value * arrive(time - i as f32 * 0.08)).max(tall);
        if value > 0.0005 {
            canvas.pill(left, y, done, tall, colour.map(|c| c * 0.45), colour);
            // A slow breath at the tip, slower the deeper the sleep.
            canvas.glow(left + done - tall / 2.0, y + tall / 2.0, tall, colour, 0.45 + 0.35 * (time * 4.0 / (1.0 + i as f32 * 0.6)).sin());
        }
        label(canvas, &format!("{:.0}%", value * 100.0), tall * 0.75, w * 0.875, y + tall * 0.12, w * 0.13, WHITE);
    }
    frame(canvas, "PROCESSOR REST", "where the cores spent the last second, deeper sleep lower");
}

// ---- The battery ------------------------------------------------------------

/// The folder of the computer's own battery, not that of a mouse or keyboard.
fn own_battery() -> Option<std::path::PathBuf> {
    entries("/sys/class/power_supply").into_iter().find(|p| word(p, "type") == "Battery" && word(p, "scope") != "Device")
}

/// "full design cycles", in watt-hours where the battery counts energy and in
/// ampere-hours where it counts charge, with the unit last.
fn battery_wear() -> String {
    let Some(p) = own_battery() else { return String::new() };
    for (kind, unit) in [("energy", "Wh"), ("charge", "Ah")] {
        let get = |what: &str| word(&p, &format!("{kind}_{what}")).parse::<f64>().ok();
        if let (Some(full), Some(design)) = (get("full"), get("full_design")) {
            let cycles = word(&p, "cycle_count").parse::<u32>().unwrap_or(0);
            return format!("{} {} {cycles} {unit}", full / 1e6, design / 1e6);
        }
    }
    "unknown".to_string()
}

pub(crate) fn battery_health(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let text = sampled("49.2 56.0 214 Wh", "two-wear", 60, battery_wear);
    let v: Vec<&str> = text.split_whitespace().collect();
    let figures = (|| Some((v.first()?.parse::<f32>().ok()?, v.get(1)?.parse::<f32>().ok()?, v.get(2)?.parse::<u32>().ok()?, *v.get(3)?)))();
    let Some((full, design, cycles, unit)) = figures.filter(|f| f.1 > 0.0) else {
        let why = if text.is_empty() { "no battery in this computer" } else { "the battery does not report its wear" };
        return missing(canvas, time, "BATTERY HEALTH", why);
    };
    let health = (full / design).max(0.0);
    let colour = mix(RED, GREEN, (health - 0.4) / 0.45);
    let (x, tall) = (w / 2.0, h * 0.5);
    let wide = (h * 0.34).min(w * 0.5);
    let (left, top) = (x - wide / 2.0, h * 0.2);
    canvas.glow(x, top + tall / 2.0, tall * 0.8, colour, 0.16 + 0.04 * (time * 1.4).sin());
    canvas.rect(x - wide * 0.18, top - h * 0.03, wide * 0.36, h * 0.03, [0.55, 0.62, 0.8], 1.0);
    canvas.rect(left - 4.0, top - 4.0, wide + 8.0, tall + 8.0, [0.55, 0.62, 0.8], 1.0);
    canvas.rect(left, top, wide, tall, [0.05, 0.06, 0.13], 1.0);
    // Filled to what it can still hold; the dark above is what age has taken.
    let level = top + tall * (1.0 - health.min(1.0) * arrive(time));
    for px in 0..wide as i32 {
        let surface = (level + (px as f32 / wide * 7.0 + time * 1.8).sin() * h * 0.008).max(top);
        canvas.rect(left + px as f32, surface, 1.0, top + tall - surface, mix(colour.map(|c| c * 0.3), colour.map(|c| c * 0.65), px as f32 / wide), 1.0);
    }
    for i in 0..12 {
        let rise = (time * (0.07 + 0.07 * hash(i, 2)) + hash(i, 3)).fract();
        let by = top + tall - rise * tall;
        if by > level + h * 0.02 {
            canvas.dot(left + wide * (0.1 + 0.8 * hash(i, 1)), by, 1.0 + 2.0 * hash(i, 4), WHITE, 0.3);
        }
    }
    label(canvas, &format!("{:.0}%", health * 100.0), wide * 0.3, x, top + tall * 0.4, wide * 0.9, WHITE);
    label(canvas, &format!("holds {full:.1} of {design:.1} {unit} when new"), h * 0.045, x, h * 0.76, w * 0.94, colour);
    if cycles > 0 {
        label(canvas, &format!("{cycles} charge cycles"), h * 0.042, x, h * 0.835, w * 0.94, TITLE);
    }
    frame(canvas, "BATTERY HEALTH", "what a full charge holds now, against the design");
}

/// Microwatts now, and 1, 2 or 0 for charging, discharging or neither.
pub(crate) fn power_of(watts: &str, amps: &str, volts: &str, status: &str) -> Option<[u64; 2]> {
    let get = |s: &str| s.parse::<i64>().ok().map(i64::unsigned_abs);
    let micro = get(watts).or_else(|| Some((get(amps)? as u128 * get(volts)? as u128 / 1_000_000) as u64))?;
    let way = match status {
        "Charging" => 1,
        "Discharging" => 2,
        _ => 0,
    };
    Some([micro, way])
}

fn power_now() -> Vec<u64> {
    own_battery()
        .and_then(|p| power_of(&word(&p, "power_now"), &word(&p, "current_now"), &word(&p, "voltage_now"), &word(&p, "status")))
        .map_or_else(Vec::new, |v| v.to_vec())
}

pub(crate) fn power_draw(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let (rows, part, now) = if SAMPLE.get() {
        let rows: Vec<Vec<f32>> = (0..60).map(|i| vec![12.0 + 9.0 * crate::art::noise(i as f32 * 0.22, 2.0), 2.0]).collect();
        (rows, 1.0, vec![12_000_000, 2])
    } else {
        let now = every("two-power-there", 5, || power_now().iter().map(|v| format!("{v} ")).collect());
        let (rows, part) = follow("two-power", power_now, |_, b, _| vec![b[0] as f32 / 1e6, b[1] as f32]);
        (rows, part, now.split_whitespace().filter_map(|v| v.parse::<u64>().ok()).collect())
    };
    if now.len() < 2 {
        return missing(canvas, time, "POWER", "no battery reports its power here");
    }
    let watts = if rows.is_empty() { now[0] as f32 / 1e6 } else { latest(&rows, 0, part) };
    let way = rows.last().and_then(|r| r.get(1)).map_or(now[1] as f32, |v| *v) as u32;
    let (colour, words) = match way {
        1 => (GREEN, "flowing into the battery"),
        2 => (ORANGE, "drawn from the battery"),
        _ => (BLUE, "the battery is resting"),
    };
    canvas.glow(w / 2.0, h * 0.25, h * 0.25, colour, 0.2 + 0.05 * (time * 2.0).sin());
    label(canvas, &format!("{watts:.1} W"), h * 0.16, w / 2.0, h * 0.14, w * 0.9, WHITE);
    label(canvas, words, h * 0.045, w / 2.0, h * 0.33, w * 0.92, colour);
    let top = rows.iter().filter_map(|r| r.first()).copied().fold(5.0, f32::max) * 1.15;
    graph(canvas, &rows, 0, part, top, (w * 0.08, h * 0.76, w * 0.84, h * 0.3), colour);
    // Charge running along a wire, the way it is going.
    let lane = h * 0.83;
    canvas.line((w * 0.15, lane), (w * 0.85, lane), 1.0, colour, 0.25);
    let pace = if way == 0 { 0.03 } else { 0.08 + (watts / 100.0).clamp(0.0, 0.4) };
    for k in 0..14 {
        let along = (k as f32 / 14.0 + time * pace * if way == 2 { -1.0 } else { 1.0 }).rem_euclid(1.0);
        canvas.glow(w * (0.15 + 0.7 * along), lane, h * 0.022, colour, (along * PI).sin());
    }
    frame(canvas, "POWER", "over the last minute");
}

// ---- Threads ----------------------------------------------------------------

/// Threads ready to run and threads in all, from `/proc/loadavg`.
pub(crate) fn threads_of(loadavg: &str) -> Option<(u32, u32)> {
    let (running, all) = loadavg.split_whitespace().nth(3)?.split_once('/')?;
    Some((running.parse().ok()?, all.parse().ok()?))
}

/// The number of processes: the folders of `/proc` named by a number.
fn processes() -> String {
    let n = std::fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_name().to_str().is_some_and(|n| n.bytes().all(|b| b.is_ascii_digit())))
        .count();
    n.to_string()
}

pub(crate) fn task_swarm(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let Some((running, all)) = threads_of(&sampled("0.80 0.60 0.50 3/1874 4242", "two-threads", 2, || file("/proc/loadavg"))) else {
        return missing(canvas, time, "TASKS", "/proc/loadavg cannot be read");
    };
    let programs: u32 = sampled("412", "two-processes", 5, processes).parse().unwrap_or(0);
    // One spark for every thread, or for every few where there are very many.
    let each = all.div_ceil(700).max(1);
    let sparks = (all / each) as i32;
    let busy = running.min(sparks as u32) as i32;
    let (cx, cy) = (w / 2.0, h * 0.47);
    let (rx, ry) = (w * 0.45, h * 0.32);
    canvas.glow(cx, cy, h * 0.3, VIOLET, 0.14);
    for i in 0..sparks {
        // Spread evenly over an oval, each turning about the middle.
        let far = 0.3 + 0.7 * ((i as f32 + 0.5) / sparks as f32).sqrt();
        let a = i as f32 * 2.399_963 + time * (0.05 + 0.08 * (1.0 - far)) + 0.06 * (time + hash(i, 1) * TAU).sin();
        let grow = smooth(time * 1.4 - far);
        let (x, y) = (cx + a.cos() * rx * far * grow, cy + a.sin() * ry * far * grow);
        let colour = mix([0.35, 0.75, 1.0], VIOLET, hash(i, 2));
        canvas.dot(x, y, 1.0 + 1.2 * hash(i, 3), colour, 0.35 + 0.35 * (time * 1.5 + hash(i, 4) * TAU).sin().abs());
    }
    // Those waiting for a processor, or on one.
    for k in 0..busy.min(64) {
        let a = k as f32 * 2.399_963 - time * 0.7;
        let far = 0.55 + 0.4 * hash(k, 9);
        let (x, y) = (cx + a.cos() * rx * far, cy + a.sin() * ry * far);
        canvas.glow(x, y, h * 0.045, GOLD, 0.8);
        canvas.dot(x, y, 3.0, WHITE, 1.0);
    }
    // A dark patch behind the figure.
    canvas.ellipse(cx, cy, h * 0.24, h * 0.13, [0.02, 0.02, 0.07], 0.75);
    label(canvas, &all.to_string(), h * 0.13, cx, cy - h * 0.085, w * 0.8, WHITE);
    label(canvas, "threads", h * 0.045, cx, cy + h * 0.05, w * 0.5, VIOLET);
    let line = if programs > 0 { format!("{programs} processes, {running} ready to run now") } else { format!("{running} ready to run now") };
    label(canvas, &line, h * 0.045, cx, h * 0.83, w * 0.94, GOLD);
    let note = if each == 1 { "one spark is one thread".to_string() } else { format!("one spark is {each} threads") };
    frame(canvas, "TASKS", &note);
}

// ---- Kernel modules ---------------------------------------------------------

/// The name and size in bytes of each loaded module, the largest first.
pub(crate) fn modules_of(table: &str) -> Vec<(&str, u64)> {
    let mut found: Vec<(&str, u64)> = table
        .lines()
        .filter_map(|l| {
            let mut v = l.split_whitespace();
            Some((v.next()?, v.next()?.parse().ok()?))
        })
        .collect();
    found.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    found
}

/// Splits a rectangle between `sizes`, largest first, each given its share.
pub(crate) fn treemap(sizes: &[f32], [x, y, w, h]: [f32; 4], out: &mut Vec<[f32; 4]>) {
    if sizes.len() < 2 {
        out.extend(sizes.first().map(|_| [x, y, w, h]));
        return;
    }
    let total: f32 = sizes.iter().sum();
    let (mut first, mut n) = (sizes[0], 1);
    while n < sizes.len() - 1 && first + sizes[n] / 2.0 < total / 2.0 {
        first += sizes[n];
        n += 1;
    }
    let part = first / total.max(1e-6);
    let (a, b) = if w >= h {
        ([x, y, w * part, h], [x + w * part, y, w * (1.0 - part), h])
    } else {
        ([x, y, w, h * part], [x, y + h * part, w, h * (1.0 - part)])
    };
    treemap(&sizes[..n], a, out);
    treemap(&sizes[n..], b, out);
}

pub(crate) fn kernel_modules(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let made = "nvidia 56000000\ni915 4300000\nxe 3100000\nbtrfs 2100000\nkvm 1400000\ncfg80211 1300000\nbluetooth 1000000\nmac80211 1750000\ndrm 760000\nxfs 2400000\niwlmvm 870000\nsnd_hda_codec 210000\nusbcore 380000\nnf_tables 370000\nthunderbolt 500000\nvideodev 360000\nsnd_pcm 190000\nip_tables 40000\ni2c_hid 45000\nwmi 30000\nfuse 200000\nsparse_keymap 12000";
    let text = sampled(made, "two-modules", 30, || file("/proc/modules"));
    let found = modules_of(&text);
    if found.is_empty() {
        let why = if std::path::Path::new("/proc/modules").exists() { "no modules are loaded" } else { "/proc/modules cannot be read" };
        return missing(canvas, time, "KERNEL MODULES", why);
    }
    let total: u64 = found.iter().map(|m| m.1).sum();
    // The largest each get a tile; the many small ones share the last.
    let shown = found.len().min(28);
    let rest: u64 = found.iter().skip(shown).map(|m| m.1).sum();
    let mut tiles: Vec<(String, u64)> = found.iter().take(shown).map(|m| (m.0.to_string(), m.1)).collect();
    if rest > 0 {
        tiles.push((format!("{} more", found.len() - shown), rest));
    }
    tiles.sort_by_key(|t| std::cmp::Reverse(t.1));
    // One huge driver must not crush the rest, so areas go by the square root.
    let sizes: Vec<f32> = tiles.iter().map(|t| (t.1.max(1) as f32).sqrt()).collect();
    let mut places = Vec::new();
    treemap(&sizes, [w * 0.04, h * 0.14, w * 0.92, h * 0.75], &mut places);
    let sweep = (time * 0.16).fract() * 1.5 - 0.25;
    for (i, ((name, bytes), [x, y, wide, tall])) in tiles.iter().zip(places).enumerate() {
        let grow = arrive(time - i as f32 * 0.04);
        let (gw, gh) = ((wide - 3.0).max(1.0) * grow, (tall - 3.0).max(1.0) * grow);
        let (cx, cy) = (x + wide / 2.0, y + tall / 2.0);
        let shine = (1.0 - (cx / w - sweep).abs() * 7.0).max(0.0);
        let colour = rainbow(0.5 + 0.35 * hash(i as i32, 8));
        canvas.rect(cx - gw / 2.0, cy - gh / 2.0, gw, gh, mix(colour.map(|c| c * 0.32), colour, shine * 0.4), 1.0);
        canvas.rect(cx - gw / 2.0, cy - gh / 2.0, gw, 2.0, colour, 0.9);
        let letter = (wide * 0.9 / (name.len().max(5) as f32 * 0.62)).min(tall * 0.34).min(h * 0.05);
        if letter >= h * 0.024 && grow > 0.9 {
            // The size is left out where it would be too small to read.
            let both = letter * 0.75 >= h * 0.022;
            label(canvas, name, letter, cx, cy - letter * if both { 0.9 } else { 0.5 }, wide * 0.92, WHITE);
            if both {
                label(canvas, &format!("{:.1} MB", *bytes as f64 / 1e6), letter * 0.75, cx, cy + letter * 0.25, wide * 0.92, TITLE);
            }
        }
    }
    let note = format!("{} loaded, {:.0} MB; bigger tiles are bigger drivers", found.len(), total as f64 / 1e6);
    frame(canvas, "KERNEL MODULES", &note);
}

// ---- USB --------------------------------------------------------------------

/// The speed, in megabits a second, of each USB device that is not a hub.
/// No names or numbers that could tell one computer from another are read.
fn usb_speeds() -> String {
    entries("/sys/bus/usb/devices")
        .iter()
        .filter(|p| p.join("speed").exists() && word(p, "bDeviceClass") != "09")
        .map(|p| format!("{}\n", word(p, "speed")))
        .collect()
}

/// How many devices run at low or full speed, high speed and faster.
pub(crate) fn usb_kinds(speeds: &str) -> [usize; 3] {
    speeds.lines().filter_map(|l| l.trim().parse::<f32>().ok()).fold([0; 3], |mut n, s| {
        n[if s < 100.0 { 0 } else if s < 1000.0 { 1 } else { 2 }] += 1;
        n
    })
}

pub(crate) fn usb_devices(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    if !SAMPLE.get() && !std::path::Path::new("/sys/bus/usb/devices").exists() {
        return missing(canvas, time, "USB DEVICES", "no USB is reported here");
    }
    let kinds = usb_kinds(&sampled("12\n12\n480\n480\n5000\n1.5", "two-usb", 3, usb_speeds));
    let all: usize = kinds.iter().sum();
    for (i, (name, colour)) in [("up to 12 Mb/s", GREEN), ("480 Mb/s", BLUE), ("5 Gb/s and faster", VIOLET)].into_iter().enumerate() {
        let y = h * (0.24 + 0.23 * i as f32);
        let (from, to) = (w * 0.1, w * 0.9);
        let n = kinds[i];
        label(canvas, &format!("{n} at {name}"), h * 0.045, w / 2.0, y - h * 0.085, w * 0.9, colour);
        canvas.line((from, y), (to, y), 1.5, colour, if n > 0 { 0.5 } else { 0.15 });
        canvas.sphere(from, y, h * 0.028, colour, (-1.0, -1.0));
        // Data runs quicker on the quicker buses.
        if n > 0 {
            for k in 0..6 {
                let along = (time * [0.12, 0.3, 0.65][i] + k as f32 / 6.0).fract();
                canvas.glow(from + (to - from) * along, y, h * 0.022, colour, (along * PI).sin());
            }
        }
        // A plug for each device on this bus.
        let show = n.min(12);
        let slot = (w * 0.66 / show.max(1) as f32).min(h * 0.14);
        for k in 0..show {
            let x = w / 2.0 + (k as f32 - (show - 1) as f32 / 2.0) * slot;
            let bob = (time * 1.6 + k as f32 + i as f32 * 2.0).sin() * h * 0.006;
            let side = (slot * 0.55).min(h * 0.07) * arrive(time - k as f32 * 0.1);
            canvas.glow(x, y + bob, side, colour, 0.45);
            canvas.rect(x - side / 2.0, y + bob - side * 0.35, side, side * 0.7, colour, 1.0);
            canvas.rect(x - side * 0.34, y + bob + side * 0.35, side * 0.68, side * 0.4, [0.7, 0.75, 0.88], 1.0);
            canvas.rect(x - side * 0.3, y + bob - side * 0.12, side * 0.6, side * 0.18, [0.04, 0.05, 0.12], 1.0);
        }
    }
    let note = match all {
        0 => "nothing is plugged in".to_string(),
        1 => "one device, built-in ones counted, hubs not".to_string(),
        n => format!("{n} devices, built-in ones counted, hubs not"),
    };
    frame(canvas, "USB DEVICES", &note);
}

// ---- Mars -------------------------------------------------------------------

/// How dark the ground of Mars is at a place, both angles in radians. Worked
/// out once into a map, as doing it for every point each frame is too slow.
fn ground(lon: f32, lat: f32) -> f32 {
    const WIDE: usize = 256;
    const TALL: usize = 128;
    static MAP: OnceLock<Vec<f32>> = OnceLock::new();
    let map = MAP.get_or_init(|| {
        (0..WIDE * TALL)
            .map(|i| {
                // Sampled round a circle, so that the map joins up with itself.
                let round = (i % WIDE) as f32 / WIDE as f32 * TAU;
                let up = (i / WIDE) as f32 / TALL as f32 * PI;
                cloud(round.cos() * 2.4 + up * 1.7 + 3.0, round.sin() * 2.4 + up * 2.3 + 5.0)
            })
            .collect()
    });
    let x = ((lon / TAU).rem_euclid(1.0) * WIDE as f32) as usize % WIDE;
    let y = (((lat / PI + 0.5) * TALL as f32) as usize).min(TALL - 1);
    map[y * WIDE + x]
}

/// The Mars sol date: days of Mars counted as NASA's Mars24 counts them.
pub(crate) fn mars_sol(unix: f64) -> f64 {
    // Terrestrial time runs 69 seconds ahead of the clock.
    let julian = (unix + 69.184) / 86_400.0 + 2_440_587.5;
    (julian - 2_405_522.002_877_9) / 1.027_491_251_7
}

pub(crate) fn mars_clock(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    for i in 0..90 {
        canvas.dot(hash(i, 11) * w, hash(i, 12) * h, 0.9, [0.85, 0.9, 1.0], 0.4 + 0.35 * (time * 1.7 + i as f32).sin());
    }
    let sol = mars_sol(Utc::now().timestamp_millis() as f64 / 1000.0);
    let seconds = ((sol.rem_euclid(1.0) * 86_400.0) as u32).min(86_399);
    let wide = w > h * 1.25;
    let r = if wide { (h * 0.25).min(w * 0.2) } else { (h * 0.17).min(w * 0.4) };
    let (x, y) = if wide { (w * 0.28, h * 0.51) } else { (w / 2.0, h * 0.31) };
    canvas.glow(x, y, r * 1.3, [1.0, 0.45, 0.25], 0.28);
    let spin = time * 0.12;
    canvas.sphere_with(x, y, r, (-0.7, -0.5), |u, v| {
        // Wrapped round a turning globe.
        let lat = v.clamp(-1.0, 1.0).asin();
        let lon = (u / lat.cos().max(0.05)).clamp(-1.0, 1.0).asin() + spin;
        let dark = ground(lon, lat);
        let rust = mix([0.86, 0.45, 0.24], [0.45, 0.2, 0.15], (dark - 0.4) * 3.0);
        // Ice at the two poles.
        mix(rust, [0.95, 0.93, 0.9], (v.abs() - 0.86 + 0.08 * dark) * 14.0)
    });
    let (tx, room, ty) = if wide { (w * 0.7, w * 0.52, h * 0.3) } else { (w / 2.0, w * 0.92, h * 0.52) };
    let figure = format!("{:02}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60);
    label(canvas, &figure, h * 0.14, tx, ty, room, WHITE);
    label(canvas, "at the Martian prime meridian", h * 0.038, tx, ty + h * 0.16, room, ORANGE);
    label(canvas, &format!("sol {:.0}", sol.floor()), h * 0.07, tx, ty + h * 0.24, room, GOLD);
    let (left, long, top) = (tx - room * 0.4, room * 0.8, ty + h * 0.35);
    canvas.pill(left, top, long, h * 0.022, DIM, DIM);
    canvas.pill(left, top, (long * seconds as f32 / 86_400.0).max(h * 0.022), h * 0.022, [0.4, 0.15, 0.1], ORANGE);
    frame(canvas, "TIME ON MARS", "a day there lasts 24 h 39 min 35 s");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_figures_are_right() {
        assert_eq!((kilobytes("48K"), kilobytes("12M"), kilobytes("x")), (Some(48), Some(12_288), None));
        assert_eq!((amount_of(48), amount_of(1280), amount_of(12_288)), ("48 KB".into(), "1.25 MB".into(), "12 MB".into()));
        assert_eq!((brightness_of("50 200"), brightness_of("1 0"), brightness_of("")), (Some(0.25), None, None));
        assert_eq!(idle_shares(&[0, 0, 2], &[500_000, 1_000_000, 2], 1.0), [0.25, 0.25, 0.5]);
        assert_eq!(idle_shares(&[0, 1], &[3_000_000, 1], 1.0), [0.0, 1.0]);
        assert_eq!(power_of("", "-2000000", "12000000", "Discharging"), Some([24_000_000, 2]));
        assert_eq!(power_of("", "", "", "Full"), None);
        assert_eq!(threads_of("0.1 0.2 0.3 2/900 77"), Some((2, 900)));
        assert_eq!(modules_of("a 5 0 - Live\nb 9 1 a, Live"), [("b", 9), ("a", 5)]);
        let mut places = Vec::new();
        treemap(&[2.0, 1.0, 1.0], [0.0, 0.0, 4.0, 2.0], &mut places);
        assert_eq!(places, [[0.0, 0.0, 2.0, 2.0], [2.0, 0.0, 1.0, 2.0], [3.0, 0.0, 1.0, 2.0]]);
        assert_eq!(usb_kinds("1.5\n12\n480\n5000\n20000\n"), [2, 1, 2]);
        // Mars24 gives sol 44795.9998 at midnight UTC on 6 January 2000.
        assert!((mars_sol(947_116_800.0) - 44_795.999_8).abs() < 0.001);
    }
}
