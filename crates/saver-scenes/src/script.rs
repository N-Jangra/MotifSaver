//! More things made of characters.

use crate::anim::{caption, letter, mono, size, sky};
use crate::art::{mix, Backdrop};
use crate::draw::rainbow;
use crate::{hash, Canvas};
use std::f32::consts::{PI, TAU};

const GREEN: [f32; 3] = [0.3, 1.0, 0.55];
const ANY: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ0123456789#$%&*+=?";

fn random(a: i32, b: i32) -> char {
    ANY[(hash(a, b) * (ANY.len() - 1) as f32) as usize] as char
}

const SECRETS: [&str; 5] = ["ACCESS GRANTED", "HAVE A NICE BREAK", "STAY CURIOUS", "DRINK SOME WATER", "SYSTEM IS CALM"];

pub(crate) fn decode(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.0, 0.08, 0.06], [0.0, 0.01, 0.02]);
    let (w, h) = size(canvas);
    for i in 0..220 {
        let tick = (time * 4.0 + hash(i, 1) * 9.0) as i32;
        letter(canvas, random(i, tick), 18, hash(i, 2) * w, hash(i, 3) * h, [0.03, 0.2, 0.12]);
    }
    let turn = (time / 6.0) as i32;
    let part = time / 6.0 - turn as f32;
    let secret = SECRETS[turn as usize % SECRETS.len()];
    let step = (w * 0.9 / 18.0).min(46.0);
    for (i, c) in secret.chars().enumerate() {
        let x = w / 2.0 + (i as f32 - (secret.len() as f32 - 1.0) / 2.0) * step;
        let found = part * 1.8 > (i as f32 + 2.0) / (secret.len() as f32 + 2.0) * (0.7 + 0.3 * hash(turn, i as i32));
        let (c, colour) = if found {
            (c, GREEN)
        } else {
            (random(i as i32, (time * 18.0) as i32), [0.75, 0.85, 0.8])
        };
        canvas.rect(x - step * 0.42, h * 0.5 - 34.0, step * 0.84, 68.0, [0.04, 0.16, 0.12], 0.95);
        letter(canvas, c, (step * 1.1) as u32, x, h * 0.5, colour);
    }
    caption(canvas, "decrypting...", 24, w / 2.0, h * 0.68, [0.3, 0.6, 0.45]);
    canvas.rect(w * 0.3, h * 0.76, w * 0.4, 10.0, [0.05, 0.2, 0.14], 1.0);
    canvas.rect(w * 0.3, h * 0.76, w * 0.4 * (part * 1.8).min(1.0), 10.0, GREEN, 1.0);
}

pub(crate) fn marquee(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.12, 0.02, 0.25], [0.02, 0.02, 0.08]);
    let (w, h) = size(canvas);
    const WORDS: &str = "* MOTIFSAVER * TAKE A BREAK * STRETCH YOUR LEGS * LOOK FAR AWAY ";
    let count = WORDS.len() as f32;
    for (row, (height, speed, size)) in [(0.22, 110.0, 40), (0.5, -170.0, 72), (0.78, 90.0, 40)].into_iter().enumerate() {
        let step = size as f32 * 0.7;
        for (i, c) in WORDS.chars().enumerate() {
            let x = (i as f32 * step - time * speed).rem_euclid(count * step) - step;
            if x > w + step || c == ' ' {
                continue;
            }
            let wave = (x * 0.012 + time * 2.5 + row as f32).sin() * h * 0.06;
            let colour = rainbow(x / w * 0.7 + time * 0.1 + row as f32 * 0.3);
            letter(canvas, c, size, x + 4.0, h * height + wave + 4.0, colour.map(|v| v * 0.3));
            letter(canvas, c, size, x, h * height + wave, colour);
        }
    }
}

pub(crate) fn helix(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.02, 0.05, 0.18], [0.0, 0.01, 0.05]);
    let (w, h) = size(canvas);
    let columns = (w / 34.0) as i32 + 1;
    for i in 0..columns {
        let x = i as f32 * 34.0 + 17.0;
        let angle = i as f32 * 0.33 + time * 1.6;
        let pair = (hash(i, 1) * 4.0) as usize % 4;
        let (a, b) = [('A', 'T'), ('T', 'A'), ('G', 'C'), ('C', 'G')][pair];
        let (y1, y2) = (h / 2.0 + angle.sin() * h * 0.3, h / 2.0 - angle.sin() * h * 0.3);
        canvas.line((x, y1), (x, y2), 1.0, [0.35, 0.45, 0.7], 0.4);
        // The nearer strand is drawn last and larger.
        let mut both = [(a, y1, angle.cos(), [0.3, 0.9, 1.0]), (b, y2, -angle.cos(), [1.0, 0.45, 0.7])];
        both.sort_by(|p, q| p.2.total_cmp(&q.2));
        for (c, y, near, colour) in both {
            let shade = 0.65 + near * 0.35;
            canvas.glow(x, y, 16.0 + near * 7.0, colour, 0.35 * shade);
            letter(canvas, c, (26.0 + near * 9.0) as u32, x, y, colour.map(|v| v * shade));
        }
    }
}

