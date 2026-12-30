//! The controls, each of which follows the saved state and saves what is changed.

use gtk::prelude::*;
use gtk::{gio, glib, pango};
use saver_cli::actions;
use serde_json::Value;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

pub type Update = Box<dyn Fn(&Rc<App>, &Value)>;

pub struct App {
    pub window: gtk::ApplicationWindow,
    pub state: RefCell<Value>,
    /// Set while controls are being filled in, so that it does not save.
    pub filling: Cell<bool>,
    pub updates: RefCell<Vec<Update>>,
    /// Those of the scene editor, while it is open.
    pub editor: RefCell<Vec<Update>>,
    pub toast: gtk::Label,
    pub toasts: Cell<u32>,
    /// A small picture of the media folder, and what it was made from.
    pub media: RefCell<(String, Option<glib::Bytes>)>,
}

pub fn text<'a>(state: &'a Value, path: &str) -> &'a str {
    state.pointer(path).and_then(Value::as_str).unwrap_or("")
}

pub fn flag(state: &Value, path: &str) -> bool {
    state.pointer(path).and_then(Value::as_bool).unwrap_or(false)
}

pub fn number(state: &Value, path: &str) -> f64 {
    state.pointer(path).and_then(Value::as_f64).unwrap_or(0.0)
}

pub fn list<'a>(state: &'a Value, path: &str) -> &'a [Value] {
    state.pointer(path).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

pub fn strings(state: &Value, path: &str) -> Vec<String> {
    list(state, path).iter().filter_map(|v| v.as_str().map(String::from)).collect()
}

/// Runs what may take a while away from the window, then `then` in it.
pub fn later<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
    then: impl FnOnce(T) + 'static,
) {
    glib::spawn_future_local(async move {
        if let Ok(value) = gio::spawn_blocking(work).await {
            then(value);
        }
    });
}

impl App {
    pub fn say(self: &Rc<Self>, message: &str, bad: bool) {
        self.toast.set_text(message);
        self.toast.set_visible(!message.is_empty());
        if bad {
            self.toast.add_css_class("bad");
        } else {
            self.toast.remove_css_class("bad");
        }
        let this = self.toasts.get().wrapping_add(1);
        self.toasts.set(this);
        let app = self.clone();
        glib::timeout_add_local_once(Duration::from_millis(if bad { 7000 } else { 2500 }), move || {
            if app.toasts.get() == this {
                app.toast.set_visible(false);
            }
        });
    }

    /// Makes one change and shows what is now saved. Says `done`, or else what
    /// the change reported; an empty `done` says nothing.
    pub fn send(
        self: &Rc<Self>,
        work: impl FnOnce() -> anyhow::Result<String> + Send + 'static,
        done: Option<&'static str>,
    ) {
        let app = self.clone();
        later(
            move || work().map_err(|e| format!("{e:#}")),
            move |reply| {
                match reply {
                    Err(message) => app.say(&message, true),
                    Ok(message) => match done.unwrap_or_else(|| message.lines().next().unwrap_or("")) {
                        "" => {}
                        words => app.say(words, false),
                    },
                }
                app.refresh(true);
            },
        );
    }

    pub fn set(self: &Rc<Self>, key: &'static str, value: String, scene: Option<String>) {
        self.send(move || save(&[(key, &value)], scene.as_deref()), Some("Saved"));
    }

    pub fn refresh(self: &Rc<Self>, force: bool) {
        let app = self.clone();
        later(actions::state, move |state| {
            let key = format!("{}\n{}", text(&state, "/settings/media_folder"), state["media"]);
            if app.media.borrow().0 != key {
                app.media.borrow_mut().0 = key;
                let app = app.clone();
                later(actions::media_thumbnail, move |jpeg| {
                    app.media.borrow_mut().1 = jpeg.map(glib::Bytes::from_owned);
                    app.show_state();
                });
            }
            let changed = *app.state.borrow() != state;
            *app.state.borrow_mut() = state;
            if changed || force {
                app.show_state();
            }
        });
    }

