//! `~/.config/motifsaver/config.toml`. A bad value is reported and its default
//! used, so a mistake never stops the screensaver.

use ascii_core::drivers::GpuChoice;
use anyhow::{Context, Result};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use toml_edit::{DocumentMut, Item, Value};

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub idle_minutes: u64,
    pub scene: String,
    pub fps: u32,
    pub speed: f32,
    /// Scenes to take turns; empty means only `scene`.
    pub rotate: Vec<String>,
    /// 0 means never change.
    pub change_minutes: u64,
    pub shuffle: bool,
    /// Show a different one of the scenes taking turns on each screen.
    pub each_screen: bool,
    pub media_folder: String,
    /// Draw media and picture scenes as ASCII art.
    pub ascii: bool,
    pub colour: Colour,
    pub brightness: f32,
    /// What the bouncing logo says.
    pub logo_text: String,
    /// What the message scene says; `|` starts a new line.
    pub message: String,
    /// `YYYY-MM-DD what`, for the countdown scene.
    pub countdown: String,
    /// How the ASCII animations play: `loop`, `reverse` or `still`.
    pub animation: String,
    /// Sayings for the quotes scene, apart by `;`.
    pub quotes: String,
    /// What the system scene shows, in order.
    pub system_show: Vec<String>,
    /// A picture to bounce instead of the text.
    pub logo_picture: String,
    /// Lock the session when the screensaver closes.
    pub lock_on_exit: bool,
    /// Who asks for the password: `auto`, `system` or `password`.
    pub lock_with: String,
    pub run_on_battery: bool,
    /// Which graphics card to draw with.
    pub gpu: GpuChoice,
    /// Keep a copy of the old settings when they are changed.
    pub backups: bool,
    /// Lock only if it has shown this long; 0 locks every time.
    pub lock_after_minutes: u64,
    /// `[scenes.<name>]` tables: speed, colour and brightness for one scene.
    pub scenes: BTreeMap<String, Look>,
}

/// The values of `lock_with`.
pub const LOCKS: [&str; 3] = ["auto", "system", "password"];

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Colour {
    /// The scene's own colours.
    #[default]
    Theme,
    Rainbow,
    Single([u8; 3]),
}

impl Colour {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "theme" => Some(Self::Theme),
            "rainbow" => Some(Self::Rainbow),
            _ => {
                let hex = text.strip_prefix('#').filter(|h| h.len() == 6 && h.is_ascii())?;
                let part = |at| u8::from_str_radix(&hex[at..at + 2], 16).ok();
                Some(Self::Single([part(0)?, part(2)?, part(4)?]))
            }
        }
    }
}

/// What one scene does differently from the rest.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Look {
    pub speed: Option<f32>,
    pub colour: Option<Colour>,
    pub brightness: Option<f32>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            // Before GNOME blanks the screen, which it does after 5 minutes.
            idle_minutes: 3,
            scene: "matrix-rain".into(),
            fps: 30,
            speed: 1.0,
            rotate: Vec::new(),
            change_minutes: 0,
            shuffle: false,
            each_screen: false,
            media_folder: String::new(),
            ascii: false,
            colour: Colour::Theme,
            brightness: 1.0,
            logo_text: "MotifSaver".into(),
            message: "Back soon".into(),
            countdown: String::new(),
            animation: "loop".into(),
            quotes: "Take a break.|Look far away.; Drink some water.; Stand up and stretch.".into(),
            system_show: ["model", "os", "kernel", "processor", "memory", "uptime"].map(String::from).to_vec(),
            logo_picture: String::new(),
            lock_on_exit: false,
            lock_with: "auto".into(),
            run_on_battery: false,
            gpu: GpuChoice::Auto,
            backups: false,
            lock_after_minutes: 0,
            scenes: BTreeMap::new(),
        }
    }
}

impl Config {
    /// The media folder, with `~` standing for the home folder.
    pub fn media_path(&self) -> Option<PathBuf> {
        expand(&self.media_folder)
    }

    pub fn logo_path(&self) -> Option<PathBuf> {
        expand(&self.logo_picture)
    }

    /// Speed, colour and brightness for a scene.
    pub fn look(&self, scene: &str) -> (f32, Colour, f32) {
        let own = self.scenes.get(scene).copied().unwrap_or_default();
        (
            own.speed.unwrap_or(self.speed),
            own.colour.unwrap_or(self.colour),
            own.brightness.unwrap_or(self.brightness),
        )
    }
}

fn expand(text: &str) -> Option<PathBuf> {
    if text.is_empty() {
        return None;
    }
    match (text.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => Some(PathBuf::from(home).join(rest)),
        _ => Some(PathBuf::from(text)),
    }
}

fn speed(item: &Item) -> Option<f32> {
    number(item).filter(|n| (0.1..=4.0).contains(n)).map(|n| n as f32)
}

