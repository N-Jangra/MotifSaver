//! Shows one item of the playlist after another on every window, fading through
//! black between them. Scenes are stretched by the display server; those drawn
//! as characters, ASCII art and still pictures by MotifWall's renderer; video
//! is otherwise played by `mpv`.

use crate::present::Direct;
use anyhow::{Context, Result};
use ascii_core::{AsciiSettings, ColorMode, Filters, FitMode, Performance};
use ascii_media::{ExternalPlayer, ExternalSpec, MediaPool, SourceOptions};
use ascii_platform::saver::SaverWindows;
use ascii_render::AsciiGpuContext;
use saver_scenes::config::{Colour, Config};
use saver_scenes::{hacks, playlist, playlist::Item, rainbow, Canvas, Scene};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const FADE: Duration = Duration::from_millis(600);
/// One sweep of the slow zoom over a still picture, in seconds.
const ZOOM_SECONDS: f32 = 40.0;
/// How much of the picture's width is cropped away at the closest zoom.
const ZOOM: f32 = 0.15;
const WHOLE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

/// What is on the screens now.
enum Active {
    Scenes(Vec<(Box<dyn Scene>, Canvas)>, AsciiSettings),
    /// A clip as ASCII art, or a still picture.
    Frames { pool: Box<MediaPool>, settings: AsciiSettings, still: bool },
    /// `mpv` draws into each window.
    Players(Vec<ExternalPlayer>),
    /// XScreenSaver programs, one to a window.
    Hacks(Hacks),
    Nothing,
}

struct Hacks(Vec<Child>, /** Whether one small picture is stretched over all. */ bool);

