//! Questions, messages and help.

use super::app::{App, Next};
#[cfg(not(target_arch = "wasm32"))]
use super::recovery::Recovery;
use super::theme;
#[cfg(target_arch = "wasm32")]
use super::web::Recovery;
use eframe::egui::{self, Id, Key, Modal, RichText, Ui};
use hexa_ui::{FORMS, primary};
use std::path::PathBuf;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum Dialog {
    #[default]
    None,
    Message(String),
    Unsaved(Next),
    Recover(Vec<PathBuf>),
    /// Text with answers in it.
    Paste(String),
    /// Asks before all answers are deleted.
    Clear,
    Help,
}

const HELP: &[(&str, &str)] = &[
    ("Questions, fill in, answers", "Ctrl+1, Ctrl+2, Ctrl+3"),
    ("Move a question", "Alt+Up, Alt+Down"),
    ("Duplicate, delete a question", "Ctrl+D, Delete"),
    ("Undo, redo", "Ctrl+Z, Ctrl+Y"),
    ("Make a web page", "Ctrl+E"),
    ("Print", "Ctrl+P"),
    ("New, open, save, save as", "Ctrl+N, Ctrl+O, Ctrl+S, Ctrl+Shift+S"),
];
const HOW: &str = "1. Write your questions.\n2. Make a web page and send that file to people. It works on phones and computers, also without the internet.\n3. They send their answers back as a file or a message.\n4. Add those under Answers. Nothing is stored online.";

pub fn show(app: &mut App, ctx: &egui::Context) {
    let d = app.dialog.clone();
    if d == Dialog::None {
        return;
    }
    let r = Modal::new(Id::unique("dialog")).frame(egui::Frame::popup(&ctx.global_style()).inner_margin(16)).show(ctx, |ui| {
        ui.set_max_width(hexa_ui::fit(ui.ctx(), 460.0));
        match &d {
            Dialog::Message(t) => {
                ui.label(t);
                ui.add_space(10.0);
                if primary(ui, &FORMS, "OK").clicked() || ui.input(|i| i.key_pressed(Key::Enter)) {
                    app.dialog = Dialog::None;
                }
            }
            Dialog::Unsaved(next) => {
                ui.heading("Save your changes?");
                ui.label(format!("{} has changes that are not saved.", app.name()));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if primary(ui, &FORMS, "Save").clicked() {
                        app.dialog = Dialog::None;
                        if app.save(false) {
                            app.go(next.clone());
                        }
                    }
                    if ui.button("Don't save").clicked() {
                        app.go(next.clone());
                    }
                    if ui.button("Cancel").clicked() {
                        app.dialog = Dialog::None;
                    }
                });
            }
            Dialog::Recover(files) => recover(app, ui, files),
            Dialog::Paste(t) => {
                ui.heading("Paste answers");
                ui.label("Paste one or more messages that people sent back.");
                let mut t = t.clone();
                egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                    let r = ui.add(egui::TextEdit::multiline(&mut t).desired_rows(6).desired_width(f32::INFINITY));
                    r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Answers"));
                });
                app.dialog = Dialog::Paste(t.clone());
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if primary(ui, &FORMS, "Add").clicked() {
                        app.dialog = Dialog::None;
                        app.collect(&t);
                    }
                    if ui.button("Cancel").clicked() {
                        app.dialog = Dialog::None;
                    }
                });
            }
            Dialog::Clear => {
                ui.heading("Delete all answers?");
                ui.label(format!("This deletes {} from this form. You can undo it until you close the form.", if app.doc.answers.len() == 1 { "1 answer".into() } else { format!("{} answers", app.doc.answers.len()) }));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    if ui.button("Delete").clicked() {
                        app.doc.answers.clear();
                        app.dialog = Dialog::None;
                    }
                    if ui.button("Cancel").clicked() {
                        app.dialog = Dialog::None;
                    }
                });
            }
            Dialog::Help => {
                ui.heading("How it works");
                ui.label(HOW);
                ui.add_space(4.0);
                if !hexa_ui::narrow(ui.ctx()) {
                    egui::Grid::new("help").num_columns(2).spacing([24.0, 6.0]).show(ui, |ui| {
                        for (what, how) in HELP {
                            ui.label(*what);
                            ui.label(RichText::new(theme::keys(how)).weak());
                            ui.end_row();
                        }
                    });
                }
                ui.add_space(6.0);
                ui.label(RichText::new(format!("HexaForms {}  ·  {}", env!("CARGO_PKG_VERSION"), app.graphics)).weak().small());
                ui.add_space(8.0);
                if primary(ui, &FORMS, "Close").clicked() {
                    app.dialog = Dialog::None;
                }
            }
            Dialog::None => {}
        }
    });
    // Left work must be kept or thrown away on purpose.
    if r.should_close() && std::mem::discriminant(&app.dialog) == std::mem::discriminant(&d) && !matches!(d, Dialog::Recover(_)) {
        app.dialog = Dialog::None;
    }
}

fn recover(app: &mut App, ui: &mut Ui, files: &[PathBuf]) {
    ui.heading("Recover unsaved work?");
    ui.label("HexaForms did not close normally. This work was not saved:");
    ui.add_space(6.0);
    let mut left = files.to_vec();
    let mut open = None;
    for f in files {
        ui.horizontal(|ui| {
            ui.label(Recovery::time(f).unwrap_or_else(|| "Unknown time".into()));
            // One document fits into a window, so the others stay for the next start.
            if primary(ui, &FORMS, "Open").clicked() {
                open = Some(f.clone());
            }
            if ui.button("Delete").clicked() {
                Recovery::discard(f);
                left.retain(|x| x != f);
            }
        });
    }
    ui.add_space(8.0);
    let later = ui.button("Later").clicked();
    if let Some(f) = open {
        app.dialog = Dialog::None;
        app.recover(&f);
    } else if later || left.is_empty() {
        app.dialog = Dialog::None;
    } else {
        app.dialog = Dialog::Recover(left);
    }
}