pub(crate) fn globe(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    let (w, h) = size(canvas);
    let radius = h * 0.4;
    back.lay(canvas, 1, |canvas| {
        canvas.paint(|_, y| mix([0.01, 0.02, 0.1], [0.04, 0.0, 0.1], y));
        for i in 0..300 {
            canvas.dot(hash(i, 1) * w, hash(i, 2) * h, 0.4 + hash(i, 3) * 0.7, [0.8; 3], 0.5);
        }
        canvas.glow(w / 2.0, h / 2.0, radius * 1.35, [0.15, 0.4, 0.9], 0.6);
    });
    for row in 1..20 {
        let lat = row as f32 / 20.0 * PI - PI / 2.0;
        let around = (lat.cos() * 46.0) as i32;
        for k in 0..around {
            let lon = k as f32 / around as f32 * TAU + time * 0.5;
            let z = lat.cos() * lon.cos();
            if z < 0.0 {
                continue;
            }
            let x = w / 2.0 + lat.cos() * lon.sin() * radius;
            let y = h / 2.0 + lat.sin() * radius;
            // Land is wherever the noise runs high.
            let still = k as f32 / around as f32;
            let land = (still * TAU * 2.0).sin() + (lat * 5.0 + still * 17.0).cos() + (still * 31.0 + lat * 2.0).sin() * 0.6 > 0.5;
            let (c, colour) = if land { ('#', [0.35, 1.0, 0.45]) } else { ('.', [0.3, 0.6, 1.0]) };
            letter(canvas, c, 17, x, y, colour.map(|v| v * (0.35 + 0.65 * z)));
        }
    }
}

pub(crate) fn donut(time: f32, canvas: &mut Canvas, _: &mut Backdrop) {
    let (w, h) = size(canvas);
    canvas.clear([0.02, 0.01, 0.05]);
    let (cols, rows) = (58usize, 34usize);
    let cell = h / rows as f32;
    let mut depth = vec![0.0f32; cols * rows];
    let mut lit = vec![-1.0f32; cols * rows];
    let (sa, ca) = (time * 0.9).sin_cos();
    let (sb, cb) = (time * 0.45).sin_cos();
    for i in 0..90 {
        let (sj, cj) = (i as f32 / 90.0 * TAU).sin_cos();
        for k in 0..240 {
            let (si, ci) = (k as f32 / 240.0 * TAU).sin_cos();
            let ring = cj + 2.0;
            let near = 1.0 / (si * ring * sa + sj * ca + 5.0);
            let t = si * ring * ca - sj * sa;
            let x = (cols as f32 / 2.0 + cols as f32 * 0.62 * near * (ci * ring * cb - t * sb)) as i32;
            let y = (rows as f32 / 2.0 + rows as f32 * 1.05 * near * (ci * ring * sb + t * cb)) as i32;
            if x < 0 || y < 0 || x >= cols as i32 || y >= rows as i32 {
                continue;
            }
            let at = y as usize * cols + x as usize;
            if near > depth[at] {
                depth[at] = near;
                lit[at] = (sj * sa - si * cj * ca) * cb - si * cj * sa - sj * ca - ci * cj * sb;
            }
        }
    }
    let left = w / 2.0 - cols as f32 * cell / 2.0;
    for (at, &light) in lit.iter().enumerate().filter(|(at, _)| depth[*at] > 0.0) {
        let shade = (light / 1.42).clamp(0.0, 1.0);
        let c = b".,-~:;=!*#$@"[(shade * 11.0) as usize] as char;
        let (x, y) = ((at % cols) as f32, (at / cols) as f32);
        let colour = mix([0.45, 0.15, 0.6], [1.0, 0.85, 0.35], shade);
        letter(canvas, c, (cell * 1.35) as u32, left + (x + 0.5) * cell, (y + 0.5) * cell, colour);
    }
}

