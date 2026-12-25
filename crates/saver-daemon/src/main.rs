//! `motifsaverd`: starts the screensaver when the user is idle.

mod desktop;
mod view;

use anyhow::{anyhow, bail, Context, Result};
use desktop::Services;
use saver_scenes::config;
use saver_daemon::journal::log;
use saver_daemon::{rules, runtime_file, socket_path};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::mpsc::{self, Sender};
use std::time::Duration;
use view::{View, ViewEvent};

const HELP: &str = "motifsaverd [options]
  --idle-minutes N   start after N minutes without input, whatever the settings say
  --idle-seconds N   the same in seconds, for testing
  --help             show this text";

enum Event {
    WatchFired(u32),
    IdleMonitorLost,
    Leaving(&'static str),
    /// The extension let go of the screen.
    Released(String),
    View(ViewEvent),
    Command(String, UnixStream),
}

struct Daemon {
    services: Services,
    events: Sender<Event>,
    idle_seconds: u64,
    /// Set on the command line, so the settings file does not apply.
    fixed_idle: bool,
    idle_watch: u32,
    active_watch: Option<u32>,
    view: Option<View>,
    /// The extension holds the screen and asks for the password.
    guarded: bool,
    /// Times a view has been reopened while guarded.
    reopened: u32,
    /// The session manager's cookie while we keep the computer awake.
    awake: Option<u32>,
    started: u64,
    crashes: rules::Crashes,
    /// What happened last, for `status`.
    last: String,
    /// Asked to end once the answer has been sent.
    quitting: bool,
}

impl Daemon {
    fn start(&mut self) -> Result<()> {
        if self.view.is_some() {
            return Ok(());
        }
        let settings = config::load().0;
        if !self.guarded && settings.lock_on_exit && settings.lock_with != "system" {
            let after = (settings.lock_after_minutes * 60) as u32;
            match self.services.arm(after) {
                Ok(()) => (self.guarded, self.reopened) = (true, 0),
                // GNOME's lock takes over, as the view closes.
                Err(error) => self.note(format!("using GNOME's lock screen: {error:#}")),
            }
        }
        if let Err(error) = self.open_view() {
            if self.guarded && self.services.disarm().unwrap_or(false) {
                self.guarded = false;
            }
            return Err(error);
        }
        if self.awake.is_none() {
            match self.services.keep_awake() {
                Ok(cookie) => self.awake = Some(cookie),
                Err(error) => self.note(format!("cannot keep the computer awake: {error:#}")),
            }
        }
        Ok(())
    }

    fn open_view(&mut self) -> Result<()> {
        self.started += 1;
        let skip = self.crashes.skipped();
        let events = self.events.clone();
        self.view = Some(View::start(self.started, &skip, self.guarded, events, Event::View)?);
        // While guarded, the extension watches for input.
        if !self.guarded {
            self.active_watch = Some(self.services.add_user_active_watch()?);
        }
        Ok(())
    }

    fn stop(&mut self) {
        if let Some(view) = self.view.take() {
            view.stop();
        }
        if let Some(cookie) = self.awake.take() {
            if let Err(error) = self.services.allow_sleep(cookie) {
                log(&format!("cannot let the computer sleep again: {error:#}"));
            }
        }
    }

    /// The extension let go: the password was right, or none was due.
    fn released(&mut self, why: &str) {
        if !std::mem::take(&mut self.guarded) {
            return;
        }
        self.stop();
        self.note(format!("screen released: {why}"));
        // Switched off some other way, so the desktop must not be left open.
        if why == "disabled" {
            self.lock_with_gnome();
        }
    }

    fn lock_with_gnome(&mut self) {
        match self.services.lock() {
            Ok(()) => self.note("locked the session".into()),
            Err(error) => self.note(format!("could not lock: {error:#}")),
        }
    }

    fn note(&mut self, text: String) {
        log(&text);
        self.last = text;
    }

    /// Locks, if the settings ask for it. Called when the screensaver ends by
    /// anything but the `stop` command. `shown` is given when the user came
    /// back, and left out when the lock should not wait.
    fn lock_if_wanted(&mut self, shown: Option<Duration>) {
        let settings = config::load().0;
        if rules::locks(settings.lock_on_exit, settings.lock_after_minutes, shown) {
            self.lock_with_gnome();
        }
    }

