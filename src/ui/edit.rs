//! The page where questions are written.

use super::app::{App, Next};
use super::{card, theme};
use crate::logic::can_mark;
use crate::model::*;
use crate::templates;
use eframe::egui::{self, Button, ComboBox, DragValue, RichText, Sense, TextEdit, Ui, WidgetInfo, WidgetText, vec2};

/// A field over the whole width, with a name for screen readers.
fn field(ui: &mut Ui, t: &mut String, name: &str, lines: usize) -> egui::Response {
    let e = if lines > 1 { TextEdit::multiline(t).desired_rows(lines) } else { TextEdit::singleline(t) };
    let r = ui.add(e.hint_text(name).desired_width(f32::INFINITY).margin(vec2(8.0, 6.0)));
    r.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, name));
    r
}
fn small(ui: &mut Ui, sign: &str, name: &str, on: bool) -> bool {
    let r = ui.add_enabled(on, Button::new(sign).min_size(vec2(30.0, 28.0)));
    r.widget_info(|| WidgetInfo::labeled(egui::Role::Button, on, name));
    r.on_hover_text(name).clicked()
}
pub fn title(q: &Question) -> &str {
    if q.text.trim().is_empty() { "Question without text" } else { &q.text }
}

pub fn show(app: &mut App, ui: &mut Ui) {
    let p = theme::get(ui.ctx());
    card(ui, false, |ui| {
        ui.scope(|ui| {
            ui.style_mut().override_font_id = Some(egui::FontId::proportional(20.0));
            field(ui, &mut app.doc.title, "Title of the form", 1);
        });
        field(ui, &mut app.doc.about, "What it is about", 2);
        ui.collapsing("More", |ui| {
            ui.label("Shown at the end");
            field(ui, &mut app.doc.thanks, "Text at the end", 1);
            ui.label("Send answers by e-mail to (optional)");
            field(ui, &mut app.doc.mail, "E-mail address for answers", 1);
            ui.checkbox(&mut app.doc.pages, "Each heading starts a new page").on_hover_text("People see a bar that shows how far they are");
            ui.checkbox(&mut app.doc.quiz, "This is a quiz with points");
            if app.doc.quiz {
                ui.checkbox(&mut app.doc.tell, "Show people their points and what is right");
            }
        });
    });

    if app.doc.questions.is_empty() {
        ui.add_space(12.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Add the first question with the buttons below, or start from one of these:").color(p.dim));
            ui.add_space(8.0);
        });
        ui.horizontal_wrapped(|ui| {
            for (i, (name, _)) in templates::ALL.iter().enumerate() {
                if ui.add(Button::new(*name).min_size(vec2(120.0, 34.0))).clicked() {
                    app.guard(Next::Template(i));
                }
            }
        });
        return;
    }

    let ids: Vec<Id> = app.doc.questions.iter().map(|q| q.id).collect();
    let mut number = 0;
    for (i, id) in ids.iter().enumerate() {
        let Some(at) = app.doc.at(*id) else { continue };
        if app.doc.questions[at].kind != Kind::Section {
            number += 1;
        }
        if app.chosen == Some(*id) { open(app, ui, *id, i, ids.len()) } else { closed(app, ui, *id, number) }
    }
}

/// A question that is not being edited: a click opens it.
fn closed(app: &mut App, ui: &mut Ui, id: Id, number: usize) {
    let p = theme::get(ui.ctx());
    let q = app.doc.get(id).unwrap();
    let section = q.kind == Kind::Section;
    let r = card(ui, false, |ui| {
        ui.horizontal_top(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(17.0, 19.0), Sense::hover());
            theme::sign(ui.painter(), r, q.kind.name(), p.accent);
            ui.vertical(|ui| {
                let t = if section { q.text.clone() } else { format!("{number}. {}", title(q)) };
                let t = RichText::new(t).size(if section { 17.0 } else { 14.5 }).strong();
                ui.horizontal_wrapped(|ui| {
                    ui.label(t);
                    if q.required {
                        ui.label(RichText::new("*").color(p.accent)).on_hover_text("Needs an answer");
                    }
                });
                let mut more = vec![];
                if let Some(o) = q.kind.options() {
                    more.push(o.join("  ·  "));
                }
                if let Kind::Grid { rows, cols } = &q.kind {
                    more.push(format!("{}\n{}", rows.join("  ·  "), cols.join("  ·  ")));
                }
                if !q.picture.is_empty() {
                    more.push("With a picture".into());
                }
                if q.show.is_some() {
                    more.push("Only shown sometimes".into());
                }
                if app.doc.quiz && can_mark(&q.kind) {
                    more.push(if q.right.is_empty() { "No right answer yet".into() } else { format!("{} point{}", q.points, if q.points == 1 { "" } else { "s" }) });
                }
                if !more.is_empty() {
                    ui.label(RichText::new(more.join("\n")).color(p.dim).size(12.5));
                }
            });
        });
    });
    let name = title(q).to_string();
    let r = ui.interact(r.response.rect, ui.scope_id().with(("open", id)), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, format!("Edit: {name}")));
    if r.hovered() || r.has_focus() {
        ui.painter().rect_stroke(r.rect, 10.0, egui::Stroke::new(1.0, p.accent), egui::StrokeKind::Inside);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if r.clicked() {
        app.chosen = Some(id);
        app.reveal = true;
    }
}

