//! Further scenes that tell you something true: the calendar, the sky worked
//! out from the clock, and what this computer says about itself.

use crate::anim::{caption, size, smooth};
use crate::art::{mix, Backdrop};
use crate::draw::{rainbow, Rgb};
use crate::extra::information::{arrive, days_in_year, every, file, night, SAMPLE};
use crate::Canvas;
use chrono::{DateTime, Datelike, Local, NaiveDate, Timelike, Utc};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::f32::consts::{PI, TAU};
use std::time::Instant;

pub(crate) const TITLE: Rgb = [0.72, 0.78, 0.95];
pub(crate) const NOTE: Rgb = [0.65, 0.72, 0.9];
pub(crate) const DIM: Rgb = [0.13, 0.14, 0.24];
pub(crate) const GOLD: Rgb = [1.0, 0.8, 0.35];
pub(crate) const BLUE: Rgb = [0.4, 0.65, 1.0];
pub(crate) const GREEN: Rgb = [0.35, 0.95, 0.65];
pub(crate) const ORANGE: Rgb = [1.0, 0.6, 0.3];

/// A centred line, made smaller where it would not fit in `room`.
pub(crate) fn label(canvas: &mut Canvas, line: &str, big: f32, x: f32, y: f32, room: f32, colour: Rgb) {
    let fits = room / (line.chars().count().max(1) as f32 * 0.62);
    caption(canvas, line, big.min(fits).max(5.0) as u32, x, y, colour);
}

/// The title at the top and the note at the bottom.
pub(crate) fn frame(canvas: &mut Canvas, title: &str, note: &str) {
    let (w, h) = size(canvas);
    label(canvas, title, h * 0.062, w / 2.0, h * 0.045, w * 0.94, TITLE);
    label(canvas, note, h * 0.042, w / 2.0, h * 0.92, w * 0.94, NOTE);
}

/// Said in place of figures that this computer cannot give.
pub(crate) fn missing(canvas: &mut Canvas, time: f32, title: &str, why: &str) {
    let (w, h) = size(canvas);
    let r = h.min(w) * 0.14;
    canvas.glow(w / 2.0, h * 0.45, r * 2.0, BLUE, 0.2 + 0.08 * time.sin());
    for i in 0..24 {
        let a = i as f32 / 24.0 * TAU + time * 0.2;
        canvas.dot(w / 2.0 + a.cos() * r, h * 0.45 + a.sin() * r, 2.5, NOTE, 0.6);
    }
    label(canvas, "--", r * 0.8, w / 2.0, h * 0.45 - r * 0.45, r * 1.6, [1.0; 3]);
    frame(canvas, title, why);
}

// ---- The sky, from the clock ------------------------------------------------

/// The Julian date: days since noon on 1 January 4713 BC.
pub(crate) fn julian(unix: f64) -> f64 {
    unix / 86_400.0 + 2_440_587.5
}

fn since_2000(unix: f64) -> f64 {
    julian(unix) - 2_451_545.0
}

/// The sun's place along the ecliptic, in degrees from the March equinox.
pub(crate) fn sun_longitude(unix: f64) -> f64 {
    let n = since_2000(unix);
    let g = (357.528 + 0.985_600_3 * n).to_radians();
    (280.460 + 0.985_647_4 * n + 1.915 * g.sin() + 0.020 * (2.0 * g).sin()).rem_euclid(360.0)
}

/// Greenwich mean sidereal time, in degrees.
pub(crate) fn sidereal(unix: f64) -> f64 {
    (280.460_618_37 + 360.985_647_366_29 * since_2000(unix)).rem_euclid(360.0)
}

/// The latitude and longitude that the sun stands over, in degrees.
pub(crate) fn subsolar(unix: f64) -> (f64, f64) {
    let tilt = (23.439 - 0.000_000_4 * since_2000(unix)).to_radians();
    let along = sun_longitude(unix).to_radians();
    let up = (tilt.sin() * along.sin()).asin().to_degrees();
    let ascension = (tilt.cos() * along.sin()).atan2(along.cos()).to_degrees();
    (up, (ascension - sidereal(unix) + 540.0).rem_euclid(360.0) - 180.0)
}

/// When the sun next reaches `target` degrees, at or after `unix`.
pub(crate) fn sun_reaches(unix: f64, target: f64) -> f64 {
    let mut at = unix + (target - sun_longitude(unix)).rem_euclid(360.0) / 0.985_647 * 86_400.0;
    for _ in 0..6 {
        let short = (target - sun_longitude(at) + 540.0).rem_euclid(360.0) - 180.0;
        at += short / 0.985_647 * 86_400.0;
    }
    at
}

/// The planets' mean orbits, from JPL's table for 1800 to 2050: size,
/// stretch, mean longitude and longitude of the near point, each followed by
/// its change in a century.
const ORBITS: [(&str, [f64; 8]); 8] = [
    ("Mercury", [0.387_099_27, 0.000_000_37, 0.205_635_93, 0.000_019_06, 252.250_323_50, 149_472.674_111_75, 77.457_796_28, 0.160_476_89]),
    ("Venus", [0.723_335_66, 0.000_003_90, 0.006_776_72, -0.000_041_07, 181.979_099_50, 58_517.815_387_29, 131.602_467_18, 0.002_683_29]),
    ("Earth", [1.000_002_61, 0.000_005_62, 0.016_711_23, -0.000_043_92, 100.464_571_66, 35_999.372_449_81, 102.937_681_93, 0.323_273_64]),
    ("Mars", [1.523_710_34, 0.000_018_47, 0.093_394_10, 0.000_078_82, -4.553_432_05, 19_140.302_684_99, -23.943_629_59, 0.444_410_88]),
    ("Jupiter", [5.202_887_00, -0.000_116_07, 0.048_386_24, -0.000_132_53, 34.396_440_51, 3_034.746_127_75, 14.728_479_83, 0.212_526_68]),
    ("Saturn", [9.536_675_94, -0.001_250_60, 0.053_861_79, -0.000_509_91, 49.954_244_23, 1_222.493_622_01, 92.598_878_31, -0.418_972_16]),
    ("Uranus", [19.189_164_64, -0.001_961_76, 0.047_257_44, -0.000_043_97, 313.238_104_51, 428.482_027_85, 170.954_276_30, 0.408_052_81]),
    ("Neptune", [30.069_922_76, 0.000_262_91, 0.008_590_48, 0.000_051_05, -55.120_029_69, 218.459_453_25, 44.964_762_27, -0.322_414_64]),
];

/// A planet's longitude round the sun, in degrees, and its distance in
/// astronomical units.
pub(crate) fn planet_at(which: usize, unix: f64) -> (f64, f64) {
    let t = since_2000(unix) / 36_525.0;
    let o = ORBITS[which.min(7)].1;
    let (a, e) = (o[0] + o[1] * t, o[2] + o[3] * t);
    let (mean, near) = (o[4] + o[5] * t, o[6] + o[7] * t);
    let m = (mean - near).rem_euclid(360.0).to_radians();
    let mut anomaly = m;
    for _ in 0..8 {
        anomaly -= (anomaly - e * anomaly.sin() - m) / (1.0 - e * anomaly.cos());
    }
    let true_one = ((1.0 - e * e).sqrt() * anomaly.sin()).atan2(anomaly.cos() - e);
    ((true_one.to_degrees() + near).rem_euclid(360.0), a * (1.0 - e * anomaly.cos()))
}