    /// The view ended by itself: at input, or by failing.
    fn view_ended(&mut self, view: View) {
        let scene = view.scene.clone();
        let shown = view.started.elapsed();
        let (how, failed) = view.wait();
        self.note(format!("view {how}"));
        if let Some(scene) = scene.filter(|_| failed) {
            if self.crashes.add(&scene) {
                self.note(format!("{scene} has crashed twice; skipping it until restarted"));
            }
        }
        if self.guarded {
            // The screen stays covered. Ask for the password, and show again.
            if let Err(error) = self.services.lock_now() {
                self.note(format!("could not lock: {error:#}"));
                self.guarded = false;
                self.stop();
                self.lock_with_gnome();
                return;
            }
            self.reopened += 1;
            if self.reopened <= 3 {
                if let Err(error) = self.open_view() {
                    self.note(format!("could not reopen: {error:#}"));
                }
            }
            return;
        }
        self.stop();
        // A failure would otherwise leave the desktop open, so it does not wait.
        self.lock_if_wanted((!failed).then_some(shown));
    }

    fn idle(&mut self) {
        if self.view.is_some() {
            return;
        }
        let run_on_battery = config::load().0.run_on_battery;
        let held = match self.services.state(run_on_battery) {
            Ok(desktop) => rules::held_back(desktop).map(String::from),
            // Better no screensaver than one over a film.
            Err(error) => Some(format!("cannot ask the desktop: {error}")),
        };
        match held {
            Some(reason) => self.note(format!("held back: {reason}")),
            None => match self.start() {
                Ok(()) => self.note("started after being idle".into()),
                Err(error) => self.note(format!("could not start: {error:#}")),
            },
        }
    }

    /// The view closes itself at input, ignoring jitter. It cannot see keys
    /// without keyboard focus, so then it is stopped from here.
    fn user_active(&mut self) {
        self.active_watch = None;
        let unfocused = self.view.as_ref().filter(|view| !view.focused);
        if let Some(shown) = unfocused.map(|view| view.started.elapsed()) {
            self.stop();
            self.note("stopped: input while the view had no keyboard focus".into());
            self.lock_if_wanted(Some(shown));
        }
    }

    /// Who is blocking idle, as a line for people. GNOME holds idle watches back
    /// meanwhile, so nothing else would explain why nothing happens.
    fn blocked_by(&self) -> Option<String> {
        let blockers = self.services.blockers().unwrap_or_default();
        (!blockers.is_empty()).then(|| format!("blocked by: {}", blockers.join(", ")))
    }

    /// Takes up changes to the settings file.
    fn reload(&mut self) -> Result<String> {
        let (settings, _) = config::load();
        let seconds = settings.idle_minutes * 60;
        if !self.fixed_idle && seconds != self.idle_seconds {
            let watch = self.services.add_idle_watch(seconds * 1000)?;
            self.services.remove_watch(self.idle_watch)?;
            self.idle_watch = watch;
            self.idle_seconds = seconds;
        }
        Ok(format!("daemon: starts after {} s without input", self.idle_seconds))
    }

    fn status(&self) -> String {
        let state = if self.view.is_some() {
            "showing".to_string()
        } else {
            let run_on_battery = config::load().0.run_on_battery;
            match self.services.state(run_on_battery).map(rules::held_back) {
                Ok(None) => "waiting".to_string(),
                Ok(Some(reason)) => format!("waiting; would be held back: {reason}"),
                Err(error) => format!("waiting; cannot ask the desktop: {error}"),
            }
        };
        let mut text = format!(
            "{state}\nstarts after {} s without input\nlast: {}",
            self.idle_seconds, self.last
        );
        let (settings, warnings) = config::load();
        text = format!("{text}\nscene: {}", settings.scene);
        for warning in warnings {
            text = format!("{text}\nwarning: {warning}");
        }
        if let Some(line) = self.blocked_by() {
            text = format!("{text}\n{line}");
        }
        if let Some(warning) = rules::blank_warning(self.idle_seconds, rules::blank_delay()) {
            text = format!("{text}\n{warning}");
        }
        text
    }

    fn command(&mut self, command: &str) -> Result<String> {
        match command {
            "start" => {
                self.start()?;
                self.note("started by command".into());
                Ok("started".into())
            }
            "stop" | "quit" => {
                if self.guarded {
                    if !self.services.disarm()? {
                        bail!("the screen is locked; enter your password");
                    }
                    self.guarded = false;
                }
                self.stop();
                self.note("stopped by command".into());
                self.quitting = command == "quit";
                Ok("stopped".into())
            }
            "status" => Ok(self.status()),
            "reload" => self.reload(),
            other => Err(anyhow!("unknown command '{other}'")),
        }
    }

