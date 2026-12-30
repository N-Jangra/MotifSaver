//! The window for one scene's words and look.

use crate::scenes;
use crate::ui::{self, App, Update};
use gtk::prelude::*;
use gtk::glib;
use std::rc::Rc;

/// The scenes that show each of your words or choices.
const LOGO_TEXT: &[&str] = &["logo", "name-wave", "name-rain", "name-orbit", "name-lights", "bouncing-name", "name-reflection", "name-matrix", "name-3d", "name-confetti", "name-swarm", "name-skywriting", "name-liquid", "name-blocks", "name-spotlight", "name-fireworks", "name-stained-glass", "name-circuit"];
const MESSAGE: &[&str] = &["message", "neon-sign", "typewriter", "ticker", "message-balloons", "marquee-bulbs", "chalkboard", "sticky-note", "message-lightbox", "message-road-sign", "message-cross-stitch", "message-bottle", "message-blimp", "message-fridge-magnets", "message-frosted-window", "message-sand"];
const COUNTDOWN: &[&str] = &["countdown", "countdown-ring", "countdown-flip", "countdown-tear-off", "countdown-launch", "countdown-cake", "countdown-trail", "countdown-marble-jar"];
const QUOTES: &[&str] = &["quotes", "quote-cards", "quote-scroll", "fortune-cookie", "quote-book", "quote-stars", "quote-gallery", "quote-split-flap"];

/// `YYYY-MM-DD what`, taken apart; both empty when there is no date.
fn countdown(saved: &str) -> (String, String) {
    let (date, what) = saved.trim().split_once(' ').unwrap_or((saved.trim(), ""));
    let dated = date.len() == 10
        && date.chars().enumerate().all(|(i, c)| if i == 4 || i == 7 { c == '-' } else { c.is_ascii_digit() });
    if dated { (date.into(), what.into()) } else { Default::default() }
}

fn words(
    app: &Rc<App>,
    key: &'static str,
    field: &'static str,
    empty: &'static str,
    most: u16,
    updates: &mut Vec<Update>,
) -> gtk::Entry {
    let entry = ui::entry(
        app,
        move |state| ui::text(state, field).into(),
        move |app, value| app.set(key, if value.is_empty() { empty.into() } else { value }, None),
        updates,
    );
    entry.set_max_length(most.into());
    entry
}