fn open(app: &mut App, ui: &mut Ui, id: Id, i: usize, n: usize) {
    let reveal = std::mem::take(&mut app.reveal);
    let quiz = app.doc.quiz;
    let r = card(ui, true, |ui| {
        let q = &mut app.doc.questions[i];
        let what = if q.kind == Kind::Section { "Heading" } else { "Question" };
        let r = field(ui, &mut q.text, what, 1);
        // On a phone this would open the keyboard at each touch.
        if reveal && !hexa_ui::touched(ui.ctx()) {
            r.request_focus();
        }
        field(ui, &mut q.help, "More about it (optional)", 1);
        super::fill::picture(ui, q, 160.0);
        let has = !q.picture.is_empty();
        let mut add = false;
        ui.horizontal_wrapped(|ui| {
            let mut kind = q.kind.name();
            ComboBox::from_id_salt("kind").width(140.0).selected_text(kind).show_ui(ui, |ui| {
                for k in KINDS {
                    ui.selectable_value(&mut kind, k, k);
                }
            });
            if kind != q.kind.name() {
                q.kind = q.kind.turned(kind);
                if !can_mark(&q.kind) {
                    q.right.clear();
                }
            }
            if q.kind.asks() {
                ui.checkbox(&mut q.required, "Needs an answer");
            }
            add = ui.button(if has { "Change picture…" } else { "Add picture…" }).clicked();
            if has && ui.button("Remove picture").clicked() {
                q.picture = Default::default();
            }
        });
        if add {
            app.ask_picture();
        }
        ui.add_space(4.0);
        details(app, ui, i, id);
        if quiz && can_mark(&app.doc.questions[i].kind) {
            marks(&mut app.doc.questions[i], ui);
        }
        rule(&mut app.doc, ui, i);
        ui.separator();
        ui.horizontal(|ui| {
            if small(ui, "⬆", "Move up", i > 0) {
                app.doc.shift(id, -1);
            }
            if small(ui, "⬇", "Move down", i + 1 < n) {
                app.doc.shift(id, 1);
            }
            if ui.add(Button::new("Duplicate").min_size(vec2(0.0, 28.0))).clicked() {
                app.chosen = app.doc.duplicate(id);
            }
            if ui.add(Button::new("Delete").min_size(vec2(0.0, 28.0))).clicked() {
                app.doc.remove(id);
                app.chosen = None;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(Button::new("Close").min_size(vec2(0.0, 28.0))).clicked() {
                    app.chosen = None;
                }
            });
        });
    });
    if reveal {
        r.response.scroll_to_me(None);
    }
}

