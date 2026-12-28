//! The window: a side bar and its seven pages.

use crate::clamp::clamp;
use crate::editor;
use crate::scenes::{self, Long};
use crate::ui::{self, App, Update};
use gtk::prelude::*;
use gtk::{gio, glib};
use saver_cli::{stats, actions};
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

const PAGES: [(&str, &str, &str); 7] = [
    ("now", "Now showing", "video-display-symbolic"),
    ("scenes", "Scenes", "view-grid-symbolic"),
    ("look", "Customize", "applications-graphics-symbolic"),
    ("media", "Media", "folder-symbolic"),
    ("xscreensaver", "XScreenSaver", "folder-download-symbolic"),
    ("resources", "Resources", "power-profile-performance-symbolic"),
    ("settings", "Settings", "preferences-system-symbolic"),
];

const CHANGE: &[(&str, &str)] = &[("0", "never while showing"), ("1", "1 minute"), ("2", "2 minutes"), ("5", "5 minutes"), ("10", "10 minutes"), ("30", "30 minutes"), ("60", "1 hour")];

fn heading(page: &gtk::Box, title: &str, about: &str) -> gtk::Box {
    let head = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    let words = ui::column(2);
    words.set_hexpand(true);
    words.append(&ui::label(title, "title-1"));
    words.append(&ui::label(about, "dim"));
    head.append(&words);
    page.append(&head);
    head
}

/// A page that scrolls as a whole.
fn scrolling(page: &gtk::Box, width: i32) -> gtk::Widget {
    page.set_margin_top(20);
    page.set_margin_bottom(70);
    page.set_margin_start(12);
    page.set_margin_end(12);
    gtk::ScrolledWindow::builder().child(&clamp(page, width)).hscrollbar_policy(gtk::PolicyType::Never).build().upcast()
}

fn flow(columns: u32) -> gtk::FlowBox {
    gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .max_children_per_line(columns)
        .column_spacing(10)
        .row_spacing(10)
        .homogeneous(true)
        .valign(gtk::Align::Start)
        .build()
}

fn empty(widget: &gtk::FlowBox) {
    while let Some(child) = widget.first_child() {
        widget.remove(&child);
    }
}

/// A figure with its name above and a note below.
fn figure(into: &gtk::FlowBox, name: &str) -> (gtk::Label, gtk::Label, gtk::Box) {
    let card = ui::card(2);
    card.append(&ui::label(name, "dim"));
    let value = ui::label("–", "big");
    let note = ui::label("", "dim");
    card.append(&value);
    card.append(&note);
    into.insert(&card, -1);
    (value, note, card)
}

fn daemon(app: &Rc<App>, what: &'static str, done: Option<&'static str>) {
    app.send(move || actions::daemon(what), done);
}

/// Chooses a folder or a picture and saves it under `key`.
pub fn pick(app: &Rc<App>, key: &'static str) {
    let dialog = gtk::FileDialog::new();
    let window = app.window.clone();
    let parent = gtk::Window::list_toplevels()
        .into_iter()
        .filter_map(|w| w.downcast::<gtk::Window>().ok())
        .find(|w| w.is_modal() && w.is_visible())
        .unwrap_or_else(|| window.upcast());
    let app = app.clone();
    let done = move |file: Result<gio::File, glib::Error>| {
        // Cancelling is an error, and changes nothing.
        if let Some(path) = file.ok().and_then(|f| f.path()) {
            app.set(key, path.display().to_string(), None);
        }
    };
    if key == "media-folder" {
        dialog.set_title("Videos and pictures for the screensaver");
        dialog.select_folder(Some(&parent), gio::Cancellable::NONE, done);
    } else {
        dialog.set_title("A picture to bounce");
        let filter = gtk::FileFilter::new();
        filter.set_name(Some("Pictures"));
        for suffix in ["png", "jpg", "jpeg", "webp", "bmp"] {
            filter.add_suffix(suffix);
        }
        dialog.set_default_filter(Some(&filter));
        dialog.open(Some(&parent), gio::Cancellable::NONE, done);
    }
}

