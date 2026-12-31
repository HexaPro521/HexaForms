//! The form as people see it. Answers can also be given right here.

use super::app::{App, Page};
use super::{card, theme};
use crate::logic;
use crate::model::*;
use eframe::egui::{self, Button, ComboBox, RichText, Sense, TextEdit, Ui, WidgetInfo, vec2};
use hexa_ui::{FORMS, primary_sized};

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = theme::get(ui.ctx());
    let title = if app.doc.title.is_empty() { "Form without a title" } else { &app.doc.title };
    let top = ui.label(RichText::new(title).size(24.0).strong()).rect;
    if let Some(v) = app.done.clone() {
        return done(app, ui, &v);
    }
    if !app.doc.about.is_empty() {
        ui.label(RichText::new(&app.doc.about).color(p.dim));
    }
    ui.add_space(8.0);
    if app.doc.questions.is_empty() {
        ui.label("There are no questions yet.");
        if ui.button("Write questions").clicked() {
            app.page = Page::Edit;
        }
        return;
    }
    let bad = if app.tried { logic::problems(&app.doc, &app.values) } else { vec![] };
    let pages: Vec<Vec<Question>> = logic::pages(&app.doc, &app.values).into_iter().map(|p| p.into_iter().cloned().collect()).collect();
    let n = pages.len();
    app.at = app.at.min(n - 1);
    if n > 1 {
        ui.add(egui::ProgressBar::new((app.at + 1) as f32 / n as f32).desired_height(6.0).fill(p.accent));
        ui.label(RichText::new(format!("Page {} of {n}", app.at + 1)).color(p.dim).size(12.5));
        ui.add_space(4.0);
    }
    let shown = &pages[app.at];
    let person = app.doc.answers.len() as u64;
    for q in shown {
        if q.kind == Kind::Section {
            ui.add_space(12.0);
            ui.label(RichText::new(&q.text).size(18.0).strong());
            if !q.help.is_empty() {
                ui.label(RichText::new(&q.help).color(p.dim));
            }
            picture(ui, q, 420.0);
            ui.add_space(4.0);
            continue;
        }
        let wrong = bad.iter().find(|b| b.0 == q.id).map(|b| &b.1);
        let r = card(ui, false, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(super::edit::title(q)).size(14.5).strong());
                if q.required {
                    ui.label(RichText::new("*").color(p.accent)).on_hover_text("Needs an answer");
                }
            });
            if !q.help.is_empty() {
                ui.label(RichText::new(&q.help).color(p.dim).size(12.5));
            }
            picture(ui, q, 420.0);
            ui.add_space(2.0);
            if let Kind::Sum { of, unit } = &q.kind {
                ui.label(RichText::new(format!("{} {unit}", logic::amount(logic::total(&app.doc, &app.values, of)))).size(20.0).strong());
                return;
            }
            ui.push_id(q.id, |ui| ask(ui, q, person, &mut app.values));
            if let Some(t) = wrong {
                ui.label(RichText::new(t).color(ui.visuals().error_fg_color));
            }
        });
        if app.reveal && bad.first().is_some_and(|b| b.0 == q.id) {
            r.response.scroll_to_me(Some(egui::Align::Center));
            app.reveal = false;
        }
    }
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        let last = app.at + 1 == n;
        let mut turn = None;
        if app.at > 0 && ui.add(Button::new("Back").min_size(vec2(70.0, 36.0))).clicked() {
            turn = Some(app.at - 1);
        }
        if primary_sized(ui, &FORMS, if last { "Done" } else { "Next" }, vec2(110.0, 36.0)).clicked() {
            let bad = |p: &Vec<Question>| p.iter().any(|q| logic::wrong(q, app.values.get(&q.id)).is_some());
            if last {
                // Something may be missing on an earlier page.
                let first = pages.iter().position(bad);
                app.reveal = !app.send();
                app.at = first.unwrap_or(0);
            } else if bad(shown) {
                (app.tried, app.reveal) = (true, true);
            } else {
                turn = Some(app.at + 1);
            }
        }
        if let Some(to) = turn {
            (app.at, app.tried) = (to, false);
            ui.scroll_to_rect(top, Some(egui::Align::Min));
        }
        if ui.add_enabled(!app.values.is_empty(), Button::new("Clear").min_size(vec2(0.0, 36.0))).clicked() {
            app.start_over();
        }
    });
}