/// What only this kind of question has.
fn details(app: &mut App, ui: &mut Ui, i: usize, id: Id) {
    let p = theme::get(ui.ctx());
    if let Kind::Sum { .. } = &app.doc.questions[i].kind {
        return sum(&mut app.doc, ui, i);
    }
    let q = &mut app.doc.questions[i];
    if let Some(options) = q.kind.options() {
        let texts = options.clone();
        let (mut renamed, mut gone, mut up) = (None, None, None);
        for (k, t) in texts.iter().enumerate() {
            ui.horizontal(|ui| {
                let mut t = t.clone();
                let w = ui.available_width() - 80.0;
                let r = ui.add(TextEdit::singleline(&mut t).desired_width(w).margin(vec2(8.0, 6.0)));
                r.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, format!("Option {}", k + 1)));
                if r.changed() {
                    renamed = Some((k, t));
                }
                if small(ui, "⬆", "Option up", k > 0) {
                    up = Some(k);
                }
                if small(ui, "✖", "Remove option", texts.len() > 1) {
                    gone = Some(k);
                }
            });
        }
        if let Some((k, t)) = renamed {
            app.doc.rename_option(id, k, &t);
        }
        let q = &mut app.doc.questions[i];
        let options = q.kind.options_mut().unwrap();
        if let Some(k) = up {
            options.swap(k, k - 1);
        }
        if let Some(k) = gone {
            let t = options.remove(k);
            q.right.retain(|r| *r != t);
        }
        ui.horizontal_wrapped(|ui| {
            if ui.button("Add option").clicked() {
                let o = q.kind.options_mut().unwrap();
                let name = (o.len() + 1..).map(|n| format!("Option {n}")).find(|n| !o.contains(n)).unwrap();
                o.push(name);
            }
            if let Kind::Choice { other, .. } | Kind::Many { other, .. } = &mut q.kind {
                ui.checkbox(other, "Allow something else");
            }
            ui.checkbox(&mut q.shuffle, "Random order").on_hover_text("Everybody sees the options in another order");
        });
        if matches!(q.kind, Kind::Choice { other: true, .. } | Kind::Many { other: true, .. }) {
            field(ui, &mut q.other_text, "Something else (or your own words for it)", 1);
        }
        let o = q.kind.options().unwrap();
        if o.iter().enumerate().any(|(k, t)| t.trim().is_empty() || o[..k].contains(t)) {
            ui.label(RichText::new("Each option needs its own text.").color(ui.visuals().warn_fg_color));
        }
        return;
    }
    if let Kind::Grid { rows, cols } = &q.kind {
        let (mut r, mut c) = (rows.join("\n"), cols.join("\n"));
        ui.label("What people judge, one in each line");
        let a = field(ui, &mut r, "Lines of the grid", 3).changed();
        ui.label("What they can choose, one in each line");
        let b = field(ui, &mut c, "Columns of the grid", 3).changed();
        if a || b {
            let list = |t: &str| t.split('\n').map(String::from).collect::<Vec<_>>();
            app.doc.set_grid(id, list(&r), list(&c));
        }
        let twice = |t: &str| t.split('\n').enumerate().any(|(i, x)| x.trim().is_empty() || t.split('\n').take(i).any(|y| y == x));
        if twice(&r) || twice(&c) {
            ui.label(RichText::new("Each line needs its own text.").color(ui.visuals().warn_fg_color));
        }
        return;
    }
    match &mut q.kind {
        Kind::Number { min, max } => {
            ui.horizontal_wrapped(|ui| {
                for (name, v) in [("At least", min), ("At most", max)] {
                    let mut on = v.is_some();
                    if ui.checkbox(&mut on, name).changed() {
                        *v = on.then_some(if name == "At least" { 0.0 } else { 100.0 });
                    }
                    if let Some(v) = v {
                        ui.add(DragValue::new(v).speed(0.2));
                    }
                }
            });
        }
        Kind::Scale { from, to, low, high } => {
            ui.horizontal_wrapped(|ui| {
                ui.label("From");
                ui.add(DragValue::new(from).range(0..=1).speed(0.05));
                ui.label("to");
                ui.add(DragValue::new(to).range(2..=10).speed(0.05));
            });
            field(ui, low, "Text at the low end", 1);
            field(ui, high, "Text at the high end", 1);
        }
        Kind::Stars { n } => {
            ui.horizontal(|ui| {
                ui.label("Stars");
                ui.add(DragValue::new(n).range(2..=10).speed(0.05));
            });
        }
        Kind::Section => {
            ui.label(RichText::new("A heading that starts a new part of the form.").color(p.dim));
        }
        _ => {}
    }
}