fn unix_now() -> f64 {
    Utc::now().timestamp_millis() as f64 / 1000.0
}

fn local_day(unix: f64) -> String {
    DateTime::from_timestamp(unix as i64, 0).map_or_else(String::new, |t| t.with_timezone(&Local).format("%-d %B %Y").to_string())
}

// ---- Calendar and clock -----------------------------------------------------

pub(crate) fn year_dots(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let now = Local::now();
    let days = days_in_year(now.year());
    let start = NaiveDate::from_ymd_opt(now.year(), 1, 1).map_or(0, |d| d.weekday().num_days_from_monday());
    let weeks = (start + days).div_ceil(7);
    let wide = w > h * 1.1;
    // Two halves of the year, one above the other or side by side.
    let half = weeks.div_ceil(2);
    let (across, down) = if wide { (half, 15) } else { (15, half) };
    let gap = (w * 0.92 / across as f32).min(h * 0.68 / down as f32);
    let left = (w - gap * (across - 1) as f32) / 2.0;
    let top = h * 0.51 - gap * (down - 1) as f32 / 2.0;
    let today = now.ordinal0();
    for day in 0..days {
        let index = start + day;
        let (week, weekday, second) = (index / 7 % half, index % 7, index / 7 / half);
        let beside = weekday + second * 8;
        let (column, row) = if wide { (week, beside) } else { (beside, week) };
        let (x, y) = (left + column as f32 * gap, top + row as f32 * gap);
        // The days arrive in order.
        let shown = smooth(time * 1.4 - day as f32 / days as f32 * 1.6);
        let colour = rainbow(day as f32 / days as f32 * 0.8 + 0.45);
        if day < today {
            let wave = (time * 1.6 - (index / 7) as f32 * 0.45).sin().max(0.0).powi(4);
            canvas.dot(x, y, gap * 0.36 * shown, mix(colour.map(|c| c * 0.75), [1.0; 3], wave * 0.45), 1.0);
        } else if day == today {
            canvas.glow(x, y, gap * (1.6 + 0.3 * (time * 2.5).sin()), [1.0; 3], 0.8);
            canvas.dot(x, y, gap * 0.45, [1.0; 3], 1.0);
        } else {
            canvas.dot(x, y, gap * 0.3 * shown, DIM, 1.0);
        }
    }
    let left_over = days - today - 1;
    frame(canvas, &format!("{}, DAY BY DAY", now.year()), &format!("day {} of {days}, {left_over} still to come", today + 1));
}

pub(crate) fn season_orbit(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let now = unix_now();
    let marks = ["Mar equinox", "Jun solstice", "Sep equinox", "Dec solstice"];
    let (x, y) = (w / 2.0, h * 0.5);
    let (rx, ry) = ((w * 0.3).min(h * 0.55), h * 0.25);
    // The earth is opposite to where the sun appears.
    let place = |sun: f64| {
        let a = (sun + 180.0).to_radians() as f32;
        (x + a.cos() * rx, y - a.sin() * ry)
    };
    for i in 0..180 {
        let p = place(i as f64 * 2.0);
        let pulse = (1.0 - (time * 0.15 - i as f32 / 180.0).rem_euclid(1.0) * 6.0).max(0.0);
        canvas.dot(p.0, p.1, 1.3 + pulse, mix([0.3, 0.34, 0.55], [0.8, 0.9, 1.0], pulse), 0.9);
    }
    canvas.glow(x, y, h * (0.17 + 0.008 * (time * 1.7).sin()), GOLD, 0.7);
    canvas.sphere(x, y, h * 0.06, [1.0, 0.82, 0.3], (-0.3, -0.3));
    for (i, name) in marks.iter().enumerate() {
        let p = place(i as f64 * 90.0);
        canvas.dot(p.0, p.1, 4.0, TITLE, 1.0);
        let (side, under) = (p.0 - x, p.1 - y);
        let (lx, ly) = if side.abs() < 1.0 {
            (p.0, p.1 + if under < 0.0 { -h * 0.085 } else { h * 0.045 })
        } else if w < h {
            (p.0, p.1 + h * 0.02)
        } else {
            (p.0 + side.signum() * w * 0.09, p.1 - h * 0.018)
        };
        let room = if side.abs() < 1.0 {
            w * 0.6
        } else if w < h {
            w * 0.3
        } else {
            (w * 0.5 - rx - 6.0).max(w * 0.17)
        };
        let lx = lx.clamp(room / 2.0, w - room / 2.0);
        label(canvas, name, h * 0.035, lx, ly, room, NOTE);
    }
    let sun = sun_longitude(now);
    let earth = place(sun);
    let grow = arrive(time);
    canvas.glow(earth.0, earth.1, h * 0.09 * grow, BLUE, 0.65 + 0.15 * (time * 2.0).sin());
    canvas.sphere(earth.0, earth.1, h * 0.032 * grow, [0.3, 0.6, 1.0], (x - earth.0, y - earth.1));
    let next = (sun / 90.0).floor() as usize + 1;
    let at = every("season-next", 60, || format!("{}", sun_reaches(unix_now(), (next % 4) as f64 * 90.0)));
    let at: f64 = at.parse().unwrap_or(now);
    let days = ((at - now) / 86_400.0).max(0.0);
    let away = if days < 1.0 { format!("{:.0} hours", days * 24.0) } else { format!("{:.0} days", days) };
    frame(canvas, "THE WAY ROUND THE SUN", &format!("{} on {}, {away} away", marks[next % 4], local_day(at)));
}

pub(crate) fn daylight_globe(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let (sun_lat, sun_lon) = subsolar(unix_now());
    let (x, y, r) = (w / 2.0, h * 0.5, (h * 0.34).min(w * 0.42));
    let r = r * (0.9 + 0.1 * arrive(time));
    // The globe turns slowly under the viewer; night stays with the sun.
    let turn = (sun_lon as f32).to_radians() + 0.9 * (time * 0.12).sin();
    let tilt = 0.36f32;
    let sun = |lat: f32, lon: f32| {
        let (a, b) = (lat.to_radians(), lon.to_radians());
        [a.cos() * b.cos(), a.cos() * b.sin(), a.sin()]
    };
    let s = sun(sun_lat as f32, sun_lon as f32);
    canvas.glow(x, y, r * 1.35, BLUE, 0.3);
    for py in (y - r) as i32..=(y + r) as i32 {
        for px in (x - r) as i32..=(x + r) as i32 {
            let (u, v) = ((px as f32 - x) / r, (y - py as f32) / r);
            let out = u * u + v * v;
            let cover = ((1.0 - out.sqrt()) * r + 0.5).clamp(0.0, 1.0);
            if cover <= 0.0 {
                continue;
            }
            let z = (1.0 - out).max(0.0).sqrt();
            // Tip the north pole towards the viewer, then turn.
            let up = v * tilt.cos() + z * tilt.sin();
            let front = z * tilt.cos() - v * tilt.sin();
            let lat = up.clamp(-1.0, 1.0).asin();
            let lon = u.atan2(front) + turn;
            let ground = [lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()];
            let high = ground[0] * s[0] + ground[1] * s[1] + ground[2] * s[2];
            let day = smooth(high * 5.0 + 0.5);
            let lit = mix([0.05, 0.07, 0.17], mix([0.12, 0.36, 0.72], [0.45, 0.75, 1.0], high), day);
            // Lines every thirty degrees.
            let near = |angle: f32, stretch: f32| {
                let step = PI / 6.0;
                let off = (angle / step - (angle / step).round()).abs() * step;
                (1.0 - off * stretch * r * (0.35 + 0.65 * z) / 1.3).max(0.0)
            };
            let grid = near(lat, 1.0).max(near(lon, lat.cos()));
            let dusk = (1.0 - (high * 9.0).abs()).max(0.0);
            let face = mix(mix(lit, ORANGE, dusk * 0.45), [0.85, 0.92, 1.0], grid * (0.18 + 0.3 * day));
            canvas.blend(px, py, face.map(|c| c * (0.6 + 0.4 * z)), cover);
        }
    }
    // The point with the sun straight overhead, when it is on this side.
    let (lat, lon) = ((sun_lat as f32).to_radians(), (sun_lon as f32).to_radians() - turn);
    let (across, up, front) = (lat.cos() * lon.sin(), lat.sin(), lat.cos() * lon.cos());
    let v = up * tilt.cos() - front * tilt.sin();
    if up * tilt.sin() + front * tilt.cos() > 0.0 {
        let (sx, sy) = (x + across * r, y - v * r);
        canvas.glow(sx, sy, r * (0.22 + 0.03 * (time * 2.0).sin()), GOLD, 0.95);
        canvas.dot(sx, sy, r * 0.035, [1.0, 0.95, 0.7], 1.0);
    }
    let side = |v: f64, plus: &str, minus: &str| format!("{:.1}\u{b0} {}", v.abs(), if v < 0.0 { minus } else { plus });
    let note = format!("sun overhead at {}, {}", side(sun_lat, "N", "S"), side(sun_lon, "E", "W"));
    frame(canvas, "DAY AND NIGHT NOW", &note);
}

