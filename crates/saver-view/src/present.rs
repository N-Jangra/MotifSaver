//! Puts a scene's small picture on a window and lets the display server
//! stretch it. Nothing of the graphics stack is loaded into this process, which
//! would take about 100 MB to do the same.

use anyhow::{Context, Result};
use std::collections::HashMap;
use x11rb::connection::Connection;
use x11rb::protocol::composite::{ConnectionExt as _, Redirect};
use x11rb::protocol::render::{ConnectionExt as _, CreatePictureAux, PictOp, Pictformat, Picture, Repeat, Transform};
use x11rb::protocol::xproto::{
    ConnectionExt as _, CreateGCAux, CreateWindowAux, Gcontext, ImageFormat, Pixmap, Window, WindowClass,
};
use x11rb::rust_connection::RustConnection;

/// What the server holds for one window.
struct Target {
    pixmap: Pixmap,
    gc: Gcontext,
    from: Picture,
    to: Picture,
    depth: u8,
    canvas: (u32, u32),
    window: (u32, u32),
}

pub struct Direct {
    conn: RustConnection,
    targets: HashMap<u32, Target>,
    /// The picture in the order the server wants it, reused between frames.
    pixels: Vec<u8>,
    small: Option<Small>,
}

/// A window nobody sees, for a program to draw a small picture in.
struct Small {
    window: Window,
    /// What has been drawn in it, once the screen's window is up.
    pixmap: Option<Pixmap>,
    waited: u32,
    size: (u32, u32),
    /// The windows it is stretched over.
    over: Vec<(u32, (u32, u32), Picture, Picture)>,
}

/// The longer side of the picture another program is asked to draw.
const MOST_WIDE: u32 = 1920;

/// The size to have a program draw, for a screen of this size.
pub fn small_size((w, h): (u32, u32)) -> (u32, u32) {
    let long = w.max(h).max(1);
    if long <= MOST_WIDE {
        return (w, h);
    }
    let part = |v: u32| ((u64::from(v) * u64::from(MOST_WIDE) / u64::from(long)) as u32).max(1);
    (part(w), part(h))
}

/// How far to step through the picture for each pixel of the window, in the
/// server's 16.16 fixed point.
fn step(canvas: u32, window: u32) -> i32 {
    ((u64::from(canvas) << 16) / u64::from(window.max(1))) as i32
}

/// Red, green, blue, unused to blue, green, red, unused.
fn swap(rgba: &[u8], out: &mut Vec<u8>) {
    out.clear();
    out.extend(rgba.as_chunks::<4>().0.iter().flat_map(|p| [p[2], p[1], p[0], 0]));
}

impl Direct {
    pub fn new() -> Result<Self> {
        let (conn, _) = x11rb::connect(None).context("connecting to X11")?;
        conn.render_query_version(0, 11)?.reply().context("the display cannot scale pictures")?;
        Ok(Self { conn, targets: HashMap::new(), pixels: Vec::new(), small: None })
    }

    fn format_of(&self, window: u32) -> Result<(Pictformat, u8)> {
        let visual = self.conn.get_window_attributes(window)?.reply()?.visual;
        let formats = self.conn.render_query_pict_formats()?.reply()?;
        for screen in &formats.screens {
            for depth in &screen.depths {
                if let Some(found) = depth.visuals.iter().find(|v| v.visual == visual) {
                    return Ok((found.format, depth.depth));
                }
            }
        }
        anyhow::bail!("no picture format for the window")
    }

    fn target(&mut self, window: u32, canvas: (u32, u32), size: (u32, u32)) -> Result<()> {
        if self.targets.get(&window).is_some_and(|t| t.canvas == canvas && t.window == size) {
            return Ok(());
        }
        self.forget(window)?;
        let (format, depth) = self.format_of(window)?;
        let conn = &self.conn;
        let (pixmap, gc) = (conn.generate_id()?, conn.generate_id()?);
        let (from, to) = (conn.generate_id()?, conn.generate_id()?);
        conn.create_pixmap(depth, pixmap, window, canvas.0.try_into()?, canvas.1.try_into()?)?;
        conn.create_gc(gc, pixmap, &CreateGCAux::new())?;
        // Padded, so that the edges do not fade into nothing when stretched.
        conn.render_create_picture(from, pixmap, format, &CreatePictureAux::new().repeat(Repeat::PAD))?;
        conn.render_create_picture(to, window, format, &CreatePictureAux::new())?;
        self.stretch(from, canvas, size)?;
        self.targets.insert(window, Target { pixmap, gc, from, to, depth, canvas, window: size });
        Ok(())
    }

    /// Draws the picture over the whole of a window `size` pixels large.
    pub fn show(&mut self, window: u32, size: (u32, u32), canvas: (u32, u32), rgba: &[u8]) -> Result<()> {
        self.target(window, canvas, size)?;
        swap(rgba, &mut self.pixels);
        let t = &self.targets[&window];
        self.conn.put_image(ImageFormat::Z_PIXMAP, t.pixmap, t.gc, canvas.0.try_into()?, canvas.1.try_into()?, 0, 0, 0, t.depth, &self.pixels)?;
        self.conn.render_composite(PictOp::SRC, t.from, x11rb::NONE, t.to, 0, 0, 0, 0, 0, 0, size.0.try_into()?, size.1.try_into()?)?;
        // A reply, so that frames cannot pile up if the server falls behind,
        // and so that its errors are heard of.
        self.conn.get_input_focus()?.reply()?;
        if let Some(event) = self.conn.poll_for_event()? {
            if let x11rb::protocol::Event::Error(error) = event {
                anyhow::bail!("the display refused the picture: {error:?}");
            }
        }
        Ok(())
    }

