use crate::art::mix;
use crate::draw::{font, rainbow, text, Mask};
use crate::{pixel_look, Canvas, Scene};
use ascii_core::AsciiSettings;
use chrono::{Local, Timelike};

/// The time, large, drifting slowly so that no pixel stays lit for long.
pub struct Clock {
    with_date: bool,
    time: Mask,
    date: Mask,
    shown: String,
}

impl Clock {
    pub fn new(with_date: bool) -> Self {
        Self { with_date, time: Mask::default(), date: Mask::default(), shown: String::new() }
    }
}

impl Scene for Clock {
    fn settings(&self) -> AsciiSettings {
        pixel_look()
    }

    fn resize(&mut self, canvas: &mut Canvas, width: u32, height: u32) {
        canvas.fit_rows(width, height, 540);
        self.shown.clear();
    }

    fn draw(&mut self, time: f32, canvas: &mut Canvas) {
        let now = Local::now();
        let clock = now.format("%H:%M").to_string();
        // Text is drawn afresh only when the minute changes.
        if clock != self.shown {
            if let Some(font) = font() {
                self.time = text(font, &clock, 170.0);
                let day = now.format("%A, %-d %B %Y").to_string();
                self.date = text(font, &day, 38.0);
            }
            self.shown = clock;
        }
        canvas.clear([0.0; 3]);
        canvas.dust(time);
        let date_height = if self.with_date { self.date.height } else { 0 };
        let room = |size: usize, space: u32| (space as f32 - size as f32).max(0.0);
        let widest = self.time.width.max(if self.with_date { self.date.width } else { 0 });
        let across = room(widest, canvas.width) * (0.5 + 0.45 * (time * 0.021).sin());
        let down = room(self.time.height + date_height, canvas.height)
            * (0.5 + 0.45 * (time * 0.034).sin());
        let left = |mask: &Mask| (across + (widest - mask.width) as f32 / 2.0) as i32;
        // The colour of the figures drifts, and a glow sits behind them.
        let tint = rainbow(time * 0.012 + 0.55);
        let middle = across + widest as f32 / 2.0;
        canvas.glow(middle, down + self.time.height as f32 * 0.5, widest as f32 * 0.55, tint, 0.09 + 0.03 * (time * 0.9).sin());
        canvas.stamp(&self.time, left(&self.time), down as i32, mix([0.94, 0.95, 1.0], tint, 0.3));
        // A line under the figures fills as the minute goes.
        let gone = (now.second() as f32 + now.nanosecond() as f32 / 1e9) / 60.0;
        let (long, under) = (self.time.width as f32 * 0.8, down + self.time.height as f32 - 4.0);
        canvas.rect(middle - long / 2.0, under, long, 3.0, tint, 0.2);
        canvas.rect(middle - long / 2.0, under, long * gone, 3.0, tint, 0.9);
        canvas.glow(middle - long / 2.0 + long * gone, under + 1.5, 16.0, tint, 0.9);
        if self.with_date {
            let below = down as i32 + self.time.height as i32 + 8;
            canvas.stamp(&self.date, left(&self.date), below, [0.5, 0.58, 0.7]);
        }
    }
}