fn now_page(app: &Rc<App>) -> gtk::Widget {
    let mut updates: Vec<Update> = Vec::new();
    let top = ui::column(12);
    let head = heading(&top, "Now showing", "What appears when the screensaver starts.");
    let a = app.clone();
    head.append(&ui::button("Browse full screen", move || scenes::preview(&a, "--all", true)));

    let (idle, words) = {
        let a = app.clone();
        let on = ui::button("Turn it on", move || daemon(&a, "on", Some("On, and it will start at every login")));
        ui::notice(Some(&on))
    };
    words.set_text("The screensaver will not start by itself yet. Turning it on runs its background service now and at every login.");
    top.append(&idle);
    let (blank, blank_words) = ui::notice(None);
    top.append(&blank);
    let (broken, broken_words) = ui::notice(None);
    top.append(&broken);

    let hero = ui::card(10);
    let across = gtk::Box::new(gtk::Orientation::Horizontal, 20);
    let picture = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    picture.set_size_request(320, -1);
    across.append(&picture);
    let body = ui::column(8);
    body.set_hexpand(true);
    body.set_valign(gtk::Align::Center);
    body.append(&ui::label("Now using", "dim"));
    let summary = ui::label("", "big");
    let detail = ui::label("", "dim");
    body.append(&summary);
    body.append(&detail);
    let change = ui::choice(app, CHANGE, |s| s["settings"]["change_minutes"].to_string(), |a, v| a.set("change-minutes", v, None), &mut updates);
    let shuffle = ui::set_switch(app, "shuffle", "/settings/shuffle", &mut updates);
    let a = app.clone();
    let clear = ui::button("Stop taking turns", move || a.set("rotate", "none".into(), None));
    let change_words = gtk::Label::new(Some("Change every"));
    let shuffle_words = gtk::Label::new(Some("Shuffle"));
    body.append(&ui::bar(&[change_words.upcast_ref(), change.upcast_ref(), shuffle_words.upcast_ref(), shuffle.upcast_ref()]));
    clear.set_halign(gtk::Align::Start);
    body.append(&clear);
    across.append(&body);
    hero.append(&across);
    top.append(&hero);

    let long = Long::new(app, vec![clamp(&top, scenes::WIDE).upcast()]);
    let weak = Rc::downgrade(&long);
    let shown = RefCell::new(String::new());
    updates.push(Box::new(move |app, state| {
        let rotate = ui::strings(state, "/settings/rotate");
        let current = rotate.first().cloned().unwrap_or_else(|| ui::text(state, "/settings/scene").into());
        let title = scenes::title(state, &current);
        if rotate.len() > 1 {
            summary.set_text(&format!("{} scenes take turns", rotate.len()));
            let mut names = rotate.iter().take(5).map(|n| scenes::title(state, n)).collect::<Vec<_>>().join(", ");
            if rotate.len() > 5 {
                names += &format!(" and {} more", rotate.len() - 5);
            }
            if ui::number(state, "/settings/change_minutes") == 0.0 {
                names += ". One each time it starts.";
            }
            detail.set_text(&names);
        } else {
            summary.set_text(&title);
            let about = scenes::description(state, &current);
            detail.set_text(if about.is_empty() { "XScreenSaver animation" } else { &about });
        }
        let key = format!("{current}\n{}\n{}", app.media.borrow().0, app.media.borrow().1.is_some());
        if *shown.borrow() != key {
            *shown.borrow_mut() = key;
            if let Some(old) = picture.first_child() {
                picture.remove(&old);
            }
            let art = scenes::art(app, &current, &title, 180);
            art.set_hexpand(true);
            picture.append(&art);
        }
        clear.set_visible(!rotate.is_empty());
        idle.set_visible(state["daemon"].is_null());
        let warning = ui::text(state, "/blank");
        blank.set_visible(!warning.is_empty());
        blank_words.set_text(&format!("{}. Choose a shorter time under Settings, or set Settings › Power › Screen Blank in GNOME to longer or Never.", warning.replace("warning: ", "")));
        let warnings = ui::strings(state, "/warnings");
        broken.set_visible(!warnings.is_empty());
        broken_words.set_text(&format!("Settings file: {}", warnings.join("; ")));
        if let Some(long) = weak.upgrade() {
            let sections = if rotate.is_empty() { Vec::new() } else { vec![("Taking turns".to_string(), rotate)] };
            long.show(app, sections, state);
        }
    }));
    app.updates.borrow_mut().append(&mut updates);
    let view = long.view.clone();
    // The update above holds it weakly, as the list holds what is above it.
    app.watch(move |_, _| {
        let _ = &long;
    });
    view.upcast()
}

fn scenes_page(app: &Rc<App>) -> gtk::Widget {
    let page = ui::column(6);
    let top = ui::column(8);
    top.set_margin_top(20);
    top.set_margin_start(12);
    top.set_margin_end(12);
    heading(&top, "Scenes", "Use one scene, or switch on Take turns for several.");
    let search = gtk::SearchEntry::builder().placeholder_text("Search scenes").build();
    let group = Rc::new(RefCell::new(String::new()));
    let filters = gtk::FlowBox::builder().selection_mode(gtk::SelectionMode::None).max_children_per_line(30).build();
    top.append(&search);
    top.append(&filters);
    page.append(&clamp(&top, scenes::WIDE));
    let long = Long::new(app, Vec::new());
    page.append(&long.view);

    let listed = {
        let (long, group, search) = (long.clone(), group.clone(), search.clone());
        Rc::new(move |app: &App, state: &Value| {
            let wanted = search.text().trim().to_lowercase();
            let chosen = group.borrow().clone();
            let mut sections: Vec<(String, Vec<String>)> = Vec::new();
            for scene in ui::list(state, "/scenes") {
                let (name, of, about) = (ui::text(scene, "/name"), ui::text(scene, "/group"), ui::text(scene, "/description"));
                if !chosen.is_empty() && of != chosen {
                    continue;
                }
                if !format!("{of} {} {about}", name.replace('-', " ")).to_lowercase().contains(&wanted) {
                    continue;
                }
                match sections.iter_mut().find(|s| s.0 == of) {
                    Some(section) => section.1.push(name.into()),
                    None => sections.push((of.into(), vec![name.into()])),
                }
            }
            if sections.is_empty() {
                sections.push(("No scene matches.".into(), Vec::new()));
            }
            long.show(app, sections, state);
        })
    };
    let (a, l) = (app.clone(), listed.clone());
    search.connect_search_changed(move |_| l(&a, &a.state.borrow().clone()));
    let made = Cell::new(false);
    app.watch(move |app, state| {
        if !made.replace(true) {
            let mut names = vec![String::new()];
            for scene in ui::list(state, "/scenes") {
                let of = ui::text(scene, "/group");
                if !names.iter().any(|n| n == of) {
                    names.push(of.into());
                }
            }
            let mut first: Option<gtk::ToggleButton> = None;
            for name in names {
                let chip = gtk::ToggleButton::with_label(if name.is_empty() { "All" } else { &name });
                chip.set_group(first.as_ref());
                chip.set_active(name.is_empty());
                let (app, group, listed) = (app.clone(), group.clone(), listed.clone());
                chip.connect_toggled(move |c| {
                    if c.is_active() {
                        *group.borrow_mut() = name.clone();
                        listed(&app, &app.state.borrow().clone());
                    }
                });
                chip.set_halign(gtk::Align::Start);
                filters.insert(&chip, -1);
                first.get_or_insert(chip);
            }
        }
        listed(app, state);
    });
    page.upcast()
}

