//! Changing settings, for `motifsaver set` and the settings page.

use crate::{ask, known, HELP};
use anyhow::{bail, Context, Result};
use saver_scenes::{config, playlist};
use std::path::{Path, PathBuf};

fn switch(value: &str) -> Result<bool> {
    match value {
        "on" => Ok(true),
        "off" => Ok(false),
        _ => bail!("give on or off"),
    }
}

fn whole(value: &str, low: i64, high: i64) -> Result<i64> {
    value
        .parse()
        .ok()
        .filter(|n| (low..=high).contains(n))
        .with_context(|| format!("give a number from {low} to {high}"))
}

/// Checks one setting, saves it and tells the daemon. Returns what to report.
pub fn change(key: &str, value: &str, scene: Option<&str>) -> Result<String> {
    if let Some(scene) = scene {
        anyhow::ensure!(
            matches!(key, "speed" | "brightness" | "colour"),
            "only speed, brightness and colour can be set for one scene"
        );
        anyhow::ensure!(saver_scenes::find(scene).is_some(), "there is no built-in scene '{scene}'");
    }
    if let (Some(scene), "default") = (scene, value) {
        config::unset_for(&config::path()?, scene, key)?;
        return Ok(saved(String::new()));
    }
    let mut report = String::new();
    let decimal = |low: f64, high: f64| {
        value
            .parse::<f64>()
            .ok()
            .filter(|n| (low..=high).contains(n))
            .with_context(|| format!("give a number from {low} to {high}"))
    };
    let (key, value) = match key {
        "speed" => ("speed", decimal(0.1, 4.0)?.into()),
        "brightness" => ("brightness", decimal(0.2, 2.0)?.into()),
        "colour" => {
            config::Colour::parse(value).context("give theme, rainbow or #rrggbb")?;
            ("colour", value.into())
        }
        "logo-text" => ("logo_text", value.into()),
        "message" => ("message", value.into()),
        "countdown" => ("countdown", value.into()),
        "animation" => {
            anyhow::ensure!(["loop", "reverse", "still"].contains(&value), "give loop, reverse or still");
            ("animation", value.into())
        }
        "quotes" => ("quotes", value.into()),
        "system-show" => {
            let names: Vec<&str> = value.split(',').filter(|n| !n.is_empty()).collect();
            let fields = saver_scenes::info::FIELDS;
            for name in &names {
                let all = fields.iter().map(|f| f.0).collect::<Vec<_>>().join(", ");
                anyhow::ensure!(fields.iter().any(|f| f.0 == *name), "there is no '{name}'; choose from {all}");
            }
            anyhow::ensure!(!names.is_empty(), "choose at least one thing to show");
            ("system_show", names.into_iter().collect::<toml_edit::Array>().into())
        }
        "logo-picture" => {
            let path = match value {
                "none" => String::new(),
                file => absolute(file)?,
            };
            ("logo_picture", path.into())
        }
        "scene" => {
            known(value)?;
            ("scene", value.into())
        }
        "rotate" => {
            let names: Vec<&str> = value.split(',').filter(|n| !n.is_empty() && *n != "none").collect();
            names.iter().try_for_each(|name| known(name))?;
            ("rotate", names.into_iter().collect::<toml_edit::Array>().into())
        }
        "idle-minutes" => ("idle_minutes", whole(value, 1, 1440)?.into()),
        "fps" => ("fps", whole(value, 1, 60)?.into()),
        "change-minutes" => ("change_minutes", whole(value, 0, 1440)?.into()),
        "lock-on-exit" => ("lock_on_exit", switch(value)?.into()),
        "lock-with" => {
            anyhow::ensure!(config::LOCKS.contains(&value), "give auto, system or password");
            ("lock_with", value.into())
        }
        "lock-after" => ("lock_after_minutes", whole(value, 0, 1440)?.into()),
        "gpu" => {
            let gpu = ascii_core::drivers::GpuChoice::parse(value).context("gpu is auto, integrated or dedicated")?;
            ("gpu", gpu.label().into())
        }
        "backups" => ("backups", switch(value)?.into()),
        "run-on-battery" => ("run_on_battery", switch(value)?.into()),
        "shuffle" => ("shuffle", switch(value)?.into()),
        "screens" => match value {
            "same" => ("each_screen", false.into()),
            "different" => ("each_screen", true.into()),
            _ => bail!("give same or different"),
        },
        "ascii" => ("ascii", switch(value)?.into()),
        "media-folder" => {
            let folder = match value {
                "none" => String::new(),
                folder => {
                    let folder = absolute(folder)?;
                    let count = playlist::files(Path::new(&folder)).len();
                    report = format!("{count} videos and pictures found\n");
                    folder
                }
            };
            ("media_folder", folder.into())
        }
        other => bail!("cannot set '{other}'\n{HELP}"),
    };
    config::set_for(&config::path()?, scene, key, value)?;
    Ok(saved(report))
}

fn saved(mut report: String) -> String {
    report.push_str("saved\n");
    // A running daemon takes up the change at once.
    if let Ok(reply) = ask("reload") {
        report.push_str(&reply);
    }
    report
}

/// The full path of something that exists; `~` stands for the home folder.
fn absolute(given: &str) -> Result<String> {
    let path = match (given.strip_prefix("~/"), std::env::var_os("HOME")) {
        (Some(rest), Some(home)) => PathBuf::from(home).join(rest),
        _ => PathBuf::from(given),
    };
    let path = std::fs::canonicalize(path).with_context(|| format!("cannot find {given}"))?;
    Ok(path.to_str().context("the name is not text")?.to_string())
}
