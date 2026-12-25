//! `--thumbnails`: a picture of each XScreenSaver animation, taken from a small
//! window in the corner of the screen.

use anyhow::{Context, Result};
use saver_scenes::hacks;
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{ConnectionExt, CreateWindowAux, ImageFormat, WindowClass};

const WIDTH: u16 = 480;
const HEIGHT: u16 = 270;
/// Many animations start black and build up, some not for several seconds, so
/// the window is looked at again and again rather than once.
const SOONEST: Duration = Duration::from_secs(4);
const LATEST: Duration = Duration::from_secs(15);
const LOOK_EVERY: Duration = Duration::from_millis(500);
/// Enough of the window drawn on to make a picture worth keeping.
const ENOUGH: f32 = 0.02;

/// How much of an RGB picture is not black.
fn lit(rgb: &[u8]) -> f32 {
    let drawn = rgb.chunks_exact(3).filter(|p| p.iter().any(|&v| v > 24)).count();
    drawn as f32 / (rgb.len() / 3).max(1) as f32
}

pub fn make() -> Result<()> {
    let dir = hacks::thumbnail_dir().context("no home folder")?;
    std::fs::create_dir_all(&dir)?;
    let (conn, screen) = x11rb::connect(None).context("connecting to X11")?;
    let screen = &conn.setup().roots[screen];
    for hack in hacks::installed() {
        let picture = dir.join(format!("{}.jpg", hack.name));
        if picture.is_file() {
            continue;
        }
        // A new window each time, as some leave theirs unusable.
        let window = conn.generate_id()?;
        conn.create_window(
            screen.root_depth,
            window,
            screen.root,
            screen.width_in_pixels.saturating_sub(WIDTH + 40) as i16,
            screen.height_in_pixels.saturating_sub(HEIGHT + 40) as i16,
            WIDTH,
            HEIGHT,
            0,
            WindowClass::INPUT_OUTPUT,
            screen.root_visual,
            &CreateWindowAux::new()
                .background_pixel(screen.black_pixel)
                // Placed where we say, without a title bar or focus.
                .override_redirect(1),
        )?;
        conn.map_window(window)?;
        conn.flush()?;
        let child = hacks::command(&hack.program)
            .arg("--window-id")
            .arg(format!("{window:#x}"))
            .spawn();
        if let Ok(mut child) = child {
            let started = Instant::now();
            // The fullest look so far, and how full it was.
            let mut best: (f32, Vec<u8>) = (0.0, Vec::new());
            loop {
                std::thread::sleep(LOOK_EVERY);
                let waited = started.elapsed();
                let ended = !matches!(child.try_wait(), Ok(None));
                if waited < SOONEST && !ended {
                    continue;
                }
                let image = conn
                    .get_image(ImageFormat::Z_PIXMAP, window, 0, 0, WIDTH, HEIGHT, !0)?
                    .reply();
                if let Ok(image) = image {
                    // Four bytes a pixel: blue, green, red and one unused.
                    let rgb: Vec<u8> = image.data.as_chunks::<4>().0.iter().flat_map(|p| [p[2], p[1], p[0]]).collect();
                    let full = lit(&rgb);
                    if full > best.0 {
                        best = (full, rgb);
                    }
                }
                if best.0 >= ENOUGH || ended || waited >= LATEST {
                    break;
                }
            }
            let _ = child.kill();
            let _ = child.wait();
            // A black picture says nothing, so none is kept.
            if best.0 > 0.0 {
                image::save_buffer(&picture, &best.1, WIDTH.into(), HEIGHT.into(), image::ColorType::Rgb8)?;
                eprintln!("pictured {}", hack.name);
            } else {
                eprintln!("{} stayed black for {} seconds; no picture", hack.name, started.elapsed().as_secs());
            }
        }
        conn.destroy_window(window)?;
        conn.flush()?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_drawn_pixels_count_as_lit() {
        assert_eq!(super::lit(&[]), 0.0);
        assert_eq!(super::lit(&[0, 0, 0, 24, 24, 24]), 0.0);
        assert_eq!(super::lit(&[0, 0, 0, 0, 200, 0]), 0.5);
    }
}