    /// Puts the state into every control.
    pub fn show_state(self: &Rc<Self>) {
        let state = self.state.borrow().clone();
        if state.is_null() {
            return;
        }
        self.filling.set(true);
        for update in self.updates.borrow().iter().chain(self.editor.borrow().iter()) {
            update(self, &state);
        }
        self.filling.set(false);
    }

    pub fn watch(&self, update: impl Fn(&Rc<App>, &Value) + 'static) {
        self.updates.borrow_mut().push(Box::new(update));
    }
}

/// Saves several settings, one after another, stopping at the first refused.
pub fn save(changes: &[(&str, &str)], scene: Option<&str>) -> anyhow::Result<String> {
    let mut reply = String::new();
    for (key, value) in changes {
        let mut lines = vec![*key, *value];
        lines.extend(scene);
        reply = actions::set(&lines)?;
    }
    Ok(reply)
}

pub fn label(words: &str, class: &str) -> gtk::Label {
    let label = gtk::Label::builder().label(words).xalign(0.0).wrap(true).wrap_mode(pango::WrapMode::WordChar).build();
    if !class.is_empty() {
        label.add_css_class(class);
    }
    label
}

pub fn column(spacing: i32) -> gtk::Box {
    gtk::Box::new(gtk::Orientation::Vertical, spacing)
}

pub fn bar(children: &[&gtk::Widget]) -> gtk::Box {
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    for child in children {
        bar.append(*child);
    }
    bar
}

pub fn card(spacing: i32) -> gtk::Box {
    let card = column(spacing);
    card.add_css_class("card");
    card
}

pub fn button(words: &str, act: impl Fn() + 'static) -> gtk::Button {
    let button = gtk::Button::with_label(words);
    button.set_valign(gtk::Align::Center);
    button.connect_clicked(move |_| act());
    button
}

/// A name and a note on the left, the control on the right.
pub fn row(name: &str, note: &str, control: &impl IsA<gtk::Widget>) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    let words = column(0);
    words.set_size_request(200, -1);
    words.set_valign(gtk::Align::Center);
    words.append(&label(name, ""));
    if !note.is_empty() {
        let note = label(note, "dim");
        note.set_max_width_chars(28);
        words.append(&note);
    }
    control.set_valign(gtk::Align::Center);
    // Sliders and text fields take the rest of the row; other controls sit at its end.
    if !control.hexpands() {
        words.set_hexpand(true);
        control.set_halign(gtk::Align::End);
    }
    control.upcast_ref::<gtk::Widget>().update_property(&[gtk::accessible::Property::Label(name)]);
    row.append(&words);
    row.append(control);
    row
}

pub fn switch(app: &Rc<App>, on: impl Fn(&Rc<App>, bool) + 'static) -> gtk::Switch {
    let switch = gtk::Switch::new();
    switch.set_halign(gtk::Align::Start);
    switch.set_valign(gtk::Align::Center);
    let app = app.clone();
    switch.connect_active_notify(move |s| {
        if !app.filling.get() {
            on(&app, s.is_active());
        }
    });
    switch
}

pub fn set_switch(app: &Rc<App>, key: &'static str, field: &'static str, updates: &mut Vec<Update>) -> gtk::Switch {
    let control = switch(app, move |app, on| app.set(key, if on { "on" } else { "off" }.into(), None));
    let s = control.clone();
    updates.push(Box::new(move |_, state| s.set_active(flag(state, field))));
    control
}

/// A drop-down of values and their names. A saved value not listed is added.
pub fn choice(
    app: &Rc<App>,
    options: &[(&str, &str)],
    get: impl Fn(&Value) -> String + 'static,
    on: impl Fn(&Rc<App>, String) + 'static,
    updates: &mut Vec<Update>,
) -> gtk::DropDown {
    let names: Vec<&str> = options.iter().map(|o| o.1).collect();
    let model = gtk::StringList::new(&names);
    let values = Rc::new(RefCell::new(options.iter().map(|o| o.0.to_string()).collect::<Vec<_>>()));
    let drop = gtk::DropDown::new(Some(model.clone()), gtk::Expression::NONE);
    drop.set_halign(gtk::Align::Start);
    {
        let (app, values) = (app.clone(), values.clone());
        drop.connect_selected_notify(move |d| {
            let value = values.borrow().get(d.selected() as usize).cloned();
            if let Some(value) = value.filter(|_| !app.filling.get()) {
                on(&app, value);
            }
        });
    }
    let d = drop.clone();
    updates.push(Box::new(move |_, state| {
        let value = get(state);
        let at = values.borrow().iter().position(|v| *v == value);
        let at = at.unwrap_or_else(|| {
            model.append(&value);
            values.borrow_mut().push(value.clone());
            values.borrow().len() - 1
        });
        d.set_selected(at as u32);
    }));
    drop
}

