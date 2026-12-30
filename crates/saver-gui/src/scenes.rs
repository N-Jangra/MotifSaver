//! Pictures of scenes, their tiles, and a long list that only makes what shows.

use crate::clamp::clamp;
use crate::editor;
use crate::ui::{self, App};
use gtk::prelude::*;
use gtk::{gdk, gio, glib, pango};
use saver_cli::actions;
use saver_scenes::hacks;
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

pub fn title(state: &Value, name: &str) -> String {
    let hack = ui::list(state, "/hacks").iter().find(|h| h["name"] == name);
    if let Some(title) = hack.and_then(|h| h["title"].as_str()) {
        return title.into();
    }
    let plain = name.trim_start_matches(hacks::PREFIX).replacen('-', " ", 1);
    let mut chars = plain.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

pub fn description(state: &Value, name: &str) -> String {
    let scene = ui::list(state, "/scenes").iter().find(|s| s["name"] == name);
    scene.and_then(|s| s["description"].as_str()).unwrap_or("").into()
}

/// Only built-in scenes have words and a look of their own.
pub fn editable(name: &str) -> bool {
    name != "media" && !name.starts_with(hacks::PREFIX)
}

fn used(state: &Value, name: &str) -> bool {
    let rotate = ui::list(state, "/settings/rotate");
    if rotate.is_empty() {
        ui::text(state, "/settings/scene") == name
    } else {
        rotate.iter().any(|n| n == name)
    }
}

/// The picture's data, made into a texture only while something shows it.
pub fn picture(app: &App, name: &str) -> Option<gdk::Texture> {
    let bytes = if name == "media" {
        app.media.borrow().1.clone()?
    } else if let Some(hack) = name.strip_prefix(hacks::PREFIX) {
        let file = hacks::thumbnail_dir()?.join(format!("{hack}.jpg"));
        glib::Bytes::from_owned(std::fs::read(file).ok()?)
    } else {
        glib::Bytes::from_static(actions::thumb(name)?)
    };
    gdk::Texture::from_bytes(&bytes).ok()
}

pub fn preview(app: &Rc<App>, name: &str, fullscreen: bool) {
    let name = name.to_string();
    app.send(
        move || {
            let mut lines = vec![name.as_str()];
            lines.extend(fullscreen.then_some("fullscreen"));
            actions::preview(&lines)
        },
        None,
    );
}

/// Use one scene and nothing else.
pub fn choose(app: &Rc<App>, name: &str) {
    let name = name.to_string();
    app.send(move || ui::save(&[("rotate", "none"), ("scene", &name)], None), Some("Chosen"));
}

/// The picture of a scene, which previews it when clicked.
pub fn art(app: &Rc<App>, name: &str, words: &str, height: i32) -> gtk::Button {
    let button = gtk::Button::new();
    button.add_css_class("art");
    button.set_overflow(gtk::Overflow::Hidden);
    button.set_tooltip_text(Some(&format!("Preview {words}")));
    let overlay = gtk::Overlay::new();
    if let Some(texture) = picture(app, name) {
        let picture = gtk::Picture::for_paintable(&texture);
        picture.set_content_fit(gtk::ContentFit::Cover);
        picture.set_size_request(-1, height);
        overlay.set_child(Some(&picture));
    } else {
        // A colour of its own tells one from another until there is a picture.
        let hue = words.chars().fold(7u32, |h, c| h.wrapping_mul(31).wrapping_add(c as u32)) % 8;
        button.add_css_class("blank");
        button.add_css_class(&format!("hue{hue}"));
        let initials: String = words.chars().filter(|c| c.is_alphanumeric()).take(2).collect();
        let initials = gtk::Label::new(Some(&initials.to_uppercase()));
        initials.add_css_class("initials");
        initials.set_size_request(-1, height);
        overlay.set_child(Some(&initials));
    }
    let play = gtk::Label::new(Some("▶ Preview"));
    play.add_css_class("play");
    overlay.add_overlay(&play);
    button.set_child(Some(&overlay));
    let (app, name) = (app.clone(), name.to_string());
    button.connect_clicked(move |_| preview(&app, &name, false));
    button
}

fn one_line(words: &str, class: &str) -> gtk::Label {
    let label = gtk::Label::builder().label(words).xalign(0.0).ellipsize(pango::EllipsizeMode::End).max_width_chars(20).build();
    if !class.is_empty() {
        label.add_css_class(class);
    }
    label
}

pub fn tile(app: &Rc<App>, name: &str) -> gtk::Box {
    let state = app.state.borrow().clone();
    let words = title(&state, name);
    let tile = ui::card(6);
    tile.add_css_class("tile");
    tile.set_widget_name(name);
    tile.set_hexpand(true);
    let top = gtk::Overlay::new();
    top.set_child(Some(&art(app, name, &words, 124)));
    let badge = gtk::Label::new(Some("In use"));
    badge.add_css_class("badge");
    badge.set_halign(gtk::Align::Start);
    badge.set_valign(gtk::Align::Start);
    badge.set_can_target(false);
    top.add_overlay(&badge);
    tile.append(&top);

    let about = ui::column(0);
    about.add_css_class("words");
    about.append(&one_line(&words, "heading"));
    let note = one_line(&description(&state, name), "dim");
    note.set_wrap(true);
    note.set_lines(2);
    note.set_tooltip_text(Some(&note.text()));
    about.append(&note);
    tile.append(&about);

    let actions = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    actions.add_css_class("words");
    let (a, n) = (app.clone(), name.to_string());
    let choose_button = ui::button("Use", move || choose(&a, &n));
    choose_button.add_css_class("suggested-action");
    actions.append(&choose_button);
    if editable(name) {
        let (a, n) = (app.clone(), name.to_string());
        actions.append(&ui::button("Edit", move || editor::open(&a, &n)));
    }
    let turn = gtk::CheckButton::with_label("Take turns");
    turn.set_hexpand(true);
    turn.set_halign(gtk::Align::End);
    let (a, n) = (app.clone(), name.to_string());
    turn.connect_toggled(move |t| {
        if a.filling.get() {
            return;
        }
        let mut names = ui::strings(&a.state.borrow(), "/settings/rotate");
        names.retain(|x| *x != n);
        if t.is_active() {
            names.push(n.clone());
        }
        let names = if names.is_empty() { "none".into() } else { names.join(",") };
        a.set("rotate", names, None);
    });
    actions.append(&turn);
    tile.append(&actions);
    mark(app, &tile, &state);
    tile
}

/// Shows on a tile whether its scene is in use.
fn mark(app: &App, tile: &gtk::Box, state: &Value) {
    let name = tile.widget_name();
    let on = used(state, &name);
    if on {
        tile.add_css_class("used");
    } else {
        tile.remove_css_class("used");
    }
    let turns = ui::list(state, "/settings/rotate").iter().any(|n| n == name.as_str());
    let filling = app.filling.replace(true);
    if let Some(badge) = tile.first_child().and_then(|top| top.last_child()) {
        badge.set_visible(on);
    }
    if let Some(turn) = tile.last_child().and_then(|actions| actions.last_child()) {
        if let Ok(turn) = turn.downcast::<gtk::CheckButton>() {
            turn.set_active(turns);
        }
    }
    app.filling.set(filling);
}

/// Brings every tile under `widget` up to date, without making it again.
pub fn mark_all(app: &App, widget: &gtk::Widget, state: &Value) {
    match widget.downcast_ref::<gtk::Box>().filter(|w| w.has_css_class("tile")) {
        Some(tile) => mark(app, tile, state),
        None => {
            let mut next = widget.first_child();
            while let Some(child) = next {
                mark_all(app, &child, state);
                next = child.next_sibling();
            }
        }
    }
}

/// How wide the lists of tiles may grow.
pub const WIDE: i32 = 1600;

/// About the height of a tile, which an empty row holds open.
const ROW: i32 = 244;

/// A row that has its tiles only while it is in view. The list keeps a couple
/// of hundred rows ready, far more pictures than should be in memory.
fn row(app: &Rc<App>, names: Vec<String>, columns: usize) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    row.set_homogeneous(true);
    row.set_size_request(-1, ROW);
    let app = app.clone();
    let fill = move |row: &gtk::Box| {
        // Changing what a widget holds waits until it has finished appearing.
        let (app, names, weak) = (app.clone(), names.clone(), row.downgrade());
        glib::idle_add_local_once(move || {
            let Some(row) = weak.upgrade() else { return };
            if !row.is_mapped() {
                while let Some(child) = row.first_child() {
                    row.remove(&child);
                }
            } else if row.first_child().is_none() {
                for name in &names {
                    row.append(&tile(&app, name));
                }
                // Keeps the last row's tiles the width of the others.
                for _ in names.len()..columns {
                    row.append(&ui::column(0));
                }
            }
        });
    };
    let fill = Rc::new(fill);
    let f = fill.clone();
    row.connect_map(move |row| f(row));
    row.connect_unmap(move |row| fill(row));
    row
}

