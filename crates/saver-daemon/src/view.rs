//! The running `motifsaver-view`, of which there is at most one.

use anyhow::{Context, Result};
use std::io::{BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::Sender;
use std::time::Instant;

/// Printed by the view once its windows receive key presses.
const FOCUS_LINE: &str = "keyboard focus received";

pub struct View {
    child: Child,
    /// Which start this was, to tell its messages from an earlier view's.
    pub serial: u64,
    pub focused: bool,
    /// The scene it said it was opening last.
    pub scene: Option<String>,
    pub started: Instant,
}

pub enum ViewEvent {
    Focused(u64),
    Showing(u64, String),
    /// The view closed its output, so it has exited.
    Exited(u64),
}

/// The view installed beside the daemon.
pub fn program() -> Result<PathBuf> {
    let path = std::env::current_exe()?.with_file_name("motifsaver-view");
    anyhow::ensure!(path.is_file(), "{} is missing", path.display());
    Ok(path)
}

impl View {
    pub fn start<T: Send + 'static>(
        serial: u64,
        skip: &str,
        held: bool,
        events: Sender<T>,
        wrap: fn(ViewEvent) -> T,
    ) -> Result<Self> {
        let mut command = Command::new(program()?);
        if held {
            // It ends when this pipe closes, so never outlives the daemon.
            command.arg("--held").stdin(Stdio::piped());
        }
        let mut child = command
            .env("MOTIFSAVER_SKIP", skip)
            .stderr(Stdio::piped())
            // Its own group, so that its players can be stopped with it.
            .process_group(0)
            .spawn()
            .context("starting motifsaver-view")?;
        let output = child.stderr.take().context("no output from the view")?;
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if line.starts_with(FOCUS_LINE) {
                    let _ = events.send(wrap(ViewEvent::Focused(serial)));
                }
                if let Some(scene) = line.strip_prefix("opening ") {
                    let _ = events.send(wrap(ViewEvent::Showing(serial, scene.into())));
                }
                saver_daemon::journal::log(&format!("view: {line}"));
            }
            let _ = events.send(wrap(ViewEvent::Exited(serial)));
        });
        Ok(Self { child, serial, focused: false, scene: None, started: Instant::now() })
    }

    /// Reports how a view that has exited ended, and whether that was a failure.
    pub fn wait(mut self) -> (String, bool) {
        match self.child.wait() {
            Ok(status) if status.success() => ("closed".into(), false),
            Ok(status) => (format!("failed ({status})"), true),
            Err(error) => (format!("lost ({error})"), true),
        }
    }

    pub fn stop(mut self) {
        let group = format!("-{}", self.child.id());
        if !Command::new("kill").args(["-TERM", "--", &group]).status().is_ok_and(|s| s.success()) {
            let _ = self.child.kill();
        }
        let _ = self.child.wait();
    }
}