fn look_page(app: &Rc<App>) -> gtk::Widget {
    let mut updates: Vec<Update> = Vec::new();
    let page = ui::column(10);
    heading(&page, "Customize", "The look of every scene. To change one scene, or its words, choose Edit on it.");
    page.append(&ui::label("All scenes", "heading"));
    let all = ui::card(10);
    all.append(&ui::look(app, "", &mut updates));
    let current = |state: &Value| {
        ui::strings(state, "/settings/rotate").first().cloned().unwrap_or_else(|| ui::text(state, "/settings/scene").into())
    };
    let a = app.clone();
    let try_it = ui::button("Preview", move || {
        let name = current(&a.state.borrow());
        scenes::preview(&a, &name, false);
    });
    let a = app.clone();
    let reset = ui::button("Reset to normal", move || {
        a.send(|| ui::save(&[("speed", "1"), ("brightness", "1"), ("colour", "theme")], None), Some("Back to normal"));
    });
    all.append(&ui::row("Try it", "Shows your chosen scene", &ui::bar(&[try_it.upcast_ref(), reset.upcast_ref()])));
    page.append(&all);

    page.append(&ui::label("Screens and turns", "heading"));
    let turns = ui::card(10);
    let screens = ui::segments(
        app,
        &[("same", "Same on all"), ("different", "Different on each")],
        |s| if ui::flag(s, "/settings/each_screen") { "different" } else { "same" }.into(),
        |a, v| a.set("screens", v, None),
        &mut updates,
    );
    let screens_row = ui::row("Two or more screens", "What each screen shows", &screens);
    let hint = ui::label("Switch on Take turns for two or more scenes first", "dim");
    turns.append(&screens_row);
    turns.append(&hint);
    let change = ui::choice(app, CHANGE, |s| s["settings"]["change_minutes"].to_string(), |a, v| a.set("change-minutes", v, None), &mut updates);
    turns.append(&ui::row("Change every", "While scenes take turns", &change));
    let shuffle = ui::set_switch(app, "shuffle", "/settings/shuffle", &mut updates);
    turns.append(&ui::row("Shuffle", "Take turns in random order", &shuffle));
    page.append(&turns);

    page.append(&ui::label("Scenes with their own look", "heading"));
    let owned = ui::card(8);
    page.append(&owned);
    let shown: RefCell<Option<Vec<String>>> = RefCell::default();
    updates.push(Box::new(move |app, state| {
        hint.set_visible(ui::flag(state, "/settings/each_screen") && ui::list(state, "/settings/rotate").len() < 2 && ui::text(state, "/settings/scene") != "media");
        let names: Vec<String> = state["settings"]["scenes"]
            .as_object()
            .map(|o| o.iter().filter(|(_, v)| editor::has_own(v)).map(|(k, _)| k.clone()).collect())
            .unwrap_or_default();
        if shown.borrow().as_ref() == Some(&names) {
            return;
        }
        while let Some(child) = owned.first_child() {
            owned.remove(&child);
        }
        if names.is_empty() {
            owned.append(&ui::label("None. Choose Edit on a scene to give it its own.", "dim"));
        }
        for name in &names {
            let words = ui::label(&scenes::title(state, name), "");
            words.set_hexpand(true);
            let (a, n) = (app.clone(), name.clone());
            let edit = ui::button("Edit", move || editor::open(&a, &n));
            let (a, n) = (app.clone(), name.clone());
            let reset = ui::button("Reset", move || editor::forget(&a, &n));
            owned.append(&ui::bar(&[words.upcast_ref(), edit.upcast_ref(), reset.upcast_ref()]));
        }
        *shown.borrow_mut() = Some(names);
    }));
    app.updates.borrow_mut().append(&mut updates);
    scrolling(&page, scenes::WIDE)
}

fn media_page(app: &Rc<App>) -> gtk::Widget {
    let mut updates: Vec<Update> = Vec::new();
    let page = ui::column(12);
    heading(&page, "Media", "Your own videos and pictures, shown by the media scene.");
    let picture = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    picture.set_size_request(360, -1);
    picture.set_valign(gtk::Align::Start);
    let body = ui::card(10);
    body.append(&ui::label("Folder", "dim"));
    let count = ui::label("", "big");
    body.append(&count);
    body.append(&ui::label("Videos, GIFs and pictures in it are shown in turn.", "dim"));
    let folder = ui::entry(
        app,
        |s| ui::text(s, "/settings/media_folder").into(),
        |a, v| a.set("media-folder", if v.is_empty() { "none".into() } else { v }, None),
        &mut updates,
    );
    folder.set_placeholder_text(Some("~/Pictures/Videos"));
    let a = app.clone();
    let choose = ui::button("Choose…", move || pick(&a, "media-folder"));
    body.append(&ui::bar(&[folder.upcast_ref(), choose.upcast_ref()]));
    let ascii = ui::set_switch(app, "ascii", "/settings/ascii", &mut updates);
    body.append(&ui::row("Draw as ASCII art", "", &ascii));
    let a = app.clone();
    let use_it = ui::button("Use as screensaver", move || scenes::choose(&a, "media"));
    use_it.add_css_class("suggested-action");
    let a = app.clone();
    let show = ui::button("Preview", move || scenes::preview(&a, "media", false));
    body.append(&ui::bar(&[use_it.upcast_ref(), show.upcast_ref()]));
    body.set_hexpand(true);
    page.append(&ui::bar(&[picture.upcast_ref(), body.upcast_ref()]));
    let shown = RefCell::new(String::new());
    updates.push(Box::new(move |app, state| {
        let files = ui::number(state, "/media");
        count.set_text(&match files {
            _ if ui::text(state, "/settings/media_folder").is_empty() => "No folder chosen".into(),
            n if n == 1.0 => "1 file".into(),
            n => format!("{n} files"),
        });
        let key = format!("{}\n{}", app.media.borrow().0, app.media.borrow().1.is_some());
        if *shown.borrow() != key {
            *shown.borrow_mut() = key;
            if let Some(old) = picture.first_child() {
                picture.remove(&old);
            }
            let art = scenes::art(app, "media", "media", 200);
            art.set_hexpand(true);
            picture.append(&art);
        }
    }));
    app.updates.borrow_mut().append(&mut updates);
    scrolling(&page, scenes::WIDE)
}

