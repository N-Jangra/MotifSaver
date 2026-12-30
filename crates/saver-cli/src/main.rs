//! `motifsaver`: lists, previews and chooses scenes, and controls the daemon.

use anyhow::{bail, Context, Result};
use saver_cli::{ask, bench, known, settings, HELP};
use saver_scenes::{config, hacks, MEDIA, MEDIA_DESCRIPTION, SCENES};
use std::process::Command;

fn list() {
    let (current, warnings) = config::load();
    for warning in warnings {
        eprintln!("warning: {warning}");
    }
    let chosen = |name: &str| match current.rotate.is_empty() {
        true => name == current.scene,
        false => current.rotate.iter().any(|n| n == name),
    };
    let scenes = SCENES.iter().map(|s| (s.name, s.group, s.description));
    for (name, group, description) in scenes.chain([(MEDIA, "Yours", MEDIA_DESCRIPTION)]) {
        let mark = if chosen(name) { "*" } else { " " };
        println!("{mark} {name:<12} {group:<11} {description}");
    }
    let found = hacks::installed();
    if !found.is_empty() {
        println!("\nFrom XScreenSaver:");
    }
    for hack in found {
        let name = format!("{}{}", hacks::PREFIX, hack.name);
        let mark = if chosen(&name) { "*" } else { " " };
        println!("{mark} {name:<28} {}", hack.title);
    }
}

fn preview(name: Option<&str>, fullscreen: bool) -> Result<()> {
    name.map(known).transpose()?;
    let view = std::env::current_exe()?.with_file_name("motifsaver-view");
    let mut command = Command::new(view);
    match name {
        Some(name) => command.args(["--scene", name]),
        None => command.arg("--all"),
    };
    if !fullscreen {
        command.arg("--window");
    }
    let status = command.status().context("starting motifsaver-view")?;
    if !status.success() {
        bail!("the preview failed ({status})");
    }
    Ok(())
}

fn backup(options: &[&str]) -> Result<()> {
    use ascii_core::backup;
    let file = config::path()?;
    match options {
        [] | ["now"] => {
            let made = backup::save(&file, std::time::Duration::ZERO)?;
            println!("{}", if made { "Settings backed up" } else { "Already backed up" });
        }
        ["list"] => {
            for b in backup::list(&file) {
                let minutes = std::time::UNIX_EPOCH.elapsed()?.as_secs().saturating_sub(b.taken) / 60;
                println!("{}  {minutes} min ago", b.name);
            }
        }
        ["restore", name] => {
            backup::restore(&file, name)?;
            // A daemon that is not running reads the file when it starts.
            let _ = ask("reload");
            println!("Settings restored");
        }
        _ => bail!("usage: motifsaver backup [now | list | restore NAME]"),
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[..] {
        [] | ["help" | "--help" | "-h"] => println!("{HELP}"),
        ["list"] => list(),
        ["preview", "--all"] => preview(None, false)?,
        ["preview", "--all", "--fullscreen"] => preview(None, true)?,
        ["preview", name] => preview(Some(name), false)?,
        ["preview", name, "--fullscreen"] => preview(Some(name), true)?,
        ["set", key, value] => print!("{}", settings::change(key, value, None)?),
        ["set", key, value, scene] => print!("{}", settings::change(key, value, Some(scene))?),
        ["bench", ref options @ ..] => bench::run(options)?,
        ["backup", ref options @ ..] => backup(options)?,
        [command @ ("status" | "start" | "stop")] => print!("{}", ask(command)?),
        _ => bail!("unknown command\n{HELP}"),
    }
    Ok(())
}
