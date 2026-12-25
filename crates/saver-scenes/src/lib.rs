//! The scenes, and the settings file that chooses between them.
//!
//! A scene paints a small picture for each frame. The renderer draws that
//! picture as characters and adds the scene's animated effect.

mod clock;
mod forms;
mod script;
mod wild;
pub mod config;
mod draw;
mod anim;
mod arcade;
mod art;
mod board;
mod games;
mod glyphs;
pub mod info;
mod things;
pub mod hacks;
mod nature;
mod shapes;
mod glitch;
mod matrix_rain;
mod more;
mod motion;
mod extra;
pub mod playlist;
mod scan;
mod shimmer;
mod sports;
mod wave;

use ascii_core::{AsciiSettings, ColorMode, Effect, FitMode, RampPreset};

pub use draw::rainbow;

pub trait Scene {
    /// Takes up anything in the settings that the scene itself uses.
    fn configure(&mut self, _config: &config::Config) {}
    /// How the picture is shown: as characters, or as it is.
    fn settings(&self) -> AsciiSettings;
    /// Called before the first frame and when the screen changes size.
    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit(width, height);
    }
    /// Paints the picture as it is `time` seconds after the start.
    fn draw(&mut self, time: f32, canvas: &mut Canvas);
}

/// An RGBA picture, much smaller than the screen.
#[derive(Default)]
pub struct Canvas {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Canvas {
    const HEIGHT: u32 = 90;

    /// Takes the shape of a screen of this size.
    pub fn fit(&mut self, width: u32, height: u32) {
        self.fit_rows(width, height, Self::HEIGHT);
    }

    /// The same, with this many rows of pixels.
    pub fn fit_rows(&mut self, width: u32, height: u32, rows: u32) {
        let aspect = width.max(1) as f32 / height.max(1) as f32;
        self.set_size(((rows as f32 * aspect) as u32).clamp(1, rows * 7), rows);
    }

    pub fn set_size(&mut self, width: u32, height: u32) {
        (self.width, self.height) = (width.max(1), height.max(1));
        self.pixels = vec![255; (self.width * self.height * 4) as usize];
    }

    /// Sets every pixel from its position, each axis running from 0 to 1.
    pub fn paint(&mut self, colour: impl Fn(f32, f32) -> [f32; 3]) {
        let (width, height) = (self.width, self.height);
        for (i, pixel) in self.pixels.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let x = (i as u32 % width) as f32 / width as f32;
            let y = (i as u32 / width) as f32 / height as f32;
            let rgb = colour(x, y);
            for (byte, value) in pixel.iter_mut().zip(rgb) {
                *byte = (value.clamp(0.0, 1.0) * 255.0) as u8;
            }
        }
    }
}

/// A repeatable value from 0 to 1 for a pair of whole numbers.
pub(crate) fn hash(x: i32, y: i32) -> f32 {
    let mut n = (x as u32).wrapping_mul(0x8da6_b343) ^ (y as u32).wrapping_mul(0xd816_3841);
    n = (n ^ (n >> 13)).wrapping_mul(0x5bd1_e995);
    ((n ^ (n >> 15)) & 0xffff) as f32 / 65535.0
}

/// The look shared by the scenes; each changes what it needs.
/// For scenes shown as they are painted.
pub(crate) fn pixel_look() -> AsciiSettings {
    AsciiSettings {
        plain_video: true,
        fit_mode: FitMode::Stretch,
        ..AsciiSettings::default()
    }
}

pub(crate) fn look(effect: Effect, ramp: RampPreset, color_mode: ColorMode) -> AsciiSettings {
    AsciiSettings {
        effect,
        ramp,
        color_mode,
        fit_mode: FitMode::Stretch,
        edge_aware: false,
        cell_width_px: 22.0,
        background_rgb: [0.0, 0.0, 0.0],
        bg_tint_mix: 0.0,
        ..AsciiSettings::default()
    }
}