pub(crate) fn planets_today(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let now = unix_now();
    let (x, y) = (w / 2.0, h * 0.51);
    let outer = (h * 0.38).min(w * 0.46);
    let flat = if w > h * 1.3 { 0.8 } else { 1.0 };
    let wide = if w > h * 1.3 { 1.5 } else { 1.0 };
    let (rx, ry) = (outer * wide, outer * flat);
    canvas.glow(x, y, outer * 0.22, GOLD, 0.8 + 0.1 * (time * 1.5).sin());
    canvas.dot(x, y, outer * 0.04, [1.0, 0.85, 0.4], 1.0);
    let colours: [Rgb; 8] = [[0.7, 0.7, 0.72], [0.95, 0.8, 0.5], [0.35, 0.65, 1.0], [0.95, 0.45, 0.3], [0.9, 0.72, 0.55], [0.95, 0.85, 0.6], [0.55, 0.9, 0.9], [0.4, 0.5, 1.0]];
    for i in 0..8 {
        // Orbits are spread evenly, not to scale.
        let part = 0.17 + 0.83 * i as f32 / 7.0;
        let at = |a: f32| (x + a.cos() * rx * part, y - a.sin() * ry * part);
        let steps = 40 + i * 16;
        for k in 0..steps {
            let p = at(k as f32 / steps as f32 * TAU);
            canvas.dot(p.0, p.1, 0.8, [0.3, 0.33, 0.55], 0.7);
        }
        let (longitude, _) = planet_at(i, now);
        let angle = longitude.to_radians() as f32;
        // Each one swings into its place, then trails a light behind it.
        let swing = (1.0 - arrive(time - i as f32 * 0.12)) * 2.0;
        for k in 1..24 {
            let p = at(angle - swing - k as f32 * 0.025);
            canvas.dot(p.0, p.1, 2.0 * (1.0 - k as f32 / 24.0), colours[i], 0.55 * (1.0 - k as f32 / 24.0));
        }
        let p = at(angle - swing);
        let big = h * [0.011, 0.015, 0.016, 0.013, 0.028, 0.025, 0.02, 0.02][i];
        canvas.glow(p.0, p.1, big * (2.4 + 0.3 * (time * 1.8 + i as f32).sin()), colours[i], 0.55);
        canvas.sphere(p.0, p.1, big, colours[i], (x - p.0, y - p.1));
        if i == 5 {
            canvas.line((p.0 - big * 1.9, p.1 + big * 0.5), (p.0 + big * 1.9, p.1 - big * 0.5), 0.9, colours[i], 0.8);
        }
        label(canvas, ORBITS[i].0, (h * 0.028).min(w * 0.032), p.0.clamp(h * 0.07, w - h * 0.07), p.1 + big + 1.0, w * 0.3, [0.92, 0.94, 1.0]);
    }
    let view = if w < h { "not to scale" } else { "seen from the north; distances not to scale" };
    frame(canvas, "THE PLANETS TODAY", &format!("{}, {view}", local_day(now)));
}

/// Hours, minutes and seconds, from degrees of turn.
pub(crate) fn hours_of(degrees: f64) -> (u32, u32, u32) {
    let seconds = (degrees.rem_euclid(360.0) * 240.0) as u32 % 86_400;
    (seconds / 3600, seconds / 60 % 60, seconds % 60)
}

pub(crate) fn star_time(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let degrees = sidereal(unix_now());
    let (hours, minutes, seconds) = hours_of(degrees);
    let (x, y, r) = (w / 2.0, h * 0.5, (h * 0.33).min(w * 0.42));
    canvas.glow(x, y, r * 1.4, BLUE, 0.14 + 0.04 * time.sin());
    // A wheel of stars marked with the twenty-four hours, turning with the sky.
    let turned = degrees.to_radians() as f32;
    for i in 0..96 {
        let a = i as f32 / 96.0 * TAU - turned - PI / 2.0;
        let far = if i % 4 == 0 { 0.91 } else { 0.95 };
        canvas.line((x + a.cos() * r * far, y + a.sin() * r * far), (x + a.cos() * r, y + a.sin() * r), 0.8, TITLE, 0.7);
    }
    for i in 0..24 {
        if i % 2 == 0 {
            let a = i as f32 / 24.0 * TAU - turned - PI / 2.0;
            label(canvas, &i.to_string(), r * 0.09, x + a.cos() * r * 0.81, y + a.sin() * r * 0.81 - r * 0.05, r * 0.2, NOTE);
        }
    }
    for i in 0..30 {
        let a = crate::hash(i, 11) * TAU - turned;
        let far = 0.5 + 0.22 * crate::hash(i, 12);
        let twinkle = 0.6 + 0.4 * (time * 2.0 + i as f32).sin();
        canvas.dot(x + a.cos() * r * far, y + a.sin() * r * far, 1.0 + crate::hash(i, 13) * 1.5, [0.85, 0.9, 1.0], twinkle);
    }
    canvas.polygon(&[(x, y - r * 1.02), (x - r * 0.045, y - r * 1.11), (x + r * 0.045, y - r * 1.11)], GOLD, 1.0);
    label(canvas, &format!("{hours:02}:{minutes:02}:{seconds:02}"), r * 0.22, x, y - r * 0.13, r * 1.0, [1.0; 3]);
    label(canvas, "at Greenwich", r * 0.08, x, y + r * 0.16, r, NOTE);
    frame(canvas, "SIDEREAL TIME", "a star day is 3 min 56 s shorter than ours");
}