/// Buttons side by side, one of them pressed.
pub fn segments(
    app: &Rc<App>,
    options: &[(&str, &str)],
    get: impl Fn(&Value) -> String + 'static,
    on: impl Fn(&Rc<App>, String) + 'static,
    updates: &mut Vec<Update>,
) -> gtk::Box {
    let holder = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    holder.add_css_class("linked");
    let on = Rc::new(on);
    let mut buttons: Vec<(String, gtk::ToggleButton)> = Vec::new();
    for (value, name) in options {
        let button = gtk::ToggleButton::with_label(name);
        button.set_group(buttons.first().map(|b| &b.1));
        let (app, on, value) = (app.clone(), on.clone(), value.to_string());
        let chosen = value.clone();
        button.connect_clicked(move |_| {
            if !app.filling.get() {
                on(&app, chosen.clone());
            }
        });
        holder.append(&button);
        buttons.push((value, button));
    }
    updates.push(Box::new(move |_, state| {
        let value = get(state);
        for (own, button) in &buttons {
            button.set_active(*own == value);
        }
    }));
    holder
}

/// A line of text, saved on Enter or on leaving it.
pub fn entry(
    app: &Rc<App>,
    get: impl Fn(&Value) -> String + 'static,
    on: impl Fn(&Rc<App>, String) + 'static,
    updates: &mut Vec<Update>,
) -> gtk::Entry {
    let entry = gtk::Entry::new();
    entry.set_hexpand(true);
    // What was last shown, to tell an edit from a change made elsewhere.
    let shown = Rc::new(RefCell::new(String::new()));
    let commit = {
        let (app, shown, on) = (app.clone(), shown.clone(), Rc::new(on));
        move |e: &gtk::Entry| {
            let now = e.text().to_string();
            if *shown.borrow() != now {
                *shown.borrow_mut() = now.clone();
                on(&app, now);
            }
        }
    };
    let commit = Rc::new(commit);
    let c = commit.clone();
    entry.connect_activate(move |e| c(e));
    let focus = gtk::EventControllerFocus::new();
    let weak = entry.downgrade();
    focus.connect_leave(move |_| {
        if let Some(e) = weak.upgrade() {
            commit(&e);
        }
    });
    entry.add_controller(focus);
    let e = entry.clone();
    updates.push(Box::new(move |_, state| {
        let value = get(state);
        let editing = e.state_flags().contains(gtk::StateFlags::FOCUS_WITHIN) && e.text() != *shown.borrow();
        if !editing {
            *shown.borrow_mut() = value.clone();
            e.set_text(&value);
        }
    }));
    entry
}

/// A slider for `speed` or `brightness`, saved once it rests.
pub fn slider(
    app: &Rc<App>,
    key: &'static str,
    (low, high): (f64, f64),
    scene: String,
    updates: &mut Vec<Update>,
) -> gtk::Scale {
    let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, low, high, 0.1);
    scale.set_hexpand(true);
    scale.set_draw_value(true);
    scale.set_round_digits(1);
    scale.set_format_value_func(|_, v| format!("{v:.1}×"));
    let moves = Rc::new(Cell::new(0u32));
    let resting = Rc::new(Cell::new(true));
    {
        let (app, moves, resting, scene) = (app.clone(), moves, resting.clone(), scene.clone());
        scale.connect_value_changed(move |s| {
            if app.filling.get() {
                return;
            }
            let this = moves.get().wrapping_add(1);
            moves.set(this);
            resting.set(false);
            let (app, moves, resting, scene, s) = (app.clone(), moves.clone(), resting.clone(), scene.clone(), s.clone());
            glib::timeout_add_local_once(Duration::from_millis(350), move || {
                if moves.get() == this {
                    resting.set(true);
                    app.set(key, format!("{:.1}", s.value()), Some(scene).filter(|s| !s.is_empty()));
                }
            });
        });
    }
    let s = scale.clone();
    updates.push(Box::new(move |_, state| {
        let own = state.pointer(&format!("/settings/scenes/{scene}/{key}")).and_then(Value::as_f64);
        if resting.get() {
            s.set_value(own.unwrap_or_else(|| number(state, &format!("/settings/{key}"))));
        }
    }));
    scale
}