/// Which numbers a sum adds up, and what each is worth.
fn sum(d: &mut Document, ui: &mut Ui, i: usize) {
    let all: Vec<(Id, String)> = d.questions.iter().filter(|q| q.kind.counts()).map(|q| (q.id, title(q).to_string())).collect();
    let dim = theme::get(ui.ctx()).dim;
    let Kind::Sum { of, unit } = &mut d.questions[i].kind else { return };
    if all.is_empty() {
        ui.label(RichText::new("Adds up numbers. Add a number question first, such as how many of something.").color(dim));
        return;
    }
    ui.label("Add up these, each times its price or 1");
    for (id, name) in all {
        ui.horizontal_wrapped(|ui| {
            let at = of.iter().position(|x| x.0 == id);
            if ui.checkbox(&mut at.is_some(), name.as_str()).clicked() {
                match at {
                    Some(k) => drop(of.remove(k)),
                    None => of.push((id, 1.0)),
                }
            }
            if let Some(x) = of.iter_mut().find(|x| x.0 == id) {
                ui.label("times");
                ui.add(DragValue::new(&mut x.1).speed(0.1).max_decimals(4)).widget_info(|| WidgetInfo::labeled(egui::Role::SpinButton, true, format!("Price for {name}")));
            }
        });
    }
    field(ui, unit, "Behind the sum, such as € (optional)", 1);
}

/// The right answer of a quiz question.
fn marks(q: &mut Question, ui: &mut Ui) {
    ui.separator();
    ui.horizontal(|ui| {
        ui.label("Points");
        ui.add(DragValue::new(&mut q.points).range(0..=100).speed(0.1));
    });
    let many = matches!(q.kind, Kind::Many { .. });
    if let Some(o) = q.kind.options() {
        ui.label(if many { "Right answers" } else { "Right answer" });
        for t in o {
            let on = q.right.contains(t);
            let hit = if many { ui.checkbox(&mut on.clone(), t.as_str()) } else { ui.radio(on, t.as_str()) };
            if hit.clicked() {
                match (many, on) {
                    (true, true) => q.right.retain(|r| r != t),
                    (true, false) => q.right.push(t.clone()),
                    _ => q.right = vec![t.clone()],
                }
            }
        }
    } else {
        ui.label("Right answers, one in each line");
        let mut t = q.right.join("\n");
        if field(ui, &mut t, "Right answers", 2).changed() {
            // An empty line at the end is one that is being started.
            q.right = if t.is_empty() { vec![] } else { t.split('\n').map(String::from).collect() };
        }
    }
    field(ui, &mut q.why, "Why it is right, shown at the end (optional)", 1);
}

/// When the question is shown.
fn rule(d: &mut Document, ui: &mut Ui, i: usize) {
    let before: Vec<(Id, String, Option<Vec<String>>)> = d.questions[..i].iter().filter(|q| q.kind.asks()).map(|q| (q.id, title(q).to_string(), q.kind.options().cloned())).collect();
    if before.is_empty() {
        return;
    }
    let show = &mut d.questions[i].show;
    let mut on = show.is_some();
    if ui.checkbox(&mut on, "Only show sometimes").changed() {
        let (of, _, options) = before.last().unwrap();
        *show = on.then(|| match options {
            Some(o) => Rule { of: *of, is: Test::Is, value: o.first().cloned().unwrap_or_default() },
            None => Rule { of: *of, is: Test::Answered, value: String::new() },
        });
    }
    let Some(r) = show else { return };
    ui.horizontal_wrapped(|ui| {
        ui.label("when");
        let now = before.iter().find(|b| b.0 == r.of).map_or("", |b| &b.1);
        let wide = (ui.available_width() - 20.0).min(260.0);
        ComboBox::from_id_salt("of").width(wide).truncate().selected_text(now).show_ui(ui, |ui| {
            for (id, t, options) in &before {
                if ui.selectable_label(r.of == *id, WidgetText::from(t.as_str())).clicked() && r.of != *id {
                    r.of = *id;
                    r.value = options.as_ref().and_then(|o| o.first().cloned()).unwrap_or_default();
                }
            }
        });
        let names = [(Test::Is, "is"), (Test::Not, "is not"), (Test::Answered, "is answered")];
        ComboBox::from_id_salt("is").width(100.0).selected_text(names.iter().find(|n| n.0 == r.is).unwrap().1).show_ui(ui, |ui| {
            for (t, n) in names {
                ui.selectable_value(&mut r.is, t, n);
            }
        });
        if r.is != Test::Answered {
            match before.iter().find(|b| b.0 == r.of).and_then(|b| b.2.as_ref()) {
                Some(o) => {
                    ComboBox::from_id_salt("value").width(140.0).truncate().selected_text(&r.value).show_ui(ui, |ui| {
                        for t in o {
                            ui.selectable_value(&mut r.value, t.clone(), t);
                        }
                    });
                }
                None => {
                    ui.add(TextEdit::singleline(&mut r.value).desired_width(140.0).hint_text("Value"));
                }
            }
        }
    });
}