    /// Makes a window `size` large inside `parent`, kept off the screen, and
    /// gives its number to draw into.
    pub fn open_small(&mut self, parent: u32, size: (u32, u32)) -> Result<Window> {
        self.close_small();
        self.conn.composite_query_version(0, 4)?.reply().context("no off-screen drawing")?;
        let window = self.conn.generate_id()?;
        self.conn.create_window(
            x11rb::COPY_DEPTH_FROM_PARENT,
            window,
            parent,
            0,
            0,
            size.0.try_into()?,
            size.1.try_into()?,
            0,
            WindowClass::INPUT_OUTPUT,
            x11rb::COPY_FROM_PARENT,
            &CreateWindowAux::new().background_pixel(0),
        )?;
        // Redirected before it is mapped, so that it never appears.
        self.conn.composite_redirect_window(window, Redirect::MANUAL)?.check()?;
        self.conn.map_window(window)?.check()?;
        self.small = Some(Small { window, pixmap: None, waited: 0, size, over: Vec::new() });
        Ok(window)
    }

    /// Stretches what has been drawn in the small window over these windows.
    pub fn copy_small(&mut self, windows: &[(u32, (u32, u32))]) -> Result<()> {
        let Some(mut small) = self.small.take() else { return Ok(()) };
        let result = self.copy(&mut small, windows);
        self.small = Some(small);
        result
    }

    fn copy(&self, small: &mut Small, windows: &[(u32, (u32, u32))]) -> Result<()> {
        let pixmap = match small.pixmap {
            Some(pixmap) => pixmap,
            None => {
                // Refused until the screen's window has been put up.
                let pixmap = self.conn.generate_id()?;
                if let Err(error) = self.conn.composite_name_window_pixmap(small.window, pixmap)?.check() {
                    small.waited += 1;
                    anyhow::ensure!(small.waited < 200, "cannot read the small picture: {error}");
                    return Ok(());
                }
                small.pixmap = Some(pixmap);
                pixmap
            }
        };
        for &(window, size) in windows {
            if !small.over.iter().any(|o| o.0 == window && o.1 == size) {
                let (format, _) = self.format_of(window)?;
                let (from, to) = (self.conn.generate_id()?, self.conn.generate_id()?);
                self.conn.render_create_picture(from, pixmap, format, &CreatePictureAux::new().repeat(Repeat::PAD))?;
                self.conn.render_create_picture(to, window, format, &CreatePictureAux::new())?;
                self.stretch(from, small.size, size)?;
                small.over.push((window, size, from, to));
            }
            let Some(&(_, _, from, to)) = small.over.iter().find(|o| o.0 == window && o.1 == size) else { continue };
            self.conn.render_composite(PictOp::SRC, from, x11rb::NONE, to, 0, 0, 0, 0, 0, 0, size.0.try_into()?, size.1.try_into()?)?;
        }
        self.conn.get_input_focus()?.reply()?;
        Ok(())
    }

    pub fn close_small(&mut self) {
        let Some(small) = self.small.take() else { return };
        for (_, _, from, to) in small.over {
            let _ = self.conn.render_free_picture(from);
            let _ = self.conn.render_free_picture(to);
        }
        if let Some(pixmap) = small.pixmap {
            let _ = self.conn.free_pixmap(pixmap);
        }
        let _ = self.conn.destroy_window(small.window);
        let _ = self.conn.flush();
    }

    /// Has `picture`, `canvas` large, fill a window `size` large.
    fn stretch(&self, picture: Picture, canvas: (u32, u32), size: (u32, u32)) -> Result<()> {
        let matrix = Transform {
            matrix11: step(canvas.0, size.0),
            matrix12: 0,
            matrix13: 0,
            matrix21: 0,
            matrix22: step(canvas.1, size.1),
            matrix23: 0,
            matrix31: 0,
            matrix32: 0,
            matrix33: 1 << 16,
        };
        self.conn.render_set_picture_transform(picture, matrix)?;
        self.conn.render_set_picture_filter(picture, b"bilinear", &[])?;
        Ok(())
    }

    fn forget(&mut self, window: u32) -> Result<()> {
        if let Some(t) = self.targets.remove(&window) {
            self.conn.render_free_picture(t.from)?;
            self.conn.render_free_picture(t.to)?;
            self.conn.free_gc(t.gc)?;
            self.conn.free_pixmap(t.pixmap)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_are_reordered_and_steps_are_fixed_point() {
        let mut out = vec![9];
        swap(&[1, 2, 3, 255, 4, 5, 6, 255], &mut out);
        assert_eq!(out, [3, 2, 1, 0, 6, 5, 4, 0]);
        assert_eq!(step(160, 320), 1 << 15);
        assert_eq!(step(160, 0), 160 << 16);
        assert_eq!(small_size((3840, 2160)), (1920, 1080));
        assert_eq!(small_size((4096, 2304)), (1920, 1080));
        assert_eq!(small_size((1280, 800)), (1280, 800));
    }
}