impl Drop for Hacks {
    fn drop(&mut self) {
        for child in &mut self.0 {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

struct Screen {
    window: u32,
    id: String,
    size: (u32, u32),
}

/// Everything on show: one [`Show`] across all screens, or one to each screen
/// when they are to differ.
pub struct Shows(Vec<Show>);

impl Shows {
    pub fn new(windows: &SaverWindows, config: &Config) -> Self {
        // Shared, so that a shuffled order is the same for every screen.
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(1, |d| d.as_nanos() as u64);
        let screens = windows.windows().len();
        // With only one thing to show there is nothing to differ in.
        let differ = config.each_screen && screens > 1 && playlist::build(config, seed).len() > 1;
        Self(if differ {
            (0..screens).map(|i| Show::new(windows, config, seed, Some(i))).collect()
        } else {
            vec![Show::new(windows, config, seed, None)]
        })
    }

    pub fn resize(&mut self, window: u32, width: u32, height: u32) {
        self.0.iter_mut().for_each(|show| show.resize(window, width, height));
    }

    pub fn tick(&mut self, windows: &SaverWindows, now: Instant) {
        self.0.iter_mut().for_each(|show| show.tick(windows, now));
    }
}

pub struct Show {
    config: Config,
    items: Vec<Item>,
    at: usize,
    /// Whether this one remembers where the list had got to.
    first: bool,
    active: Active,
    gpu: Option<AsciiGpuContext>,
    /// For scenes shown as painted, which need no renderer.
    direct: Option<Direct>,
    screens: Vec<Screen>,
    started: Instant,
    item_since: Instant,
    next_frame: Instant,
    /// How bright the fade has the current item: 0 is black.
    level: f32,
    /// Speed, colour and brightness of the current item.
    look: (f32, Colour, f32),
}

/// Where the last item shown is remembered between runs.
fn position_file() -> Option<PathBuf> {
    Some(saver_scenes::cache_dir()?.join("last"))
}

impl Show {
    /// `only` is the one screen to draw on, which also sets how far ahead in
    /// the list it starts; without it, all screens show the same.
    fn new(windows: &SaverWindows, config: &Config, seed: u64, only: Option<usize>) -> Self {
        // Scenes the daemon has seen crash.
        let skip = std::env::var("MOTIFSAVER_SKIP").unwrap_or_default();
        let items = playlist::without(playlist::build(config, seed), &skip);
        // Carry on from the last item shown, unless the order is random anyway.
        let last = position_file().and_then(|file| std::fs::read_to_string(file).ok());
        let at = last
            .filter(|_| !config.shuffle)
            .and_then(|last| items.iter().position(|item| item.name() == last))
            .unwrap_or(0);
        let at = (at + only.unwrap_or(0)) % items.len().max(1);
        let screens = windows
            .windows()
            .iter()
            .enumerate()
            .filter(|(i, _)| only.is_none_or(|one| one == *i))
            .map(|(_, (monitor, window))| Screen {
                window: *window,
                id: monitor.name.clone(),
                size: (monitor.width, monitor.height),
            })
            .collect();
        let now = Instant::now();
        let mut show = Self {
            config: config.clone(),
            items,
            at,
            first: only.unwrap_or(0) == 0,
            active: Active::Nothing,
            gpu: None,
            // Without it, the renderer draws everything.
            direct: Direct::new().map_err(|e| eprintln!("warning: {e:#}")).ok(),
            screens,
            started: now,
            item_since: now,
            next_frame: now,
            level: 0.0,
            look: (config.speed, Colour::Theme, 1.0),
        };
        show.open_current(windows);
        show
    }

    pub fn resize(&mut self, window: u32, width: u32, height: u32) {
        for (index, screen) in self.screens.iter_mut().enumerate() {
            if screen.window != window || screen.size == (width, height) {
                continue;
            }
            screen.size = (width, height);
            if let Some(gpu) = &mut self.gpu {
                gpu.resize_surface(&screen.id, width, height);
            }
            if let Active::Scenes(scenes, _) = &mut self.active {
                if let Some((scene, canvas)) = scenes.get_mut(index) {
                    scene.resize(canvas, width, height);
                }
            }
        }
    }

    /// Opens the current item, trying the next ones if it cannot be shown.
    fn open_current(&mut self, windows: &SaverWindows) {
        // Stop what was playing before starting more.
        self.active = Active::Nothing;
        if let Some(direct) = &mut self.direct {
            direct.close_small();
        }
        for _ in 0..self.items.len() {
            let item = self.items[self.at].clone();
            self.look = match &item {
                Item::Scene(info) => self.config.look(info.name),
                _ => (self.config.speed, Colour::Theme, 1.0),
            };
            // Said first, so that the daemon knows what a crash was showing.
            eprintln!("opening {}", item.name());
            match self.open(windows, &item) {
                Ok(active) => {
                    self.active = active;
                    if self.first {
                        self.remember(&item);
                    }
                    eprintln!("showing {}", item.name());
                    break;
                }
                Err(error) => eprintln!("warning: cannot show {}: {error:#}", item.name()),
            }
            self.at = (self.at + 1) % self.items.len();
        }
        if matches!(self.active, Active::Nothing) {
            let fallback = saver_scenes::find(playlist::FALLBACK).map(Item::Scene);
            if let Some(Ok(active)) = fallback.map(|item| self.open(windows, &item)) {
                self.active = active;
            }
        }
        self.item_since = Instant::now();
        self.next_frame = self.item_since;
    }

    /// Drops an item that failed while showing and moves to the next.
    fn skip(&mut self, windows: &SaverWindows) {
        let failed = self.items.remove(self.at).name();
        if self.items.is_empty() {
            let fallback = saver_scenes::find(playlist::FALLBACK).filter(|f| f.name != failed);
            self.items.extend(fallback.map(Item::Scene));
        }
        if self.items.is_empty() {
            // Nothing is left to try: stay black.
            self.items.push(Item::Picture(PathBuf::new()));
            self.active = Active::Nothing;
            return;
        }
        self.at %= self.items.len();
        self.level = 0.0;
        self.open_current(windows);
    }

    fn remember(&self, item: &Item) {
        if let Some(file) = position_file() {
            // Only a convenience, so a failure does not matter.
            let _ = file.parent().map(std::fs::create_dir_all);
            let _ = std::fs::write(file, item.name());
        }
    }

    fn open(&mut self, windows: &SaverWindows, item: &Item) -> Result<Active> {
        match item {
            Item::Scene(info) => {
                let mut settings = (info.create)().settings();
                // Scenes shown as painted can be drawn as ASCII art instead.
                if settings.plain_video && self.config.ascii {
                    settings = AsciiSettings {
                        fit_mode: FitMode::Stretch,
                        ..AsciiSettings::default()
                    };
                }
                // A chosen colour is painted on, so the look must keep it.
                if self.look.1 != Colour::Theme {
                    settings.color_mode = ColorMode::TrueColor;
                }
                let scenes = self
                    .screens
                    .iter()
                    .map(|screen| {
                        let mut scene = (info.create)();
                        let mut canvas = Canvas::default();
                        scene.configure(&self.config);
                        scene.resize(&mut canvas, screen.size.0, screen.size.1);
                        (scene, canvas)
                    })
                    .collect::<Vec<_>>();
                if self.direct.is_some() && plain(&settings) {
                    self.gpu = None;
                } else {
                    let keys: Vec<String> = self.screens.iter().map(|s| s.id.clone()).collect();
                    self.bind(windows, &settings, &keys)?;
                }
                Ok(Active::Scenes(scenes, settings))
            }
            Item::Clip(path) if !self.config.ascii => self.play(path),
            Item::Clip(path) => self.frames(windows, path, false),
            Item::Picture(path) => self.frames(windows, path, true),
            Item::Hack(_, program) => {
                // One copy drawn small and stretched takes a fraction of the
                // memory and processor of a full-size one on every screen.
                let first = self.screens.first().context("no screens")?;
                let (window, size) = (first.window, crate::present::small_size(first.size));
                let worth = self.screens.len() > 1 || size != first.size;
                let small = match &mut self.direct {
                    Some(direct) if worth => direct
                        .open_small(window, size)
                        .map_err(|e| eprintln!("warning: {e:#}"))
                        .ok(),
                    _ => None,
                };
                let into: Vec<u32> = match small {
                    Some(small) => vec![small],
                    None => self.screens.iter().map(|s| s.window).collect(),
                };
                // Built up one by one, so that a failure stops the rest.
                let mut hacks = Hacks(Vec::new(), small.is_some());
                for window in into {
                    let child = hacks::command(program)
                        .arg("--window-id")
                        .arg(format!("{window:#x}"))
                        .spawn()
                        .with_context(|| format!("starting {}", program.display()))?;
                    hacks.0.push(child);
                }
                Ok(Active::Hacks(hacks))
            }
        }
    }

    fn play(&self, path: &Path) -> Result<Active> {
        anyhow::ensure!(ascii_media::external::available(), "mpv is not installed");
        // mpv fails without saying why, so look at the file first.
        std::fs::File::open(path)?;
        let players = self
            .screens
            .iter()
            .map(|screen| {
                let spec = ExternalSpec {
                    path: path.to_path_buf(),
                    window: screen.window,
                    fit: FitMode::Fill,
                    fps: self.config.fps,
                    performance: Performance::default(),
                    plain: true,
                };
                ExternalPlayer::start(spec, &self.filters())
            })
            .collect::<Result<_>>()?;
        Ok(Active::Players(players))
    }

    /// `mpv`'s settings at the present fade level.
    fn filters(&self) -> Filters {
        Filters {
            brightness: ((self.level - 1.0) * 100.0).round() as _,
            speed: (self.config.speed * 100.0).round() as _,
            ..Filters::default()
        }
    }

    fn frames(&mut self, windows: &SaverWindows, path: &Path, still: bool) -> Result<Active> {
        let settings = AsciiSettings {
            plain_video: !self.config.ascii,
            color_mode: ColorMode::TrueColor,
            fit_mode: FitMode::Fill,
            ..AsciiSettings::default()
        };
        let options = SourceOptions {
            fps: self.config.fps,
            plain: settings.plain_video,
            still: false,
            performance: Performance::default(),
        };
        let key = path.display().to_string();
        let mut pool = Box::new(MediaPool::new());
        pool.ensure_source(&key, Some(path), options, None)?;
        let keys = vec![key.clone(); self.screens.len()];
        self.bind(windows, &settings, &keys)?;
        let frame = pool.latest_frame(&key).context("no picture")?;
        if let Some(gpu) = &mut self.gpu {
            gpu.upload_source_frame(&key, frame.width, frame.height, &frame.rgba);
        }
        Ok(Active::Frames { pool, settings, still })
    }

    /// Readies the renderer, giving each screen its source.
    fn bind(&mut self, windows: &SaverWindows, settings: &AsciiSettings, keys: &[String]) -> Result<()> {
        if self.gpu.is_none() {
            self.gpu = Some(renderer(windows, &self.screens, settings)?);
        }
        let gpu = self.gpu.as_mut().context("no renderer")?;
        for (screen, key) in self.screens.iter().zip(keys) {
            gpu.set_surface_binding(&screen.id, key, settings.ramp.as_str(), None)?;
            gpu.set_surface_span(&screen.id, WHOLE, None);
        }
        gpu.prune_unused_sources(&keys.iter().cloned().collect());
        Ok(())
    }

    /// Fades, moves on when it is time, and draws the next frame when due.
    pub fn tick(&mut self, windows: &SaverWindows, now: Instant) {
        if now < self.next_frame {
            return;
        }
        // After a stall, carry on from now rather than catching up.
        self.next_frame = (self.next_frame + Duration::from_secs(1) / self.config.fps).max(now);

        let shown = now.saturating_duration_since(self.item_since);
        let turn = Duration::from_secs(self.config.change_minutes * 60);
        let changes = !turn.is_zero() && self.items.len() > 1;
        if changes && shown >= turn {
            self.level = 0.0;
            self.at = (self.at + 1) % self.items.len();
            self.open_current(windows);
            return;
        }
        let fade_in = shown.as_secs_f32() / FADE.as_secs_f32();
        let fade_out = if changes {
            (turn - shown).as_secs_f32() / FADE.as_secs_f32()
        } else {
            1.0
        };
        self.level = fade_in.min(fade_out).clamp(0.0, 1.0);
        if let Err(error) = self.draw(now) {
            eprintln!("warning: cannot show {}: {error:#}", self.items[self.at].name());
            self.skip(windows);
        }
    }

    fn draw(&mut self, now: Instant) -> Result<()> {
        let (speed, colour, brightness) = self.look;
        let time = now.duration_since(self.started).as_secs_f32() * speed;
        let level = self.level;
        let filters = self.filters();
        let gpu = &mut self.gpu;
        match &mut self.active {
            Active::Players(players) => {
                for player in players {
                    // Sends nothing when the fade level is unchanged.
                    player.set_filters(&filters);
                    anyhow::ensure!(player.is_running(), "mpv stopped");
                }
            }
            Active::Hacks(hacks) => {
                for child in &mut hacks.0 {
                    anyhow::ensure!(child.try_wait()?.is_none(), "the animation stopped");
                }
                if let Some(direct) = self.direct.as_mut().filter(|_| hacks.1) {
                    let over: Vec<_> = self.screens.iter().map(|s| (s.window, s.size)).collect();
                    direct.copy_small(&over)?;
                }
            }
            Active::Scenes(scenes, settings) => {
                let mut direct = self.direct.as_mut().filter(|_| plain(settings));
                // Which screens' pictures have been painted this frame.
                let mut painted: Vec<usize> = Vec::new();
                for (index, screen) in self.screens.iter().enumerate() {
                    let size = (scenes[index].1.width, scenes[index].1.height);
                    let same = painted.iter().copied().find(|&i| (scenes[i].1.width, scenes[i].1.height) == size);
                    let from = same.unwrap_or(index);
                    if same.is_none() {
                        let (scene, canvas) = &mut scenes[index];
                        scene.draw(time, canvas);
                        painted.push(index);
                    }
                    let canvas = &scenes[from].1;
                    let tinted = tinted(canvas, colour, brightness, time);
                    let picture = dimmed(&tinted, level);
                    match &mut direct {
                        Some(direct) => direct.show(screen.window, screen.size, (canvas.width, canvas.height), &picture)?,
                        None => {
                            let gpu = gpu.as_mut().context("no renderer")?;
                            gpu.upload_source_frame(&screen.id, canvas.width, canvas.height, &picture);
                            gpu.render_surface(&screen.id, time, settings)?;
                        }
                    }
                }
            }
            Active::Frames { pool, settings, still } => {
                let gpu = gpu.as_mut().context("no renderer")?;
                let key = self.items[self.at].name();
                let fresh = !*still && pool.poll_source(&key, false, None);
                // A still needs uploading again only while it fades.
                let fading = level < 1.0 || self.item_since.elapsed() < FADE * 2;
                if fresh || fading {
                    if let Some(frame) = pool.latest_frame(&key) {
                        gpu.upload_source_frame(
                            &key,
                            frame.width,
                            frame.height,
                            &dimmed(&frame.rgba, level),
                        );
                    }
                }
                let span = if *still { pan_and_zoom(time) } else { WHOLE };
                for screen in &self.screens {
                    gpu.set_surface_span(&screen.id, span, None);
                    gpu.render_surface(&screen.id, time, settings)?;
                }
            }
            Active::Nothing => {}
        }
        Ok(())
    }
}

/// Whether a picture only has to be stretched over the screen.
fn plain(settings: &AsciiSettings) -> bool {
    settings.plain_video && settings.fit_mode == FitMode::Stretch
}

fn renderer(
    windows: &SaverWindows,
    screens: &[Screen],
    settings: &AsciiSettings,
) -> Result<AsciiGpuContext> {
    let mut gpu: Option<AsciiGpuContext> = None;
    for screen in screens {
        let handles = windows.surface_handles(screen.window).context("no window handle")?;
        let (id, (width, height)) = (screen.id.clone(), screen.size);
        // SAFETY: the windows outlive the renderer, which `main` drops first.
        unsafe {
            match &mut gpu {
                Some(gpu) => gpu.add_surface(id, handles.display, handles.window, width, height)?,
                None => {
                    gpu = Some(AsciiGpuContext::new_with_initial_surface(
                        id,
                        handles.display,
                        handles.window,
                        width,
                        height,
                        settings,
                    )?)
                }
            }
        }
    }
    gpu.context("no monitors found")
}

/// A scene's picture in the chosen colour and brightness.
fn tinted(
    canvas: &Canvas,
    colour: Colour,
    brightness: f32,
    time: f32,
) -> std::borrow::Cow<'_, [u8]> {
    if colour == Colour::Theme && brightness == 1.0 {
        return canvas.pixels.as_slice().into();
    }
    let mut out = canvas.pixels.clone();
    let width = canvas.width as usize;
    // One hue for each column, worked out once.
    let hues: Vec<[f32; 3]> = match colour {
        Colour::Rainbow => (0..width)
            .map(|x| rainbow(x as f32 / width as f32 + time * 0.05))
            .collect(),
        Colour::Single(rgb) => vec![rgb.map(|v| f32::from(v) / 255.0); width],
        Colour::Theme => Vec::new(),
    };
    for (i, pixel) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        match hues.get(i % width) {
            // The brightest channel says how strong the pixel is.
            Some(hue) => {
                let strength = f32::from(pixel[0].max(pixel[1]).max(pixel[2]));
                for (value, part) in pixel[..3].iter_mut().zip(hue) {
                    *value = (strength * part * brightness).min(255.0) as u8;
                }
            }
            None => {
                for value in &mut pixel[..3] {
                    *value = (f32::from(*value) * brightness).min(255.0) as u8;
                }
            }
        }
    }
    out.into()
}

/// The picture darkened for a fade.
fn dimmed(rgba: &[u8], level: f32) -> std::borrow::Cow<'_, [u8]> {
    if level >= 1.0 {
        return rgba.into();
    }
    let scale = (level.max(0.0) * 256.0) as u32;
    let mut out = rgba.to_vec();
    for pixel in out.as_chunks_mut::<4>().0 {
        for value in &mut pixel[..3] {
            *value = ((u32::from(*value) * scale) >> 8) as u8;
        }
    }
    out.into()
}

/// The part of the canvas to show: it drifts and zooms slowly.
fn pan_and_zoom(time: f32) -> [f32; 4] {
    let phase = time / ZOOM_SECONDS * std::f32::consts::TAU;
    let size = 1.0 - ZOOM * (0.5 - 0.5 * phase.cos());
    let room = 1.0 - size;
    let x = room * (0.5 + 0.5 * (phase * 0.5).sin());
    let y = room * (0.5 + 0.5 * (phase * 0.35).cos());
    [x, y, size, size]
}
