//! Words: a message of your own, and what this computer is.

use crate::config::Config;
use crate::art::mix;
use crate::draw::{font, rainbow, text, Mask};
use crate::{pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;
use chrono::{Datelike, Local, NaiveDate, Timelike};

/// Lines of words, drifting slowly so that no pixel stays lit for long.
fn drift(time: f32, canvas: &mut Canvas, lines: &[Mask], first: [f32; 3]) {
    let wide = lines.iter().map(|m| m.width).max().unwrap_or(0);
    let tall: usize = lines.iter().map(|m| m.height).sum();
    let room = |used: usize, space: u32| (space as f32 - used as f32).max(0.0);
    let left = room(wide, canvas.width) * (0.5 + 0.45 * (time * 0.19).sin());
    let mut top = (room(tall, canvas.height) * (0.5 + 0.45 * (time * 0.27).sin())) as i32;
    canvas.clear([0.0; 3]);
    for (i, line) in lines.iter().enumerate() {
        let colour = if i == 0 { first } else { [0.62, 0.68, 0.78] };
        canvas.stamp(line, left as i32 + (wide - line.width) as i32 / 2, top, colour);
        top += line.height as i32;
    }
}

/// Lines as large as asked for, or as large as the screen allows.
fn lay_out(canvas: &Canvas, lines: &[(&str, f32)]) -> Vec<Mask> {
    let Some(font) = font() else { return Vec::new() };
    lines
        .iter()
        .map(|&(line, size)| {
            let mask = text(font, line, size);
            let limit = canvas.width as f32 * 0.9;
            if mask.width as f32 > limit {
                text(font, line, size * limit / mask.width as f32)
            } else {
                mask
            }
        })
        .collect()
}

/// Your own words. A `|` starts a new line.
#[derive(Default)]
pub struct Message {
    words: String,
    lines: Vec<Mask>,
}

impl Scene for Message {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn configure(&mut self, config: &Config) {
        self.words = config.message.clone();
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        let words = if self.words.trim().is_empty() { "Back soon" } else { &self.words };
        let lines: Vec<_> = words.split('|').take(5).enumerate()
            .map(|(i, line)| (line.trim(), if i == 0 { 96.0 } else { 48.0 }))
            .collect();
        self.lines = lay_out(canvas, &lines);
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        drift(time, canvas, &self.lines, rainbow(time * 0.02 + 0.55));
    }
}

/// What the system scene can show, as (setting, what it is called).
pub const FIELDS: &[(&str, &str)] = &[
    ("model", "Laptop model"),
    ("os", "Linux distribution"),
    ("kernel", "Kernel"),
    ("processor", "Processor"),
    ("graphics", "Graphics"),
    ("memory", "Memory"),
    ("battery", "Battery"),
    ("host", "Computer name"),
    ("user", "User name"),
    ("date", "Date and time"),
    ("uptime", "Uptime"),
];

/// Facts about this computer: whichever are chosen.
#[derive(Default)]
pub struct System {
    chosen: Vec<String>,
    facts: Vec<String>,
    lines: Vec<Mask>,
    minute: u64,
}

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_default().trim().into()
}

/// The value of `key` in a file of `key: value` or `KEY="value"` lines.
fn field(text: &str, key: &str) -> Option<String> {
    let line = text.lines().find(|line| line.starts_with(key))?;
    let value = line[key.len()..].trim_start_matches([' ', '\t', ':', '=']);
    Some(value.trim_matches('"').trim().into())
}

fn model() -> String {
    let dmi = |name: &str| read(&format!("/sys/class/dmi/id/{name}"));
    let vendor = dmi("sys_vendor");
    // Some makers keep the name people know in the version.
    let version = dmi("product_version");
    let name = if vendor.eq_ignore_ascii_case("lenovo") && !version.is_empty() {
        version
    } else {
        dmi("product_name")
    };
    let both = if name.to_lowercase().starts_with(&vendor.to_lowercase()) {
        name
    } else {
        format!("{vendor} {name}")
    };
    match both.trim() {
        "" => "This computer".into(),
        known => known.into(),
    }
}

/// The NVIDIA driver names its cards; others are named by their driver.
fn graphics() -> String {
    let named: Vec<String> = std::fs::read_dir("/proc/driver/nvidia/gpus")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|gpu| field(&read(&gpu.path().join("information").display().to_string()), "Model"))
        .collect();
    if !named.is_empty() {
        return named.join(", ");
    }
    let driver = field(&read("/sys/class/drm/card0/device/uevent"), "DRIVER")
        .or_else(|| field(&read("/sys/class/drm/card1/device/uevent"), "DRIVER"));
    driver.map(|d| format!("Graphics driver {d}")).unwrap_or_default()
}