pub(crate) fn julian_date(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let date = julian(unix_now());
    let violet = [0.72, 0.6, 1.0];
    let (x, y) = (w / 2.0, h * 0.44);
    canvas.glow(x, y, h * 0.42, violet, 0.16 + 0.04 * (time * 1.2).sin());
    label(canvas, &format!("{date:.5}"), h * 0.17, x, y - h * 0.11, w * 0.92, [1.0; 3]);
    label(canvas, "days since noon, 1 January 4713 BC", h * 0.04, x, y + h * 0.1, w * 0.92, violet);
    // The part of the Julian day gone by; it begins at noon UTC.
    let part = date.fract() as f32;
    let (left, long, top) = (w * 0.14, w * 0.72, h * 0.7);
    canvas.pill(left, top, long, h * 0.035, DIM, DIM);
    let done = (long * part * arrive(time)).max(h * 0.035);
    canvas.pill(left, top, done, h * 0.035, violet.map(|c| c * 0.4), violet);
    canvas.glow(left + done, top + h * 0.0175, h * 0.06, violet, 0.6 + 0.2 * (time * 3.0).sin());
    for (i, mark) in ["noon", "midnight", "noon"].iter().enumerate() {
        label(canvas, mark, h * 0.032, left + long * i as f32 / 2.0, top + h * 0.055, long * 0.3, NOTE);
    }
    frame(canvas, "JULIAN DATE", "the day count astronomers use, in UTC");
}

/// Whether it is the weekend, and the seconds until that changes. `day` is 0
/// on Monday and `second` counts from midnight.
pub(crate) fn weekend_in(day: u32, second: u32) -> (bool, u32) {
    let gone = day.min(6) * 86_400 + second.min(86_399);
    let weekend = day >= 5;
    (weekend, if weekend { 7 * 86_400 - gone } else { 5 * 86_400 - gone })
}

pub(crate) fn until_weekend(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let now = Local::now();
    let day = now.weekday().num_days_from_monday();
    let (weekend, left) = weekend_in(day, now.num_seconds_from_midnight());
    let each = (w * 0.92 / 7.0).min(h * 0.2);
    for (i, name) in ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"].iter().enumerate() {
        let i = i as u32;
        let x = w / 2.0 + (i as f32 - 3.0) * each;
        let y = h * 0.27 + (1.0 - arrive(time - i as f32 * 0.08)) * h * 0.06;
        let colour = if i >= 5 { ORANGE } else { BLUE };
        let r = each * 0.36;
        if i == day {
            canvas.glow(x, y, r * (2.0 + 0.2 * (time * 2.0).sin()), colour, 0.7);
            canvas.dot(x, y, r * 1.14, [1.0; 3], 1.0);
        }
        canvas.dot(x, y, r, if i <= day { colour.map(|c| c * 0.8) } else { DIM }, 1.0);
        label(canvas, name, each * 0.27, x, y - each * 0.17, each, if i <= day { [0.04, 0.04, 0.1] } else { TITLE });
    }
    let figure = format!("{}d {:02}:{:02}:{:02}", left / 86_400, left / 3600 % 24, left / 60 % 60, left % 60);
    let colour = if weekend { ORANGE } else { GREEN };
    canvas.glow(w / 2.0, h * 0.6, h * 0.34, colour, 0.14 + 0.05 * (time * TAU).sin());
    label(canvas, &figure, h * 0.15, w / 2.0, h * 0.52, w * 0.92, [1.0; 3]);
    let words = if weekend { "of the weekend still left" } else { "until Saturday begins" };
    label(canvas, words, h * 0.05, w / 2.0, h * 0.72, w * 0.92, colour);
    frame(canvas, if weekend { "IT IS THE WEEKEND" } else { "UNTIL THE WEEKEND" }, &now.format("%A, %-d %B").to_string());
}

// ---- This computer ----------------------------------------------------------

/// Readings taken a second apart, the newest last.
struct Series {
    at: Instant,
    counts: Vec<u64>,
    rows: VecDeque<Vec<f32>>,
}

thread_local! {
    static SERIES: RefCell<HashMap<&'static str, Series>> = RefCell::default();
}

/// How many readings the graphs hold.
const KEEP: usize = 60;

/// Reads a set of rising counters once a second and turns the change in them
/// into figures with `rate`. Also gives how far through the second it is, for
/// moving smoothly from one reading to the next.
pub(crate) fn follow(name: &'static str, read: impl Fn() -> Vec<u64>, rate: impl Fn(&[u64], &[u64], f32) -> Vec<f32>) -> (Vec<Vec<f32>>, f32) {
    SERIES.with_borrow_mut(|all| {
        let series = all.entry(name).or_insert_with(|| Series { at: Instant::now(), counts: read(), rows: VecDeque::new() });
        let passed = series.at.elapsed().as_secs_f32();
        if passed >= 1.0 {
            let counts = read();
            // After a long rest the old readings are of no use.
            if passed > 5.0 {
                series.rows.clear();
            } else if counts.len() == series.counts.len() && !counts.is_empty() {
                series.rows.push_back(rate(&series.counts, &counts, passed));
                if series.rows.len() > KEEP {
                    series.rows.pop_front();
                }
            }
            (series.at, series.counts) = (Instant::now(), counts);
        }
        (series.rows.iter().cloned().collect(), series.at.elapsed().as_secs_f32().min(1.0))
    })
}

/// The newest figure of a column, easing from the one before.
pub(crate) fn latest(rows: &[Vec<f32>], column: usize, part: f32) -> f32 {
    let get = |back: usize| rows.len().checked_sub(back).and_then(|i| rows[i].get(column)).copied();
    let new = get(1).unwrap_or(0.0);
    let old = get(2).unwrap_or(0.0);
    old + (new - old) * smooth(part * 2.5)
}

/// A scrolling line graph of one column, newest at the right.
#[allow(clippy::too_many_arguments)]
pub(crate) fn graph(canvas: &mut Canvas, rows: &[Vec<f32>], column: usize, part: f32, top: f32, (left, bottom, wide, tall): (f32, f32, f32, f32), colour: Rgb) {
    let step = wide / (KEEP - 2) as f32;
    let at = |i: usize| {
        let x = left + wide - (rows.len() - 1 - i) as f32 * step + (1.0 - part) * step;
        let v = rows[i].get(column).copied().unwrap_or(0.0);
        (x, bottom - (v / top.max(1e-6)).clamp(0.0, 1.0) * tall)
    };
    for i in 1..rows.len() {
        let (a, b) = (at(i - 1), at(i));
        if a.0 < left {
            continue;
        }
        // Cut off at the right edge, where the newest reading slides in.
        let edge = left + wide;
        if a.0 >= edge {
            continue;
        }
        let b = if b.0 > edge { (edge, a.1 + (b.1 - a.1) * (edge - a.0) / (b.0 - a.0)) } else { b };
        canvas.polygon(&[a, b, (b.0, bottom), (a.0, bottom)], colour, 0.14);
        canvas.line(a, b, 1.3, colour, 1.0);
        if b.0 >= edge {
            canvas.glow(b.0, b.1, tall * 0.2, colour, 0.8);
            canvas.dot(b.0, b.1, 3.0, [1.0; 3], 1.0);
        }
    }
    canvas.rect(left, bottom + 1.0, wide, 1.0, TITLE, 0.3);
}