pub fn open(app: &Rc<App>, name: &str) {
    let state = app.state.borrow().clone();
    let title = scenes::title(&state, name);
    let window = gtk::Window::builder()
        .title(&title)
        .transient_for(&app.window)
        .modal(true)
        .default_width(620)
        .default_height(640)
        .build();
    let keys = gtk::EventControllerKey::new();
    let weak = window.downgrade();
    keys.connect_key_pressed(move |_, key, _, _| match weak.upgrade() {
        Some(window) if key == gtk::gdk::Key::Escape => {
            window.close();
            glib::Propagation::Stop
        }
        _ => glib::Propagation::Proceed,
    });
    window.add_controller(keys);

    let mut updates: Vec<Update> = Vec::new();
    let all = ui::column(12);
    all.set_margin_top(16);
    all.set_margin_bottom(16);
    all.set_margin_start(20);
    all.set_margin_end(20);
    all.append(&ui::label(&title, "title-1"));
    all.append(&ui::label(&scenes::description(&state, name), "dim"));
    all.append(&scenes::art(app, name, &title, 200));

    if LOGO_TEXT.contains(&name) {
        let entry = words(app, "logo-text", "/settings/logo_text", "", 60, &mut updates);
        all.append(&ui::row("Your words", "Shared by the scenes that show them", &entry));
    }
    if name == "logo" {
        let entry = words(app, "logo-picture", "/settings/logo_picture", "none", 4096, &mut updates);
        let a = app.clone();
        let choose = ui::button("Choose…", move || crate::pages::pick(&a, "logo-picture"));
        let holder = ui::bar(&[entry.upcast_ref(), choose.upcast_ref()]);
        holder.set_hexpand(true);
        all.append(&ui::row("Picture instead", "Empty for words", &holder));
    }
    if MESSAGE.contains(&name) {
        let entry = words(app, "message", "/settings/message", "", 200, &mut updates);
        entry.set_placeholder_text(Some("Back soon | Do not touch"));
        all.append(&ui::row("Message", "| starts a new line", &entry));
    }
    if COUNTDOWN.contains(&name) {
        let date = gtk::Entry::builder().placeholder_text("YYYY-MM-DD").max_length(10).build();
        let what = gtk::Entry::builder().placeholder_text("the holiday").max_length(60).hexpand(true).build();
        let save = {
            let (app, date, what) = (app.clone(), date.clone(), what.clone());
            Rc::new(move || {
                let day = date.text();
                let value = if day.is_empty() { String::new() } else { format!("{day} {}", what.text()).trim().to_string() };
                let saved = ui::text(&app.state.borrow(), "/settings/countdown").to_string();
                if !app.filling.get() && countdown(&value) != countdown(&saved) {
                    app.set("countdown", value, None);
                }
            })
        };
        for entry in [&date, &what] {
            let s = save.clone();
            entry.connect_activate(move |_| s());
            let focus = gtk::EventControllerFocus::new();
            let s = save.clone();
            focus.connect_leave(move |_| s());
            entry.add_controller(focus);
        }
        let calendar = gtk::Calendar::new();
        let popover = gtk::Popover::new();
        popover.set_child(Some(&calendar));
        let d = date.clone();
        calendar.connect_day_selected(move |c| {
            if let Ok(day) = c.date().format("%Y-%m-%d") {
                d.set_text(&day);
                save();
            }
        });
        let pick = gtk::MenuButton::builder().label("Calendar").popover(&popover).build();
        all.append(&ui::row("Count down to", "Empty counts to the new year", &ui::bar(&[date.upcast_ref(), pick.upcast_ref()])));
        all.append(&ui::row("What happens then", "", &what));
        updates.push(Box::new(move |_, state| {
            let (day, event) = countdown(ui::text(state, "/settings/countdown"));
            for (entry, value) in [(&date, day), (&what, event)] {
                if !entry.state_flags().contains(gtk::StateFlags::FOCUS_WITHIN) {
                    entry.set_text(&value);
                }
            }
        }));
    }
    if QUOTES.contains(&name) {
        let view = gtk::TextView::builder().wrap_mode(gtk::WrapMode::Word).top_margin(6).left_margin(6).build();
        let holder = gtk::ScrolledWindow::builder().child(&view).min_content_height(90).hexpand(true).has_frame(true).build();
        let focus = gtk::EventControllerFocus::new();
        let (a, buffer) = (app.clone(), view.buffer());
        focus.connect_leave(move |_| {
            let text = buffer.text(&buffer.start_iter(), &buffer.end_iter(), false);
            let value: Vec<&str> = text.split(['\n', ';']).map(str::trim).filter(|q| !q.is_empty()).collect();
            let value = value.join("; ");
            if value != ui::text(&a.state.borrow(), "/settings/quotes") {
                a.set("quotes", value, None);
            }
        });
        view.add_controller(focus);
        all.append(&ui::row("Sayings", "One a line; | breaks a saying in two", &holder));
        updates.push(Box::new(move |_, state| {
            if !view.has_focus() {
                let lines: Vec<&str> = ui::text(state, "/settings/quotes").split(';').map(str::trim).filter(|q| !q.is_empty()).collect();
                view.buffer().set_text(&lines.join("\n"));
            }
        }));
    }
    let ascii = ui::list(&state, "/scenes").iter().any(|s| s["name"] == name && s["group"] == "ASCII animations");
    if ascii {
        let kinds = ui::segments(
            app,
            &[("loop", "Loop"), ("reverse", "In and reverse"), ("still", "Still")],
            |state| ui::text(state, "/settings/animation").into(),
            |app, value| app.set("animation", value, None),
            &mut updates,
        );
        all.append(&ui::row("Animation", "For all ASCII animations", &kinds));
    }
    if name == "system" {
        all.append(&ui::label("Shown on the screen to anyone who sees it.", "dim"));
        let ticks = gtk::FlowBox::builder().selection_mode(gtk::SelectionMode::None).max_children_per_line(3).build();
        let mut boxes: Vec<(String, gtk::CheckButton)> = Vec::new();
        for field in ui::list(&state, "/settings/system_fields") {
            let tick = gtk::CheckButton::with_label(field[1].as_str().unwrap_or(""));
            ticks.insert(&tick, -1);
            boxes.push((field[0].as_str().unwrap_or("").into(), tick));
        }
        let boxes = Rc::new(boxes);
        for (_, tick) in boxes.iter() {
            // Weak, or each box would keep itself alive.
            let (a, all_boxes) = (app.clone(), Rc::downgrade(&boxes));
            tick.connect_toggled(move |_| {
                let Some(all_boxes) = all_boxes.upgrade().filter(|_| !a.filling.get()) else { return };
                // Lines keep the order of the list.
                let chosen: Vec<&str> = all_boxes.iter().filter(|b| b.1.is_active()).map(|b| b.0.as_str()).collect();
                a.set("system-show", chosen.join(","), None);
            });
        }
        all.append(&ticks);
        updates.push(Box::new(move |_, state| {
            let shown = ui::strings(state, "/settings/system_show");
            for (field, tick) in boxes.iter() {
                tick.set_active(shown.contains(field));
            }
        }));
    }
    all.append(&ui::look(app, name, &mut updates));

    let (a, n) = (app.clone(), name.to_string());
    let follow = ui::button("Same as all scenes", move || forget(&a, &n));
    let (a, n) = (app.clone(), name.to_string());
    let show = ui::button("Preview", move || scenes::preview(&a, &n, false));
    let (a, n) = (app.clone(), name.to_string());
    let choose = ui::button("Use", move || scenes::choose(&a, &n));
    choose.add_css_class("suggested-action");
    show.set_hexpand(true);
    show.set_halign(gtk::Align::End);
    all.append(&ui::bar(&[follow.upcast_ref(), show.upcast_ref(), choose.upcast_ref()]));
    let owner = name.to_string();
    updates.push(Box::new(move |_, state| follow.set_visible(has_own(&state["settings"]["scenes"][&owner]))));

    let scroll = gtk::ScrolledWindow::builder().child(&all).hscrollbar_policy(gtk::PolicyType::Never).build();
    window.set_child(Some(&scroll));
    let a = app.clone();
    window.connect_close_request(move |_| {
        // Saves a field still being typed in.
        a.window.grab_focus();
        a.editor.borrow_mut().clear();
        glib::Propagation::Proceed
    });
    *app.editor.borrow_mut() = updates;
    app.show_state();
    window.present();
}

pub fn has_own(look: &serde_json::Value) -> bool {
    look.as_object().is_some_and(|o| o.values().any(|v| !v.is_null()))
}

pub fn forget(app: &Rc<App>, name: &str) {
    let name = name.to_string();
    app.send(
        move || ui::save(&[("speed", "default"), ("brightness", "default"), ("colour", "default")], Some(&name)),
        Some("Same as all scenes"),
    );
}