fn brightness(item: &Item) -> Option<f32> {
    number(item).filter(|n| (0.2..=2.0).contains(n)).map(|n| n as f32)
}

fn colour(item: &Item) -> Option<Colour> {
    item.as_str().and_then(Colour::parse)
}

/// The `[scenes.<name>]` tables.
fn looks(item: &Item, config: &mut Config, warnings: &mut Vec<String>) -> Option<()> {
    for (name, table) in item.as_table_like()?.iter() {
        let Some(table) = table.as_table_like() else {
            warnings.push(format!("scenes.{name} is not a table"));
            continue;
        };
        let mut look = Look::default();
        for (key, value) in table.iter() {
            let ok = match key {
                "speed" => speed(value).map(|v| look.speed = Some(v)),
                "colour" | "color" => colour(value).map(|v| look.colour = Some(v)),
                "brightness" => brightness(value).map(|v| look.brightness = Some(v)),
                _ => None,
            };
            if ok.is_none() {
                warnings.push(format!("bad setting scenes.{name}.{key}; ignored"));
            }
        }
        config.scenes.insert(name.into(), look);
    }
    Some(())
}

pub fn path() -> Result<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .context("neither XDG_CONFIG_HOME nor HOME is set")?;
    Ok(base.join("motifsaver/config.toml"))
}

fn number(item: &Item) -> Option<f64> {
    item.as_float().or_else(|| item.as_integer().map(|n| n as f64))
}

/// Reads settings from text, with a warning for each thing ignored.
pub fn parse(text: &str) -> (Config, Vec<String>) {
    let mut config = Config::default();
    let document = match text.parse::<DocumentMut>() {
        Ok(document) => document,
        Err(error) => {
            let why = error.to_string().trim().replace('\n', " ");
            return (config, vec![format!("settings file not read, using defaults: {why}")]);
        }
    };
    let mut warnings = Vec::new();
    for (key, item) in document.iter() {
        let ok = match key {
            "idle_minutes" => item
                .as_integer()
                .filter(|n| (1..=1440).contains(n))
                .map(|n| config.idle_minutes = n as u64),
            "scene" => item
                .as_str()
                .filter(|name| crate::is_name(name))
                .map(|name| config.scene = name.into()),
            "rotate" => item
                .as_array()
                .and_then(|list| {
                    list.iter()
                        .map(|v| v.as_str().filter(|n| crate::is_name(n)).map(String::from))
                        .collect::<Option<Vec<_>>>()
                })
                .map(|names| config.rotate = names),
            "change_minutes" => item
                .as_integer()
                .filter(|n| (0..=1440).contains(n))
                .map(|n| config.change_minutes = n as u64),
            "shuffle" => item.as_bool().map(|on| config.shuffle = on),
            "each_screen" => item.as_bool().map(|on| config.each_screen = on),
            "media_folder" => item.as_str().map(|f| config.media_folder = f.into()),
            "ascii" => item.as_bool().map(|on| config.ascii = on),
            "fps" => item
                .as_integer()
                .filter(|n| (1..=60).contains(n))
                .map(|n| config.fps = n as u32),
            "speed" => speed(item).map(|v| config.speed = v),
            "colour" | "color" => colour(item).map(|v| config.colour = v),
            "brightness" => brightness(item).map(|v| config.brightness = v),
            "logo_text" => item.as_str().map(|t| config.logo_text = t.into()),
            "message" => item.as_str().map(|t| config.message = t.into()),
            "countdown" => item.as_str().map(|t| config.countdown = t.into()),
            "animation" => item.as_str().map(|t| config.animation = t.into()),
            "quotes" => item.as_str().map(|t| config.quotes = t.into()),
            "system_show" => item
                .as_array()
                .and_then(|list| {
                    let known = |n: &str| crate::info::FIELDS.iter().any(|f| f.0 == n);
                    list.iter()
                        .map(|v| v.as_str().filter(|n| known(n)).map(String::from))
                        .collect::<Option<Vec<_>>>()
                })
                .map(|names| config.system_show = names),
            "logo_picture" => item.as_str().map(|p| config.logo_picture = p.into()),
            "lock_on_exit" => item.as_bool().map(|on| config.lock_on_exit = on),
            "lock_with" => item
                .as_str()
                .filter(|way| LOCKS.contains(way))
                .map(|way| config.lock_with = way.into()),
            "lock_after_minutes" => item
                .as_integer()
                .filter(|n| (0..=1440).contains(n))
                .map(|n| config.lock_after_minutes = n as u64),
            "gpu" => item
                .as_str()
                .and_then(GpuChoice::parse)
                .map(|gpu| config.gpu = gpu),
            "backups" => item.as_bool().map(|on| config.backups = on),
            "run_on_battery" => item.as_bool().map(|on| config.run_on_battery = on),
            "scenes" => looks(item, &mut config, &mut warnings),
            other => {
                warnings.push(format!("unknown setting '{other}'"));
                continue;
            }
        };
        if ok.is_none() {
            let value = item.to_string();
            warnings.push(format!("bad value for {key}: {}; using the default", value.trim()));
        }
    }
    (config, warnings)
}