fn xscreensaver_page(app: &Rc<App>) -> (gtk::Widget, Rc<dyn Fn()>) {
    let page = ui::column(12);
    let head = heading(&page, "XScreenSaver", "Hundreds of extra animations from the XScreenSaver project.");

    let figures = flow(3);
    let (total, total_note, _) = figure(&figures, "Animations");
    total_note.set_text("listed below");
    let (have, _, have_card) = figure(&figures, "Preview pictures");
    let progress = gtk::ProgressBar::new();
    have_card.append(&progress);
    let (ready, ready_note, _) = figure(&figures, "Packages ready");
    page.append(&figures);

    let search = gtk::SearchEntry::builder().placeholder_text("Search animations").hexpand(true).build();
    let filter = gtk::DropDown::from_strings(&["All", "In use", "With a picture", "Without a picture"]);
    let size = gtk::DropDown::from_strings(&["12 a page", "24 a page", "48 a page"]);
    size.set_selected(1);
    page.append(&ui::bar(&[search.upcast_ref(), filter.upcast_ref(), size.upcast_ref()]));

    let make = |app: &Rc<App>| {
        let a = app.clone();
        ui::button("Make preview pictures", move || a.send(|| actions::job(&["--thumbnails"], "motifsaver-view"), None))
    };
    let cancel = |app: &Rc<App>| {
        let a = app.clone();
        ui::button("Cancel", move || a.send(actions::cancel, None))
    };
    let (make_top, cancel_top) = (make(app), cancel(app));
    let (missing, missing_words) = ui::notice(Some(&make_top));
    missing.append(&cancel_top);
    page.append(&missing);

    let gallery = flow(5);
    gallery.set_min_children_per_line(4);
    page.append(&gallery);
    let pages = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    pages.set_halign(gtk::Align::Center);
    page.append(&pages);

    let setup = ui::column(10);
    let get = ui::card(8);
    get.append(&ui::label("Get the missing ones", "heading"));
    get.append(&ui::label("Open a terminal (Ctrl+Alt+T), paste with Ctrl+Shift+V, press Enter, type your password, then choose Check again.", "dim"));
    let command = ui::label("", "monospace");
    command.set_selectable(true);
    command.set_hexpand(true);
    let (a, c) = (app.clone(), command.clone());
    let copy = ui::button("Copy", move || {
        a.window.clipboard().set_text(&c.text());
        a.say("Copied", false);
    });
    get.append(&ui::bar(&[command.upcast_ref(), copy.upcast_ref()]));
    get.set_visible(false);
    setup.append(&get);
    let packages = flow(4);
    setup.append(&packages);
    let pictures = ui::card(8);
    pictures.append(&ui::label("Preview pictures", "heading"));
    pictures.append(&ui::label("A small window in the corner shows each animation for a few seconds. Do not cover it.", "dim"));
    let pictured = ui::label("", "");
    pictured.set_hexpand(true);
    let (make_low, cancel_low) = (make(app), cancel(app));
    pictures.append(&ui::bar(&[pictured.upcast_ref(), make_low.upcast_ref(), cancel_low.upcast_ref()]));
    setup.append(&pictures);
    let expander = gtk::Expander::builder().label("Packages and preview pictures").child(&setup).build();
    page.append(&expander);

    let at = Rc::new(Cell::new(0usize));
    // What the tiles were made from, so that they are only made when it changes.
    let made = Rc::new(RefCell::new(String::new()));
    type List = Rc<dyn Fn(&Rc<App>)>;
    let again: Rc<RefCell<Option<List>>> = Rc::default();
    let list: List = {
        let (at, made, again, search, filter, size, gallery, pages) =
            (at.clone(), made.clone(), Rc::downgrade(&again), search.clone(), filter.clone(), size.clone(), gallery.clone(), pages.clone());
        Rc::new(move |app: &Rc<App>| {
            let state = app.state.borrow().clone();
            let wanted = search.text().trim().to_lowercase();
            let rotate = ui::strings(&state, "/settings/rotate");
            let used = |name: &str| if rotate.is_empty() { ui::text(&state, "/settings/scene") == name } else { rotate.iter().any(|n| n == name) };
            let found: Vec<(&str, bool)> = ui::list(&state, "/hacks")
                .iter()
                .map(|h| (ui::text(h, "/name"), ui::flag(h, "/picture"), ui::text(h, "/title")))
                .filter(|(name, picture, title)| {
                    format!("{title} {name}").to_lowercase().contains(&wanted)
                        && match filter.selected() {
                            1 => used(name),
                            2 => *picture,
                            3 => !*picture,
                            _ => true,
                        }
                })
                .map(|(name, picture, _)| (name, picture))
                .collect();
            let each = [12, 24, 48][size.selected().min(2) as usize];
            let last = found.len().div_ceil(each).saturating_sub(1);
            let page = at.get().min(last);
            at.set(page);
            let shown = &found[(page * each).min(found.len())..((page + 1) * each).min(found.len())];
            let key = format!("{shown:?} {page}/{last} {}", found.len());
            if *made.borrow() == key {
                scenes::mark_all(app, gallery.upcast_ref(), &state);
                return;
            }
            *made.borrow_mut() = key;
            empty(&gallery);
            for (name, _) in shown {
                gallery.insert(&scenes::tile(app, name), -1);
            }
            if shown.is_empty() {
                let words = if ui::list(&state, "/hacks").is_empty() { "No animations are installed. See below." } else { "No animation matches." };
                gallery.insert(&ui::label(words, "dim"), -1);
            }
            while let Some(child) = pages.first_child() {
                pages.remove(&child);
            }
            if last == 0 {
                return;
            }
            let go = |to: usize, words: &str, on: bool| {
                let (at, again, app) = (at.clone(), again.clone(), app.clone());
                let button = ui::button(words, move || {
                    at.set(to);
                    let list = again.upgrade().and_then(|a| a.borrow().clone());
                    if let Some(list) = list {
                        list(&app);
                    }
                });
                button.set_sensitive(on);
                pages.append(&button);
                button
            };
            go(page.saturating_sub(1), "‹ Previous", page > 0);
            let mut before = None;
            // The first, the last and those around this one.
            for n in (0..=last).filter(|&n| n == 0 || n == last || n.abs_diff(page) <= 2) {
                if before.is_some_and(|b| n - b > 1) {
                    pages.append(&gtk::Label::new(Some("…")));
                }
                before = Some(n);
                let button = go(n, &(n + 1).to_string(), true);
                if n == page {
                    button.add_css_class("suggested-action");
                }
            }
            go((page + 1).min(last), "Next ›", page < last);
            pages.append(&ui::label(&format!("{} animations", found.len()), "dim"));
        })
    };
    *again.borrow_mut() = Some(list.clone());
    // `again` holds the list for its own buttons, for as long as the window.
    let (a, l, p, keep) = (app.clone(), list.clone(), at.clone(), again);
    let refilter = Rc::new(move || {
        let _ = &keep;
        p.set(0);
        l(&a);
    });
    let r = refilter.clone();
    search.connect_search_changed(move |_| r());
    for drop in [&filter, &size] {
        let r = refilter.clone();
        drop.connect_selected_notify(move |_| r());
    }

    app.watch(move |app, state| {
        let hacks = ui::list(state, "/hacks");
        let with = hacks.iter().filter(|h| ui::flag(h, "/picture")).count();
        total.set_text(&hacks.len().to_string());
        have.set_text(&format!("{with} / {}", hacks.len()));
        progress.set_fraction(with as f64 / hacks.len().max(1) as f64);
        pictured.set_text(&format!("{with} of {} animations have one", hacks.len()));
        missing.set_visible(with < hacks.len());
        missing_words.set_text(&format!("{} animations have no preview picture yet.", hacks.len() - with));
        let busy = ui::flag(state, "/busy");
        for button in [&make_top, &make_low] {
            button.set_sensitive(!busy);
            button.set_label(if busy { "Working…" } else { "Make preview pictures" });
        }
        cancel_top.set_visible(busy);
        cancel_low.set_visible(busy);
        list(app);
    });

    // Asked of the package manager only when the page is looked at.
    let load: Rc<dyn Fn()> = Rc::new(move || {
        let (packages, get, command, ready, ready_note, expander) =
            (packages.clone(), get.clone(), command.clone(), ready.clone(), ready_note.clone(), expander.clone());
        ui::later(stats::packages, move |reply| {
            empty(&packages);
            let all = ui::list(&reply, "/packages");
            let mut missing = Vec::new();
            for package in all {
                let (name, have, expected) = (ui::text(package, "/name"), ui::number(package, "/have"), ui::number(package, "/expected"));
                let installed = ui::flag(package, "/installed");
                let whole = installed && have >= expected;
                if !whole {
                    missing.push(name.to_string());
                }
                let card = ui::card(4);
                card.append(&ui::label(name, "heading"));
                card.append(&ui::label(ui::text(package, "/about"), "dim"));
                card.append(&ui::label(&if !installed {
                    "Not installed".to_string()
                } else if whole {
                    format!("✓ {have} animations")
                } else {
                    format!("{} of {expected} missing from disk", expected - have)
                }, ""));
                packages.insert(&card, -1);
            }
            ready.set_text(&format!("{} of {}", all.len() - missing.len(), all.len()));
            ready_note.set_text(if missing.is_empty() { "nothing to install" } else { "some are missing" });
            get.set_visible(!missing.is_empty());
            if !missing.is_empty() {
                expander.set_expanded(true);
            }
            command.set_text(&format!("sudo apt install --reinstall {}", missing.join(" ")));
        });
    });
    let (a, l) = (app.clone(), load.clone());
    head.append(&ui::button("Check again", move || {
        l();
        a.refresh(true);
        a.say("Checked", false);
    }));
    (scrolling(&page, scenes::WIDE), load)
}