/// Busy and total ticks of each core, one after the other, from `/proc/stat`.
pub(crate) fn core_ticks(stat: &str) -> Vec<u64> {
    stat.lines()
        .filter(|l| l.strip_prefix("cpu").is_some_and(|r| r.starts_with(|c: char| c.is_ascii_digit())))
        .flat_map(|l| {
            let v: Vec<u64> = l.split_whitespace().skip(1).take(8).filter_map(|v| v.parse().ok()).collect();
            let total: u64 = v.iter().sum();
            let idle = v.get(3).copied().unwrap_or(0) + v.get(4).copied().unwrap_or(0);
            [total.saturating_sub(idle), total]
        })
        .collect()
}

/// The busy part of each core between two readings of `core_ticks`.
pub(crate) fn core_use(before: &[u64], after: &[u64]) -> Vec<f32> {
    before
        .as_chunks::<2>()
        .0
        .iter()
        .zip(after.as_chunks::<2>().0)
        .map(|(a, b)| (b[0].saturating_sub(a[0]) as f32 / b[1].saturating_sub(a[1]).max(1) as f32).min(1.0))
        .collect()
}

/// The columns and rows that give `n` things on a screen the most room.
pub(crate) fn grid_for(n: usize, w: f32, h: f32) -> (usize, usize) {
    let n = n.max(1);
    (1..=n)
        .map(|c| (c, n.div_ceil(c)))
        .max_by(|a, b| {
            let room = |g: &(usize, usize)| (w / g.0 as f32).min(h / g.1 as f32);
            room(a).total_cmp(&room(b))
        })
        .unwrap_or((1, 1))
}

pub(crate) fn cpu_cores(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let (rows, part) = if SAMPLE.get() {
        let made = [0.62, 0.35, 0.81, 0.22, 0.47, 0.15, 0.7, 0.3, 0.55, 0.12, 0.4, 0.26];
        (vec![made.to_vec(); 2], 1.0)
    } else {
        follow("cores", || core_ticks(&file("/proc/stat")), |a, b, _| core_use(a, b))
    };
    let Some(newest) = rows.last().filter(|r| !r.is_empty()) else {
        let why = if core_ticks(&file("/proc/stat")).is_empty() { "/proc/stat cannot be read" } else { "taking the first reading" };
        return missing(canvas, time, "PROCESSOR CORES", why);
    };
    let n = newest.len();
    // Bars in one row, or in several where there are many cores.
    let lines = if w < h && n > 8 { 2 } else { 1 } * if n > 64 { 3 } else if n > 24 { 2 } else { 1 };
    let per = n.div_ceil(lines);
    let tall = h * 0.66 / lines as f32;
    let slot = (w * 0.9 / per as f32).min(w * 0.12);
    let mut sum = 0.0;
    for i in 0..n {
        let value = latest(&rows, i, part);
        sum += value;
        let (column, line) = (i % per, i / per);
        let x = w / 2.0 + (column as f32 - (per - 1) as f32 / 2.0) * slot;
        let bottom = h * 0.16 + (line + 1) as f32 * tall - tall * 0.16;
        let room = tall * 0.68;
        let wide = slot * 0.62;
        canvas.rect(x - wide / 2.0, bottom - room, wide, room, DIM, 0.8);
        let up = room * value * arrive(time - column as f32 * 0.05);
        let colour = mix(mix(GREEN, GOLD, value * 2.0), [1.0, 0.3, 0.25], value * 2.0 - 1.0);
        // Blocks stacked up to the height reached.
        let block = (room / 20.0).max(3.0);
        let mut y = 0.0;
        while y < up {
            let high = (up - y).min(block - 1.5).max(0.5);
            canvas.rect(x - wide / 2.0, bottom - y - high, wide, high, mix(colour.map(|c| c * 0.45), colour, y / room + 0.3), 1.0);
            y += block;
        }
        canvas.glow(x, bottom - up, wide * 0.9, colour, 0.45 + 0.2 * (time * 2.5 + i as f32).sin());
        canvas.rect(x - wide / 2.0, bottom - up - 2.0, wide, 2.0, [1.0; 3], 0.85);
        if slot > 14.0 {
            label(canvas, &i.to_string(), h * 0.028, x, bottom + 4.0, slot, NOTE);
            if slot > 26.0 {
                label(canvas, &format!("{:.0}%", value * 100.0), h * 0.028, x, bottom - room - h * 0.035, slot * 0.95, [1.0; 3]);
            }
        }
    }
    frame(canvas, "PROCESSOR CORES", &format!("{n} logical cores, {:.0}% busy in all", sum / n as f32 * 100.0));
}

/// Each core's speed now and at most, in kHz, as "now most" pairs.
fn core_speeds() -> String {
    let mut out = String::new();
    for i in 0..1024 {
        let folder = format!("/sys/devices/system/cpu/cpu{i}");
        if !std::path::Path::new(&folder).exists() {
            break;
        }
        let read = |name: &str| file(&format!("{folder}/cpufreq/{name}")).trim().parse::<u64>().ok();
        if let (Some(now), Some(most)) = (read("scaling_cur_freq"), read("cpuinfo_max_freq")) {
            out += &format!("{now} {most} ");
        }
    }
    out
}

pub(crate) fn cpu_speed(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let text = if SAMPLE.get() {
        [3.9, 1.8, 4.2, 2.4, 2.1, 3.1, 1.2, 2.8].iter().map(|g| format!("{} 4400000 ", (g * 1e6) as u64)).collect()
    } else {
        every("cpu-speed", 1, core_speeds)
    };
    let v: Vec<f32> = text.split_whitespace().filter_map(|v| v.parse().ok()).collect();
    let cores = v.as_chunks::<2>().0;
    if cores.is_empty() {
        return missing(canvas, time, "PROCESSOR SPEED", "this computer does not report it");
    }
    let (columns, lines) = grid_for(cores.len(), w * 0.94, h * 0.72);
    let cell = (w * 0.94 / columns as f32).min(h * 0.72 / lines as f32);
    for (i, [now, most]) in cores.iter().enumerate() {
        let x = w / 2.0 + ((i % columns) as f32 - (columns - 1) as f32 / 2.0) * cell;
        let y = h * 0.51 + ((i / columns) as f32 - (lines - 1) as f32 / 2.0) * cell;
        let part = (now / most.max(1.0)).clamp(0.0, 1.0) * arrive(time - i as f32 * 0.04);
        let r = cell * 0.38;
        let colour = mix([0.3, 0.6, 1.0], [1.0, 0.45, 0.8], part);
        // An open dial, three quarters of a circle.
        let at = |t: f32| {
            let a = PI * 0.75 + t * PI * 1.5;
            (x + a.cos() * r, y + a.sin() * r)
        };
        for k in 0..=36 {
            let t = k as f32 / 36.0;
            let p = at(t);
            canvas.dot(p.0, p.1, r * 0.075, if t <= part { colour } else { DIM }, 1.0);
        }
        let tip = at(part);
        canvas.glow(tip.0, tip.1, r * 0.4, colour, 0.7);
        // A spark going round, the faster the core runs the faster it goes.
        let spark = at((time * (0.15 + part * 0.5) + i as f32 * 0.13).fract() * part);
        canvas.dot(spark.0, spark.1, r * 0.05, [1.0; 3], 0.9);
        if cell > 34.0 {
            label(canvas, &format!("{:.1}", now / 1e6), r * 0.48, x, y - r * 0.34, r * 1.5, [1.0; 3]);
            label(canvas, "GHz", r * 0.24, x, y + r * 0.18, r, NOTE);
            label(canvas, &i.to_string(), r * 0.22, x, y + r * 0.66, r, NOTE);
        }
    }
    let most = cores.iter().map(|c| c[1]).fold(0.0, f32::max);
    frame(canvas, "PROCESSOR SPEED", &format!("each core now; the fastest can reach {:.1} GHz", most / 1e6));
}