/// Speed, brightness and colour, for all scenes (`""`) or for one.
pub fn look(app: &Rc<App>, scene: &str, updates: &mut Vec<Update>) -> gtk::Box {
    let holder = column(10);
    let speed = slider(app, "speed", (0.1, 4.0), scene.into(), updates);
    holder.append(&row("Speed", "How fast things move", &speed));
    let brightness = slider(app, "brightness", (0.2, 2.0), scene.into(), updates);
    holder.append(&row("Brightness", "", &brightness));

    let of = |state: &Value, scene: &str| {
        let own = state.pointer(&format!("/settings/scenes/{scene}/colour")).and_then(Value::as_str);
        own.unwrap_or_else(|| text(state, "/settings/colour")).to_string()
    };
    let picker = gtk::ColorDialogButton::new(Some(gtk::ColorDialog::builder().with_alpha(false).build()));
    picker.set_rgba(&gtk::gdk::RGBA::new(0.2, 1.0, 0.4, 1.0));
    let owner = scene.to_string();
    let hex = |p: &gtk::ColorDialogButton| {
        let c = p.rgba();
        let byte = |v: f32| (v * 255.0).round() as u8;
        format!("#{:02x}{:02x}{:02x}", byte(c.red()), byte(c.green()), byte(c.blue()))
    };
    let target = Some(owner.clone()).filter(|s| !s.is_empty());
    {
        let (app, target) = (app.clone(), target.clone());
        picker.connect_rgba_notify(move |p| {
            if !app.filling.get() {
                app.set("colour", hex(p), target.clone());
            }
        });
    }
    let (p, o) = (picker.clone(), owner.clone());
    let kinds = segments(
        app,
        &[("theme", "Original"), ("rainbow", "Rainbow"), ("single", "One colour")],
        move |state| {
            let colour = of(state, &o);
            if colour.starts_with('#') { "single".into() } else { colour }
        },
        move |app, kind| {
            let value = if kind == "single" { hex(&p) } else { kind };
            app.set("colour", value, target.clone());
        },
        updates,
    );
    let p = picker.clone();
    updates.push(Box::new(move |_, state| {
        let colour = of(state, &owner);
        p.set_visible(colour.starts_with('#'));
        if let Ok(rgba) = gtk::gdk::RGBA::parse(&colour) {
            p.set_rgba(&rgba);
        }
    }));
    holder.append(&row("Colour", "", &bar(&[kinds.upcast_ref(), picker.upcast_ref()])));
    holder
}

/// A warning with perhaps a button, hidden until there is something to say.
pub fn notice(action: Option<&gtk::Button>) -> (gtk::Box, gtk::Label) {
    let holder = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    holder.add_css_class("card");
    holder.add_css_class("notice");
    holder.set_visible(false);
    let words = label("", "");
    words.set_hexpand(true);
    holder.append(&words);
    if let Some(button) = action {
        holder.append(button);
    }
    (holder, words)
}

/// Fills a grid with a table; the first column is text, the rest figures.
pub fn table(grid: &gtk::Grid, rows: &[Vec<String>]) {
    while let Some(child) = grid.first_child() {
        grid.remove(&child);
    }
    for (y, row) in rows.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            let words = gtk::Label::new(Some(cell));
            words.set_xalign(if x == 0 { 0.0 } else { 1.0 });
            words.set_hexpand(x == 0);
            if y == 0 {
                words.add_css_class("dim");
            }
            grid.attach(&words, x as i32, y as i32, 1, 1);
        }
    }
}