fn resources_page(app: &Rc<App>) -> (gtk::Widget, Rc<dyn Fn()>) {
    let page = ui::column(12);
    heading(&page, "Resources", "Live use by MotifSaver. Start a preview to see a scene's cost.");
    let figures = flow(4);
    let cpu = figure(&figures, "Processor");
    let memory = figure(&figures, "Memory");
    let gpu = figure(&figures, "GPU");
    let vram = figure(&figures, "GPU memory");
    cpu.1.set_text("of one core");
    memory.1.set_text("shared pages divided");
    gpu.1.set_text("NVIDIA only");
    page.append(&figures);
    let processes = gtk::Grid::builder().column_spacing(18).row_spacing(6).build();
    let card = ui::card(8);
    card.append(&ui::label("Processes", "heading"));
    card.append(&processes);
    page.append(&card);
    let bench = ui::card(8);
    bench.append(&ui::label("Benchmark", "heading"));
    bench.append(&ui::label("Shows each built-in scene in a small window for 8 seconds, about 75 minutes in all.", "dim"));
    let a = app.clone();
    let run = ui::button("Run benchmark", move || a.send(|| actions::job(&["bench"], "motifsaver"), None));
    let a = app.clone();
    let cancel = ui::button("Cancel", move || a.send(actions::cancel, None));
    bench.append(&ui::bar(&[run.upcast_ref(), cancel.upcast_ref()]));
    let results = gtk::Grid::builder().column_spacing(18).row_spacing(4).build();
    bench.append(&results);
    page.append(&bench);

    let shown = RefCell::new(Value::Null);
    app.watch(move |_, state| {
        let busy = ui::flag(state, "/busy");
        run.set_sensitive(!busy);
        run.set_label(if busy { "Working…" } else { "Run benchmark" });
        cancel.set_visible(busy);
        if *shown.borrow() == state["bench"] {
            return;
        }
        *shown.borrow_mut() = state["bench"].clone();
        let mut rows: Vec<Vec<String>> = ui::list(state, "/bench")
            .iter()
            .map(|r| vec![ui::text(r, "/scene").into(), format!("{}%", r["cpu"]), format!("{} MB", r["memory"]), format!("{}%", r["gpu"]), format!("{} MB", r["vram"])])
            .collect();
        if !rows.is_empty() {
            rows.insert(0, ["Scene", "CPU", "Memory", "GPU", "GPU memory"].map(String::from).to_vec());
        }
        ui::table(&results, &rows);
    });

    // Processor use is the change in processor time between two readings.
    let before: Rc<RefCell<(f64, HashMap<u64, f64>)>> = Rc::default();
    let read: Rc<dyn Fn()> = Rc::new(move || {
        let (before, processes) = (before.clone(), processes.clone());
        let labels = [cpu.0.clone(), memory.0.clone(), gpu.0.clone(), vram.0.clone(), vram.1.clone()];
        ui::later(stats::json, move |now| {
            let time = ui::number(&now, "/time");
            let mut old = before.borrow_mut();
            let seconds = time - old.0;
            let mut sums = [0.0; 4];
            let mut rows = vec![["Process", "CPU", "Memory", "GPU", "GPU memory"].map(String::from).to_vec()];
            let mut ticks = HashMap::new();
            for p in ui::list(&now, "/processes") {
                let (pid, used) = (p["pid"].as_u64().unwrap_or(0), ui::number(p, "/ticks"));
                // Ticks are hundredths of a second, so this is percent of a core.
                let share = old.1.get(&pid).filter(|_| seconds > 0.0 && seconds < 10.0).map_or(0.0, |was| ((used - was) / seconds).max(0.0));
                ticks.insert(pid, used);
                let (bytes, busy, card) = (ui::number(p, "/memory"), ui::number(p, "/gpu"), ui::number(p, "/vram"));
                for (sum, v) in sums.iter_mut().zip([share, bytes, busy, card]) {
                    *sum += v;
                }
                rows.push(vec![format!("{} ({pid})", ui::text(p, "/name")), format!("{share:.1}%"), format!("{:.0} MB", bytes / 1048576.0), format!("{busy}%"), format!("{card} MB")]);
            }
            *old = (time, ticks);
            labels[0].set_text(&format!("{:.0}%", sums[0]));
            labels[1].set_text(&format!("{:.0} MB", sums[1] / 1048576.0));
            labels[2].set_text(&format!("{:.0}%", sums[2]));
            labels[3].set_text(&format!("{:.0} MB", sums[3]));
            labels[4].set_text(&format!("{} processes", rows.len() - 1));
            ui::table(&processes, &rows);
        });
    });
    (scrolling(&page, scenes::WIDE), read)
}

