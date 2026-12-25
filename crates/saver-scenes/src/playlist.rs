//! What to show, and in which order.

use crate::config::Config;
use crate::{find, hacks, Info, MEDIA};
use std::path::{Path, PathBuf};

const PICTURES: &[&str] = &["png", "jpg", "jpeg", "webp", "bmp"];
const CLIPS: &[&str] = &["mp4", "mkv", "webm", "mov", "avi", "m4v", "mpg", "mpeg", "gif"];
pub const FALLBACK: &str = "matrix-rain";

#[derive(Clone)]
pub enum Item {
    Scene(&'static Info),
    Picture(PathBuf),
    Clip(PathBuf),
    /// An XScreenSaver animation and its program.
    Hack(String, PathBuf),
}

impl Item {
    /// Identifies the item between runs.
    pub fn name(&self) -> String {
        match self {
            Self::Scene(info) => info.name.into(),
            Self::Picture(path) | Self::Clip(path) => path.display().to_string(),
            Self::Hack(name, _) => format!("{}{name}", hacks::PREFIX),
        }
    }
}

fn media(path: &Path) -> Option<Item> {
    let extension = path.extension()?.to_str()?.to_ascii_lowercase();
    if PICTURES.contains(&extension.as_str()) {
        Some(Item::Picture(path.to_path_buf()))
    } else {
        CLIPS.contains(&extension.as_str()).then(|| Item::Clip(path.to_path_buf()))
    }
}

/// Leaves out the comma-separated names. Never empty: at worst the fallback,
/// or plain black clock if that is what keeps failing.
pub fn without(mut items: Vec<Item>, skip: &str) -> Vec<Item> {
    let skipped = |name: &str| skip.split(',').any(|s| s == name);
    items.retain(|item| !skipped(&item.name()));
    if items.is_empty() {
        let other = [FALLBACK, "clock"].into_iter().find(|name| !skipped(name));
        items.extend(find(other.unwrap_or(FALLBACK)).map(Item::Scene));
    }
    items
}

/// The pictures and clips of a folder, by name. Empty if it cannot be read.
pub fn files(folder: &Path) -> Vec<Item> {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_file())
        .collect();
    paths.sort();
    paths.iter().filter_map(|path| media(path)).collect()
}

/// The ticked scenes, or else the chosen one, with `media` replaced by the
/// files of the media folder. Never empty.
pub fn build(config: &Config, seed: u64) -> Vec<Item> {
    let names = if config.rotate.is_empty() {
        std::slice::from_ref(&config.scene)
    } else {
        &config.rotate
    };
    let mut items = Vec::new();
    for name in names {
        if name == MEDIA {
            if let Some(folder) = config.media_path() {
                items.extend(files(&folder));
            }
        } else if let Some(info) = find(name) {
            items.push(Item::Scene(info));
        } else if let Some(hack) = hacks::find(name) {
            items.push(Item::Hack(hack.name, hack.program));
        }
    }
    if items.is_empty() {
        items.extend(find(FALLBACK).map(Item::Scene));
    }
    if config.shuffle {
        shuffle(&mut items, seed);
    }
    items
}

fn shuffle<T>(items: &mut [T], seed: u64) {
    let mut state = seed | 1;
    for i in (1..items.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        items.swap(i, (state % (i as u64 + 1)) as usize);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(items: &[Item]) -> Vec<String> {
        items.iter().map(Item::name).collect()
    }

    #[test]
    fn rotation_expands_the_media_folder() {
        let dir = std::env::temp_dir().join(format!("motifsaver-media-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["b.mp4", "a.PNG", "notes.txt"] {
            std::fs::write(dir.join(name), b"x").unwrap();
        }
        let config = Config {
            rotate: vec!["wave".into(), MEDIA.into()],
            media_folder: dir.display().to_string(),
            ..Config::default()
        };
        let items = build(&config, 1);
        assert_eq!(items.len(), 3);
        assert!(matches!(items[1], Item::Picture(_)) && matches!(items[2], Item::Clip(_)));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_empty_or_missing_folder_falls_back() {
        for folder in ["", "/nonexistent/folder"] {
            let config = Config {
                scene: MEDIA.into(),
                media_folder: folder.into(),
                ..Config::default()
            };
            assert_eq!(names(&build(&config, 1)), [FALLBACK]);
        }
    }

    #[test]
    fn shuffle_keeps_every_item() {
        let mut numbers: Vec<u32> = (0..20).collect();
        shuffle(&mut numbers, 42);
        assert_ne!(numbers, (0..20).collect::<Vec<_>>());
        numbers.sort();
        assert_eq!(numbers, (0..20).collect::<Vec<_>>());
    }

    #[test]
    fn a_crashing_scene_is_left_out() {
        let names = |items: Vec<Item>| items.iter().map(Item::name).collect::<Vec<_>>();
        let config = Config { rotate: vec!["wave".into(), "snow".into()], ..Config::default() };
        assert_eq!(names(without(build(&config, 1), "wave")), ["snow"]);
        assert_eq!(names(without(build(&config, 1), "wave,snow")), [FALLBACK]);
        assert_eq!(names(without(build(&config, 1), "wave,snow,matrix-rain")), ["clock"]);
    }

}
