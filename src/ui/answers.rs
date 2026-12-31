//! What people answered: all together, or one by one.

use super::app::{App, Page};
use super::{card, dialogs::Dialog, theme};
use crate::logic::{self, Sum};
use crate::model::*;
use eframe::egui::{self, Align2, Button, FontId, RichText, Sense, Ui, WidgetInfo, vec2};
use hexa_ui::{FORMS, primary_sized};

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = theme::get(ui.ctx());
    let n = app.doc.answers.len();
    if n == 0 {
        ui.add_space(30.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("No answers yet").size(20.0).strong());
            ui.add_space(4.0);
            ui.label(RichText::new("Make a web page and send it to people. What they send back goes in here.\nOr fill in the form in this program.").color(p.dim));
            ui.add_space(12.0);
            if primary_sized(ui, &FORMS, "Make a web page…", vec2(190.0, 36.0)).clicked() {
                app.export_page();
            }
        });
        ui.add_space(8.0);
        return add(app, ui);
    }
    ui.label(RichText::new(if n == 1 { "1 answer".into() } else { format!("{n} answers") }).size(22.0).strong());
    add(app, ui);
    ui.horizontal(|ui| {
        if ui.add(Button::selectable(app.single.is_none(), "All together").min_size(vec2(0.0, 30.0))).clicked() {
            app.single = None;
        }
        if ui.add(Button::selectable(app.single.is_some(), "One by one").min_size(vec2(0.0, 30.0))).clicked() && app.single.is_none() {
            app.single = Some(n - 1);
        }
    });
    ui.add_space(6.0);
    match app.single {
        Some(i) => one(app, ui, i.min(n - 1)),
        None => all(app, ui),
    }
}

fn add(app: &mut App, ui: &mut Ui) {
    ui.horizontal_wrapped(|ui| {
        if ui.add(Button::new("Add from files…").min_size(vec2(0.0, 30.0))).clicked() {
            app.ask_answers();
        }
        if ui.add(Button::new("Paste answers…").min_size(vec2(0.0, 30.0))).clicked() {
            app.dialog = Dialog::Paste(String::new());
        }
        if !app.doc.answers.is_empty() && ui.add(Button::new("Save as a table…").min_size(vec2(0.0, 30.0))).clicked() {
            app.export_table();
        }
        if app.doc.answers.is_empty() && ui.add(Button::new("Fill in").min_size(vec2(0.0, 30.0))).clicked() {
            app.page = Page::Fill;
        }
    });
    ui.add_space(6.0);
}

fn short(n: f64) -> String {
    format!("{}", (n * 100.0).round() / 100.0)
}

fn all(app: &App, ui: &mut Ui) {
    let p = theme::get(ui.ctx());
    let d = &app.doc;
    if d.quiz {
        let s: Vec<(u32, u32)> = d.answers.iter().map(|a| logic::score(d, &a.values)).collect();
        let most = s.iter().map(|s| s.1).max().unwrap_or(0);
        if most > 0 {
            let mean = s.iter().map(|s| s.0 as f64).sum::<f64>() / s.len() as f64;
            card(ui, false, |ui| {
                ui.label(RichText::new("Points").size(14.5).strong());
                ui.label(format!("Average {} of {most}  ·  best {}  ·  lowest {}", short(mean), s.iter().map(|s| s.0).max().unwrap(), s.iter().map(|s| s.0).min().unwrap()));
            });
        }
    }
    for q in &d.questions {
        if q.kind == Kind::Section {
            ui.add_space(8.0);
            ui.label(RichText::new(&q.text).size(17.0).strong());
            continue;
        }
        let (n, sum) = logic::sum(d, q);
        card(ui, false, |ui| {
            ui.label(RichText::new(super::edit::title(q)).size(14.5).strong());
            ui.label(RichText::new(if n == 1 { "1 answer".into() } else { format!("{n} answers") }).color(p.dim).size(12.5));
            match sum {
                Sum::Bars(b) => bars(ui, &b, n, if d.quiz { &q.right } else { &[] }),
                Sum::Numbers { mean, middle, min, max, bars: b } => {
                    ui.label(format!("Average {}  ·  middle {}  ·  {} to {}", short(mean), short(middle), short(min), short(max)));
                    bars(ui, &b, n, &[]);
                }
                Sum::Table(rows) => {
                    for (name, b) in rows {
                        ui.add_space(4.0);
                        ui.label(RichText::new(name).strong());
                        let n = b.iter().map(|b| b.1).sum();
                        bars(ui, &b, n, &[]);
                    }
                }
                Sum::Texts(t) => {
                    // The newest first; the table has all of them.
                    for t in t.iter().rev().take(12) {
                        ui.label(format!("“{t}”"));
                    }
                    if t.len() > 12 {
                        ui.label(RichText::new(format!("and {} more", t.len() - 12)).color(p.dim));
                    }
                }
            }
        });
    }
}

