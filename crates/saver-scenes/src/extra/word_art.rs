//! ASCII animations: a picture painted small, then rebuilt out of words.
//!
//! A subject is an ordinary function that paints on a canvas 216 pixels high
//! and 384 wide, black where nothing is. Every frame the picture is read off
//! a grid of characters filled with random words in its colours.

use crate::anim::letter;
use crate::config::Config;
use crate::{hash, pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;

pub(crate) const WIDE: u32 = 384;
pub(crate) const TALL: u32 = 216;
const ROWS: usize = 72;
/// Seconds the words take to arrive, and how long a turn lasts in all.
const BUILD: f32 = 5.0;
const HOLD: f32 = 19.0;

const WORDS: &[&str] = &[
    "amber", "anchor", "aster", "atlas", "aurora", "beacon", "birch", "bloom", "breeze", "brook", "candle", "canyon", "cedar", "cinder",
    "cloud", "clover", "comet", "coral", "cosmos", "crest", "crystal", "dawn", "delta", "dew", "drift", "dune", "dusk", "echo", "ember",
    "fable", "feather", "fern", "fjord", "flame", "flint", "flora", "foam", "forest", "frost", "galaxy", "garden", "glade", "gleam",
    "glow", "grove", "harbor", "haven", "hazel", "heron", "horizon", "indigo", "iris", "island", "ivory", "jade", "jasper", "juniper",
    "kindle", "lagoon", "lantern", "lark", "laurel", "leaf", "light", "lilac", "linen", "lotus", "lunar", "lyric", "maple", "marble",
    "meadow", "mellow", "mist", "moss", "myth", "nebula", "nectar", "north", "nova", "oak", "ocean", "olive", "onyx", "opal", "orbit",
    "orchid", "pearl", "pebble", "petal", "pine", "plume", "polar", "prism", "quartz", "quiet", "quill", "rain", "raven", "reed",
    "reef", "ripple", "river", "rose", "rune", "sable", "saffron", "sage", "salt", "sand", "shade", "shell", "shore", "silk", "silver",
    "sky", "slate", "snow", "solar", "spark", "spire", "spring", "star", "stone", "storm", "summer", "sun", "swift", "thistle",
    "thunder", "tide", "timber", "topaz", "trail", "tulip", "twilight", "umber", "vale", "velvet", "verse", "violet", "wander",
    "wave", "willow", "wind", "wing", "winter", "wish", "wonder", "wren", "yarrow", "zephyr", "zenith",
];

pub(crate) type Art = fn(f32, &mut Canvas);

/// Endless words for one row, no word straight after itself.
fn line(row: usize, long: usize) -> Vec<char> {
    let mut out = Vec::with_capacity(long + 12);
    let mut last = usize::MAX;
    let mut n = 0;
    while out.len() < long {
        let mut pick = (hash(row as i32, n) * WORDS.len() as f32) as usize % WORDS.len();
        if pick == last {
            pick = (pick + 1) % WORDS.len();
        }
        last = pick;
        out.extend(WORDS[pick].chars());
        out.push(' ');
        n += 1;
    }
    out.truncate(long);
    out
}

#[derive(Clone, Copy, PartialEq)]
enum Play {
    Loop,
    Reverse,
    Still,
}

pub(crate) struct Words {
    art: Art,
    play: Play,
    picture: Canvas,
    text: Vec<Vec<char>>,
}

pub(crate) fn scene(art: Art) -> Box<dyn Scene> {
    Box::new(Words { art, play: Play::Loop, picture: Canvas::default(), text: Vec::new() })
}

/// How much of the picture has arrived, and the time the subject is shown at.
fn progress(play: Play, time: f32) -> (f32, f32) {
    let time = if time.is_finite() { time.max(0.0) } else { 0.0 };
    match play {
        Play::Still => (1.0, BUILD),
        // In, a while moving, a short fade, and in again.
        Play::Loop => {
            let turn = BUILD + HOLD;
            let at = time % turn;
            ((at / BUILD).min((turn - at) / 0.8).clamp(0.0, 1.0), time)
        }
        // In, a while moving, then back out the way it came.
        Play::Reverse => {
            let turn = 2.0 * BUILD + HOLD;
            let at = time % turn;
            ((at / BUILD).min((turn - at) / BUILD).clamp(0.0, 1.0), time)
        }
    }
}

impl Scene for Words {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn configure(&mut self, config: &Config) {
        self.play = match config.animation.as_str() {
            "reverse" => Play::Reverse,
            "still" => Play::Still,
            _ => Play::Loop,
        };
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 720);
        self.picture.set_size(WIDE, TALL);
        self.text.clear();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let (w, h) = (canvas.width as f32, canvas.height as f32);
        let tall = h / ROWS as f32;
        let across = tall * 0.6;
        let columns = (w / across) as usize + 1;
        if self.text.first().is_none_or(|row| row.len() != columns) {
            self.text = (0..ROWS).map(|row| line(row, columns)).collect();
        }
        let (built, shown) = progress(self.play, time);
        (self.art)(shown, &mut self.picture);
        canvas.clear([0.008, 0.01, 0.025]);
        // The whole picture, as large as fits, in the middle of the screen.
        let fit = (w / WIDE as f32).min(h / TALL as f32);
        let (left, top) = ((w - WIDE as f32 * fit) / 2.0, (h - TALL as f32 * fit) / 2.0);
        let size = (tall * 1.15).round().max(4.0) as u32;
        for (row, text) in self.text.iter().enumerate() {
            let y = (row as f32 + 0.5) * tall;
            let py = (y - top) / fit;
            if py < 0.0 || py >= TALL as f32 {
                continue;
            }
            for (column, &c) in text.iter().enumerate() {
                let x = (column as f32 + 0.5) * across;
                let px = (x - left) / fit;
                if px < 0.0 || px >= WIDE as f32 {
                    continue;
                }
                let at = (py as usize * WIDE as usize + px as usize) * 4;
                let colour: [f32; 3] = std::array::from_fn(|k| f32::from(self.picture.pixels[at + k]) / 255.0);
                let strength = colour[0].max(colour[1]).max(colour[2]);
                if strength < 0.09 {
                    continue;
                }
                // Lower words arrive first, each a little on its own.
                let turn = (1.0 - y / h) * 0.55 + hash(column as i32, row as i32) * 0.3;
                let come = ((built - turn) / 0.15).clamp(0.0, 1.0);
                if come <= 0.0 {
                    continue;
                }
                // A band of light passes over now and then.
                let wave = if self.play == Play::Still { 0.0 } else { (x / w * 5.0 + y / h * 3.0 - shown * 1.4).sin().max(0.0).powi(8) };
                let lit = come * (1.0 + 0.45 * wave);
                let adrift = 1.0 - come;
                let dx = (hash(row as i32, column as i32) - 0.5) * adrift * across * 8.0;
                // Letters are thin, so they are lifted well above the picture,
                // which shows faintly behind them.
                canvas.rect(x - across / 2.0, y - tall / 2.0, across + 0.5, tall + 0.5, colour, 0.24 * come);
                letter(canvas, c, size, x + dx, y + adrift * adrift * tall * 5.0, colour.map(|v| (v.powf(0.6) * 1.1 * lit + 0.08).min(1.0)));
            }
        }
    }
}
