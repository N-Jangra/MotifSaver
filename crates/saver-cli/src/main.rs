//! `motifsaver`: lists, previews and chooses scenes, and controls the daemon.

use anyhow::{bail, Context, Result};
mod bench;
mod settings;
mod stats;
mod web;

use saver_daemon::socket_path;
use saver_scenes::{config, hacks, MEDIA, MEDIA_DESCRIPTION, SCENES};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::process::Command;
use std::time::Duration;

const HELP: &str = "motifsaver <command>
  list                             the scenes, with the chosen one marked
  preview <scene> [--fullscreen]   show a scene in a window, or as it will look
  preview --all [--fullscreen]     each in turn; arrows move, Enter chooses
  set scene <name>                 choose the scene
  set rotate <a,b,c|none>          scenes that take turns
  set change-minutes <N>           how long each turn lasts; 0 never changes
  set shuffle <on|off>             take turns in random order
  set screens <same|different>     what two or more screens show while taking turns
  set media-folder <folder>        your videos and pictures
  set ascii <on|off>               draw media and picture scenes as ASCII art
  set speed <0.1-4> [scene]
  set brightness <0.2-2> [scene]
  set colour <theme|rainbow|#rrggbb> [scene]
  set logo-text <words>            what the bouncing logo says
  set message <words>              for the message scene; | starts a new line
  set countdown <date what>        e.g. '2027-06-01 the holiday', for the countdown scene
  set quotes <one; two>            for the quotes scene; | starts a new line
  set animation <loop|reverse|still>  how the ASCII animations play
  set system-show <a,b,c>          what the system scene shows
  set logo-picture <file|none>     a picture to bounce instead
  set idle-minutes <N>             start after N minutes without input
  set lock-on-exit <on|off>        lock the session when it closes
  set lock-with <auto|system|password>  who asks for the password
                                   (password needs the GNOME extension; see docs/settings.md)
  set lock-after <minutes>         lock only if it showed this long; 0 at once
  set run-on-battery <on|off>      start on battery too
  set fps <1-60>                   frames a second
  set speed default <scene>        the same as the rest again; also brightness, colour
  bench [scene ...]                measure processor, memory and GPU use
  web [--open] [--port N]          the settings page, at http://127.0.0.1:7879
  status                           whether it is waiting, showing or held back
  start                            show the screensaver now
  stop                             close it";

/// Sends a command to the daemon and returns its answer.
fn ask(command: &str) -> Result<String> {
    let mut stream = UnixStream::connect(socket_path()?)
        .context("motifsaverd is not running (start it with `make daemon`)")?;
    stream.set_read_timeout(Some(Duration::from_secs(10)))?;
    writeln!(stream, "{command}")?;
    let mut reply = String::new();
    stream.read_to_string(&mut reply)?;
    match reply.split_once('\n') {
        Some(("ok", text)) => Ok(text.to_string()),
        Some((_, text)) => bail!("{}", text.trim()),
        None => bail!("motifsaverd gave no reply"),
    }
}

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

fn known(name: &str) -> Result<()> {
    if !saver_scenes::is_name(name) {
        bail!("there is no scene '{name}'; see `motifsaver list`");
    }
    Ok(())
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
        ["web", ref options @ ..] => web::run(options)?,
        [command @ ("status" | "start" | "stop")] => print!("{}", ask(command)?),
        _ => bail!("unknown command\n{HELP}"),
    }
    Ok(())
}