fn settings_page(app: &Rc<App>) -> (gtk::Widget, Rc<dyn Fn()>) {
    let mut updates: Vec<Update> = Vec::new();
    let page = ui::column(10);
    heading(&page, "Settings", "When the screensaver starts, and what happens then.");
    let status = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    status.add_css_class("card");
    let words = ui::column(4);
    words.set_hexpand(true);
    let now = ui::label("", "heading");
    let detail = ui::label("", "monospace");
    words.append(&now);
    words.append(&detail);
    status.append(&words);
    let a = app.clone();
    let turn_on = ui::button("Turn on", move || daemon(&a, "on", None));
    turn_on.add_css_class("suggested-action");
    let a = app.clone();
    let show = ui::button("Show it now", move || daemon(&a, "show", None));
    status.append(&turn_on);
    status.append(&show);
    page.append(&status);

    page.append(&ui::label("Starting", "heading"));
    let starting = ui::card(10);
    let idle = ui::choice(app, &[("1", "1 minute"), ("2", "2 minutes"), ("3", "3 minutes"), ("5", "5 minutes"), ("10", "10 minutes"), ("15", "15 minutes"), ("30", "30 minutes"), ("60", "1 hour")],
        |s| s["settings"]["idle_minutes"].to_string(), |a, v| a.set("idle-minutes", v, None), &mut updates);
    starting.append(&ui::row("Start after", "Time without any input", &idle));
    let autostart = ui::switch(app, |a, on| a.send(move || actions::autostart(on), None));
    starting.append(&ui::row("Start at login", "Runs the background service", &autostart));
    page.append(&starting);

    page.append(&ui::label("Security", "heading"));
    let security = ui::card(10);
    let locking = ui::choice(app,
        &[("off", "Never"), ("0", "At once"), ("1", "After 1 minute of showing"), ("2", "After 2 minutes of showing"), ("5", "After 5 minutes of showing"), ("10", "After 10 minutes of showing"), ("15", "After 15 minutes of showing"), ("30", "After 30 minutes of showing")],
        |s| if ui::flag(s, "/settings/lock_on_exit") { s["settings"]["lock_after_minutes"].to_string() } else { "off".into() },
        |a, v| a.send(move || if v == "off" {
            ui::save(&[("lock-on-exit", "off")], None)
        } else {
            ui::save(&[("lock-after", &v), ("lock-on-exit", "on")], None)
        }, Some("Saved")),
        &mut updates);
    security.append(&ui::row("Ask for password", "When you come back", &locking));
    let with = ui::choice(app, &[("auto", "Auto"), ("system", "System lock screen"), ("password", "MotifSaver password")],
        |s| ui::text(s, "/settings/lock_with").into(), |a, v| a.set("lock-with", v, None), &mut updates);
    security.append(&ui::row("Password screen", "Who asks for it", &with));
    let needs = ui::label("MotifSaver password needs its GNOME extension", "dim");
    security.append(&needs);
    page.append(&security);

    page.append(&ui::label("Graphics card", "heading"));
    let graphics = ui::card(10);
    let (integrated, dedicated) = ascii_core::drivers::cards();
    let mut cards = vec![("auto", "Automatic (integrated if any)".to_string())];
    cards.extend(integrated.map(|n| ("integrated", format!("Integrated ({n})"))));
    cards.extend(dedicated.map(|n| ("dedicated", format!("Dedicated ({n})"))));
    let cards: Vec<(&str, &str)> = cards.iter().map(|c| (c.0, c.1.as_str())).collect();
    let gpu = ui::choice(app, &cards, |s| ui::text(s, "/settings/gpu").into(), |a, v| a.set("gpu", v, None), &mut updates);
    graphics.append(&ui::row("Draw with", "Which card shows the screensaver", &gpu));
    if integrated.is_none() || dedicated.is_none() {
        graphics.append(&ui::label("Only one card is visible to the system. An integrated card may be switched off in the BIOS.", "dim"));
    }
    page.append(&graphics);

    page.append(&ui::label("Power and storage", "heading"));
    let power = ui::card(10);
    let battery = ui::set_switch(app, "run-on-battery", "/settings/run_on_battery", &mut updates);
    power.append(&ui::row("Run on battery", "Off saves power", &battery));
    let fps = ui::choice(app, &[("15", "15 a second"), ("20", "20 a second"), ("30", "30 a second"), ("60", "60 a second")],
        |s| s["settings"]["fps"].to_string(), |a, v| a.set("fps", v, None), &mut updates);
    power.append(&ui::row("Frame rate", "Lower saves power", &fps));
    let size = ui::label("", "dim");
    let cache: Rc<dyn Fn(bool)> = {
        let (size, app) = (size.clone(), app.clone());
        Rc::new(move |clear| {
            let (size, app) = (size.clone(), app.clone());
            ui::later(move || actions::cache(clear), move |reply| {
                size.set_text(&format!("{:.1} MB of preview pictures and results", ui::number(&reply, "/bytes") / 1048576.0));
                if clear {
                    app.say("Cache cleared", false);
                    app.refresh(true);
                }
            });
        })
    };
    let c = cache.clone();
    let clear = ui::button("Clear cache", move || c(true));
    power.append(&ui::row("Cache", "", &ui::bar(&[clear.upcast_ref(), size.upcast_ref()])));
    page.append(&power);

    page.append(&ui::label("Backups", "heading"));
    let backups = ui::card(10);
    backups.append(&ui::label("The last five copies are kept, in ~/.config/motifsaver/backups. Changes within five minutes share one copy.", "dim"));
    let automatic = ui::set_switch(app, "backups", "/settings/backups", &mut updates);
    backups.append(&ui::row("Save backups automatically", "Only when settings change", &automatic));
    let copies = gtk::DropDown::from_strings(&[]);
    let names: Rc<RefCell<Vec<String>>> = Rc::default();
    let list: Rc<dyn Fn()> = {
        let (copies, names) = (copies.clone(), names.clone());
        Rc::new(move || {
            let found = saver_scenes::config::path().map(|file| ascii_core::backup::list(&file)).unwrap_or_default();
            let times: Vec<String> = found
                .iter()
                .map(|b| {
                    gtk::glib::DateTime::from_unix_local(b.taken as i64)
                        .and_then(|t| t.format("%e %b, %H:%M:%S"))
                        .map_or_else(|_| b.taken.to_string(), |s| s.to_string())
                })
                .collect();
            let times: Vec<&str> = times.iter().map(String::as_str).collect();
            copies.set_model(Some(&gtk::StringList::new(&times)));
            names.replace(found.into_iter().map(|b| b.name).collect());
        })
    };
    let (a, chosen, known, again) = (app.clone(), copies.clone(), names.clone(), list.clone());
    let restore = ui::button("Restore", move || {
        let Some(name) = known.borrow().get(chosen.selected() as usize).cloned() else { return };
        a.send(move || {
            ascii_core::backup::restore(&saver_scenes::config::path()?, &name)?;
            // The service takes it up at once; without one there is nothing to tell.
            let _ = saver_cli::ask("reload");
            Ok("Settings restored".into())
        }, None);
        let again = again.clone();
        gtk::glib::timeout_add_local_once(std::time::Duration::from_secs(1), move || again());
    });
    let (a, again) = (app.clone(), list.clone());
    let keep = ui::button("Back up now", move || {
        a.send(|| {
            let made = ascii_core::backup::save(&saver_scenes::config::path()?, std::time::Duration::ZERO)?;
            Ok(if made { "Backed up" } else { "Already backed up" }.into())
        }, None);
        let again = again.clone();
        gtk::glib::timeout_add_local_once(std::time::Duration::from_secs(1), move || again());
    });
    backups.append(&ui::row("Earlier settings", "", &ui::bar(&[copies.upcast_ref(), restore.upcast_ref(), keep.upcast_ref()])));
    page.append(&backups);

    updates.push(Box::new(move |_, state| {
        let running = !state["daemon"].is_null();
        now.set_text(if running { "Screensaver is on" } else { "Screensaver is off" });
        let lines = ui::text(state, "/daemon").lines().filter(|l| !l.starts_with("scene:") && !l.starts_with("warning:")).collect::<Vec<_>>().join("\n");
        detail.set_text(if running { lines.trim() } else { "Not running." });
        turn_on.set_visible(!running);
        show.set_visible(running);
        autostart.set_active(ui::flag(state, "/autostart"));
        needs.set_visible(!ui::flag(state, "/settings/password_ready"));
    }));
    app.updates.borrow_mut().append(&mut updates);
    let load: Rc<dyn Fn()> = Rc::new(move || {
        cache(false);
        list();
    });
    (scrolling(&page, scenes::WIDE), load)
}