#[derive(Clone)]
pub enum Item {
    /// Something that is always there, at the head of the list.
    Fixed(gtk::Widget),
    Heading(String),
    Tiles(Vec<String>),
}

/// Sections of tiles in rows. Only the rows on screen exist, so that hundreds
/// of pictures are not all held in memory.
pub struct Long {
    pub view: gtk::ScrolledWindow,
    store: gio::ListStore,
    head: Vec<gtk::Widget>,
    sections: RefCell<Vec<(String, Vec<String>)>>,
    columns: Cell<usize>,
    /// What pictures the rows were made with.
    pictures: RefCell<String>,
}

impl Long {
    pub fn new(app: &Rc<App>, head: Vec<gtk::Widget>) -> Rc<Self> {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let factory = gtk::SignalListItemFactory::new();
        let columns = Rc::new(Cell::new(3));
        {
            let (app, columns) = (app.clone(), columns.clone());
            factory.connect_bind(move |_, object| {
                let Some(cell) = object.downcast_ref::<gtk::ListItem>() else { return };
                cell.set_activatable(false);
                cell.set_selectable(false);
                cell.set_focusable(false);
                let Some(item) = cell.item().and_downcast::<glib::BoxedAnyObject>() else { return };
                let widget: gtk::Widget = match &*item.borrow::<Item>() {
                    Item::Fixed(widget) => {
                        // It may still be in the cell it was in before.
                        if let Some(old) = widget.parent().and_downcast::<gtk::Box>() {
                            old.remove(widget);
                        }
                        let holder = ui::column(0);
                        holder.append(widget);
                        holder.upcast()
                    }
                    Item::Heading(words) => ui::label(words, "heading").upcast(),
                    Item::Tiles(names) => row(&app, names.clone(), columns.get()).upcast(),
                };
                widget.set_margin_top(6);
                widget.set_margin_bottom(6);
                widget.set_margin_start(12);
                widget.set_margin_end(12);
                cell.set_child(Some(&clamp(&widget, WIDE)));
            });
        }
        factory.connect_unbind(|_, object| {
            if let Some(cell) = object.downcast_ref::<gtk::ListItem>() {
                cell.set_child(gtk::Widget::NONE);
            }
        });
        let list = gtk::ListView::new(Some(gtk::NoSelection::new(Some(store.clone()))), Some(factory));
        let view = gtk::ScrolledWindow::new();
        view.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
        view.set_vexpand(true);
        view.set_child(Some(&list));
        let long = Rc::new(Self { view, store, head, sections: RefCell::default(), columns: Cell::new(3), pictures: RefCell::default() });
        let weak = Rc::downgrade(&long);
        let (app_for_width, tile_width) = (app.clone(), Cell::new(0));
        long.view.hadjustment().connect_changed(move |width| {
            // Larger text makes wider tiles, so one is measured.
            if tile_width.get() == 0 {
                tile_width.set(tile(&app_for_width, "matrix-rain").measure(gtk::Orientation::Horizontal, -1).0.max(260));
            }
            // A row has a margin on each side and gaps between its tiles.
            let room = width.page_size().min(f64::from(WIDE)) as i32 - 12;
            let fits = (room / (tile_width.get() + 12)).max(1) as usize;
            if let Some(long) = weak.upgrade().filter(|l| l.columns.get() != fits) {
                long.columns.set(fits);
                columns.set(fits);
                // Not while the list is being measured.
                glib::idle_add_local_once(move || long.layout());
            }
        });
        long.layout();
        long
    }

    fn layout(&self) {
        let mut items: Vec<Item> = self.head.iter().map(|w| Item::Fixed(w.clone())).collect();
        for (heading, names) in self.sections.borrow().iter() {
            items.push(Item::Heading(heading.clone()));
            items.extend(names.chunks(self.columns.get()).map(|row| Item::Tiles(row.to_vec())));
        }
        let objects: Vec<_> = items.into_iter().map(glib::BoxedAnyObject::new).collect();
        self.store.splice(0, self.store.n_items(), &objects);
    }

    /// Changes what is listed; the same again only updates the tiles.
    pub fn show(&self, app: &App, sections: Vec<(String, Vec<String>)>, state: &Value) {
        // Pictures made since the rows were must be taken up.
        let made = ui::list(state, "/hacks").iter().filter(|h| ui::flag(h, "/picture")).count();
        let pictures = format!("{made} {} {}", app.media.borrow().0, app.media.borrow().1.is_some());
        let stale = self.pictures.replace(pictures.clone()) != pictures;
        if stale || *self.sections.borrow() != sections {
            *self.sections.borrow_mut() = sections;
            self.layout();
        } else {
            mark_all(app, self.view.upcast_ref(), state);
        }
    }
}