pub fn load_from(path: &Path) -> (Config, Vec<String>) {
    match std::fs::read_to_string(path) {
        Ok(text) => parse(&text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Default::default(),
        Err(error) => (
            Config::default(),
            vec![format!("cannot read {}: {error}", path.display())],
        ),
    }
}

pub fn load() -> (Config, Vec<String>) {
    match path() {
        Ok(path) => load_from(&path),
        Err(error) => (Config::default(), vec![error.to_string()]),
    }
}

/// Changes one setting, keeping the rest of the file and its comments.
pub fn set_in(path: &Path, key: &str, value: Value) -> Result<()> {
    set_for(path, None, key, value)
}

/// The same, for one scene's own table if a scene is given.
pub fn set_for(path: &Path, scene: Option<&str>, key: &str, value: Value) -> Result<()> {
    edit(path, |document| {
        match scene {
            None => document[key] = Item::Value(value),
            Some(scene) => {
                let mut table = toml_edit::Table::new();
                table.set_implicit(true);
                let scenes = document.entry("scenes").or_insert(Item::Table(table));
                let scenes = scenes.as_table_mut().context("`scenes` is not a table")?;
                let own = scenes.entry(scene).or_insert(toml_edit::table());
                own[key] = Item::Value(value);
            }
        }
        Ok(())
    })
}

/// Drops one scene's own value, so that it follows the rest again.
pub fn unset_for(path: &Path, scene: &str, key: &str) -> Result<()> {
    edit(path, |document| {
        let Some(scenes) = document.get_mut("scenes").and_then(Item::as_table_mut) else {
            return Ok(());
        };
        if let Some(own) = scenes.get_mut(scene).and_then(Item::as_table_like_mut) {
            own.remove(key);
            if own.is_empty() {
                scenes.remove(scene);
            }
        }
        Ok(())
    })
}

fn edit(path: &Path, change: impl FnOnce(&mut DocumentMut) -> Result<()>) -> Result<()> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error.into()),
    };
    let mut document: DocumentMut = text
        .parse()
        .with_context(|| format!("fix the mistake in {} first", path.display()))?;
    change(&mut document)?;
    // Nothing changed: nothing to write or to back up.
    if document.to_string() == text {
        return Ok(());
    }
    // A convenience, so a failure does not stop the change.
    if document.get("backups").and_then(Item::as_bool) == Some(true) {
        let _ = ascii_core::backup::save(path, ascii_core::backup::GAP);
    }
    std::fs::create_dir_all(path.parent().context("no parent folder")?)?;
    let temporary = path.with_extension("tmp");
    let mut file = std::fs::File::create(&temporary)?;
    std::io::Write::write_all(&mut file, document.to_string().as_bytes())?;
    // On disk before it takes the old file's place, so a power cut loses nothing.
    file.sync_all()?;
    std::fs::rename(temporary, path)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_means_defaults() {
        assert_eq!(parse(""), (Config::default(), Vec::new()));
    }

    #[test]
    fn bad_values_are_reported_and_the_rest_kept() {
        let (config, warnings) = parse("fps = 500\nscene = \"nope\"\nspeed = 2\nwhat = 1\n");
        assert_eq!(config, Config { speed: 2.0, ..Config::default() });
        assert_eq!(warnings.len(), 3, "{warnings:?}");
    }

    #[test]
    fn a_broken_file_is_not_fatal() {
        let (config, warnings) = parse("fps = = 3");
        assert_eq!(config, Config::default());
        assert_eq!(warnings.len(), 1);
    }

    #[test]
    fn a_scene_can_look_different() {
        let dir = std::env::temp_dir().join(format!("motifsaver-look-{}", std::process::id()));
        let path = dir.join("config.toml");
        set_in(&path, "speed", 2.0.into()).unwrap();
        set_for(&path, Some("snow"), "colour", "#ff8000".into()).unwrap();
        let (config, warnings) = load_from(&path);
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(config.look("snow"), (2.0, Colour::Single([255, 128, 0]), 1.0));
        assert_eq!(config.look("wave"), (2.0, Colour::Theme, 1.0));
        unset_for(&path, "snow", "colour").unwrap();
        assert!(load_from(&path).0.scenes.is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn setting_a_value_keeps_comments() {
        let dir = std::env::temp_dir().join(format!("motifsaver-config-{}", std::process::id()));
        let path = dir.join("config.toml");
        set_in(&path, "fps", 20.into()).unwrap();
        std::fs::write(&path, "# mine\nfps = 20\n").unwrap();
        set_in(&path, "scene", "wave".into()).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("# mine") && text.contains("scene = \"wave\""), "{text}");
        assert_eq!(load_from(&path).0.fps, 20);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