/// Light or dark: what was last picked here, else what the desktop uses.
fn theme(name: Option<bool>) -> bool {
    let file = saver_scenes::cache_dir().map(|d| d.join("window-theme"));
    if let (Some(dark), Some(file)) = (name, &file) {
        // Only a convenience, so a failure does not matter.
        let _ = file.parent().map(std::fs::create_dir_all);
        let _ = std::fs::write(file, if dark { "dark" } else { "light" });
    }
    let saved = file.and_then(|f| std::fs::read_to_string(f).ok());
    let dark = name.unwrap_or_else(|| match saved.as_deref() {
        Some(saved) => saved == "dark",
        None => gio::SettingsSchemaSource::default()
            .and_then(|s| s.lookup("org.gnome.desktop.interface", true))
            .is_some_and(|s| s.has_key("color-scheme") && gio::Settings::new("org.gnome.desktop.interface").string("color-scheme") == "prefer-dark"),
    });
    if let Some(settings) = gtk::Settings::default() {
        // A theme such as Yaru-dark stays dark whatever is preferred, so the
        // plain one is used and the preference alone decides.
        if let Some(name) = settings.gtk_theme_name() {
            if let Some(plain) = name.strip_suffix("-dark") {
                settings.set_gtk_theme_name(Some(plain));
            }
        }
        settings.set_gtk_application_prefer_dark_theme(dark);
    }
    dark
}