    fn handle(&mut self, event: Event) -> Result<()> {
        match event {
            Event::WatchFired(id) if id == self.idle_watch => self.idle(),
            Event::WatchFired(id) if Some(id) == self.active_watch => self.user_active(),
            Event::WatchFired(_) => {}
            Event::IdleMonitorLost => bail!("lost GNOME's idle monitor"),
            Event::Released(why) => self.released(&why),
            Event::Leaving(why) => {
                if self.guarded && self.services.lock_now().is_ok() {
                    // It sleeps with the screensaver up, and asks on waking.
                    self.note(format!("locked: {why}"));
                } else if self.view.is_some() {
                    self.stop();
                    self.note(format!("stopped: {why}"));
                    self.lock_if_wanted(None);
                }
            }
            Event::View(ViewEvent::Showing(serial, scene)) => {
                if let Some(view) = self.view.as_mut().filter(|v| v.serial == serial) {
                    view.scene = Some(scene);
                }
            }
            Event::View(ViewEvent::Focused(serial)) => {
                if let Some(view) = self.view.as_mut().filter(|v| v.serial == serial) {
                    view.focused = true;
                }
            }
            Event::View(ViewEvent::Exited(serial)) => {
                if self.view.as_ref().is_some_and(|v| v.serial == serial) {
                    if let Some(view) = self.view.take() {
                        self.view_ended(view);
                    }
                }
            }
            Event::Command(command, mut stream) => {
                let reply = match self.command(&command) {
                    Ok(text) => format!("ok\n{text}\n"),
                    Err(error) => format!("error\n{error:#}\n"),
                };
                let _ = stream.write_all(reply.as_bytes());
            }
        }
        Ok(())
    }
}

/// Reads one command from each connection.
fn listen(listener: UnixListener, events: Sender<Event>) {
    std::thread::spawn(move || {
        for stream in listener.incoming().map_while(Result::ok) {
            // A client that says nothing must not block the others for long.
            let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
            let mut line = String::new();
            if BufReader::new(&stream).read_line(&mut line).is_ok() {
                let _ = events.send(Event::Command(line.trim().to_string(), stream));
            }
        }
    });
}

/// The idle time from the command line, if one was given. `None` asks for help.
fn options() -> Result<Option<Option<u64>>> {
    let mut seconds = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let unit = match arg.as_str() {
            "--idle-minutes" => 60,
            "--idle-seconds" => 1,
            "--help" | "-h" => return Ok(None),
            other => bail!("unknown option '{other}'\n{HELP}"),
        };
        let number: u64 = args.next().with_context(|| format!("{arg} needs a number"))?.parse()?;
        seconds = Some(number.checked_mul(unit).filter(|&s| s > 0).context("bad idle time")?);
    }
    Ok(Some(seconds))
}

fn main() -> Result<()> {
    let Some(given) = options()? else {
        println!("{HELP}");
        return Ok(());
    };
    let (settings, warnings) = config::load();
    for warning in warnings {
        log(&format!("warning: {warning}"));
    }
    let idle_seconds = given.unwrap_or(settings.idle_minutes * 60);

    // Held until we exit; the system releases it even after a crash.
    let lock = std::fs::File::create(runtime_file("motifsaverd.lock")?)?;
    if lock.try_lock().is_err() {
        bail!("motifsaverd is already running");
    }
    view::program()?;

    let services = Services::connect()?;
    let (events, inbox) = mpsc::channel();
    let (fired, lost) = (events.clone(), events.clone());
    services.on_watch_fired(
        move |id| {
            let _ = fired.send(Event::WatchFired(id));
        },
        move || {
            let _ = lost.send(Event::IdleMonitorLost);
        },
    )?;
    let leaving = events.clone();
    // Without these the screensaver still works, so only say so.
    if let Err(error) = services.on_leaving(move |why| {
        let _ = leaving.send(Event::Leaving(why));
    }) {
        log(&format!("cannot watch for suspend and the lid: {error:#}"));
    }
    let released = events.clone();
    if let Err(error) = services.on_released(move |why| {
        let _ = released.send(Event::Released(why));
    }) {
        log(&format!("cannot hear from the extension: {error:#}"));
    }
    let idle_watch = services.add_idle_watch(idle_seconds.saturating_mul(1000))?;

    let socket = socket_path()?;
    // We hold the lock, so a socket still there is left over.
    let _ = std::fs::remove_file(&socket);
    let listener = UnixListener::bind(&socket)
        .with_context(|| format!("listening on {}", socket.display()))?;
    listen(listener, events.clone());

    let mut daemon = Daemon {
        services,
        events,
        idle_seconds,
        fixed_idle: given.is_some(),
        idle_watch,
        active_watch: None,
        view: None,
        guarded: false,
        reopened: 0,
        awake: None,
        started: 0,
        crashes: Default::default(),
        last: "nothing yet".into(),
        quitting: false,
    };
    log(&format!("motifsaverd: starting after {idle_seconds} s idle"));
    if let Some(line) = daemon.blocked_by() {
        log(&format!("{line}; nothing will start until that ends (`motifsaver start` shows it now)"));
    }
    // Sleeps until something happens, so waiting costs no processor time.
    for event in inbox {
        daemon.handle(event)?;
        if daemon.quitting {
            log("motifsaverd: turned off");
            break;
        }
    }
    Ok(())
}