fn battery() -> String {
    let supply = |name: &str| read(&format!("/sys/class/power_supply/{name}"));
    ["BAT0", "BAT1"]
        .iter()
        .find_map(|bat| {
            let level = supply(&format!("{bat}/capacity"));
            let state = supply(&format!("{bat}/status")).to_lowercase();
            (!level.is_empty()).then(|| format!("Battery {level}%, {state}"))
        })
        .unwrap_or_default()
}

/// One line of the system scene; empty if this computer does not say.
fn fact(name: &str) -> String {
    match name {
        "model" => model(),
        "os" => field(&read("/etc/os-release"), "PRETTY_NAME").unwrap_or_else(|| "Linux".into()),
        "kernel" => format!(
            "{} {} {}",
            read("/proc/sys/kernel/ostype"),
            read("/proc/sys/kernel/osrelease"),
            std::env::consts::ARCH
        ),
        "processor" => field(&read("/proc/cpuinfo"), "model name").unwrap_or_default(),
        "graphics" => graphics(),
        "memory" => field(&read("/proc/meminfo"), "MemTotal")
            .and_then(|kb| kb.split(' ').next()?.parse::<f32>().ok())
            .map(|kb| format!("{:.0} GB memory", kb / 1_048_576.0))
            .unwrap_or_default(),
        "battery" => battery(),
        "host" => read("/proc/sys/kernel/hostname"),
        "user" => std::env::var("USER").unwrap_or_default(),
        "date" => Local::now().format("%A, %-d %B, %H:%M").to_string(),
        "uptime" => {
            let up = read("/proc/uptime");
            up.split('.').next().and_then(|s| s.parse().ok()).map(uptime).unwrap_or_default()
        }
        _ => String::new(),
    }
}

fn uptime(seconds: u64) -> String {
    let (days, hours, minutes) = (seconds / 86_400, seconds / 3600 % 24, seconds / 60 % 60);
    match days {
        0 => format!("Up {hours} h {minutes} min"),
        _ => format!("Up {days} d {hours} h {minutes} min"),
    }
}

impl Scene for System {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn configure(&mut self, config: &Config) {
        self.chosen = config.system_show.clone();
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        if self.chosen.is_empty() {
            self.chosen = Config::default().system_show;
        }
        self.lines.clear();
        self.facts.clear();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let minute = Local::now().timestamp() as u64 / 60;
        if self.lines.is_empty() || minute != self.minute {
            self.minute = minute;
            self.facts = self.chosen.iter().map(|n| fact(n)).filter(|line| !line.is_empty()).collect();
            self.lines = words(canvas, &self.facts);
        }
        drift(time, canvas, &self.lines, rainbow(time * 0.015 + 0.55));
        canvas.dust(time);
    }
}

fn words(canvas: &Canvas, facts: &[String]) -> Vec<Mask> {
    let lines: Vec<_> = facts
        .iter()
        .enumerate()
        .map(|(i, line)| (line.as_str(), if i == 0 { 56.0 } else { 28.0 }))
        .collect();
    lay_out(canvas, &lines)
}

/// This month, with today marked.
#[derive(Default)]
pub struct Calendar {
    day: u32,
    title: Mask,
    cells: Vec<(usize, Mask, bool)>,
}