pub(crate) fn terminal(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.04, 0.06, 0.08], [0.0, 0.01, 0.02]);
    let (w, h) = size(canvas);
    const DOING: [&str; 10] = [
        "Loading kernel modules", "Mounting file systems", "Starting network service", "Checking the disks",
        "Brewing coffee", "Indexing your pictures", "Counting the stars", "Warming the graphics card",
        "Feeding the sleeping cat", "Reticulating splines",
    ];
    let rows = (h / 26.0) as i32;
    let written = time * 3.0 + rows as f32 * 0.5;
    let first = (written as i32 - rows + 1).max(0);
    for n in first..=written as i32 {
        let y = 10.0 + (n - first) as f32 * 26.0;
        let line = DOING[(hash(n, 1) * 9.99) as usize];
        let long = if n == written as i32 { (written.fract() * 50.0) as usize } else { 80 };
        let stamp = format!("[{:9.4}]", n as f32 * 0.3137);
        mono(canvas, &stamp, 20, w * 0.04, y, [0.4, 0.45, 0.55]);
        mono(canvas, &line[..line.len().min(long)], 20, w * 0.04 + 140.0, y, [0.8, 0.86, 0.9]);
        if long > line.len() {
            let ok = hash(n, 2) > 0.06;
            let (word, colour) = if ok { ("[  OK  ]", GREEN) } else { ("[ WAIT ]", [1.0, 0.75, 0.2]) };
            mono(canvas, word, 20, w * 0.04 + 500.0, y, colour);
        }
    }
    if (time * 2.0) as i32 % 2 == 0 {
        canvas.rect(w * 0.04, 12.0 + (written as i32 - first + 1) as f32 * 26.0, 11.0, 20.0, GREEN, 1.0);
    }
}

const PI_DIGITS: &str = "314159265358979323846264338327950288419716939937510582097494459230781640628620899862803482534211706798214808651328230664709384460955058223172535940812848111745028410270193852110555964462294895493038196442881097566593344612847564823378678316527120190914564856692346034861045432664821339360726024914127";

pub(crate) fn pi(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.06, 0.02, 0.14], [0.0, 0.0, 0.04]);
    let (w, h) = size(canvas);
    for (i, c) in PI_DIGITS.chars().enumerate() {
        let out = (i as f32 / PI_DIGITS.len() as f32).sqrt();
        let angle = out * 34.0 - time * 0.35;
        let x = w / 2.0 + angle.cos() * out * h * 0.47;
        let y = h / 2.0 + angle.sin() * out * h * 0.47;
        let wave = ((i as f32 * 0.12 - time * 3.0).sin()).max(0.0);
        let colour = mix(rainbow(c as u8 as f32 * 0.1), [1.0; 3], wave * 0.6);
        letter(canvas, c, (14.0 + out * 10.0 + wave * 6.0) as u32, x, y, colour.map(|v| v * (0.55 + wave * 0.45)));
    }
    caption(canvas, "π", 54, w / 2.0 + 4.0, h / 2.0 - 34.0, [1.0, 0.85, 0.4]);
}

const BOARD: [[&str; 4]; 3] = [
    ["DEPARTURES", "NAP TIME    ON TIME", "COFFEE      BOARDING", "DEADLINE    DELAYED"],
    ["ARRIVALS", "GOOD IDEA   LANDED", "LUNCH       DUE NOW", "WEEKEND     ON TIME"],
    ["GATE CHANGE", "MONDAY      CANCELLED", "HOLIDAY     GATE 7", "BUG FIXES   DELAYED"],
];

pub(crate) fn flaps(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.16, 0.17, 0.22], [0.05, 0.05, 0.08]);
    let (w, h) = size(canvas);
    let turn = (time / 7.0) as i32;
    let since = time - turn as f32 * 7.0;
    let cell = (w * 0.94 / 22.0).min(h / 8.0);
    for (row, line) in BOARD[turn as usize % BOARD.len()].iter().enumerate() {
        let mut chars = line.chars();
        for column in 0..22 {
            let c = chars.next().unwrap_or(' ');
            let x = w / 2.0 + (column as f32 - 10.5) * cell;
            let y = h * 0.2 + row as f32 * cell * 1.7;
            canvas.rect(x - cell * 0.46, y - cell * 0.7, cell * 0.92, cell * 1.4, [0.02, 0.02, 0.03], 1.0);
            let flipping = since < 0.4 + column as f32 * 0.09 + row as f32 * 0.2;
            let shown = if flipping { random(column + row as i32 * 22, (time * 16.0) as i32) } else { c };
            let colour = if row == 0 { [1.0, 0.8, 0.25] } else { [0.95; 3] };
            if shown != ' ' {
                letter(canvas, shown, (cell * 1.15) as u32, x, y, colour);
            }
            canvas.rect(x - cell * 0.46, y - 1.0, cell * 0.92, 2.0, [0.0; 3], 0.8);
        }
    }
}

