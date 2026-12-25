//! The GNOME services the daemon talks to over D-Bus.

use saver_daemon::rules::Desktop;
use anyhow::{Context, Result};
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::OwnedObjectPath;

/// The "inhibit suspend" flag of the session manager.
const INHIBIT_SUSPEND: u32 = 4;
/// The "inhibit idle" flag of the session manager.
const INHIBIT_IDLE: u32 = 8;

pub struct Services {
    idle: Proxy<'static>,
    session: Proxy<'static>,
    shield: Proxy<'static>,
    power: Proxy<'static>,
    login: Proxy<'static>,
    /// The GNOME extension; calls fail if it is not loaded.
    guard: Proxy<'static>,
}

impl Services {
    pub fn connect() -> Result<Self> {
        let bus = Connection::session().context("connecting to the session bus")?;
        let proxy = |name: &'static str, path: &'static str| Proxy::new(&bus, name, path, name);
        let system = Connection::system().context("connecting to the system bus")?;
        Ok(Self {
            power: Proxy::new(
                &system,
                "org.freedesktop.UPower",
                "/org/freedesktop/UPower",
                "org.freedesktop.UPower",
            )?,
            login: Proxy::new(
                &system,
                "org.freedesktop.login1",
                "/org/freedesktop/login1",
                "org.freedesktop.login1.Manager",
            )?,
            idle: proxy("org.gnome.Mutter.IdleMonitor", "/org/gnome/Mutter/IdleMonitor/Core")
                .map(|p| p.to_owned())?,
            session: proxy("org.gnome.SessionManager", "/org/gnome/SessionManager")?,
            shield: proxy("org.gnome.ScreenSaver", "/org/gnome/ScreenSaver")?,
            guard: Proxy::new(&bus, "org.gnome.Shell", "/org/motifsaver/Lock", "org.motifsaver.Lock")?,
        })
    }

    /// Calls `fired` with the id of each watch that goes off, on its own thread.
    /// The thread ends, calling `lost`, if the service goes away.
    pub fn on_watch_fired(
        &self,
        fired: impl Fn(u32) + Send + 'static,
        lost: impl FnOnce() + Send + 'static,
    ) -> Result<()> {
        let signals = self.idle.receive_signal("WatchFired")?;
        std::thread::spawn(move || {
            for message in signals {
                if let Ok(id) = message.body().deserialize::<u32>() {
                    fired(id);
                }
            }
            lost();
        });
        Ok(())
    }

    /// Calls `away`, with why, when the computer is about to suspend or the
    /// lid is closed.
    pub fn on_leaving(&self, away: impl Fn(&'static str) + Clone + Send + 'static) -> Result<()> {
        let sleep = self.login.receive_signal("PrepareForSleep")?;
        let suspended = away.clone();
        std::thread::spawn(move || {
            for message in sleep {
                // True before sleeping, false after waking.
                if message.body().deserialize::<bool>().unwrap_or(false) {
                    suspended("the computer is suspending");
                }
            }
        });
        let lid = self.power.receive_property_changed::<bool>("LidIsClosed");
        std::thread::spawn(move || {
            for change in lid {
                if change.get().unwrap_or(false) {
                    away("the lid was closed");
                }
            }
        });
        Ok(())
    }

    /// Locks the session with GNOME's lock screen.
    pub fn lock(&self) -> Result<()> {
        Ok(self.shield.call("Lock", &())?)
    }

    /// Has the extension hold the screen, asking for the password after this
    /// many seconds.
    pub fn arm(&self, after_seconds: u32) -> Result<()> {
        let armed: bool = self
            .guard
            .call("Arm", &(after_seconds,))
            .context("the MotifSaver GNOME extension is not running")?;
        anyhow::ensure!(armed, "the extension could not take the keyboard and mouse");
        Ok(())
    }

    pub fn lock_now(&self) -> Result<()> {
        let locked: bool = self.guard.call("LockNow", &())?;
        anyhow::ensure!(locked, "the extension is not holding the screen");
        Ok(())
    }

    /// False if the password is already due.
    pub fn disarm(&self) -> Result<bool> {
        Ok(self.guard.call("Disarm", &())?)
    }

    /// Calls `released`, with why, when the extension lets go of the screen.
    pub fn on_released(&self, released: impl Fn(String) + Send + 'static) -> Result<()> {
        let signals = self.guard.receive_signal("Released")?;
        std::thread::spawn(move || {
            for message in signals {
                if let Ok(why) = message.body().deserialize::<String>() {
                    released(why);
                }
            }
        });
        Ok(())
    }

    /// Stops GNOME blanking, locking or suspending until `allow_sleep`.
    pub fn keep_awake(&self) -> Result<u32> {
        let flags = INHIBIT_SUSPEND | INHIBIT_IDLE;
        Ok(self.session.call("Inhibit", &("motifsaver", 0u32, "the screensaver is showing", flags))?)
    }

    pub fn allow_sleep(&self, cookie: u32) -> Result<()> {
        Ok(self.session.call("Uninhibit", &(cookie,))?)
    }

    /// Fires every time the user has been away this long.
    pub fn add_idle_watch(&self, milliseconds: u64) -> Result<u32> {
        self.idle
            .call("AddIdleWatch", &(milliseconds,))
            .context("GNOME's idle monitor is not available")
    }

    pub fn remove_watch(&self, id: u32) -> Result<()> {
        Ok(self.idle.call("RemoveWatch", &(id,))?)
    }

    /// Fires once, at the user's next input.
    pub fn add_user_active_watch(&self) -> Result<u32> {
        Ok(self.idle.call("AddUserActiveWatch", &())?)
    }

    /// The applications asking the session not to go idle, and why.
    pub fn blockers(&self) -> Result<Vec<String>> {
        let paths: Vec<OwnedObjectPath> = self.session.call("GetInhibitors", &())?;
        let mut found = Vec::new();
        for path in paths {
            let inhibitor = Proxy::new(
                self.session.connection(),
                "org.gnome.SessionManager",
                path,
                "org.gnome.SessionManager.Inhibitor",
            )?;
            // One can end between listing it and asking about it.
            let Ok(flags) = inhibitor.call::<_, _, u32>("GetFlags", &()) else {
                continue;
            };
            if flags & INHIBIT_IDLE != 0 {
                let app: String = inhibitor.call("GetAppId", &()).unwrap_or_default();
                let reason: String = inhibitor.call("GetReason", &()).unwrap_or_default();
                found.push(format!("{app} ({reason})"));
            }
        }
        Ok(found)
    }

    pub fn state(&self, run_on_battery: bool) -> Result<Desktop> {
        // A machine without UPower has no battery to save.
        let on_battery = || self.power.get_property::<bool>("OnBattery").unwrap_or(false);
        Ok(Desktop {
            saving_battery: !run_on_battery && on_battery(),
            inhibited: self.session.call("IsInhibited", &(INHIBIT_IDLE,))?,
            locked: self.shield.call("GetActive", &())?,
        })
    }
}