impl Scene for Calendar {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.day = 0;
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        const WIDE: f32 = 62.0;
        const TALL: f32 = 44.0;
        let today = Local::now().date_naive();
        if today.num_days_from_ce() as u32 != self.day {
            self.day = today.num_days_from_ce() as u32;
            let Some(font) = font() else { return };
            self.title = text(font, &today.format("%B %Y").to_string(), 48.0);
            let first = today.with_day(1).unwrap_or(today);
            let skip = first.weekday().num_days_from_monday() as usize;
            let names = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
            self.cells = names.iter().enumerate().map(|(i, n)| (i, text(font, n, 26.0), false)).collect();
            let mut date = first;
            while date.month() == first.month() {
                let at = 7 + skip + date.day0() as usize;
                self.cells.push((at, text(font, &date.day().to_string(), 28.0), date == today));
                let Some(next) = date.succ_opt() else { break };
                date = next;
            }
        }
        canvas.clear([0.0; 3]);
        let (wide, tall) = (WIDE * 7.0, 80.0 + TALL * 7.0);
        let left = (canvas.width as f32 - wide).max(0.0) * (0.5 + 0.45 * (time * 0.07).sin());
        let top = (canvas.height as f32 - tall).max(0.0) * (0.5 + 0.45 * (time * 0.11).sin());
        canvas.dust(time);
        canvas.glow(left + wide / 2.0, top + 20.0, wide * 0.55, [0.3, 0.35, 0.9], 0.14);
        canvas.rect(left, top + 68.0, wide, 1.5, [0.4, 0.5, 0.8], 0.6);
        canvas.stamp(&self.title, (left + (wide - self.title.width as f32) / 2.0) as i32, top as i32, [0.55, 0.8, 1.0]);
        for (at, mask, marked) in &self.cells {
            let x = left + (at % 7) as f32 * WIDE + WIDE / 2.0;
            let y = top + 80.0 + (at / 7) as f32 * TALL;
            if *marked {
                let middle = y + mask.height as f32 * 0.42;
                let pulse = (time * 2.0).sin();
                canvas.glow(x, middle, 40.0 + 5.0 * pulse, [0.55, 0.4, 1.0], 0.65);
                canvas.dot(x, middle, 23.0 + pulse, [0.75, 0.65, 1.0], 0.9);
                canvas.dot(x, middle, 20.0, [0.42, 0.3, 0.92], 1.0);
            }
            let colour = match (*at < 7, at % 7 >= 5) {
                (true, false) => [0.5, 0.6, 0.8],
                (true, true) => [0.85, 0.55, 0.5],
                (false, false) => [0.9; 3],
                (false, true) => [1.0, 0.72, 0.65],
            };
            canvas.stamp(mask, (x - mask.width as f32 / 2.0) as i32, y as i32, colour);
        }
    }
}

/// A clock with hands.
pub struct Analog;

impl Scene for Analog {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let now = Local::now();
        let radius = (canvas.height.min(canvas.width) as f32) * 0.38;
        let room = |space: u32| (space as f32 / 2.0 - radius).max(0.0) * 0.8;
        let x = canvas.width as f32 / 2.0 + room(canvas.width) * (time * 0.05).sin();
        let y = canvas.height as f32 / 2.0 + room(canvas.height) * (time * 0.08).sin();
        canvas.clear([0.0; 3]);
        canvas.dust(time);
        let at = |turn: f32, far: f32| {
            let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
            (x + sin * radius * far, y - cos * radius * far)
        };
        canvas.glow(x, y, radius * 1.3, [0.2, 0.3, 0.8], 0.2);
        canvas.dot(x, y, radius * 1.06, [0.25, 0.32, 0.6], 1.0);
        canvas.dot(x, y, radius * 1.04, [0.03, 0.04, 0.1], 1.0);
        let seconds = now.second() as f32 + now.nanosecond() as f32 / 1e9;
        let minutes = now.minute() as f32 + seconds / 60.0;
        let hours = (now.hour() % 12) as f32 + minutes / 60.0;
        for i in 0..60 {
            let hour = i % 5 == 0;
            let turn = i as f32 / 60.0;
            // The marks just passed by the second hand stay lit a while.
            let lit = (1.0 - (seconds / 60.0 - turn).rem_euclid(1.0) * 6.0).max(0.0);
            let from = at(turn, if hour { 0.84 } else { 0.93 });
            let colour = mix([0.55, 0.65, 0.9], [1.0, 0.55, 0.45], lit);
            canvas.line(from, at(turn, 0.98), if hour { 3.5 } else { 1.2 }, colour, 1.0);
        }
        for (turn, long, wide, colour) in [(hours / 12.0, 0.52, 7.0, [0.95, 0.96, 1.0]), (minutes / 60.0, 0.76, 4.5, [0.6, 0.8, 1.0])] {
            canvas.line(at(turn + 0.5, 0.1), at(turn, long), wide, colour, 1.0);
        }
        let tip = at(seconds / 60.0, 0.86);
        canvas.line(at(seconds / 60.0 + 0.5, 0.16), tip, 1.5, [1.0, 0.4, 0.35], 1.0);
        canvas.glow(tip.0, tip.1, radius * 0.09, [1.0, 0.4, 0.35], 0.8);
        canvas.dot(x, y, 10.0, [1.0, 0.4, 0.35], 1.0);
        canvas.dot(x, y, 4.0, [0.05, 0.05, 0.1], 1.0);
    }
}