/// The picture of a question, not higher than `high`.
pub fn picture(ui: &mut Ui, q: &Question, high: f32) {
    if q.picture.is_empty() {
        return;
    }
    type Kept = (crate::picture::Picture, Option<egui::TextureHandle>);
    let id = egui::Id::unique(("picture", q.id));
    let kept = ui.data(|d| d.get_temp::<Kept>(id)).filter(|k| k.0 == q.picture);
    let (_, t) = kept.unwrap_or_else(|| {
        let t = q.picture.pixels().map(|i| {
            let i = egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i);
            ui.ctx().load_texture("picture", i, egui::TextureOptions::LINEAR)
        });
        let k: Kept = (q.picture.clone(), t);
        ui.data_mut(|d| d.insert_temp(id, k.clone()));
        k
    });
    let Some(t) = t else { return drop(ui.label("This picture cannot be shown.")) };
    let s = t.resolution_vec2();
    let k = (ui.available_width() / s.x).min(high / s.y).min(1.0);
    ui.add_space(2.0);
    let (r, resp) = ui.allocate_exact_size(s * k, Sense::hover());
    resp.widget_info(|| WidgetInfo::labeled(egui::Role::Image, true, format!("Picture for: {}", q.text)));
    egui::Image::from_texture(&t).corner_radius(6).paint_at(ui, r);
    ui.add_space(2.0);
}

fn done(app: &mut App, ui: &mut Ui, v: &Values) {
    let p = theme::get(ui.ctx());
    ui.add_space(6.0);
    if !app.doc.thanks.is_empty() {
        ui.label(&app.doc.thanks);
    }
    if app.doc.quiz && app.doc.tell {
        let (got, all) = logic::score(&app.doc, v);
        ui.add_space(8.0);
        ui.label(RichText::new(format!("{got} of {all} points")).size(20.0).strong());
        for q in logic::shown(&app.doc, v).into_iter().filter(|q| logic::can_mark(&q.kind) && !q.right.is_empty()) {
            let ok = logic::is_right(q, v.get(&q.id));
            let how = if matches!(q.kind, Kind::Many { .. }) { ", " } else { " or " };
            let t = if ok { format!("✔ {}", q.text) } else { format!("✖ {}: {}", q.text, q.right.join(how)) };
            ui.label(RichText::new(t).color(if ok { p.text } else { p.dim }));
            if !q.why.trim().is_empty() {
                ui.label(RichText::new(&q.why).color(p.dim).size(12.5));
            }
        }
    }
    ui.add_space(12.0);
    ui.horizontal_wrapped(|ui| {
        if primary_sized(ui, &FORMS, "Fill in again", vec2(130.0, 36.0)).clicked() {
            app.start_over();
        }
        if ui.add(Button::new("See the answers").min_size(vec2(0.0, 36.0))).clicked() {
            app.start_over();
            app.page = Page::Answers;
        }
    });
}

/// Paints a signature into a sheet.
pub fn paint_ink(p: &egui::Painter, r: egui::Rect, lines: &[Vec<(u16, u16)>], c: egui::Color32) {
    let k = r.width() / SHEET.0 as f32;
    for l in lines {
        let pts: Vec<egui::Pos2> = l.iter().map(|(x, y)| r.min + vec2(*x as f32, *y as f32) * k).collect();
        match pts[..] {
            [one] => drop(p.circle_filled(one, 1.4, c)),
            _ => drop(p.add(egui::Shape::line(pts, egui::Stroke::new(2.2, c)))),
        }
    }
}
/// A sheet to sign on. Returns the signature when it has changed.
fn sheet(ui: &mut Ui, q: &Question, mut lines: Vec<Vec<(u16, u16)>>) -> Option<String> {
    let p = theme::get(ui.ctx());
    let w = ui.available_width().min(480.0);
    let (r, resp) = ui.allocate_exact_size(vec2(w, w * SHEET.1 as f32 / SHEET.0 as f32), Sense::click_and_drag());
    resp.widget_info(|| WidgetInfo::labeled(egui::Role::Image, true, format!("{}: sign here", q.text)));
    let resp = resp.on_hover_cursor(egui::CursorIcon::Crosshair);
    ui.painter().rect(r, 7.0, ui.visuals().text_edit_bg_color(), egui::Stroke::new(1.0, p.line), egui::StrokeKind::Inside);
    let foot = r.top() + r.height() * 0.78;
    ui.painter().hline(r.left() + 16.0..=r.right() - 16.0, foot, egui::Stroke::new(1.0, p.line));
    if lines.is_empty() {
        ui.painter().text(egui::pos2(r.left() + 16.0, foot + 4.0), egui::Align2::LEFT_TOP, "Sign here", egui::FontId::proportional(12.0), p.dim);
    }
    paint_ink(ui.painter(), r, &lines, p.text);
    let at = |v: egui::Pos2| {
        let v = (v - r.min) * (SHEET.0 as f32 / r.width());
        (v.x.round().clamp(0.0, SHEET.0 as f32) as u16, v.y.round().clamp(0.0, SHEET.1 as f32) as u16)
    };
    let here = resp.interact_pointer_pos().map(at)?;
    let full = lines.iter().map(Vec::len).sum::<usize>() >= MOST_POINTS;
    if full {
        return None;
    }
    if resp.clicked() {
        lines.push(vec![here]);
    } else if resp.drag_started() {
        // From where it was pressed, not from where it was seen to be a drag.
        let from = ui.input(|i| i.pointer.press_origin()).map_or(here, at);
        lines.push(if from == here { vec![here] } else { vec![from, here] });
    } else if resp.dragged() && let Some(l) = lines.last_mut() {
        // Steps this short cannot be seen.
        if l.last().is_some_and(|b| b.0.abs_diff(here.0) + b.1.abs_diff(here.1) < 3) {
            return None;
        }
        l.push(here);
    } else {
        return None;
    }
    Some(ink_text(&lines))
}

