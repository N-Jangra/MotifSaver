//! `motifsaver-gui`: the settings window.

mod clamp;
mod editor;
mod pages;
mod scenes;
mod ui;

use gtk::prelude::*;
use gtk::{gdk, gio, glib};

/// The desktop entry's `StartupWMClass` names the window by this.
const APP_ID: &str = "local.MotifSaver";

fn main() -> glib::ExitCode {
    // A settings window has nothing for the graphics card to do, and drawing
    // without it keeps the driver out of memory.
    if std::env::var_os("GSK_RENDERER").is_none() {
        std::env::set_var("GSK_RENDERER", "cairo");
    }
    let app = gtk::Application::new(Some(APP_ID), gio::ApplicationFlags::FLAGS_NONE);
    app.connect_startup(|_| {
        let css = gtk::CssProvider::new();
        css.load_from_string(include_str!("style.css"));
        if let Some(display) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(&display, &css, gtk::STYLE_PROVIDER_PRIORITY_APPLICATION);
        }
    });
    // Opening it again only brings the window forward.
    app.connect_activate(|app| match app.active_window() {
        Some(window) => window.present(),
        None => pages::open(app),
    });
    // Previews and long jobs started here end with the window.
    app.connect_shutdown(|_| saver_cli::actions::close());
    app.run_with_args::<&str>(&[])
}