/// A figure from `/proc/meminfo`, in gigabytes.
fn gigabytes(meminfo: &str, key: &str) -> Option<f32> {
    let line = meminfo.lines().find(|l| l.strip_prefix(key).is_some_and(|r| r.starts_with(':')))?;
    Some(line.split_whitespace().nth(1)?.parse::<f32>().ok()? / 1_048_576.0)
}

/// Gigabytes held by programs and the system, kept as cache, and free.
pub(crate) fn memory_parts(meminfo: &str) -> Option<[f32; 3]> {
    let get = |key| gigabytes(meminfo, key);
    let (total, free) = (get("MemTotal")?, get("MemFree")?);
    let cache = get("Buffers")? + get("Cached")? + get("SReclaimable").unwrap_or(0.0);
    let cache = cache.min(total - free).max(0.0);
    Some([(total - free - cache).max(0.0), cache, free])
}

fn meminfo() -> String {
    if SAMPLE.get() {
        "MemTotal: 16777216 kB\nMemFree: 4194304 kB\nBuffers: 524288 kB\nCached: 4718592 kB\nSReclaimable: 524288 kB\nSwapTotal: 8388608 kB\nSwapFree: 6291456 kB".into()
    } else {
        every("meminfo-more", 2, || file("/proc/meminfo"))
    }
}

pub(crate) fn memory_breakdown(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let Some(parts) = memory_parts(&meminfo()) else {
        return missing(canvas, time, "WHAT THE MEMORY HOLDS", "/proc/meminfo cannot be read");
    };
    let total: f32 = parts.iter().sum::<f32>().max(0.001);
    let colours = [[0.55, 0.45, 1.0], [0.25, 0.8, 0.85], [0.2, 0.22, 0.36]];
    let wide = w > h * 1.25;
    let gap = if wide { h * 0.066 } else { (w * 0.085).min(h * 0.048) };
    let (cx, cy) = if wide { (w * 0.5 - h * 0.34, h * 0.51) } else { (w / 2.0, h * 0.42) };
    // A hundred squares, each a hundredth of all the memory.
    let first = (parts[0] / total * 100.0).round() as usize;
    let second = first + (parts[1] / total * 100.0).round() as usize;
    for i in 0..100 {
        let kind = if i < first { 0 } else if i < second { 1 } else { 2 };
        let x = cx + ((i % 10) as f32 - 4.5) * gap;
        let y = cy + (4.5 - (i / 10) as f32) * gap;
        let shown = smooth(time * 1.8 - i as f32 * 0.018);
        let wave = if kind < 2 { (time * 1.7 - (i % 10 + i / 10) as f32 * 0.45).sin().max(0.0).powi(3) } else { 0.0 };
        let side = gap * 0.8 * shown;
        canvas.rect(x - side / 2.0, y - side / 2.0, side, side, mix(colours[kind], [1.0; 3], wave * 0.3), 1.0);
    }
    for (i, (name, gb)) in ["programs and system", "cache, given back on demand", "free"].iter().zip(parts).enumerate() {
        let colour = if i == 2 { [0.55, 0.6, 0.8] } else { colours[i] };
        if wide {
            let x = w * 0.5 + h * 0.36;
            let y = h * (0.3 + 0.17 * i as f32);
            let room = (w - x + h * 0.2).min(h * 0.6);
            label(canvas, &format!("{gb:.1} GB"), h * 0.075, x, y, room, colour);
            label(canvas, name, h * 0.034, x, y + h * 0.085, room, NOTE);
        } else {
            let y = h * (0.69 + 0.07 * i as f32);
            let short = ["programs", "cache", "free"][i];
            label(canvas, &format!("{short} {gb:.1} GB"), h * 0.045, w / 2.0, y, w * 0.9, colour);
        }
    }
    frame(canvas, "WHAT THE MEMORY HOLDS", &format!("{total:.1} GB in all, one square is 1%"));
}

pub(crate) fn swap_space(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let text = meminfo();
    let (Some(total), Some(free)) = (gigabytes(&text, "SwapTotal"), gigabytes(&text, "SwapFree")) else {
        return missing(canvas, time, "SWAP SPACE", "/proc/meminfo cannot be read");
    };
    if total <= 0.0 {
        return missing(canvas, time, "SWAP SPACE", "no swap space is set up");
    }
    let used = (total - free).max(0.0);
    let part = (used / total).clamp(0.0, 1.0);
    let (x, y, r) = (w / 2.0, h * 0.5, (h * 0.31).min(w * 0.42));
    let teal = [0.2, 0.85, 0.8];
    canvas.glow(x, y, r * 1.4, teal, 0.18);
    canvas.dot(x, y, r + 4.0, [0.45, 0.55, 0.75], 1.0);
    canvas.dot(x, y, r + 1.0, [0.04, 0.05, 0.12], 1.0);
    // A round tank filled to the part in use, with two waves on top.
    let level = y + r - 2.0 * r * part * arrive(time);
    for (speed, lift, colour) in [(1.3, 0.035, teal.map(|c| c * 0.45)), (-1.9, 0.0, teal.map(|c| c * 0.75))] {
        for px in (x - r) as i32..=(x + r) as i32 {
            let half = (r * r - (px as f32 - x).powi(2)).max(0.0).sqrt();
            let surface = level + (px as f32 / r * 4.0 + time * speed).sin() * r * 0.035 - r * lift * part.min(0.1) * 10.0;
            let top = surface.max(y - half);
            if top < y + half && part > 0.0 {
                canvas.rect(px as f32, top, 1.0, y + half - top, colour, 0.9);
            }
        }
    }
    for i in 0..14 {
        let rise = (time * (0.08 + 0.08 * crate::hash(i, 2)) + crate::hash(i, 3)).fract();
        let bx = x + (crate::hash(i, 1) - 0.5) * r * 1.3;
        let by = y + r - rise * r * 2.0;
        if by > level + r * 0.08 && (bx - x).hypot(by - y) < r * 0.95 {
            canvas.dot(bx, by, 1.5 + 2.5 * crate::hash(i, 4), [0.8, 1.0, 1.0], 0.35);
        }
    }
    label(canvas, &format!("{:.0}%", part * 100.0), r * 0.4, x, y - r * 0.26, r * 1.7, [1.0; 3]);
    frame(canvas, "SWAP SPACE", &format!("{used:.1} of {total:.1} GB moved out of memory"));
}

/// Bytes read from and written to the named disks, from `/proc/diskstats`.
pub(crate) fn disk_bytes(stats: &str, whole: impl Fn(&str) -> bool) -> [u64; 2] {
    stats.lines().fold([0, 0], |sum, line| {
        let v: Vec<&str> = line.split_whitespace().collect();
        if v.len() < 10 || !whole(v[2]) {
            return sum;
        }
        let sectors = |i: usize| v[i].parse::<u64>().unwrap_or(0).saturating_mul(512);
        [sum[0] + sectors(5), sum[1] + sectors(9)]
    })
}

/// A rate of bytes in words.
pub(crate) fn per_second(bytes: f32) -> String {
    if bytes >= 1e9 {
        format!("{:.2} GB/s", bytes / 1e9)
    } else if bytes >= 1e6 {
        format!("{:.1} MB/s", bytes / 1e6)
    } else {
        format!("{:.0} kB/s", bytes / 1e3)
    }
}