/// The place for one answer.
fn ask(ui: &mut Ui, q: &Question, person: u64, values: &mut Values) {
    let was = values.get(&q.id).cloned();
    let text = match &was {
        Some(Value::Text(t)) => t.clone(),
        _ => String::new(),
    };
    let mut now: Option<Value> = None;
    match &q.kind {
        Kind::Short | Kind::Email | Kind::Number { .. } | Kind::Date | Kind::Long => {
            let mut t = text;
            let long = q.kind == Kind::Long;
            let e = if long { TextEdit::multiline(&mut t).desired_rows(4) } else { TextEdit::singleline(&mut t) };
            let (hint, w) = match q.kind {
                Kind::Date => ("2026-12-31", 160.0),
                Kind::Number { .. } => ("", 160.0),
                Kind::Email => ("name@example.org", f32::INFINITY),
                _ => ("", f32::INFINITY),
            };
            let r = ui.add(e.hint_text(hint).desired_width(w).margin(vec2(8.0, 7.0)));
            r.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, &q.text));
            if r.changed() {
                now = Some(Value::Text(t));
            }
        }
        Kind::List { options } => {
            let mut t = text;
            let old = t.clone();
            let shown = if t.is_empty() { "Please choose" } else { &old };
            let w = ui.available_width().min(320.0) - 10.0;
            ComboBox::from_id_salt("list").width(w).truncate().selected_text(shown).show_ui(ui, |ui| {
                ui.selectable_value(&mut t, String::new(), "Please choose");
                for o in logic::order(q, options, person) {
                    ui.selectable_value(&mut t, o.clone(), &o);
                }
            });
            if t != old {
                now = Some(Value::Text(t));
            }
        }
        Kind::Choice { options, other } => {
            for o in &logic::order(q, options, person) {
                if ui.radio(text == *o, o.as_str()).clicked() {
                    now = Some(Value::Text(o.clone()));
                }
            }
            // A single space stands for "something else" that is not written yet.
            let strange = !text.is_empty() && !options.contains(&text);
            if *other {
                if ui.radio(strange, q.other_name()).clicked() && !strange {
                    now = Some(Value::Text(" ".into()));
                }
                if strange && let Some(t) = else_field(ui, &text) {
                    now = Some(Value::Text(t));
                }
            }
        }
        Kind::Many { options, other } => {
            let mut v = match was {
                Some(Value::Many(v)) => v,
                _ => vec![],
            };
            let old = v.clone();
            for o in &logic::order(q, options, person) {
                let mut on = v.contains(o);
                if ui.checkbox(&mut on, o.as_str()).changed() {
                    if on { v.push(o.clone()) } else { v.retain(|t| t != o) }
                }
            }
            if *other {
                let strange = v.iter().position(|t| !options.contains(t));
                let mut on = strange.is_some();
                if ui.checkbox(&mut on, q.other_name()).changed() {
                    match strange {
                        Some(i) => drop(v.remove(i)),
                        None => v.push(" ".into()),
                    }
                } else if let Some(i) = strange
                    && let Some(t) = else_field(ui, &v[i].clone())
                {
                    v[i] = t;
                }
            }
            if v != old {
                // In the order of the form, not of the clicks.
                v.sort_by_key(|t| options.iter().position(|o| o == t).unwrap_or(usize::MAX));
                now = Some(Value::Many(v));
            }
        }
        Kind::Scale { from, to, low, high } => {
            let p = theme::get(ui.ctx());
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
                for i in *from..=*to {
                    let t = i.to_string();
                    let on = text == t;
                    let b = Button::selectable(on, &t).frame_when_inactive(true).min_size(vec2(38.0, 36.0));
                    if ui.add(b).clicked() {
                        now = Some(Value::Text(if on && !q.required { String::new() } else { t }));
                    }
                }
            });
            for (n, t) in [(from, low), (to, high)] {
                if !t.is_empty() {
                    ui.label(RichText::new(format!("{n}: {t}")).color(p.dim).size(12.5));
                }
            }
        }
        Kind::Stars { n } => {
            let p = theme::get(ui.ctx());
            let lit = text.parse().unwrap_or(0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                for i in 1..=*n {
                    let (r, resp) = ui.allocate_exact_size(vec2(36.0, 38.0), Sense::click());
                    resp.widget_info(|| WidgetInfo::selected(egui::Role::RadioButton, true, i <= lit, format!("{i} of {n} stars")));
                    let on = i <= lit;
                    let line = if on || resp.hovered() || resp.has_focus() { theme::STAR } else { p.dim };
                    theme::star(ui.painter(), r.center(), 13.0, on.then_some(theme::STAR), egui::Stroke::new(1.3, line));
                    if resp.clicked() {
                        now = Some(Value::Text(if i == lit && !q.required { String::new() } else { i.to_string() }));
                    }
                }
            });
        }
        Kind::Grid { rows, cols } => {
            let old = was.as_ref().map_or(vec![], |v| v.all());
            for r in rows.iter().filter(|r| !r.trim().is_empty()) {
                ui.add_space(3.0);
                ui.label(r);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
                    for c in cols {
                        let name = cell(r, c);
                        let on = old.contains(&name.as_str());
                        let b = ui.add(Button::selectable(on, c.as_str()).frame_when_inactive(true).min_size(vec2(44.0, 34.0)));
                        b.widget_info(|| WidgetInfo::selected(egui::Role::RadioButton, true, on, &name));
                        if b.clicked() {
                            // One for each line, in the order of the lines.
                            let said = |r: &String| cols.iter().map(|c| cell(r, c)).find(|t| old.contains(&t.as_str()));
                            let v = rows.iter().filter_map(|x| if x == r { (!on || q.required).then(|| name.clone()) } else { said(x) }).collect();
                            now = Some(Value::Many(v));
                        }
                    }
                });
            }
        }
        Kind::Signature => {
            let lines = ink(&text);
            if let Some(t) = sheet(ui, q, lines.clone().unwrap_or_default()) {
                now = Some(Value::Text(t));
            }
            ui.horizontal(|ui| {
                if ui.add_enabled(lines.is_some(), Button::new("Clear signature")).clicked() {
                    now = Some(Value::Text(String::new()));
                }
                let mut t = if lines.is_some() { String::new() } else { text };
                let r = ui.add(TextEdit::singleline(&mut t).hint_text("Or type your name").desired_width(f32::INFINITY).margin(vec2(8.0, 7.0)));
                r.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, format!("{}: your name", q.text)));
                if r.changed() {
                    now = Some(Value::Text(t));
                }
            });
        }
        Kind::Section | Kind::Sum { .. } => {}
    }
    match now {
        // Empty text goes away, but a space is "something else" that is being written.
        Some(Value::Text(t)) if t.is_empty() => drop(values.remove(&q.id)),
        Some(Value::Many(v)) if v.is_empty() => drop(values.remove(&q.id)),
        Some(v) => drop(values.insert(q.id, v)),
        None => {}
    }
}

/// Returns the text when it was changed. It is never empty, so that the field stays.
fn else_field(ui: &mut Ui, now: &str) -> Option<String> {
    let mut t = now.trim_start().to_string();
    let r = ui.add(TextEdit::singleline(&mut t).hint_text("Please say what").desired_width(f32::INFINITY).margin(vec2(8.0, 6.0)));
    r.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, "What else"));
    r.changed().then(|| if t.is_empty() { " ".into() } else { t })
}