pub fn open(application: &gtk::Application) {
    let window = gtk::ApplicationWindow::builder()
        .application(application)
        .title("MotifSaver")
        .icon_name("motifsaver")
        .default_width(1200)
        .default_height(820)
        .build();
    let toast = gtk::Label::new(None);
    toast.add_css_class("toast");
    toast.set_wrap(true);
    toast.set_halign(gtk::Align::Center);
    toast.set_valign(gtk::Align::End);
    toast.set_visible(false);
    toast.set_can_target(false);
    let app = Rc::new(App {
        window: window.clone(),
        state: RefCell::default(),
        filling: Cell::new(false),
        updates: RefCell::default(),
        editor: RefCell::default(),
        toast: toast.clone(),
        toasts: Cell::new(0),
        media: RefCell::default(),
    });

    let stack = gtk::Stack::new();
    stack.set_hexpand(true);
    // Each page is only as wide as itself needs.
    stack.set_hhomogeneous(false);
    stack.set_vhomogeneous(false);
    stack.add_named(&now_page(&app), Some("now"));
    stack.add_named(&scenes_page(&app), Some("scenes"));
    stack.add_named(&look_page(&app), Some("look"));
    stack.add_named(&media_page(&app), Some("media"));
    let (hacks, load_packages) = xscreensaver_page(&app);
    stack.add_named(&hacks, Some("xscreensaver"));
    let (resources, read) = resources_page(&app);
    stack.add_named(&resources, Some("resources"));
    let (settings, load_cache) = settings_page(&app);
    stack.add_named(&settings, Some("settings"));

    let side = ui::column(4);
    side.add_css_class("sidebar");
    side.set_size_request(200, -1);
    // Words inside it that ask for room must not widen it.
    side.set_hexpand(false);
    let brand = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    brand.add_css_class("brand");
    let icon = gtk::Image::from_icon_name("motifsaver");
    icon.set_pixel_size(32);
    brand.append(&icon);
    brand.append(&gtk::Label::new(Some("MotifSaver")));
    side.append(&brand);
    // `motifsaver-gui --page scenes` opens there.
    let args: Vec<String> = std::env::args().collect();
    let start = args.windows(2).find(|a| a[0] == "--page").map_or("now", |a| a[1].as_str()).to_string();
    let mut first: Option<gtk::ToggleButton> = None;
    let mut buttons = Vec::new();
    for (name, title, icon) in PAGES {
        let button = gtk::ToggleButton::new();
        button.add_css_class("flat");
        let inside = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        inside.append(&gtk::Image::from_icon_name(icon));
        inside.append(&gtk::Label::new(Some(title)));
        button.set_child(Some(&inside));
        button.set_group(first.as_ref());
        let (stack, load_packages, read, load_cache) = (stack.clone(), load_packages.clone(), read.clone(), load_cache.clone());
        button.connect_toggled(move |b| {
            if !b.is_active() {
                return;
            }
            stack.set_visible_child_name(name);
            match name {
                "xscreensaver" => load_packages(),
                "resources" => {
                    read();
                    let read = read.clone();
                    glib::timeout_add_local_once(Duration::from_millis(700), move || read());
                }
                "settings" => load_cache(),
                _ => {}
            }
        });
        side.append(&button);
        first.get_or_insert(button.clone());
        buttons.push((name, button));
    }

    let foot = ui::card(8);
    foot.set_vexpand(true);
    foot.set_valign(gtk::Align::End);
    let service = ui::switch(&app, |a, on| daemon(a, if on { "on" } else { "off" }, Some(if on { "Screensaver on" } else { "Screensaver off" })));
    let service_words = ui::label("Screensaver", "heading");
    service_words.set_hexpand(true);
    service_words.set_valign(gtk::Align::Center);
    service_words.set_wrap(false);
    foot.append(&ui::bar(&[service_words.upcast_ref(), service.upcast_ref()]));
    let pill = ui::label("Off", "dim");
    foot.append(&pill);
    let a = app.clone();
    let show_now = ui::button("▶ Show now", move || {
        if a.state.borrow()["daemon"].is_null() {
            daemon(&a, "start", Some("Service started; press again"));
        } else {
            daemon(&a, "show", Some("Showing"));
        }
    });
    show_now.add_css_class("suggested-action");
    foot.append(&show_now);
    side.append(&foot);
    app.watch(move |_, state| {
        let running = !state["daemon"].is_null();
        service.set_active(running);
        pill.set_text(if running { "● Running" } else { "○ Off" });
    });

    let dark = theme(None);
    let light_button = gtk::ToggleButton::with_label("Light");
    let dark_button = gtk::ToggleButton::with_label("Dark");
    dark_button.set_group(Some(&light_button));
    (if dark { &dark_button } else { &light_button }).set_active(true);
    for (button, is_dark) in [(&light_button, false), (&dark_button, true)] {
        button.set_hexpand(true);
        button.connect_clicked(move |_| {
            theme(Some(is_dark));
        });
    }
    let themes = ui::bar(&[light_button.upcast_ref(), dark_button.upcast_ref()]);
    themes.add_css_class("linked");
    themes.set_spacing(0);
    side.append(&themes);

    let across = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    across.append(&side);
    across.append(&stack);
    let all = gtk::Overlay::new();
    all.set_child(Some(&across));
    all.add_overlay(&toast);
    window.set_child(Some(&all));
    if let Some((_, button)) = buttons.iter().find(|b| b.0 == start).or_else(|| buttons.first()) {
        button.set_active(true);
    }

    app.refresh(true);
    // Changes made in the terminal show up too. A hidden window does nothing.
    let a = app.clone();
    glib::timeout_add_seconds_local(4, move || {
        if !a.window.is_suspended() {
            a.refresh(false);
        }
        glib::ControlFlow::Continue
    });
    let a = app.clone();
    glib::timeout_add_seconds_local(2, move || {
        if !a.window.is_suspended() && stack.visible_child_name().as_deref() == Some("resources") {
            read();
        }
        glib::ControlFlow::Continue
    });
    window.present();
}
