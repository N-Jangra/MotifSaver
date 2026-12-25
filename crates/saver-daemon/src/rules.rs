//! When the screensaver may start, and what `status` says about it.

/// What the desktop reports at the moment of deciding.
#[derive(Debug, Clone, Copy, Default)]
pub struct Desktop {
    /// An application asks the session not to go idle.
    pub inhibited: bool,
    /// GNOME's own screen shield or lock is up.
    pub locked: bool,
    /// On battery, with the settings not allowing that.
    pub saving_battery: bool,
}

/// Why an idle period should not start the screensaver, if it should not.
pub fn held_back(desktop: Desktop) -> Option<&'static str> {
    if desktop.locked {
        Some("the screen is locked")
    } else if desktop.inhibited {
        Some("an application asks the system not to go idle")
    } else if desktop.saving_battery {
        Some("running on battery")
    } else {
        None
    }
}

/// Whether closing should lock the session. `shown` is how long it was up, if
/// that may spare the lock.
pub fn locks(lock_on_exit: bool, after_minutes: u64, shown: Option<std::time::Duration>) -> bool {
    lock_on_exit && shown.is_none_or(|shown| shown.as_secs() >= after_minutes * 60)
}

/// How often each scene has taken the view down.
#[derive(Debug, Default)]
pub struct Crashes(std::collections::BTreeMap<String, u32>);

impl Crashes {
    /// A scene is given up on after this many.
    const LIMIT: u32 = 2;

    /// Records one; true if the scene is now skipped.
    pub fn add(&mut self, scene: &str) -> bool {
        let count = self.0.entry(scene.into()).or_default();
        *count += 1;
        *count >= Self::LIMIT
    }

    /// The scenes to skip, separated by commas.
    pub fn skipped(&self) -> String {
        let names = self.0.iter().filter(|(_, &n)| n >= Self::LIMIT);
        names.map(|(name, _)| name.as_str()).collect::<Vec<_>>().join(",")
    }
}

/// GNOME's "blank screen" delay in seconds; 0 means never or unknown.
pub fn blank_delay() -> u64 {
    std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.session", "idle-delay"])
        .output()
        .ok()
        .and_then(|out| {
            String::from_utf8_lossy(&out.stdout)
                .split_whitespace()
                .last()?
                .parse()
                .ok()
        })
        .unwrap_or(0)
}

/// A warning when GNOME would blank the screen before we start.
pub fn blank_warning(idle_seconds: u64, blank_seconds: u64) -> Option<String> {
    (blank_seconds != 0 && blank_seconds <= idle_seconds).then(|| {
        format!(
            "warning: GNOME blanks the screen after {blank_seconds} s, \
             before the screensaver starts"
        )
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_quick_return_is_not_locked_out() {
        let shown = |seconds| Some(std::time::Duration::from_secs(seconds));
        assert!(!super::locks(true, 5, shown(299)));
        assert!(super::locks(true, 5, shown(300)));
        assert!(super::locks(true, 0, shown(0)));
        assert!(super::locks(true, 5, None));
        assert!(!super::locks(false, 0, None));
    }

    use super::*;

    #[test]
    fn starts_only_when_nothing_holds_it_back() {
        assert_eq!(held_back(Desktop::default()), None);
        assert!(held_back(Desktop { inhibited: true, ..Desktop::default() }).is_some());
        assert_eq!(
            held_back(Desktop { inhibited: true, locked: true, saving_battery: true }),
            Some("the screen is locked")
        );
    }

    #[test]
    fn battery_holds_it_back() {
        let desktop = Desktop { saving_battery: true, ..Desktop::default() };
        assert_eq!(held_back(desktop), Some("running on battery"));
    }

    #[test]
    fn a_scene_is_skipped_after_two_crashes() {
        let mut crashes = Crashes::default();
        assert!(!crashes.add("wave"));
        assert_eq!(crashes.skipped(), "");
        assert!(crashes.add("wave"));
        assert_eq!(crashes.skipped(), "wave");
    }

    #[test]
    fn warns_only_when_blanking_comes_first() {
        assert!(blank_warning(300, 0).is_none());
        assert!(blank_warning(300, 600).is_none());
        assert!(blank_warning(300, 300).is_some());
    }
}
