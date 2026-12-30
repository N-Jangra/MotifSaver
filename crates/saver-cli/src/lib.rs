//! What the `motifsaver` command and the settings window have in common.

use anyhow::{bail, Context, Result};
use saver_daemon::socket_path;
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

pub mod bench;
pub mod settings;
pub mod stats;
pub mod actions;

pub const HELP: &str = "motifsaver <command>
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
  set backups <on|off>             copy settings before a change (off at first)
  set gpu <auto|integrated|dedicated>  graphics card to draw with
  set fps <1-60>                   frames a second
  set speed default <scene>        the same as the rest again; also brightness, colour
  bench [scene ...]                measure processor, memory and GPU use
  backup [now|list|restore NAME]   earlier copies of the settings
  status                           whether it is waiting, showing or held back
  start                            show the screensaver now
  stop                             close it";

/// Sends a command to the daemon and returns its answer.
pub fn ask(command: &str) -> Result<String> {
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

pub fn known(name: &str) -> Result<()> {
    if !saver_scenes::is_name(name) {
        bail!("there is no scene '{name}'; see `motifsaver list`");
    }
    Ok(())
}
