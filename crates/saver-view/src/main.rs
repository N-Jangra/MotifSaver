//! `motifsaver-view`: covers every monitor and exits at the first input.

mod input;
mod present;
mod show;
mod thumbs;

use anyhow::{anyhow, bail, Context, Result};
use ascii_platform::saver::{SaverEvent, SaverWindows};
use saver_scenes::config::{set_in, Config};
use saver_scenes::{MEDIA, SCENES};
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

const HELP: &str = "motifsaver-view [options]
  --scene NAME          the scene to show, instead of the one in the settings
  --all                 each scene in turn; arrows move, Enter chooses
  --window              preview in a window; a key or the close button ends it
  --timeout SECONDS     close by itself after this long (for testing)
  --held                the GNOME extension handles input; close only when told
  --thumbnails          make preview pictures of XScreenSaver's animations
  --help                show this text";

/// Every scene for `--all`, and the settings file's name for each.
fn gallery(config: &Config) -> Vec<String> {
    let mut names: Vec<String> = SCENES.iter().map(|s| s.name.to_string()).collect();
    if config.media_path().is_some() {
        names.push(MEDIA.to_string());
    }
    names
}

/// How long `--all` stays on each scene.
const EACH: Duration = Duration::from_secs(10);
const LEFT: u32 = 0xff51;
const RIGHT: u32 = 0xff53;
const ENTER: [u32; 2] = [0xff0d, 0xff8d];