/// One line for each choice: its name, how many, and a bar as long as its share.
fn bars(ui: &mut Ui, all: &[(String, usize)], n: usize, right: &[String]) {
    let p = theme::get(ui.ctx());
    for (name, k) in all {
        let share = *k as f32 / n.max(1) as f32;
        let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
        let said = format!("{k}  ({:.0} %)", share * 100.0);
        resp.widget_info(|| WidgetInfo::labeled(egui::Role::Label, true, format!("{name}: {said}")));
        let paint = ui.painter().with_clip_rect(r);
        let count = paint.text(r.right_top(), Align2::RIGHT_TOP, &said, FontId::proportional(12.5), p.dim);
        let name = if right.contains(name) { format!("✔ {name}") } else { name.clone() };
        let mut job = egui::text::LayoutJob::simple_singleline(name, FontId::proportional(13.0), p.text);
        job.wrap = egui::text::TextWrapping::truncate_at_width((count.left() - r.left() - 10.0).max(20.0));
        let text = ui.fonts_mut(|f| f.layout_job(job));
        paint.galley(r.left_top(), text, p.text);
        let track = egui::Rect::from_min_max(egui::pos2(r.left(), r.top() + 20.0), egui::pos2(r.right(), r.top() + 28.0));
        paint.rect_filled(track, 4.0, p.line);
        if *k > 0 {
            paint.rect_filled(track.with_max_x(track.left() + (track.width() * share).max(8.0)), 4.0, p.accent);
        }
    }
}

fn one(app: &mut App, ui: &mut Ui, i: usize) {
    let p = theme::get(ui.ctx());
    let n = app.doc.answers.len();
    ui.horizontal(|ui| {
        if ui.add_enabled(i > 0, Button::new("Previous").min_size(vec2(0.0, 30.0))).clicked() {
            app.single = Some(i - 1);
        }
        if ui.add_enabled(i + 1 < n, Button::new("Next").min_size(vec2(0.0, 30.0))).clicked() {
            app.single = Some(i + 1);
        }
        ui.label(format!("{} of {n}", i + 1));
    });
    let a = &app.doc.answers[i];
    let mut head = a.time.clone();
    if app.doc.quiz {
        let (got, all) = logic::score(&app.doc, &a.values);
        head += &format!("  ·  {got} of {all} points");
    }
    card(ui, false, |ui| {
        ui.label(RichText::new(head).color(p.dim));
        for q in app.doc.questions.iter().filter(|q| q.kind != Kind::Section) {
            let Some(v) = a.values.get(&q.id) else { continue };
            ui.add_space(4.0);
            ui.label(RichText::new(super::edit::title(q)).color(p.dim).size(12.5));
            let mark = if app.doc.quiz && logic::can_mark(&q.kind) && !q.right.is_empty() { if logic::is_right(q, Some(v)) { "✔ " } else { "✖ " } } else { "" };
            if let Value::Text(t) = v && let Some(lines) = ink(t) {
                let w = ui.available_width().min(300.0);
                let (r, resp) = ui.allocate_exact_size(vec2(w, w * SHEET.1 as f32 / SHEET.0 as f32), Sense::hover());
                resp.widget_info(|| WidgetInfo::labeled(egui::Role::Image, true, "Signature"));
                super::fill::paint_ink(ui.painter(), r, &lines, p.text);
                continue;
            }
            ui.label(RichText::new(format!("{mark}{}", v.show())).size(14.5));
        }
    });
    if ui.button("Delete this answer").clicked() {
        app.doc.answers.remove(i);
        app.single = (n > 1).then(|| i.min(n - 2));
    }
}