/// Rises smoothly between made-up readings, for the preview pictures.
fn made_up(base: f32, swing: f32, seed: i32) -> impl Fn(usize) -> f32 {
    move |i| base + swing * crate::art::noise(i as f32 * 0.22, seed as f32 * 3.7)
}

pub(crate) fn disk_activity(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    // Real disks only: loop devices and the like have no device behind them.
    let read = || disk_bytes(&file("/proc/diskstats"), |name| std::path::Path::new(&format!("/sys/block/{name}/device")).exists()).to_vec();
    let (rows, part) = if SAMPLE.get() {
        let (a, b) = (made_up(2e6, 180e6, 1), made_up(1e6, 90e6, 2));
        ((0..KEEP).map(|i| vec![a(i), b(i)]).collect(), 1.0)
    } else {
        follow("disk", read, |a, b, secs| a.iter().zip(b).map(|(a, b)| b.saturating_sub(*a) as f32 / secs).collect())
    };
    if !SAMPLE.get() && !std::path::Path::new("/proc/diskstats").exists() {
        return missing(canvas, time, "DISK ACTIVITY", "/proc/diskstats cannot be read");
    }
    for (i, (name, colour)) in [("reading", GREEN), ("writing", ORANGE)].into_iter().enumerate() {
        let bottom = h * (0.48 + 0.38 * i as f32);
        let top = rows.iter().filter_map(|r| r.get(i)).copied().fold(1e6, f32::max) * 1.15;
        let now = latest(&rows, i, part);
        let figure = if rows.is_empty() { "measuring".to_string() } else { per_second(now) };
        label(canvas, &format!("{name} {figure}"), h * 0.05, w / 2.0, bottom - h * 0.32, w * 0.9, colour);
        graph(canvas, &rows, i, part, top, (w * 0.08, bottom, w * 0.84, h * 0.23), colour);
        // A light that moves along the base line, faster when busier.
        let along = (time * 0.2 + i as f32 * 0.5).fract();
        canvas.glow(w * (0.08 + 0.84 * along), bottom + 1.0, h * 0.02, colour, 0.8);
    }
    frame(canvas, "DISK ACTIVITY", "all disks, over the last minute");
}

/// The share of time that something was held up, over 10, 60 and 300 seconds.
pub(crate) fn pressure_of(text: &str) -> Option<[f32; 3]> {
    let line = text.lines().find(|l| l.starts_with("some "))?;
    let get = |key: &str| line.split_whitespace().find_map(|f| f.strip_prefix(key)?.strip_prefix('=')?.parse::<f32>().ok());
    Some([get("avg10")?, get("avg60")?, get("avg300")?])
}

pub(crate) fn pressure_stall(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let kinds = [("processor", "cpu", BLUE, [2.4, 1.6, 1.1]), ("memory", "memory", [0.8, 0.5, 1.0], [0.3, 0.2, 0.1]), ("disk and other I/O", "io", ORANGE, [6.5, 4.2, 2.8])];
    let found: Vec<Option<[f32; 3]>> = kinds
        .iter()
        .map(|(_, name, _, made)| {
            if SAMPLE.get() {
                return Some(*made);
            }
            let path = match *name {
                "cpu" => "pressure-cpu",
                "memory" => "pressure-memory",
                _ => "pressure-io",
            };
            pressure_of(&every(path, 2, || file(&format!("/proc/pressure/{name}"))))
        })
        .collect();
    if found.iter().all(Option::is_none) {
        return missing(canvas, time, "TIME SPENT WAITING", "this kernel does not report pressure");
    }
    for (i, ((title, _, colour, _), values)) in kinds.iter().zip(found).enumerate() {
        let y = h * (0.19 + 0.23 * i as f32);
        let Some(values) = values else {
            label(canvas, &format!("{title}: not reported"), h * 0.045, w / 2.0, y, w * 0.9, NOTE);
            continue;
        };
        label(canvas, &format!("{title} {:.1}%", values[0]), h * 0.048, w / 2.0, y, w * 0.9, *colour);
        // A travelling wave, taller and quicker the longer the waiting.
        let strain = (values[0] / 100.0).clamp(0.0, 1.0).sqrt() * arrive(time);
        let middle = y + h * 0.105;
        let at = |k: i32| {
            let t = k as f32 / 120.0;
            let envelope = (t * PI).sin();
            let wave = (t * 38.0 - time * (2.0 + strain * 6.0) + i as f32).sin();
            (w * (0.08 + 0.84 * t), middle + wave * envelope * h * (0.006 + 0.045 * strain))
        };
        for k in 0..120 {
            canvas.line(at(k), at(k + 1), 1.4, *colour, 0.9);
        }
        let spot = at(((time * 24.0).rem_euclid(120.0)) as i32);
        canvas.glow(spot.0, spot.1, h * 0.035, *colour, 0.8);
        let longer = format!("1 min {:.1}%   5 min {:.1}%", values[1], values[2]);
        label(canvas, &longer, h * 0.03, w / 2.0, y + h * 0.165, w * 0.9, NOTE);
    }
    frame(canvas, "TIME SPENT WAITING", "share of time some work was held up, last 10 s");
}

/// Interrupts and context switches since start, from `/proc/stat`.
pub(crate) fn kernel_counts(stat: &str) -> Vec<u64> {
    ["intr ", "ctxt "]
        .iter()
        .filter_map(|key| stat.lines().find_map(|l| l.strip_prefix(key))?.split_whitespace().next()?.parse().ok())
        .collect()
}

pub(crate) fn interrupt_pulse(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let (rows, part) = if SAMPLE.get() {
        let (a, b) = (made_up(1800.0, 4200.0, 4), made_up(3500.0, 7000.0, 5));
        ((0..KEEP).map(|i| vec![a(i), b(i)]).collect(), 1.0)
    } else {
        follow("kernel", || kernel_counts(&file("/proc/stat")), |a, b, secs| a.iter().zip(b).map(|(a, b)| b.saturating_sub(*a) as f32 / secs).collect())
    };
    if !SAMPLE.get() && kernel_counts(&every("kernel-there", 30, || file("/proc/stat"))).len() < 2 {
        return missing(canvas, time, "THE KERNEL'S HEARTBEAT", "/proc/stat cannot be read");
    }
    let rose = [1.0, 0.4, 0.55];
    let beat = (time * TAU * 1.1).sin().max(0.0).powi(8);
    canvas.glow(w / 2.0, h * 0.27, h * (0.2 + 0.04 * beat), rose, 0.25 + 0.3 * beat);
    let figure = if rows.is_empty() { "--".to_string() } else { format!("{:.0}", latest(&rows, 0, part)) };
    label(canvas, &figure, h * 0.14, w / 2.0, h * 0.17, w * 0.9, [1.0; 3]);
    label(canvas, "interrupts a second", h * 0.042, w / 2.0, h * 0.34, w * 0.9, rose);
    let top = rows.iter().filter_map(|r| r.first()).copied().fold(100.0, f32::max) * 1.15;
    graph(canvas, &rows, 0, part, top, (w * 0.08, h * 0.74, w * 0.84, h * 0.3), rose);
    let switches = if rows.is_empty() { "measuring".to_string() } else { format!("{:.0} switches between tasks a second", latest(&rows, 1, part)) };
    label(canvas, &switches, h * 0.044, w / 2.0, h * 0.81, w * 0.92, BLUE);
    frame(canvas, "THE KERNEL'S HEARTBEAT", "over the last minute");
}