fn main() -> Result<()> {
    let mut timeout = None;
    let mut scene = None;
    let mut preview = false;
    let mut all = false;
    let mut held = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--scene" => scene = Some(args.next().context("--scene needs a name")?),
            "--window" => preview = true,
            "--held" => held = true,
            "--thumbnails" => return thumbs::make(),
            "--all" => all = true,
            "--timeout" => {
                let seconds: u64 = args.next().context("--timeout needs seconds")?.parse()?;
                timeout = Some(Duration::from_secs(seconds));
            }
            "--help" | "-h" => {
                println!("{HELP}");
                return Ok(());
            }
            other => return Err(anyhow!("unknown option '{other}'\n{HELP}")),
        }
    }

    let (config, warnings) = saver_scenes::config::load();
    for warning in warnings {
        eprintln!("warning: {warning}");
    }
    let mut config = config;
    ascii_core::drivers::set_gpu_choice(config.gpu);
    // Asking for one scene means that one, not the rotation.
    if let Some(name) = scene {
        if !saver_scenes::is_name(&name) {
            bail!("there is no scene '{name}'");
        }
        config.scene = name;
        config.rotate.clear();
    }
    // Only one screensaver at a time; previews in a window do not count.
    let _lock = if preview {
        None
    } else {
        let runtime = std::env::var_os("XDG_RUNTIME_DIR").context("XDG_RUNTIME_DIR is not set")?;
        let lock = std::fs::File::create(PathBuf::from(runtime).join("motifsaver-view.lock"))?;
        if lock.try_lock().is_err() {
            bail!("the screensaver is already showing");
        }
        Some(lock)
    };
    let mut windows = if preview { SaverWindows::open_preview()? } else { SaverWindows::open()? };
    let names = if all { gallery(&config) } else { Vec::new() };
    let mut at = 0;
    let only = |name: &str| Config {
        scene: name.to_string(),
        rotate: Vec::new(),
        ..config.clone()
    };
    // Declared after the windows, so that it is dropped before they are.
    let mut show = match names.first() {
        Some(name) => show::Shows::new(&windows, &only(name)),
        None => show::Shows::new(&windows, &config),
    };
    if let Some(name) = names.first() {
        windows.set_title(&format!("MotifSaver: {name}"))?;
        println!("{name}  (left and right to move, Enter to choose, Esc to leave)");
    }
    // The daemon holds our input open; it closing means the daemon is gone.
    // The loop is left the usual way, so that players are stopped too.
    let orphaned = Arc::new(AtomicBool::new(false));
    if held {
        let orphaned = orphaned.clone();
        std::thread::spawn(move || {
            let _ = std::io::copy(&mut std::io::stdin(), &mut std::io::sink());
            orphaned.store(true, Ordering::Relaxed);
        });
    }
    let mut grabbed = preview || held;
    for (monitor, window) in windows.windows() {
        eprintln!(
            "{}: {}x{} at {},{}, window {window:#x}",
            monitor.name, monitor.width, monitor.height, monitor.x, monitor.y
        );
    }
    let opened = Instant::now();
    let mut on_this = opened;
    let mut moved = false;

    let mut rule = input::CloseRule::new(opened);
    let mut focused = false;
    let mut focus_lost = None;
    let mut screens_changed = None;
    let reason = 'run: loop {
        if orphaned.load(Ordering::Relaxed) {
            break "the daemon going away";
        }
        let now = Instant::now();
        while let Some(event) = windows.poll()? {
            match event {
                SaverEvent::FocusIn => {
                    if !focused {
                        eprintln!("keyboard focus received after {:?}", opened.elapsed());
                    }
                    focused = true;
                    focus_lost = None;
                }
                SaverEvent::FocusOut => focus_lost = Some(now),
                SaverEvent::ScreensChanged => screens_changed = Some(now),
                _ => {}
            }
            if let SaverEvent::Resized { window, width, height } = event {
                show.resize(window, width, height);
            }
            if all && event == SaverEvent::KeyPress {
                match windows.last_key() {
                    LEFT | RIGHT => {
                        let step = if windows.last_key() == LEFT { names.len() - 1 } else { 1 };
                        at = (at + step) % names.len();
                        moved = true;
                        continue;
                    }
                    key if ENTER.contains(&key) => {
                        let path = saver_scenes::config::path()?;
                        set_in(&path, "scene", names[at].as_str().into())?;
                        set_in(&path, "rotate", toml_edit::Array::new().into())?;
                        println!("chosen: {}", names[at]);
                        break 'run "Enter";
                    }
                    _ => break 'run "key",
                }
            }
            // The release of an arrow key must not close the gallery.
            if all && event == SaverEvent::KeyRelease {
                continue;
            }
            // A preview window stays open under the mouse.
            let ignored = preview
                && matches!(
                    event,
                    SaverEvent::Motion(..) | SaverEvent::ButtonPress | SaverEvent::ButtonRelease
                );
            if !ignored && !held {
                if let Some(reason) = rule.event(event, now) {
                    break 'run reason;
                }
            }
        }
        // A monitor came or went: start again on the new set, once it settles.
        if !preview && screens_changed.is_some_and(|at| now - at >= Duration::from_millis(700)) {
            screens_changed = None;
            if windows.monitors_changed()? {
                eprintln!("the monitors changed; opening again");
                drop(show);
                windows = SaverWindows::open()?;
                show = match names.get(at) {
                    Some(name) => show::Shows::new(&windows, &only(name)),
                    None => show::Shows::new(&windows, &config),
                };
                // New windows report the pointer and take focus afresh.
                rule = input::CloseRule::new(Instant::now());
                (grabbed, focused, focus_lost) = (held, false, None);
                windows.request_focus()?;
                continue;
            }
        }
        if let Some(reason) = rule.tick(now) {
            break reason;
        }
        // GNOME takes shortcuts such as Super for itself; we only see focus leave.
        // The delay lets focus pass between our own windows.
        if !preview && !held && focus_lost.is_some_and(|at| now - at >= Duration::from_millis(200)) {
            if focused && !windows.has_focus()? {
                break "focus lost";
            }
            focus_lost = None;
        }
        if timeout.is_some_and(|limit| now - opened >= limit) {
            break "timeout";
        }
        if !grabbed {
            grabbed = windows.grab_pointer()?;
        }
        // Time is up, or an arrow moved `at`: open that scene afresh.
        let due = now.saturating_duration_since(on_this) >= EACH;
        if all && (moved || due) {
            if !moved {
                at = (at + 1) % names.len();
            }
            moved = false;
            drop(show);
            show = show::Shows::new(&windows, &only(&names[at]));
            windows.set_title(&format!("MotifSaver: {}", names[at]))?;
            println!("{}", names[at]);
            on_this = Instant::now();
        }
        show.tick(&windows, now);
        std::thread::sleep(Duration::from_millis(5));
    };
    if !focused {
        let _ = writeln!(std::io::stderr(), "warning: never got keyboard focus");
    }
    // Not `eprintln!`, which panics once the daemon is no longer reading.
    let _ = writeln!(std::io::stderr(), "closed by {reason} after {:?}", opened.elapsed());
    Ok(())
}