pub(crate) fn morse(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.1, 0.06, 0.02], [0.02, 0.01, 0.01]);
    let (w, h) = size(canvas);
    const SENT: [(char, &str); 10] = [
        ('R', ".-."), ('E', "."), ('S', "..."), ('T', "-"), (' ', ""), ('A', ".-"), (' ', ""), ('B', "-..."), ('I', ".."), ('T', "-"),
    ];
    // The signal as on and off units.
    let mut units = Vec::new();
    let mut starts = Vec::new();
    for (letter, code) in SENT {
        starts.push((units.len(), letter));
        for mark in code.chars() {
            units.extend(std::iter::repeat_n(true, if mark == '.' { 1 } else { 3 }));
            units.push(false);
        }
        units.extend([false; 3]);
    }
    let now = time * 7.0;
    let on = units[now as usize % units.len()];
    let amber = [1.0, 0.72, 0.2];
    canvas.glow(w / 2.0, h * 0.28, h * 0.3, amber, if on { 0.95 } else { 0.08 });
    canvas.sphere(w / 2.0, h * 0.28, h * 0.09, if on { [1.0, 0.85, 0.45] } else { [0.25, 0.18, 0.1] }, (-1.0, -1.0));
    let unit = 14.0;
    for k in -((w / 2.0 / unit) as i32 + 1)..(w / 2.0 / unit) as i32 + 1 {
        let at = now as i32 + k;
        if at >= 0 && units[at as usize % units.len()] {
            let x = w / 2.0 + (k as f32 - now.fract()) * unit;
            let fade = 1.0 - (x - w / 2.0).abs() / (w / 2.0);
            canvas.rect(x, h * 0.55, unit + 1.0, 26.0, amber, fade);
        }
    }
    canvas.rect(w / 2.0 - 2.0, h * 0.52, 4.0, 50.0, [1.0; 3], 0.8);
    let sent = now as usize % units.len();
    let said: String = starts.iter().take_while(|s| s.0 < sent).map(|s| s.1).collect();
    caption(canvas, &said, 64, w / 2.0, h * 0.7, [1.0, 0.9, 0.65]);
}

pub(crate) fn keyboard(time: f32, canvas: &mut Canvas, back: &mut Backdrop) {
    sky(canvas, back, [0.08, 0.08, 0.14], [0.02, 0.02, 0.05]);
    let (w, h) = size(canvas);
    const TEXT: &str = "THE QUICK BROWN FOX JUMPS OVER THE LAZY DOG ";
    let typed = time * 6.0;
    let key = TEXT.as_bytes()[typed as usize % TEXT.len()] as char;
    let cell = (w * 0.9 / 11.0).min(h * 0.14);
    let top = h * 0.4;
    for (row, keys) in ["QWERTYUIOP", "ASDFGHJKL", "ZXCVBNM", " "].into_iter().enumerate() {
        for (i, c) in keys.chars().enumerate() {
            let wide = if c == ' ' { cell * 5.5 } else { cell * 0.9 };
            let x = w / 2.0 + (i as f32 - (keys.len() as f32 - 1.0) / 2.0) * cell;
            let y = top + row as f32 * cell;
            // Keys glow for a moment after being struck.
            let ago = (0..12)
                .find(|&back| TEXT.as_bytes()[(typed as usize + TEXT.len() * 4 - back) % TEXT.len()] as char == c)
                .map_or(12.0, |back| back as f32 + typed.fract());
            let heat = (1.0 - ago / 8.0).max(0.0);
            let lit = rainbow(i as f32 * 0.07 + row as f32 * 0.13 + time * 0.1);
            canvas.glow(x, y, cell * 0.9, lit, heat * 0.8);
            let down = if c == key { 3.0 } else { 0.0 };
            canvas.rect(x - wide / 2.0, y - cell * 0.42 + 5.0, wide, cell * 0.84, [0.02; 3], 1.0);
            canvas.rect(x - wide / 2.0, y - cell * 0.42 + down, wide, cell * 0.84, mix([0.18, 0.19, 0.28], lit, heat), 1.0);
            if c != ' ' {
                letter(canvas, c, (cell * 0.55) as u32, x, y + down, [0.95; 3]);
            }
        }
    }
    let shown: String = (0..24)
        .rev()
        .filter_map(|back| (typed as usize).checked_sub(back).map(|at| TEXT.as_bytes()[at % TEXT.len()] as char))
        .collect();
    caption(canvas, &shown, 34, w / 2.0, h * 0.14, GREEN);
}
