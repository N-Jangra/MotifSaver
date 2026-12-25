//! Decides when input should close the screensaver.

use ascii_platform::saver::SaverEvent;
use std::time::{Duration, Instant};

/// Pointer travel, in pixels, that is still treated as jitter.
pub const JITTER_PIXELS: i32 = 10;
/// A pointer this long at rest starts a new jitter measurement.
const REST: Duration = Duration::from_secs(2);
/// Motion is ignored this long after opening, while the windows settle.
const SETTLE: Duration = Duration::from_millis(500);
/// Longest wait for a key or button to be let go.
const RELEASE_WAIT: Duration = Duration::from_secs(1);

pub struct CloseRule {
    opened: Instant,
    anchor: Option<(i32, i32)>,
    last_motion: Instant,
    /// The release being waited for, and when to stop waiting.
    pending: Option<(SaverEvent, Instant)>,
}

impl CloseRule {
    pub fn new(now: Instant) -> Self {
        Self { opened: now, anchor: None, last_motion: now, pending: None }
    }

    /// Returns why to close, if the screensaver should close now.
    ///
    /// Keys and buttons close on release, so that the release does not reach
    /// the application underneath.
    pub fn event(&mut self, event: SaverEvent, now: Instant) -> Option<&'static str> {
        match event {
            SaverEvent::KeyPress => self.wait_for(SaverEvent::KeyRelease, now),
            SaverEvent::ButtonPress => self.wait_for(SaverEvent::ButtonRelease, now),
            SaverEvent::KeyRelease | SaverEvent::ButtonRelease => {
                // A release with no press is the Enter that started the command.
                if self.pending.is_some_and(|(wanted, _)| wanted == event) {
                    return Some(if event == SaverEvent::KeyRelease { "key" } else { "button" });
                }
            }
            SaverEvent::Motion(x, y) => {
                let rested = now.duration_since(self.last_motion) >= REST;
                self.last_motion = now;
                if now.duration_since(self.opened) < SETTLE || self.anchor.is_none() {
                    self.anchor = Some((x, y));
                }
                let (ax, ay) = self.anchor?;
                if (x - ax).abs() > JITTER_PIXELS || (y - ay).abs() > JITTER_PIXELS {
                    return Some("pointer movement");
                }
                if rested {
                    self.anchor = Some((x, y));
                }
            }
            SaverEvent::Close => return Some("window close request"),
            SaverEvent::FocusIn
            | SaverEvent::FocusOut
            | SaverEvent::Resized { .. }
            | SaverEvent::ScreensChanged => {}
        }
        None
    }

    fn wait_for(&mut self, release: SaverEvent, now: Instant) {
        self.pending.get_or_insert((release, now + RELEASE_WAIT));
    }

    /// Closes anyway if a key or button is held down.
    pub fn tick(&self, now: Instant) -> Option<&'static str> {
        self.pending
            .filter(|&(_, deadline)| now >= deadline)
            .map(|_| "held key or button")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use SaverEvent::*;

    fn at(start: Instant, ms: u64) -> Instant {
        start + Duration::from_millis(ms)
    }

    #[test]
    fn closes_on_release_not_press() {
        let t = Instant::now();
        let mut rule = CloseRule::new(t);
        assert_eq!(rule.event(KeyPress, t), None);
        assert_eq!(rule.event(KeyRelease, t), Some("key"));
    }

    #[test]
    fn ignores_release_of_the_launching_key() {
        let t = Instant::now();
        assert_eq!(CloseRule::new(t).event(KeyRelease, t), None);
    }

    #[test]
    fn held_button_closes_after_a_wait() {
        let t = Instant::now();
        let mut rule = CloseRule::new(t);
        rule.event(ButtonPress, t);
        assert_eq!(rule.tick(at(t, 500)), None);
        assert!(rule.tick(at(t, 1000)).is_some());
    }

    #[test]
    fn jitter_is_ignored_and_movement_closes() {
        let t = Instant::now();
        let mut rule = CloseRule::new(t);
        assert_eq!(rule.event(Motion(100, 100), at(t, 600)), None);
        assert_eq!(rule.event(Motion(106, 95), at(t, 700)), None);
        assert!(rule.event(Motion(130, 100), at(t, 800)).is_some());
    }

    #[test]
    fn slow_drift_does_not_add_up() {
        let t = Instant::now();
        let mut rule = CloseRule::new(t);
        for step in 0..10u64 {
            let x = 100 + step as i32 * 4;
            assert_eq!(rule.event(Motion(x, 100), at(t, 1000 + step * 3000)), None);
        }
    }

    #[test]
    fn large_move_after_a_rest_closes() {
        let t = Instant::now();
        let mut rule = CloseRule::new(t);
        rule.event(Motion(100, 100), at(t, 600));
        assert!(rule.event(Motion(300, 100), at(t, 9000)).is_some());
    }
}