/// A connector's name without the card it is on: `card1-HDMI-A-1` is `HDMI-A-1`.
pub(crate) fn connector(entry: &str) -> Option<&str> {
    entry.strip_prefix("card")?.split_once('-').map(|(_, name)| name)
}

/// A line for each screen that is plugged in: its connector and best size.
fn screens() -> String {
    let mut found: Vec<String> = std::fs::read_dir("/sys/class/drm")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = connector(&entry.file_name().to_string_lossy())?.to_string();
            let read = |what: &str| file(&entry.path().join(what).to_string_lossy());
            (read("status").trim() == "connected").then(|| format!("{name} {}", read("modes").lines().next().unwrap_or("?")))
        })
        .collect();
    found.sort();
    found.join("\n")
}

pub(crate) fn displays(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    night(canvas, back, time);
    let (w, h) = size(canvas);
    let text = if SAMPLE.get() { "eDP-1 1920x1080\nHDMI-A-1 2560x1440".to_string() } else { every("displays", 5, screens) };
    let found: Vec<(&str, &str)> = text.lines().filter_map(|l| l.split_once(' ')).take(9).collect();
    if found.is_empty() {
        return missing(canvas, time, "SCREENS", "no connected screen is reported");
    }
    let (columns, lines) = grid_for(found.len(), w * 0.94 / 1.5, h * 0.7);
    let (cell_w, cell_h) = (w * 0.94 / columns as f32, h * 0.72 / lines as f32);
    for (i, (name, mode)) in found.iter().enumerate() {
        let x = w / 2.0 + ((i % columns) as f32 - (columns - 1) as f32 / 2.0) * cell_w;
        let y = h * 0.5 + ((i / columns) as f32 - (lines - 1) as f32 / 2.0) * cell_h;
        let shape = mode.split_once('x').and_then(|(a, b)| {
            let b = b.trim_end_matches(|c: char| !c.is_ascii_digit());
            Some(a.parse::<f32>().ok()? / b.parse::<f32>().ok()?.max(1.0))
        });
        let shape = shape.unwrap_or(16.0 / 9.0).clamp(0.4, 3.6);
        let grow = arrive(time - i as f32 * 0.25);
        let wide = (cell_w * 0.82).min(cell_h * 0.56 * shape) * (0.85 + 0.15 * grow);
        let tall = wide / shape;
        let (left, top) = (x - wide / 2.0, y - tall / 2.0 - cell_h * 0.08);
        let colour = rainbow(i as f32 * 0.21 + 0.55);
        canvas.glow(x, top + tall / 2.0, wide * 0.75, colour, 0.22);
        canvas.rect(left - 4.0, top - 4.0, wide + 8.0, tall + 8.0, [0.5, 0.55, 0.7], 1.0);
        // A slow sheen crossing the glass.
        let sheen = (time * 0.25 + i as f32 * 0.4).fract() * 1.6 - 0.3;
        for column in 0..wide as i32 {
            let t = column as f32 / wide;
            let shine = (1.0 - (t - sheen).abs() * 6.0).max(0.0);
            let glass = mix(mix(colour.map(|c| c * 0.16), colour.map(|c| c * 0.42), t), [1.0; 3], shine * 0.2);
            canvas.rect(left + column as f32, top, 1.0, tall, glass, 1.0);
        }
        canvas.rect(x - wide * 0.04, top + tall + 4.0, wide * 0.08, tall * 0.12, [0.4, 0.44, 0.6], 1.0);
        canvas.rect(x - wide * 0.17, top + tall * 1.12 + 4.0, wide * 0.34, 3.0, [0.5, 0.55, 0.7], 1.0);
        label(canvas, mode, tall * 0.2, x, top + tall * 0.38, wide * 0.9, [1.0; 3]);
        label(canvas, name, h * 0.042, x, top + tall * 1.16 + h * 0.025, cell_w * 0.95, NOTE);
    }
    let count = if found.len() == 1 { "one screen connected".to_string() } else { format!("{} screens connected", found.len()) };
    frame(canvas, "SCREENS", &format!("{count}, each at its best size"));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Within `near` seconds of the given moment.
    fn close(got: f64, want: i64, near: f64) -> bool {
        (got - want as f64).abs() < near
    }

    #[test]
    fn the_sky_is_right() {
        assert_eq!(julian(946_728_000.0), 2_451_545.0);
        // Sidereal time at noon UTC on 1 January 2000 was 18:41:50.
        assert_eq!(hours_of(sidereal(946_728_000.0)), (18, 41, 50));
        // Equinoxes and solstices of 2026, in UTC.
        let start = 1_767_225_600.0;
        for (target, want) in [(0.0, 1_774_017_960), (90.0, 1_782_030_240), (180.0, 1_790_121_900), (270.0, 1_797_886_200)] {
            assert!(close(sun_reaches(start, target), want, 1800.0), "{target}: {}", sun_reaches(start, target));
        }
        // At the June solstice the sun stands over the northern tropic.
        assert!((subsolar(1_782_030_240.0).0 - 23.44).abs() < 0.05);
        // At noon UTC it is overhead near the meridian of Greenwich.
        assert!(subsolar(946_728_000.0).1.abs() < 2.0);
        // The earth is seen from the sun opposite to where the sun is seen from here.
        for unix in [946_728_000.0, 1_782_030_240.0] {
            let apart = (planet_at(2, unix).0 - sun_longitude(unix)).rem_euclid(360.0);
            assert!((apart - 180.0).abs() < 1.0, "{apart}");
        }
        assert!((0..8).all(|i| (planet_at(i, 0.0).1 / ORBITS[i].1[0] - 1.0).abs() < 0.25));
    }

    #[test]
    fn the_readings_are_right() {
        assert_eq!(weekend_in(4, 86_399), (false, 1));
        assert_eq!(weekend_in(5, 0), (true, 172_800));
        assert_eq!(weekend_in(0, 0), (false, 432_000));
        let before = core_ticks("cpu  9 9 9 9\ncpu0 10 0 10 70 10 0 0 0 5\nintr 5 1\n");
        assert_eq!(before, [20, 100]);
        assert_eq!(core_use(&before, &[70, 200]), [0.5]);
        let info = "MemTotal: 8388608 kB\nMemFree: 2097152 kB\nBuffers: 0 kB\nCached: 1048576 kB\nSwapCached: 9 kB";
        assert_eq!(memory_parts(info), Some([5.0, 1.0, 2.0]));
        let stats = "8 0 sda 1 0 4 0 1 0 6 0\n7 0 loop0 1 0 8 0 1 0 8 0";
        assert_eq!(disk_bytes(stats, |n| n == "sda"), [2048, 3072]);
        assert_eq!(pressure_of("some avg10=1.50 avg60=0.25 avg300=0.00 total=5\nfull avg10=0"), Some([1.5, 0.25, 0.0]));
        assert_eq!(kernel_counts("cpu 1\nintr 42 0 1\nctxt 7\n"), [42, 7]);
        assert_eq!(connector("card1-HDMI-A-1"), Some("HDMI-A-1"));
        assert_eq!((connector("card1"), connector("version")), (None, None));
        assert_eq!(per_second(2_500_000.0), "2.5 MB/s");
    }
}
