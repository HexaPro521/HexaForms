//! The menus and the row of question kinds.

use super::app::{App, Next, Page};
use super::{dialogs::Dialog, theme};
use crate::{model::KINDS, templates};
use eframe::egui::{self, Button, Sense, Ui, WidgetInfo, vec2};

fn item(ui: &mut Ui, on: bool, name: &str, keys: &str) -> bool {
    ui.add_enabled(on, Button::new(name).shortcut_text(theme::keys(keys))).clicked()
}

pub fn menu(app: &mut App, ui: &mut Ui) {
    egui::MenuBar::new().ui(ui, |ui| {
        ui.menu_button("File", |ui| {
            if item(ui, true, "New", "Ctrl+N") {
                app.guard(Next::New);
            }
            ui.menu_button("New from", |ui| {
                for (i, (name, _)) in templates::ALL.iter().enumerate() {
                    if ui.button(*name).clicked() {
                        app.guard(Next::Template(i));
                    }
                }
            });
            if item(ui, true, "Open…", "Ctrl+O") {
                app.guard(Next::Open(None));
            }
            if item(ui, true, "Save", "Ctrl+S") {
                app.save(false);
            }
            if item(ui, true, "Save as…", "Ctrl+Shift+S") {
                app.save(true);
            }
            ui.separator();
            if item(ui, true, "Make a web page…", "Ctrl+E") {
                app.export_page();
            }
            if item(ui, true, "Print…", "Ctrl+P") {
                app.print(&ui.ctx().clone());
            }
            if cfg!(not(target_arch = "wasm32")) {
                ui.separator();
                if item(ui, true, "Quit", "") {
                    app.guard(Next::Quit);
                }
            }
        });
        ui.menu_button("Edit", |ui| {
            if item(ui, app.can_undo(), "Undo", "Ctrl+Z") {
                app.undo(true);
            }
            if item(ui, app.can_redo(), "Redo", "Ctrl+Y") {
                app.undo(false);
            }
            ui.separator();
            let id = app.chosen.filter(|_| app.page == Page::Edit);
            if item(ui, id.is_some(), "Duplicate question", "Ctrl+D") {
                app.chosen = app.doc.duplicate(id.unwrap());
            }
            if item(ui, id.is_some(), "Delete question", "Delete") {
                app.doc.remove(id.unwrap());
                app.chosen = None;
            }
        });
        ui.menu_button("Answers", |ui| {
            if item(ui, true, "Add from files…", "") {
                app.ask_answers();
            }
            if item(ui, true, "Paste answers…", "") {
                app.dialog = Dialog::Paste(String::new());
            }
            ui.separator();
            let any = !app.doc.answers.is_empty();
            if item(ui, any, "Save as a table…", "") {
                app.export_table();
            }
            if item(ui, any, "Delete all answers…", "") {
                app.dialog = Dialog::Clear;
            }
        });
        ui.menu_button("View", |ui| {
            ui.menu_button("Theme", |ui| {
                for (name, v) in [("Dark", Some(true)), ("Light", Some(false)), ("Like the system", None)] {
                    ui.radio_value(&mut app.settings.dark, v, name);
                }
            });
            let mut on = app.animated();
            if ui.checkbox(&mut on, "Animations").changed() {
                app.settings.motion = Some(on);
            }
        });
        if ui.button("Help").clicked() {
            app.dialog = Dialog::Help;
        }
    });
}

/// Adds questions, one button for each kind.
pub fn toolbar(app: &mut App, ui: &mut Ui) {
    hexa_ui::swipe(ui, "kinds", |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let p = theme::get(ui.ctx());
        for name in KINDS {
            let text = ui.painter().layout_no_wrap(name.into(), egui::FontId::proportional(11.5), p.text);
            let (r, resp) = ui.allocate_exact_size(vec2(text.size().x.max(40.0) + 14.0, 46.0), Sense::click());
            resp.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, format!("Add {name}")));
            if resp.hovered() || resp.has_focus() {
                ui.painter().rect_filled(r, 6.0, ui.visuals().widgets.hovered.bg_fill);
            }
            let sign = egui::Rect::from_center_size(egui::pos2(r.center().x, r.top() + 15.0), vec2(17.0, 17.0));
            theme::sign(ui.painter(), sign, name, p.accent);
            ui.painter().galley(egui::pos2(r.center().x - text.size().x / 2.0, r.bottom() - 18.0), text, p.text);
            if resp.on_hover_text(format!("Add: {name}")).clicked() {
                app.add(name);
            }
        }
    });
}