/// `~/.cache/motifsaver`: preview pictures, benchmarks and the last scene.
pub fn cache_dir() -> Option<std::path::PathBuf> {
    let base = std::env::var_os("XDG_CACHE_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".cache")))?;
    Some(base.join("motifsaver"))
}

/// What `list` shows, and how to make each scene.
pub struct Info {
    pub name: &'static str,
    pub group: &'static str,
    pub description: &'static str,
    pub create: fn() -> Box<dyn Scene>,
}

pub const SCENES: &[Info] = &[
    Info { name: "matrix-rain", group: "Characters", description: "Falling green columns", create: || Box::new(matrix_rain::MatrixRain) },
    Info { name: "wave", group: "Characters", description: "Characters rippling", create: || Box::new(wave::Wave) },
    Info { name: "glitch", group: "Characters", description: "Torn, jumping blocks", create: || Box::new(glitch::Glitch) },
    Info { name: "shimmer", group: "Characters", description: "Slow sparkle", create: || Box::new(shimmer::Shimmer) },
    Info { name: "scan", group: "Characters", description: "A bright line sweeping", create: || Box::new(scan::Scan::default()) },
    Info { name: "binary", group: "Characters", description: "Falling ones and zeros", create: || Box::new(glyphs::Binary::default()) },
    Info { name: "hex", group: "Characters", description: "A memory dump scrolling", create: || Box::new(glyphs::Hex::default()) },
    Info { name: "letters", group: "Characters", description: "Letters floating about", create: || Box::new(glyphs::Letters::default()) },
    Info { name: "vortex", group: "Characters", description: "Characters spiralling in", create: || Box::new(more::Vortex::default()) },
    Info { name: "typing", group: "Characters", description: "A program typing itself", create: || Box::new(more::Typing::default()) },
    Info { name: "decode", group: "Characters", description: "A hidden message found", create: || anim::Anim::fine(script::decode) },
    Info { name: "marquee", group: "Characters", description: "Waving banners", create: || anim::Anim::fine(script::marquee) },
    Info { name: "helix", group: "Characters", description: "A double helix of letters", create: || anim::Anim::fine(script::helix) },
    Info { name: "globe", group: "Characters", description: "A turning world of characters", create: || anim::Anim::fine(script::globe) },
    Info { name: "donut", group: "Characters", description: "A spinning ring in ASCII", create: || anim::Anim::fine(script::donut) },
    Info { name: "ascii-sphere", group: "Characters", description: "A rippling ball in ASCII", create: || anim::Anim::fine(extra::ascii_solids::sphere) },
    Info { name: "ascii-heart", group: "Characters", description: "A beating heart in ASCII", create: || anim::Anim::fine(extra::ascii_solids::heart) },
    Info { name: "ascii-knot", group: "Characters", description: "A smooth knot in ASCII", create: || anim::Anim::fine(extra::ascii_solids::knot) },
    Info { name: "ascii-mobius", group: "Characters", description: "A twisted band in ASCII", create: || anim::Anim::fine(extra::ascii_solids::mobius) },
    Info { name: "ascii-shell", group: "Characters", description: "A curled seashell in ASCII", create: || anim::Anim::fine(extra::ascii_solids::shell) },
    Info { name: "ascii-vase", group: "Characters", description: "A shifting vase in ASCII", create: || anim::Anim::fine(extra::ascii_solids::vase) },
    Info { name: "ascii-rings", group: "Characters", description: "Two linked rings in ASCII", create: || anim::Anim::fine(extra::ascii_solids::rings) },
    Info { name: "ascii-planet", group: "Characters", description: "A ringed planet in ASCII", create: || anim::Anim::fine(extra::ascii_solids::planet) },
    Info { name: "terminal", group: "Characters", description: "A computer starting up", create: || anim::Anim::fine(script::terminal) },
    Info { name: "pi", group: "Characters", description: "The digits of pi", create: || anim::Anim::fine(script::pi) },
    Info { name: "flaps", group: "Characters", description: "A departure board", create: || anim::Anim::fine(script::flaps) },
    Info { name: "morse", group: "Characters", description: "Morse code and a lamp", create: || anim::Anim::fine(script::morse) },
    Info { name: "keyboard", group: "Characters", description: "Keys lighting as they type", create: || anim::Anim::fine(script::keyboard) },
    Info { name: "pong", group: "Games", description: "Ping pong, playing itself", create: || Box::new(games::Pong::default()) },
    Info { name: "tennis", group: "Games", description: "A rally over the net", create: || Box::new(games::Tennis) },
    Info { name: "snake", group: "Games", description: "A snake looking for food", create: || Box::new(games::Snake::default()) },
    Info { name: "bricks", group: "Games", description: "A ball clearing a wall", create: || Box::new(games::Bricks::default()) },
    Info { name: "hockey", group: "Games", description: "Air hockey", create: || Box::new(games::Hockey::default()) },
    Info { name: "racing", group: "Games", description: "Dodging traffic", create: || Box::new(games::Racing::default()) },
    Info { name: "maze", group: "Games", description: "From START to END", create: || Box::new(games::Maze::default()) },
    Info { name: "noughts", group: "Games", description: "Noughts and crosses", create: || Box::new(board::Rows::noughts()) },
    Info { name: "four-in-row", group: "Games", description: "Four in a row", create: || Box::new(board::Rows::four()) },
    Info { name: "reversi", group: "Games", description: "Discs turning over", create: || Box::new(board::Reversi::default()) },
    Info { name: "boxes", group: "Games", description: "Dots and boxes", create: || Box::new(board::Boxes::default()) },
    Info { name: "billiards", group: "Games", description: "Balls and pockets", create: || Box::new(sports::Billiards::default()) },
    Info { name: "penalty", group: "Games", description: "Kicks and dives", create: || Box::new(sports::Penalty::default()) },
    Info { name: "hoops", group: "Games", description: "Basketball shots", create: || Box::new(sports::Hoops::default()) },
    Info { name: "lander", group: "Games", description: "Landing on the pad", create: || Box::new(sports::Lander::default()) },
    Info { name: "archery", group: "Games", description: "Arrows at a target", create: || anim::Anim::fine(arcade::archery) },
    Info { name: "bowling", group: "Games", description: "Pins and strikes", create: || anim::Anim::fine(arcade::bowling) },
    Info { name: "darts", group: "Games", description: "Three darts a turn", create: || anim::Anim::fine(arcade::darts) },
    Info { name: "horse-race", group: "Games", description: "Five horses to the post", create: || anim::Anim::fine(arcade::horses) },
    Info { name: "meteor-dodge", group: "Games", description: "A ship among falling rocks", create: || anim::Anim::fine(arcade::meteors) },
    Info { name: "hurdles", group: "Games", description: "A runner clearing hurdles", create: || anim::Anim::fine(arcade::hurdles) },
    Info { name: "fishing", group: "Games", description: "Casting from a boat", create: || anim::Anim::fine(arcade::fishing) },
    Info { name: "balloons", group: "Games", description: "Balloons popping", create: || anim::Anim::fine(arcade::balloons) },
    Info { name: "tug-of-war", group: "Games", description: "Two teams and a rope", create: || anim::Anim::fine(arcade::tug) },
    Info { name: "fruit-catch", group: "Games", description: "A basket under a tree", create: || anim::Anim::fine(arcade::catcher) },
    Info { name: "starfield", group: "Nature", description: "Flying through stars", create: || Box::new(nature::Starfield::default()) },
    Info { name: "snow", group: "Nature", description: "Drifting flakes", create: || Box::new(nature::Snow) },
    Info { name: "rain", group: "Nature", description: "Rain on glass", create: || Box::new(nature::Rain::default()) },
    Info { name: "fireflies", group: "Nature", description: "Soft wandering lights", create: || Box::new(nature::Fireflies) },
    Info { name: "aurora", group: "Nature", description: "Flowing colour curtains", create: || Box::new(nature::Aurora) },
    Info { name: "galaxy", group: "Nature", description: "A spiral of stars turning", create: || Box::new(things::Galaxy::default()) },
    Info { name: "fireworks", group: "Nature", description: "Rockets and sparks", create: || Box::new(things::Fireworks::default()) },
    Info { name: "bubbles", group: "Nature", description: "Bubbles rising", create: || Box::new(things::Bubbles) },
    Info { name: "aquarium", group: "Nature", description: "Fish, weed and bubbles", create: || Box::new(things::Aquarium) },
    Info { name: "sunset", group: "Nature", description: "The sun on the sea", create: || Box::new(things::Sunset) },
    Info { name: "mountains", group: "Nature", description: "Night over the hills", create: || Box::new(things::Mountains::default()) },
    Info { name: "leaves", group: "Nature", description: "Autumn leaves falling", create: || Box::new(things::Leaves) },
    Info { name: "fire", group: "Nature", description: "Flames rising", create: || Box::new(things::Fire::default()) },
    Info { name: "planets", group: "Nature", description: "Planets going round", create: || Box::new(more::Planets::default()) },
    Info { name: "storm", group: "Nature", description: "Rain and lightning", create: || Box::new(more::Storm::default()) },
    Info { name: "ocean", group: "Nature", description: "Waves and a sailing boat", create: || anim::Anim::fine(wild::ocean) },
    Info { name: "volcano", group: "Nature", description: "Lava and ash", create: || anim::Anim::fine(wild::volcano) },
    Info { name: "waterfall", group: "Nature", description: "Water into a pool", create: || anim::Anim::fine(wild::waterfall) },
    Info { name: "butterflies", group: "Nature", description: "Butterflies over flowers", create: || anim::Anim::fine(wild::butterflies) },
    Info { name: "flock", group: "Nature", description: "Birds at sunset", create: || anim::Anim::fine(wild::flock) },
    Info { name: "forest", group: "Nature", description: "Fireflies among pines", create: || anim::Anim::fine(wild::forest) },
    Info { name: "jellyfish", group: "Nature", description: "Drifting in the deep", create: || anim::Anim::fine(wild::jellyfish) },
    Info { name: "desert", group: "Nature", description: "Camels on the dunes", create: || anim::Anim::fine(wild::desert) },
    Info { name: "lighthouse", group: "Nature", description: "A beam over the sea", create: || anim::Anim::fine(wild::lighthouse) },
    Info { name: "meadow", group: "Nature", description: "Grass under a rainbow", create: || anim::Anim::fine(wild::meadow) },
    Info { name: "pipes", group: "Shapes", description: "Pipes growing across the screen", create: || Box::new(shapes::Pipes::default()) },
    Info { name: "plasma", group: "Shapes", description: "Shifting colour fields", create: || Box::new(shapes::Plasma) },
    Info { name: "fractal", group: "Shapes", description: "Endless zoom", create: || Box::new(shapes::Fractal) },
    Info { name: "life", group: "Shapes", description: "Cells living and dying", create: || Box::new(shapes::Life::default()) },
    Info { name: "tunnel", group: "Shapes", description: "Flying down a tube", create: || Box::new(things::Tunnel) },
    Info { name: "solids", group: "Shapes", description: "3D shapes tumbling", create: || Box::new(things::Solids) },
    Info { name: "balls", group: "Shapes", description: "Balls bouncing around", create: || Box::new(things::Balls) },
    Info { name: "lissajous", group: "Shapes", description: "Looping curves", create: || Box::new(things::Lissajous) },
    Info { name: "spirograph", group: "Shapes", description: "Gear drawings", create: || Box::new(things::Spirograph) },
    Info { name: "kaleidoscope", group: "Shapes", description: "Mirrored colours", create: || Box::new(things::Kaleidoscope) },
    Info { name: "hexagons", group: "Shapes", description: "A pulsing honeycomb", create: || Box::new(things::Hexagons) },
    Info { name: "cubes", group: "Shapes", description: "A rolling floor of cubes", create: || Box::new(more::Cubes) },
    Info { name: "tree", group: "Shapes", description: "A branching tree growing", create: || Box::new(more::Tree) },
    Info { name: "network", group: "Shapes", description: "Points joining up", create: || Box::new(more::Network) },
    Info { name: "rings", group: "Shapes", description: "Turning rings", create: || Box::new(more::Rings) },
    Info { name: "seeds", group: "Shapes", description: "A sunflower of dots", create: || anim::Anim::fine(forms::seeds) },
    Info { name: "metaballs", group: "Shapes", description: "Blobs that merge", create: || anim::Anim::coarse(forms::metaballs) },
    Info { name: "snowflake", group: "Shapes", description: "A fractal snowflake", create: || anim::Anim::fine(forms::snowflake) },
    Info { name: "harmonograph", group: "Shapes", description: "Pendulum drawings", create: || anim::Anim::fine(forms::harmonograph) },
    Info { name: "epicycles", group: "Shapes", description: "Circles riding circles", create: || anim::Anim::fine(forms::epicycles) },
    Info { name: "cells", group: "Shapes", description: "Shifting stained glass", create: || anim::Anim::coarse(forms::voronoi) },
    Info { name: "ripples", group: "Shapes", description: "Drops on water", create: || anim::Anim::coarse(forms::ripples) },
    Info { name: "gears", group: "Shapes", description: "Wheels in mesh", create: || anim::Anim::fine(forms::gears) },
    Info { name: "triangles", group: "Shapes", description: "Triangles within triangles", create: || anim::Anim::fine(forms::sierpinski) },
    Info { name: "ball-pit", group: "Abstract", description: "Balls filling the screen", create: || Box::new(motion::BallPit::default()) },
    Info { name: "ricochet", group: "Abstract", description: "Balls striking the edges", create: || anim::Anim::fine(motion::ricochet) },
    Info { name: "split-balls", group: "Abstract", description: "One ball becoming many", create: || Box::new(motion::Split::default()) },
    Info { name: "triple-pendulum", group: "Abstract", description: "Three weights, never repeating", create: || Box::new(motion::TriplePendulum::default()) },
    Info { name: "cradle", group: "Abstract", description: "Newton's cradle", create: || anim::Anim::fine(motion::cradle) },
    Info { name: "ribbons", group: "Abstract", description: "Bouncing bands of lines", create: || anim::Anim::fine(motion::ribbons) },
    Info { name: "string-art", group: "Abstract", description: "Threads drawing curves", create: || anim::Anim::fine(motion::string_art) },
    Info { name: "flow-lines", group: "Abstract", description: "Lines drifting on a current", create: || Box::new(motion::FlowLines::default()) },
    Info { name: "squares", group: "Abstract", description: "Squares twisting inwards", create: || anim::Anim::fine(motion::squares) },
    Info { name: "polygons", group: "Abstract", description: "Spinning outlines bouncing", create: || anim::Anim::fine(motion::polygons) },
    Info { name: "warp-grid", group: "Abstract", description: "A net bending", create: || anim::Anim::fine(motion::warp_grid) },
    Info { name: "moire", group: "Abstract", description: "Rings sliding over rings", create: || anim::Anim::coarse(motion::moire) },
    Info { name: "spiral", group: "Abstract", description: "Dotted arms winding", create: || anim::Anim::fine(motion::spiral) },
    Info { name: "starburst", group: "Abstract", description: "Beams with running pulses", create: || anim::Anim::fine(motion::starburst) },
    Info { name: "weave", group: "Abstract", description: "Plaited ribbons of light", create: || anim::Anim::fine(motion::weave) },
    Info { name: "orbits", group: "Abstract", description: "Planets on tilted paths", create: || anim::Anim::fine(motion::orbits) },
    Info { name: "worms", group: "Abstract", description: "Long creatures wandering", create: || anim::Anim::fine(motion::worms) },
    Info { name: "equalizer", group: "Abstract", description: "Bars jumping to a beat", create: || anim::Anim::fine(motion::equalizer) },
    Info { name: "peg-board", group: "Abstract", description: "Balls falling into a bell curve", create: || anim::Anim::fine(motion::peg_board) },
    Info { name: "sort-bars", group: "Abstract", description: "Bars being put in order", create: || Box::new(motion::SortBars::default()) },
    Info { name: "clock", group: "Information", description: "Large time", create: || Box::new(clock::Clock::new(false)) },
    Info { name: "clock-date", group: "Information", description: "Time with the date", create: || Box::new(clock::Clock::new(true)) },
    Info { name: "system", group: "Information", description: "Laptop model, kernel and uptime", create: || Box::new(info::System::default()) },
    Info { name: "analog-clock", group: "Information", description: "A clock with hands", create: || Box::new(info::Analog) },
    Info { name: "calendar", group: "Information", description: "This month", create: || Box::new(info::Calendar::default()) },
    Info { name: "logo", group: "Yours", description: "Your text or picture bouncing", create: || Box::new(shapes::Logo::default()) },
    Info { name: "message", group: "Yours", description: "Your own words", create: || Box::new(info::Message::default()) },
    Info { name: "countdown", group: "Yours", description: "Days until your date", create: || Box::new(info::Countdown::default()) },
    Info { name: "quotes", group: "Yours", description: "Your sayings, in turn", create: || Box::new(info::Quotes::default()) },
    Info { name: "ascii-fire", group: "Characters", description: "Flames of characters", create: || anim::Anim::fine(extra::characters::fire) },
    Info { name: "ascii-cube", group: "Characters", description: "A tumbling cube", create: || anim::Anim::fine(extra::characters::cube) },
    Info { name: "ascii-waves", group: "Characters", description: "A sea of tildes", create: || anim::Anim::fine(extra::characters::waves) },
    Info { name: "ascii-tunnel", group: "Characters", description: "A tunnel of characters", create: || anim::Anim::fine(extra::characters::tunnel) },
    Info { name: "loading-bars", group: "Characters", description: "Bars filling up", create: || anim::Anim::fine(extra::characters::progress) },
    Info { name: "ascii-fireworks", group: "Characters", description: "Rockets of characters", create: || anim::Anim::fine(extra::characters::fireworks) },
    Info { name: "block-clock", group: "Characters", description: "The time in large blocks", create: || anim::Anim::fine(extra::characters::big_digits) },
    Info { name: "word-spiral", group: "Characters", description: "Letters winding outwards", create: || anim::Anim::fine(extra::characters::glyph_spiral) },
    Info { name: "ascii-stars", group: "Characters", description: "Flying through characters", create: || anim::Anim::fine(extra::characters::warp_stars) },
    Info { name: "elements", group: "Characters", description: "The first 36 elements", create: || anim::Anim::fine(extra::characters::elements) },
    Info { name: "stacker", group: "Games", description: "Falling blocks clearing lines", create: || anim::Anim::fine(extra::games::stacker) },
    Info { name: "swarm", group: "Games", description: "A ship against a swarm", create: || anim::Anim::fine(extra::games::swarm) },
    Info { name: "flyer", group: "Games", description: "A bird through gaps", create: || anim::Anim::fine(extra::games::flyer) },
    Info { name: "minesweeper", group: "Games", description: "Mines found by numbers", create: || anim::Anim::fine(extra::games::minesweeper) },
    Info { name: "tile-merge", group: "Games", description: "Tiles joining into larger ones", create: || anim::Anim::fine(extra::games::tile_merge) },
    Info { name: "memory-match", group: "Games", description: "Cards paired up", create: || anim::Anim::fine(extra::games::memory_match) },
    Info { name: "fruit-reels", group: "Games", description: "Three spinning reels", create: || anim::Anim::fine(extra::games::fruit_reels) },
    Info { name: "blossom", group: "Nature", description: "Cherry petals falling", create: || anim::Anim::fine(extra::nature::blossom) },
    Info { name: "campfire", group: "Nature", description: "A fire under the stars", create: || anim::Anim::fine(extra::nature::campfire) },
    Info { name: "hot-air", group: "Nature", description: "Hot air balloons", create: || anim::Anim::fine(extra::nature::hot_air) },
    Info { name: "duck-pond", group: "Nature", description: "A duck and ducklings", create: || anim::Anim::fine(extra::nature::duck_pond) },
    Info { name: "whale", group: "Nature", description: "A whale in the deep", create: || anim::Anim::fine(extra::nature::whale) },
    Info { name: "dandelion", group: "Nature", description: "Seeds on the breeze", create: || anim::Anim::fine(extra::nature::dandelion) },
    Info { name: "windmills", group: "Nature", description: "Turbines at evening", create: || anim::Anim::fine(extra::nature::windmills) },
    Info { name: "comet", group: "Nature", description: "A comet crossing the sky", create: || anim::Anim::fine(extra::nature::comet) },
    Info { name: "tornado", group: "Nature", description: "A twister on the plain", create: || anim::Anim::fine(extra::nature::tornado) },
    Info { name: "spider-web", group: "Nature", description: "A spider on its web", create: || anim::Anim::fine(extra::nature::spider_web) },
    Info { name: "wire-globe", group: "Shapes", description: "A sphere of lines", create: || anim::Anim::fine(extra::shapes::wire_globe) },
    Info { name: "torus-knot", group: "Shapes", description: "Knots tied round a ring", create: || anim::Anim::fine(extra::shapes::torus_knot) },
    Info { name: "hypercube", group: "Shapes", description: "A cube in four dimensions", create: || anim::Anim::fine(extra::shapes::hypercube) },
    Info { name: "roses", group: "Shapes", description: "Petalled curves", create: || anim::Anim::fine(extra::shapes::roses) },
    Info { name: "dragon-curve", group: "Shapes", description: "A folded paper fractal", create: || anim::Anim::fine(extra::shapes::dragon) },
    Info { name: "hilbert", group: "Shapes", description: "A line that fills a square", create: || anim::Anim::fine(extra::shapes::hilbert) },
    Info { name: "truchet", group: "Shapes", description: "Turning curved tiles", create: || anim::Anim::coarse(extra::shapes::truchet) },
    Info { name: "superformula", group: "Shapes", description: "Shapes that change their lobes", create: || anim::Anim::fine(extra::shapes::superformula) },
    Info { name: "star-polygons", group: "Shapes", description: "Stars drawn point by point", create: || anim::Anim::fine(extra::shapes::star_polygons) },
    Info { name: "mobius", group: "Shapes", description: "A band with one side", create: || anim::Anim::fine(extra::shapes::mobius) },
    Info { name: "lava-lamp", group: "Abstract", description: "Slow rising blobs", create: || anim::Anim::coarse(extra::patterns::lava_lamp) },
    Info { name: "lorenz", group: "Abstract", description: "The butterfly attractor", create: || anim::Anim::fine(extra::patterns::lorenz) },
    Info { name: "julia", group: "Abstract", description: "A fractal changing shape", create: || anim::Anim::coarse(extra::patterns::julia) },
    Info { name: "interference", group: "Abstract", description: "Waves from three points", create: || anim::Anim::coarse(extra::patterns::interference) },
    Info { name: "automaton", group: "Abstract", description: "Patterns from a simple rule", create: || anim::Anim::fine(extra::patterns::rules) },
    Info { name: "ant-trail", group: "Abstract", description: "Langton's ant", create: || anim::Anim::fine(extra::patterns::ant_trail) },
    Info { name: "contours", group: "Abstract", description: "A moving contour map", create: || anim::Anim::coarse(extra::patterns::contours) },
    Info { name: "chevrons", group: "Abstract", description: "Zigzag bands flowing", create: || anim::Anim::coarse(extra::patterns::chevrons) },
    Info { name: "gravity-wells", group: "Abstract", description: "Dots falling into two wells", create: || anim::Anim::fine(extra::patterns::gravity) },
    Info { name: "phyllo-bloom", group: "Abstract", description: "Petals opening in a spiral", create: || anim::Anim::fine(extra::patterns::bloom) },
    Info { name: "binary-clock", group: "Information", description: "The time in dots", create: || anim::Anim::fine(extra::information::binary_clock) },
    Info { name: "word-clock", group: "Information", description: "The time in words", create: || anim::Anim::fine(extra::information::word_clock) },
    Info { name: "day-progress", group: "Information", description: "How much of today has gone", create: || anim::Anim::fine(extra::information::day_progress) },
    Info { name: "year-progress", group: "Information", description: "How much of the year has gone", create: || anim::Anim::fine(extra::information::year_progress) },
    Info { name: "moon-phase", group: "Information", description: "Tonight's moon", create: || anim::Anim::fine(extra::information::moon) },
    Info { name: "world-clock", group: "Information", description: "Six cities at once", create: || anim::Anim::fine(extra::information::world_clock) },
    Info { name: "battery", group: "Information", description: "Charge left", create: || anim::Anim::fine(extra::information::battery_gauge) },
    Info { name: "memory-use", group: "Information", description: "Memory in use", create: || anim::Anim::fine(extra::information::memory_gauge) },
    Info { name: "cpu-load", group: "Information", description: "How busy the processor is", create: || anim::Anim::fine(extra::information::load) },
    Info { name: "disk-space", group: "Information", description: "Room left on the disk", create: || anim::Anim::fine(extra::information::disk_gauge) },
    Info { name: "name-wave", group: "Yours", description: "Your words riding a wave", create: extra::yours::name_wave_scene },
    Info { name: "neon-sign", group: "Yours", description: "Your message in neon", create: extra::yours::neon_sign_scene },
    Info { name: "typewriter", group: "Yours", description: "Your message being typed", create: extra::yours::typewriter_scene },
    Info { name: "ticker", group: "Yours", description: "Your message scrolling by", create: extra::yours::ticker_scene },
    Info { name: "name-rain", group: "Yours", description: "Your words dropping in", create: extra::yours::name_rain_scene },
    Info { name: "name-orbit", group: "Yours", description: "Your words round a planet", create: extra::yours::name_orbit_scene },
    Info { name: "countdown-ring", group: "Yours", description: "Days left as a ring", create: extra::yours::countdown_ring_scene },
    Info { name: "quote-cards", group: "Yours", description: "Your sayings on cards", create: extra::yours::quote_cards_scene },
    Info { name: "message-balloons", group: "Yours", description: "Your message among balloons", create: extra::yours::balloons_scene },
    Info { name: "name-lights", group: "Yours", description: "Your words in lights", create: extra::yours::name_lights_scene },
    Info { name: "binary-horizon", group: "Generative", description: "Fine threads from a horizon", create: extra::generative::horizon_scene },
    Info { name: "binary-ring", group: "Generative", description: "Threads bursting from a ring", create: extra::generative::ring_scene },
    Info { name: "substrate", group: "Generative", description: "Cracks growing like a city", create: extra::generative::substrate_scene },
    Info { name: "abstractile", group: "Generative", description: "Bevelled bars filling in", create: extra::generative::abstractile_scene },
    Info { name: "braid", group: "Generative", description: "Rings of plaited strands", create: || anim::Anim::fine(extra::generative::braid) },
    Info { name: "wandering-roots", group: "Generative", description: "Paths wandering outwards", create: extra::generative::roots_scene },
    Info { name: "interaggregate", group: "Generative", description: "Marks where circles cross", create: extra::generative::aggregate_scene },
    Info { name: "silk", group: "Generative", description: "Threads carried on a wind", create: extra::generative::silk_scene },
    Info { name: "coral", group: "Generative", description: "A growth of stuck specks", create: extra::generative::coral_scene },
    Info { name: "hopalong", group: "Generative", description: "An orbit dusting patterns", create: extra::generative::hopalong_scene },
    Info { name: "stone-tunnel", group: "Tunnels", description: "Down a brick passage", create: || anim::Anim::coarse(extra::tunnels::stone) },
    Info { name: "block-tube", group: "Tunnels", description: "Plates lining a tube", create: || anim::Anim::fine(extra::tunnels::blocks) },
    Info { name: "wire-tunnel", group: "Tunnels", description: "A bending frame of lines", create: || anim::Anim::fine(extra::tunnels::wire) },
    Info { name: "ring-run", group: "Tunnels", description: "Through glowing hoops", create: || anim::Anim::fine(extra::tunnels::rings) },
    Info { name: "hyperspace", group: "Tunnels", description: "Streaks past at speed", create: || anim::Anim::fine(extra::tunnels::warp) },
    Info { name: "checker-tunnel", group: "Tunnels", description: "Squares rushing by", create: || anim::Anim::coarse(extra::tunnels::checker) },
    Info { name: "hex-tunnel", group: "Tunnels", description: "A six-sided shaft", create: || anim::Anim::coarse(extra::tunnels::hex) },
    Info { name: "magma-tunnel", group: "Tunnels", description: "A cave with glowing cracks", create: || anim::Anim::coarse(extra::tunnels::magma) },
    Info { name: "neon-corridor", group: "Tunnels", description: "A lit square hallway", create: || anim::Anim::coarse(extra::tunnels::corridor) },
    Info { name: "twist-tunnel", group: "Tunnels", description: "Twisting coloured bands", create: || anim::Anim::coarse(extra::tunnels::twist) },
    Info { name: "anaglyph", group: "3D", description: "Depth with red and blue glasses", create: || anim::Anim::fine(extra::solid::anaglyph) },
    Info { name: "cube-wave", group: "3D", description: "Blocks rising in waves", create: || anim::Anim::fine(extra::solid::cube_wave) },
    Info { name: "icosahedron", group: "3D", description: "Twenty faces breathing", create: || anim::Anim::fine(extra::solid::icosahedron) },
    Info { name: "ring-torus", group: "3D", description: "A chequered ring tumbling", create: || anim::Anim::fine(extra::solid::torus) },
    Info { name: "mountain-flight", group: "3D", description: "Flying up a valley", create: || anim::Anim::fine(extra::solid::mountains) },
    Info { name: "cube-swarm", group: "3D", description: "Tumbling cubes coming past", create: || anim::Anim::fine(extra::solid::cube_swarm) },
    Info { name: "menger-sponge", group: "3D", description: "A cube full of holes", create: || anim::Anim::fine(extra::solid::sponge) },
    Info { name: "plumbing", group: "3D", description: "Pipes growing in a box", create: || anim::Anim::fine(extra::solid::plumbing) },
    Info { name: "methane", group: "3D", description: "A turning molecule", create: || anim::Anim::fine(extra::solid::molecule) },
    Info { name: "ripple-sheet", group: "3D", description: "Waves across a surface", create: || anim::Anim::fine(extra::solid::ripple_sheet) },
    Info { name: "demon", group: "Generative", description: "Colours eating one another", create: extra::generative::demon_scene },
    Info { name: "petri", group: "Generative", description: "Colonies filling a dish", create: extra::generative::petri_scene },
    Info { name: "cloud-life", group: "Generative", description: "Life coloured by age", create: extra::generative::cloud_life_scene },
    Info { name: "reaction", group: "Generative", description: "Chemical spots and stripes", create: extra::generative::reaction_scene },
    Info { name: "squiral", group: "Generative", description: "Square spirals packing in", create: extra::generative::squiral_scene },
    Info { name: "ink-blot", group: "Generative", description: "A mirrored blot spreading", create: extra::generative::blot_scene },
    Info { name: "vermiculate", group: "Generative", description: "Curling worm tracks", create: extra::generative::vermiculate_scene },
    Info { name: "hex-trail", group: "Generative", description: "Lines across a honeycomb", create: extra::generative::hex_trail_scene },
    Info { name: "fern", group: "Generative", description: "A fern made of dots", create: extra::generative::fern_scene },
    Info { name: "qix", group: "Abstract", description: "Bouncing shapes with tails", create: || anim::Anim::fine(extra::classics::qix) },
    Info { name: "munching-squares", group: "Abstract", description: "The old bit pattern trick", create: || anim::Anim::coarse(extra::classics::munching) },
    Info { name: "quasicrystal", group: "Abstract", description: "Order that never repeats", create: || anim::Anim::coarse(extra::classics::quasicrystal) },
    Info { name: "voronoi", group: "Abstract", description: "Drifting cells", create: || anim::Anim::coarse(extra::classics::voronoi) },
    Info { name: "cynosure", group: "Abstract", description: "Rectangles piling up", create: || anim::Anim::fine(extra::classics::cynosure) },
    Info { name: "deco", group: "Abstract", description: "Panels halving again", create: || anim::Anim::fine(extra::classics::deco) },
    Info { name: "hypnowheel", group: "Abstract", description: "Spinning spiral bands", create: || anim::Anim::coarse(extra::classics::hypnowheel) },
    Info { name: "rotozoom", group: "Abstract", description: "A pattern turning and zooming", create: || anim::Anim::coarse(extra::classics::rotozoom) },
    Info { name: "marbling", group: "Abstract", description: "Marbled paper on the move", create: || anim::Anim::coarse(extra::classics::marbling) },
    Info { name: "pop-squares", group: "Abstract", description: "Tiles breathing light", create: || anim::Anim::fine(extra::classics::pop_squares) },
    Info { name: "flurry", group: "Abstract", description: "Streams of glowing smoke", create: || anim::Anim::fine(extra::classics::flurry) },
    Info { name: "ridge-lines", group: "Abstract", description: "Stacked radio signals", create: || anim::Anim::fine(extra::classics::ridges) },
    Info { name: "sonar", group: "Abstract", description: "A sweeping radar dish", create: || anim::Anim::fine(extra::classics::sonar) },
    Info { name: "film-leader", group: "Abstract", description: "The old cinema countdown", create: || anim::Anim::fine(extra::classics::film_leader) },
    Info { name: "apollonian", group: "Shapes", description: "Circles packed in circles", create: || anim::Anim::fine(extra::classics::apollonian) },
    Info { name: "eight-queens", group: "Games", description: "The queens puzzle being solved", create: || anim::Anim::fine(extra::classics::queens) },
    Info { name: "tower-of-hanoi", group: "3D", description: "The discs puzzle played out", create: || anim::Anim::fine(extra::solid::hanoi) },
    Info { name: "sierpinski-pyramid", group: "3D", description: "A pyramid of pyramids", create: || anim::Anim::fine(extra::solid::pyramid) },
    Info { name: "geodesic", group: "3D", description: "A dome dividing its faces", create: || anim::Anim::fine(extra::solid::geodesic) },
    Info { name: "klein-bottle", group: "3D", description: "A surface with one side", create: || anim::Anim::fine(extra::solid::klein) },
    Info { name: "fiber-lamp", group: "3D", description: "A lamp of glowing fibres", create: || anim::Anim::fine(extra::solid::fiber_lamp) },
    Info { name: "ascii-aquarium", group: "Characters", description: "Fish made of characters", create: || anim::Anim::fine(extra::characters::aquarium) },
    Info { name: "steam-train", group: "Characters", description: "An engine puffing past", create: || anim::Anim::fine(extra::characters::train) },
    Info { name: "ascii-rocket", group: "Characters", description: "A rocket climbing through stars", create: || anim::Anim::fine(extra::characters::rocket) },
    Info { name: "ascii-city", group: "Characters", description: "A city at night", create: || anim::Anim::fine(extra::characters::city) },
    Info { name: "ascii-dial", group: "Characters", description: "A clock face of characters", create: || anim::Anim::fine(extra::characters::dial) },
    Info { name: "ascii-life", group: "Characters", description: "Life played in symbols", create: || anim::Anim::fine(extra::characters::life_letters) },
    Info { name: "ascii-plasma", group: "Characters", description: "Swirling shades of text", create: || anim::Anim::fine(extra::characters::plasma_letters) },
    Info { name: "dominoes", group: "Games", description: "A line of dominoes falling", create: || anim::Anim::fine(extra::games::dominoes) },
    Info { name: "skee-ball", group: "Games", description: "Rolling for the rings", create: || anim::Anim::fine(extra::games::skee_ball) },
    Info { name: "kinetic-grid", group: "Abstract", description: "Rods turning in a wave", create: || anim::Anim::fine(extra::patterns::kinetic) },
    Info { name: "week-progress", group: "Information", description: "How much of the week has gone", create: || anim::Anim::fine(extra::information::week_progress) },
    Info { name: "month-progress", group: "Information", description: "How much of the month has gone", create: || anim::Anim::fine(extra::information::month_progress) },
    Info { name: "hour-progress", group: "Information", description: "The hour as a ring", create: || anim::Anim::fine(extra::information::hour_progress) },
    Info { name: "unix-time", group: "Information", description: "Seconds since 1970", create: || anim::Anim::fine(extra::information::unix_time) },
    Info { name: "uptime", group: "Information", description: "How long it has been running", create: || anim::Anim::fine(extra::information::uptime) },
    Info { name: "roman-clock", group: "Information", description: "The time in Roman numerals", create: || anim::Anim::fine(extra::information::roman_clock) },
    Info { name: "colour-clock", group: "Information", description: "The time as a colour", create: || anim::Anim::fine(extra::information::colour_clock) },
    Info { name: "ring-clock", group: "Information", description: "Three rings telling the time", create: || anim::Anim::fine(extra::information::ring_clock) },
    Info { name: "network-traffic", group: "Information", description: "Data sent and received", create: || anim::Anim::fine(extra::information::network) },
    Info { name: "temperature", group: "Information", description: "How warm the computer is", create: || anim::Anim::fine(extra::information::temperature) },
    Info { name: "bouncing-name", group: "Yours", description: "Your words bouncing about", create: extra::yours::bouncing_name_scene },
    Info { name: "name-reflection", group: "Yours", description: "Your words over water", create: extra::yours::reflection_scene },
    Info { name: "name-matrix", group: "Yours", description: "Your words in falling code", create: extra::yours::name_matrix_scene },
    Info { name: "marquee-bulbs", group: "Yours", description: "Your message ringed by lamps", create: extra::yours::marquee_bulbs_scene },
    Info { name: "chalkboard", group: "Yours", description: "Your message in chalk", create: extra::yours::chalkboard_scene },
    Info { name: "sticky-note", group: "Yours", description: "Your message on a note", create: extra::yours::sticky_note_scene },
    Info { name: "name-3d", group: "Yours", description: "Your words with depth", create: extra::yours::name_depth_scene },
    Info { name: "quote-scroll", group: "Yours", description: "Your sayings rising", create: extra::yours::quote_scroll_scene },
    Info { name: "countdown-flip", group: "Yours", description: "Days left on flip cards", create: extra::yours::countdown_flip_scene },
    Info { name: "name-confetti", group: "Yours", description: "Your words under confetti", create: extra::yours::name_confetti_scene },
    Info { name: "maze-carver", group: "Generative", description: "A maze being dug", create: extra::generative::maze_carver_scene },
    Info { name: "sandpile", group: "Generative", description: "Grains spilling into patterns", create: extra::generative::sandpile_scene },
    Info { name: "turmites", group: "Generative", description: "Ants painting as they go", create: extra::generative::turmite_scene },
    Info { name: "forest-fire", group: "Generative", description: "Growth, strikes and fire", create: extra::generative::forest_fire_scene },
    Info { name: "mondrian", group: "Generative", description: "Blocks and black lines", create: extra::generative::mondrian_scene },
    Info { name: "lightning", group: "Generative", description: "Forked bolts", create: extra::generative::lightning_scene },
    Info { name: "branching-tree", group: "Generative", description: "A tree forking into blossom", create: extra::generative::branching_scene },
    Info { name: "circle-packing", group: "Generative", description: "Circles filling the gaps", create: extra::generative::packing_scene },
    Info { name: "spirograph-layers", group: "Generative", description: "Wheel drawings piling up", create: extra::generative::spiro_scene },
    Info { name: "drip-painting", group: "Generative", description: "Paint flicked on canvas", create: extra::generative::drip_scene },
    Info { name: "de-jong", group: "Generative", description: "A cloud of strange orbits", create: extra::generative::de_jong_scene },
    Info { name: "clifford", group: "Generative", description: "Silky strange orbits", create: extra::generative::clifford_scene },
    Info { name: "frost", group: "Generative", description: "Ice growing six ways", create: extra::generative::frost_scene },
    Info { name: "percolation", group: "Generative", description: "Water finding a way through", create: extra::generative::percolation_scene },
    Info { name: "circuit-board", group: "Generative", description: "Tracks being laid", create: extra::generative::circuit_scene },
    Info { name: "mosaic", group: "Generative", description: "Triangles being tiled", create: extra::generative::mosaic_scene },
    Info { name: "triangle-tunnel", group: "Tunnels", description: "A three-sided shaft", create: || anim::Anim::coarse(extra::tunnels::triangles) },
    Info { name: "star-tunnel", group: "Tunnels", description: "A star-shaped passage", create: || anim::Anim::coarse(extra::tunnels::starry) },
    Info { name: "ice-cave", group: "Tunnels", description: "A frozen passage", create: || anim::Anim::coarse(extra::tunnels::ice) },
    Info { name: "circuit-tunnel", group: "Tunnels", description: "Through the wiring", create: || anim::Anim::coarse(extra::tunnels::traces) },
    Info { name: "honeycomb-tunnel", group: "Tunnels", description: "Inside a hive", create: || anim::Anim::coarse(extra::tunnels::honeycomb) },
    Info { name: "rainbow-tunnel", group: "Tunnels", description: "Rings of every colour", create: || anim::Anim::coarse(extra::tunnels::spectrum) },
    Info { name: "data-tunnel", group: "Tunnels", description: "Streams of blocks", create: || anim::Anim::coarse(extra::tunnels::data) },
    Info { name: "square-gates", group: "Tunnels", description: "Turning frames", create: || anim::Anim::fine(extra::tunnels::gates) },
    Info { name: "helix-run", group: "Tunnels", description: "Strands of winding lamps", create: || anim::Anim::fine(extra::tunnels::helix_run) },
    Info { name: "rail-tunnel", group: "Tunnels", description: "A train ride underground", create: || anim::Anim::fine(extra::tunnels::rail) },
    Info { name: "nested-octahedra", group: "3D", description: "Shells within shells", create: || anim::Anim::fine(extra::solid::octahedra) },
    Info { name: "gyroscope", group: "3D", description: "Rings within rings", create: || anim::Anim::fine(extra::solid::gyroscope) },
    Info { name: "solar-system", group: "3D", description: "Eight planets going round", create: || anim::Anim::fine(extra::solid::solar_system) },
    Info { name: "dice", group: "3D", description: "Two tumbling dice", create: || anim::Anim::fine(extra::solid::dice) },
    Info { name: "city-flight", group: "3D", description: "Between the towers", create: || anim::Anim::fine(extra::solid::city_flight) },
    Info { name: "spring", group: "3D", description: "A weight on a coil", create: || anim::Anim::fine(extra::solid::spring) },
    Info { name: "point-sphere", group: "3D", description: "A breathing ball of dots", create: || anim::Anim::fine(extra::solid::point_sphere) },
    Info { name: "twisty-cube", group: "3D", description: "A puzzle cube turning", create: || anim::Anim::fine(extra::solid::twisty_cube) },
    Info { name: "cube-spiral", group: "3D", description: "Cubes winding outwards", create: || anim::Anim::fine(extra::solid::cube_spiral) },
    Info { name: "shard-storm", group: "3D", description: "A whirl of triangles", create: || anim::Anim::fine(extra::solid::shards) },
    Info { name: "barrel-tunnel", group: "Tunnels", description: "Inside a long barrel", create: || anim::Anim::coarse(extra::tunnels::barrel) },
    Info { name: "wormhole", group: "Tunnels", description: "Gas and stars swirling", create: || anim::Anim::coarse(extra::tunnels::wormhole) },
    Info { name: "plasma-tube", group: "Tunnels", description: "A shimmering bore", create: || anim::Anim::coarse(extra::tunnels::plasma_tube) },
    Info { name: "zebra-tunnel", group: "Tunnels", description: "Wavy black and white", create: || anim::Anim::coarse(extra::tunnels::zebra) },
    Info { name: "diamond-lattice", group: "Tunnels", description: "A mesh of diamonds", create: || anim::Anim::coarse(extra::tunnels::lattice) },
    Info { name: "sea-tube", group: "Tunnels", description: "A glass way under the sea", create: || anim::Anim::coarse(extra::tunnels::sea_tube) },
    Info { name: "candy-tunnel", group: "Tunnels", description: "Striped like a sweet", create: || anim::Anim::coarse(extra::tunnels::candy) },
    Info { name: "crystal-mine", group: "Tunnels", description: "Gems in the rock", create: || anim::Anim::coarse(extra::tunnels::crystal_mine) },
    Info { name: "hatch-tunnel", group: "Tunnels", description: "A riveted shaft with lamps", create: || anim::Anim::coarse(extra::tunnels::hatch) },
    Info { name: "brick-sewer", group: "Tunnels", description: "An old drain with water", create: || anim::Anim::coarse(extra::tunnels::sewer) },
    Info { name: "hex-gates", group: "Tunnels", description: "Six-sided hoops", create: || anim::Anim::fine(extra::tunnels::hex_gates) },
    Info { name: "star-gates", group: "Tunnels", description: "Star-shaped hoops", create: || anim::Anim::fine(extra::tunnels::star_gates) },
    Info { name: "asteroid-tube", group: "Tunnels", description: "A path through rocks", create: || anim::Anim::fine(extra::tunnels::asteroid_tube) },
    Info { name: "neon-road", group: "Tunnels", description: "A grid road to the sunset", create: || anim::Anim::fine(extra::tunnels::neon_road) },
    Info { name: "octagon-corridor", group: "Tunnels", description: "Panels lighting up", create: || anim::Anim::fine(extra::tunnels::octagon) },
    Info { name: "cube-flight", group: "3D", description: "Through a field of blocks", create: || anim::Anim::fine(extra::solid::cube_flight) },
    Info { name: "chain-links", group: "3D", description: "A loop of linked rings", create: || anim::Anim::fine(extra::solid::chain) },
    Info { name: "saturn", group: "3D", description: "A ringed planet and moon", create: || anim::Anim::fine(extra::solid::saturn) },
    Info { name: "pyramid-desert", group: "3D", description: "Passing the pyramids", create: || anim::Anim::fine(extra::solid::pyramids) },
    Info { name: "carousel", group: "3D", description: "Horses going round", create: || anim::Anim::fine(extra::solid::carousel) },
    Info { name: "spiral-stairs", group: "3D", description: "An endless stairway", create: || anim::Anim::fine(extra::solid::stairs) },
    Info { name: "engine-pistons", group: "3D", description: "Four pistons at work", create: || anim::Anim::fine(extra::solid::pistons) },
    Info { name: "trefoil", group: "3D", description: "A thick knotted tube", create: || anim::Anim::fine(extra::solid::trefoil) },
    Info { name: "crystal-cluster", group: "3D", description: "A glowing cluster", create: || anim::Anim::fine(extra::solid::crystals) },
    Info { name: "glass-box", group: "3D", description: "Balls bouncing in a box", create: || anim::Anim::fine(extra::solid::box_balls) },
    Info { name: "gem-swap", group: "Games", description: "Jewels swapped into rows", create: || anim::Anim::fine(extra::more_games::gem_swap) },
    Info { name: "bubble-cannon", group: "Games", description: "Bubbles shot into clusters", create: || anim::Anim::fine(extra::more_games::bubble_cannon) },
    Info { name: "pinball", group: "Games", description: "Bumpers and flippers", create: || anim::Anim::fine(extra::more_games::pinball) },
    Info { name: "tower-guard", group: "Games", description: "Towers holding a road", create: || anim::Anim::fine(extra::more_games::tower_guard) },
    Info { name: "mini-golf", group: "Games", description: "Putting past the obstacles", create: || anim::Anim::fine(extra::more_games::mini_golf) },
    Info { name: "road-crossing", group: "Games", description: "A chick dodging traffic", create: || anim::Anim::fine(extra::more_games::road_crossing) },
    Info { name: "curling", group: "Games", description: "Stones sliding to the house", create: || anim::Anim::fine(extra::more_games::curling) },
    Info { name: "crate-push", group: "Games", description: "Crates pushed into place", create: || anim::Anim::fine(extra::more_games::crate_push) },
    Info { name: "slalom", group: "Games", description: "A skier through the gates", create: || anim::Anim::fine(extra::more_games::slalom) },
    Info { name: "trail-duel", group: "Games", description: "Two light trails closing in", create: || anim::Anim::fine(extra::more_games::trail_duel) },
    Info { name: "koi-pond", group: "Nature", description: "Koi circling under lilies", create: || anim::Anim::fine(extra::more_nature::koi_pond) },
    Info { name: "moonlit-lake", group: "Nature", description: "A lantern boat on still water", create: || anim::Anim::fine(extra::more_nature::moonlit_lake) },
    Info { name: "misty-peaks", group: "Nature", description: "Sunrise over misted ranges", create: || anim::Anim::fine(extra::more_nature::misty_peaks) },
    Info { name: "bamboo-grove", group: "Nature", description: "Bamboo swaying in shafts of light", create: || anim::Anim::fine(extra::more_nature::bamboo_grove) },
    Info { name: "sea-turtle", group: "Nature", description: "A turtle gliding over coral", create: || anim::Anim::fine(extra::more_nature::sea_turtle) },
    Info { name: "wheat-field", group: "Nature", description: "Wind running through wheat", create: || anim::Anim::fine(extra::more_nature::wheat_field) },
    Info { name: "icebergs", group: "Nature", description: "Penguins among drifting ice", create: || anim::Anim::fine(extra::more_nature::icebergs) },
    Info { name: "savanna", group: "Nature", description: "Giraffes walking at sunset", create: || anim::Anim::fine(extra::more_nature::savanna) },
    Info { name: "dragonflies", group: "Nature", description: "Dragonflies darting over a pond", create: || anim::Anim::fine(extra::more_nature::dragonflies) },
    Info { name: "geyser", group: "Nature", description: "A hot spring erupting", create: || anim::Anim::fine(extra::more_nature::geyser) },
    Info { name: "pearl-torus", group: "Shapes", description: "An iridescent ring turning", create: || anim::Anim::fine(extra::more_shapes::pearl_torus) },
    Info { name: "twisted-torus", group: "Shapes", description: "A three-sided ring twisting", create: || anim::Anim::fine(extra::more_shapes::twisted_torus) },
    Info { name: "liquid-orb", group: "Shapes", description: "A ball of rippling colour", create: || anim::Anim::fine(extra::more_shapes::liquid_orb) },
    Info { name: "supershape", group: "Shapes", description: "A solid that changes its lobes", create: || anim::Anim::fine(extra::more_shapes::supershape) },
    Info { name: "satin-knot", group: "Shapes", description: "A glossy knot turning", create: || anim::Anim::fine(extra::more_shapes::satin_knot) },
    Info { name: "pearl-shell", group: "Shapes", description: "A spiral seashell", create: || anim::Anim::fine(extra::more_shapes::pearl_shell) },
    Info { name: "gimbal-rings", group: "Shapes", description: "Rings turning round a light", create: || anim::Anim::fine(extra::more_shapes::gimbal_rings) },
    Info { name: "dot-swell", group: "Shapes", description: "Waves in a field of dots", create: || anim::Anim::fine(extra::more_shapes::dot_swell) },
    Info { name: "point-morph", group: "Shapes", description: "Points flowing between shapes", create: || anim::Anim::fine(extra::more_shapes::point_morph) },
    Info { name: "neon-bloom", group: "Shapes", description: "Glowing hexagons unfolding", create: || anim::Anim::fine(extra::more_shapes::neon_bloom) },
    Info { name: "flow-field", group: "Generative", description: "Ribbons on one current", create: extra::more_generative::flow_field_scene },
    Info { name: "watercolour", group: "Generative", description: "Washes of paint layering", create: extra::more_generative::watercolour_scene },
    Info { name: "guilloche", group: "Generative", description: "Bank note lace engraving", create: extra::more_generative::guilloche_scene },
    Info { name: "wood-rings", group: "Generative", description: "A log growing year by year", create: extra::more_generative::wood_rings_scene },
    Info { name: "folding-coral", group: "Generative", description: "A line folding as it grows", create: extra::more_generative::fold_scene },
    Info { name: "leaf-veins", group: "Generative", description: "Veins spreading in a leaf", create: extra::more_generative::leaf_veins_scene },
    Info { name: "ink-ridges", group: "Generative", description: "Mountains brushed in ink", create: extra::more_generative::ink_ridges_scene },
    Info { name: "penrose-tiles", group: "Generative", description: "Tiles that never repeat", create: extra::more_generative::penrose_scene },
    Info { name: "light-loom", group: "Generative", description: "Threads of light weaving", create: extra::more_generative::light_loom_scene },
    Info { name: "slime-mould", group: "Generative", description: "Living cells finding paths", create: extra::more_generative::slime_scene },
    Info { name: "torii-path", group: "Tunnels", description: "Red gates over a stone path", create: || anim::Anim::fine(extra::more_tunnels::torii_path) },
    Info { name: "highway-tunnel", group: "Tunnels", description: "Traffic under a mountain", create: || anim::Anim::fine(extra::more_tunnels::highway_tunnel) },
    Info { name: "book-well", group: "Tunnels", description: "Falling past bookshelves", create: || anim::Anim::coarse(extra::more_tunnels::book_well) },
    Info { name: "trench-run", group: "Tunnels", description: "Racing down a space trench", create: || anim::Anim::fine(extra::more_tunnels::trench_run) },
    Info { name: "slot-canyon", group: "Tunnels", description: "Between walls of red rock", create: || anim::Anim::coarse(extra::more_tunnels::slot_canyon) },
    Info { name: "whale-ribs", group: "Tunnels", description: "Swimming through great bones", create: || anim::Anim::fine(extra::more_tunnels::whale_ribs) },
    Info { name: "blood-stream", group: "Tunnels", description: "Red cells along a vessel", create: || anim::Anim::coarse(extra::more_tunnels::blood_stream) },
    Info { name: "cloud-passage", group: "Tunnels", description: "Through clouds to the sun", create: || anim::Anim::coarse(extra::more_tunnels::cloud_passage) },
    Info { name: "glowworm-cave", group: "Tunnels", description: "A cave river lit by glow-worms", create: || anim::Anim::coarse(extra::more_tunnels::glowworm_cave) },
    Info { name: "dust-funnel", group: "Tunnels", description: "A rolling weave of light", create: || anim::Anim::fine(extra::more_tunnels::dust_funnel) },
    Info { name: "hourglass", group: "3D", description: "Sand running through glass", create: || anim::Anim::fine(extra::more_3d::hourglass) },
    Info { name: "marble-run", group: "3D", description: "Marbles down a spiral track", create: || anim::Anim::fine(extra::more_3d::marble_run) },
    Info { name: "pin-art", group: "3D", description: "Shapes pressed into pins", create: || anim::Anim::fine(extra::more_3d::pin_art) },
    Info { name: "floating-isle", group: "3D", description: "A block island in the sky", create: || anim::Anim::fine(extra::more_3d::voxel_island) },
    Info { name: "ferris-wheel", group: "3D", description: "A lit wheel at dusk", create: || anim::Anim::fine(extra::more_3d::ferris_wheel) },
    Info { name: "kinetic-mobile", group: "3D", description: "Hanging shapes slowly turning", create: || anim::Anim::fine(extra::more_3d::kinetic_mobile) },
    Info { name: "pendulum-wave", group: "3D", description: "Pendulums drifting in and out of step", create: || anim::Anim::fine(extra::more_3d::pendulum_wave) },
    Info { name: "potters-wheel", group: "3D", description: "Clay taking shape on a wheel", create: || anim::Anim::fine(extra::more_3d::potters_wheel) },
    Info { name: "satellite", group: "3D", description: "A spacecraft over a planet", create: || anim::Anim::fine(extra::more_3d::satellite) },
    Info { name: "jelly-cube", group: "3D", description: "A wobbling jelly that hops", create: || anim::Anim::fine(extra::more_3d::jelly_cube) },
    Info { name: "origami-cranes", group: "3D", description: "Paper cranes on the wing", create: || anim::Anim::fine(extra::more_3d::origami_cranes) },
    Info { name: "chess-opening", group: "3D", description: "An opening played on a board", create: || anim::Anim::fine(extra::more_3d::chess_opening) },
    Info { name: "xylophone", group: "3D", description: "Balls playing coloured bars", create: || anim::Anim::fine(extra::more_3d::xylophone) },
    Info { name: "lantern-rise", group: "3D", description: "Sky lanterns over a lake", create: || anim::Anim::fine(extra::more_3d::lantern_rise) },
    Info { name: "black-hole", group: "3D", description: "Light bent round a black hole", create: || anim::Anim::coarse(extra::more_3d::black_hole) },
    Info { name: "wisteria-walk", group: "Tunnels", description: "Arches hung with blossom", create: || anim::Anim::fine(extra::more_tunnels_abstract::wisteria_walk) },
    Info { name: "glass-nave", group: "Tunnels", description: "A hall of stained glass", create: || anim::Anim::coarse(extra::more_tunnels_abstract::glass_nave) },
    Info { name: "water-slide", group: "Tunnels", description: "Splashing down a flume", create: || anim::Anim::coarse(extra::more_tunnels_abstract::water_slide) },
    Info { name: "mushroom-burrow", group: "Tunnels", description: "A burrow lit by toadstools", create: || anim::Anim::coarse(extra::more_tunnels_abstract::mushroom_burrow) },
    Info { name: "iris-gates", group: "Tunnels", description: "Bladed doors opening ahead", create: || anim::Anim::coarse(extra::more_tunnels_abstract::iris_gates) },
    Info { name: "soap-film", group: "Abstract", description: "Swirling rainbow skin", create: || anim::Anim::coarse(extra::more_tunnels_abstract::soap_film) },
    Info { name: "bokeh-drift", group: "Abstract", description: "Soft lights out of focus", create: || anim::Anim::fine(extra::more_tunnels_abstract::bokeh_drift) },
    Info { name: "paper-waves", group: "Abstract", description: "Rolling layers of cut paper", create: || anim::Anim::fine(extra::more_tunnels_abstract::paper_waves) },
    Info { name: "swing-chorus", group: "Abstract", description: "Pendulums falling in and out of step", create: || anim::Anim::fine(extra::more_tunnels_abstract::pendulum_wave) },
    Info { name: "arc-dance", group: "Abstract", description: "Turning arcs of colour", create: || anim::Anim::fine(extra::more_tunnels_abstract::arc_dance) },
    Info { name: "ribbon-sphere", group: "Shapes", description: "Twisting ribbons round a light", create: || anim::Anim::fine(extra::more_shapes_nature::ribbon_sphere) },
    Info { name: "cut-gem", group: "Shapes", description: "A brilliant jewel turning", create: || anim::Anim::fine(extra::more_shapes_nature::cut_gem) },
    Info { name: "bead-swing", group: "Shapes", description: "Swinging beads falling in and out of step", create: || anim::Anim::fine(extra::more_shapes_nature::pendulum_wave) },
    Info { name: "twist-stack", group: "Shapes", description: "A tower of tiles twisting", create: || anim::Anim::fine(extra::more_shapes_nature::twist_stack) },
    Info { name: "circle-bloom", group: "Shapes", description: "Circles of light opening like a flower", create: || anim::Anim::fine(extra::more_shapes_nature::circle_bloom) },
    Info { name: "peacock", group: "Nature", description: "A peacock showing its tail", create: || anim::Anim::fine(extra::more_shapes_nature::peacock) },
    Info { name: "hummingbird", group: "Nature", description: "A hummingbird among flowers", create: || anim::Anim::fine(extra::more_shapes_nature::hummingbird) },
    Info { name: "solar-eclipse", group: "Nature", description: "The moon covering the sun", create: || anim::Anim::fine(extra::more_shapes_nature::solar_eclipse) },
    Info { name: "octopus", group: "Nature", description: "An octopus in the blue", create: || anim::Anim::fine(extra::more_shapes_nature::octopus) },
    Info { name: "snow-cabin", group: "Nature", description: "A lit cabin in falling snow", create: || anim::Anim::fine(extra::more_shapes_nature::snow_cabin) },
    Info { name: "ascii-octopus", group: "Characters", description: "An octopus waving its arms", create: || anim::Anim::fine(extra::more_characters::octopus) },
    Info { name: "ascii-owl", group: "Characters", description: "An owl watching by moonlight", create: || anim::Anim::fine(extra::more_characters::owl) },
    Info { name: "ascii-cat", group: "Characters", description: "A cat sitting on a wall", create: || anim::Anim::fine(extra::more_characters::cat) },
    Info { name: "ascii-dragon", group: "Characters", description: "A dragon winding through clouds", create: || anim::Anim::fine(extra::more_characters::dragon) },
    Info { name: "ascii-ghost", group: "Characters", description: "A friendly ghost with a lantern", create: || anim::Anim::fine(extra::more_characters::ghost) },
    Info { name: "word-heart", group: "ASCII animations", description: "A beating heart", create: || extra::word_art::scene(extra::word_art_a::heart) },
    Info { name: "word-manta-ray", group: "ASCII animations", description: "A manta ray gliding over coral", create: || extra::word_art::scene(extra::word_art_b::manta_ray) },
    Info { name: "word-jellyfish", group: "ASCII animations", description: "A pulsing jellyfish", create: || extra::word_art::scene(extra::word_art_b::jellyfish) },
    Info { name: "word-phoenix", group: "ASCII animations", description: "A phoenix on burning wings", create: || extra::word_art::scene(extra::word_art_b::phoenix) },
    Info { name: "word-flower", group: "ASCII animations", description: "A slowly turning flower", create: || extra::word_art::scene(extra::word_art_b::flower) },
    Info { name: "word-butterfly", group: "ASCII animations", description: "A blue butterfly", create: || extra::word_art::scene(extra::word_art_b::butterfly) },
    Info { name: "word-swan", group: "ASCII animations", description: "A swan on moonlit water", create: || extra::word_art::scene(extra::word_art_b::swan) },
    Info { name: "word-universe", group: "ASCII animations", description: "A spiral galaxy", create: || extra::word_art::scene(extra::word_art_b::universe) },
    Info { name: "word-aurora", group: "ASCII animations", description: "Northern lights over mountains", create: || extra::word_art::scene(extra::word_art_b::aurora) },
    Info { name: "word-black-hole", group: "ASCII animations", description: "A black hole and its disc", create: || extra::word_art::scene(extra::word_art_b::black_hole) },
    Info { name: "word-compass", group: "ASCII animations", description: "A brass compass", create: || extra::word_art::scene(extra::word_art_b::compass) },
    Info { name: "word-crane", group: "ASCII animations", description: "A paper crane beating its wings", create: || extra::word_art::scene(extra::word_art_c::crane) },
    Info { name: "word-dna", group: "ASCII animations", description: "A twisting double helix", create: || extra::word_art::scene(extra::word_art_c::dna) },
    Info { name: "word-dragon", group: "ASCII animations", description: "A dragon coiling across the dark", create: || extra::word_art::scene(extra::word_art_c::dragon) },
    Info { name: "word-eiffel", group: "ASCII animations", description: "The Eiffel Tower at night", create: || extra::word_art::scene(extra::word_art_c::eiffel) },
    Info { name: "word-ferris-wheel", group: "ASCII animations", description: "A big wheel of bright cabins", create: || extra::word_art::scene(extra::word_art_c::ferris_wheel) },
    Info { name: "word-hourglass", group: "ASCII animations", description: "Sand running, then turned over", create: || extra::word_art::scene(extra::word_art_c::hourglass) },
    Info { name: "word-infinity", group: "ASCII animations", description: "An endless loop of colour", create: || extra::word_art::scene(extra::word_art_c::infinity) },
    Info { name: "word-koi", group: "ASCII animations", description: "Two koi circling a pond", create: || extra::word_art::scene(extra::word_art_c::koi) },
    Info { name: "word-lanterns", group: "ASCII animations", description: "Paper lanterns floating up", create: || extra::word_art::scene(extra::word_art_c::lanterns) },
    Info { name: "word-lotus", group: "ASCII animations", description: "A lotus blooming on the water", create: || extra::word_art::scene(extra::word_art_c::lotus) },
    Info { name: "word-moon", group: "ASCII animations", description: "A full moon behind drifting cloud", create: || extra::word_art::scene(extra::word_art_d::moon) },
    Info { name: "word-peacock", group: "ASCII animations", description: "A peacock fanning its tail", create: || extra::word_art::scene(extra::word_art_d::peacock) },
    Info { name: "word-sakura", group: "ASCII animations", description: "A cherry tree shedding blossom", create: || extra::word_art::scene(extra::word_art_d::sakura) },
    Info { name: "word-snow-globe", group: "ASCII animations", description: "Snow swirling in a glass globe", create: || extra::word_art::scene(extra::word_art_d::snow_globe) },
    Info { name: "word-stag", group: "ASCII animations", description: "A glowing stag with great antlers", create: || extra::word_art::scene(extra::word_art_d::stag) },
    Info { name: "word-supernova", group: "ASCII animations", description: "A star bursting apart", create: || extra::word_art::scene(extra::word_art_d::supernova) },
    Info { name: "word-whale", group: "ASCII animations", description: "A humpback breaching the sea", create: || extra::word_art::scene(extra::word_art_d::whale) },
    Info { name: "word-living-tree", group: "ASCII animations", description: "A great tree alive with light", create: || extra::word_art::scene(extra::word_art_d::living_tree) },
    Info { name: "word-thousand-forms", group: "ASCII animations", description: "One shape flowing into another", create: || extra::word_art::scene(extra::word_art_d::thousand_forms) },
    Info { name: "beach-volleyball", group: "Games", description: "Bump, set and spike", create: || anim::Anim::fine(extra::more_games_generative::volleyball) },
    Info { name: "cricket", group: "Games", description: "Bowling, batting and runs", create: || anim::Anim::fine(extra::more_games_generative::cricket) },
    Info { name: "boxing", group: "Games", description: "A round in the ring", create: || anim::Anim::fine(extra::more_games_generative::boxing) },
    Info { name: "high-jump", group: "Games", description: "Over the rising bar", create: || anim::Anim::fine(extra::more_games_generative::high_jump) },
    Info { name: "ski-jump", group: "Games", description: "Flying off the big hill", create: || anim::Anim::fine(extra::more_games_generative::ski_jump) },
    Info { name: "zen-garden", group: "Generative", description: "Sand raked round stones", create: extra::more_games_generative::zen_garden_scene },
    Info { name: "climbing-vine", group: "Generative", description: "Vines flowering up a trellis", create: extra::more_games_generative::climbing_vine_scene },
    Info { name: "star-chart", group: "Generative", description: "Constellations being mapped", create: extra::more_games_generative::star_chart_scene },
    Info { name: "paper-quilling", group: "Generative", description: "Flowers of coiled paper", create: extra::more_games_generative::paper_quilling_scene },
    Info { name: "river-meander", group: "Generative", description: "A river wandering over time", create: extra::more_games_generative::river_meander_scene },
    Info { name: "word-lion", group: "ASCII animations", description: "A lion with a flowing mane", create: || extra::word_art::scene(extra::word_art_e::lion) },
    Info { name: "word-elephant", group: "ASCII animations", description: "An elephant swinging its trunk", create: || extra::word_art::scene(extra::word_art_e::elephant) },
    Info { name: "word-tiger", group: "ASCII animations", description: "A tiger face in the jungle", create: || extra::word_art::scene(extra::word_art_e::tiger) },
    Info { name: "word-howling-wolf", group: "ASCII animations", description: "A wolf howling at the moon", create: || extra::word_art::scene(extra::word_art_e::wolf) },
    Info { name: "word-owl", group: "ASCII animations", description: "A wide-eyed owl on a branch", create: || extra::word_art::scene(extra::word_art_e::owl) },
    Info { name: "word-galloping-horse", group: "ASCII animations", description: "A horse at full gallop", create: || extra::word_art::scene(extra::word_art_e::horse) },
    Info { name: "word-leaping-dolphin", group: "ASCII animations", description: "A dolphin leaping at sunset", create: || extra::word_art::scene(extra::word_art_e::dolphin) },
    Info { name: "word-sea-turtle", group: "ASCII animations", description: "A sea turtle swimming", create: || extra::word_art::scene(extra::word_art_e::turtle) },
    Info { name: "word-rocket-launch", group: "ASCII animations", description: "A rocket lifting off", create: || extra::word_art::scene(extra::word_art_e::rocket) },
    Info { name: "word-sailing-ship", group: "ASCII animations", description: "A tall ship under full sail", create: || extra::word_art::scene(extra::word_art_e::ship) },
    Info { name: "word-lighthouse", group: "ASCII animations", description: "A lighthouse sweeping the sea", create: || extra::word_art::scene(extra::word_art_f::lighthouse) },
    Info { name: "word-castle", group: "ASCII animations", description: "A castle under the moon", create: || extra::word_art::scene(extra::word_art_f::castle) },
    Info { name: "word-mountain-sunrise", group: "ASCII animations", description: "The sun rising over mountains", create: || extra::word_art::scene(extra::word_art_f::mountain_sunrise) },
    Info { name: "word-guitar", group: "ASCII animations", description: "A guitar with ringing strings", create: || extra::word_art::scene(extra::word_art_f::guitar) },
    Info { name: "word-music-notes", group: "ASCII animations", description: "Dancing music notes", create: || extra::word_art::scene(extra::word_art_f::music_notes) },
    Info { name: "word-hot-air-balloon", group: "ASCII animations", description: "Bright hot air balloons drifting", create: || extra::word_art::scene(extra::word_art_f::hot_air_balloon) },
    Info { name: "word-windmill", group: "ASCII animations", description: "A windmill over tulip fields", create: || extra::word_art::scene(extra::word_art_f::windmill) },
    Info { name: "word-saturn", group: "ASCII animations", description: "Saturn and its rings", create: || extra::word_art::scene(extra::word_art_f::saturn) },
    Info { name: "word-rose", group: "ASCII animations", description: "A red rose shedding petals", create: || extra::word_art::scene(extra::word_art_f::rose) },
    Info { name: "word-rainy-umbrella", group: "ASCII animations", description: "A bright umbrella in the rain", create: || extra::word_art::scene(extra::word_art_f::rainy_umbrella) },
    Info { name: "name-swarm", group: "Yours", description: "Your words drawn by fireflies", create: extra::more_yours::name_swarm_scene },
    Info { name: "name-skywriting", group: "Yours", description: "A plane writing your words", create: extra::more_yours::skywriting_scene },
    Info { name: "name-liquid", group: "Yours", description: "Your words filling with colour", create: extra::more_yours::liquid_scene },
    Info { name: "name-blocks", group: "Yours", description: "Your words in toy blocks", create: extra::more_yours::toy_blocks_scene },
    Info { name: "name-spotlight", group: "Yours", description: "Spotlights on your words", create: extra::more_yours::spotlight_scene },
    Info { name: "message-lightbox", group: "Yours", description: "Your message on a lightbox", create: extra::more_yours::lightbox_scene },
    Info { name: "message-road-sign", group: "Yours", description: "Your message by the road", create: extra::more_yours::road_sign_scene },
    Info { name: "message-cross-stitch", group: "Yours", description: "Your message being stitched", create: extra::more_yours::cross_stitch_scene },
    Info { name: "message-bottle", group: "Yours", description: "Your message from a bottle", create: extra::more_yours::bottle_scene },
    Info { name: "fortune-cookie", group: "Yours", description: "Your sayings as fortunes", create: extra::more_yours::fortune_scene },
    Info { name: "quote-book", group: "Yours", description: "Your sayings in a book", create: extra::more_yours::book_scene },
    Info { name: "quote-stars", group: "Yours", description: "Your sayings among the stars", create: extra::more_yours::quote_stars_scene },
    Info { name: "countdown-tear-off", group: "Yours", description: "Days left on a desk calendar", create: extra::more_yours::tear_off_scene },
    Info { name: "countdown-launch", group: "Yours", description: "Days left until lift-off", create: extra::more_yours::launch_scene },
    Info { name: "countdown-cake", group: "Yours", description: "Days left, with candles", create: extra::more_yours::cake_scene },
    Info { name: "year-dots", group: "Information", description: "Every day of this year", create: || anim::Anim::fine(extra::more_information::year_dots) },
    Info { name: "season-orbit", group: "Information", description: "The way round the sun", create: || anim::Anim::fine(extra::more_information::season_orbit) },
    Info { name: "daylight-globe", group: "Information", description: "Where the sun is overhead", create: || anim::Anim::fine(extra::more_information::daylight_globe) },
    Info { name: "planets-today", group: "Information", description: "Where the planets are now", create: || anim::Anim::fine(extra::more_information::planets_today) },
    Info { name: "star-time", group: "Information", description: "The clock of the stars", create: || anim::Anim::fine(extra::more_information::star_time) },
    Info { name: "julian-date", group: "Information", description: "The astronomers' day count", create: || anim::Anim::fine(extra::more_information::julian_date) },
    Info { name: "until-weekend", group: "Information", description: "Time left to Saturday", create: || anim::Anim::fine(extra::more_information::until_weekend) },
    Info { name: "cpu-cores", group: "Information", description: "How busy each core is", create: || anim::Anim::fine(extra::more_information::cpu_cores) },
    Info { name: "cpu-speed", group: "Information", description: "The clock speed of each core", create: || anim::Anim::fine(extra::more_information::cpu_speed) },
    Info { name: "memory-breakdown", group: "Information", description: "What the memory holds", create: || anim::Anim::fine(extra::more_information::memory_breakdown) },
    Info { name: "swap-space", group: "Information", description: "Memory moved out to disk", create: || anim::Anim::fine(extra::more_information::swap_space) },
    Info { name: "disk-activity", group: "Information", description: "Reading and writing now", create: || anim::Anim::fine(extra::more_information::disk_activity) },
    Info { name: "pressure-stall", group: "Information", description: "Time spent waiting", create: || anim::Anim::fine(extra::more_information::pressure_stall) },
    Info { name: "interrupt-pulse", group: "Information", description: "The kernel's heartbeat", create: || anim::Anim::fine(extra::more_information::interrupt_pulse) },
    Info { name: "displays", group: "Information", description: "The screens plugged in", create: || anim::Anim::fine(extra::more_information::displays) },
    Info { name: "word-panda", group: "ASCII animations", description: "A panda among bamboo", create: || extra::word_art::scene(extra::word_art_g::panda) },
    Info { name: "word-penguin", group: "ASCII animations", description: "A penguin in falling snow", create: || extra::word_art::scene(extra::word_art_g::penguin) },
    Info { name: "word-giraffe", group: "ASCII animations", description: "A giraffe on the savannah", create: || extra::word_art::scene(extra::word_art_g::giraffe) },
    Info { name: "word-octopus", group: "ASCII animations", description: "An octopus curling its arms", create: || extra::word_art::scene(extra::word_art_g::octopus) },
    Info { name: "word-bonsai", group: "ASCII animations", description: "A bonsai tree in a blue pot", create: || extra::word_art::scene(extra::word_art_g::bonsai) },
    Info { name: "word-steam-train", group: "ASCII animations", description: "A steam train puffing along", create: || extra::word_art::scene(extra::word_art_g::steam_train) },
    Info { name: "word-pirate-skull-flag", group: "ASCII animations", description: "A skull and crossbones flying", create: || extra::word_art::scene(extra::word_art_g::pirate_skull_flag) },
    Info { name: "word-coffee-cup", group: "ASCII animations", description: "A steaming cup of coffee", create: || extra::word_art::scene(extra::word_art_g::coffee_cup) },
    Info { name: "word-earth", group: "ASCII animations", description: "The Earth turning in space", create: || extra::word_art::scene(extra::word_art_g::earth) },
    Info { name: "word-fireworks", group: "ASCII animations", description: "Fireworks over a city", create: || extra::word_art::scene(extra::word_art_g::fireworks) },
    Info { name: "name-fireworks", group: "Yours", description: "Fireworks that spell your words", create: extra::more_yours_two::name_fireworks_scene },
    Info { name: "name-stained-glass", group: "Yours", description: "Your words in coloured glass", create: extra::more_yours_two::stained_glass_scene },
    Info { name: "name-circuit", group: "Yours", description: "Your words lit on a circuit", create: extra::more_yours_two::circuit_scene },
    Info { name: "message-blimp", group: "Yours", description: "Your message on an airship", create: extra::more_yours_two::blimp_scene },
    Info { name: "message-fridge-magnets", group: "Yours", description: "Your message in fridge magnets", create: extra::more_yours_two::magnets_scene },
    Info { name: "message-frosted-window", group: "Yours", description: "Your message on a misted pane", create: extra::more_yours_two::frost_scene },
    Info { name: "quote-gallery", group: "Yours", description: "Your sayings hung in a gallery", create: extra::more_yours_two::gallery_scene },
    Info { name: "quote-split-flap", group: "Yours", description: "Your sayings on a flap board", create: extra::more_yours_two::split_flap_scene },
    Info { name: "countdown-trail", group: "Yours", description: "Days left along a mountain path", create: extra::more_yours_two::trail_scene },
    Info { name: "countdown-marble-jar", group: "Yours", description: "A marble for each day left", create: extra::more_yours_two::marble_jar_scene },
    Info { name: "message-sand", group: "Yours", description: "Your message written in the sand", create: extra::more_yours_two::sand_scene },
    Info { name: "cache-ladder", group: "Information", description: "The processor's caches", create: || anim::Anim::fine(extra::more_information_two::cache_ladder) },
    Info { name: "fan-speed", group: "Information", description: "How fast the fans turn", create: || anim::Anim::fine(extra::more_information_two::fan_speed) },
    Info { name: "screen-brightness", group: "Information", description: "How bright the screen is", create: || anim::Anim::fine(extra::more_information_two::screen_brightness) },
    Info { name: "core-sleep", group: "Information", description: "How deeply the processor rests", create: || anim::Anim::fine(extra::more_information_two::core_sleep) },
    Info { name: "battery-health", group: "Information", description: "How much the battery can still hold", create: || anim::Anim::fine(extra::more_information_two::battery_health) },
    Info { name: "power-draw", group: "Information", description: "Watts in or out of the battery", create: || anim::Anim::fine(extra::more_information_two::power_draw) },
    Info { name: "task-swarm", group: "Information", description: "Every thread the computer holds", create: || anim::Anim::fine(extra::more_information_two::task_swarm) },
    Info { name: "kernel-modules", group: "Information", description: "The drivers the kernel has loaded", create: || anim::Anim::fine(extra::more_information_two::kernel_modules) },
    Info { name: "usb-devices", group: "Information", description: "What is on the USB buses", create: || anim::Anim::fine(extra::more_information_two::usb_devices) },
    Info { name: "mars-clock", group: "Information", description: "The time on Mars", create: || anim::Anim::fine(extra::more_information_two::mars_clock) },
];

/// The scene that shows the files of the media folder.
pub const MEDIA: &str = "media";
pub const MEDIA_DESCRIPTION: &str = "Your videos and pictures";

/// Whether this can be chosen as a scene.
pub fn is_name(name: &str) -> bool {
    name == MEDIA || find(name).is_some() || hacks::find(name).is_some()
}

pub fn find(name: &str) -> Option<&'static Info> {
    SCENES.iter().find(|scene| scene.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_screen_shape_is_safe() {
        for info in SCENES {
            for (width, height) in [(1080, 1920), (64, 64), (5120, 1440)] {
                let mut scene = (info.create)();
                let mut canvas = Canvas::default();
                scene.resize(&mut canvas, width, height);
                (0..12).for_each(|second| scene.draw(second as f32, &mut canvas));
            }
        }
    }

    /// Makes the settings page's pictures: `cargo test -p saver-scenes pictures -- --ignored`
    #[test]
    #[ignore]
    fn pictures() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../saver-cli/thumbs");
        for info in SCENES {
            let path = folder.join(format!("{}.jpg", info.name));
            // `system` would show this computer; `info` makes a made-up one.
            if path.exists() || info.name == "system" {
                continue;
            }
            extra::information::SAMPLE.set(true);
            let mut scene = (info.create)();
            let mut canvas = Canvas::default();
            scene.configure(&config::Config::default());
            scene.resize(&mut canvas, 1920, 1080);
            (0..=240).for_each(|frame| scene.draw(frame as f32 / 30.0, &mut canvas));
            let picture = image::RgbaImage::from_raw(canvas.width, canvas.height, canvas.pixels).unwrap();
            image::DynamicImage::ImageRgba8(picture)
                .resize_exact(480, 270, image::imageops::FilterType::Triangle)
                .to_rgb8()
                .save(path)
                .unwrap();
        }
    }

    #[test]
    fn every_scene_paints_something_that_moves() {
        for info in SCENES {
            let mut scene = (info.create)();
            let mut canvas = Canvas::default();
            scene.configure(&config::Config::default());
            scene.resize(&mut canvas, 1920, 1080);
            assert!(canvas.width > canvas.height, "{}", info.name);
            // Some scenes build up frame by frame.
            let mut until = |from: u32, to: u32, canvas: &mut Canvas| {
                (from..=to).for_each(|tenth| scene.draw(tenth as f32 / 10.0, canvas));
            };
            until(0, 20, &mut canvas);
            let first = canvas.pixels.clone();
            assert!(
                first.chunks(4).any(|p| p[..3] != [0, 0, 0]),
                "{} is black",
                info.name
            );
            until(21, 90, &mut canvas);
            assert_ne!(first, canvas.pixels, "{} does not move", info.name);
        }
    }
}