/// The days left until a date of your own, or else until the new year.
#[derive(Default)]
pub struct Countdown {
    setting: String,
    lines: Vec<Mask>,
    second: i64,
}

/// `YYYY-MM-DD`, then optionally what happens then.
fn target(setting: &str, today: NaiveDate) -> (NaiveDate, String) {
    let (date, name) = setting.trim().split_once(' ').unwrap_or((setting.trim(), ""));
    match NaiveDate::parse_from_str(date, "%Y-%m-%d") {
        Ok(date) => (date, name.trim().into()),
        Err(_) => {
            let next = NaiveDate::from_ymd_opt(today.year() + 1, 1, 1).unwrap_or(today);
            (next, "the new year".into())
        }
    }
}

impl Scene for Countdown {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn configure(&mut self, config: &Config) {
        self.setting = config.countdown.clone();
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.lines.clear();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let now = Local::now().naive_local();
        let second = now.and_utc().timestamp();
        if self.lines.is_empty() || second != self.second {
            self.second = second;
            let (date, name) = target(&self.setting, now.date());
            let left = date.and_hms_opt(0, 0, 0).map_or(0, |then| (then - now).num_seconds()).max(0);
            let clock = format!("{:02}:{:02}:{:02}", left / 3600 % 24, left / 60 % 60, left % 60);
            let big = match left / 86_400 {
                0 => clock.clone(),
                1 => "1 day".into(),
                days => format!("{days} days"),
            };
            let until = if name.is_empty() { format!("until {date}") } else { format!("until {name}") };
            let mut lines = vec![(big.as_str(), 120.0), (until.as_str(), 42.0)];
            if left >= 86_400 {
                lines.push((clock.as_str(), 34.0));
            }
            self.lines = lay_out(canvas, &lines);
        }
        drift(time, canvas, &self.lines, [1.0, 0.8, 0.4]);
    }
}

/// Your own sayings, one at a time.
#[derive(Default)]
pub struct Quotes {
    all: Vec<String>,
    lines: Vec<Mask>,
    showing: usize,
}

impl Scene for Quotes {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn configure(&mut self, config: &Config) {
        self.all = config.quotes.split(';').map(str::trim).filter(|q| !q.is_empty()).map(String::from).collect();
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        if self.all.is_empty() {
            self.configure(&Config::default());
        }
        self.lines.clear();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let which = (time / 12.0) as usize % self.all.len().max(1);
        if self.lines.is_empty() || which != self.showing {
            self.showing = which;
            let quote = self.all.get(which).cloned().unwrap_or_default();
            let lines: Vec<_> = quote.split('|').take(5).map(|line| (line.trim(), 54.0)).collect();
            self.lines = lay_out(canvas, &lines);
        }
        drift(time, canvas, &self.lines, [0.9, 0.92, 1.0]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore]
    fn system_picture() {
        let mut scene = System::default();
        let mut canvas = Canvas::default();
        scene.resize(&mut canvas, 1920, 1080);
        scene.facts = ["Your Laptop 15", "Your Linux", "Linux x86_64", "Processor", "16 GB memory"]
            .map(String::from)
            .to_vec();
        scene.minute = Local::now().timestamp() as u64 / 60;
        scene.lines = words(&canvas, &scene.facts);
        scene.draw(8.0, &mut canvas);
        let picture = image::RgbaImage::from_raw(canvas.width, canvas.height, canvas.pixels).unwrap();
        image::DynamicImage::ImageRgba8(picture)
            .resize_exact(480, 270, image::imageops::FilterType::Triangle)
            .to_rgb8()
            .save(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../saver-cli/thumbs/system.jpg"))
            .unwrap();
    }

    #[test]
    fn fields_are_read_from_system_files() {
        assert_eq!(field("A=1\nPRETTY_NAME=\"Some OS\"\n", "PRETTY_NAME").unwrap(), "Some OS");
        assert_eq!(field("model name\t: A CPU\n", "model name").unwrap(), "A CPU");
        assert_eq!(uptime(90_060), "Up 1 d 1 h 1 min");
        let today = NaiveDate::from_ymd_opt(2030, 5, 1).unwrap();
        assert_eq!(target("2030-06-02 the trip", today).1, "the trip");
        assert_eq!(target("nonsense", today).0, NaiveDate::from_ymd_opt(2031, 1, 1).unwrap());
    }
}
